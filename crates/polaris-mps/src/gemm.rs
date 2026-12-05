// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// GEMM: -[MTLDevice newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:
//        resultColumns:interiorColumns:alpha:beta:]

use crate::objc::{self, class, sel, Class, Id, Imp, Sel};
use crate::{env_u64, is_polaris, msg, pipeline, plog, Kernel, MTLSize, MPS_DATATYPE_FLOAT32};
use std::ffi::c_void;
use std::sync::OnceLock;

pub(crate) const SRC: &str = include_str!("gemm.metal");
const TILE: u64 = 128;

const NEW_SEL: &str =
    "newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:resultColumns:interiorColumns:alpha:beta:";
const ENCODE_SEL: &str = "encodeToCommandBuffer:encoder:options:batchSize:resultRows:resultColumns:interiorColumns:alpha:beta:A:aInfo:B:bInfo:C:cInfo:predicationBuffer:predicationOffset:";
/// Variante que usa MPSGraph (y por lo tanto PyTorch MPS): crea el objeto con M=N=K=0
/// y transposicion falsa, y pasa la transposicion real en cada llamada. MPSGraph solo
/// consulta esta variante; MPSMatrixMultiplication usa la anterior.
const ENCODE_T_SEL: &str = "encodeToCommandBuffer:encoder:options:batchSize:resultRows:resultColumns:interiorColumns:alpha:beta:A:aInfo:B:bInfo:C:cInfo:predicationBuffer:predicationOffset:transA:transB:";

static mut GEMM_CLASS: Class = std::ptr::null_mut();

/// Descripcion de una matriz tal como la entrega MPS (medido en Tahoe 26.7.3):
/// offset en bytes, rowBytes, matrixBytes y tipo de dato.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MatrixInfo {
    pub offset: u64,
    pub row_bytes: u64,
    pub matrix_bytes: u64,
    pub data_type: u32,
    pub _reserved: u32,
}

/// Debe coincidir con `struct Params` de gemm.metal.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct Params {
    m: u32,
    n: u32,
    k: u32,
    lda: u32,
    ldb: u32,
    ldc: u32,
    off_a: u64,
    off_b: u64,
    off_c: u64,
    stride_a: u64,
    stride_b: u64,
    stride_c: u64,
    alpha: f32,
    beta: f32,
}

/// Estado guardado dentro de cada objeto plugin (ivars indexados).
#[repr(C)]
struct GemmState {
    trans_a: bool,
    trans_b: bool,
}

/// Decide si PolarisPro gana a MPS para este caso. Umbrales medidos en una RX 580
/// (Tahoe 26.7.3, Bronze de Monterey), ver docs/es/polaris-mps.md:
/// - NN: MPS gana hasta ~2048 y pierde desde 4096.
/// - TN: MPS gana hasta ~1024; desde 2048 cae (0,97 TFLOPS en 4096).
/// - NT: MPS rinde muy poco (0,07-0,38 TFLOPS); PolarisPro gana desde 512.
/// - TT: MPS llega a ~1 TFLOPS en 512; PolarisPro gana desde 1024.
///
/// `graph` = la llamada viene de MPSGraph (PyTorch, Core ML): ahi el GEMM interno de
/// Apple es otro y la politica tambien (medido con tools/torch/shapes.py y bshapes.py):
/// - NN por lotes (atencion): Apple rinde 0,1-0,3 TFLOPS con N o M = 64 o matrices
///   chicas; PolarisPro 0,5-1,7. Gana PolarisPro salvo con K <= 64 (q @ k^T con d = 64).
/// - NN sin lote: casi parejo. PolarisPro gana 3-16 % con K <= 1024 y M*N >= 4096*2304
///   (capas Linear anchas: 4096x3072x768, 8192x4096x1024) y con 4096^3; pierde 3-5 %
///   con K grande y N chico (4096x768x3072) y en 2048^3.
/// - Con transposicion: usar la politica de MPSMatrixMultiplication por ahora;
///   los benchmarks aislados de PyTorch muestran casos peores, pero los pasos de
///   entrenamiento MLP completos aceleran fuertemente; falta aislar esa diferencia.
///
/// `POLARIS_MPS_MIN_DIM` fuerza un umbral unico (0 = siempre PolarisPro).
fn should_handle(
    graph: bool,
    batch: u64,
    trans_a: bool,
    trans_b: bool,
    m: u64,
    n: u64,
    k: u64,
) -> bool {
    static FORCED: OnceLock<Option<u64>> = OnceLock::new();
    let size = m.min(n).min(k);
    if let Some(min) = *FORCED.get_or_init(|| env_u64("POLARIS_MPS_MIN_DIM")) {
        return size >= min;
    }
    let work = m * n * k;
    if graph && !trans_a && !trans_b {
        return if batch > 1 {
            k > 64 && work * batch >= 1 << 24
        } else {
            (size >= 768 && k <= 1024 && m * n >= 4096 * 2304) || size >= 4096
        };
    }
    match (trans_a, trans_b) {
        (false, true) => size >= 384,
        (true, true) => size >= 768,
        (true, false) => work >= 1536 * 1536 * 1536,
        (false, false) => work >= 3072 * 3072 * 3072,
    }
}

