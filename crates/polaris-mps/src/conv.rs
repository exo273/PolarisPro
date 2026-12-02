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
use std::ffi::c_void;

pub(crate) const SRC: &str = include_str!("conv.metal");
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
        // Opt-in: en las formas que MPS deriva al plugin (3x3, stride 1) el Winograd de
        // Apple todavia rinde igual o mas que este GEMM implicito (docs/es/polaris-mps.md).
        if std::env::var_os("POLARIS_MPS_CONV").is_none() {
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
    _command_buffer: Id,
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
