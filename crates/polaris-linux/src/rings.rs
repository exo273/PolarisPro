// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Pruebas de anillo SDMA0 y GFX con todo en VRAM (fase 3.6, etapas B y C).
//!
//! Siguen `sdma_v3_0_start` + `sdma_v3_0_ring_test_ring` y `gfx_v8_0_rlc_resume` +
//! `gfx_v8_0_cp_gfx_resume` + `gfx_v8_0_ring_test_ring` (Linux v6.12), con estas
//! diferencias, a propósito:
//!
//! - anillo, writeback y puntero de escritura viven en VRAM (direcciones MC dentro de
//!   `MC_VM_FB_LOCATION`), con VMID 0. No hace falta GART ni DMA hacia el host;
//! - sin doorbells ni sondeo de WPTR en memoria: WPTR se escribe por MMIO (la rama
//!   sin doorbell de `sdma_v3_0_ring_set_wptr` y `gfx_v8_0_ring_set_wptr_gfx`);
//! - GFX sin el clear state (`gfx_v8_0_cp_gfx_start` lo envía antes de la prueba) ni
//!   KIQ/colas de cómputo: la prueba solo escribe `SCRATCH_REG0` con `SET_UCONFIG_REG`;
//! - sin interrupciones ni fences: es sondeo, no el criterio 3.6 completo.
//!
//! Si la prueba no termina, se detiene el motor y se devuelven los registros de estado.

use std::fmt::Write as _;

use polaris_atombios::atom::Card;
use polaris_pm4::{gfx, sdma, Stream};
use polaris_regs::{dce_11_2, gfx_8_0, gmc_8_1, oss_3_0, smu_7_1_3};

use crate::smu_load::{flush_hdp, invalidate_hdp, wait_for, Vram, PAGE, TIMEOUT_US};

pub const RING_BYTES: u64 = 4096;
const RING_DW: usize = (RING_BYTES / 4) as usize;
/// Anillo GFX para la prueba con clear state (916 dwords + prueba, publicado en 1024).
/// Con 8 KiB ya cabía (2048 dwords, `RB_BUFSZ` 10); 16 KiB deja margen.
pub const GFX_CS_RING_BYTES: u64 = 16384;

/// Dónde viven anillos y writeback (desplazamientos en VRAM y su dirección MC).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RingLayout {
    pub mc_base: u64,
    pub sdma_ring: u64,
    pub sdma1_ring: u64,
    pub gfx_ring: u64,
    /// Anillo GFX de 8 KiB para la etapa con clear state.
    pub gfx_cs_ring: u64,
    /// Página de writeback: dword 0 RPTR de SDMA0, 4 la prueba de SDMA0, 8 RPTR de GFX,
    /// 12 WPTR de sondeo (sin usar).
    pub wb: u64,
    pub end: u64,
}

impl RingLayout {
    pub fn new(vram_base: u64, mc_base: u64) -> Self {
        let b = vram_base.div_ceil(PAGE) * PAGE;
        Self {
            mc_base,
            sdma_ring: b,
            gfx_ring: b + RING_BYTES,
            wb: b + 2 * RING_BYTES,
            sdma1_ring: b + 2 * RING_BYTES + PAGE,
            gfx_cs_ring: b + 3 * RING_BYTES + PAGE,
            end: b + 3 * RING_BYTES + PAGE + GFX_CS_RING_BYTES,
        }
    }
    pub fn mc(&self, off: u64) -> u64 {
        self.mc_base + off
    }
}

/// Anillo de interrupciones (IH), 64 KiB como `tonga_ih_sw_init`.
pub const IH_RING_BYTES: u64 = 64 * 1024;
/// Memoria del host para el IH: anillo, una página con el WPTR (writeback) y la
/// página de lecturas ficticias (`INTERRUPT_CNTL2`).
pub const IH_HOST_BYTES: u64 = IH_RING_BYTES + 2 * PAGE;

