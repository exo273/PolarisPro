// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! PM4 tipo 3 para el CP de GFX8 (`vid.h`, `gfx_v8_0.c`).

use crate::{hi, lo, Full, Stream};

pub const NOP: u8 = 0x10;
pub const WRITE_DATA: u8 = 0x37;
pub const WAIT_REG_MEM: u8 = 0x3c;
pub const EVENT_WRITE_EOP: u8 = 0x47;
pub const RELEASE_MEM: u8 = 0x49;
pub const SET_UCONFIG_REG: u8 = 0x79;
/// Primer registro del espacio UCONFIG (`PACKET3_SET_UCONFIG_REG_START`).
pub const UCONFIG_REG_START: u32 = 0xc000;
pub const UCONFIG_REG_END: u32 = 0xc400;

/// `CACHE_FLUSH_AND_INV_TS_EVENT` (gfx_8_0_enum.h).
pub const CACHE_FLUSH_AND_INV_TS_EVENT: u32 = 0x14;

/// Cabecera tipo 3: `count` es el número de dwords del cuerpo menos uno.
pub const fn packet3(op: u8, count: u32) -> u32 {
    (3 << 30) | ((op as u32) << 8) | ((count & 0x3fff) << 16)
}

/// Relleno del anillo de GFX y de cómputo (`.nop` en `gfx_v8_0.c`).
pub const RING_NOP: u32 = packet3(NOP, 0x3fff);

// Campos de WRITE_DATA.
pub const fn write_data_dst_sel(x: u32) -> u32 {
    x << 8
}
pub const WR_ONE_ADDR: u32 = 1 << 16;
pub const WR_CONFIRM: u32 = 1 << 20;
pub const fn write_data_engine_sel(x: u32) -> u32 {
    x << 30
}
/// Destinos de WRITE_DATA.
pub const DST_REG: u32 = 0;
pub const DST_MEM_ASYNC: u32 = 5;

// Campos de EVENT_WRITE_EOP y RELEASE_MEM.
pub const EOP_TC_WB_ACTION_EN: u32 = 1 << 15;
pub const EOP_TCL1_ACTION_EN: u32 = 1 << 16;
pub const EOP_TC_ACTION_EN: u32 = 1 << 17;
pub const EOP_EXEC: u32 = 1 << 28;
pub const fn event_type(x: u32) -> u32 {
    x
}
pub const fn event_index(x: u32) -> u32 {
    x << 8
}
pub const fn data_sel(x: u32) -> u32 {
    x << 29
}
pub const fn int_sel(x: u32) -> u32 {
    x << 24
}

// Campos de WAIT_REG_MEM.
pub const fn wait_function(x: u32) -> u32 {
    x
}
pub const fn wait_mem_space(x: u32) -> u32 {
    x << 4
}
pub const fn wait_engine(x: u32) -> u32 {
    x << 8
}

/// Opciones de la fence, como `AMDGPU_FENCE_FLAG_*`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FenceFlags {
    /// Escribe los 64 bits de `seq` (si no, solo los 32 bajos).
    pub write64: bool,
    /// Pide la interrupción cuando la escritura está confirmada.
    pub interrupt: bool,
    /// Fence de cola (`EOP_EXEC`), solo en GFX.
    pub exec: bool,
}

/// Lo que se vacía en cada fence: L1 y L2 con write-back, con un evento de tipo EOP.
const EOP_FLUSH: u32 = EOP_TCL1_ACTION_EN
    | EOP_TC_ACTION_EN
    | EOP_TC_WB_ACTION_EN
    | event_type(CACHE_FLUSH_AND_INV_TS_EVENT)
    | event_index(5);

/// Escribe `value` en un registro UCONFIG (`gfx_v8_0_ring_test_ring`, con `SCRATCH_REG0`).
pub fn set_uconfig_reg(s: &mut Stream, reg: u32, value: u32) -> Result<(), Full> {
    debug_assert!((UCONFIG_REG_START..UCONFIG_REG_END).contains(&reg));
    s.emit(&[packet3(SET_UCONFIG_REG, 1), reg - UCONFIG_REG_START, value])
}

/// Escribe un dword en memoria sin pasar por GRBM y espera la confirmación
/// (`gfx_v8_0_ring_emit_fence_kiq` sin interrupción). `addr` debe estar alineada a 4.
pub fn write_data_mem(s: &mut Stream, addr: u64, value: u32) -> Result<(), Full> {
    debug_assert!(addr & 3 == 0);
    s.emit(&[
        packet3(WRITE_DATA, 3),
        write_data_engine_sel(0) | write_data_dst_sel(DST_MEM_ASYNC) | WR_CONFIRM,
        lo(addr),
        hi(addr),
        value,
    ])
}

