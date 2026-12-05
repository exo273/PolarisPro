// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Convolucion clasica: -[MTLDevice newCNNConvolutionWithDescriptor:convolutionData:]
//
// La usa MPSCNNConvolution (MPSImage, texturas). Lo que entrega MPS (medido en Tahoe
// 26.7.3 con research/probes/cnnplug.m):
// - el objeto plugin debe heredar de `MPSExternalCNNUnary` (MPSNeuralNetwork, no
//   publica): su `encodeWithFilter:` traduce la llamada de MPS a `encodeBatch...`;
// - `convolutionData`: tipo de los pesos (float16 aunque la fuente de float32), pesos
//   en [K][kH][kW][C] y bias float32;
// - en el encode, un arreglo con una textura por imagen y `SourceInfo`/`DestInfo`.
// MPS solo usa este plugin con `MPS_ALLOW_ALL_PLUGINS=1`; `lib.rs` lo pone al cargar
// si `POLARIS_MPS_CNN=1`.
//
// OJO: a diferencia del GEMM, si el encode devuelve != 0 MPS NO usa su kernel: la
// salida queda sin escribir (medido con tools/cnn-check.m). Todo lo que no se
// soporte hay que rechazarlo al crear el objeto (devolviendo nil).
// edgeMode: el kernel de Apple trata clamp igual que zero (medido), y este tambien.
//
// Camino: solo se acepta 3x3, stride 1, dilatacion 1, C y K >= 128 y K*C <= 65536.
// Se usa el Winograd fusionado de wino.metal leyendo y escribiendo las texturas
// directamente (polaris_wino_fused_tex), con bias y ReLU al escribir; U sale de la cache
// de conv.rs. El kernel directo (polaris_cnn_conv) solo queda de respaldo para lo que
// el Winograd rechace al codificar, porque ahi ya no se puede devolver a MPS.
// POLARIS_MPS_WINO_ALL=1 acepta tambien C o K < 128 y K*C > 65536 (para medir).

use crate::conv::{self, ConvState, NDArrayInfo, Padding, WinoArgs};
use crate::objc::{self, class, sel, Class, Id, Imp, Sel};
use crate::{is_polaris, msg, pipeline, plog, Kernel, MTLSize, MPS_DATATYPE_FLOAT32 as F32};
use std::ffi::{c_void, CString};
use std::sync::OnceLock;

pub(crate) const SRC: &str = include_str!("cnn.metal");

const NEW_SEL: &str = "newCNNConvolutionWithDescriptor:convolutionData:";
const ENCODE_SEL: &str = "encodeBatchToCommandBuffer:computeCommandEncoder:options:pluginOptions:sourceTextures:sourceInfo:destinationTextures:destinationInfo:predicationBuffer:predicationOffset:";
const IVAR: &str = "polaris_state";

const MPS_DATATYPE_FLOAT16: u32 = 0x1000_0010;
const MTL_TEXTURE_TYPE_2D_ARRAY: u64 = 3;
const MTL_STORAGE_SHARED: u64 = 0;
/// Debe coincidir con OUT_SLICES de cnn.metal.
const OUT_SLICES: u32 = 1;
/// FK y FT de polaris_wino_fused_tex (wino.metal).
const WINO_TILE: u64 = 32;
/// WTEX_N de wino.metal: imagenes por despacho.
const WTEX_N: u64 = 8;

#[repr(C)]
#[derive(Clone, Copy)]
struct NSRange {
    location: u64,
    length: u64,
}

/// `MPSPluginCNNConvolutionData` = {I, i, I, ^v, ^f, ^f, ^^{BN}}.
#[repr(C)]
pub struct ConvData {
    pub weights_type: u32,
    pub unknown_b: i32,
    pub unknown_c: u32,
    pub weights: *const c_void,
    pub bias: *const f32,
    pub unknown_f: *const f32,
    pub batch_norm: *const c_void,
}

/// sourceInfo: {canales, ?, offset, ?, edgeMode, formato}.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SourceInfo {
    pub channels: u64,
    pub unknown_1: u64,
    pub offset: [i64; 3],
    pub unknown_offset: [i64; 3],
    pub edge_mode: u64,
    pub format: u64,
}

