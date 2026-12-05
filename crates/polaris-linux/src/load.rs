// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 4, criterio de cierre: carga sostenida con el DPM encendido.
//!
//! SDMA0 y SDMA1 copian bloques de VRAM sin parar (COPY_LINEAR, como un `memcpy` de la
//! GPU), mientras el DPM alterna entre automático y cada nivel forzado de sclk y mclk.
//! Cada cierto tiempo se anota temperatura, ventilador, relojes y cuánto se copió.
//!
//! Cada lote es `BATCH` copias seguidas de un FENCE con un número creciente en el
//! writeback. Si el fence no avanza en [`Plan::stall_ms`], el motor se colgó y la
//! prueba se corta. Antes de la primera copia se llena el origen con un patrón; al final
//! se comprueba una muestra del destino.
//!
//! Escribir en el anillo cuesta un acceso MMIO por dword (`MM_INDEX`/`MM_DATA`), así que
//! los paquetes se escriben una sola vez: el anillo entero se llena de lotes y luego
//! solo se mueve WPTR. Como el anillo es circular, la GPU vuelve a ejecutar los mismos
//! paquetes; los fences se distinguen porque cada lote escribe su propio número.

use std::fmt::Write as _;

use polaris_atombios::atom::Card;
use polaris_pm4::{sdma, Stream};
use polaris_regs::oss_3_0::{fields as of, mm as o};

use crate::dpm::{self, Header, Status};
use crate::rings::{sdma_halt, sdma_program, sdma_start, RingLayout, RING_BYTES, SDMA1_OFFSET};
use crate::smu_load::{flush_hdp, invalidate_hdp, Vram};

/// Copias por lote antes del fence.
pub const BATCH: usize = 8;
/// Dwords de un lote: 8 copias de 7 dw + FENCE (4 dw), relleno a 64.
const BATCH_DW: usize = 64;
/// Lotes que caben en el anillo de 4 KiB.
const BATCHES: usize = (RING_BYTES as usize / 4) / BATCH_DW;
/// Bytes por copia (1 MiB; el máximo del SDMA es 0x3fffe0).
pub const COPY_BYTES: u32 = 1 << 20;

/// Cuánto y cómo cargar.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub seconds: u32,
    /// Cada cuánto se anota una línea (s).
    pub log_every: u32,
    /// Cada cuánto cambia el estado del DPM (s).
    pub dpm_every: u32,
    /// Sin avance del fence durante esto, el motor se considera colgado.
    pub stall_ms: u32,
    /// Por encima de esto se corta (°C).
    pub max_temp_c: i32,
    /// VRAM (desplazamiento) de los dos búferes de cada motor: 2 × BATCH × COPY_BYTES.
    pub buffers: u64,
}

impl Plan {
    pub fn hour(buffers: u64) -> Self {
        Self {
            seconds: 3600,
            log_every: 10,
            dpm_every: 30,
            stall_ms: 2000,
            max_temp_c: 80,
            buffers,
        }
    }
    /// Bytes de VRAM que usa (origen y destino para cada motor).
    pub fn vram_bytes() -> u64 {
        2 * 2 * BATCH as u64 * u64::from(COPY_BYTES)
    }
}

/// Estado del DPM en cada vuelta: automático, luego cada nivel forzado.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DpmState {
    Auto,
    Sclk(u32),
    Mclk(u32),
}

/// Ciclo: auto, sclk 0..n, auto, mclk 0..m (y vuelta a empezar).
pub fn dpm_cycle(sclk_levels: u8, mclk_levels: u8) -> Vec<DpmState> {
    let mut v = vec![DpmState::Auto];
    v.extend((0..u32::from(sclk_levels)).map(DpmState::Sclk));
    v.push(DpmState::Auto);
    v.extend((0..u32::from(mclk_levels)).map(DpmState::Mclk));
    v
}