/// Escribe un registro desde el anillo (`gfx_v8_0_ring_emit_wreg`). En GFX lo hace el
/// PFP (`engine_sel = 1`); en cómputo el ME.
pub fn write_reg(s: &mut Stream, gfx_ring: bool, reg: u32, value: u32) -> Result<(), Full> {
    let cmd = if gfx_ring {
        write_data_engine_sel(1) | WR_CONFIRM
    } else {
        WR_CONFIRM
    };
    s.emit(&[packet3(WRITE_DATA, 3), cmd, reg, 0, value])
}

/// Primer registro SH de `PACKET3_SET_SH_REG` (vid.h).
pub const SH_REG_START: u32 = 0x2c00;
/// El bit 1 de la cabecera PM4 selecciona el motor de cómputo del anillo GFX.
pub const fn packet3_compute(op: u8, count: u32) -> u32 {
    packet3(op, count) | 2
}

/// `SURFACE_SYNC` de `gfx_v8_0_emit_mem_sync`: invalida I$/K$ y TC antes de un dispatch.
pub fn mem_sync(s: &mut Stream) -> Result<(), Full> {
    const TC_WB: u32 = 1 << 18;
    const TCL1: u32 = 1 << 22;
    const TC: u32 = 1 << 23;
    const SH_KCACHE: u32 = 1 << 27;
    const SH_ICACHE: u32 = 1 << 29;
    s.emit(&[
        packet3(0x43, 3),
        TCL1 | TC | SH_KCACHE | SH_ICACHE | TC_WB,
        0xffff_ffff,
        0,
        0xa,
    ])
}

/// Un dispatch gfx803 de un hilo por el anillo GFX0, como `amdgpu_dispatch_test` de
/// libdrm. El shader toma la dirección de salida en SGPR0/1. Con `cu_mask`, escribe
/// antes `COMPUTE_STATIC_THREAD_MGMT_SE0..3` (Mesa siempre lo hace; el valor tras el
/// reset no está confirmado). La sincronización de cachés ([`mem_sync`]) va aparte.
/// `code` está alineado a 256 B y `out` a 4 B, ambos son direcciones MC de VRAM.
pub fn dispatch_gfx803(
    s: &mut Stream,
    code: u64,
    out: u64,
    cu_mask: Option<u32>,
) -> Result<(), Full> {
    debug_assert!(code.is_multiple_of(256) && out.is_multiple_of(4));
    let sh = |reg: u32, values: &[u32], s: &mut Stream| {
        let mut words = [0u32; 5];
        words[0] = packet3_compute(0x76, values.len() as u32);
        words[1] = reg - SH_REG_START;
        words[2..2 + values.len()].copy_from_slice(values);
        s.emit(&words[..2 + values.len()])
    };
    s.emit(&[
        packet3(0x28, 1),
        0x8000_0000,
        0x8000_0000,
        packet3(0x12, 0),
        0,
    ])?;
    if let Some(mask) = cu_mask {
        sh(0x2e16, &[mask, mask], s)?;
        sh(0x2e19, &[mask, mask], s)?;
    }
    sh(0x2e0c, &[(code >> 8) as u32, (code >> 40) as u32], s)?;
    sh(0x2e12, &[0x002c_0040, 0x0000_0004], s)?;
    sh(0x2e18, &[0], s)?;
    sh(0x2e15, &[0], s)?;
    sh(0x2e04, &[0, 0, 0], s)?;
    sh(0x2e07, &[1, 1, 1], s)?;
    sh(0x2e40, &[out as u32, (out >> 32) as u32], s)?;
    s.emit(&[packet3_compute(0x15, 3), 1, 1, 1, 0x45])?;
    s.emit(&[packet3_compute(0x46, 0), 0x407])
}

