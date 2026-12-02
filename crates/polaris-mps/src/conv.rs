// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
//
// Convolucion 2D: -[MTLDevice newNDArrayConvolution2DWithDescriptor:]
//
// MPSGraph (y por lo tanto Core ML / PyTorch MPS) consulta este metodo para cada
// convolucion NCHW fp32. Lo que entrega MPS (medido en Tahoe 26.7.3):
// - descriptor `MPSPluginNDArrayConvolutionDescriptor`: kernelSizes, strides y
//   dilationRates (NSData con 3 u64: x, y, z), input/outputFeatureChannels, groups,
//   dataFormat (0 = NCHW) y weightsFormat (1 = OIHW).
// - en el encode, un `NDArrayInfo` por tensor y un `Padding` {izq, der, arriba, abajo}.
// MPS solo llama al plugin para 3x3 con stride y dilatacion 1, datos empaquetados y
// relleno simetrico; con `MPS_ALLOW_ALL_PLUGINS=1` tambien para 1x1 e imagenes chicas.

use crate::objc::{self, class, sel, Class, Id, Imp, Sel};
use crate::{is_polaris, msg, pipeline, plog, Kernel, MTLSize, MPS_DATATYPE_FLOAT32};
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

pub(crate) const SRC: &str = include_str!("conv.metal");
pub(crate) const WINO_SRC: &str = include_str!("wino.metal");
const TILE: u64 = 64; // debe coincidir con POLARIS_CONV(polaris_conv2d_nchw, 64)

const NEW_SEL: &str = "newNDArrayConvolution2DWithDescriptor:";
const ENCODE_SEL: &str = "encodeToCommandBuffer:encoder:options:pluginOptions:primaryBuffer:primaryInfo:secondaryBuffer:secondaryInfo:destinationBuffer:destinationInfo:padding:predicationBuffer:predicationOffset:";

static mut CONV_CLASS: Class = std::ptr::null_mut();

/// Tensor de 4 dimensiones tal como lo entrega MPS. Dimensiones de la mas interna a
/// la mas externa (NCHW: W, H, C, N) y pasos en bytes en el mismo orden.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct NDArrayInfo {
    pub offset: u64,
    pub dims: [u32; 4],
    pub strides: [u32; 4],
    pub data_type: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Padding {
    pub left: i64,
    pub right: i64,
    pub top: i64,
    pub bottom: i64,
}

/// Debe coincidir con `struct ConvParams` de conv.metal.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct ConvParams {
    c: u32,
    h: u32,
    w: u32,
    k: u32,
    p: u32,
    q: u32,
    r: u32,
    s: u32,
    sh: u32,
    sw: u32,
    dh: u32,
    dw: u32,
    pt: i32,
    pl: i32,
    crs: u32,
    pq: u32,
    off_x: u64,
    off_w: u64,
    off_y: u64,
    stride_x: u64,
    stride_y: u64,
}

/// Configuracion de la convolucion guardada en el objeto plugin.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct ConvState {
    kw: u32,
    kh: u32,
    stride_x: u32,
    stride_y: u32,
    dil_x: u32,
    dil_y: u32,
    groups: u32,
    data_format: u32,
    weights_format: u32,
}

/// `MPSPluginNDArrayConvolutionSizes` = {x, y, z} (24 bytes). En x86_64 un struct de
/// 24 bytes se devuelve en memoria: hay que usar objc_msgSend_stret.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Sizes3([u64; 3]);

unsafe fn sizes3(desc: Id, key: &str) -> Option<[u64; 3]> {
    let f: unsafe extern "C" fn(*mut Sizes3, Id, Sel) =
        std::mem::transmute(objc::objc_msgSend_stret as *const c_void);
    let mut out = Sizes3::default();
    f(&mut out, desc, sel(key));
    Some(out.0)
}

unsafe fn uint_prop(desc: Id, key: &str) -> u64 {
    msg!(u64; desc, sel(key))
}

