// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// polaris-mps: plugin MPS para AMD Polaris (gfx803).
//
// MetalPerformanceShaders usa kernels del driver si el MTLDevice responde a
// ciertos metodos y su nombre contiene "AMD". El driver Bronze de Polaris no los
// implementa; esta libreria los agrega al cargarse (DYLD_INSERT_LIBRARIES):
//
// - `newMatrixMultiplicationWithTransposeLeft:...` -> GEMM fp32 (gemm.rs)
// - `newNDArrayConvolution2DWithDescriptor:`       -> convolucion 2D fp32 (conv.rs)
// - `newCNNConvolutionWithDescriptor:convolutionData:` -> MPSCNNConvolution (cnn.rs)
//
// Si un caso no esta soportado el plugin devuelve != 0 y MPS usa su implementacion.
// Desactivar: POLARIS_MPS_DISABLE=1. Log: POLARIS_MPS_LOG=1.

mod cnn;
mod conv;
mod gemm;
mod objc;

use objc::{class, describe, sel, Class, Id};
use std::collections::HashMap;
use std::ffi::CStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

pub(crate) const MPS_DATATYPE_FLOAT32: u32 = 0x1000_0020;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct MTLSize {
    pub w: u64,
    pub h: u64,
    pub d: u64,
}

/// Kernels compilados por dispositivo.
#[derive(Clone, Copy)]
pub(crate) enum Kernel {
    GemmNN = 0,
    GemmTN = 1,
    GemmNT = 2,
    GemmTT = 3,
    Conv2d = 4,
    WinoFilterT = 5,
    WinoFused = 6,
    WinoFill = 7,
    WinoSnapCheck = 8,
    CnnConv = 9,
    WinoFusedTex = 10,
    WinoFusedBuf2Tex = 11,
    CnnToNchw = 12,
}

const NKERNELS: usize = 13;
const KERNELS: [(&str, &str); NKERNELS] = [
    (gemm::SRC, "polaris_sgemm_nn"),
    (gemm::SRC, "polaris_sgemm_tn"),
    (gemm::SRC, "polaris_sgemm_nt"),
    (gemm::SRC, "polaris_sgemm_tt"),
    (conv::SRC, "polaris_conv2d_nchw"),
    (conv::WINO_SRC, "polaris_wino_filter_t"),
    (conv::WINO_SRC, "polaris_wino_fused"),
    (conv::WINO_SRC, "polaris_wino_fill"),
    (conv::WINO_SRC, "polaris_wino_snap_check"),
    (cnn::SRC, "polaris_cnn_conv"),
    (conv::WINO_SRC, "polaris_wino_fused_tex"),
    (conv::WINO_SRC, "polaris_wino_fused_buf2tex"),
    (cnn::SRC, "polaris_cnn_tex_to_nchw"),
];

struct Pipelines([usize; NKERNELS]); // Id como usize para Send

static PIPELINES: OnceLock<Mutex<HashMap<usize, Option<Pipelines>>>> = OnceLock::new();
static INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) fn log_enabled() -> bool {
    static L: OnceLock<bool> = OnceLock::new();
    *L.get_or_init(|| std::env::var_os("POLARIS_MPS_LOG").is_some())
}

#[macro_export]
macro_rules! plog {
    ($($t:tt)*) => { if $crate::log_enabled() { eprintln!("[polaris-mps] {}", format!($($t)*)); } };
}

pub(crate) fn env_u64(name: &str) -> Option<u64> {
    std::env::var(name).ok().and_then(|s| s.parse().ok())
}

/// Solo se actua en el dispositivo Metal de Polaris.
pub(crate) unsafe fn is_polaris(device: Id) -> bool {
    objc::class_name_of(device) == "BronzeMtlDevice"
}

/// Pipeline de un kernel; compila todos la primera vez para cada dispositivo.
pub(crate) unsafe fn pipeline(device: Id, k: Kernel) -> Option<Id> {
    let map = PIPELINES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = map.lock().ok()?;
    let entry = map
        .entry(device as usize)
        .or_insert_with(|| compile_all(device));
    entry.as_ref().map(|p| p.0[k as usize] as Id)
}

unsafe fn compile_all(device: Id) -> Option<Pipelines> {
    let mut out = [0usize; NKERNELS];
    let mut libs: Vec<(&str, Id)> = Vec::new();
    for (i, (src, name)) in KERNELS.iter().enumerate() {
        let lib = match libs.iter().find(|(s, _)| std::ptr::eq(*s, *src)) {
            Some((_, l)) => *l,
            None => {
                let mut err: Id = std::ptr::null_mut();
                let l: Id = msg!(Id; device, sel("newLibraryWithSource:options:error:"),
                    Id = objc::nsstring(src), Id = std::ptr::null_mut(), *mut Id = &mut err);
                if l.is_null() {
                    plog!("no compila el kernel {name}: {}", describe(err));
                    return None;
                }
                libs.push((src, l));
                l
            }
        };
        let f: Id = msg!(Id; lib, sel("newFunctionWithName:"), Id = objc::nsstring(name));
        if f.is_null() {
            plog!("falta la funcion {name}");
            return None;
        }
        let mut err: Id = std::ptr::null_mut();
        let pso: Id = msg!(Id; device, sel("newComputePipelineStateWithFunction:error:"),
            Id = f, *mut Id = &mut err);
        objc::objc_release(f);
        if pso.is_null() {
            plog!("no se pudo crear el pipeline {name}: {}", describe(err));
            return None;
        }
        out[i] = pso as usize;
    }
    for (_, l) in libs {
        objc::objc_release(l);
    }
    plog!("kernels compilados para {}", objc::class_name_of(device));
    Some(Pipelines(out))
}

/// Instala los metodos en la clase de dispositivo indicada. Devuelve true si quedaron instalados.
unsafe fn install_into(device_class: Class) -> bool {
    if device_class.is_null() || INSTALLED.swap(true, Ordering::SeqCst) {
        return false;
    }
    let g = gemm::install(device_class);
    let c = conv::install(device_class);
    let n = cnn::install(device_class);
    plog!(
        "instalado en {}: gemm={g} conv={c} cnn={n}",
        CStr::from_ptr(objc::class_getName(device_class)).to_string_lossy()
    );
    g || c || n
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
    // MPS solo usa el plugin de MPSCNNConvolution con MPS_ALLOW_ALL_PLUGINS=1, y lo lee
    // tarde (medido): basta con ponerlo aqui. Solo cambia algo para los selectores que
    // el dispositivo responde, que son los de esta libreria.
    if matches!(std::env::var("POLARIS_MPS_CNN").as_deref(), Ok("1"))
        && std::env::var_os("MPS_ALLOW_ALL_PLUGINS").is_none()
    {
        std::env::set_var("MPS_ALLOW_ALL_PLUGINS", "1");
    }
    // MTLIOAccelDevice (Metal.framework, ya cargado) es la superclase de BronzeMtlDevice.
    // Agregar los metodos ahi evita esperar a que Metal cargue el driver y no tiene carreras.
    unsafe {
        install_into(class("MTLIOAccelDevice"));
    }
}

#[used]
#[link_section = "__DATA,__mod_init_func"]
static INIT: extern "C" fn() = init;
