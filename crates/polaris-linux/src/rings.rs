// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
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
use polaris_regs::{gfx_8_0, gmc_8_1, oss_3_0};

use crate::smu_load::{flush_hdp, invalidate_hdp, wait_for, Vram, PAGE, TIMEOUT_US};

pub const RING_BYTES: u64 = 4096;
const RING_DW: usize = (RING_BYTES / 4) as usize;

/// Dónde viven anillos y writeback (desplazamientos en VRAM y su dirección MC).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RingLayout {
    pub mc_base: u64,
    pub sdma_ring: u64,
    pub gfx_ring: u64,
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
            end: b + 2 * RING_BYTES + PAGE,
        }
    }
    pub fn mc(&self, off: u64) -> u64 {
        self.mc_base + off
    }
}

const WB_SDMA_RPTR: u64 = 0;
const WB_SDMA_TEST: u64 = 16;
const WB_GFX_RPTR: u64 = 32;
const WB_POLL: u64 = 48;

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

/// Etapa B: SDMA0 escribe `0xDEADBEEF` en VRAM.
pub fn sdma0_ring_test(
    c: &mut dyn Card,
    l: &RingLayout,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> RingResult {
    use oss_3_0::{fields as f, mm as o};
    let mut vram = Vram::new();
    // Memoria: anillo de NOP, writeback y el dword de prueba.
    let nops = vec![sdma::RING_NOP; RING_DW];
    let bytes: Vec<u8> = nops.iter().flat_map(|d| d.to_le_bytes()).collect();
    vram.write_bytes(c, l.sdma_ring, &bytes);
    for off in [WB_SDMA_RPTR, WB_POLL] {
        vram.write32(c, l.wb + off, 0);
    }
    vram.write32(c, l.wb + WB_SDMA_TEST, 0xCAFE_DEAD);

    step("B: golden y motor detenido");
    // sdma_v3_0_hw_init: golden, luego start (ctx switch off, halt).
    for &(reg, and, or) in SDMA_GOLDEN {
        rmw(c, reg, |v| (v & !and) | or);
    }
    rmw(c, o::SDMA0_CNTL, |v| {
        let v = f::SDMA0_CNTL::AUTO_CTXSW_ENABLE.set(v, 0);
        f::SDMA0_CNTL::ATC_L1_ENABLE.set(v, 1)
    });
    sdma_halt(c);

    step("B: registros del anillo");
    // sdma_v3_0_gfx_resume, solo instancia 0.
    for vmid in 0..16 {
        c.reg_write(
            o::SRBM_GFX_CNTL,
            oss_3_0::fields::SRBM_GFX_CNTL::VMID.set(0, vmid),
        );
        c.reg_write(o::SDMA0_GFX_VIRTUAL_ADDR, 0);
        c.reg_write(o::SDMA0_GFX_APE1_CNTL, 0);
    }
    c.reg_write(o::SRBM_GFX_CNTL, 0);
    let gb = c.reg_read(gfx_8_0::mm::GB_ADDR_CONFIG);
    c.reg_write(o::SDMA0_TILING_CONFIG, gb & 0x70);
    c.reg_write(o::SDMA0_SEM_WAIT_FAIL_TIMER_CNTL, 0);
    let rb_bufsz = RING_DW.trailing_zeros();
    let mut rb = c.reg_read(o::SDMA0_GFX_RB_CNTL);
    rb = f::SDMA0_GFX_RB_CNTL::RB_SIZE.set(rb, rb_bufsz);
    rb = f::SDMA0_GFX_RB_CNTL::RB_VMID.set(rb, 0);
    c.reg_write(o::SDMA0_GFX_RB_CNTL, rb);
    c.reg_write(o::SDMA0_GFX_RB_RPTR, 0);
    c.reg_write(o::SDMA0_GFX_RB_WPTR, 0);
    c.reg_write(o::SDMA0_GFX_IB_RPTR, 0);
    c.reg_write(o::SDMA0_GFX_IB_OFFSET, 0);
    let rptr_wb = l.mc(l.wb + WB_SDMA_RPTR);
    c.reg_write(o::SDMA0_GFX_RB_RPTR_ADDR_HI, (rptr_wb >> 32) as u32);
    c.reg_write(o::SDMA0_GFX_RB_RPTR_ADDR_LO, rptr_wb as u32 & 0xffff_fffc);
    rb = f::SDMA0_GFX_RB_CNTL::RPTR_WRITEBACK_ENABLE.set(rb, 1);
    let ring = l.mc(l.sdma_ring);
    c.reg_write(o::SDMA0_GFX_RB_BASE, (ring >> 8) as u32);
    c.reg_write(o::SDMA0_GFX_RB_BASE_HI, (ring >> 40) as u32);
    rmw(c, o::SDMA0_GFX_DOORBELL, |v| {
        f::SDMA0_GFX_DOORBELL::ENABLE.set(v, 0)
    });
    let poll = l.mc(l.wb + WB_POLL);
    c.reg_write(o::SDMA0_GFX_RB_WPTR_POLL_ADDR_LO, poll as u32);
    c.reg_write(o::SDMA0_GFX_RB_WPTR_POLL_ADDR_HI, (poll >> 32) as u32);
    rmw(c, o::SDMA0_GFX_RB_WPTR_POLL_CNTL, |v| {
        f::SDMA0_GFX_RB_WPTR_POLL_CNTL::ENABLE.set(v, 0)
    });
    rb = f::SDMA0_GFX_RB_CNTL::RB_ENABLE.set(rb, 1);
    c.reg_write(o::SDMA0_GFX_RB_CNTL, rb);
    rmw(c, o::SDMA0_GFX_IB_CNTL, |v| {
        f::SDMA0_GFX_IB_CNTL::IB_ENABLE.set(v, 1)
    });
    // Paquete de prueba en el anillo (relleno a 16 dwords como amdgpu_ring_commit).
    let mut buf = [sdma::RING_NOP; 16];
    let mut s = Stream::new(&mut buf);
    let target = l.mc(l.wb + WB_SDMA_TEST);
    let _ = sdma::write_linear(&mut s, target, &[0xDEAD_BEEF]);
    let pkt: Vec<u8> = buf.iter().flat_map(|d| d.to_le_bytes()).collect();
    vram.write_bytes(c, l.sdma_ring, &pkt);
    flush_hdp(c);
    step("B: arrancar SDMA0 y publicar WPTR");
    // Deshaltar SDMA0 y publicar WPTR (bytes).
    rmw(c, o::SDMA0_F32_CNTL, |v| f::SDMA0_F32_CNTL::HALT.set(v, 0));
    c.reg_write(o::SDMA0_GFX_RB_WPTR, (buf.len() * 4) as u32);

    step("B: sondear el resultado");
    let mut seen = 0;
    let waited = wait_for(c, TIMEOUT_US, |c| {
        invalidate_hdp(c);
        seen = Vram::new().read32(c, l.wb + WB_SDMA_TEST);
        seen == 0xDEAD_BEEF
    });
    let mut regs = dump(
        c,
        &[
            ("SDMA0_STATUS_REG", o::SDMA0_STATUS_REG),
            ("SDMA0_F32_CNTL", o::SDMA0_F32_CNTL),
            ("SDMA0_GFX_RB_CNTL", o::SDMA0_GFX_RB_CNTL),
            ("SDMA0_GFX_RB_RPTR", o::SDMA0_GFX_RB_RPTR),
            ("SDMA0_GFX_RB_WPTR", o::SDMA0_GFX_RB_WPTR),
            ("SDMA0_GFX_CONTEXT_STATUS", o::SDMA0_GFX_CONTEXT_STATUS),
        ],
    );
    step("B: leer estado");
    regs.push(("WB SDMA0 RPTR", vram.read32(c, l.wb + WB_SDMA_RPTR)));
    regs.extend(dump(c, VM_REGS));
    // Siempre se deja SDMA detenido al terminar: la tarjeta se resetea al cerrar VFIO.
    sdma_halt(c);
    let r = RingResult {
        passed: waited.is_some(),
        waited_us: waited,
        seen,
        regs,
    };
    let _ = writeln!(
        log,
        "SDMA0: {} (leído {:#010x}{})",
        if r.passed {
            "escribió 0xDEADBEEF"
        } else {
            "NO escribió"
        },
        r.seen,
        r.waited_us.map(|u| format!(", {u} us")).unwrap_or_default()
    );
    describe(&r, log);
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
    use gfx_8_0::{fields as f, mm as g};
    let mut vram = Vram::new();
    let nops = vec![gfx::RING_NOP; RING_DW];
    let bytes: Vec<u8> = nops.iter().flat_map(|d| d.to_le_bytes()).collect();
    vram.write_bytes(c, l.gfx_ring, &bytes);
    vram.write32(c, l.wb + WB_GFX_RPTR, 0);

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
    let bufsz = (RING_DW as u32 / 2).trailing_zeros();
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
    let ring = l.mc(l.gfx_ring) >> 8;
    c.reg_write(g::CP_RB0_BASE, ring as u32);
    c.reg_write(g::CP_RB0_BASE_HI, (ring >> 32) as u32);
    rmw(c, g::CP_RB_DOORBELL_CONTROL, |v| {
        f::CP_RB_DOORBELL_CONTROL::DOORBELL_EN.set(v, 0)
    });
    // gfx_v8_0_cp_gfx_start (sin clear state).
    c.reg_write(g::CP_MAX_CONTEXT, 7);
    c.reg_write(g::CP_ENDIAN_SWAP, 0);
    c.reg_write(g::CP_DEVICE_ID, 1);

    c.reg_write(g::SCRATCH_REG0, 0xCAFE_DEAD);
    // Prueba, rellenada a 256 dwords (align_mask 0xff).
    let mut buf = vec![gfx::RING_NOP; 256];
    let mut s = Stream::new(&mut buf);
    let _ = gfx::set_uconfig_reg(&mut s, g::SCRATCH_REG0, 0xDEAD_BEEF);
    let pkt: Vec<u8> = buf.iter().flat_map(|d| d.to_le_bytes()).collect();
    vram.write_bytes(c, l.gfx_ring, &pkt);
    flush_hdp(c);
    step("C: arrancar el CP");
    cp_gfx_enable(c, true);
    step("C: publicar WPTR");
    c.reg_write(g::CP_RB0_WPTR, buf.len() as u32);
    c.reg_read(g::CP_RB0_WPTR);

    step("C: sondear SCRATCH_REG0");
    let mut seen = 0;
    let waited = wait_for(c, TIMEOUT_US, |c| {
        seen = c.reg_read(g::SCRATCH_REG0);
        seen == 0xDEAD_BEEF
    });
    let mut regs = dump(
        c,
        &[
            ("GRBM_STATUS", g::GRBM_STATUS),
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
    regs.extend(dump(c, VM_REGS));
    step("C: detener el CP");
    cp_gfx_enable(c, false);
    let r = RingResult {
        passed: waited.is_some(),
        waited_us: waited,
        seen,
        regs,
    };
    let _ = writeln!(
        log,
        "GFX: {} (SCRATCH_REG0 {:#010x}{})",
        if r.passed {
            "escribió 0xDEADBEEF"
        } else {
            "NO escribió"
        },
        r.seen,
        r.waited_us.map(|u| format!(", {u} us")).unwrap_or_default()
    );
    describe(&r, log);
    r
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
}