/// Un dispatch gfx803 general: `groups` grupos de `threads` hilos en X, hasta 4
/// dwords de datos de usuario en SGPR0.. y TGID.x en el SGPR siguiente.
/// `rsrc1` es `COMPUTE_PGM_RSRC1` (VGPRs/SGPRs del código); los demás registros de
/// cómputo quedan como en [`dispatch_gfx803`]. Sin CLEAR_STATE: el estado SH se fija
/// entero aquí y el anillo lo repite en cada lote.
pub fn dispatch_gfx803_groups(
    s: &mut Stream,
    code: u64,
    rsrc1: u32,
    user: &[u32],
    groups: u32,
    threads: u32,
) -> Result<(), Full> {
    debug_assert!(code.is_multiple_of(256) && !user.is_empty() && user.len() <= 4);
    let mut sh = |reg: u32, values: &[u32]| {
        let mut words = [0u32; 6];
        words[0] = packet3_compute(0x76, values.len() as u32);
        words[1] = reg - SH_REG_START;
        words[2..2 + values.len()].copy_from_slice(values);
        s.emit(&words[..2 + values.len()])
    };
    // RSRC2: USER_SGPR = user.len(), TGID_X_EN.
    let rsrc2 = ((user.len() as u32) << 1) | (1 << 7);
    sh(0x2e0c, &[(code >> 8) as u32, (code >> 40) as u32])?;
    sh(0x2e12, &[rsrc1, rsrc2])?;
    sh(0x2e18, &[0])?;
    sh(0x2e15, &[0])?;
    sh(0x2e16, &[u32::MAX, u32::MAX])?;
    sh(0x2e19, &[u32::MAX, u32::MAX])?;
    sh(0x2e04, &[0, 0, 0])?;
    sh(0x2e07, &[threads, 1, 1])?;
    sh(0x2e40, user)?;
    s.emit(&[packet3_compute(0x15, 3), groups, 1, 1, 0x45])?;
    s.emit(&[packet3_compute(0x46, 0), 0x407])
}

/// Fence del anillo de GFX (`gfx_v8_0_ring_emit_fence_gfx`): un EOP falso con `seq - 1`
/// (arreglo de amdgpu para el vaciado de cachés) y luego el real.
pub fn fence_gfx(s: &mut Stream, addr: u64, seq: u64, f: FenceFlags) -> Result<(), Full> {
    let prev = seq.wrapping_sub(1);
    let a_lo = lo(addr) & 0xffff_fffc;
    let a_hi = hi(addr) & 0xffff;
    s.emit(&[
        packet3(EVENT_WRITE_EOP, 4),
        EOP_FLUSH,
        a_lo,
        a_hi | data_sel(1) | int_sel(0),
        lo(prev),
        hi(prev),
        packet3(EVENT_WRITE_EOP, 4),
        EOP_FLUSH | if f.exec { EOP_EXEC } else { 0 },
        a_lo,
        a_hi | data_sel(if f.write64 { 2 } else { 1 }) | int_sel(if f.interrupt { 2 } else { 0 }),
        lo(seq),
        hi(seq),
    ])
}

/// Fence de una cola de cómputo (`gfx_v8_0_ring_emit_fence_compute`).
pub fn fence_compute(s: &mut Stream, addr: u64, seq: u64, f: FenceFlags) -> Result<(), Full> {
    s.emit(&[
        packet3(RELEASE_MEM, 5),
        EOP_FLUSH,
        data_sel(if f.write64 { 2 } else { 1 }) | int_sel(if f.interrupt { 2 } else { 0 }),
        lo(addr) & 0xffff_fffc,
        hi(addr),
        lo(seq),
        hi(seq),
    ])
}

