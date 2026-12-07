// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Etapa Y: recuperar un motor colgado sin perder la tarjeta.
//!
//! Y1 cuelga SDMA0 a propósito con un `POLL_REGMEM` sobre un dword de VRAM que
//! nunca llega al valor esperado (lo que hace `sdma_v3_0_ring_emit_pipeline_sync`
//! con 0xfff reintentos), comprueba desde el host que la fence no llega y que
//! `SRBM_STATUS2` marca el SDMA ocupado, y lo recupera como
//! `sdma_v3_0_soft_reset`: `SRBM_SOFT_RESET` con `SOFT_RESET_SDMA|SDMA1`, 50 µs,
//! limpiar y 50 µs. Después rehace el anillo (`sdma_v3_0_hw_init`, nuestro
//! `sdma_start`) y exige una fence nueva. La puerta del sondeo sigue cerrada: si
//! la fence aparece es porque el reset descartó el trabajo colgado, no porque
//! terminó.
//!
//! Y2 (en `polaris-post`) vuelve a colgar el motor y recupera la tarjeta entera
//! con el reset del bus de VFIO y el arranque completo (POST, MC, SMU).
//!
//! Mientras dura el cuelgue solo se leen la VRAM por `MM_INDEX` y registros de
//! estado: el SDMA espera en memoria, no deja el bus colgado. Un registro que
//! vuelve `0xffffffff` significa que la tarjeta dejó de responder.

use std::fmt::Write as _;
use std::time::Instant;

use polaris_atombios::atom::Card;
use polaris_pm4::{sdma, Stream};
use polaris_regs::{bif_5_0, oss_3_0};

use crate::rings::{self, RingLayout, SdmaTest, RING_BYTES};
use crate::smu_load::{flush_hdp, invalidate_hdp, wait_for, Vram};

/// Desplazamientos dentro de la página de prueba (VRAM).
const OFF_GATE: u64 = 0;
const OFF_BEFORE: u64 = 16;
const OFF_AFTER: u64 = 32;
const OFF_FENCE: u64 = 48;
/// Bytes de VRAM que usa la prueba a partir de `scratch`.
pub const SCRATCH_BYTES: u64 = 64;

pub const MARK_BEFORE: u32 = 0x5901_0001;
pub const MARK_AFTER: u32 = 0x5901_0002;
pub const HUNG_FENCE: u32 = 0x5901_0003;
pub const RECOVERED_FENCE: u32 = 0x5901_0004;
/// Lo que espera el sondeo; la puerta queda en 0 y nunca se abre.
const GATE_OPEN: u32 = 1;
/// Cuánto se espera la marca previa y, después, la fence que no debe llegar.
pub const HANG_WAIT_US: u32 = 100_000;
/// Lo que lee el host cuando la tarjeta ya no responde en el bus.
pub const DEAD: u32 = 0xffff_ffff;

/// Bits de SDMA0/SDMA1 en `SRBM_STATUS2` y en `SRBM_SOFT_RESET`.
fn sdma_busy_bits() -> u32 {
    use oss_3_0::fields::SRBM_STATUS2 as s;
    s::SDMA_BUSY.set(0, 1) | s::SDMA1_BUSY.set(0, 1)
}

fn sdma_reset_bits() -> u32 {
    use oss_3_0::fields::SRBM_SOFT_RESET as r;
    r::SOFT_RESET_SDMA.set(0, 1) | r::SOFT_RESET_SDMA1.set(0, 1)
}

/// Lo que se ve del trabajo colgado, leído desde el host.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Hang {
    /// Marca escrita antes del sondeo: prueba que el motor llegó hasta ahí.
    pub before: u32,
    /// Marca después del sondeo: debe seguir en 0.
    pub after: u32,
    /// Fence del trabajo colgado: debe seguir en 0.
    pub fence: u32,
    pub srbm_status2: u32,
    pub rptr: u32,
    pub wptr: u32,
    /// µs hasta ver la marca previa.
    pub before_us: Option<u32>,
}