extern "C" fn new_conv2d(device: Id, _cmd: Sel, desc: Id) -> Id {
    unsafe {
        if !conv_enabled() {
            return std::ptr::null_mut();
        }
        if desc.is_null() || !is_polaris(device) || pipeline(device, Kernel::Conv2d).is_none() {
            return std::ptr::null_mut();
        }
        let (Some(ks), Some(st), Some(dl)) = (
            sizes3(desc, "kernelSizes"),
            sizes3(desc, "strides"),
            sizes3(desc, "dilationRates"),
        ) else {
            return std::ptr::null_mut();
        };
        let state = ConvState {
            kw: ks[0] as u32,
            kh: ks[1] as u32,
            stride_x: st[0] as u32,
            stride_y: st[1] as u32,
            dil_x: dl[0] as u32,
            dil_y: dl[1] as u32,
            groups: uint_prop(desc, "groups") as u32,
            data_format: msg!(u32; desc, sel("dataFormat")),
            weights_format: msg!(u32; desc, sel("weightsFormat")),
        };
        let obj = objc::class_createInstance(CONV_CLASS, std::mem::size_of::<ConvState>());
        (objc::object_getIndexedIvars(obj) as *mut ConvState).write(state);
        plog!("conv creado {state:?}");
        obj
    }
}

fn packed(t: &NDArrayInfo) -> bool {
    let [w, h, c, _] = t.dims;
    t.strides[0] == 4
        && t.strides[1] == 4 * w
        && t.strides[2] == 4 * w * h
        && t.strides[3] == 4 * w * h * c
}

