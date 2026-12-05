// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 4, etapa O: carga sostenida de shaders GFX con el DPM encendido.
//!
//! Cada lote es un dispatch de `groups` grupos de 64 hilos del shader
//! `shaders/load-gfx803.s`: cada hilo itera `iters` veces un LCG de 32 bits y escribe el
//! resultado en `out[gid]`. Es carga de ALU (multiplicación entera) en todos los CU, no
//! de memoria. El lote termina con el fence de GFX (`EVENT_WRITE_EOP`).
//!
//! Como en la etapa M, el anillo se escribe una sola vez con `SLOTS` lotes (cada uno con
//! su sal y su número de fence) y luego solo se avanza el WPTR por el doorbell, con un
//! lote en vuelo. Al ver el fence de un lote, el host compara `SAMPLES` resultados con
//! el cálculo en la CPU antes de publicar el siguiente: un fence sin cómputo correcto
//! cuenta como error.

use std::fmt::Write as _;

use polaris_atombios::atom::Card;
use polaris_pm4::{gfx, Stream};

use crate::doorbell::DoorbellBar;
use crate::dpm::{self, Header, Status};
use crate::load::{dpm_cycle, Clock, DpmState, Plan};
use crate::rings::{
    cp_gfx_enable, gfx_doorbell_ring_start, gfx_golden_and_constants, kill_all_waves, RingLayout,
    DOORBELL_GFX0, RING_BYTES,
};
use crate::smu_load::{flush_hdp, invalidate_hdp, wait_for, Vram};

/// Shader de carga (LLVM 20, gfx803).
pub const SHADER_LOAD: &[u8; 96] = include_bytes!("shaders/load-gfx803.bin");
/// `COMPUTE_PGM_RSRC1`: 8 VGPR (VGPRS 1), 24 SGPR (SGPRS 2), FLOAT_MODE 0xc0, DX10_CLAMP.
pub const LOAD_RSRC1: u32 = 1 | (2 << 6) | (0xc0 << 12) | (1 << 21);
/// Hilos por grupo (una wave).
pub const THREADS: u32 = 64;
/// Dwords por lote en el anillo.
const SLOT_DW: usize = 128;
/// Lotes en el anillo de 4 KiB.
pub const SLOTS: usize = (RING_BYTES as usize / 4) / SLOT_DW;
/// Resultados comprobados por lote.
const SAMPLES: u64 = 3;
const GUARD: u32 = 0xcafe_dead;

const LCG_A: u32 = 1_664_525;
const LCG_C: u32 = 1_013_904_223;

/// `lcg^n(x)` en O(log n): componer la afín `x -> a x + c` consigo misma.
pub fn lcg_n(x: u32, n: u32) -> u32 {
    // (a, c) de la potencia acumulada y de la potencia actual.
    let (mut ra, mut rc) = (1u32, 0u32);
    let (mut pa, mut pc) = (LCG_A, LCG_C);
    let mut k = n;
    while k > 0 {
        if k & 1 == 1 {
            // r = p ∘ r
            rc = pa.wrapping_mul(rc).wrapping_add(pc);
            ra = pa.wrapping_mul(ra);
        }
        // p = p ∘ p
        pc = pa.wrapping_mul(pc).wrapping_add(pc);
        pa = pa.wrapping_mul(pa);
        k >>= 1;
    }
    ra.wrapping_mul(x).wrapping_add(rc)
}

/// Sal del lote `k`: los resultados de lotes vecinos nunca coinciden.
pub fn salt(k: usize) -> u32 {
    0x9e37_79b9u32.wrapping_mul(k as u32 + 1)
}

/// Lo que debe dejar el hilo `gid` del lote con sal `s`.
pub fn expected(gid: u32, s: u32, iters: u32) -> u32 {
    lcg_n(gid ^ s, iters)
}

