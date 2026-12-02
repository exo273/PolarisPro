// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
//
// polaris-mps: plugin MPS para AMD Polaris (gfx803).
//
// MetalPerformanceShaders usa kernels del driver si el MTLDevice responde a
// `newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:resultColumns:interiorColumns:alpha:beta:`
// y su nombre contiene "AMD". El driver Bronze de Polaris no lo implementa;
// esta libreria lo agrega al cargarse (DYLD_INSERT_LIBRARIES) y codifica un GEMM
// fp32 con tiles en LDS.
// Desactivar en caliente: POLARIS_MPS_DISABLE=1. Log: POLARIS_MPS_LOG=1. Si un caso no esta soportado devuelve != 0 y MPS usa su
// implementacion interna.

mod objc;

use objc::{class, describe, sel, Class, Id, Imp, Sel};
use std::collections::HashMap;
use std::ffi::{c_void, CStr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

const GEMM_SRC: &str = include_str!("gemm.metal");
const MPS_DATATYPE_FLOAT32: u32 = 0x1000_0020;
const TILE: u64 = 128;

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

#[repr(C)]
#[derive(Clone, Copy)]
struct MTLSize {
    w: u64,
    h: u64,
    d: u64,
}

/// Estado guardado dentro de cada objeto plugin (ivars indexados).
#[repr(C)]
struct GemmState {
    trans_a: bool,
    trans_b: bool,
}

struct Pipelines([usize; 4]); // nn, tn, nt, tt (Id como usize para Send)

static PIPELINES: OnceLock<Mutex<HashMap<usize, Option<Pipelines>>>> = OnceLock::new();
static INSTALLED: AtomicBool = AtomicBool::new(false);
static mut GEMM_CLASS: Class = std::ptr::null_mut();

fn log_enabled() -> bool {
    static L: OnceLock<bool> = OnceLock::new();
    *L.get_or_init(|| std::env::var_os("POLARIS_MPS_LOG").is_some())
}

macro_rules! plog {
    ($($t:tt)*) => { if log_enabled() { eprintln!("[polaris-mps] {}", format!($($t)*)); } };
}

fn env_u64(name: &str) -> Option<u64> {
    std::env::var(name).ok().and_then(|s| s.parse().ok())
}

/// Decide si PolarisPro gana a MPS para este caso. Umbrales medidos en una RX 580
/// (Tahoe 26.7.3, Bronze de Monterey), ver docs/es/polaris-mps.md:
/// - NN: MPS gana hasta ~2048 y pierde desde 4096.
/// - TN: MPS gana hasta ~1024; desde 2048 cae (0,97 TFLOPS en 4096).
/// - NT: MPS rinde muy poco (0,07-0,38 TFLOPS); PolarisPro gana desde 512.
/// - TT: MPS llega a ~1 TFLOPS en 512; PolarisPro gana desde 1024.
///
/// `POLARIS_MPS_MIN_DIM` fuerza un umbral unico (0 = siempre PolarisPro).
fn should_handle(trans_a: bool, trans_b: bool, m: u64, n: u64, k: u64) -> bool {
    static FORCED: OnceLock<Option<u64>> = OnceLock::new();
    let size = m.min(n).min(k);
    if let Some(min) = *FORCED.get_or_init(|| env_u64("POLARIS_MPS_MIN_DIM")) {
        return size >= min;
    }
    let work = m * n * k;
    match (trans_a, trans_b) {
        (false, true) => size >= 384,
        (true, true) => size >= 768,
        (true, false) => work >= 1536 * 1536 * 1536,
        (false, false) => work >= 3072 * 3072 * 3072,
    }
}

/// Compila los cuatro kernels para un dispositivo (una vez por dispositivo).
unsafe fn pipelines_for(device: Id) -> Option<[Id; 4]> {
    let map = PIPELINES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = map.lock().ok()?;
    let entry = map.entry(device as usize).or_insert_with(|| {
        let src = objc::nsstring(GEMM_SRC);
        let mut err: Id = std::ptr::null_mut();
        let lib: Id = msg!(Id; device, sel("newLibraryWithSource:options:error:"),
            Id = src, Id = std::ptr::null_mut(), *mut Id = &mut err);
        if lib.is_null() {
            plog!("no compila gemm.metal: {}", describe(err));
            return None;
        }
        let mut out = [0usize; 4];
        for (i, name) in [
            "polaris_sgemm_nn",
            "polaris_sgemm_tn",
            "polaris_sgemm_nt",
            "polaris_sgemm_tt",
        ]
        .iter()
        .enumerate()
        {
            let f: Id = msg!(Id; lib, sel("newFunctionWithName:"), Id = objc::nsstring(name));
            if f.is_null() {
                plog!("falta la funcion {name}");
                return None;
            }
            let mut e2: Id = std::ptr::null_mut();
            let pso: Id = msg!(Id; device, sel("newComputePipelineStateWithFunction:error:"),
                Id = f, *mut Id = &mut e2);
            objc::objc_release(f);
            if pso.is_null() {
                plog!("no se pudo crear el pipeline {name}: {}", describe(e2));
                return None;
            }
            out[i] = pso as usize;
        }
        objc::objc_release(lib);
        plog!(
            "kernels GEMM compilados para {}",
            objc::class_name_of(device)
        );
        Some(Pipelines(out))
    });
    entry.as_ref().map(|p| p.0.map(|x| x as Id))
}

/// -[MTLDevice newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:resultColumns:interiorColumns:alpha:beta:]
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
        // El metodo lo heredan todos los dispositivos Metal; solo se actua en Polaris.
        if objc::class_name_of(device) != "BronzeMtlDevice" {
            return std::ptr::null_mut();
        }
        if pipelines_for(device).is_none() {
            return std::ptr::null_mut();
        }
        let obj = objc::class_createInstance(GEMM_CLASS, std::mem::size_of::<GemmState>());
        let st = objc::object_getIndexedIvars(obj) as *mut GemmState;
        st.write(GemmState {
            trans_a: trans_a != 0,
            trans_b: trans_b != 0,
        });
        plog!(
            "plugin creado tA={} tB={} M={m} N={n} K={k} alpha={alpha} beta={beta}",
            trans_a != 0,
            trans_b != 0
        );
        obj
    }
}