#[allow(clippy::too_many_arguments)]
extern "C" fn encode(
    this: Id,
    _cmd: Sel,
    command_buffer: Id,
    encoder: Id,
    _options: u64,
    _plugin_options: u64,
    x: Id,
    x_info: *const NDArrayInfo,
    w: Id,
    w_info: *const NDArrayInfo,
    y: Id,
    y_info: *const NDArrayInfo,
    padding: *const Padding,
    predication_buffer: Id,
    _predication_offset: u64,
) -> isize {
    unsafe {
        if encoder.is_null()
            || x_info.is_null()
            || w_info.is_null()
            || y_info.is_null()
            || padding.is_null()
        {
            return 1;
        }
        let st = *(objc::object_getIndexedIvars(this) as *const ConvState);
        let (xi, wi, yi, pad) = (*x_info, *w_info, *y_info, *padding);
        let [w_in, h_in, c_in, n] = xi.dims;
        let [s, r, c_w, k] = wi.dims;
        let [q, p, k_out, n_out] = yi.dims;

        let unsupported = if !predication_buffer.is_null() {
            Some("predicacion")
        } else if [xi.data_type, wi.data_type, yi.data_type]
            .iter()
            .any(|&t| t != MPS_DATATYPE_FLOAT32)
        {
            Some("tipo de dato distinto de float32")
        } else if st.data_format != 0 || st.weights_format != 1 || st.groups != 1 {
            Some("formato distinto de NCHW/OIHW o grupos")
        } else if c_w != c_in || k_out != k || n_out != n || s != st.kw || r != st.kh {
            Some("dimensiones inconsistentes")
        } else if !packed(&xi) || !packed(&wi) || !packed(&yi) {
            Some("tensores no empaquetados")
        } else if [xi.offset, wi.offset, yi.offset].iter().any(|o| o % 4 != 0) {
            Some("alineacion")
        } else if (c_in as u64) * (r as u64) * (s as u64) > u32::MAX as u64
            || (p as u64) * (q as u64) > u32::MAX as u64
        {
            Some("tamano")
        } else {
            None
        };
        if let Some(why) = unsupported {
            plog!("conv N={n} C={c_in} {h_in}x{w_in} K={k} {r}x{s} -> MPS interno ({why})");
            return 1;
        }

        let device: Id = msg!(Id; encoder, sel("device"));
        if r == 3
            && s == 3
            && st.stride_x == 1
            && st.stride_y == 1
            && st.dil_x == 1
            && st.dil_y == 1
            && pad.top >= 0
            && pad.left >= 0
            && pad.top <= 2
            && pad.left <= 2
        {
            let retained: bool = command_buffer.is_null()
                || msg!(i8; command_buffer, sel("retainedReferences")) != 0;
            plog!(
                "command buffer {} retainedReferences={retained}",
                objc::class_name_of(command_buffer)
            );
            let queue: Id = if command_buffer.is_null() {
                std::ptr::null_mut()
            } else {
                msg!(Id; command_buffer, sel("commandQueue"))
            };
            let args = WinoArgs {
                queue,
                retained,
                x,
                w,
                y,
                xi,
                wi,
                yi,
                pad,
                n,
                c: c_in,
                h: h_in,
                w_in,
                k,
                p,
                q,
            };
            return match encode_winograd(device, encoder, &args) {
                Ok(()) => {
                    plog!("conv N={n} C={c_in} {h_in}x{w_in} K={k} 3x3 pad=({},{},{},{}) -> PolarisPro Winograd F(2x2,3x3)",
                        pad.left, pad.right, pad.top, pad.bottom);
                    0
                }
                Err(why) => {
                    plog!("conv N={n} C={c_in} {h_in}x{w_in} K={k} 3x3 -> MPS interno ({why})");
                    1
                }
            };
        }
        let Some(pso) = pipeline(device, Kernel::Conv2d) else {
            return 1;
        };
        let prm = ConvParams {
            c: c_in,
            h: h_in,
            w: w_in,
            k,
            p,
            q,
            r,
            s,
            sh: st.stride_y,
            sw: st.stride_x,
            dh: st.dil_y,
            dw: st.dil_x,
            pt: pad.top as i32,
            pl: pad.left as i32,
            crs: c_in * r * s,
            pq: p * q,
            off_x: xi.offset / 4,
            off_w: wi.offset / 4,
            off_y: yi.offset / 4,
            stride_x: (xi.strides[3] / 4) as u64,
            stride_y: (yi.strides[3] / 4) as u64,
        };
        msg!((); encoder, sel("setComputePipelineState:"), Id = pso);
        msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = x, u64 = 0, u64 = 0);
        msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = w, u64 = 0, u64 = 1);
        msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = y, u64 = 0, u64 = 2);
        msg!((); encoder, sel("setBytes:length:atIndex:"),
            *const c_void = &prm as *const ConvParams as *const c_void,
            u64 = std::mem::size_of::<ConvParams>() as u64, u64 = 3);
        let groups = MTLSize {
            w: (prm.pq as u64).div_ceil(TILE),
            h: (k as u64).div_ceil(TILE),
            d: n.max(1) as u64,
        };
        let threads = MTLSize { w: 16, h: 16, d: 1 };
        msg!((); encoder, sel("dispatchThreadgroups:threadsPerThreadgroup:"),
            MTLSize = groups, MTLSize = threads);
        plog!(
            "conv N={n} C={c_in} {h_in}x{w_in} K={k} {r}x{s} pad=({},{},{},{}) -> PolarisPro",
            pad.left,
            pad.right,
            pad.top,
            pad.bottom
        );
        0
    }
}

/// Opt-in con `POLARIS_MPS_CONV=1`: dentro de MPSGraph el Winograd de Apple todavia
/// gana en tiempo de GPU en la mayoria de las capas medidas (docs/es/polaris-mps.md).
fn conv_enabled() -> bool {
    matches!(std::env::var("POLARIS_MPS_CONV").as_deref(), Ok("1"))
}

/// Debe coincidir con `struct WinoParams` de wino.metal.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct WinoParams {
    c: u32,
    h: u32,
    w: u32,
    k: u32,
    p: u32,
    q: u32,
    pt: i32,
    pl: i32,
    tiles_w: u32,
    tiles_per_img: u32,
    t: u32,
    _pad: u32,
    off_x: u64,
    off_w: u64,
    off_y: u64,
    stride_x: u64,
    stride_y: u64,
    plane_u: u64,
    plane_v: u64,
    plane_m: u64,
}