/// destinationInfo: {canales, ?, ?, clipRect.origin, clipRect.size (z = imagenes), formato}.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct DestInfo {
    pub channels: u64,
    pub unknown_1: u64,
    pub unknown_2: u64,
    pub origin: [u64; 3],
    pub size: [u64; 3],
    pub format: u64,
}

/// Debe coincidir con `struct CnnParams` de cnn.metal.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct CnnParams {
    src_w: i32,
    src_h: i32,
    c_slices: u32,
    k_slices: u32,
    kw: u32,
    kh: u32,
    stride_x: i32,
    stride_y: i32,
    dil_x: i32,
    dil_y: i32,
    off_x: i32,
    off_y: i32,
    clip_x: u32,
    clip_y: u32,
    out_w: u32,
    out_h: u32,
    relu: u32,
}

/// Debe coincidir con `struct CopyParams` de cnn.metal.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct CopyParams {
    w: u32,
    h: u32,
    c: u32,
    image: u32,
    clip_x: u32,
    clip_y: u32,
    relu: u32,
}

struct CnnState {
    c: u32,
    k: u32,
    kw: u32,
    kh: u32,
    stride: (u32, u32),
    dilation: (u32, u32),
    relu: bool,
    weights: Id, // MTLBuffer float4 [k_slices][kh][kw][c_slices*4]
    bias: Id,    // MTLBuffer float4 [k_slices]
    w_oihw: Id,  // MTLBuffer float32 OIHW para el Winograd
    wino: ConvState,
}

impl std::fmt::Debug for CnnState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "C={} K={} {}x{} stride={:?} dil={:?} relu={}",
            self.c, self.k, self.kh, self.kw, self.stride, self.dilation, self.relu
        )
    }
}

fn cnn_enabled() -> bool {
    matches!(std::env::var("POLARIS_MPS_CNN").as_deref(), Ok("1"))
}

/// Clase del plugin, creada al primer uso: MPSExternalCNNUnary existe recien cuando
/// se carga MPSNeuralNetwork.
fn plugin_class() -> Option<Class> {
    static CLS: OnceLock<usize> = OnceLock::new();
    let c = *CLS.get_or_init(|| unsafe {
        let base = class("MPSExternalCNNUnary");
        if base.is_null() {
            return 0;
        }
        let cls = objc::objc_allocateClassPair(base, c"PolarisMPSCNNConv".as_ptr(), 0);
        if cls.is_null() {
            return 0;
        }
        let name = CString::new(IVAR).unwrap();
        objc::class_addIvar(cls, name.as_ptr(), 8, 3, c"^v".as_ptr());
        objc::class_addMethod(
            cls,
            sel(ENCODE_SEL),
            encode as Imp,
            c"Q@:@@QQ@^v@^v@Q".as_ptr(),
        );
        objc::class_addMethod(cls, sel("dealloc"), cnn_dealloc as Imp, c"v@:".as_ptr());
        objc::objc_registerClassPair(cls);
        cls as usize
    });
    (c != 0).then_some(c as Class)
}

unsafe fn state_slot(obj: Id) -> *mut *mut CnnState {
    let name = CString::new(IVAR).unwrap();
    let ivar = objc::class_getInstanceVariable(objc::object_getClass(obj), name.as_ptr());
    (obj as *mut u8).offset(objc::ivar_getOffset(ivar)) as *mut *mut CnnState
}

fn f16_to_f32(h: u16) -> f32 {
    let sign = ((h >> 15) as u32) << 31;
    let exp = ((h >> 10) & 0x1f) as u32;
    let man = (h & 0x3ff) as u32;
    let bits = match (exp, man) {
        (0, 0) => sign,
        (0, m) => {
            // subnormal: normalizar
            let mut e = 127 - 15 + 1;
            let mut m = m;
            while m & 0x400 == 0 {
                m <<= 1;
                e -= 1;
            }
            sign | (e << 23) | ((m & 0x3ff) << 13)
        }
        (0x1f, m) => sign | 0x7f80_0000 | (m << 13),
        (e, m) => sign | ((e + 127 - 15) << 23) | (m << 13),
    };
    f32::from_bits(bits)
}

unsafe fn new_shared(device: Id, data: &[f32]) -> Option<Id> {
    let len = (data.len().max(1) * 4) as u64;
    let b: Id = msg!(Id; device, sel("newBufferWithBytes:length:options:"),
        *const c_void = data.as_ptr() as *const c_void, u64 = len, u64 = MTL_STORAGE_SHARED);
    (!b.is_null()).then_some(b)
}

