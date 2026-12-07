// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! GFX8: trabajo detenido en WAIT_REG_MEM y reset del CP según gfx_v8_0_soft_reset.
use crate::doorbell::DoorbellBar;
use crate::rings::{self, RingLayout};
use crate::smu_load::{flush_hdp, invalidate_hdp, wait_for, Vram};
use polaris_atombios::atom::Card;
use polaris_pm4::{gfx, Stream};
use polaris_regs::{gfx_8_0 as g, gmc_8_1 as m, oss_3_0 as o};
use std::fmt::Write as _;
use std::time::Instant;

pub const MARK_BEFORE: u32 = 0x5a01_0001;
pub const MARK_AFTER: u32 = 0x5a01_0002;
pub const RECOVERED_FENCE: u32 = 0x5a01_0004;
const RING_DWORDS: usize = 256;
const WAIT_US: u32 = 100_000;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CpReport {
    pub before: u32,
    pub after: u32,
    pub stuck_fence: u32,
    pub rptr: u32,
    pub wptr: u32,
    pub recovered_fence: u32,
    pub after_after_reset: u32,
    pub recovery_us: u64,
}

/// Un anillo de GFX0 con puerta en VRAM=0, WAIT_REG_MEM == 1 y fence detrás.
/// No depende de GART ni de la KIQ; la publicación usa BAR2 porque en esta
/// tarjeta `DOORBELL_HIT` puede impedir el WPTR por MMIO tras las pruebas H.
pub fn hang_cp(
    c: &mut dyn Card,
    bell: &dyn DoorbellBar,
    l: &RingLayout,
    scratch: u64,
    step: &mut dyn FnMut(&str),
) -> Result<CpReport, String> {
    if scratch & 0xff != 0 || bell.len() < (rings::DOORBELL_GFX0 as usize + 1) * 4 {
        return Err("scratch desalineado o BAR2 pequeño".into());
    }
    let mut vram = Vram::new();
    for off in (0..64).step_by(4) {
        vram.write32(c, scratch + off, 0);
    }
    let mut buf = [gfx::RING_NOP; RING_DWORDS];
    let mut s = Stream::new(&mut buf);
    gfx::write_data_mem(&mut s, l.mc(scratch + 16), MARK_BEFORE).map_err(|_| "anillo lleno")?;
    gfx::wait_mem_eq(&mut s, false, l.mc(scratch), 1).map_err(|_| "anillo lleno")?;
    gfx::write_data_mem(&mut s, l.mc(scratch + 32), MARK_AFTER).map_err(|_| "anillo lleno")?;
    gfx::fence_gfx(
        &mut s,
        l.mc(scratch + 48),
        0x5a01_0003,
        gfx::FenceFlags::default(),
    )
    .map_err(|_| "anillo lleno")?;
    step("Z: escribir GFX ring/puerta y sincronizar");
    let pkt: Vec<u8> = buf.iter().flat_map(|d| d.to_le_bytes()).collect();
    vram.write_bytes(c, l.gfx_ring, &pkt);
    flush_hdp(c);
    let rptr = l.mc(l.wb + 32);
    // El fake empieza con RLC apagado; en HW la etapa C ya lo encendió.
    // Reanudar como gfx_v8_0_cp_gfx_resume. No tocar el HQD del MEC.
    let rlc = c.reg_read(g::mm::RLC_CNTL);
    c.reg_write(
        g::mm::RLC_CNTL,
        g::fields::RLC_CNTL::RLC_ENABLE_F32.set(rlc, 1),
    );
    rings::cp_gfx_enable(c, false);
    use g::fields::CP_RB0_CNTL as rb;
    let mut cntl = rb::RB_BUFSZ.set(0, 9);
    cntl = rb::RB_BLKSZ.set(cntl, 7);
    cntl = rb::MTYPE.set(cntl, 3);
    cntl = rb::MIN_IB_AVAILSZ.set(cntl, 1);
    c.reg_write(g::mm::CP_RB0_CNTL, cntl | rb::RB_RPTR_WR_ENA.mask);
    c.reg_write(g::mm::CP_RB0_WPTR, 0);
    c.reg_write(g::mm::CP_RB0_RPTR_ADDR, rptr as u32);
    c.reg_write(g::mm::CP_RB0_RPTR_ADDR_HI, (rptr >> 32) as u32 & 0xff);
    c.reg_write(g::mm::CP_RB0_CNTL, cntl);
    let base = l.mc(l.gfx_ring) >> 8;
    c.reg_write(g::mm::CP_RB0_BASE, base as u32);
    c.reg_write(g::mm::CP_RB0_BASE_HI, (base >> 32) as u32);
    c.reg_write(
        g::mm::CP_RB_DOORBELL_RANGE_LOWER,
        g::fields::CP_RB_DOORBELL_RANGE_LOWER::DOORBELL_RANGE_LOWER.set(0, rings::DOORBELL_GFX0),
    );
    c.reg_write(g::mm::CP_RB_DOORBELL_RANGE_UPPER, 0x7ffffc);
    use g::fields::CP_RB_DOORBELL_CONTROL as db;
    c.reg_write(
        g::mm::CP_RB_DOORBELL_CONTROL,
        db::DOORBELL_EN.set(db::DOORBELL_OFFSET.set(0, rings::DOORBELL_GFX0), 1),
    );
    c.reg_write(g::mm::CP_MAX_CONTEXT, 7);
    c.reg_write(g::mm::CP_DEVICE_ID, 1);
    step("Z: publicar el anillo que espera en WAIT_REG_MEM");
    rings::cp_gfx_enable(c, true);
    bell.write32(rings::DOORBELL_GFX0 as usize * 4, RING_DWORDS as u32);
    let mut before = 0;
    wait_for(c, WAIT_US, |c| {
        invalidate_hdp(c);
        before = Vram::new().read32(c, scratch + 16);
        before == MARK_BEFORE || before == u32::MAX
    });
    let mut fence = 0;
    let _ = wait_for(c, WAIT_US, |c| {
        invalidate_hdp(c);
        fence = Vram::new().read32(c, scratch + 48);
        fence != 0
    });
    invalidate_hdp(c);
    let after = vram.read32(c, scratch + 32);
    let rptr = c.reg_read(g::mm::CP_RB0_RPTR);
    let wptr = c.reg_read(g::mm::CP_RB0_WPTR);
    Ok(CpReport {
        before,
        after,
        stuck_fence: fence,
        rptr,
        wptr,
        ..CpReport::default()
    })
}