struct WinoArgs {
    queue: Id,
    retained: bool,
    x: Id,
    w: Id,
    y: Id,
    xi: NDArrayInfo,
    wi: NDArrayInfo,
    yi: NDArrayInfo,
    pad: Padding,
    n: u32,
    c: u32,
    h: u32,
    w_in: u32,
    k: u32,
    p: u32,
    q: u32,
}

const MTL_STORAGE_PRIVATE: u64 = 2 << 4; // MTLResourceStorageModePrivate

/// Buffers intermedios U, V y M reutilizados por cola de comandos (crecen segun haga
/// falta). Crearlos en cada convolucion costaba hasta 1 ms por llamada. Son seguros de
/// compartir dentro de una cola: los command buffers de una cola se ejecutan en orden y
/// Metal rastrea las dependencias de los buffers (hazard tracking por defecto); colas
/// distintas usan buffers distintos. Devuelve los buffers con +1 (el llamador los libera).
unsafe fn scratch_buffers(device: Id, queue: Id, sizes: [u64; 3]) -> Option<[Id; 3]> {
    type Cache = HashMap<(usize, usize), [usize; 3]>;
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let mut map = CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .ok()?;
    let entry = map
        .entry((device as usize, queue as usize))
        .or_insert([0; 3]);
    for (slot, len) in entry.iter_mut().zip(sizes) {
        let cur = *slot as Id;
        let cur_len: u64 = if cur.is_null() {
            0
        } else {
            msg!(u64; cur, sel("length"))
        };
        if cur_len < len {
            let b: Id = msg!(Id; device, sel("newBufferWithLength:options:"),
                u64 = len, u64 = MTL_STORAGE_PRIVATE);
            if b.is_null() {
                return None;
            }
            if !cur.is_null() {
                objc::objc_release(cur);
            }
            *slot = b as usize;
        }
    }
    let out = entry.map(|b| b as Id);
    for b in out {
        let _: Id = msg!(Id; b, sel("retain"));
    }
    Some(out)
}
const WINO_TM: u64 = 64; // polaris_wino_gemm_64x128
const WINO_TN: u64 = 128;

unsafe fn set_buf(encoder: Id, buf: Id, index: u64) {
    msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = buf, u64 = 0, u64 = index);
}

unsafe fn set_params(encoder: Id, wp: &WinoParams, index: u64) {
    msg!((); encoder, sel("setBytes:length:atIndex:"),
        *const c_void = wp as *const WinoParams as *const c_void,
        u64 = std::mem::size_of::<WinoParams>() as u64, u64 = index);
}

unsafe fn barrier(encoder: Id) {
    // MTLBarrierScopeBuffers = 1. Garantiza el orden entre etapas aunque el encoder
    // de MPS fuese de despacho concurrente.
    msg!((); encoder, sel("memoryBarrierWithScope:"), u64 = 1);
}