const WB_SDMA_RPTR: u64 = 0;
const WB_SDMA_TEST: u64 = 16;
const WB_GFX_RPTR: u64 = 32;
const WB_POLL: u64 = 48;
const WB_SDMA1_RPTR: u64 = 64;
const WB_SDMA1_TEST: u64 = 80;
/// Fences: SDMA0, SDMA1 y GFX (8 bytes cada una, con espacio para 64 bits).
const WB_FENCE_SDMA0: u64 = 96;
const WB_FENCE_SDMA1: u64 = 112;
const WB_FENCE_GFX: u64 = 128;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RingResult {
    pub passed: bool,
    pub waited_us: Option<u32>,
    pub seen: u32,
    /// (nombre, valor) de registros de estado al terminar.
    pub regs: Vec<(&'static str, u32)>,
}

fn dump(c: &mut dyn Card, regs: &[(&'static str, u32)]) -> Vec<(&'static str, u32)> {
    regs.iter().map(|&(n, r)| (n, c.reg_read(r))).collect()
}

pub fn describe(r: &RingResult, log: &mut String) {
    for (n, v) in &r.regs {
        let _ = writeln!(log, "  {n:<36} {v:#010x}");
    }
}

/// Registros comunes de fallo de VM (VMID 0).
const VM_REGS: &[(&str, u32)] = &[
    ("MC_VM_FB_LOCATION", gmc_8_1::mm::MC_VM_FB_LOCATION),
    ("MC_VM_MX_L1_TLB_CNTL", gmc_8_1::mm::MC_VM_MX_L1_TLB_CNTL),
    ("VM_L2_CNTL", gmc_8_1::mm::VM_L2_CNTL),
    ("VM_CONTEXT0_CNTL", gmc_8_1::mm::VM_CONTEXT0_CNTL),
    (
        "VM_CONTEXT0_PROTECTION_FAULT_STATUS",
        gmc_8_1::mm::VM_CONTEXT0_PROTECTION_FAULT_STATUS,
    ),
    (
        "VM_CONTEXT0_PROTECTION_FAULT_ADDR",
        gmc_8_1::mm::VM_CONTEXT0_PROTECTION_FAULT_ADDR,
    ),
    ("SRBM_STATUS", oss_3_0::mm::SRBM_STATUS),
    ("SRBM_STATUS2", oss_3_0::mm::SRBM_STATUS2),
];

/// `golden_settings_polaris10_a11` de `sdma_v3_0.c` (en VI, `tmp |= or_mask`).
const SDMA_GOLDEN: &[(u32, u32, u32)] = {
    use oss_3_0::mm as o;
    &[
        (o::SDMA0_CHICKEN_BITS, 0xfc91_0007, 0x0081_0007),
        (o::SDMA0_CLK_CTRL, 0xff00_0fff, 0x0000_0000),
        (o::SDMA0_GFX_IB_CNTL, 0x800f_0111, 0x0000_0100),
        (o::SDMA0_RLC0_IB_CNTL, 0x800f_0111, 0x0000_0100),
        (o::SDMA0_RLC1_IB_CNTL, 0x800f_0111, 0x0000_0100),
        (o::SDMA1_CHICKEN_BITS, 0xfc91_0007, 0x0081_0007),
        (o::SDMA1_CLK_CTRL, 0xff00_0fff, 0x0000_0000),
        (o::SDMA1_GFX_IB_CNTL, 0x800f_0111, 0x0000_0100),
        (o::SDMA1_RLC0_IB_CNTL, 0x800f_0111, 0x0000_0100),
        (o::SDMA1_RLC1_IB_CNTL, 0x800f_0111, 0x0000_0100),
    ]
};

fn rmw(c: &mut dyn Card, reg: u32, f: impl FnOnce(u32) -> u32) {
    let v = c.reg_read(reg);
    c.reg_write(reg, f(v));
}

/// La parte de `gmc_v8_0_mc_program` que define dónde ve la VRAM el MC: apertura del
/// sistema sobre toda la VRAM, AGP vacío (`amdgpu_gmc_set_agp_default`: BOT > TOP) y
/// lectura/escritura del framebuffer por el bus. No toca HDP ni VGA (sin pantalla) ni
/// GART. `scratch` es la página por defecto (`mem_scratch`). Devuelve lo que había.
pub fn mc_program(
    c: &mut dyn Card,
    vram_bytes: u64,
    scratch: u64,
    log: &mut String,
) -> Vec<(&'static str, u32)> {
    use gmc_8_1::mm as m;
    let regs: &[(&str, u32)] = &[
        (
            "MC_VM_SYSTEM_APERTURE_LOW_ADDR",
            m::MC_VM_SYSTEM_APERTURE_LOW_ADDR,
        ),
        (
            "MC_VM_SYSTEM_APERTURE_HIGH_ADDR",
            m::MC_VM_SYSTEM_APERTURE_HIGH_ADDR,
        ),
        (
            "MC_VM_SYSTEM_APERTURE_DEFAULT_ADDR",
            m::MC_VM_SYSTEM_APERTURE_DEFAULT_ADDR,
        ),
        ("MC_VM_AGP_BASE", m::MC_VM_AGP_BASE),
        ("MC_VM_AGP_TOP", m::MC_VM_AGP_TOP),
        ("MC_VM_AGP_BOT", m::MC_VM_AGP_BOT),
        ("BIF_FB_EN", polaris_regs::bif_5_0::mm::BIF_FB_EN),
        ("MC_VM_MX_L1_TLB_CNTL", m::MC_VM_MX_L1_TLB_CNTL),
        ("VM_CONTEXT0_CNTL", m::VM_CONTEXT0_CNTL),
    ];
    let before = dump(c, regs);
    let start = crate::smu_load::vram_mc_base(c);
    let end = start + vram_bytes - 1;
    c.reg_write(m::MC_VM_SYSTEM_APERTURE_LOW_ADDR, (start >> 12) as u32);
    c.reg_write(m::MC_VM_SYSTEM_APERTURE_HIGH_ADDR, (end >> 12) as u32);
    c.reg_write(
        m::MC_VM_SYSTEM_APERTURE_DEFAULT_ADDR,
        ((start + scratch) >> 12) as u32,
    );
    c.reg_write(m::MC_VM_AGP_BASE, 0);
    c.reg_write(m::MC_VM_AGP_TOP, 0);
    c.reg_write(m::MC_VM_AGP_BOT, (0xffff_ffff_ffffu64 >> 22) as u32);
    c.reg_write(polaris_regs::bif_5_0::mm::BIF_FB_EN, 3);
    let after = dump(c, regs);
    let _ = writeln!(log, "MC: VRAM MC {start:#x}..={end:#x}");
    for ((n, b), (_, a)) in before.iter().zip(&after) {
        let _ = writeln!(log, "  {n:<36} {b:#010x} -> {a:#010x}");
    }
    before
}

/// `sdma_v3_0_enable(false)` en las dos instancias: anillos e IB apagados y motor en HALT.
pub fn sdma_halt(c: &mut dyn Card) {
    use oss_3_0::{fields as f, mm as o};
    for (rb, ib, f32) in [
        (
            o::SDMA0_GFX_RB_CNTL,
            o::SDMA0_GFX_IB_CNTL,
            o::SDMA0_F32_CNTL,
        ),
        (
            o::SDMA1_GFX_RB_CNTL,
            o::SDMA1_GFX_IB_CNTL,
            o::SDMA1_F32_CNTL,
        ),
    ] {
        rmw(c, rb, |v| f::SDMA0_GFX_RB_CNTL::RB_ENABLE.set(v, 0));
        rmw(c, ib, |v| f::SDMA0_GFX_IB_CNTL::IB_ENABLE.set(v, 0));
        rmw(c, f32, |v| f::SDMA0_F32_CNTL::HALT.set(v, 1));
    }
}

/// Detiene SDMA con escrituras puras, sin leer registros. Para rutas de fallo
/// donde una lectura MMIO podría no completarse.
pub fn sdma_halt_write_only(c: &mut dyn Card) {
    use oss_3_0::{fields as f, mm as o};
    for (rb, ib, f32) in [
        (
            o::SDMA0_GFX_RB_CNTL,
            o::SDMA0_GFX_IB_CNTL,
            o::SDMA0_F32_CNTL,
        ),
        (
            o::SDMA1_GFX_RB_CNTL,
            o::SDMA1_GFX_IB_CNTL,
            o::SDMA1_F32_CNTL,
        ),
    ] {
        c.reg_write(rb, 0);
        c.reg_write(ib, 0);
        c.reg_write(f32, f::SDMA0_F32_CNTL::HALT.set(0, 1));
    }
}

/// Desplazamiento de registros de SDMA1 respecto de SDMA0 (`SDMA1_REGISTER_OFFSET`).
pub const SDMA1_OFFSET: u32 = 0x200;

/// Qué pone en el anillo la prueba de SDMA.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SdmaTest {
    /// `WRITE_LINEAR` de `0xDEADBEEF` (como `sdma_v3_0_ring_test_ring`).
    Write,
    /// `WRITE_LINEAR` y luego FENCE con `seq` y TRAP (como `sdma_v3_0_ring_emit_fence`).
    /// `trap` enciende `SDMA0_CNTL.TRAP_ENABLE` para que el TRAP llegue al IH.
    Fence { seq: u32, trap: bool },
    /// Escribe un dword en la apertura GART de VMID0 (la dirección GPU, no IOVA).
    HostWrite { gpu_addr: u64 },
}

/// Etapa B (SDMA0), D (SDMA1) y E/F (fences). `instance` es 0 o 1.
pub fn sdma_ring_test(
    c: &mut dyn Card,
    l: &RingLayout,
    instance: u32,
    test: SdmaTest,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    sdma_ring_test_inner(c, l, instance, test, Via::default(), log, step)
}

/// Por dónde ve el motor la memoria y cómo recibe WPTR (por defecto: VRAM y MMIO).
#[derive(Clone, Copy, Default)]
struct Via<'a> {
    /// Búfer del host para `SdmaTest::HostWrite` (se lee aquí el resultado).
    host: Option<&'a dyn HostMem>,
    /// BAR2: WPTR por doorbell en vez de MMIO.
    doorbell: Option<&'a dyn crate::doorbell::DoorbellBar>,
}

fn sdma_ring_test_inner(
    c: &mut dyn Card,
    l: &RingLayout,
    instance: u32,
    test: SdmaTest,
    via: Via<'_>,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    use oss_3_0::{fields as f, mm as o};
    let Via { host, doorbell } = via;
    let off = if instance == 0 { 0 } else { SDMA1_OFFSET };
    let r = |reg: u32| reg + off;
    let name = if instance == 0 { "SDMA0" } else { "SDMA1" };
    let (ring_off, wb_rptr, wb_test, wb_fence) = if instance == 0 {
        (l.sdma_ring, WB_SDMA_RPTR, WB_SDMA_TEST, WB_FENCE_SDMA0)
    } else {
        (l.sdma1_ring, WB_SDMA1_RPTR, WB_SDMA1_TEST, WB_FENCE_SDMA1)
    };
    let mut vram = Vram::new();
    // Memoria: anillo de NOP, writeback y los dwords de prueba.
    let nops = vec![sdma::RING_NOP; RING_DW];
    let bytes: Vec<u8> = nops.iter().flat_map(|d| d.to_le_bytes()).collect();
    vram.write_bytes(c, ring_off, &bytes);
    for o in [wb_rptr, WB_POLL, wb_fence, wb_fence + 4] {
        vram.write32(c, l.wb + o, 0);
    }
    vram.write32(c, l.wb + wb_test, 0xCAFE_DEAD);

    let trap = matches!(test, SdmaTest::Fence { trap: true, .. });
    sdma_start(c, l, instance, trap, doorbell.is_some(), step);
    // Paquetes (relleno a 16 dwords como amdgpu_ring_commit).
    let mut buf = [sdma::RING_NOP; 16];
    let mut s = Stream::new(&mut buf);
    let target = match test {
        SdmaTest::HostWrite { gpu_addr } => gpu_addr,
        _ => l.mc(l.wb + wb_test),
    };
    let _ = sdma::write_linear(&mut s, target, &[0xDEAD_BEEF]);
    let fence_addr = l.mc(l.wb + wb_fence);
    if let SdmaTest::Fence { seq, .. } = test {
        let _ = sdma::fence(&mut s, fence_addr, u64::from(seq), false);
    }
    let pkt: Vec<u8> = buf.iter().flat_map(|d| d.to_le_bytes()).collect();
    vram.write_bytes(c, ring_off, &pkt);
    flush_hdp(c);
    step(&format!("{name}: arrancar y publicar WPTR"));
    // Deshaltar y publicar WPTR (bytes).
    rmw(c, r(o::SDMA0_F32_CNTL), |v| {
        f::SDMA0_F32_CNTL::HALT.set(v, 0)
    });
    let wp = (buf.len() * 4) as u32;
    if let Some(db) = doorbell {
        step(&format!("{name}: WPTR por BAR2 doorbell"));
        db.write32(if instance == 0 { 0x1e0 * 4 } else { 0x1e1 * 4 }, wp);
    } else {
        c.reg_write(r(o::SDMA0_GFX_RB_WPTR), wp);
    }

    step(&format!("{name}: sondear el resultado"));
    let (want_off, want) = match test {
        SdmaTest::Write | SdmaTest::HostWrite { .. } => (wb_test, 0xDEAD_BEEF),
        SdmaTest::Fence { seq, .. } => (wb_fence, seq),
    };
    let mut seen = 0;
    let waited = if let SdmaTest::HostWrite { .. } = test {
        let h = host.expect("HostWrite necesita un búfer host");
        wait_for(c, TIMEOUT_US, |_| {
            seen = h.read32(0);
            seen == 0xDEAD_BEEF
        })
    } else {
        wait_for(c, TIMEOUT_US, |c| {
            invalidate_hdp(c);
            seen = Vram::new().read32(c, l.wb + want_off);
            seen == want
        })
    };
    step(&format!("{name}: leer estado"));
    let names: [[&'static str; 7]; 2] = [
        [
            "SDMA0_STATUS_REG",
            "SDMA0_F32_CNTL",
            "SDMA0_CNTL",
            "SDMA0_GFX_RB_CNTL",
            "SDMA0_GFX_RB_RPTR",
            "SDMA0_GFX_RB_WPTR",
            "SDMA0_GFX_CONTEXT_STATUS",
        ],
        [
            "SDMA1_STATUS_REG",
            "SDMA1_F32_CNTL",
            "SDMA1_CNTL",
            "SDMA1_GFX_RB_CNTL",
            "SDMA1_GFX_RB_RPTR",
            "SDMA1_GFX_RB_WPTR",
            "SDMA1_GFX_CONTEXT_STATUS",
        ],
    ];
    let mut regs: Vec<(&'static str, u32)> = names[instance.min(1) as usize]
        .iter()
        .zip([
            o::SDMA0_STATUS_REG,
            o::SDMA0_F32_CNTL,
            o::SDMA0_CNTL,
            o::SDMA0_GFX_RB_CNTL,
            o::SDMA0_GFX_RB_RPTR,
            o::SDMA0_GFX_RB_WPTR,
            o::SDMA0_GFX_CONTEXT_STATUS,
        ])
        .map(|(&n, reg)| (n, c.reg_read(r(reg))))
        .collect();
    regs.push(("WB RPTR", vram.read32(c, l.wb + wb_rptr)));
    regs.push(("WB prueba", vram.read32(c, l.wb + wb_test)));
    regs.push(("WB fence", vram.read32(c, l.wb + wb_fence)));
    regs.extend(dump(c, VM_REGS));
    // Siempre se deja SDMA detenido al terminar: la tarjeta se resetea al cerrar VFIO.
    // TRAP_ENABLE se apaga para no dejar interrupciones pendientes.
    sdma_halt(c);
    rmw(c, r(o::SDMA0_GFX_DOORBELL), |v| {
        f::SDMA0_GFX_DOORBELL::ENABLE.set(v, 0)
    });
    rmw(c, r(o::SDMA0_CNTL), |v| {
        f::SDMA0_CNTL::TRAP_ENABLE.set(v, 0)
    });
    let res = RingResult {
        passed: waited.is_some(),
        waited_us: waited,
        seen,
        regs,
    };
    let what = match test {
        SdmaTest::Write => "0xDEADBEEF".to_string(),
        SdmaTest::HostWrite { .. } => "0xDEADBEEF en host".to_string(),
        SdmaTest::Fence { seq, .. } => format!("fence {seq:#x}"),
    };
    let _ = writeln!(
        log,
        "{name}: {} {what} (leído {:#010x}{})",
        if res.passed {
            "escribió"
        } else {
            "NO escribió"
        },
        res.seen,
        res.waited_us
            .map(|u| format!(", {u} us"))
            .unwrap_or_default()
    );
    describe(&res, log);
    res
}

/// `sdma_v3_0_hw_init` + `gfx_resume` para una instancia: golden, anillo en
/// `l.sdma_ring`/`l.sdma1_ring` con RPTR en el writeback, WPTR por MMIO o doorbell.
/// Deja el motor detenido (HALT): quien publique WPTR debe deshaltarlo.
pub fn sdma_start(
    c: &mut dyn Card,
    l: &RingLayout,
    instance: u32,
    trap: bool,
    doorbell: bool,
    step: &mut dyn FnMut(&str),
) {
    use oss_3_0::{fields as f, mm as o};
    let off = if instance == 0 { 0 } else { SDMA1_OFFSET };
    let r = |reg: u32| reg + off;
    let name = if instance == 0 { "SDMA0" } else { "SDMA1" };
    step(&format!("{name}: golden y motor detenido"));
    // sdma_v3_0_hw_init: golden, luego start (ctx switch off, halt).
    for &(reg, and, or) in SDMA_GOLDEN {
        rmw(c, reg, |v| (v & !and) | or);
    }
    rmw(c, r(o::SDMA0_CNTL), |v| {
        let v = f::SDMA0_CNTL::AUTO_CTXSW_ENABLE.set(v, 0);
        let v = f::SDMA0_CNTL::ATC_L1_ENABLE.set(v, 1);
        f::SDMA0_CNTL::TRAP_ENABLE.set(v, u32::from(trap))
    });
    sdma_halt(c);
    sdma_program(c, l, instance, trap, doorbell, step);
}

/// Registros del anillo de una instancia (`sdma_v3_0_gfx_resume`), sin tocar la otra.
/// Los motores deben estar detenidos (`sdma_halt`), como en amdgpu, que detiene una vez
/// y programa las dos.
pub fn sdma_program(
    c: &mut dyn Card,
    l: &RingLayout,
    instance: u32,
    trap: bool,
    doorbell: bool,
    step: &mut dyn FnMut(&str),
) {
    use oss_3_0::{fields as f, mm as o};
    let off = if instance == 0 { 0 } else { SDMA1_OFFSET };
    let r = |reg: u32| reg + off;
    let name = if instance == 0 { "SDMA0" } else { "SDMA1" };
    let (ring_off, wb_rptr) = if instance == 0 {
        (l.sdma_ring, WB_SDMA_RPTR)
    } else {
        (l.sdma1_ring, WB_SDMA1_RPTR)
    };
    let _ = trap; // TRAP_ENABLE va en `sdma_start` (SDMA0_CNTL).

    step(&format!("{name}: registros del anillo"));
    // sdma_v3_0_gfx_resume para esta instancia.
    for vmid in 0..16 {
        c.reg_write(
            o::SRBM_GFX_CNTL,
            oss_3_0::fields::SRBM_GFX_CNTL::VMID.set(0, vmid),
        );
        c.reg_write(r(o::SDMA0_GFX_VIRTUAL_ADDR), 0);
        c.reg_write(r(o::SDMA0_GFX_APE1_CNTL), 0);
    }
    c.reg_write(o::SRBM_GFX_CNTL, 0);
    let gb = c.reg_read(gfx_8_0::mm::GB_ADDR_CONFIG);
    c.reg_write(r(o::SDMA0_TILING_CONFIG), gb & 0x70);
    c.reg_write(r(o::SDMA0_SEM_WAIT_FAIL_TIMER_CNTL), 0);
    let rb_bufsz = RING_DW.trailing_zeros();
    let mut rb = c.reg_read(r(o::SDMA0_GFX_RB_CNTL));
    rb = f::SDMA0_GFX_RB_CNTL::RB_SIZE.set(rb, rb_bufsz);
    rb = f::SDMA0_GFX_RB_CNTL::RB_VMID.set(rb, 0);
    c.reg_write(r(o::SDMA0_GFX_RB_CNTL), rb);
    c.reg_write(r(o::SDMA0_GFX_RB_RPTR), 0);
    c.reg_write(r(o::SDMA0_GFX_RB_WPTR), 0);
    c.reg_write(r(o::SDMA0_GFX_IB_RPTR), 0);
    c.reg_write(r(o::SDMA0_GFX_IB_OFFSET), 0);
    let rptr_wb = l.mc(l.wb + wb_rptr);
    c.reg_write(r(o::SDMA0_GFX_RB_RPTR_ADDR_HI), (rptr_wb >> 32) as u32);
    c.reg_write(
        r(o::SDMA0_GFX_RB_RPTR_ADDR_LO),
        rptr_wb as u32 & 0xffff_fffc,
    );
    rb = f::SDMA0_GFX_RB_CNTL::RPTR_WRITEBACK_ENABLE.set(rb, 1);
    let ring = l.mc(ring_off);
    c.reg_write(r(o::SDMA0_GFX_RB_BASE), (ring >> 8) as u32);
    c.reg_write(r(o::SDMA0_GFX_RB_BASE_HI), (ring >> 40) as u32);
    if doorbell {
        let index = if instance == 0 { 0x1e0 } else { 0x1e1 };
        rmw(c, r(o::SDMA0_GFX_DOORBELL), |v| {
            let v = f::SDMA0_GFX_DOORBELL::OFFSET.set(v, index);
            f::SDMA0_GFX_DOORBELL::ENABLE.set(v, 1)
        });
    } else {
        rmw(c, r(o::SDMA0_GFX_DOORBELL), |v| {
            f::SDMA0_GFX_DOORBELL::ENABLE.set(v, 0)
        });
    }
    let poll = l.mc(l.wb + WB_POLL);
    c.reg_write(r(o::SDMA0_GFX_RB_WPTR_POLL_ADDR_LO), poll as u32);
    c.reg_write(r(o::SDMA0_GFX_RB_WPTR_POLL_ADDR_HI), (poll >> 32) as u32);
    rmw(c, r(o::SDMA0_GFX_RB_WPTR_POLL_CNTL), |v| {
        f::SDMA0_GFX_RB_WPTR_POLL_CNTL::ENABLE.set(v, 0)
    });
    rb = f::SDMA0_GFX_RB_CNTL::RB_ENABLE.set(rb, 1);
    c.reg_write(r(o::SDMA0_GFX_RB_CNTL), rb);
    rmw(c, r(o::SDMA0_GFX_IB_CNTL), |v| {
        f::SDMA0_GFX_IB_CNTL::IB_ENABLE.set(v, 1)
    });
}

/// Etapa B: SDMA0 escribe `0xDEADBEEF` en VRAM.
pub fn sdma0_ring_test(
    c: &mut dyn Card,
    l: &RingLayout,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    sdma_ring_test(c, l, 0, SdmaTest::Write, log, step)
}

/// Prueba SDMA por el BAR2 doorbell en vez de publicar WPTR por MMIO.
pub fn sdma_ring_test_doorbell(
    c: &mut dyn Card,
    l: &RingLayout,
    instance: u32,
    doorbell: &dyn crate::doorbell::DoorbellBar,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    let index = if instance == 0 { 0x1e0 } else { 0x1e1 };
    if doorbell.len() < (index + 1) * 4 {
        let _ = writeln!(log, "BAR2 demasiado pequeño para SDMA{instance}");
        return RingResult::default();
    }
    sdma_ring_test_inner(
        c,
        l,
        instance,
        SdmaTest::Write,
        Via {
            host: None,
            doorbell: Some(doorbell),
        },
        log,
        step,
    )
}

/// VMID0: SDMA0 escribe en una página host a través de la GART y VFIO.
/// No confundir `gpu_addr` (apertura GMC) con `target.bus_addr()` (IOVA PCIe).
pub fn sdma_host_write(
    c: &mut dyn Card,
    l: &RingLayout,
    gpu_addr: u64,
    target: &dyn HostMem,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    target.write32(0, 0xCAFE_DEAD);
    let r = sdma_ring_test_inner(
        c,
        l,
        0,
        SdmaTest::HostWrite { gpu_addr },
        Via {
            host: Some(target),
            doorbell: None,
        },
        log,
        step,
    );
    let _ = writeln!(
        log,
        "GART host: GPU {gpu_addr:#x}, IOVA {:#x}, leído {:#x}",
        target.bus_addr(),
        r.seen
    );
    r
}

/// `gfx_v8_0_rlc_stop` + `_reset` + `_start` (sin `init_pg`: PG queda apagado).
fn rlc_resume(c: &mut dyn Card, step: &mut dyn FnMut(&str)) {
    use gfx_8_0::{fields as f, mm as g};
    step("C: RLC_CNTL.RLC_ENABLE_F32 = 0");
    rmw(c, g::RLC_CNTL, |v| f::RLC_CNTL::RLC_ENABLE_F32.set(v, 0));
    step("C: esperar RLC_SERDES (escritura difundida a todos los SE/SH)");
    c.reg_write(g::GRBM_GFX_INDEX, GRBM_GFX_INDEX_BROADCAST);
    wait_for(c, TIMEOUT_US, |c| {
        c.reg_read(g::RLC_SERDES_CU_MASTER_BUSY) == 0
    });
    wait_for(c, TIMEOUT_US, |c| {
        c.reg_read(g::RLC_SERDES_NONCU_MASTER_BUSY) & NONCU_BUSY == 0
    });
    step("C: GRBM_SOFT_RESET.SOFT_RESET_RLC");
    rmw(c, g::GRBM_SOFT_RESET, |v| {
        f::GRBM_SOFT_RESET::SOFT_RESET_RLC.set(v, 1)
    });
    c.delay_us(50);
    rmw(c, g::GRBM_SOFT_RESET, |v| {
        f::GRBM_SOFT_RESET::SOFT_RESET_RLC.set(v, 0)
    });
    c.delay_us(50);
    step("C: RLC_CNTL.RLC_ENABLE_F32 = 1");
    rmw(c, g::RLC_CNTL, |v| f::RLC_CNTL::RLC_ENABLE_F32.set(v, 1));
    c.delay_us(50);
}

/// `GRBM_GFX_INDEX` con escritura difundida a todas las instancias, SH y SE.
const GRBM_GFX_INDEX_BROADCAST: u32 = 0xe000_0000;
/// SE, GC, TC0 y TC1 de `RLC_SERDES_NONCU_MASTER_BUSY` (`gfx_v8_0_wait_for_rlc_serdes`).
const NONCU_BUSY: u32 = 0xffff | 0x1_0000 | 0x4_0000 | 0x8_0000;

fn gui_idle_interrupt(c: &mut dyn Card, on: bool) {
    use gfx_8_0::{fields::CP_INT_CNTL_RING0 as f, mm as g};
    let b = u32::from(on);
    rmw(c, g::CP_INT_CNTL_RING0, |v| {
        let v = f::CNTX_BUSY_INT_ENABLE.set(v, b);
        let v = f::CNTX_EMPTY_INT_ENABLE.set(v, b);
        let v = f::CMP_BUSY_INT_ENABLE.set(v, b);
        f::GFX_IDLE_INT_ENABLE.set(v, b)
    });
}

/// `gfx_v8_0_cp_gfx_enable`.
pub fn cp_gfx_enable(c: &mut dyn Card, on: bool) {
    use gfx_8_0::{fields::CP_ME_CNTL as f, mm as g};
    let h = u32::from(!on);
    rmw(c, g::CP_ME_CNTL, |v| {
        let v = f::ME_HALT.set(v, h);
        let v = f::PFP_HALT.set(v, h);
        f::CE_HALT.set(v, h)
    });
    c.delay_us(50);
}

/// Etapa C: el CP escribe `0xDEADBEEF` en `SCRATCH_REG0`.
pub fn gfx_ring_test(
    c: &mut dyn Card,
    l: &RingLayout,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    gfx_ring_test_with(c, l, None, log, step)
}

/// Como [`gfx_ring_test`]; con `fence = Some((seq, irq))` agrega después
/// `EVENT_WRITE_EOP` (`gfx_v8_0_ring_emit_fence_gfx`) y la prueba pasa cuando la
/// fence aparece en VRAM. `irq` pide la interrupción (`INT_SEL` 2) y enciende
/// `CP_INT_CNTL_RING0.TIME_STAMP_INT_ENABLE`.
pub fn gfx_ring_test_with(
    c: &mut dyn Card,
    l: &RingLayout,
    fence: Option<(u32, bool)>,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    gfx_ring_test_inner(
        c,
        l,
        GfxRun {
            fence,
            ..GfxRun::new(l)
        },
        log,
        step,
    )
}

/// Índice de doorbell de GFX0 (`AMDGPU_DOORBELL_GFX_RING0`).
pub const DOORBELL_GFX0: u32 = 0x20;

/// Shaders gfx803 ensamblados con LLVM 20 (`shaders/probe-gfx803*.s`). Cada uno
/// recibe la dirección MC de salida en SGPR0/1 y escribe su propia firma, salvo el
/// bucle, que no termina y sirve para ver la wave por `SQ_IND_INDEX`.
pub const SHADER_PROBE: &[u8; 32] = include_bytes!("shaders/probe-gfx803.bin");
pub const SHADER_PROBE_MUBUF: &[u8; 36] = include_bytes!("shaders/probe-gfx803-mubuf.bin");
pub const SHADER_PROBE_SMEM: &[u8; 32] = include_bytes!("shaders/probe-gfx803-smem.bin");
pub const SHADER_PROBE_LOOP: &[u8; 8] = include_bytes!("shaders/probe-gfx803-loop.bin");
pub const SHADER_SIGNATURE: u32 = 0x4b49_5100;
pub const SHADER_SIGNATURE_MUBUF: u32 = 0x4b49_5101;
pub const SHADER_SIGNATURE_SMEM: u32 = 0x4b49_5102;
const SHADER_GUARD: u32 = 0xcafe_dead;
/// Dwords del anillo para cada variante (8 por anillo de 4 KiB).
const SHADER_SLOT_DW: u32 = 128;

/// `SH_MEM_CONFIG` de VMID 0 en `gfx_v8_0_constants_init`: MTYPE UC, sin alinear.
pub const SH_MEM_CONFIG_VMID0: u32 = (3 << 5) | (3 << 8) | (3 << 3);
/// `SH_STATIC_MEM_CONFIG`: SWIZZLE_ENABLE 1, ELEMENT_SIZE 1, INDEX_STRIDE 3.
pub const SH_STATIC_MEM_CONFIG_AMDGPU: u32 = 1 | (1 << 1) | (3 << 3);

/// `golden_settings_polaris10_a11` + `polaris10_golden_common_all` de `gfx_v8_0.c`
/// (registro, and_mask, or_mask). En VI, con and_mask distinto de todo-unos,
/// `tmp = (tmp & !and) | or`.
pub const GFX_GOLDEN_POLARIS10: &[(u32, u32, u32)] = {
    use gfx_8_0::mm as g;
    &[
        (gmc_8_1::mm::ATC_MISC_CG, 0x000c_0fc0, 0x000c_0200),
        (g::CB_HW_CONTROL, 0x0001_f3cf, 0x0000_7208),
        (g::CB_HW_CONTROL_2, 0x0f00_0000, 0x0f00_0000),
        (g::CB_HW_CONTROL_3, 0x0000_01ff, 0x0000_0040),
        (g::DB_DEBUG2, 0xf00f_ffff, 0x0000_0400),
        (g::PA_SC_ENHANCE, 0xffff_ffff, 0x2000_0001),
        (g::PA_SC_LINE_STIPPLE_STATE, 0x0000_ff0f, 0x0000_0000),
        (g::PA_SC_RASTER_CONFIG, 0x3f3f_ffff, 0x1600_0012),
        (g::PA_SC_RASTER_CONFIG_1, 0x0000_003f, 0x0000_002a),
        (g::RLC_CGCG_CGLS_CTRL, 0x0000_0003, 0x0001_003c),
        (g::RLC_CGCG_CGLS_CTRL_3D, 0xffff_ffff, 0x0001_003c),
        (g::SQ_CONFIG, 0x07f8_0000, 0x0718_0000),
        (g::TA_CNTL_AUX, 0x000f_000f, 0x000b_0000),
        (g::TCC_CTRL, 0x0010_0000, 0xf31f_ff7f),
        (g::TCP_ADDR_CONFIG, 0x0000_03ff, 0x0000_00f7),
        (g::TCP_CHAN_STEER_HI, 0xffff_ffff, 0x0000_0000),
        (g::VGT_RESET_DEBUG, 0x0000_0004, 0x0000_0004),
        (g::GRBM_GFX_INDEX, 0xffff_ffff, 0xe000_0000),
        (g::PA_SC_RASTER_CONFIG, 0xffff_ffff, 0x1600_0012),
        (g::PA_SC_RASTER_CONFIG_1, 0xffff_ffff, 0x0000_002a),
        (g::GB_ADDR_CONFIG, 0xffff_ffff, 0x2201_1003),
        (g::SPI_RESOURCE_RESERVE_CU_0, 0xffff_ffff, 0x0000_0800),
        (g::SPI_RESOURCE_RESERVE_CU_1, 0xffff_ffff, 0x0000_0800),
        (g::SPI_RESOURCE_RESERVE_EN_CU_0, 0xffff_ffff, 0x00ff_7fbf),
        (g::SPI_RESOURCE_RESERVE_EN_CU_1, 0xffff_ffff, 0x00ff_7faf),
    ]
};

/// `gfx_v8_0_init_golden_registers` (Polaris10, sin el I2C de otras placas) y la
/// parte de `gfx_v8_0_constants_init` que no depende de tiling ni de VMID 1-15:
/// direcciones, SH_MEM de VMID 0, FIFO del SC y prioridad del SPI.
pub fn gfx_golden_and_constants(c: &mut dyn Card, log: &mut String) {
    use gfx_8_0::{fields as f, mm as g};
    for &(reg, and, or) in GFX_GOLDEN_POLARIS10 {
        let old = c.reg_read(reg);
        let new = if and == u32::MAX {
            or
        } else {
            (old & !and) | or
        };
        c.reg_write(reg, new);
        let _ = writeln!(log, "  golden {reg:#06x}: {old:#010x} -> {new:#010x}");
    }
    // CG_ACLK_CNTL.ACLK_DIVIDER = 0x18 (por el SMC).
    let aclk = crate::smu_load::smc_read(c, smu_7_1_3::ix::CG_ACLK_CNTL);
    let new = (aclk & !0x7f) | 0x18;
    crate::smu_load::smc_write(c, smu_7_1_3::ix::CG_ACLK_CNTL, new);
    let _ = writeln!(log, "  CG_ACLK_CNTL {aclk:#010x} -> {new:#010x}");
    rmw(c, g::GRBM_CNTL, |v| f::GRBM_CNTL::READ_TIMEOUT.set(v, 0xff));
    for r in [
        g::GB_ADDR_CONFIG,
        oss_3_0::mm::HDP_ADDR_CONFIG,
        dce_11_2::mm::DMIF_ADDR_CALC,
    ] {
        c.reg_write(r, 0x2201_1003);
    }
    c.reg_write(g::SH_STATIC_MEM_CONFIG, SH_STATIC_MEM_CONFIG_AMDGPU);
    c.reg_write(oss_3_0::mm::SRBM_GFX_CNTL, 0);
    c.reg_write(g::SH_MEM_CONFIG, SH_MEM_CONFIG_VMID0);
    c.reg_write(g::SH_MEM_BASES, 0);
    c.reg_write(g::SH_MEM_APE1_BASE, 1);
    c.reg_write(g::SH_MEM_APE1_LIMIT, 0);
    c.reg_write(g::GRBM_GFX_INDEX, GRBM_GFX_INDEX_BROADCAST);
    // sc_prim_fifo_size_frontend 0x20, backend 0x100, hiz 0x30, earlyz 0x130.
    let fifo = 0x20 | (0x100 << 6) | (0x30 << 15) | (0x130 << 23);
    c.reg_write(g::PA_SC_FIFO_SIZE, fifo);
    rmw(c, g::SPI_ARB_PRIORITY, |v| {
        let v = f::SPI_ARB_PRIORITY::PIPE_ORDER_TS0.set(v, 2);
        let v = f::SPI_ARB_PRIORITY::PIPE_ORDER_TS1.set(v, 2);
        let v = f::SPI_ARB_PRIORITY::PIPE_ORDER_TS2.set(v, 2);
        f::SPI_ARB_PRIORITY::PIPE_ORDER_TS3.set(v, 2)
    });
}

/// Una variante de la etapa N.
#[derive(Clone, Copy, Debug)]
pub struct ShaderVariant {
    pub name: &'static str,
    pub code: &'static [u8],
    /// 0 en el bucle: no escribe nada.
    pub signature: u32,
    /// `SURFACE_SYNC` (I$, K$, TC) antes del dispatch.
    pub mem_sync: bool,
    /// Escribe `COMPUTE_STATIC_THREAD_MGMT_SE0..3` en el anillo.
    pub cu_mask: Option<u32>,
    /// Aplica antes [`gfx_golden_and_constants`] (una vez basta; es persistente).
    pub golden: bool,
}

impl ShaderVariant {
    fn looping(&self) -> bool {
        self.signature == 0
    }
}

/// Escalera de la etapa N tras `20261204-224700` (máscara de CU, SURFACE_SYNC y
/// SH_MEM no bastaron): control sin cambios, luego golden + constants_init con las
/// tres rutas de escritura y al final un bucle que muestra si la wave existe.
pub const SHADER_LADDER: [ShaderVariant; 5] = [
    ShaderVariant {
        name: "N1 flat",
        code: SHADER_PROBE,
        signature: SHADER_SIGNATURE,
        mem_sync: false,
        cu_mask: None,
        golden: false,
    },
    ShaderVariant {
        name: "N2 golden flat",
        code: SHADER_PROBE,
        signature: SHADER_SIGNATURE,
        mem_sync: true,
        cu_mask: Some(0xffff_ffff),
        golden: true,
    },
    ShaderVariant {
        name: "N3 golden mubuf",
        code: SHADER_PROBE_MUBUF,
        signature: SHADER_SIGNATURE_MUBUF,
        mem_sync: true,
        cu_mask: Some(0xffff_ffff),
        golden: true,
    },
    ShaderVariant {
        name: "N4 golden smem",
        code: SHADER_PROBE_SMEM,
        signature: SHADER_SIGNATURE_SMEM,
        mem_sync: true,
        cu_mask: Some(0xffff_ffff),
        golden: true,
    },
    ShaderVariant {
        name: "N5 bucle",
        code: SHADER_PROBE_LOOP,
        signature: 0,
        mem_sync: true,
        cu_mask: Some(0xffff_ffff),
        golden: true,
    },
];

/// Una wave encontrada por `SQ_IND_INDEX` (`gfx_v8_0_read_wave_data`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WaveSeen {
    pub se: u32,
    pub cu: u32,
    pub simd: u32,
    pub wave: u32,
    pub status: u32,
    pub pc: u64,
    pub hw_id: u32,
}

#[derive(Clone, Debug, Default)]
pub struct VariantResult {
    pub name: &'static str,
    pub fence: bool,
    pub signature: u32,
    pub expected: u32,
    pub guard: u32,
    pub rptr: u32,
    pub published: u32,
    /// Solo en el bucle: waves vistas antes de matarlas.
    pub waves: Vec<WaveSeen>,
    pub looping: bool,
}
impl VariantResult {
    pub fn passed(&self) -> bool {
        let done = self.fence && self.rptr == self.published && self.guard == SHADER_GUARD;
        if self.looping {
            done && !self.waves.is_empty()
        } else {
            done && self.signature == self.expected
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ShaderProof {
    pub variants: Vec<VariantResult>,
}
impl ShaderProof {
    /// La primera variante que escribió su firma (el bucle no cuenta).
    pub fn first_pass(&self) -> Option<&VariantResult> {
        self.variants.iter().find(|v| !v.looping && v.passed())
    }
    pub fn passed(&self) -> bool {
        self.first_pass().is_some()
    }
    /// Línea corta por variante para el resumen.
    pub fn brief(&self) -> String {
        self.variants
            .iter()
            .map(|v| {
                let r = match (v.looping, v.passed(), v.fence) {
                    (true, _, false) => format!("sin-fence tras matar ({} waves)", v.waves.len()),
                    (true, _, true) if v.waves.is_empty() => "sin-wave".into(),
                    (true, _, true) => format!("{} wave(s) vista(s)", v.waves.len()),
                    (false, true, _) => "OK".into(),
                    (false, false, false) => "sin-fence".into(),
                    (false, false, true) => "sin-firma".into(),
                };
                format!("{}={r}", v.name)
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Recorre SE 0-3, CU 0-15, SIMD 0-3, wave 0-9 y devuelve las que tienen VALID.
fn scan_waves(c: &mut dyn Card) -> Vec<WaveSeen> {
    use gfx_8_0::{fields as f, mm as g};
    let read = |c: &mut dyn Card, simd: u32, wave: u32, index: u32| {
        let i = f::SQ_IND_INDEX::WAVE_ID.set(0, wave);
        let i = f::SQ_IND_INDEX::SIMD_ID.set(i, simd);
        let i = f::SQ_IND_INDEX::INDEX.set(i, index);
        c.reg_write(g::SQ_IND_INDEX, f::SQ_IND_INDEX::FORCE_READ.set(i, 1));
        c.reg_read(g::SQ_IND_DATA)
    };
    let mut seen = Vec::new();
    for se in 0..4 {
        for cu in 0..16 {
            let sel =
                f::GRBM_GFX_INDEX::INSTANCE_INDEX.set(f::GRBM_GFX_INDEX::SE_INDEX.set(0, se), cu);
            c.reg_write(g::GRBM_GFX_INDEX, sel);
            for simd in 0..4 {
                for wave in 0..10 {
                    let status = read(c, simd, wave, 0x12);
                    if f::SQ_WAVE_STATUS::VALID.get(status) == 0 {
                        continue;
                    }
                    let pc = u64::from(read(c, simd, wave, 0x18))
                        | (u64::from(read(c, simd, wave, 0x19)) << 32);
                    let hw_id = read(c, simd, wave, 0x14);
                    seen.push(WaveSeen {
                        se,
                        cu,
                        simd,
                        wave,
                        status,
                        pc,
                        hw_id,
                    });
                }
            }
        }
    }
    c.reg_write(g::GRBM_GFX_INDEX, GRBM_GFX_INDEX_BROADCAST);
    seen
}

/// Mata todas las waves (`SQ_CMD` KILL en difusión, sin filtro de VMID).
/// En `20261204-233315` la wave del anillo GFX reportó `HW_ID.VM_ID` 7 aunque el anillo
/// usa VMID 0, y el kill de `gfx_v8_0_ring_soft_recovery` con CHECK_VMID=1, VM_ID=0 no
/// la mató. Solo se usa con la GPU entera bajo esta prueba.
pub fn kill_all_waves(c: &mut dyn Card) {
    use gfx_8_0::{fields as f, mm as g};
    c.reg_write(g::GRBM_GFX_INDEX, GRBM_GFX_INDEX_BROADCAST);
    let v = f::SQ_CMD::CMD.set(0, 3);
    c.reg_write(g::SQ_CMD, f::SQ_CMD::MODE.set(v, 1));
}

fn shader_diag(c: &mut dyn Card, log: &mut String, when: &str) {
    use gfx_8_0::mm as g;
    let mut regs = vec![
        (
            "COMPUTE_STATIC_THREAD_MGMT_SE0",
            g::COMPUTE_STATIC_THREAD_MGMT_SE0,
        ),
        (
            "COMPUTE_STATIC_THREAD_MGMT_SE1",
            g::COMPUTE_STATIC_THREAD_MGMT_SE1,
        ),
        (
            "COMPUTE_STATIC_THREAD_MGMT_SE2",
            g::COMPUTE_STATIC_THREAD_MGMT_SE2,
        ),
        (
            "COMPUTE_STATIC_THREAD_MGMT_SE3",
            g::COMPUTE_STATIC_THREAD_MGMT_SE3,
        ),
        ("COMPUTE_PGM_LO", g::COMPUTE_PGM_LO),
        ("COMPUTE_PGM_RSRC1", g::COMPUTE_PGM_RSRC1),
        ("COMPUTE_PGM_RSRC2", g::COMPUTE_PGM_RSRC2),
        ("COMPUTE_USER_DATA_0", g::COMPUTE_USER_DATA_0),
        ("SH_MEM_CONFIG", g::SH_MEM_CONFIG),
        ("SH_MEM_BASES", g::SH_MEM_BASES),
        ("SH_STATIC_MEM_CONFIG", g::SH_STATIC_MEM_CONFIG),
        ("SPI_CONFIG_CNTL", g::SPI_CONFIG_CNTL),
        ("SQ_CONFIG", g::SQ_CONFIG),
        ("TCP_ADDR_CONFIG", g::TCP_ADDR_CONFIG),
        ("TCC_CTRL", g::TCC_CTRL),
        ("RLC_CGCG_CGLS_CTRL", g::RLC_CGCG_CGLS_CTRL),
        ("RLC_CGTT_MGCG_OVERRIDE", g::RLC_CGTT_MGCG_OVERRIDE),
        ("RLC_PG_CNTL", g::RLC_PG_CNTL),
        ("SPI_CSQ_WF_ACTIVE_STATUS", g::SPI_CSQ_WF_ACTIVE_STATUS),
        ("SPI_CSQ_WF_ACTIVE_COUNT_0", g::SPI_CSQ_WF_ACTIVE_COUNT_0),
        ("COMPUTE_DISPATCH_INITIATOR", g::COMPUTE_DISPATCH_INITIATOR),
        ("CP_STAT", g::CP_STAT),
        ("CP_CPC_STATUS", g::CP_CPC_STATUS),
        ("GRBM_STATUS", g::GRBM_STATUS),
        ("GRBM_STATUS_SE0", g::GRBM_STATUS_SE0),
        ("GRBM_STATUS_SE1", g::GRBM_STATUS_SE1),
        ("GRBM_STATUS_SE2", g::GRBM_STATUS_SE2),
        ("GRBM_STATUS_SE3", g::GRBM_STATUS_SE3),
    ];
    regs.push((
        "VM_CONTEXT0_PROTECTION_FAULT_STATUS",
        gmc_8_1::mm::VM_CONTEXT0_PROTECTION_FAULT_STATUS,
    ));
    for (name, reg) in regs {
        let _ = writeln!(log, "  {when} {name:<36} {:#010x}", c.reg_read(reg));
    }
}

/// CU activos por SE/SH (`gfx_v8_0_get_cu_active_bitmap`), para el registro.
fn shader_cu_map(c: &mut dyn Card, log: &mut String) {
    use gfx_8_0::{fields::GRBM_GFX_INDEX as gi, mm as g};
    for se in 0..4 {
        let sel = gi::INSTANCE_BROADCAST_WRITES.set(gi::SE_INDEX.set(0, se), 1);
        c.reg_write(g::GRBM_GFX_INDEX, sel);
        let cc = c.reg_read(g::CC_GC_SHADER_ARRAY_CONFIG);
        let user = c.reg_read(g::GC_USER_SHADER_ARRAY_CONFIG);
        let active = !((cc | user) >> 16) & 0xffff;
        let _ = writeln!(
            log,
            "  SE{se}: CC_GC_SHADER_ARRAY_CONFIG {cc:#010x} GC_USER {user:#010x} CU activos {active:#06x}"
        );
    }
    c.reg_write(g::GRBM_GFX_INDEX, GRBM_GFX_INDEX_BROADCAST);
}

/// Anillo GFX0 de 4 KiB en `l.gfx_ring`, lleno de NOP, con WPTR por doorbell (tras H,
/// el WPTR por MMIO no funciona). Deja el CP corriendo; RPTR queda en 0.
pub fn gfx_doorbell_ring_start(c: &mut dyn Card, l: &RingLayout) {
    use gfx_8_0::{fields as f, mm as g};
    let ring_dw = (RING_BYTES / 4) as u32;
    let mut vram = Vram::new();
    let nops = vec![gfx::RING_NOP; ring_dw as usize];
    let bytes: Vec<u8> = nops.iter().flat_map(|w| w.to_le_bytes()).collect();
    vram.write_bytes(c, l.gfx_ring, &bytes);
    cp_gfx_enable(c, false);
    let bufsz = (ring_dw / 2).trailing_zeros();
    let mut cntl = f::CP_RB0_CNTL::RB_BUFSZ.set(0, bufsz);
    cntl = f::CP_RB0_CNTL::RB_BLKSZ.set(cntl, bufsz - 2);
    cntl = f::CP_RB0_CNTL::MTYPE.set(cntl, 3);
    cntl = f::CP_RB0_CNTL::MIN_IB_AVAILSZ.set(cntl, 1);
    c.reg_write(g::CP_RB_WPTR_DELAY, 0);
    c.reg_write(g::CP_RB_VMID, 0);
    c.reg_write(g::CP_RB0_CNTL, cntl);
    c.reg_write(g::CP_RB0_CNTL, cntl | f::CP_RB0_CNTL::RB_RPTR_WR_ENA.mask);
    c.reg_write(g::CP_RB0_WPTR, 0);
    let rptr_wb = l.mc(l.wb + WB_GFX_RPTR);
    c.reg_write(g::CP_RB0_RPTR_ADDR, rptr_wb as u32);
    c.reg_write(g::CP_RB0_RPTR_ADDR_HI, (rptr_wb >> 32) as u32 & 0xff);
    c.delay_us(1000);
    c.reg_write(g::CP_RB0_CNTL, cntl);
    let ring = l.mc(l.gfx_ring) >> 8;
    c.reg_write(g::CP_RB0_BASE, ring as u32);
    c.reg_write(g::CP_RB0_BASE_HI, (ring >> 32) as u32);
    rmw(c, g::CP_RB_DOORBELL_CONTROL, |v| {
        let v = f::CP_RB_DOORBELL_CONTROL::DOORBELL_OFFSET.set(v, DOORBELL_GFX0);
        f::CP_RB_DOORBELL_CONTROL::DOORBELL_EN.set(v, 1)
    });
    c.reg_write(
        g::CP_RB_DOORBELL_RANGE_LOWER,
        f::CP_RB_DOORBELL_RANGE_LOWER::DOORBELL_RANGE_LOWER.set(0, DOORBELL_GFX0),
    );
    c.reg_write(
        g::CP_RB_DOORBELL_RANGE_UPPER,
        f::CP_RB_DOORBELL_RANGE_UPPER::DOORBELL_RANGE_UPPER.mask,
    );
    c.reg_write(g::CP_MAX_CONTEXT, 7);
    c.reg_write(g::CP_ENDIAN_SWAP, 0);
    c.reg_write(g::CP_DEVICE_ID, 1);
    cp_gfx_enable(c, true);
}

/// Etapa N: lanza un hilo gfx803 por cada variante de `variants` y comprueba que el
/// shader (no solo el CP) escribió. Cada variante usa su propio tramo de
/// `SHADER_SLOT_DW` dwords en el anillo; el WPTR avanza sin reiniciar el anillo,
/// porque tras H el CP ignora los WPTR por MMIO. Requiere el BAR2 de GFX0.
pub fn gfx_shader_probe(
    c: &mut dyn Card,
    l: &RingLayout,
    doorbell: &dyn crate::doorbell::DoorbellBar,
    code_off: u64,
    variants: &[ShaderVariant],
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> ShaderProof {
    use gfx_8_0::{fields as f, mm as g};
    let mut proof = ShaderProof::default();
    let ring_dw = (RING_BYTES / 4) as u32;
    if doorbell.len() < (DOORBELL_GFX0 as usize + 1) * 4
        || !code_off.is_multiple_of(256)
        || code_off < l.end
        || variants.len() as u32 * SHADER_SLOT_DW >= ring_dw
    {
        let _ = writeln!(log, "shader: BAR2/código/variantes inválido");
        return proof;
    }
    if c.reg_read(g::RLC_CNTL) & 1 == 0 {
        let _ = writeln!(log, "shader: RLC no activo");
        return proof;
    }
    let mut vram = Vram::new();
    shader_cu_map(c, log);
    shader_diag(c, log, "antes");

    step("shader: anillo GFX nuevo con doorbell");
    vram.write32(c, l.wb + WB_FENCE_GFX, 0);
    gfx_doorbell_ring_start(c, l);
    let start_rptr = c.reg_read(g::CP_RB0_RPTR);
    let _ = writeln!(log, "shader: RPTR inicial {start_rptr}");
    let mut golden_done = false;

    for (k, v) in variants.iter().enumerate() {
        let k = k as u32;
        let code = code_off + u64::from(k) * 2 * PAGE;
        let out = code + PAGE;
        let seq = 0x51 + k;
        let _ = writeln!(log, "\n-- {} (EMPEZADA)", v.name);
        step(&format!("shader: {} EMPEZADA", v.name));
        if v.golden && !golden_done {
            step("shader: golden de GFX y constants_init (EMPEZADA)");
            let _ = writeln!(log, "  golden + constants_init:");
            gfx_golden_and_constants(c, log);
            golden_done = true;
        }
        vram.write_bytes(c, code, v.code);
        vram.write32(c, out, SHADER_GUARD);
        vram.write32(c, out + 4, SHADER_GUARD);
        let mut buf = vec![gfx::RING_NOP; SHADER_SLOT_DW as usize];
        let mut s = Stream::new(&mut buf);
        let built = (!v.mem_sync || gfx::mem_sync(&mut s).is_ok())
            && gfx::dispatch_gfx803(&mut s, l.mc(code), l.mc(out), v.cu_mask).is_ok()
            && gfx::fence_gfx(
                &mut s,
                l.mc(l.wb + WB_FENCE_GFX),
                u64::from(seq),
                gfx::FenceFlags::default(),
            )
            .is_ok();
        if !built {
            let _ = writeln!(log, "  paquetes no caben en {SHADER_SLOT_DW} dwords");
            return proof;
        }
        let slot = (start_rptr + k * SHADER_SLOT_DW) % ring_dw;
        let bytes: Vec<u8> = buf.iter().flat_map(|w| w.to_le_bytes()).collect();
        vram.write_bytes(c, l.gfx_ring + u64::from(slot) * 4, &bytes);
        flush_hdp(c);
        let published = (slot + SHADER_SLOT_DW) % ring_dw;
        doorbell.write32(DOORBELL_GFX0 as usize * 4, published);
        let mut waves = Vec::new();
        if v.looping() {
            // La wave no termina: el CS_PARTIAL_FLUSH retiene el fence hasta matarla.
            c.delay_us(2000);
            waves = scan_waves(c);
            let _ = writeln!(log, "  waves vistas: {}", waves.len());
            for w in waves.iter().take(16) {
                let _ = writeln!(
                    log,
                    "    SE{} CU{} SIMD{} wave{}: STATUS {:#010x} PC {:#x} HW_ID {:#010x}",
                    w.se, w.cu, w.simd, w.wave, w.status, w.pc, w.hw_id
                );
            }
            shader_diag(c, log, "con-bucle");
            step("shader: SQ_CMD matar todas las waves");
            kill_all_waves(c);
            c.delay_us(1000);
            let left = scan_waves(c);
            let _ = writeln!(log, "  waves tras matar: {}", left.len());
        }
        let waited = wait_for(c, TIMEOUT_US, |c| {
            invalidate_hdp(c);
            Vram::new().read32(c, l.wb + WB_FENCE_GFX) == seq
        });
        invalidate_hdp(c);
        let r = VariantResult {
            name: v.name,
            fence: waited.is_some(),
            signature: vram.read32(c, out),
            expected: v.signature,
            guard: vram.read32(c, out + 4),
            rptr: c.reg_read(g::CP_RB0_RPTR),
            published,
            waves,
            looping: v.looping(),
        };
        let _ = writeln!(
            log,
            "  fence {:#x} (esperado {seq:#x}), firma {:#x} (esperada {:#x}), guarda {:#x}, RPTR {} WPTR {}: {}",
            vram.read32(c, l.wb + WB_FENCE_GFX),
            r.signature,
            r.expected,
            r.guard,
            r.rptr,
            published,
            if r.passed() { "OK" } else { "FALLA" }
        );
        shader_diag(c, log, "después");
        let stalled = !r.fence;
        proof.variants.push(r);
        if stalled {
            let _ = writeln!(log, "  sin fence: no se lanzan más variantes");
            break;
        }
    }
    cp_gfx_enable(c, false);
    rmw(c, g::CP_RB_DOORBELL_CONTROL, |v| {
        f::CP_RB_DOORBELL_CONTROL::DOORBELL_EN.set(v, 0)
    });
    proof
}

/// Como [`gfx_ring_test`], pero publica WPTR por el doorbell de BAR2
/// (`gfx_v8_0_set_cpg_door_bell` + `gfx_v8_0_ring_set_wptr_gfx`).
pub fn gfx_ring_test_doorbell(
    c: &mut dyn Card,
    l: &RingLayout,
    doorbell: &dyn crate::doorbell::DoorbellBar,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    if doorbell.len() < (DOORBELL_GFX0 as usize + 1) * 4 {
        let _ = writeln!(log, "BAR2 demasiado pequeño para GFX0");
        return RingResult::default();
    }
    gfx_ring_test_inner(
        c,
        l,
        GfxRun {
            doorbell: Some(doorbell),
            ..GfxRun::new(l)
        },
        log,
        step,
    )
}

/// Fence GFX publicada por BAR2, para cuando `DOORBELL_HIT` quedó pegado.
pub fn gfx_ring_test_doorbell_fence(
    c: &mut dyn Card,
    l: &RingLayout,
    doorbell: &dyn crate::doorbell::DoorbellBar,
    seq: u32,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    if doorbell.len() < (DOORBELL_GFX0 as usize + 1) * 4 {
        let _ = writeln!(log, "BAR2 demasiado pequeño para GFX0");
        return RingResult::default();
    }
    gfx_ring_test_inner(
        c,
        l,
        GfxRun {
            doorbell: Some(doorbell),
            fence: Some((seq, false)),
            ..GfxRun::new(l)
        },
        log,
        step,
    )
}

/// Como [`gfx_ring_test`], pero primero el clear state completo de
/// `gfx_v8_0_cp_gfx_start` (CSB + SET_BASE), en un anillo de 8 KiB.
/// `raster` son `PA_SC_RASTER_CONFIG`/`_1` leídos de la tarjeta.
pub fn gfx_ring_test_clear_state(
    c: &mut dyn Card,
    l: &RingLayout,
    raster: (u32, u32),
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    let run = GfxRun {
        ring: l.gfx_cs_ring,
        ring_bytes: GFX_CS_RING_BYTES,
        clear_state: Some(raster),
        ..GfxRun::new(l)
    };
    gfx_ring_test_inner(c, l, run, log, step)
}

/// Qué anillo usa la prueba GFX y qué va antes de `SCRATCH_REG0`.
#[derive(Clone, Copy)]
struct GfxRun<'a> {
    ring: u64,
    ring_bytes: u64,
    fence: Option<(u32, bool)>,
    doorbell: Option<&'a dyn crate::doorbell::DoorbellBar>,
    clear_state: Option<(u32, u32)>,
}

impl GfxRun<'_> {
    fn new(l: &RingLayout) -> Self {
        Self {
            ring: l.gfx_ring,
            ring_bytes: RING_BYTES,
            fence: None,
            doorbell: None,
            clear_state: None,
        }
    }
}

fn gfx_ring_test_inner(
    c: &mut dyn Card,
    l: &RingLayout,
    run: GfxRun<'_>,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    use gfx_8_0::{fields as f, mm as g};
    let GfxRun {
        ring: ring_off,
        ring_bytes,
        fence,
        doorbell,
        clear_state,
    } = run;
    let ring_dw = (ring_bytes / 4) as usize;
    let mut vram = Vram::new();
    let nops = vec![gfx::RING_NOP; ring_dw];
    let bytes: Vec<u8> = nops.iter().flat_map(|d| d.to_le_bytes()).collect();
    vram.write_bytes(c, ring_off, &bytes);
    vram.write32(c, l.wb + WB_GFX_RPTR, 0);
    vram.write32(c, l.wb + WB_FENCE_GFX, 0);
    vram.write32(c, l.wb + WB_FENCE_GFX + 4, 0);

    // gfx_v8_0_constants_init empieza así: una lectura GRBM sin respuesta devuelve
    // error en vez de esperar para siempre.
    step("C: GRBM_CNTL.READ_TIMEOUT = 0xff");
    rmw(c, g::GRBM_CNTL, |v| f::GRBM_CNTL::READ_TIMEOUT.set(v, 0xff));
    for (n, r) in [
        ("GRBM_STATUS (antes)", g::GRBM_STATUS),
        ("CP_ME_CNTL (antes)", g::CP_ME_CNTL),
        ("RLC_CNTL (antes)", g::RLC_CNTL),
        ("RLC_STAT (antes)", g::RLC_STAT),
    ] {
        let v = c.reg_read(r);
        let _ = writeln!(log, "  {n:<36} {v:#010x}");
    }
    step("C: interrupciones GUI idle apagadas, CP detenido");
    gui_idle_interrupt(c, false);
    cp_gfx_enable(c, false);
    rlc_resume(c, step);

    step("C: registros del anillo CP");
    // gfx_v8_0_cp_gfx_resume, sin doorbell.
    c.reg_write(g::CP_RB_WPTR_DELAY, 0);
    c.reg_write(g::CP_RB_VMID, 0);
    let bufsz = (ring_dw as u32 / 2).trailing_zeros();
    let mut cntl = f::CP_RB0_CNTL::RB_BUFSZ.set(0, bufsz);
    cntl = f::CP_RB0_CNTL::RB_BLKSZ.set(cntl, bufsz - 2);
    cntl = f::CP_RB0_CNTL::MTYPE.set(cntl, 3);
    cntl = f::CP_RB0_CNTL::MIN_IB_AVAILSZ.set(cntl, 1);
    c.reg_write(g::CP_RB0_CNTL, cntl);
    c.reg_write(g::CP_RB0_CNTL, cntl | f::CP_RB0_CNTL::RB_RPTR_WR_ENA.mask);
    c.reg_write(g::CP_RB0_WPTR, 0);
    let rptr = l.mc(l.wb + WB_GFX_RPTR);
    c.reg_write(g::CP_RB0_RPTR_ADDR, rptr as u32);
    c.reg_write(g::CP_RB0_RPTR_ADDR_HI, (rptr >> 32) as u32 & 0xff);
    let poll = l.mc(l.wb + WB_POLL);
    c.reg_write(g::CP_RB_WPTR_POLL_ADDR_LO, poll as u32);
    c.reg_write(g::CP_RB_WPTR_POLL_ADDR_HI, (poll >> 32) as u32);
    c.delay_us(1000);
    c.reg_write(g::CP_RB0_CNTL, cntl);
    let ring = l.mc(ring_off) >> 8;
    c.reg_write(g::CP_RB0_BASE, ring as u32);
    c.reg_write(g::CP_RB0_BASE_HI, (ring >> 32) as u32);
    if doorbell.is_some() {
        step("C: doorbell GFX0 en BAR2");
        rmw(c, g::CP_RB_DOORBELL_CONTROL, |v| {
            let v = f::CP_RB_DOORBELL_CONTROL::DOORBELL_OFFSET.set(v, DOORBELL_GFX0);
            let v = f::CP_RB_DOORBELL_CONTROL::DOORBELL_HIT.set(v, 0);
            f::CP_RB_DOORBELL_CONTROL::DOORBELL_EN.set(v, 1)
        });
        c.reg_write(
            g::CP_RB_DOORBELL_RANGE_LOWER,
            f::CP_RB_DOORBELL_RANGE_LOWER::DOORBELL_RANGE_LOWER.set(0, DOORBELL_GFX0),
        );
        c.reg_write(
            g::CP_RB_DOORBELL_RANGE_UPPER,
            f::CP_RB_DOORBELL_RANGE_UPPER::DOORBELL_RANGE_UPPER.mask,
        );
    } else {
        // Sin doorbell: también vacía el rango que pudo dejar una prueba anterior
        // (hipótesis de I en `20261204-014918`: el CP ignoró el WPTR por registro).
        // `20261204-184116` y `-185444`: tras un doorbell GFX queda DOORBELL_HIT en 1
        // (0x80000080) y el CP ignora el WPTR por registro (releído 0). Escribir 0 o 1
        // no lo limpia. Por eso I corre antes de H; aquí solo se anota.
        rmw(c, g::CP_RB_DOORBELL_CONTROL, |v| {
            let v = f::CP_RB_DOORBELL_CONTROL::DOORBELL_HIT.set(v, 0);
            f::CP_RB_DOORBELL_CONTROL::DOORBELL_EN.set(v, 0)
        });
        let after0 = c.reg_read(g::CP_RB_DOORBELL_CONTROL);
        if f::CP_RB_DOORBELL_CONTROL::DOORBELL_HIT.get(after0) != 0 {
            c.reg_write(
                g::CP_RB_DOORBELL_CONTROL,
                f::CP_RB_DOORBELL_CONTROL::DOORBELL_HIT.set(after0, 1),
            );
            let after1 = c.reg_read(g::CP_RB_DOORBELL_CONTROL);
            let _ = writeln!(
                log,
                "GFX: DOORBELL_HIT quedó en 1: escribir 0 -> {after0:#010x}, \
                 escribir 1 -> {after1:#010x}"
            );
        }
        c.reg_write(g::CP_RB_DOORBELL_RANGE_LOWER, 0);
        c.reg_write(g::CP_RB_DOORBELL_RANGE_UPPER, 0);
    }
    // gfx_v8_0_cp_gfx_start (sin clear state).
    c.reg_write(g::CP_MAX_CONTEXT, 7);
    c.reg_write(g::CP_ENDIAN_SWAP, 0);
    c.reg_write(g::CP_DEVICE_ID, 1);

    c.reg_write(g::SCRATCH_REG0, 0xCAFE_DEAD);
    // Prueba, rellenada a múltiplo de 256 dwords (align_mask 0xff).
    let pre = if clear_state.is_some() {
        crate::clear_state::CLEAR_STATE_DW
    } else {
        0
    };
    let mut buf = vec![gfx::RING_NOP; (pre + 3 + 32).div_ceil(256) * 256];
    let mut s = Stream::new(&mut buf);
    if let Some((r0, r1)) = clear_state {
        step("C: clear state (CSB 912 dw + SET_BASE)");
        let _ = writeln!(
            log,
            "clear state: PA_SC_RASTER_CONFIG {r0:#010x}, _1 {r1:#010x}"
        );
        let _ = crate::clear_state::emit(&mut s, r0, r1);
    }
    let _ = gfx::set_uconfig_reg(&mut s, g::SCRATCH_REG0, 0xDEAD_BEEF);
    if let Some((seq, irq)) = fence {
        let flags = gfx::FenceFlags {
            interrupt: irq,
            ..Default::default()
        };
        let _ = gfx::fence_gfx(&mut s, l.mc(l.wb + WB_FENCE_GFX), u64::from(seq), flags);
        rmw(c, g::CP_INT_CNTL_RING0, |v| {
            f::CP_INT_CNTL_RING0::TIME_STAMP_INT_ENABLE.set(v, u32::from(irq))
        });
    }
    let pkt: Vec<u8> = buf.iter().flat_map(|d| d.to_le_bytes()).collect();
    vram.write_bytes(c, ring_off, &pkt);
    flush_hdp(c);
    step("C: arrancar el CP");
    cp_gfx_enable(c, true);
    if let Some(db) = doorbell {
        step("C: publicar WPTR por doorbell");
        db.write32(DOORBELL_GFX0 as usize * 4, buf.len() as u32);
    } else {
        step("C: publicar WPTR");
        c.reg_write(g::CP_RB0_WPTR, buf.len() as u32);
    }
    let back = c.reg_read(g::CP_RB0_WPTR);
    let _ = writeln!(
        log,
        "GFX: WPTR publicado {} dwords, releído {back}; anillo {ring_dw} dwords, RB_BUFSZ {bufsz}",
        buf.len()
    );

    step("C: sondear SCRATCH_REG0");
    let mut seen = 0;
    let mut waited = wait_for(c, TIMEOUT_US, |c| {
        seen = c.reg_read(g::SCRATCH_REG0);
        seen == 0xDEAD_BEEF
    });
    if let (Some(_), Some((seq, _))) = (waited, fence) {
        step("C: sondear la fence");
        waited = wait_for(c, TIMEOUT_US, |c| {
            invalidate_hdp(c);
            seen = Vram::new().read32(c, l.wb + WB_FENCE_GFX);
            seen == seq
        });
    }
    let mut regs = dump(
        c,
        &[
            ("GRBM_STATUS", g::GRBM_STATUS),
            ("CP_RB_DOORBELL_CONTROL", g::CP_RB_DOORBELL_CONTROL),
            ("CP_RB_DOORBELL_RANGE_LOWER", g::CP_RB_DOORBELL_RANGE_LOWER),
            ("CP_RB_DOORBELL_RANGE_UPPER", g::CP_RB_DOORBELL_RANGE_UPPER),
            ("GRBM_STATUS2", g::GRBM_STATUS2),
            ("CP_STAT", g::CP_STAT),
            ("CP_ME_CNTL", g::CP_ME_CNTL),
            ("CP_RB0_CNTL", g::CP_RB0_CNTL),
            ("CP_RB0_RPTR", g::CP_RB0_RPTR),
            ("CP_RB0_WPTR", g::CP_RB0_WPTR),
            ("RLC_CNTL", g::RLC_CNTL),
            ("RLC_STAT", g::RLC_STAT),
        ],
    );
    step("C: leer estado");
    regs.push(("WB GFX RPTR", vram.read32(c, l.wb + WB_GFX_RPTR)));
    regs.push(("WB fence GFX", vram.read32(c, l.wb + WB_FENCE_GFX)));
    regs.push(("SCRATCH_REG0", c.reg_read(g::SCRATCH_REG0)));
    regs.push(("CP_INT_CNTL_RING0", c.reg_read(g::CP_INT_CNTL_RING0)));
    regs.extend(dump(c, VM_REGS));
    step("C: detener el CP");
    cp_gfx_enable(c, false);
    rmw(c, g::CP_RB_DOORBELL_CONTROL, |v| {
        f::CP_RB_DOORBELL_CONTROL::DOORBELL_EN.set(v, 0)
    });
    rmw(c, g::CP_INT_CNTL_RING0, |v| {
        f::CP_INT_CNTL_RING0::TIME_STAMP_INT_ENABLE.set(v, 0)
    });
    let r = RingResult {
        passed: waited.is_some(),
        waited_us: waited,
        seen,
        regs,
    };
    let what = match fence {
        None => "0xDEADBEEF en SCRATCH_REG0".to_string(),
        Some((seq, _)) => format!("fence {seq:#x}"),
    };
    let _ = writeln!(
        log,
        "GFX: {} {what} (leído {:#010x}{})",
        if r.passed {
            "escribió"
        } else {
            "NO escribió"
        },
        r.seen,
        r.waited_us.map(|u| format!(", {u} us")).unwrap_or_default()
    );
    describe(&r, log);
    r
}

/// Entrada del anillo IH (`tonga_ih_decode_iv`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IvEntry {
    pub src_id: u32,
    pub src_data: u32,
    pub ring_id: u32,
    pub vmid: u32,
    pub raw: [u32; 4],
}

pub fn decode_iv(dw: [u32; 4]) -> IvEntry {
    IvEntry {
        src_id: dw[0] & 0xff,
        src_data: dw[1] & 0xfff_ffff,
        ring_id: dw[2] & 0xff,
        vmid: (dw[2] >> 8) & 0xff,
        raw: dw,
    }
}

/// `VISLANDS30_IV_SRCID_CP_END_OF_PIPE` y `..._SDMA_TRAP`.
pub const SRCID_CP_EOP: u32 = 0xb5;
pub const SRCID_SDMA_TRAP: u32 = 0xe0;

/// Memoria del host visible para la GPU por dirección de bus (IOVA). El IH escribe
/// directo al bus PCIe, sin pasar por el MC: con la anillo en VRAM la IOMMU bloquea
/// sus escrituras (corrida `20261203-225845`). amdgpu usa `dma_alloc_coherent`
/// (`amdgpu_ih_ring_init(..., use_bus_addr = true)`).
pub trait HostMem {
    fn bus_addr(&self) -> u64;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn read32(&self, off: usize) -> u32;
    fn write32(&self, off: usize, v: u32);
}

impl HostMem for crate::vfio::DmaBuffer<'_> {
    fn bus_addr(&self) -> u64 {
        self.iova
    }
    fn len(&self) -> usize {
        crate::vfio::DmaBuffer::len(self)
    }
    fn read32(&self, off: usize) -> u32 {
        crate::vfio::DmaBuffer::read32(self, off)
    }
    fn write32(&self, off: usize, v: u32) {
        crate::vfio::DmaBuffer::write32(self, off, v)
    }
}

const IH_WPTR_OFF: usize = IH_RING_BYTES as usize;
const IH_DUMMY_OFF: usize = (IH_RING_BYTES + PAGE) as usize;

/// `tonga_ih_irq_init` con anillo y writeback en memoria del host (`mem`, al menos
/// [`IH_HOST_BYTES`]), sin doorbell. `interrupts` deja `ENABLE_INTR` y `RPTR_REARM`
/// (amdgpu con MSI): sin él, las entradas llegan al anillo pero no se avisa al host.
/// Hace falta el bus master encendido.
pub fn ih_init(c: &mut dyn Card, mem: &dyn HostMem, interrupts: bool, step: &mut dyn FnMut(&str)) {
    use oss_3_0::{fields as f, mm as o};
    assert!(mem.len() as u64 >= IH_HOST_BYTES);
    step("IH: anillo en cero (memoria del host)");
    for off in (0..IH_DUMMY_OFF).step_by(4) {
        mem.write32(off, 0);
    }
    let bus = mem.bus_addr();
    step("IH: registros");
    ih_disable(c);
    c.reg_write(
        polaris_regs::bif_5_0::mm::INTERRUPT_CNTL2,
        ((bus + IH_DUMMY_OFF as u64) >> 8) as u32,
    );
    // OVERRIDE=0: lecturas ficticias apagadas con MSI, encendidas sin (como amdgpu).
    // Memoria del host con snoop: IH_REQ_NONSNOOP_EN = 0.
    rmw(c, polaris_regs::bif_5_0::mm::INTERRUPT_CNTL, |v| {
        use polaris_regs::bif_5_0::fields::INTERRUPT_CNTL as ic;
        let v = ic::IH_DUMMY_RD_OVERRIDE.set(v, 0);
        ic::IH_REQ_NONSNOOP_EN.set(v, 0)
    });
    c.reg_write(o::IH_RB_BASE, (bus >> 8) as u32);
    let mut cntl = f::IH_RB_CNTL::WPTR_OVERFLOW_CLEAR.set(0, 1);
    cntl = f::IH_RB_CNTL::RB_SIZE.set(cntl, (IH_RING_BYTES / 4).trailing_zeros());
    cntl = f::IH_RB_CNTL::WPTR_WRITEBACK_ENABLE.set(cntl, 1);
    cntl = f::IH_RB_CNTL::MC_VMID.set(cntl, 0);
    cntl = f::IH_RB_CNTL::RPTR_REARM.set(cntl, u32::from(interrupts));
    c.reg_write(o::IH_RB_CNTL, cntl);
    let wb = bus + IH_WPTR_OFF as u64;
    c.reg_write(o::IH_RB_WPTR_ADDR_LO, wb as u32);
    c.reg_write(o::IH_RB_WPTR_ADDR_HI, (wb >> 32) as u32 & 0xff);
    c.reg_write(o::IH_RB_RPTR, 0);
    c.reg_write(o::IH_RB_WPTR, 0);
    rmw(c, o::IH_DOORBELL_RPTR, |v| {
        f::IH_DOORBELL_RPTR::ENABLE.set(v, 0)
    });
    step("IH: habilitar");
    rmw(c, o::IH_RB_CNTL, |v| {
        let v = f::IH_RB_CNTL::RB_ENABLE.set(v, 1);
        f::IH_RB_CNTL::ENABLE_INTR.set(v, u32::from(interrupts))
    });
}

/// `tonga_ih_disable_interrupts`.
pub fn ih_disable(c: &mut dyn Card) {
    use oss_3_0::{fields as f, mm as o};
    rmw(c, o::IH_RB_CNTL, |v| {
        let v = f::IH_RB_CNTL::RB_ENABLE.set(v, 0);
        f::IH_RB_CNTL::ENABLE_INTR.set(v, 0)
    });
    c.reg_write(o::IH_RB_RPTR, 0);
    c.reg_write(o::IH_RB_WPTR, 0);
}

/// Lee las entradas nuevas del IH desde `rptr` (bytes), las anota y avanza RPTR.
pub fn ih_drain(
    c: &mut dyn Card,
    mem: &dyn HostMem,
    rptr: &mut u32,
    log: &mut String,
) -> Vec<IvEntry> {
    use oss_3_0::mm as o;
    let wb = mem.read32(IH_WPTR_OFF);
    let reg = c.reg_read(o::IH_RB_WPTR);
    let mask = (IH_RING_BYTES - 1) as u32;
    let wptr = wb & mask & !0xf;
    let _ = writeln!(
        log,
        "IH: WPTR writeback {wb:#x}, registro {reg:#x}, RPTR {:#x}, IH_STATUS {:#x}",
        *rptr,
        c.reg_read(o::IH_STATUS)
    );
    let mut out = Vec::new();
    while *rptr != wptr && out.len() < 64 {
        let base = *rptr as usize;
        let dw = [0, 1, 2, 3].map(|i| mem.read32(base + 4 * i));
        let e = decode_iv(dw);
        let _ = writeln!(
            log,
            "  IV src {:#04x} data {:#x} ring {:#x} vmid {} [{:08x} {:08x} {:08x} {:08x}]",
            e.src_id, e.src_data, e.ring_id, e.vmid, dw[0], dw[1], dw[2], dw[3]
        );
        out.push(e);
        *rptr = (*rptr + 16) & mask;
    }
    c.reg_write(o::IH_RB_RPTR, *rptr);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_gpu::{FakeGpu, MC_BASE};

    #[test]
    fn sdma0_test_runs_on_fake_and_leaves_engine_halted() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut log = String::new();
        let r = sdma0_ring_test(&mut g, &l, &mut log, &mut |_| {});
        assert!(r.passed, "{log}");
        assert_eq!(
            g.reg(oss_3_0::mm::SDMA0_F32_CNTL) & 1,
            1,
            "SDMA0 debe quedar en HALT"
        );
        assert_eq!(
            g.reg(oss_3_0::mm::SDMA0_GFX_RB_BASE),
            ((MC_BASE + 0x800_0000) >> 8) as u32
        );
        assert_eq!(g.reg(oss_3_0::mm::SDMA0_GFX_RB_CNTL) & 0x3e, 10 << 1);
        assert!(log.contains("SDMA0_STATUS_REG"));
    }

    #[test]
    fn sdma0_failure_is_reported_with_registers() {
        let mut g = FakeGpu::new();
        g.engines_run = false;
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut log = String::new();
        let r = sdma0_ring_test(&mut g, &l, &mut log, &mut |_| {});
        assert!(!r.passed);
        assert_eq!(r.seen, 0xCAFE_DEAD);
        assert!(log.contains("NO escribió") && log.contains("VM_CONTEXT0_PROTECTION_FAULT_STATUS"));
    }

    #[test]
    fn mc_program_sets_apertures_like_amdgpu() {
        let mut g = FakeGpu::new();
        let mut log = String::new();
        mc_program(&mut g, 8192 << 20, 0x7ff_f000, &mut log);
        use gmc_8_1::mm as m;
        assert_eq!(g.reg(m::MC_VM_SYSTEM_APERTURE_LOW_ADDR), 0xF400000);
        assert_eq!(g.reg(m::MC_VM_SYSTEM_APERTURE_HIGH_ADDR), 0xF5FFFFF);
        assert_eq!(g.reg(m::MC_VM_SYSTEM_APERTURE_DEFAULT_ADDR), 0xF407FFF);
        assert!(g.reg(m::MC_VM_AGP_BOT) > g.reg(m::MC_VM_AGP_TOP));
        assert!(log.contains("MC_VM_AGP_BOT"));
    }

    #[test]
    fn gfx_test_writes_scratch_on_fake() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut log = String::new();
        let mut steps = Vec::new();
        let r = gfx_ring_test(&mut g, &l, &mut log, &mut |s| steps.push(s.to_string()));
        assert!(steps[0].contains("READ_TIMEOUT") && steps.last().unwrap().contains("detener"));
        assert!(r.passed, "{log}");
        // Tamaño como gfx_v8_0_cp_gfx_resume con 4 KiB: RB_BUFSZ 9, RB_BLKSZ 7.
        assert_eq!(g.reg(gfx_8_0::mm::CP_RB0_CNTL) & 0x3f3f, 0x0709);
        assert_eq!(
            g.reg(gfx_8_0::mm::CP_ME_CNTL) & 0x1500_0000,
            0x1500_0000,
            "CP debe quedar detenido"
        );
    }

    #[test]
    fn sdma1_uses_its_own_registers_and_ring() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut log = String::new();
        let r = sdma_ring_test(&mut g, &l, 1, SdmaTest::Write, &mut log, &mut |_| {});
        assert!(r.passed, "{log}");
        assert_eq!(
            g.reg(oss_3_0::mm::SDMA1_GFX_RB_BASE),
            ((MC_BASE + l.sdma1_ring) >> 8) as u32
        );
        assert_eq!(
            g.reg(oss_3_0::mm::SDMA0_GFX_RB_BASE),
            0,
            "no debe tocar SDMA0"
        );
        assert_eq!(g.reg(oss_3_0::mm::SDMA1_F32_CNTL) & 1, 1);
        assert!(log.starts_with("SDMA1: escribió"));
    }

    #[test]
    fn fences_by_polling_on_both_engines() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut log = String::new();
        let t = SdmaTest::Fence {
            seq: 0x1234,
            trap: false,
        };
        assert!(
            sdma_ring_test(&mut g, &l, 0, t, &mut log, &mut |_| {}).passed,
            "{log}"
        );
        let r = gfx_ring_test_with(&mut g, &l, Some((0x5678, false)), &mut log, &mut |_| {});
        assert!(r.passed && r.seen == 0x5678, "{log}");
        // Sin IH habilitado no hubo interrupción y TRAP queda apagado.
        assert_eq!(g.reg(oss_3_0::mm::IH_RB_WPTR), 0);
        assert_eq!(g.reg(oss_3_0::mm::SDMA0_CNTL) & 1, 0);
    }

    #[test]
    fn interrupts_land_in_ih_ring() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut log = String::new();
        let host = g.host_mem(0x4000_0000, IH_HOST_BYTES as usize);
        ih_init(&mut g, &host, false, &mut |_| {});
        // El IH apunta a la dirección de bus, no a la VRAM.
        assert_eq!(g.reg(oss_3_0::mm::IH_RB_BASE), 0x40_0000);
        let t = SdmaTest::Fence { seq: 7, trap: true };
        assert!(sdma_ring_test(&mut g, &l, 0, t, &mut log, &mut |_| {}).passed);
        assert!(gfx_ring_test_with(&mut g, &l, Some((9, true)), &mut log, &mut |_| {}).passed);
        let mut rptr = 0;
        let iv = ih_drain(&mut g, &host, &mut rptr, &mut log);
        let src: Vec<u32> = iv.iter().map(|e| e.src_id).collect();
        assert_eq!(src, [SRCID_SDMA_TRAP, SRCID_CP_EOP], "{log}");
        assert_eq!((rptr, g.reg(oss_3_0::mm::IH_RB_RPTR)), (32, 32));
        ih_disable(&mut g);
        assert_eq!(g.reg(oss_3_0::mm::IH_RB_CNTL) & 1, 0);
    }

    #[test]
    fn ih_silent_is_reported_not_panicking() {
        let mut g = FakeGpu::new();
        g.ih_works = false;
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut log = String::new();
        let host = g.host_mem(0x4000_0000, IH_HOST_BYTES as usize);
        ih_init(&mut g, &host, false, &mut |_| {});
        let t = SdmaTest::Fence { seq: 7, trap: true };
        sdma_ring_test(&mut g, &l, 0, t, &mut log, &mut |_| {});
        let mut rptr = 0;
        assert!(ih_drain(&mut g, &host, &mut rptr, &mut log).is_empty());
        assert!(log.contains("IH: WPTR writeback 0x0"));
    }

    #[test]
    fn sdma_writes_into_host_via_gart_not_raw_iova() {
        use crate::gart::{self, GartLayout};
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x8000_0000, MC_BASE);
        let host = g.host_mem(0x4000_0000, 4096);
        let mapping = GartLayout::new(0x8002_0000, MC_BASE, host.bus_addr()).unwrap();
        gart::enable(&mut g, &mapping).unwrap();
        let mut log = String::new();
        let r = sdma_host_write(&mut g, &l, mapping.gpu_page, &host, &mut log, &mut |_| {});
        assert!(r.passed, "{log}");
        assert_eq!(host.read32(0), 0xDEAD_BEEF);
    }

    #[test]
    fn gart_host_write_is_blocked_without_valid_pte() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x8000_0000, MC_BASE);
        let host = g.host_mem(0x4000_0000, 4096);
        let mut log = String::new();
        let r = sdma_host_write(
            &mut g,
            &l,
            crate::gart::GART_START,
            &host,
            &mut log,
            &mut |_| {},
        );
        assert!(!r.passed);
        assert_eq!(host.read32(0), 0xCAFE_DEAD);
    }

    #[test]
    fn host_write_must_not_report_success_when_engine_never_runs() {
        use crate::gart::{self, GartLayout};
        let mut g = FakeGpu::new();
        g.engines_run = false;
        let l = RingLayout::new(0x8000_0000, MC_BASE);
        let host = g.host_mem(0x4000_0000, 4096);
        let map = GartLayout::new(0x8002_0000, MC_BASE, host.bus_addr()).unwrap();
        gart::enable(&mut g, &map).unwrap();
        let mut log = String::new();
        let r = sdma_host_write(&mut g, &l, map.gpu_page, &host, &mut log, &mut |_| {});
        assert!(!r.passed);
        assert_eq!(r.seen, 0xCAFE_DEAD);
        assert_eq!(g.reg(oss_3_0::mm::SDMA0_F32_CNTL) & 1, 1);
    }

    #[test]
    fn host_write_never_sends_raw_iova_to_sdma() {
        use crate::gart::{self, GartLayout};
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x8000_0000, MC_BASE);
        let host = g.host_mem(0x4000_0000, 4096);
        let map = GartLayout::new(0x8002_0000, MC_BASE, host.bus_addr()).unwrap();
        gart::enable(&mut g, &map).unwrap();
        let mut log = String::new();
        let _ = sdma_host_write(&mut g, &l, map.gpu_page, &host, &mut log, &mut |_| {});
        let bytes = g.vram_bytes(l.sdma_ring, 16);
        assert_eq!(
            u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
            map.gpu_page as u32
        );
        assert_eq!(
            u32::from_le_bytes(bytes[8..12].try_into().unwrap()),
            (map.gpu_page >> 32) as u32
        );
    }

    #[test]
    fn sdma_doorbell_publishes_wptr_without_mmio_wptr_write() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x8000_0000, MC_BASE);
        let db = g.doorbells();
        let mut log = String::new();
        let r = sdma_ring_test_doorbell(&mut g, &l, 0, &db, &mut log, &mut |_| {});
        assert!(r.passed, "{log}");
        assert_eq!(db.get(0x1e0), 64);
        assert_eq!(g.reg(oss_3_0::mm::SDMA0_GFX_RB_WPTR), 64);
        assert_eq!(g.vram.get(&(l.wb + WB_SDMA_TEST)), Some(&0xDEAD_BEEF));
        assert_eq!(g.reg(oss_3_0::mm::SDMA0_GFX_DOORBELL) & (1 << 28), 0);
    }

    #[test]
    fn sdma1_doorbell_publishes_its_own_wptr() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x8000_0000, MC_BASE);
        let db = g.doorbells();
        let mut log = String::new();
        let r = sdma_ring_test_doorbell(&mut g, &l, 1, &db, &mut log, &mut |_| {});
        assert!(r.passed, "{log}");
        assert_eq!(db.get(0x1e1), 64);
        assert_eq!(g.reg(oss_3_0::mm::SDMA0_GFX_RB_WPTR), 0);
    }

    #[test]
    fn gfx_doorbell_publishes_dword_wptr_without_mmio() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x8000_0000, MC_BASE);
        let db = g.doorbells();
        let mut log = String::new();
        let r = gfx_ring_test_doorbell(&mut g, &l, &db, &mut log, &mut |_| {});
        assert!(r.passed, "{log}");
        assert_eq!(db.get(0x20), 256);
        assert_eq!(g.reg(gfx_8_0::mm::CP_RB0_WPTR), 256);
        assert_eq!(g.reg(gfx_8_0::mm::CP_RB_DOORBELL_CONTROL) & (1 << 30), 0);
    }

    #[test]
    fn gfx_clear_state_runs_in_its_own_16k_ring_without_wrapping() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x8000_0000, MC_BASE);
        let mut log = String::new();
        let r = gfx_ring_test_clear_state(&mut g, &l, (0x1600_0012, 0x2a), &mut log, &mut |_| {});
        assert!(r.passed, "{log}");
        // 916 de clear state + 3 de la prueba, rellenado a 256: 1024, sin dar la vuelta.
        assert_eq!(g.reg(gfx_8_0::mm::CP_RB0_WPTR), 1024);
        assert_eq!(g.reg(gfx_8_0::mm::CP_RB0_RPTR), 1024);
        assert_eq!(
            g.reg(gfx_8_0::mm::CP_RB0_BASE),
            ((MC_BASE + l.gfx_cs_ring) >> 8) as u32
        );
        // RB_BUFSZ = log2(16 KiB / 8) = 11, como gfx_v8_0_cp_gfx_resume.
        assert_eq!(g.reg(gfx_8_0::mm::CP_RB0_CNTL) & 0x3f, 11);
        let ring = g.vram_bytes(l.gfx_cs_ring, 8);
        assert_eq!(
            u32::from_le_bytes(ring[..4].try_into().unwrap()),
            polaris_pm4::gfx::packet3(0x4a, 0)
        );
    }

    /// Como en el hardware (`20261204-185444`): tras un doorbell GFX, el anillo por MMIO
    /// ya no anda (DOORBELL_HIT pegajoso). El camino MMIO igual vacía el rango y lo
    /// anota; el control de H debe salir FALLA, no colgarse.
    #[test]
    fn mmio_ring_after_doorbell_is_ignored_and_reported() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x8000_0000, MC_BASE);
        let db = g.doorbells();
        let mut log = String::new();
        assert!(gfx_ring_test_doorbell(&mut g, &l, &db, &mut log, &mut |_| {}).passed);
        assert!(!gfx_ring_test(&mut g, &l, &mut log, &mut |_| {}).passed);
        assert!(log.contains("DOORBELL_HIT quedó en 1"), "{log}");
        assert_eq!(g.reg(gfx_8_0::mm::CP_RB_DOORBELL_RANGE_LOWER), 0);
        assert_eq!(g.reg(gfx_8_0::mm::CP_RB_DOORBELL_RANGE_UPPER), 0);
    }

    fn shader_fake() -> (FakeGpu, RingLayout) {
        let mut g = FakeGpu::new();
        g.regs.insert(gfx_8_0::mm::RLC_CNTL, 1);
        (g, RingLayout::new(0x800_0000, MC_BASE))
    }

    /// `20261204-224700`: máscara de CU en todos-unos, SURFACE_SYNC y SH_MEM puestos,
    /// y aun así ninguna ruta escribió. Sin golden, el fake reproduce eso.
    #[test]
    fn without_golden_every_write_path_reproduces_hardware() {
        let (mut g, l) = shader_fake();
        let db = g.doorbells();
        let mut log = String::new();
        let mut v = SHADER_LADDER;
        for x in v.iter_mut() {
            x.golden = false;
        }
        let p = gfx_shader_probe(&mut g, &l, &db, 0x900_0000, &v[..4], &mut log, &mut |_| {});
        assert_eq!(p.variants.len(), 4, "{log}");
        for r in &p.variants {
            assert!(r.fence && r.rptr == r.published, "{log}");
            assert_eq!(r.signature, SHADER_GUARD, "{log}");
        }
        assert!(!p.passed());
    }

    #[test]
    fn ladder_reports_each_variant_and_first_that_runs() {
        let (mut g, l) = shader_fake();
        let db = g.doorbells();
        let mut log = String::new();
        let p = gfx_shader_probe(
            &mut g,
            &l,
            &db,
            0x900_0000,
            &SHADER_LADDER,
            &mut log,
            &mut |_| {},
        );
        assert_eq!(p.variants.len(), 5, "{log}");
        assert!(!p.variants[0].passed(), "N1 sin golden: {log}");
        assert_eq!(p.first_pass().unwrap().name, "N2 golden flat", "{log}");
        assert!(p.variants[2].passed() && p.variants[3].passed(), "{log}");
        assert_eq!(g.reg(gfx_8_0::mm::SQ_CONFIG) & 0x07f8_0000, 0x0718_0000);
        assert_eq!(g.reg(gfx_8_0::mm::SH_MEM_CONFIG), SH_MEM_CONFIG_VMID0);
        assert!(log.contains("golden 0x2300"), "{log}");
        assert!(log.contains("CU activos"), "{log}");
    }

    /// El bucle muestra la wave por SQ_IND_INDEX y, tras SQ_CMD, el CP termina.
    #[test]
    fn loop_variant_sees_the_wave_then_kills_it() {
        let (mut g, l) = shader_fake();
        let db = g.doorbells();
        let mut log = String::new();
        let p = gfx_shader_probe(
            &mut g,
            &l,
            &db,
            0x900_0000,
            &SHADER_LADDER,
            &mut log,
            &mut |_| {},
        );
        let lp = &p.variants[4];
        assert!(lp.looping);
        assert_eq!(lp.waves.len(), 1, "{log}");
        assert_eq!(lp.waves[0].pc, MC_BASE + 0x900_0000 + 8 * PAGE, "{log}");
        assert!(lp.fence && lp.passed(), "{log}");
        assert!(g.loop_wave.is_none());
        assert!(
            p.brief().ends_with("N5 bucle=1 wave(s) vista(s)"),
            "{}",
            p.brief()
        );
    }

    /// Si el SPI no lanza nada, el bucle lo dice: sin waves y fence normal.
    #[test]
    fn loop_without_golden_reports_no_wave() {
        let (mut g, l) = shader_fake();
        let db = g.doorbells();
        let mut log = String::new();
        let mut v = SHADER_LADDER[4];
        v.golden = false;
        let p = gfx_shader_probe(&mut g, &l, &db, 0x900_0000, &[v], &mut log, &mut |_| {});
        assert!(p.variants[0].waves.is_empty(), "{log}");
        assert_eq!(p.brief(), "N5 bucle=sin-wave");
    }

    #[test]
    fn shader_probe_rejects_fence_without_shader_signature() {
        let mut v = VariantResult {
            name: "x",
            fence: true,
            signature: SHADER_SIGNATURE,
            expected: SHADER_SIGNATURE,
            guard: SHADER_GUARD,
            rptr: 128,
            published: 128,
            ..Default::default()
        };
        assert!(v.passed());
        v.signature = SHADER_GUARD;
        assert!(!v.passed());
        v.signature = SHADER_SIGNATURE;
        v.guard = 0;
        assert!(!v.passed());
        v.guard = SHADER_GUARD;
        v.rptr = 0;
        assert!(!v.passed());
    }

    #[test]
    fn shader_probe_missing_bar_does_not_touch_gpu() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let db = g.doorbells();
        let mut log = String::new();
        let p = gfx_shader_probe(
            &mut g,
            &l,
            &db,
            l.end - 256,
            &SHADER_LADDER,
            &mut log,
            &mut |_| {},
        );
        assert!(!p.passed());
        assert!(g.vram.is_empty());
    }

    #[test]
    fn stalled_variant_stops_the_ladder() {
        let (mut g, l) = shader_fake();
        g.engines_run = false;
        let db = g.doorbells();
        let mut log = String::new();
        let p = gfx_shader_probe(
            &mut g,
            &l,
            &db,
            0x900_0000,
            &SHADER_LADDER,
            &mut log,
            &mut |_| {},
        );
        assert_eq!(p.variants.len(), 1, "{log}");
        assert_eq!(p.brief(), "N1 flat=sin-fence");
    }

    #[test]
    fn mmio_ring_before_doorbell_works() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x8000_0000, MC_BASE);
        let db = g.doorbells();
        let mut log = String::new();
        assert!(gfx_ring_test(&mut g, &l, &mut log, &mut |_| {}).passed);
        assert!(gfx_ring_test_doorbell(&mut g, &l, &db, &mut log, &mut |_| {}).passed);
    }

    #[test]
    fn decode_iv_like_tonga() {
        let e = decode_iv([0x0000_00e0, 0xf000_0001, 0x0003_0102, 0]);
        assert_eq!((e.src_id, e.src_data, e.ring_id, e.vmid), (0xe0, 1, 2, 1));
    }

    #[test]
    fn layout_regions_do_not_overlap() {
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let mut v = [
            (l.sdma_ring, RING_BYTES),
            (l.gfx_ring, RING_BYTES),
            (l.wb, PAGE),
            (l.sdma1_ring, RING_BYTES),
            (l.gfx_cs_ring, GFX_CS_RING_BYTES),
        ];
        v.sort();
        for w in v.windows(2) {
            assert!(w[0].0 + w[0].1 <= w[1].0, "{w:?}");
        }
        assert_eq!(v[4].0 + v[4].1, l.end);
    }
}