/// Secuencia GRBM/GMCON de `gfx_v8_0_soft_reset`; la carga de firmware queda
/// viva en el SMU. Reanudar el CP/RLC con el anillo GFX es responsabilidad del
/// llamador. Si hay KCQ activas, escalar a reset del bus, no tocar HQD ajenos.
pub fn soft_reset_cp(c: &mut dyn Card, step: &mut dyn FnMut(&str)) {
    use g::fields::GRBM_SOFT_RESET as f;
    let gb = f::SOFT_RESET_RLC.mask
        | f::SOFT_RESET_GFX.mask
        | f::SOFT_RESET_CP.mask
        | f::SOFT_RESET_CPF.mask
        | f::SOFT_RESET_CPC.mask
        | f::SOFT_RESET_CPG.mask;
    let sb = o::fields::SRBM_SOFT_RESET::SOFT_RESET_GRBM.mask
        | o::fields::SRBM_SOFT_RESET::SOFT_RESET_SEM.mask;
    step("Z: CP detenido; GMCON_DEBUG stall/clear");
    rings::cp_gfx_enable(c, false);
    let gm = c.reg_read(m::mm::GMCON_DEBUG);
    c.reg_write(m::mm::GMCON_DEBUG, gm | 3);
    c.delay_us(100);
    step("Z: pulso GRBM_SOFT_RESET");
    let old = c.reg_read(g::mm::GRBM_SOFT_RESET);
    c.reg_write(g::mm::GRBM_SOFT_RESET, old | gb);
    let _ = c.reg_read(g::mm::GRBM_SOFT_RESET);
    c.delay_us(100);
    c.reg_write(g::mm::GRBM_SOFT_RESET, old & !gb);
    let _ = c.reg_read(g::mm::GRBM_SOFT_RESET);
    c.delay_us(100);
    step("Z: pulso SRBM_SOFT_RESET");
    let old = c.reg_read(o::mm::SRBM_SOFT_RESET);
    c.reg_write(o::mm::SRBM_SOFT_RESET, old | sb);
    let _ = c.reg_read(o::mm::SRBM_SOFT_RESET);
    c.delay_us(100);
    c.reg_write(o::mm::SRBM_SOFT_RESET, old & !sb);
    let _ = c.reg_read(o::mm::SRBM_SOFT_RESET);
    c.delay_us(100);
    c.reg_write(m::mm::GMCON_DEBUG, gm & !3);
    c.delay_us(100);
}