unsafe fn uint(obj: Id, key: &str) -> u64 {
    msg!(u64; obj, sel(key))
}

unsafe fn flag(obj: Id, key: &str) -> bool {
    msg!(i8; obj, sel(key)) != 0
}

/// Devuelve por que no se soporta, o None.
unsafe fn unsupported(desc: Id, data: *const ConvData) -> Option<&'static str> {
    if data.is_null() || (*data).weights.is_null() {
        return Some("sin pesos");
    }
    let d = &*data;
    if d.weights_type != MPS_DATATYPE_FLOAT16 && d.weights_type != F32 {
        return Some("pesos que no son float16/float32");
    }
    if d.unknown_b != 0 || d.unknown_c != 0 || !d.unknown_f.is_null() || !d.batch_norm.is_null() {
        return Some("campos de convolutionData no medidos (batch norm u otros)");
    }
    // Con 4 canales o menos MPSImage usa texture2d, no texture2d_array.
    if uint(desc, "inputFeatureChannels") <= 4 || uint(desc, "outputFeatureChannels") <= 4 {
        return Some("4 canales o menos (textura 2D)");
    }
    if uint(desc, "groups") != 1 || uint(desc, "channelMultiplier") != 0 {
        return Some("grupos o depthwise");
    }
    if uint(desc, "subPixelScaleFactor") != 1
        || flag(desc, "isFullyConnected")
        || flag(desc, "isConvolutionTranspose")
    {
        return Some("subpixel, fully connected o transpuesta");
    }
    // Solo donde el Winograd empata o gana a Apple; lo demas lo hace MPS.
    let wino_all = std::env::var_os("POLARIS_MPS_WINO_ALL").is_some();
    let (c, k) = (
        uint(desc, "inputFeatureChannels"),
        uint(desc, "outputFeatureChannels"),
    );
    if uint(desc, "kernelWidth") != 3
        || uint(desc, "kernelHeight") != 3
        || uint(desc, "strideInPixelsX") != 1
        || uint(desc, "strideInPixelsY") != 1
        || uint(desc, "dilationRateX") != 1
        || uint(desc, "dilationRateY") != 1
    {
        return Some("no es 3x3 stride 1 (Apple gana)");
    }
    if !wino_all && (c < 128 || k < 128) {
        return Some("C o K < 128 (Apple gana)");
    }
    if !wino_all && c * k > 65536 {
        return Some("K*C > 65536 (U no cabe en L2)");
    }
    let neuron: Id = msg!(Id; desc, sel("fusedNeuronDescriptor"));
    if !neuron.is_null() {
        let kind: i32 = msg!(i32; neuron, sel("neuronType"));
        let a: f32 = msg!(f32; neuron, sel("a"));
        // MPSCNNNeuronTypeNone = 0, ReLU = 1 (a = pendiente negativa)
        if !(kind == 0 || (kind == 1 && a == 0.0)) {
            return Some("neurona fusionada distinta de ReLU");
        }
    }
    None
}