impl Hang {
    /// El motor llegó a la marca previa y se quedó en el sondeo: ni la marca
    /// posterior ni la fence llegaron, y `SRBM_STATUS2` lo marca ocupado o RPTR
    /// quedó antes de WPTR (no se sabe si el SDMA en espera cuenta como ocupado).
    pub fn is_hung(&self) -> bool {
        self.before == MARK_BEFORE
            && self.after == 0
            && self.fence == 0
            && self.srbm_status2 != DEAD
            && self.rptr != DEAD
            && (self.srbm_status2 & sdma_busy_bits() != 0 || self.rptr != self.wptr)
    }
}

/// Resultado de Y1.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SoftResetReport {
    pub hang: Hang,
    /// `SRBM_STATUS2` justo después del reset (los bits de SDMA deben bajar).
    pub status2_after_reset: u32,
    /// La marca posterior al sondeo tras recuperar: debe seguir en 0.
    pub after_after_reset: u32,
    /// Fence nueva leída tras rehacer el anillo.
    pub recovered_fence: u32,
    /// Del reset a la fence nueva.
    pub recovery_us: u64,
}

/// Cuelga SDMA0: marca previa, `POLL_REGMEM` sobre una puerta en 0 que nunca
/// se abre, marca posterior y fence. Deja el motor colgado.
pub fn hang_sdma0(
    c: &mut dyn Card,
    l: &RingLayout,
    scratch: u64,
    step: &mut dyn FnMut(&str),
) -> Result<Hang, String> {
    use oss_3_0::{fields as f, mm as o};
    if !scratch.is_multiple_of(16) {
        return Err(format!("página de prueba desalineada: {scratch:#x}"));
    }
    let mut vram = Vram::new();
    for off in (0..SCRATCH_BYTES).step_by(4) {
        vram.write32(c, scratch + off, 0);
    }
    step("Y: SDMA0 en limpio para el cuelgue");
    rings::sdma_start(c, l, 0, false, false, step);
    let nops = vec![sdma::RING_NOP; (RING_BYTES / 4) as usize];
    let bytes: Vec<u8> = nops.iter().flat_map(|d| d.to_le_bytes()).collect();
    vram.write_bytes(c, l.sdma_ring, &bytes);

    let mut buf = [sdma::RING_NOP; 32];
    let mut s = Stream::new(&mut buf);
    let full = |_| "anillo de Y lleno".to_string();
    sdma::write_linear(&mut s, l.mc(scratch + OFF_BEFORE), &[MARK_BEFORE]).map_err(full)?;
    // NOP de workaround antes del sondeo, como `pipeline_sync`.
    s.emit(&[sdma::RING_NOP]).map_err(full)?;
    sdma::poll_mem_eq(
        &mut s,
        l.mc(scratch + OFF_GATE),
        GATE_OPEN,
        0xffff_ffff,
        sdma::POLL_RETRY_MAX,
        4,
    )
    .map_err(full)?;
    sdma::write_linear(&mut s, l.mc(scratch + OFF_AFTER), &[MARK_AFTER]).map_err(full)?;
    sdma::fence(
        &mut s,
        l.mc(scratch + OFF_FENCE),
        u64::from(HUNG_FENCE),
        false,
    )
    .map_err(full)?;
    let pkt: Vec<u8> = buf.iter().flat_map(|d| d.to_le_bytes()).collect();
    vram.write_bytes(c, l.sdma_ring, &pkt);
    flush_hdp(c);

    step("Y: SDMA0 corre el trabajo que se cuelga");
    let v = c.reg_read(o::SDMA0_F32_CNTL);
    c.reg_write(o::SDMA0_F32_CNTL, f::SDMA0_F32_CNTL::HALT.set(v, 0));
    c.reg_write(o::SDMA0_GFX_RB_WPTR, (buf.len() * 4) as u32);

    let mut before = 0;
    let before_us = wait_for(c, HANG_WAIT_US, |c| {
        invalidate_hdp(c);
        before = Vram::new().read32(c, scratch + OFF_BEFORE);
        before == MARK_BEFORE || before == DEAD
    });
    step("Y: esperar la fence que no debe llegar");
    let mut fence = 0;
    let _ = wait_for(c, HANG_WAIT_US, |c| {
        invalidate_hdp(c);
        fence = Vram::new().read32(c, scratch + OFF_FENCE);
        fence != 0
    });
    step("Y: leer estado del cuelgue");
    invalidate_hdp(c);
    let after = vram.read32(c, scratch + OFF_AFTER);
    Ok(Hang {
        before,
        after,
        fence,
        srbm_status2: c.reg_read(o::SRBM_STATUS2),
        rptr: c.reg_read(o::SDMA0_GFX_RB_RPTR),
        wptr: c.reg_read(o::SDMA0_GFX_RB_WPTR),
        before_us,
    })
}