/// Winograd F(2x2, 3x3): filtro -> entrada -> 16 GEMM -> salida, todo en el encoder de MPS.
/// Los buffers intermedios vienen de `scratch_buffers`; ademas se exige
/// `retainedReferences` para que el command buffer los mantenga vivos.
unsafe fn encode_winograd(device: Id, encoder: Id, a: &WinoArgs) -> Result<(), &'static str> {
    let (Some(pf), Some(pi), Some(pg), Some(po)) = (
        pipeline(device, Kernel::WinoFilter),
        pipeline(device, Kernel::WinoInput),
        pipeline(device, Kernel::WinoGemm),
        pipeline(device, Kernel::WinoOutput),
    ) else {
        return Err("kernels de Winograd no disponibles");
    };
    if !a.retained {
        // Los buffers intermedios se liberan al terminar de codificar; sin
        // retainedReferences el command buffer no los mantendria vivos.
        return Err("command buffer sin retainedReferences");
    }
    let tiles_w = a.q.div_ceil(2);
    let tiles_per_img = a.p.div_ceil(2) * tiles_w;
    let t = a.n as u64 * tiles_per_img as u64;
    if t > u32::MAX as u64 {
        return Err("demasiadas teselas");
    }
    let (c, k) = (a.c as u64, a.k as u64);
    let align = |x: u64| x.div_ceil(64) * 64;
    let planes = [align(k * c), align(c * t), align(k * t)];
    let bufs = scratch_buffers(device, a.queue, planes.map(|p| 16 * p * 4))
        .ok_or("sin memoria para los buffers intermedios")?;
    let [ub, vb, mb] = bufs;
    let wp = WinoParams {
        c: a.c,
        h: a.h,
        w: a.w_in,
        k: a.k,
        p: a.p,
        q: a.q,
        pt: a.pad.top as i32,
        pl: a.pad.left as i32,
        tiles_w,
        tiles_per_img,
        t: t as u32,
        _pad: 0,
        off_x: a.xi.offset / 4,
        off_w: a.wi.offset / 4,
        off_y: a.yi.offset / 4,
        stride_x: (a.xi.strides[3] / 4) as u64,
        stride_y: (a.yi.strides[3] / 4) as u64,
        plane_u: planes[0],
        plane_v: planes[1],
        plane_m: planes[2],
    };
    let tg = MTLSize { w: 64, h: 4, d: 1 };
    let dispatch = |pso: Id, grid: MTLSize| {
        msg!((); encoder, sel("setComputePipelineState:"), Id = pso);
        msg!((); encoder, sel("dispatchThreads:threadsPerThreadgroup:"), MTLSize = grid, MTLSize = tg);
    };
    // 1. filtro
    set_buf(encoder, a.w, 0);
    set_buf(encoder, ub, 1);
    set_params(encoder, &wp, 2);
    dispatch(pf, MTLSize { w: c, h: k, d: 1 });
    // 2. entrada
    set_buf(encoder, a.x, 0);
    set_buf(encoder, vb, 1);
    dispatch(pi, MTLSize { w: t, h: c, d: 1 });
    barrier(encoder);
    // 3. GEMM por lotes
    msg!((); encoder, sel("setComputePipelineState:"), Id = pg);
    set_buf(encoder, ub, 0);
    set_buf(encoder, vb, 1);
    set_buf(encoder, mb, 2);
    set_params(encoder, &wp, 3);
    msg!((); encoder, sel("dispatchThreadgroups:threadsPerThreadgroup:"),
        MTLSize = MTLSize { w: t.div_ceil(WINO_TN), h: k.div_ceil(WINO_TM), d: 16 },
        MTLSize = MTLSize { w: 16, h: 16, d: 1 });
    barrier(encoder);
    // 4. salida
    set_buf(encoder, mb, 0);
    set_buf(encoder, a.y, 1);
    set_params(encoder, &wp, 2);
    dispatch(po, MTLSize { w: t, h: k, d: 1 });
    for b in bufs {
        objc::objc_release(b);
    }
    Ok(())
}

pub(crate) unsafe fn install(device_class: Class) -> bool {
    let cls = objc::objc_allocateClassPair(class("NSObject"), c"PolarisMPSConv2d".as_ptr(), 0);
    if cls.is_null() {
        return false;
    }
    objc::class_addMethod(
        cls,
        sel(ENCODE_SEL),
        encode as Imp,
        c"q@:@@QQ@^v@^v@^v^v@Q".as_ptr(),
    );
    objc::objc_registerClassPair(cls);
    CONV_CLASS = cls;
    objc::class_addMethod(
        device_class,
        sel(NEW_SEL),
        new_conv2d as Imp,
        c"@@:@".as_ptr(),
    ) != 0
}