extern "C" fn new_cnn(device: Id, _cmd: Sel, desc: Id, data: *const ConvData) -> Id {
    unsafe {
        if !cnn_enabled() || desc.is_null() || !is_polaris(device) {
            return std::ptr::null_mut();
        }
        if pipeline(device, Kernel::CnnConv).is_none() {
            return std::ptr::null_mut();
        }
        let Some(cls) = plugin_class() else {
            plog!("cnn: no existe MPSExternalCNNUnary");
            return std::ptr::null_mut();
        };
        if let Some(why) = unsupported(desc, data) {
            plog!("cnn -> MPS interno ({why})");
            return std::ptr::null_mut();
        }
        let d = &*data;
        let (kw, kh) = (
            uint(desc, "kernelWidth") as u32,
            uint(desc, "kernelHeight") as u32,
        );
        let (c, k) = (
            uint(desc, "inputFeatureChannels") as u32,
            uint(desc, "outputFeatureChannels") as u32,
        );
        let neuron: Id = msg!(Id; desc, sel("fusedNeuronDescriptor"));
        let relu = !neuron.is_null() && msg!(i32; neuron, sel("neuronType")) == 1;
        let (cs, ks) = (c.div_ceil(4) as usize, k.div_ceil(4) as usize);
        let (kwu, khu, cu, ku) = (kw as usize, kh as usize, c as usize, k as usize);

        // [K][kH][kW][C] -> float4 [k/4][kH][kW][C*4], canal de salida en .xyzw
        let n = ku * khu * kwu * cu;
        let read = |i: usize| -> f32 {
            if d.weights_type == MPS_DATATYPE_FLOAT16 {
                f16_to_f32(*(d.weights as *const u16).add(i))
            } else {
                *(d.weights as *const f32).add(i)
            }
        };
        let mut w = vec![0f32; ks * khu * kwu * cs * 4 * 4];
        for i in 0..n {
            let ci = i % cu;
            let kx = (i / cu) % kwu;
            let ky = (i / (cu * kwu)) % khu;
            let ko = i / (cu * kwu * khu);
            let base = (((ko / 4) * khu + ky) * kwu + kx) * cs * 4 + ci;
            w[base * 4 + ko % 4] = read(i);
        }
        // OIHW float32 para el Winograd: [K][C][kH][kW]
        let mut oihw = vec![0f32; n];
        for i in 0..n {
            let ci = i % cu;
            let kx = (i / cu) % kwu;
            let ky = (i / (cu * kwu)) % khu;
            let ko = i / (cu * kwu * khu);
            oihw[((ko * cu + ci) * khu + ky) * kwu + kx] = read(i);
        }
        let mut b = vec![0f32; ks * 4];
        if !d.bias.is_null() {
            b[..ku].copy_from_slice(std::slice::from_raw_parts(d.bias, ku));
        }
        let (Some(wbuf), Some(bbuf), Some(obuf)) = (
            new_shared(device, &w),
            new_shared(device, &b),
            new_shared(device, &oihw),
        ) else {
            return std::ptr::null_mut();
        };
        let state = Box::new(CnnState {
            c,
            k,
            kw,
            kh,
            stride: (
                uint(desc, "strideInPixelsX") as u32,
                uint(desc, "strideInPixelsY") as u32,
            ),
            dilation: (
                uint(desc, "dilationRateX") as u32,
                uint(desc, "dilationRateY") as u32,
            ),
            relu,
            weights: wbuf,
            bias: bbuf,
            w_oihw: obuf,
            wino: conv::wino_state(),
        });
        let obj: Id = msg!(Id; cls, sel("alloc"));
        let obj: Id = msg!(Id; obj, sel("initWithDevice:"), Id = device);
        if obj.is_null() {
            objc::objc_release(wbuf);
            objc::objc_release(bbuf);
            objc::objc_release(obuf);
            return std::ptr::null_mut();
        }
        plog!("cnn creado {state:?}");
        *state_slot(obj) = Box::into_raw(state);
        obj
    }
}