/// Escribe en el anillo de una instancia todos los lotes. El lote `k` copia el bloque
/// `j` de `src` a `dst` y escribe `fence_base + k` en `fence`.
fn fill_ring(
    c: &mut dyn Card,
    l: &RingLayout,
    ring: u64,
    src: u64,
    dst: u64,
    fence: u64,
) -> Vec<u32> {
    let mut all = Vec::with_capacity(BATCHES * BATCH_DW);
    for k in 0..BATCHES {
        let mut buf = [sdma::RING_NOP; BATCH_DW];
        let mut s = Stream::new(&mut buf);
        for j in 0..BATCH as u64 {
            let off = j * u64::from(COPY_BYTES);
            let _ = sdma::copy_linear(&mut s, l.mc(src + off), l.mc(dst + off), COPY_BYTES);
        }
        // FENCE sin TRAP: escribe el índice del lote (1..=BATCHES).
        let _ = s.emit(&[
            sdma::header(sdma::OP_FENCE, 0),
            l.mc(fence) as u32,
            (l.mc(fence) >> 32) as u32,
            k as u32 + 1,
        ]);
        all.extend_from_slice(&buf);
    }
    let bytes: Vec<u8> = all.iter().flat_map(|d| d.to_le_bytes()).collect();
    Vram::new().write_bytes(c, ring, &bytes);
    all
}

/// Un motor cargando: su anillo, su fence y cuántos lotes publicó.
struct Engine {
    instance: u32,
    fence: u64,
    /// Lotes publicados en total (WPTR = este número módulo BATCHES).
    posted: u64,
    /// Lotes completados (contados al ver el fence avanzar).
    done: u64,
    last_fence: u32,
}

impl Engine {
    fn reg(&self, r: u32) -> u32 {
        r + if self.instance == 0 { 0 } else { SDMA1_OFFSET }
    }

    /// Mantiene solo un lote en vuelo: así el fence nunca puede dar una vuelta
    /// completa sin que el host la observe, aunque el motor sea más rápido que el sondeo.
    fn post(&mut self, c: &mut dyn Card) {
        if self.posted != self.done {
            return;
        }
        self.posted += 1;
        let wptr = (self.posted % BATCHES as u64) as u32 * (BATCH_DW as u32 * 4);
        c.reg_write(self.reg(o::SDMA0_GFX_RB_WPTR), wptr);
    }

    /// Lee el fence y suma los lotes nuevos. Devuelve si avanzó.
    fn poll(&mut self, c: &mut dyn Card, vram: &mut Vram) -> bool {
        let f = vram.read32(c, self.fence);
        if f == self.last_fence || f == 0 || f as usize > BATCHES {
            return false;
        }
        let expected = (self.done % BATCHES as u64) as u32 + 1;
        if f != expected {
            return false;
        }
        self.done += 1;
        self.last_fence = f;
        true
    }
}

/// Espera a que ambos motores consuman el último lote publicado. Un timeout es fallo,
/// no éxito implícito aunque el test termine por duración.
fn drain(c: &mut dyn Card, engines: &[Engine]) -> bool {
    crate::smu_load::wait_for(c, 1_000_000, |c| {
        invalidate_hdp(c);
        engines.iter().all(|e| {
            let wptr = c.reg_read(e.reg(o::SDMA0_GFX_RB_WPTR));
            let rptr = c.reg_read(e.reg(o::SDMA0_GFX_RB_RPTR));
            let fence = Vram::new().read32(c, e.fence);
            let want = ((e.posted + BATCHES as u64 - 1) % BATCHES as u64) as u32 + 1;
            let wrapped_rptr = rptr % RING_BYTES as u32;
            e.posted == 0 || (wrapped_rptr == wptr && fence == want)
        })
    })
    .is_some()
}

/// Resultado de la prueba.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub seconds: u32,
    pub required_seconds: u32,
    pub batches: [u64; 2],
    pub gib_copied: f64,
    pub dpm_changes: u32,
    pub dpm_missed: u32,
    pub max_temp_c: i32,
    pub min_fan_rpm: u32,
    pub max_fan_rpm: u32,
    /// Qué cortó la prueba antes de tiempo, si algo.
    pub stopped: Option<String>,
    /// Dwords del destino que no coinciden con el origen (muestra).
    pub corrupt: usize,
}

impl Outcome {
    pub fn passed(&self) -> bool {
        self.stopped.is_none()
            && self.seconds >= self.required_seconds
            && self.batches.iter().all(|&n| n > 0)
            && self.corrupt == 0
            && self.dpm_missed == 0
    }
}

/// Reloj de la prueba: en hardware, `Instant`; en el fake, avanza con `delay_us`.
pub trait Clock {
    fn ms(&self) -> u64;
}

