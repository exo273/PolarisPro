// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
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
use std::sync::Mutex;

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
pub(crate) struct ConvState {
    kw: u32,
    kh: u32,
    stride_x: u32,
    stride_y: u32,
    dil_x: u32,
    dil_y: u32,
    groups: u32,
    data_format: u32,
    weights_format: u32,
    /// `Box<WeightCache>` del nodo (0 = sin crear). Lo libera `dealloc`.
    cache: usize,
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
            cache: 0,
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
        // 3x3 stride 1: Winograd fusionado solo donde gana o empata con Apple en tiempo de
        // GPU (RX 580, MPSGraph): C y K >= 128. Con C = 64 el 3x3 de Apple es ~25 % mas
        // rapido, y el GEMM implicito tambien pierde, asi que se le devuelve a MPS.
        let wino_shape = r == 3
            && s == 3
            && st.stride_x == 1
            && st.stride_y == 1
            && st.dil_x == 1
            && st.dil_y == 1
            && pad.top >= 0
            && pad.left >= 0
            && pad.top <= 2
            && pad.left <= 2;
        // Limite superior: el kernel fusionado lee U (16*K*C floats) desde L2/VRAM una vez
        // por bloque de 32 teselas. Con K*C > 65536 (U > 4 MB, L2 de Polaris = 2 MB) queda
        // limitado por memoria (~8 FLOP/byte): C512 56x56 tarda 6,3 ms frente a 3,4 de Apple.
        let wino_all = std::env::var_os("POLARIS_MPS_WINO_ALL").is_some();
        if wino_shape && !wino_all && (c_in < 128 || k < 128) {
            plog!("conv N={n} C={c_in} {h_in}x{w_in} K={k} 3x3 -> MPS interno (Apple gana con C o K < 128)");
            return 1;
        }
        if wino_shape && !wino_all && (c_in as u64) * (k as u64) > 65536 {
            plog!("conv N={n} C={c_in} {h_in}x{w_in} K={k} 3x3 -> MPS interno (U no cabe en L2)");
            return 1;
        }
        if wino_shape {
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
                state: objc::object_getIndexedIvars(this) as *mut ConvState,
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
        // GEMM implicito: Apple gana en todas las capas medidas (1x1, 3x3 con C = 64,
        // stride 2), asi que por defecto se le devuelven. POLARIS_MPS_CONV_ALL=1 lo usa igual.
        if std::env::var_os("POLARIS_MPS_CONV_ALL").is_none() {
            plog!("conv N={n} C={c_in} {h_in}x{w_in} K={k} {r}x{s} -> MPS interno (Apple gana)");
            return 1;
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

/// Activa por defecto: solo se toman las 3x3 stride 1 con C y K >= 128, donde el
/// Winograd empata o gana a Apple; el resto vuelve a MPS. `POLARIS_MPS_CONV=0` la apaga.
/// Medidas en docs/es/polaris-mps.md.
fn conv_enabled() -> bool {
    !matches!(std::env::var("POLARIS_MPS_CONV").as_deref(), Ok("0"))
}

/// Debe coincidir con `struct WinoParams` de wino.metal.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct WinoParams {
    pub(crate) c: u32,
    pub(crate) h: u32,
    pub(crate) w: u32,
    pub(crate) k: u32,
    pub(crate) p: u32,
    pub(crate) q: u32,
    pub(crate) pt: i32,
    pub(crate) pl: i32,
    pub(crate) tiles_w: u32,
    pub(crate) tiles_per_img: u32,
    pub(crate) t: u32,
    pub(crate) ldv: u32,
    pub(crate) off_x: u64,
    pub(crate) off_w: u64,
    pub(crate) off_y: u64,
    pub(crate) stride_x: u64,
    pub(crate) stride_y: u64,
    pub(crate) plane_u: u64,
    pub(crate) plane_v: u64,
    pub(crate) plane_m: u64,
}

pub(crate) struct WinoArgs {
    pub(crate) state: *mut ConvState,
    pub(crate) queue: Id,
    pub(crate) retained: bool,
    pub(crate) x: Id,
    pub(crate) w: Id,
    pub(crate) y: Id,
    pub(crate) xi: NDArrayInfo,
    pub(crate) wi: NDArrayInfo,
    pub(crate) yi: NDArrayInfo,
    pub(crate) pad: Padding,
    pub(crate) n: u32,
    pub(crate) c: u32,
    pub(crate) h: u32,
    pub(crate) w_in: u32,
    pub(crate) k: u32,
    pub(crate) p: u32,
    pub(crate) q: u32,
}

const MTL_STORAGE_PRIVATE: u64 = 2 << 4; // MTLResourceStorageModePrivate

const WINO_FK: u64 = 32; // FK y FT de polaris_wino_fused
const WINO_FT: u64 = 32;

unsafe fn set_buf(encoder: Id, buf: Id, index: u64) {
    msg!((); encoder, sel("setBuffer:offset:atIndex:"), Id = buf, u64 = 0, u64 = index);
}

unsafe fn set_params(encoder: Id, wp: &WinoParams, index: u64) {
    msg!((); encoder, sel("setBytes:length:atIndex:"),
        *const c_void = wp as *const WinoParams as *const c_void,
        u64 = std::mem::size_of::<WinoParams>() as u64, u64 = index);
}

pub(crate) unsafe fn barrier(encoder: Id) {
    // MTLBarrierScopeBuffers = 1. Garantiza el orden entre etapas aunque el encoder
    // de MPS fuese de despacho concurrente.
    msg!((); encoder, sel("memoryBarrierWithScope:"), u64 = 1);
}

/// Cache de U de un nodo de convolucion, por cola de comandos. Cada cola tiene sus
/// propios buffers: los command buffers de una cola se ejecutan en orden y Metal rastrea
/// las dependencias entre ellos, asi que reutilizar U, Snap y Args dentro de una cola es
/// seguro; colas distintas no comparten nada.
#[derive(Default)]
struct WeightCache {
    per_queue: HashMap<usize, QueueCache>,
}

struct QueueCache {
    n_weights: u64,
    u: Id,    // 16 planos de U^T
    snap: Id, // copia bit a bit de los pesos con que se calculo U
    args: Id, // argumentos del despacho indirecto (3 x u32)
}

impl Drop for QueueCache {
    fn drop(&mut self) {
        unsafe {
            objc::objc_release(self.u);
            objc::objc_release(self.snap);
            objc::objc_release(self.args);
        }
    }
}

/// Protege la creacion y el uso de las caches: MPS puede codificar el mismo nodo desde
/// varios hilos. Solo se toma durante la codificacion (microsegundos).
static CACHE_LOCK: Mutex<()> = Mutex::new(());

/// Debe coincidir con `struct WinoCheck` de wino.metal.
#[repr(C)]
struct WinoCheck {
    n: u32,
    gx: u32,
    gy: u32,
    _pad: u32,
    off_w: u64,
}

pub(crate) unsafe fn new_private(device: Id, len: u64) -> Option<Id> {
    let b: Id =
        msg!(Id; device, sel("newBufferWithLength:options:"), u64 = len, u64 = MTL_STORAGE_PRIVATE);
    (!b.is_null()).then_some(b)
}

unsafe fn encode_fill(encoder: Id, pso: Id, buf: Id, n: u32, value: u32) {
    let nv = [n, value];
    msg!((); encoder, sel("setComputePipelineState:"), Id = pso);
    set_buf(encoder, buf, 0);
    msg!((); encoder, sel("setBytes:length:atIndex:"),
        *const c_void = nv.as_ptr() as *const c_void, u64 = 8, u64 = 1);
    msg!((); encoder, sel("dispatchThreads:threadsPerThreadgroup:"),
        MTLSize = MTLSize { w: n as u64, h: 1, d: 1 }, MTLSize = MTLSize { w: 256, h: 1, d: 1 });
}

/// Winograd F(2x2, 3x3): transformacion del filtro con cache validada en GPU y kernel
/// fusionado (entrada en LDS, 16 productos en registros, A^T M A antes de escribir; V y
/// M nunca pasan por VRAM).
///
/// Filtro: fill(Args = 0) -> snap_check(W vs Snap) -> filter_t indirecto con Args. Si los
/// pesos no cambiaron, filter_t se despacha con 0 threadgroups. `POLARIS_MPS_WCACHE=0`
/// desactiva la cache y recalcula U siempre.
pub(crate) unsafe fn encode_winograd(
    device: Id,
    encoder: Id,
    a: &WinoArgs,
) -> Result<(), &'static str> {
    let Some(pw) = pipeline(device, Kernel::WinoFused) else {
        return Err("kernels de Winograd no disponibles");
    };
    encode_winograd_with(device, encoder, a, false, &mut |u, wp| {
        // 4. kernel fusionado
        msg!((); encoder, sel("setComputePipelineState:"), Id = pw);
        set_buf(encoder, u, 0);
        set_buf(encoder, a.x, 1);
        set_buf(encoder, a.y, 2);
        set_params(encoder, wp, 3);
        msg!((); encoder, sel("dispatchThreadgroups:threadsPerThreadgroup:"),
            MTLSize = MTLSize { w: (wp.t as u64).div_ceil(WINO_FT), h: (wp.k as u64).div_ceil(WINO_FK), d: 1 },
            MTLSize = MTLSize { w: 256, h: 1, d: 1 });
    })
}

/// Prepara U (con la cache por cola) y llama a `last(U, params)` para el despacho final.
/// `immutable`: los pesos no cambian nunca (cnn.rs los copia al crear): con la cache ya
/// creada no se vuelve a comparar W contra Snap.
pub(crate) unsafe fn encode_winograd_with(
    device: Id,
    encoder: Id,
    a: &WinoArgs,
    immutable: bool,
    last: &mut dyn FnMut(Id, &WinoParams),
) -> Result<(), &'static str> {
    let (Some(pf), Some(pfill), Some(pchk)) = (
        pipeline(device, Kernel::WinoFilterT),
        pipeline(device, Kernel::WinoFill),
        pipeline(device, Kernel::WinoSnapCheck),
    ) else {
        return Err("kernels de Winograd no disponibles");
    };
    if !a.retained {
        return Err("command buffer sin retainedReferences");
    }
    let tiles_w = a.q.div_ceil(2);
    let tiles_per_img = a.p.div_ceil(2) * tiles_w;
    let t = a.n as u64 * tiles_per_img as u64;
    if t > u32::MAX as u64 {
        return Err("demasiadas teselas");
    }
    let (c, k) = (a.c as u64, a.k as u64);
    let n_weights = k * c * 9;
    if 16 * k * c > u32::MAX as u64
        || n_weights > u32::MAX as u64
        || (a.c as u64) * (a.h as u64) * (a.w_in as u64) > u32::MAX as u64
    {
        return Err("tamano");
    }
    let plane_u = (k * c).div_ceil(64) * 64;