pub fn probe_cp_soft_reset(
    c: &mut dyn Card,
    bell: &dyn DoorbellBar,
    l: &RingLayout,
    scratch: u64,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> Result<CpReport, String> {
    let mut r = hang_cp(c, bell, l, scratch, step)?;
    let _ = writeln!(log, "Z: CP antes {r:x?}");
    if [r.before, r.rptr, r.wptr].contains(&u32::MAX) {
        return Err("GPU sin respuesta (0xffffffff)".into());
    }
    // RPTR puede alcanzar WPTR al leer el anillo, antes de que el ME
    // ejecute todo. Las marcas y la fence separan lectura de ejecución.
    if r.before != MARK_BEFORE || r.after != 0 || r.stuck_fence != 0 {
        rings::cp_gfx_enable(c, false);
        return Err(format!("CP no quedó colgado: {r:x?}"));
    }
    let start = Instant::now();
    soft_reset_cp(c, step);
    // Después del reset completo del CP, el doorbell sticky debe haber desaparecido.
    let test = rings::gfx_ring_test_with(c, l, Some((RECOVERED_FENCE, false)), log, step);
    r.recovery_us = start.elapsed().as_micros() as u64;
    r.recovered_fence = test.seen;
    invalidate_hdp(c);
    r.after_after_reset = Vram::new().read32(c, scratch + 32);
    let _ = writeln!(log, "Z: CP después {r:x?}");
    if !test.passed || r.recovered_fence != RECOVERED_FENCE || r.after_after_reset != 0 {
        return Err(format!(
            "sin fence nueva tras el reset (o trabajo colgado siguió): {r:x?}"
        ));
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_gpu::{FakeGpu, MC_BASE};
    #[test]
    fn cp_hang_is_discarded_and_doorbell_works_again() {
        let mut gpu = FakeGpu::new();
        let db = gpu.doorbells();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut log = String::new();
        let r =
            probe_cp_soft_reset(&mut gpu, &db, &l, 0x1301_0000, &mut log, &mut |_| {}).expect(&log);
        assert_eq!(r.before, MARK_BEFORE);
        assert_eq!((r.after, r.stuck_fence), (0, 0));
        assert_ne!(r.rptr, r.wptr);
        assert_eq!(r.recovered_fence, RECOVERED_FENCE);
        assert_eq!(r.after_after_reset, 0);
    }
    #[test]
    fn cp_can_wait_after_fetching_all_ring_dwords() {
        let mut gpu = FakeGpu::new();
        gpu.gfx_wait_prefetch = true;
        let db = gpu.doorbells();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut log = String::new();
        let r = probe_cp_soft_reset(&mut gpu, &db, &l, 0x1301_0000, &mut log, &mut |_| {})
            .unwrap_or_else(|e| panic!("{e}\n{log}"));
        assert_eq!((r.rptr, r.wptr), (0x100, 0x100));
        assert_eq!(r.recovered_fence, RECOVERED_FENCE);
    }

    #[test]
    fn a_reset_that_does_not_release_cp_is_rejected() {
        let mut gpu = FakeGpu::new();
        gpu.gfx_soft_reset_ignored = true;
        let db = gpu.doorbells();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut log = String::new();
        let e =
            probe_cp_soft_reset(&mut gpu, &db, &l, 0x1301_0000, &mut log, &mut |_| {}).unwrap_err();
        assert!(e.contains("fence") || e.contains("reset"), "{e}");
    }
    #[test]
    fn a_poll_that_does_not_wait_is_not_a_hang() {
        let mut gpu = FakeGpu::new();
        gpu.gfx_poll_ignored = true;
        let db = gpu.doorbells();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut log = String::new();
        let e =
            probe_cp_soft_reset(&mut gpu, &db, &l, 0x1301_0000, &mut log, &mut |_| {}).unwrap_err();
        assert!(e.contains("no quedó colgado"), "{e}");
    }
}