#[allow(clippy::too_many_arguments)]
extern "C" fn encode(
    this: Id,
    _cmd: Sel,
    command_buffer: Id,
    encoder: Id,
    _options: u64,
    _plugin_options: u64,
    sources: Id,
    si: *const SourceInfo,
    dests: Id,
    di: *const DestInfo,
    predication: Id,
    _predication_offset: u64,
) -> u64 {
    unsafe {
        let st = *state_slot(this);
        if st.is_null() || encoder.is_null() || si.is_null() || di.is_null() {
            return 1;
        }
        let (st, si, di) = (&mut *st, *si, *di);
        let images = di.size[2];
        let count_src: u64 = msg!(u64; sources, sel("count"));
        let count_dst: u64 = msg!(u64; dests, sel("count"));
        let why = if !predication.is_null() {
            Some("predicacion")
        } else if count_src != images || count_dst != images {
            Some("numero de imagenes")
        } else if si.channels != st.c as u64 || di.channels != st.k as u64 {
            Some("canales")
        } else if si.unknown_1 != 1
            || di.unknown_1 != 1
            || di.unknown_2 != 0
            || si.unknown_offset != [0; 3]
        {
            Some("campos de info no medidos")
        } else if si.edge_mode > 1 {
            Some("edgeMode desconocido")
        // Ninguno de estos casos se vio en las pruebas; si pasa, la salida queda mal
        // (ver arriba) y el log lo dice.
        } else {
            None
        };
        if let Some(why) = why {
            plog!("cnn -> MPS interno ({why}) {si:?} {di:?}");
            return 1;
        }
        let device: Id = msg!(Id; encoder, sel("device"));
        let Some(pso) = pipeline(device, Kernel::CnnConv) else {
            return 1;
        };
        // Comprobar todas las texturas antes de codificar nada.
        for i in 0..images {
            let s: Id = msg!(Id; sources, sel("objectAtIndex:"), u64 = i);
            let d: Id = msg!(Id; dests, sel("objectAtIndex:"), u64 = i);
            if msg!(u64; s, sel("textureType")) != MTL_TEXTURE_TYPE_2D_ARRAY
                || msg!(u64; d, sel("textureType")) != MTL_TEXTURE_TYPE_2D_ARRAY
            {
                plog!("cnn -> MPS interno (textura 2D: 4 canales o menos)");
                return 1;
            }
        }
        match encode_winograd(st, command_buffer, encoder, sources, dests, &si, &di) {
            Ok(()) => {
                plog!(
                    "cnn {st:?} -> PolarisPro Winograd ({images} imagen(es) {}x{})",
                    di.size[0],
                    di.size[1]
                );
                return 0;
            }
            Err(why) => plog!("cnn: Winograd no aplica ({why}); kernel directo"),
        }
        let s0: Id = msg!(Id; sources, sel("objectAtIndex:"), u64 = 0);
        let prm = CnnParams {
            src_w: msg!(u64; s0, sel("width")) as i32,
            src_h: msg!(u64; s0, sel("height")) as i32,
            c_slices: st.c.div_ceil(4),
            k_slices: st.k.div_ceil(4),
            kw: st.kw,
            kh: st.kh,
            stride_x: st.stride.0 as i32,
            stride_y: st.stride.1 as i32,
            dil_x: st.dilation.0 as i32,
            dil_y: st.dilation.1 as i32,
            off_x: si.offset[0] as i32,
            off_y: si.offset[1] as i32,
            clip_x: di.origin[0] as u32,
            clip_y: di.origin[1] as u32,
            out_w: di.size[0] as u32,
            out_h: di.size[1] as u32,
            relu: st.relu as u32,
        };
        msg!((); encoder, sel("setComputePipelineState:"), Id = pso);
        msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = st.weights, u64 = 0, u64 = 0);
        msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = st.bias, u64 = 0, u64 = 1);
        msg!((); encoder, sel("setBytes:length:atIndex:"),
            *const c_void = &prm as *const CnnParams as *const c_void,
            u64 = std::mem::size_of::<CnnParams>() as u64, u64 = 2);
        for i in 0..images {
            let s: Id = msg!(Id; sources, sel("objectAtIndex:"), u64 = i);
            let d: Id = msg!(Id; dests, sel("objectAtIndex:"), u64 = i);
            msg!((); encoder, sel("setTexture:atIndex:"), Id = s, u64 = 0);
            msg!((); encoder, sel("setTexture:atIndex:"), Id = d, u64 = 1);
            msg!((); encoder, sel("dispatchThreads:threadsPerThreadgroup:"),
                MTLSize = MTLSize {
                    w: prm.out_w as u64,
                    h: prm.out_h as u64,
                    d: prm.k_slices.div_ceil(OUT_SLICES) as u64
                },
                MTLSize = MTLSize { w: 8, h: 8, d: 1 });
        }
        plog!(
            "cnn C={} K={} {}x{} s={:?} -> PolarisPro ({images} imagen(es) {}x{})",
            st.c,
            st.k,
            st.kh,
            st.kw,
            st.stride,
            prm.out_w,
            prm.out_h
        );
        0
    }
}

fn packed_info(dims: [u32; 4]) -> NDArrayInfo {
    let [w, h, c, _] = dims;
    NDArrayInfo {
        offset: 0,
        dims,
        strides: [4, 4 * w, 4 * w * h, 4 * w * h * c],
        data_type: F32,
    }
}

/// Debe coincidir con `struct WinoTexOut` de wino.metal.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct WinoTexOut {
    clip_x: u32,
    clip_y: u32,
    k_slices: u32,
    relu: u32,
}