#[allow(clippy::too_many_arguments)]
extern "C" fn new_matrix_multiplication(
    device: Id,
    _cmd: Sel,
    trans_a: i8,
    trans_b: i8,
    m: u64,
    n: u64,
    k: u64,
    alpha: f64,
    beta: f64,
) -> Id {
    unsafe {
        if !is_polaris(device) || pipeline(device, Kernel::GemmNN).is_none() {
            return std::ptr::null_mut();
        }
        // class_createInstance devuelve +1, lo que corresponde a un metodo `new...`.
        let obj = objc::class_createInstance(GEMM_CLASS, std::mem::size_of::<GemmState>());
        let st = objc::object_getIndexedIvars(obj) as *mut GemmState;
        st.write(GemmState {
            trans_a: trans_a != 0,
            trans_b: trans_b != 0,
        });
        plog!(
            "gemm creado tA={} tB={} M={m} N={n} K={k} alpha={alpha} beta={beta}",
            trans_a != 0,
            trans_b != 0
        );
        obj
    }
}

/// Variante con transposicion por llamada (MPSGraph).
#[allow(clippy::too_many_arguments)]
extern "C" fn encode_t(
    _this: Id,
    _cmd: Sel,
    command_buffer: Id,
    encoder: Id,
    options: u64,
    batch: u64,
    m: u64,
    n: u64,
    k: u64,
    alpha: f64,
    beta: f64,
    a: Id,
    a_info: *const MatrixInfo,
    b: Id,
    b_info: *const MatrixInfo,
    c: Id,
    c_info: *const MatrixInfo,
    predication_buffer: Id,
    predication_offset: u64,
    trans_a: i8,
    trans_b: i8,
) -> isize {
    let st = GemmState {
        trans_a: trans_a != 0,
        trans_b: trans_b != 0,
    };
    encode_with(
        true,
        &st,
        command_buffer,
        encoder,
        options,
        batch,
        m,
        n,
        k,
        alpha,
        beta,
        a,
        a_info,
        b,
        b_info,
        c,
        c_info,
        predication_buffer,
        predication_offset,
    )
}

/// Variante con la transposicion fijada al crear el objeto (MPSMatrixMultiplication).
#[allow(clippy::too_many_arguments)]
extern "C" fn encode(
    this: Id,
    _cmd: Sel,
    command_buffer: Id,
    encoder: Id,
    options: u64,
    batch: u64,
    m: u64,
    n: u64,
    k: u64,
    alpha: f64,
    beta: f64,
    a: Id,
    a_info: *const MatrixInfo,
    b: Id,
    b_info: *const MatrixInfo,
    c: Id,
    c_info: *const MatrixInfo,
    predication_buffer: Id,
    predication_offset: u64,
) -> isize {
    let st = unsafe { &*(objc::object_getIndexedIvars(this) as *const GemmState) };
    encode_with(
        false,
        st,
        command_buffer,
        encoder,
        options,
        batch,
        m,
        n,
        k,
        alpha,
        beta,
        a,
        a_info,
        b,
        b_info,
        c,
        c_info,
        predication_buffer,
        predication_offset,
    )
}