/// Tamaño del trabajo por lote.
#[derive(Clone, Copy, Debug)]
pub struct Work {
    pub groups: u32,
    pub iters: u32,
}

impl Work {
    /// 36 CU × 64 grupos de una wave, 65536 vueltas: unos 20 ms por lote a 1,3 GHz.
    pub fn rx580() -> Self {
        Self {
            groups: 36 * 64,
            iters: 1 << 16,
        }
    }
    pub fn threads(&self) -> u64 {
        u64::from(self.groups) * u64::from(THREADS)
    }
    /// Bytes de VRAM: código (256 B alineado, una página) + salida + guarda.
    pub fn vram_bytes(&self) -> u64 {
        4096 + self.threads() * 4 + 4
    }
}

/// Resultado de la etapa O.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub seconds: u32,
    pub required_seconds: u32,
    pub batches: u64,
    pub threads_per_batch: u64,
    pub iters: u32,
    pub checked: u64,
    pub wrong: u64,
    pub first_wrong: Option<(u64, u32, u32, u32)>,
    pub guard: u32,
    pub dpm_changes: u32,
    pub dpm_missed: u32,
    pub max_temp_c: i32,
    pub min_fan_rpm: u32,
    pub max_fan_rpm: u32,
    pub stopped: Option<String>,
}

impl Outcome {
    pub fn passed(&self) -> bool {
        self.stopped.is_none()
            && self.seconds >= self.required_seconds
            && self.batches > 0
            && self.checked > 0
            && self.wrong == 0
            && self.guard == GUARD
            && self.dpm_missed == 0
    }
}

/// Escribe en el anillo los `SLOTS` lotes; el lote `k` usa `salt(k)` y el fence `k+1`.
fn fill_ring(c: &mut dyn Card, l: &RingLayout, code: u64, out: u64, fence: u64, w: &Work) {
    let mut all = Vec::with_capacity(SLOTS * SLOT_DW);
    for k in 0..SLOTS {
        let mut buf = [gfx::RING_NOP; SLOT_DW];
        let mut s = Stream::new(&mut buf);
        let out_mc = l.mc(out);
        let built = s
            .emit(&[
                gfx::packet3(0x28, 1),
                0x8000_0000,
                0x8000_0000,
                gfx::packet3(0x12, 0),
                0,
            ])
            .is_ok()
            && gfx::mem_sync(&mut s).is_ok()
            && gfx::dispatch_gfx803_groups(
                &mut s,
                l.mc(code),
                LOAD_RSRC1,
                &[out_mc as u32, (out_mc >> 32) as u32, salt(k), w.iters],
                w.groups,
                THREADS,
            )
            .is_ok()
            && gfx::fence_gfx(
                &mut s,
                l.mc(fence),
                k as u64 + 1,
                gfx::FenceFlags::default(),
            )
            .is_ok();
        assert!(built, "un lote de carga GFX cabe en {SLOT_DW} dwords");
        all.extend_from_slice(&buf);
    }
    let bytes: Vec<u8> = all.iter().flat_map(|d| d.to_le_bytes()).collect();
    Vram::new().write_bytes(c, l.gfx_ring, &bytes);
}