/// Winograd F(2x2,3x3) directo sobre las texturas (polaris_wino_fused_tex), con U de la
/// cache de conv.rs. Un despacho por imagen. Devuelve Err sin codificar nada que escriba
/// la salida si no se puede.
unsafe fn encode_winograd(
    st: &mut CnnState,
    command_buffer: Id,
    encoder: Id,
    sources: Id,
    dests: Id,
    si: &SourceInfo,
    di: &DestInfo,
) -> Result<(), &'static str> {
    let device: Id = msg!(Id; encoder, sel("device"));
    // Por defecto la entrada se copia a un buffer NCHW float32 (lectura rapida) y la
    // salida va directa a la textura. POLARIS_MPS_CNN_TEXIN=1 lee la textura directo.
    let tex_in = std::env::var_os("POLARIS_MPS_CNN_TEXIN").is_some();
    let kernel = if tex_in {
        Kernel::WinoFusedTex
    } else {
        Kernel::WinoFusedBuf2Tex
    };
    let (Some(pso), Some(to_nchw)) = (
        pipeline(device, kernel),
        pipeline(device, Kernel::CnnToNchw),
    ) else {
        return Err("kernel de Winograd sobre texturas no disponible");
    };
    // U vive en la cache por cola: el command buffer tiene que retenerla.
    if command_buffer.is_null() || msg!(i8; command_buffer, sel("retainedReferences")) == 0 {
        return Err("command buffer sin retainedReferences");
    }
    // El centro del filtro cae en x + offset; el Winograd usa relleno = 1 - offset.
    let (pl, pt) = (1 - si.offset[0], 1 - si.offset[1]);
    if !(0..=2).contains(&pl) || !(0..=2).contains(&pt) {
        return Err("offset fuera de lo que soporta el Winograd");
    }
    let images = di.size[2];
    let s0: Id = msg!(Id; sources, sel("objectAtIndex:"), u64 = 0);
    let (w_in, h_in) = (
        msg!(u64; s0, sel("width")) as u32,
        msg!(u64; s0, sel("height")) as u32,
    );
    let (q, p) = (di.size[0] as u32, di.size[1] as u32);
    // Buffer de entrada NCHW (solo en el camino hibrido). Lo retiene el command buffer.
    let plane_x = w_in as u64 * h_in as u64 * st.c as u64;
    let x_buf = if tex_in {
        std::ptr::null_mut()
    } else {
        let Some(x) = conv::new_private(device, 4 * plane_x * images) else {
            return Err("sin memoria para el buffer de entrada");
        };
        msg!((); encoder, sel("setComputePipelineState:"), Id = to_nchw);
        msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = x, u64 = 0, u64 = 0);
        for i in 0..images {
            let cp = CopyParams {
                w: w_in,
                h: h_in,
                c: st.c,
                image: i as u32,
                ..Default::default()
            };
            let s: Id = msg!(Id; sources, sel("objectAtIndex:"), u64 = i);
            msg!((); encoder, sel("setTexture:atIndex:"), Id = s, u64 = 0);
            msg!((); encoder, sel("setBytes:length:atIndex:"),
                *const c_void = &cp as *const CopyParams as *const c_void,
                u64 = std::mem::size_of::<CopyParams>() as u64, u64 = 1);
            msg!((); encoder, sel("dispatchThreads:threadsPerThreadgroup:"),
                MTLSize = MTLSize { w: w_in as u64, h: h_in as u64, d: st.c.div_ceil(4) as u64 },
                MTLSize = MTLSize { w: 8, h: 8, d: 1 });
        }
        // MTLBarrierScopeBuffers | Textures
        msg!((); encoder, sel("memoryBarrierWithScope:"), u64 = 3);
        x
    };
    let args = WinoArgs {
        state: &mut st.wino,
        queue: msg!(Id; command_buffer, sel("commandQueue")),
        retained: true,
        // x e y no se usan: la entrada y la salida son texturas.
        x: std::ptr::null_mut(),
        w: st.w_oihw,
        y: std::ptr::null_mut(),
        xi: packed_info([w_in, h_in, st.c, 1]),
        wi: packed_info([3, 3, st.c, st.k]),
        yi: packed_info([q, p, st.k, 1]),
        pad: Padding {
            left: pl,
            right: 0,
            top: pt,
            bottom: 0,
        },
        n: 1,
        c: st.c,
        h: h_in,
        w_in,
        k: st.k,
        p,
        q,
    };
    let out = WinoTexOut {
        clip_x: di.origin[0] as u32,
        clip_y: di.origin[1] as u32,
        k_slices: st.k.div_ceil(4),
        relu: st.relu as u32,
    };
    let bias = st.bias;
    let result = conv::encode_winograd_with(device, encoder, &args, true, &mut |u, wp| {
        msg!((); encoder, sel("setComputePipelineState:"), Id = pso);
        msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = u, u64 = 0, u64 = 0);
        msg!((); encoder, sel("setBytes:length:atIndex:"),
            *const c_void = wp as *const conv::WinoParams as *const c_void,
            u64 = std::mem::size_of::<conv::WinoParams>() as u64, u64 = 1);
        msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = bias, u64 = 0, u64 = 2);
        msg!((); encoder, sel("setBytes:length:atIndex:"),
            *const c_void = &out as *const WinoTexOut as *const c_void,
            u64 = std::mem::size_of::<WinoTexOut>() as u64, u64 = 3);
        if !x_buf.is_null() {
            msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = x_buf, u64 = 0, u64 = 4);
        }
        // Hasta WTEX_N imagenes por despacho (arreglos de texturas en el kernel).
        let mut i = 0;
        while i < images {
            let g = (images - i).min(WTEX_N);
            let mut texs: [Id; 2 * WTEX_N as usize] = [std::ptr::null_mut(); 2 * WTEX_N as usize];
            for j in 0..WTEX_N {
                // los huecos repiten la ultima imagen: no se leen ni se escriben
                let idx = i + j.min(g - 1);
                texs[j as usize] = msg!(Id; sources, sel("objectAtIndex:"), u64 = idx);
                texs[(WTEX_N + j) as usize] = msg!(Id; dests, sel("objectAtIndex:"), u64 = idx);
            }
            msg!((); encoder, sel("setTextures:withRange:"),
                *const Id = texs.as_ptr(), NSRange = NSRange { location: 0, length: 2 * WTEX_N });
            let mut wpg = *wp;
            wpg.t = (g as u32) * wp.tiles_per_img;
            wpg.off_x = i * plane_x;
            wpg.stride_x = plane_x;
            msg!((); encoder, sel("setBytes:length:atIndex:"),
                *const c_void = &wpg as *const conv::WinoParams as *const c_void,
                u64 = std::mem::size_of::<conv::WinoParams>() as u64, u64 = 1);
            let groups = MTLSize {
                w: (wpg.t as u64).div_ceil(WINO_TILE),
                h: (wp.k as u64).div_ceil(WINO_TILE),
                d: 1,
            };
            msg!((); encoder, sel("dispatchThreadgroups:threadsPerThreadgroup:"),
                MTLSize = groups, MTLSize = MTLSize { w: 256, h: 1, d: 1 });
            i += g;
        }
    });
    if !x_buf.is_null() {
        objc::objc_release(x_buf);
    }
    result
}