pub struct RealClock(std::time::Instant);
impl Default for RealClock {
    fn default() -> Self {
        Self(std::time::Instant::now())
    }
}
impl Clock for RealClock {
    fn ms(&self) -> u64 {
        self.0.elapsed().as_millis() as u64
    }
}

/// Patrón de origen: distinto por motor y por dword, fácil de reconocer.
fn pattern(instance: u32, i: u64) -> u32 {
    0x5a00_0000 ^ (instance << 20) ^ (i as u32).wrapping_mul(0x9e37_79b9)
}

/// Dwords de patrón que se escriben/comprueban por bloque (escribir 8 MiB por MMIO
/// tardaría minutos: se marca el inicio, el medio y el final de cada bloque).
const MARKS: [u64; 3] = [0, COPY_BYTES as u64 / 8, COPY_BYTES as u64 / 4 - 1];

/// Corre la carga. El DPM ya debe estar encendido (`dpm::enable`).
#[allow(clippy::too_many_arguments)]
pub fn run(
    c: &mut dyn Card,
    l: &RingLayout,
    h: &Header,
    xclk: u32,
    levels: (u8, u8),
    plan: &Plan,
    clock: &dyn Clock,
    log: &mut dyn FnMut(&str),
) -> Outcome {
    let mut out = Outcome {
        required_seconds: plan.seconds,
        min_fan_rpm: u32::MAX,
        ..Default::default()
    };
    let mut vram = Vram::new();
    let block = BATCH as u64 * u64::from(COPY_BYTES);
    let mut engines = Vec::new();
    for instance in 0..2u32 {
        let src = plan.buffers + u64::from(instance) * 2 * block;
        let dst = src + block;
        for j in 0..BATCH as u64 {
            for &m in &MARKS {
                let at = j * u64::from(COPY_BYTES) / 4 + m;
                vram.write32(c, src + 4 * at, pattern(instance, at));
                vram.write32(c, dst + 4 * at, 0);
            }
        }
        let fence = l.wb + 96 + 16 * u64::from(instance) + 8;
        vram.write32(c, fence, 0);
        let ring = if instance == 0 {
            l.sdma_ring
        } else {
            l.sdma1_ring
        };
        fill_ring(c, l, ring, src, dst, fence);
        if instance == 0 {
            sdma_start(c, l, 0, false, false, &mut |_| {});
        } else {
            // Sin `sdma_halt` otra vez: apagaría el anillo de SDMA0.
            let v = c.reg_read(SDMA1_OFFSET + o::SDMA0_CNTL);
            let v = of::SDMA0_CNTL::AUTO_CTXSW_ENABLE.set(v, 0);
            let v = of::SDMA0_CNTL::ATC_L1_ENABLE.set(v, 1);
            c.reg_write(
                SDMA1_OFFSET + o::SDMA0_CNTL,
                of::SDMA0_CNTL::TRAP_ENABLE.set(v, 0),
            );
            sdma_program(c, l, 1, false, false, &mut |_| {});
        }
        let e = Engine {
            instance,
            fence,
            posted: 0,
            done: 0,
            last_fence: 0,
        };
        engines.push(e);
    }
    flush_hdp(c);
    // `sdma_start` detiene los dos motores (`sdma_halt`): se deshaltan al final.
    for e in &engines {
        c.reg_write(e.reg(o::SDMA0_GFX_RB_WPTR), 0);
        let v = c.reg_read(e.reg(o::SDMA0_F32_CNTL));
        c.reg_write(e.reg(o::SDMA0_F32_CNTL), of::SDMA0_F32_CNTL::HALT.set(v, 0));
    }

    let cycle = dpm_cycle(levels.0, levels.1);
    let mut state_i = 0usize;
    let mut next_dpm = 0u64;
    let mut next_log = 0u64;
    let mut last_progress = [0u64; 2];
    let mut s = Status::default();
    let end = u64::from(plan.seconds) * 1000;
    let mut lg = String::new();
    loop {
        let now = clock.ms();
        for (i, e) in engines.iter_mut().enumerate() {
            invalidate_hdp(c);
            if e.poll(c, &mut vram) {
                last_progress[i] = now;
            }
            e.post(c);
        }
        if let Some(i) = (0..2).find(|&i| now - last_progress[i] > u64::from(plan.stall_ms)) {
            let e = &engines[i];
            let status = c.reg_read(e.reg(o::SDMA0_STATUS_REG));
            let rptr = c.reg_read(e.reg(o::SDMA0_GFX_RB_RPTR));
            out.stopped = Some(format!(
                "SDMA{i} sin avanzar {} ms (fence {}, RPTR {rptr:#x}, STATUS {status:#010x})",
                plan.stall_ms, e.last_fence
            ));
            break;
        }
        if now >= next_dpm {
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
            let gib =
                (engines[0].done + engines[1].done) as f64 * block as f64 / (1u64 << 30) as f64;
            log(&format!(
                "{:>5} s  {} °C, ventilador {} RPM (PWM {}), sclk {} MHz [{}], mclk {} MHz [{}], \
                 actividad {}, lotes {}+{}, {gib:.1} GiB",
                now / 1000,
                s.temp_c,
                s.fan_rpm,
                s.fan_pwm,
                s.sclk / 100,
                s.sclk_index,
                s.mclk / 100,
                s.mclk_index,
                s.gfx_activity,
                engines[0].done,
                engines[1].done,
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
        if now >= end {
            break;
        }
        c.delay_us(2_000);
    }

    // Parar: esperar que ambos motores lleguen al último lote (máx. 1 s).
    if !drain(c, &engines) {
        out.stopped
            .get_or_insert_with(|| "lote final sin completar (fence/RPTR)".into());
    }
    sdma_halt(c);
    invalidate_hdp(c);
    for e in &engines {
        let src = plan.buffers + u64::from(e.instance) * 2 * block;
        let dst = src + block;
        for j in 0..BATCH as u64 {
            for &m in &MARKS {
                let at = j * u64::from(COPY_BYTES) / 4 + m;
                if e.done > 0 && vram.read32(c, dst + 4 * at) != pattern(e.instance, at) {
                    out.corrupt += 1;
                }
            }
        }
    }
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
    out.batches = [engines[0].done, engines[1].done];
    out.gib_copied = (out.batches[0] + out.batches[1]) as f64 * block as f64 / (1u64 << 30) as f64;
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

    /// Reloj que avanza 50 ms por consulta.
    struct Tick(Cell<u64>);
    impl Clock for Tick {
        fn ms(&self) -> u64 {
            let t = self.0.get();
            self.0.set(t + 50);
            t
        }
    }

    const MC_BASE: u64 = 0xf4_0000_0000;

    #[test]
    fn fence_counts_last_batch_before_wrap() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut e = Engine {
            instance: 0,
            fence: l.wb + 104,
            posted: 16,
            done: 15,
            last_fence: 15,
        };
        let mut vram = Vram::new();
        vram.write32(&mut g, e.fence, 16);
        assert!(e.poll(&mut g, &mut vram));
        assert_eq!(e.done, 16);
        e.posted = 17;
        vram.write32(&mut g, e.fence, 1);
        assert!(e.poll(&mut g, &mut vram));
        assert_eq!(e.done, 17);
    }

    #[test]
    fn truncated_run_cannot_pass() {
        let out = Outcome {
            seconds: 300,
            required_seconds: 3600,
            batches: [1, 1],
            ..Default::default()
        };
        assert!(!out.passed());
    }

    #[test]
    fn cycle_visits_every_level() {
        let c = dpm_cycle(8, 3);
        assert_eq!(c.len(), 1 + 8 + 1 + 3);
        assert_eq!(c[0], DpmState::Auto);
        assert_eq!(c[8], DpmState::Sclk(7));
        assert_eq!(c[12], DpmState::Mclk(2));
    }

    #[test]
    fn ring_batches_end_with_increasing_fence() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let all = fill_ring(
            &mut g,
            &l,
            l.sdma_ring,
            0x1000_0000,
            0x1080_0000,
            l.wb + 104,
        );
        assert_eq!(all.len(), BATCHES * BATCH_DW);
        for k in 0..BATCHES {
            let b = &all[k * BATCH_DW..];
            assert_eq!(b[0], sdma::header(sdma::OP_COPY, 0));
            assert_eq!(b[1], COPY_BYTES);
            let f = BATCH * 7;
            assert_eq!(b[f], sdma::header(sdma::OP_FENCE, 0));
            assert_eq!(b[f + 3], k as u32 + 1);
        }
    }

    #[test]
    fn load_copies_and_cycles_dpm_on_fake() {
        let mut g = FakeGpu::new();
        g.smc
            .insert(polaris_regs::smu_7_1_3::ix::CG_MULT_THERMAL_STATUS, 35 << 9);
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let h = Header::default();
        let plan = Plan {
            seconds: 20,
            log_every: 5,
            dpm_every: 2,
            stall_ms: 500,
            max_temp_c: 90,
            buffers: 0x1000_0000,
        };
        let clock = Tick(Cell::new(0));
        let mut lines = Vec::new();
        let out = run(&mut g, &l, &h, 2500, (8, 3), &plan, &clock, &mut |s| {
            lines.push(s.to_string())
        });
        assert!(out.passed(), "{out:?}\n{}", lines.join("\n"));
        assert!(out.batches[0] > 10 && out.batches[1] > 10, "{out:?}");
        assert!(out.dpm_changes >= 9, "{out:?}");
        assert!(g.sdma_copied > 0);
        assert!(lines.iter().any(|l| l.contains("Sclk(7)")));
    }

    #[test]
    fn completed_wrapped_ring_drains() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let e = Engine {
            instance: 0,
            fence: l.wb + 104,
            posted: 16,
            done: 15,
            last_fence: 15,
        };
        let mut vram = Vram::new();
        vram.write32(&mut g, e.fence, 16);
        g.regs.insert(o::SDMA0_GFX_RB_RPTR, RING_BYTES as u32);
        g.regs.insert(o::SDMA0_GFX_RB_WPTR, 0);
        assert!(drain(&mut g, &[e]));
    }

    #[test]
    fn incomplete_final_batch_is_a_failure() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let e = Engine {
            instance: 0,
            fence: l.wb + 104,
            posted: 3,
            done: 1,
            last_fence: 1,
        };
        let mut vram = Vram::new();
        vram.write32(&mut g, e.fence, 1);
        g.engines_run = false;
        assert!(!drain(&mut g, &[e]));
    }

    #[test]
    fn stalled_engine_stops_the_test() {
        let mut g = FakeGpu::new();
        g.engines_run = false;
        g.smc
            .insert(polaris_regs::smu_7_1_3::ix::CG_MULT_THERMAL_STATUS, 35 << 9);
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let plan = Plan {
            seconds: 20,
            log_every: 5,
            dpm_every: 2,
            stall_ms: 500,
            max_temp_c: 90,
            buffers: 0x1000_0000,
        };
        let clock = Tick(Cell::new(0));
        let out = run(
            &mut g,
            &l,
            &Header::default(),
            2500,
            (8, 3),
            &plan,
            &clock,
            &mut |_| {},
        );
        assert!(!out.passed());
        assert!(
            out.stopped.as_deref().unwrap_or("").contains("sin avanzar"),
            "{out:?}"
        );
    }

    #[test]
    fn invalid_temperature_stops_the_test() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let plan = Plan {
            seconds: 20,
            log_every: 1,
            dpm_every: 2,
            stall_ms: 500,
            max_temp_c: 80,
            buffers: 0x1000_0000,
        };
        let clock = Tick(Cell::new(0));
        let out = run(
            &mut g,
            &l,
            &Header::default(),
            2500,
            (8, 3),
            &plan,
            &clock,
            &mut |_| {},
        );
        assert!(
            out.stopped
                .as_deref()
                .unwrap_or("")
                .contains("temperatura inválida"),
            "{out:?}"
        );
    }

    #[test]
    fn overheating_stops_the_test() {
        let mut g = FakeGpu::new();
        g.smc
            .insert(polaris_regs::smu_7_1_3::ix::CG_MULT_THERMAL_STATUS, 95 << 9);
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let plan = Plan::hour(0x1000_0000);
        let clock = Tick(Cell::new(0));
        let out = run(
            &mut g,
            &l,
            &Header::default(),
            2500,
            (8, 3),
            &plan,
            &clock,
            &mut |_| {},
        );
        assert!(
            out.stopped.as_deref().unwrap_or("").contains("95 °C"),
            "{out:?}"
        );
    }
}