    // cache del nodo para esta cola
    let _guard = CACHE_LOCK.lock().map_err(|_| "cache envenenada")?;
    let st = &mut *a.state;
    if st.cache == 0 {
        st.cache = Box::into_raw(Box::<WeightCache>::default()) as usize;
    }
    let cache = &mut *(st.cache as *mut WeightCache);
    let mut fresh = false;
    let qc = match cache.per_queue.get(&(a.queue as usize)) {
        Some(qc) if qc.n_weights == n_weights => qc,
        _ => {
            fresh = true;
            cache.per_queue.remove(&(a.queue as usize));
            let (Some(u), Some(snap), Some(args)) = (
                new_private(device, 16 * plane_u * 4),
                new_private(device, n_weights * 4),
                new_private(device, 16),
            ) else {
                return Err("sin memoria para la cache de pesos");
            };
            // Snap = NaN 0xFFFFFFFF: el primer snap_check marca todos los pesos como nuevos
            encode_fill(encoder, pfill, snap, n_weights as u32, 0xFFFF_FFFF);
            barrier(encoder);
            cache.per_queue.insert(
                a.queue as usize,
                QueueCache {
                    n_weights,
                    u,
                    snap,
                    args,
                },
            );
            plog!(
                "cache de pesos creada: {} MB",
                (16 * plane_u * 4 + n_weights * 4) as f64 / 1e6
            );
            &cache.per_queue[&(a.queue as usize)]
        }
    };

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
        ldv: 0,
        off_x: a.xi.offset / 4,
        off_w: a.wi.offset / 4,
        off_y: a.yi.offset / 4,
        stride_x: (a.xi.strides[3] / 4) as u64,
        stride_y: (a.yi.strides[3] / 4) as u64,
        plane_u,
        plane_v: 0,
        plane_m: 0,
    };
    let filter_tg = MTLSize { w: 64, h: 4, d: 1 };
    if immutable && !fresh {
        last(qc.u, &wp);
        return Ok(());
    }
    let use_cache =
        !immutable && !matches!(std::env::var("POLARIS_MPS_WCACHE").as_deref(), Ok("0"));
    if use_cache {
        // 1. Args = 0
        encode_fill(encoder, pfill, qc.args, 3, 0);
        barrier(encoder);
        // 2. W vs Snap
        let ck = WinoCheck {
            n: n_weights as u32,
            gx: k.div_ceil(64) as u32,
            gy: c.div_ceil(4) as u32,
            _pad: 0,
            off_w: a.wi.offset / 4,
        };
        msg!((); encoder, sel("setComputePipelineState:"), Id = pchk);
        set_buf(encoder, a.w, 0);
        set_buf(encoder, qc.snap, 1);
        set_buf(encoder, qc.args, 2);
        msg!((); encoder, sel("setBytes:length:atIndex:"),
            *const c_void = &ck as *const WinoCheck as *const c_void,
            u64 = std::mem::size_of::<WinoCheck>() as u64, u64 = 3);
        msg!((); encoder, sel("dispatchThreads:threadsPerThreadgroup:"),
            MTLSize = MTLSize { w: n_weights, h: 1, d: 1 }, MTLSize = MTLSize { w: 256, h: 1, d: 1 });
        barrier(encoder);
    }
    // 3. U^T = G g G^T (indirecto con cache: 0 threadgroups si nada cambio)
    msg!((); encoder, sel("setComputePipelineState:"), Id = pf);
    set_buf(encoder, a.w, 0);
    set_buf(encoder, qc.u, 1);
    set_params(encoder, &wp, 2);
    if use_cache {
        msg!((); encoder, sel("dispatchThreadgroupsWithIndirectBuffer:indirectBufferOffset:threadsPerThreadgroup:"),
            Id = qc.args, u64 = 0, MTLSize = filter_tg);
    } else {
        msg!((); encoder, sel("dispatchThreads:threadsPerThreadgroup:"),
            MTLSize = MTLSize { w: k, h: c, d: 1 }, MTLSize = filter_tg);
    }
    barrier(encoder);
    last(qc.u, &wp);
    Ok(())
}