/// Devuelve 0 si codifico el trabajo; cualquier otro valor hace que MPS use su kernel interno.
#[allow(clippy::too_many_arguments)]
fn encode_with(
    graph: bool,
    st: &GemmState,
    _command_buffer: Id,
    encoder: Id,
    _options: u64,
    batch: u64,
    m: u64,
    n: u64,
    k: u64,
    alpha: f64,
    beta: f64,
    a: Id,
    a_info: *const MatrixInfo,
    b: Id,
    b_info: *const MatrixInfo,
    c: Id,
    c_info: *const MatrixInfo,
    predication_buffer: Id,
    _predication_offset: u64,
) -> isize {
    unsafe {
        if encoder.is_null() || a_info.is_null() || b_info.is_null() || c_info.is_null() {
            return 1;
        }
        let (ai, bi, ci) = (*a_info, *b_info, *c_info);

        let unsupported = if !predication_buffer.is_null() {
            Some("predicacion")
        } else if [ai.data_type, bi.data_type, ci.data_type]
            .iter()
            .any(|&t| t != MPS_DATATYPE_FLOAT32)
        {
            Some("tipo de dato distinto de float32")
        } else if !should_handle(graph, batch, st.trans_a, st.trans_b, m, n, k) {
            Some("MPS es mas rapido en este tamano")
        } else if [
            ai.offset,
            bi.offset,
            ci.offset,
            ai.row_bytes,
            bi.row_bytes,
            ci.row_bytes,
            ai.matrix_bytes,
            bi.matrix_bytes,
            ci.matrix_bytes,
        ]
        .iter()
        .any(|v| v % 4 != 0)
        {
            Some("alineacion")
        } else if m > u32::MAX as u64 || n > u32::MAX as u64 || k > u32::MAX as u64 {
            Some("dimensiones")
        } else {
            None
        };
        if let Some(why) = unsupported {
            plog!("gemm M={m} N={n} K={k} -> MPS interno ({why})");
            return 1;
        }

        let device: Id = msg!(Id; encoder, sel("device"));
        let kernel = match (st.trans_a, st.trans_b) {
            (false, false) => Kernel::GemmNN,
            (true, false) => Kernel::GemmTN,
            (false, true) => Kernel::GemmNT,
            (true, true) => Kernel::GemmTT,
        };
        let Some(pso) = pipeline(device, kernel) else {
            return 1;
        };

        let p = Params {
            m: m as u32,
            n: n as u32,
            k: k as u32,
            lda: (ai.row_bytes / 4) as u32,
            ldb: (bi.row_bytes / 4) as u32,
            ldc: (ci.row_bytes / 4) as u32,
            off_a: ai.offset / 4,
            off_b: bi.offset / 4,
            off_c: ci.offset / 4,
            stride_a: ai.matrix_bytes / 4,
            stride_b: bi.matrix_bytes / 4,
            stride_c: ci.matrix_bytes / 4,
            alpha: alpha as f32,
            beta: beta as f32,
        };

        msg!((); encoder, sel("setComputePipelineState:"), Id = pso);
        msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = a, u64 = 0, u64 = 0);
        msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = b, u64 = 0, u64 = 1);
        msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = c, u64 = 0, u64 = 2);
        msg!((); encoder, sel("setBytes:length:atIndex:"),
            *const c_void = &p as *const Params as *const c_void,
            u64 = std::mem::size_of::<Params>() as u64, u64 = 3);
        let groups = MTLSize {
            w: n.div_ceil(TILE),
            h: m.div_ceil(TILE),
            d: batch.max(1),
        };
        let threads = MTLSize { w: 16, h: 16, d: 1 };
        msg!((); encoder, sel("dispatchThreadgroups:threadsPerThreadgroup:"),
            MTLSize = groups, MTLSize = threads);
        plog!(
            "gemm M={m} N={n} K={k} lote={batch} tA={} tB={} -> PolarisPro",
            st.trans_a,
            st.trans_b
        );
        0
    }
}

pub(crate) unsafe fn install(device_class: Class) -> bool {
    let cls = objc::objc_allocateClassPair(class("NSObject"), c"PolarisMPSGemm".as_ptr(), 0);
    if cls.is_null() {
        return false;
    }
    objc::class_addMethod(
        cls,
        sel(ENCODE_SEL),
        encode as Imp,
        c"q@:@@QQQQQdd@^v@^v@^v@Q".as_ptr(),
    );
    objc::class_addMethod(
        cls,
        sel(ENCODE_T_SEL),
        encode_t as Imp,
        c"q@:@@QQQQQdd@^v@^v@^v@Qcc".as_ptr(),
    );
    objc::objc_registerClassPair(cls);
    GEMM_CLASS = cls;
    objc::class_addMethod(
        device_class,
        sel(NEW_SEL),
        new_matrix_multiplication as Imp,
        c"@@:ccQQQdd".as_ptr(),
    ) != 0
}