/// -[PolarisMPSGemm encodeToCommandBuffer:encoder:options:batchSize:resultRows:resultColumns:
///   interiorColumns:alpha:beta:A:aInfo:B:bInfo:C:cInfo:predicationBuffer:predicationOffset:]
/// Devuelve 0 si codifico el trabajo; cualquier otro valor hace que MPS use su kernel interno.
#[allow(clippy::too_many_arguments)]
extern "C" fn encode(
    this: Id,
    _cmd: Sel,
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
        let st = &*(objc::object_getIndexedIvars(this) as *const GemmState);

        // Casos no soportados: MPS sigue con su implementacion.
        let unsupported = if !predication_buffer.is_null() {
            Some("predicacion")
        } else if [ai.data_type, bi.data_type, ci.data_type]
            .iter()
            .any(|&t| t != MPS_DATATYPE_FLOAT32)
        {
            Some("tipo de dato distinto de float32")
        } else if !should_handle(st.trans_a, st.trans_b, m, n, k) {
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
            plog!("M={m} N={n} K={k} -> MPS interno ({why})");
            return 1;
        }

        let device: Id = msg!(Id; encoder, sel("device"));
        let Some(psos) = pipelines_for(device) else {
            return 1;
        };
        let pso = psos[(st.trans_a as usize) | ((st.trans_b as usize) << 1)];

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
            "M={m} N={n} K={k} lote={batch} tA={} tB={} -> PolarisPro",
            st.trans_a,
            st.trans_b
        );
        0
    }
}

const NEW_MM_SEL: &str =
    "newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:resultColumns:interiorColumns:alpha:beta:";
const ENCODE_SEL: &str = "encodeToCommandBuffer:encoder:options:batchSize:resultRows:resultColumns:interiorColumns:alpha:beta:A:aInfo:B:bInfo:C:cInfo:predicationBuffer:predicationOffset:";

/// Agrega el metodo a la clase de dispositivo indicada. Devuelve true si quedo instalado.
unsafe fn install_into(device_class: Class) -> bool {
    if device_class.is_null() || INSTALLED.swap(true, Ordering::SeqCst) {
        return false;
    }
    let gemm = objc::objc_allocateClassPair(class("NSObject"), c"PolarisMPSGemm".as_ptr(), 0);
    if gemm.is_null() {
        return false;
    }
    objc::class_addMethod(
        gemm,
        sel(ENCODE_SEL),
        encode as Imp,
        c"q@:@@QQQQQdd@^v@^v@^v@Q".as_ptr(),
    );
    objc::objc_registerClassPair(gemm);
    GEMM_CLASS = gemm;
    let ok = objc::class_addMethod(
        device_class,
        sel(NEW_MM_SEL),
        new_matrix_multiplication as Imp,
        c"@@:ccQQQdd".as_ptr(),
    );
    plog!(
        "instalado en {}: {}",
        CStr::from_ptr(objc::class_getName(device_class)).to_string_lossy(),
        ok != 0
    );
    ok != 0
}

/// API publica para instalar el plugin a mano desde otra libreria o app.
#[no_mangle]
pub extern "C" fn polaris_mps_install() -> bool {
    unsafe { install_into(class("MTLIOAccelDevice")) }
}

extern "C" fn init() {
    if std::env::var_os("POLARIS_MPS_DISABLE").is_some() {
        return;
    }
    // MTLIOAccelDevice (Metal.framework, ya cargado) es la superclase de BronzeMtlDevice.
    // Agregar el metodo ahi evita esperar a que Metal cargue el driver y no tiene carreras.
    unsafe {
        install_into(class("MTLIOAccelDevice"));
    }
}

#[used]
#[link_section = "__DATA,__mod_init_func"]
static INIT: extern "C" fn() = init;