/// Estado de un nodo 3x3 stride 1 para usar `encode_winograd` desde otro plugin (cnn.rs).
pub(crate) fn wino_state() -> ConvState {
    ConvState {
        kw: 3,
        kh: 3,
        stride_x: 1,
        stride_y: 1,
        dil_x: 1,
        dil_y: 1,
        groups: 1,
        data_format: 0,
        weights_format: 1,
        cache: 0,
    }
}

/// Libera la cache de pesos de un estado (la usa el dealloc de cnn.rs).
pub(crate) fn free_cache(st: &mut ConvState) {
    let _guard = CACHE_LOCK.lock();
    if st.cache != 0 {
        unsafe { drop(Box::from_raw(st.cache as *mut WeightCache)) };
        st.cache = 0;
    }
}

/// -[PolarisMPSConv2d dealloc]: libera la cache de pesos y llama a [super dealloc].
extern "C" fn conv_dealloc(this: Id, cmd: Sel) {
    unsafe {
        let st = &mut *(objc::object_getIndexedIvars(this) as *mut ConvState);
        let _guard = CACHE_LOCK.lock();
        if st.cache != 0 {
            drop(Box::from_raw(st.cache as *mut WeightCache));
            st.cache = 0;
        }
        #[repr(C)]
        struct ObjcSuper {
            receiver: Id,
            super_class: Class,
        }
        let sup = ObjcSuper {
            receiver: this,
            super_class: objc::class_getSuperclass(CONV_CLASS),
        };
        let f: unsafe extern "C" fn(*const ObjcSuper, Sel) =
            std::mem::transmute(objc::objc_msgSendSuper as *const c_void);
        f(&sup, cmd);
    }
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
    objc::class_addMethod(cls, sel("dealloc"), conv_dealloc as Imp, c"v@:".as_ptr());
    objc::objc_registerClassPair(cls);
    CONV_CLASS = cls;
    objc::class_addMethod(
        device_class,
        sel(NEW_SEL),
        new_conv2d as Imp,
        c"@@:@".as_ptr(),
    ) != 0
}