/// Espera a que el dword en `addr` valga `value` (`gfx_v8_0_ring_emit_pipeline_sync`).
/// `pfp` es true en el anillo de GFX (espera el PFP) y false en cómputo (el ME).
pub fn wait_mem_eq(s: &mut Stream, pfp: bool, addr: u64, value: u32) -> Result<(), Full> {
    s.emit(&[
        packet3(WAIT_REG_MEM, 5),
        wait_mem_space(1) | wait_function(3) | wait_engine(pfp as u32),
        lo(addr) & 0xffff_fffc,
        hi(addr),
        value,
        0xffff_ffff,
        4, // intervalo de sondeo
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers() {
        assert_eq!(packet3(WRITE_DATA, 3), 0xc003_3700);
        assert_eq!(packet3(SET_UCONFIG_REG, 1), 0xc001_7900);
        assert_eq!(RING_NOP, 0xffff_1000);
        assert_eq!(EOP_FLUSH, 0x0003_8514);
    }

    #[test]
    fn dispatch_with_cu_mask_enables_all_cus_and_syncs_caches() {
        let mut buf = [0u32; 96];
        let mut s = Stream::new(&mut buf);
        mem_sync(&mut s).unwrap();
        dispatch_gfx803(&mut s, 0xf4_0900_0000, 0xf4_0901_0000, Some(0xffff_ffff)).unwrap();
        let d = s.as_slice();
        let sync = d
            .iter()
            .position(|&w| w == 0xc003_4300)
            .expect("SURFACE_SYNC");
        assert_eq!(d[sync + 1], 0x28c4_0000);
        let se0 = d
            .windows(4)
            .position(|w| w == [0xc002_7602, 0x216, 0xffff_ffff, 0xffff_ffff])
            .expect("SE0/SE1");
        assert!(d
            .windows(4)
            .any(|w| w == [0xc002_7602, 0x219, 0xffff_ffff, 0xffff_ffff]));
        let go = d.iter().position(|&w| w == 0xc003_1502).unwrap();
        assert!(sync < se0 && se0 < go);
    }

    #[test]
    fn dispatch_groups_sets_user_sgprs_tgid_and_size() {
        let mut buf = [0u32; 96];
        let mut s = Stream::new(&mut buf);
        let code = 0xf4_0a00_0000;
        dispatch_gfx803_groups(&mut s, code, 0x002c_0041, &[1, 2, 3, 4], 2304, 64).unwrap();
        let d = s.as_slice();
        // RSRC1 y RSRC2 = USER_SGPR 4 (<<1) | TGID_X_EN.
        assert!(d
            .windows(4)
            .any(|w| w == [0xc002_7602, 0x212, 0x002c_0041, 0x88]));
        assert!(d.windows(6).any(|w| w == [0xc004_7602, 0x240, 1, 2, 3, 4]));
        assert!(d.windows(5).any(|w| w == [0xc003_7602, 0x207, 64, 1, 1]));
        assert!(d.windows(5).any(|w| w == [0xc003_1502, 2304, 1, 1, 0x45]));
        assert!(!d.contains(&packet3(0x12, 0)), "sin CLEAR_STATE");
        assert_eq!(&d[d.len() - 2..], &[0xc000_4602, 0x407]);
    }

    #[test]
    fn dispatch_one_gfx803_wave_from_vram() {
        let mut buf = [0u32; 64];
        let mut s = Stream::new(&mut buf);
        let code = 0xf4_0900_0000;
        let out = 0xf4_0900_1000;
        dispatch_gfx803(&mut s, code, out, None).unwrap();
        let d = s.as_slice();
        assert_eq!(
            &d[..5],
            &[0xc001_2800, 0x8000_0000, 0x8000_0000, 0xc000_1200, 0]
        );
        assert!(d
            .windows(4)
            .any(|w| w == [0xc002_7602, 0x20c, (code >> 8) as u32, (code >> 40) as u32]));
        assert!(d
            .windows(4)
            .any(|w| w == [0xc002_7602, 0x240, out as u32, (out >> 32) as u32]));
        assert!(d.windows(5).any(|w| w == [0xc003_1502, 1, 1, 1, 0x45]));
        assert_eq!(&d[d.len() - 2..], &[0xc000_4602, 0x407]);
    }

    #[test]
    fn ring_test_scratch() {
        let mut b = [0u32; 3];
        let mut s = Stream::new(&mut b);
        // mmSCRATCH_REG0 = 0xc040 (gfx_8_0_d.h)
        set_uconfig_reg(&mut s, 0xc040, 0xdead_beef).unwrap();
        assert_eq!(s.as_slice(), &[0xc001_7900, 0x40, 0xdead_beef]);
        assert_eq!(set_uconfig_reg(&mut s, 0xc040, 0), Err(Full));
        assert_eq!(s.len(), 3);
    }

    #[test]
    fn fences() {
        let mut b = [0u32; 32];
        let mut s = Stream::new(&mut b);
        let addr = 0x0000_00f4_0000_1008;
        fence_gfx(
            &mut s,
            addr,
            0x1_0000_0000,
            FenceFlags {
                interrupt: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            s.as_slice(),
            &[
                0xc004_4700,
                0x0003_8514,
                0x0000_1008,
                0x2000_00f4,
                0xffff_ffff,
                0,
                0xc004_4700,
                0x0003_8514,
                0x0000_1008,
                0x2200_00f4,
                0,
                1,
            ]
        );
        let mut b = [0u32; 7];
        let mut s = Stream::new(&mut b);
        fence_compute(
            &mut s,
            addr,
            7,
            FenceFlags {
                write64: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            s.as_slice(),
            &[
                0xc005_4900,
                0x0003_8514,
                0x4000_0000,
                0x0000_1008,
                0xf4,
                7,
                0
            ]
        );
    }

    #[test]
    fn write_and_wait() {
        let mut b = [0u32; 17];
        let mut s = Stream::new(&mut b);
        write_data_mem(&mut s, 0x8000, 0x1234).unwrap();
        write_reg(&mut s, true, 0x1520, 1).unwrap();
        wait_mem_eq(&mut s, true, 0x8000, 0x1234).unwrap();
        assert_eq!(
            s.as_slice(),
            &[
                0xc003_3700,
                0x0010_0500,
                0x8000,
                0,
                0x1234,
                0xc003_3700,
                0x4010_0000,
                0x1520,
                0,
                1,
                0xc005_3c00,
                0x0000_0113,
                0x8000,
                0,
                0x1234,
                0xffff_ffff,
                4,
            ]
        );
    }
}