/// `sdma_v3_0_soft_reset` precedido de `sdma_v3_0_enable(false)`. Devuelve
/// `SRBM_STATUS2` después del reset.
pub fn soft_reset_sdma(c: &mut dyn Card, step: &mut dyn FnMut(&str)) -> u32 {
    use oss_3_0::mm as o;
    step("Y: detener SDMA");
    rings::sdma_halt(c);
    step("Y: SRBM_SOFT_RESET de SDMA0/SDMA1");
    let bits = sdma_reset_bits();
    let v = c.reg_read(o::SRBM_SOFT_RESET);
    c.reg_write(o::SRBM_SOFT_RESET, v | bits);
    let _ = c.reg_read(o::SRBM_SOFT_RESET);
    c.delay_us(50);
    c.reg_write(o::SRBM_SOFT_RESET, v & !bits);
    let _ = c.reg_read(o::SRBM_SOFT_RESET);
    c.delay_us(50);
    c.reg_read(o::SRBM_STATUS2)
}

/// Y1 completa: colgar, comprobar el cuelgue, soft reset y fence nueva.
pub fn probe_sdma_soft_reset(
    c: &mut dyn Card,
    l: &RingLayout,
    scratch: u64,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> Result<SoftResetReport, String> {
    let hang = hang_sdma0(c, l, scratch, step)?;
    let _ = writeln!(log, "Y1: cuelgue {hang:x?}");
    if hang.srbm_status2 == DEAD || hang.before == DEAD {
        return Err("la tarjeta no responde (0xffffffff) durante el cuelgue".into());
    }
    if !hang.is_hung() {
        rings::sdma_halt(c);
        return Err(format!("el SDMA no quedó colgado: {hang:x?}"));
    }
    let started = Instant::now();
    let status2_after_reset = soft_reset_sdma(c, step);
    let _ = writeln!(
        log,
        "Y1: SRBM_STATUS2 tras el reset {status2_after_reset:#010x}"
    );
    step("Y: rehacer el anillo y pedir una fence nueva");
    let r = rings::sdma_ring_test(
        c,
        l,
        0,
        SdmaTest::Fence {
            seq: RECOVERED_FENCE,
            trap: false,
        },
        log,
        step,
    );
    let recovery_us = started.elapsed().as_micros() as u64;
    invalidate_hdp(c);
    let after_after_reset = Vram::new().read32(c, scratch + OFF_AFTER);
    let report = SoftResetReport {
        hang,
        status2_after_reset,
        after_after_reset,
        recovered_fence: r.seen,
        recovery_us,
    };
    if !r.passed {
        return Err(format!("sin fence tras el soft reset: {report:x?}"));
    }
    if after_after_reset != 0 {
        return Err(format!(
            "el trabajo colgado siguió después del reset (marca {after_after_reset:#x})"
        ));
    }
    Ok(report)
}

/// Lectura segura de que la tarjeta sigue en el bus.
pub fn card_alive(c: &mut dyn Card) -> bool {
    c.reg_read(bif_5_0::mm::CONFIG_MEMSIZE) != DEAD
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_gpu::{FakeGpu, MC_BASE};

    const SCRATCH: u64 = 0x1300_0000;

    fn layout() -> RingLayout {
        RingLayout::new(0x800_0000, MC_BASE)
    }

    #[test]
    fn hang_is_seen_from_the_host_and_soft_reset_recovers() {
        let mut g = FakeGpu::new();
        let l = layout();
        let mut log = String::new();
        let r = probe_sdma_soft_reset(&mut g, &l, SCRATCH, &mut log, &mut |_| {}).unwrap();
        assert!(r.hang.is_hung(), "{log}");
        assert_eq!(r.hang.before, MARK_BEFORE);
        assert_eq!((r.hang.after, r.hang.fence), (0, 0));
        assert_eq!(r.recovered_fence, RECOVERED_FENCE, "{log}");
        assert_eq!(r.after_after_reset, 0);
        assert_eq!(r.status2_after_reset & sdma_busy_bits(), 0);
        // La puerta nunca se abrió: la fence nueva no viene del trabajo viejo.
        assert_eq!(g.vram.get(&(SCRATCH + OFF_GATE)).copied().unwrap_or(0), 0);
        assert!(!g.sdma_hung[0]);
    }

    #[test]
    fn without_a_working_reset_the_engine_stays_hung() {
        let mut g = FakeGpu::new();
        g.soft_reset_ignored = true;
        let mut log = String::new();
        let e =
            probe_sdma_soft_reset(&mut g, &layout(), SCRATCH, &mut log, &mut |_| {}).unwrap_err();
        assert!(e.contains("sin fence tras el soft reset"), "{e}");
        assert!(g.sdma_hung[0]);
    }

    #[test]
    fn a_poll_that_does_not_wait_is_not_counted_as_a_hang() {
        let mut g = FakeGpu::new();
        g.sdma_poll_ignored = true;
        let mut log = String::new();
        let e =
            probe_sdma_soft_reset(&mut g, &layout(), SCRATCH, &mut log, &mut |_| {}).unwrap_err();
        assert!(e.contains("no quedó colgado"), "{e}");
    }

    #[test]
    fn reprogramming_the_ring_alone_does_not_unhang() {
        let mut g = FakeGpu::new();
        let l = layout();
        let hang = hang_sdma0(&mut g, &l, SCRATCH, &mut |_| {}).unwrap();
        assert!(hang.is_hung());
        let mut log = String::new();
        let t = SdmaTest::Fence {
            seq: RECOVERED_FENCE,
            trap: false,
        };
        assert!(!rings::sdma_ring_test(&mut g, &l, 0, t, &mut log, &mut |_| {}).passed);
    }

    #[test]
    fn a_stalled_ring_counts_even_if_srbm_status2_says_idle() {
        let h = Hang {
            before: MARK_BEFORE,
            rptr: 0x18,
            wptr: 0x80,
            ..Hang::default()
        };
        assert!(h.is_hung());
        assert!(!Hang { rptr: 0x80, ..h }.is_hung());
        assert!(!Hang {
            after: MARK_AFTER,
            ..h
        }
        .is_hung());
        assert!(!Hang {
            srbm_status2: DEAD,
            ..h
        }
        .is_hung());
    }

    #[test]
    fn a_dead_card_is_reported_not_retried() {
        struct Dead;
        impl Card for Dead {
            fn reg_read(&mut self, _: u32) -> u32 {
                DEAD
            }
            fn reg_write(&mut self, _: u32, _: u32) {}
            fn delay_us(&mut self, _: u32) {}
        }
        let mut log = String::new();
        let e = probe_sdma_soft_reset(&mut Dead, &layout(), SCRATCH, &mut log, &mut |_| {})
            .unwrap_err();
        assert!(e.contains("no responde"), "{e}");
        assert!(!card_alive(&mut Dead));
    }
}