/// Corre la etapa O. El DPM ya debe estar encendido y H/I/N pasados. `area` es el
/// desplazamiento de VRAM para código y salida (`Work::vram_bytes`), fuera del resto.
#[allow(clippy::too_many_arguments)]
pub fn run(
    c: &mut dyn Card,
    l: &RingLayout,
    bell: &dyn DoorbellBar,
    h: &Header,
    xclk: u32,
    levels: (u8, u8),
    plan: &Plan,
    work: &Work,
    clock: &dyn Clock,
    log: &mut dyn FnMut(&str),
) -> Outcome {
    let mut out = Outcome {
        required_seconds: plan.seconds,
        threads_per_batch: work.threads(),
        iters: work.iters,
        min_fan_rpm: u32::MAX,
        ..Default::default()
    };
    let area = plan.buffers;
    let code = area;
    let dst = area + 4096;
    let guard_at = dst + work.threads() * 4;
    let fence = l.wb + 144;
    let mut vram = Vram::new();
    let mut gl = String::new();
    gfx_golden_and_constants(c, &mut gl);
    log("golden de GFX y constants_init aplicados");
    vram.write_bytes(c, code, SHADER_LOAD);
    vram.write32(c, guard_at, GUARD);
    vram.write32(c, fence, 0);
    gfx_doorbell_ring_start(c, l);
    fill_ring(c, l, code, dst, fence, work);
    flush_hdp(c);

    let cycle = dpm_cycle(levels.0, levels.1);
    let mut state_i = 0usize;
    let mut next_dpm = 0u64;
    let mut next_log = 0u64;
    let mut last_progress = 0u64;
    let mut posted = 0u64;
    let mut last_fence = 0u32;
    let end = u64::from(plan.seconds) * 1000;
    let mut s = Status::default();
    let mut lg = String::new();
    loop {
        let now = clock.ms();
        // Un lote en vuelo: ver si terminó, comprobarlo y publicar el siguiente.
        invalidate_hdp(c);
        let f = vram.read32(c, fence);
        let want = (out.batches % SLOTS as u64) as u32 + 1;
        if posted > out.batches && f == want && f != last_fence {
            let k = (out.batches % SLOTS as u64) as usize;
            for i in 0..SAMPLES {
                let gid =
                    ((out.batches * 7919 + i * (work.threads() / SAMPLES)) % work.threads()) as u32;
                let got = vram.read32(c, dst + 4 * u64::from(gid));
                let exp = expected(gid, salt(k), work.iters);
                out.checked += 1;
                if got != exp {
                    out.wrong += 1;
                    out.first_wrong.get_or_insert((out.batches, gid, exp, got));
                }
            }
            out.batches += 1;
            last_fence = f;
            last_progress = now;
            if out.wrong > 0 {
                out.stopped = Some(format!(
                    "resultado incorrecto en el lote {}: {:?} (lote, hilo, esperado, leído)",
                    out.batches, out.first_wrong
                ));
                break;
            }
        }
        if posted == out.batches && now < end {
            posted += 1;
            let wptr = ((posted % SLOTS as u64) as usize * SLOT_DW) as u32;
            bell.write32(DOORBELL_GFX0 as usize * 4, wptr);
            if posted == 1 {
                last_progress = now;
            }
        }
        if posted > out.batches && now - last_progress > u64::from(plan.stall_ms) {
            out.stopped = Some(format!(
                "GFX sin avanzar {} ms (fence {f}, esperado {want}, lote {})",
                plan.stall_ms, out.batches
            ));
            break;
        }
        if now >= next_dpm && now < end {
            let st = cycle[state_i % cycle.len()];
            state_i += 1;
            lg.clear();
            let ok = match st {
                DpmState::Auto => {
                    let sclk = crate::smu_load::send_msg(
                        c,
                        dpm::msg::SCLK_SET_ENABLED_MASK,
                        Some((1 << levels.0) - 1),
                    );
                    let mclk = crate::smu_load::send_msg(
                        c,
                        dpm::msg::MCLK_SET_ENABLED_MASK,
                        Some((1 << levels.1) - 1),
                    );
                    sclk == Ok(1) && mclk == Ok(1)
                }
                DpmState::Sclk(n) => dpm::force_level(c, false, n, 500_000, &mut lg).is_some(),
                DpmState::Mclk(n) => dpm::force_level(c, true, n, 500_000, &mut lg).is_some(),
            };
            out.dpm_changes += 1;
            if !ok {
                out.dpm_missed += 1;
            }
            log(&format!(
                "{:>5} s  DPM -> {st:?}{}",
                now / 1000,
                if ok { "" } else { " NO LLEGÓ" }
            ));
            next_dpm = now + u64::from(plan.dpm_every) * 1000;
        }
        if now >= next_log {
            s = dpm::status(c, h, xclk);
            out.max_temp_c = out.max_temp_c.max(s.temp_c);
            out.min_fan_rpm = out.min_fan_rpm.min(s.fan_rpm);
            out.max_fan_rpm = out.max_fan_rpm.max(s.fan_rpm);
            log(&format!(
                "{:>5} s  {} °C, ventilador {} RPM (PWM {}), sclk {} MHz [{}], mclk {} MHz [{}], \
                 actividad {}, lotes {}, resultados comprobados {}",
                now / 1000,
                s.temp_c,
                s.fan_rpm,
                s.fan_pwm,
                s.sclk / 100,
                s.sclk_index,
                s.mclk / 100,
                s.mclk_index,
                s.gfx_activity,
                out.batches,
                out.checked,
            ));
            next_log = now + u64::from(plan.log_every) * 1000;
            if !(5..=110).contains(&s.temp_c) {
                out.stopped = Some(format!("temperatura inválida: {} °C", s.temp_c));
                break;
            }
            if s.temp_c > plan.max_temp_c {
                out.stopped = Some(format!(
                    "{} °C, por encima de {} °C",
                    s.temp_c, plan.max_temp_c
                ));
                break;
            }
        }
        if now >= end && posted == out.batches {
            break;
        }
        c.delay_us(2_000);
    }

    // Parar: si queda un lote en vuelo, darle 1 s; si no, matar las waves.
    if posted > out.batches {
        let want = (out.batches % SLOTS as u64) as u32 + 1;
        let done = wait_for(c, 1_000_000, |c| {
            invalidate_hdp(c);
            Vram::new().read32(c, fence) == want
        });
        if done.is_none() {
            kill_all_waves(c);
            out.stopped
                .get_or_insert_with(|| "lote final sin completar (fence)".into());
        }
    }
    cp_gfx_enable(c, false);
    invalidate_hdp(c);
    out.guard = vram.read32(c, guard_at);
    let _ = crate::smu_load::send_msg(
        c,
        dpm::msg::SCLK_SET_ENABLED_MASK,
        Some((1 << levels.0) - 1),
    );
    let _ = crate::smu_load::send_msg(
        c,
        dpm::msg::MCLK_SET_ENABLED_MASK,
        Some((1 << levels.1) - 1),
    );
    out.seconds = (clock.ms() / 1000) as u32;
    if out.min_fan_rpm == u32::MAX {
        out.min_fan_rpm = 0;
    }
    let _ = writeln!(lg, "{s:?}");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_gpu::FakeGpu;
    use std::cell::Cell;

    const MC_BASE: u64 = 0xf4_0000_0000;

    struct Tick(Cell<u64>);
    impl Clock for Tick {
        fn ms(&self) -> u64 {
            let t = self.0.get();
            self.0.set(t + 50);
            t
        }
    }

    fn naive(x: u32, n: u32) -> u32 {
        (0..n).fold(x, |v, _| v.wrapping_mul(LCG_A).wrapping_add(LCG_C))
    }

    #[test]
    fn fast_lcg_matches_the_loop() {
        for (x, n) in [
            (0, 0),
            (1, 1),
            (0xdead_beef, 7),
            (42, 1000),
            (u32::MAX, 4097),
        ] {
            assert_eq!(lcg_n(x, n), naive(x, n), "x {x:#x} n {n}");
        }
    }

    #[test]
    fn a_batch_fits_its_slot() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        fill_ring(
            &mut g,
            &l,
            0xa00_0000,
            0xa00_1000,
            l.wb + 144,
            &Work::rx580(),
        );
        assert_eq!(SLOTS, 8);
    }

    #[test]
    fn shader_binary_is_the_assembled_source() {
        // El inicio y el fin de load-gfx803.s (LLVM 20).
        let w = |i: usize| u32::from_le_bytes(SHADER_LOAD[4 * i..4 * i + 4].try_into().unwrap());
        assert_eq!(w(0), 0x8e05_8604, "s_lshl_b32 s5, s4, 6");
        assert_eq!(w(4), LCG_A);
        assert_eq!(w(6), LCG_C);
        assert_eq!(w(23), 0xbf81_0000, "s_endpgm");
    }

    fn fake() -> (FakeGpu, RingLayout) {
        let mut g = FakeGpu::new();
        g.regs.insert(polaris_regs::gfx_8_0::mm::RLC_CNTL, 1);
        g.smc
            .insert(polaris_regs::smu_7_1_3::ix::CG_MULT_THERMAL_STATUS, 40 << 9);
        (g, RingLayout::new(0x800_0000, MC_BASE))
    }

    fn short() -> Plan {
        Plan {
            seconds: 20,
            log_every: 5,
            dpm_every: 2,
            stall_ms: 500,
            max_temp_c: 90,
            buffers: 0xa00_0000,
        }
    }

    const SMALL: Work = Work {
        groups: 3,
        iters: 37,
    };

    #[test]
    fn gfx_load_computes_checks_and_cycles_dpm_on_fake() {
        let (mut g, l) = fake();
        let bell = g.doorbells();
        let mut lines = Vec::new();
        let out = run(
            &mut g,
            &l,
            &bell,
            &Header::default(),
            2500,
            (8, 3),
            &short(),
            &SMALL,
            &Tick(Cell::new(0)),
            &mut |s| lines.push(s.to_string()),
        );
        assert!(out.passed(), "{out:?}\n{}", lines.join("\n"));
        assert!(
            out.batches > 2 * SLOTS as u64,
            "dio la vuelta al anillo: {out:?}"
        );
        assert_eq!(out.checked, out.batches * SAMPLES);
        assert!(out.dpm_changes >= 9, "{out:?}");
        assert!(lines.iter().any(|l| l.contains("Sclk(7)")));
    }

    #[test]
    fn fence_without_computation_is_caught() {
        let (mut g, l) = fake();
        g.shader_skips_store = true;
        let bell = g.doorbells();
        let out = run(
            &mut g,
            &l,
            &bell,
            &Header::default(),
            2500,
            (8, 3),
            &short(),
            &SMALL,
            &Tick(Cell::new(0)),
            &mut |_| {},
        );
        assert!(!out.passed());
        assert!(out.wrong > 0, "{out:?}");
        assert!(
            out.stopped.as_deref().unwrap_or("").contains("incorrecto"),
            "{out:?}"
        );
    }

    #[test]
    fn stalled_cp_stops_the_load() {
        let (mut g, l) = fake();
        g.engines_run = false;
        let bell = g.doorbells();
        let out = run(
            &mut g,
            &l,
            &bell,
            &Header::default(),
            2500,
            (8, 3),
            &short(),
            &SMALL,
            &Tick(Cell::new(0)),
            &mut |_| {},
        );
        assert!(!out.passed());
        assert!(
            out.stopped.as_deref().unwrap_or("").contains("sin avanzar"),
            "{out:?}"
        );
    }

    #[test]
    fn truncated_or_unchecked_run_cannot_pass() {
        let base = Outcome {
            seconds: 3600,
            required_seconds: 3600,
            batches: 10,
            checked: 30,
            guard: GUARD,
            ..Default::default()
        };
        assert!(base.passed());
        assert!(!Outcome {
            seconds: 600,
            ..base.clone()
        }
        .passed());
        assert!(!Outcome {
            checked: 0,
            ..base.clone()
        }
        .passed());
        assert!(!Outcome {
            guard: 0,
            ..base.clone()
        }
        .passed());
        assert!(!Outcome { wrong: 1, ..base }.passed());
    }
}