extern "C" fn cnn_dealloc(this: Id, cmd: Sel) {
    unsafe {
        let slot = state_slot(this);
        if !(*slot).is_null() {
            let mut st = Box::from_raw(*slot);
            conv::free_cache(&mut st.wino);
            objc::objc_release(st.weights);
            objc::objc_release(st.bias);
            objc::objc_release(st.w_oihw);
            *slot = std::ptr::null_mut();
        }
        #[repr(C)]
        struct ObjcSuper {
            receiver: Id,
            super_class: Class,
        }
        let sup = ObjcSuper {
            receiver: this,
            super_class: objc::class_getSuperclass(objc::object_getClass(this)),
        };
        let f: unsafe extern "C" fn(*const ObjcSuper, Sel) =
            std::mem::transmute(objc::objc_msgSendSuper as *const c_void);
        f(&sup, cmd);
    }
}

pub(crate) unsafe fn install(device_class: Class) -> bool {
    objc::class_addMethod(
        device_class,
        sel(NEW_SEL),
        new_cnn as Imp,
        c"@@:@^v".as_ptr(),
    ) != 0
}

#[cfg(test)]
mod tests {
    use super::f16_to_f32;

    #[test]
    fn half_to_float() {
        assert_eq!(f16_to_f32(0x3c00), 1.0);
        assert_eq!(f16_to_f32(0xc000), -2.0);
        assert_eq!(f16_to_f32(0x0000), 0.0);
        assert_eq!(f16_to_f32(0x7bff), 65504.0);
        assert_eq!(f16_to_f32(0x0001), 2f32.powi(-24)); // subnormal más chico
        assert!(f16_to_f32(0x7c00).is_infinite());
    }
}
