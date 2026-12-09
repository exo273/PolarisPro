// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Interfaz C de [`crate::sdma1`] para el kext `PolarisProOwn`.
//!
//! El kext aporta MMIO (BAR5), la ventana de VRAM (BAR0) y la espera a través de
//! callbacks, y declara en [`PolarisOwnDevice`] lo que solo él sabe: que posee la RX 580
//! en exclusiva (ganó las cinco categorías de Apple) y qué rango MC reservó. Rust valida
//! el firmware, comprueba la topología, arranca SDMA1, hace la prueba de relleno y deja
//! el motor detenido. Sin `alloc` ni estado global salvo la admisión de un solo uso.

use crate::sdma1::{
    self, Admission, Delay, Engine, EngineError, HardwareClaim, Regs, SelftestReport,
    SelftestStage, Window, WINDOW_BYTES, WINDOW_OFFSET,
};
use polaris_firmware::{Firmware, Kind};

/// Dispositivo tal como lo describe el kext. Todos los punteros deben seguir
/// siendo válidos durante la llamada a [`polaris_own_sdma1_selftest`].
#[repr(C)]
pub struct PolarisOwnDevice {
    pub ctx: *mut core::ffi::c_void,
    pub reg_read: unsafe extern "C" fn(ctx: *mut core::ffi::c_void, reg: u32) -> u32,
    pub reg_write: unsafe extern "C" fn(ctx: *mut core::ffi::c_void, reg: u32, value: u32),
    /// Desplazamiento en bytes dentro de la ventana de VRAM (BAR0 + `WINDOW_OFFSET`).
    pub vram_read: unsafe extern "C" fn(ctx: *mut core::ffi::c_void, offset: u64) -> u32,
    pub vram_write: unsafe extern "C" fn(ctx: *mut core::ffi::c_void, offset: u64, value: u32),
    pub store_fence: unsafe extern "C" fn(ctx: *mut core::ffi::c_void),
    pub delay_us: unsafe extern "C" fn(ctx: *mut core::ffi::c_void, us: u32),
    /// 1 si el kext ganó todas las categorías de Apple sobre la RX 580.
    pub owns_gpu: u32,
    /// Tamaño del BAR0 mapeado.
    pub bar0_bytes: u64,
    /// Consola de arranque (`PE_state.video`) en dirección física; 0 si no hay.
    pub console_phys: u64,
    pub console_bytes: u64,
    /// Dirección física del inicio del BAR0, para traducir la consola a MC.
    pub bar0_phys: u64,
}

/// Resultado para C. `stage` y `error` usan los discriminantes de Rust; `error` 0 = ninguno.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PolarisOwnReport {
    pub stage: u32,
    pub error: u32,
    pub waited_us: u32,
    pub seen: u32,
    pub seen_last: u32,
    pub sentinels_ok: u32,
    pub status: [u32; 4],
    pub ucode_version: u32,
    pub window_mc: u64,
    pub console_mc: u64,
    pub mismatch_reg: u32,
    pub mismatch_seen: u32,
    pub mismatch_expected: u32,
    pub sample: [u32; 5],
    pub fills_verified: u32,
    pub copies_verified: u32,
    pub dma_unconfirmed: u32,
}

/// Ventana que debe mapear el kext (desplazamiento y tamaño en BAR0).
///
/// # Safety
/// `offset` y `bytes` deben ser nulos o apuntar a `u64` escribibles.
#[no_mangle]
pub unsafe extern "C" fn polaris_own_window(offset: *mut u64, bytes: *mut u64) {
    if !offset.is_null() && !bytes.is_null() {
        unsafe {
            *offset = WINDOW_OFFSET;
            *bytes = WINDOW_BYTES;
        }
    }
}

/// Errores de la capa C antes de llegar al motor.
pub const OWN_ERR_FIRMWARE: u32 = 100;
pub const OWN_ERR_NULL: u32 = 101;
const OWN_ERR_BOOT_STATE: u32 = 102;
const OWN_ERR_CONSOLE: u32 = 103;
const OWN_ERR_READBACK: u32 = 104;

// Captura de la misma RX 580 a las 01:50, antes del éxito SDMA1 de las 01:53.
// Es un filtro conservador para este equipo, no una receta de inicialización.
const BOOT_STATE: &[(u32, u32)] = &[
    (0x0809, 0xf5ff_f400),
    (0x150a, 8192),
    (0x081a, 0),
    (0x080a, 0),
    (0x080b, 0),
    (0x080c, 0),
    (0x080d, 0),
    (0x080e, 0),
    (0x0819, 0x503),
    (0x0500, 0x0c0b_8602),
    (0x0504, 0x00ff_fed8),
    (0x054f, 0),
    (0x0557, 0),
    (0x055f, 0),
    (0x1524, 3),
    (0x3612, 1),
    (0x3680, 0),
];

/// La admisión vive aquí: una sola prueba por arranque, la pida quien la pida.
static ADMISSION: Admission = Admission::new();

struct Adapter<'a>(&'a PolarisOwnDevice);

impl Regs for Adapter<'_> {
    fn read(&self, reg: u32) -> u32 {
        unsafe { (self.0.reg_read)(self.0.ctx, reg) }
    }
    fn write(&self, reg: u32, value: u32) {
        unsafe { (self.0.reg_write)(self.0.ctx, reg, value) }
    }
}

impl Window for Adapter<'_> {
    fn read32(&self, offset: u64) -> u32 {
        unsafe { (self.0.vram_read)(self.0.ctx, offset) }
    }
    fn write32(&self, offset: u64, value: u32) {
        unsafe { (self.0.vram_write)(self.0.ctx, offset, value) }
    }
    fn store_fence(&self) {
        unsafe { (self.0.store_fence)(self.0.ctx) }
    }
}

impl Delay for Adapter<'_> {
    fn delay_us(&self, us: u32) {
        unsafe { (self.0.delay_us)(self.0.ctx, us) }
    }
}

// SAFETY: `owns_gpu` lo pone el kext solo si ganó las cinco categorías de Apple sobre
// la RX 580, así que ningún otro driver programa SDMA1. La ventana fija es la reserva:
// con la tarjeta reclamada, solo el firmware (consola de arranque, comprobada por
// `check_with_console`) y este kext usan la VRAM, y el kext no la libera hasta que
// el motor queda detenido.
unsafe impl HardwareClaim for Adapter<'_> {
    fn admission(&self) -> &Admission {
        &ADMISSION
    }
    fn owns_sdma1(&self) -> bool {
        self.0.owns_gpu == 1
    }
    fn reserves_vram(&self, mc_base: u64, bytes: u64) -> bool {
        self.0.owns_gpu == 1
            && bytes <= WINDOW_BYTES
            && self.0.bar0_bytes >= WINDOW_OFFSET + bytes
            && mc_base & 0xfff == 0
    }
}

fn fail(rep: &mut PolarisOwnReport, stage: SelftestStage, e: EngineError) {
    rep.stage = stage as u32;
    rep.error = e as u32;
}

/// Hace la prueba de relleno de SDMA1 una sola vez por arranque.
///
/// # Safety
/// `dev` y `out` deben ser válidos; `fw` debe apuntar a `fw_len` bytes legibles.
#[no_mangle]
pub unsafe extern "C" fn polaris_own_sdma1_selftest(
    dev: *const PolarisOwnDevice,
    fw: *const u8,
    fw_len: usize,
    out: *mut PolarisOwnReport,
    dry_run: bool,
) -> u32 {
    if dev.is_null() || fw.is_null() || out.is_null() {
        return OWN_ERR_NULL;
    }
    let dev = unsafe { &*dev };
    let fw = unsafe { core::slice::from_raw_parts(fw, fw_len) };
    let out = unsafe { &mut *out };
    *out = run(dev, fw, dry_run);
    out.error
}

/// # Safety
/// `dev` and `out` must be valid and `fw` must contain `fw_len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn polaris_own_sdma1_word(
    dev: *const PolarisOwnDevice,
    fw: *const u8,
    fw_len: usize,
    out: *mut PolarisOwnReport,
    value: u32,
) -> u32 {
    if dev.is_null() || fw.is_null() || out.is_null() {
        return OWN_ERR_NULL;
    }
    let rep = run_test(
        unsafe { &*dev },
        unsafe { core::slice::from_raw_parts(fw, fw_len) },
        false,
        Some(value),
        false,
    );
    let error = rep.error;
    unsafe { out.write(rep) };
    error
}

/// # Safety
/// `dev` and `out` must be valid and `fw` must contain `fw_len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn polaris_own_sdma1_copy_test(
    dev: *const PolarisOwnDevice,
    fw: *const u8,
    fw_len: usize,
    out: *mut PolarisOwnReport,
) -> u32 {
    if dev.is_null() || fw.is_null() || out.is_null() {
        return OWN_ERR_NULL;
    }
    let rep = run_test(
        unsafe { &*dev },
        unsafe { core::slice::from_raw_parts(fw, fw_len) },
        false,
        None,
        true,
    );
    let error = rep.error;
    unsafe { out.write(rep) };
    error
}

fn run(dev: &PolarisOwnDevice, fw: &[u8], dry_run: bool) -> PolarisOwnReport {
    run_test(dev, fw, dry_run, None, false)
}

fn run_test(
    dev: &PolarisOwnDevice,
    fw: &[u8],
    dry_run: bool,
    requested: Option<u32>,
    copy: bool,
) -> PolarisOwnReport {
    let mut rep = PolarisOwnReport::default();
    let parsed = match Firmware::parse(Kind::Sdma, fw) {
        Ok(f) if f.crc_matches() => f,
        _ => {
            rep.stage = SelftestStage::Start as u32;
            rep.error = OWN_ERR_FIRMWARE;
            return rep;
        }
    };
    rep.ucode_version = parsed.common.ucode_version;
    let a = Adapter(dev);
    if dev.owns_gpu != 1 {
        fail(
            &mut rep,
            SelftestStage::Start,
            EngineError::OwnershipRequired,
        );
        return rep;
    }
    for &(reg, expected) in BOOT_STATE {
        let seen = a.read(reg);
        if seen != expected {
            rep.stage = SelftestStage::Start as u32;
            rep.error = OWN_ERR_BOOT_STATE;
            rep.mismatch_reg = reg;
            rep.mismatch_seen = seen;
            rep.mismatch_expected = expected;
            return rep;
        }
    }
    let fb_mc = u64::from(a.read(sdma1::reg::MC_VM_FB_LOCATION) & 0xffff) << 24;
    let console = if dev.console_phys == 0 && dev.console_bytes == 0 {
        None
    } else if let Some(offset) = dev
        .console_phys
        .checked_sub(dev.bar0_phys)
        .filter(|&offset| {
            dev.console_phys != 0
                && dev.console_bytes != 0
                && offset
                    .checked_add(dev.console_bytes)
                    .is_some_and(|end| end <= dev.bar0_bytes)
        })
    {
        Some((fb_mc + offset, dev.console_bytes))
    } else {
        rep.stage = SelftestStage::Start as u32;
        rep.error = OWN_ERR_CONSOLE;
        return rep;
    };
    rep.console_mc = console.map_or(0, |c| c.0);
    // `check_with_console` antes de admitir: la consola puede vetar la ventana.
    if let Err(e) = sdma1::check_with_console(&a, dev.bar0_bytes, console) {
        fail(&mut rep, SelftestStage::Start, e);
        return rep;
    }
    if dry_run {
        rep.window_mc = fb_mc + WINDOW_OFFSET;
        rep.stage = 5;
        return rep;
    }
    let mut engine = match Engine::attach(&a, dev.bar0_bytes) {
        Ok(e) => e,
        Err(e) => {
            fail(&mut rep, SelftestStage::Start, e);
            return rep;
        }
    };
    rep.window_mc = engine.topology().window_mc;
    let r: SelftestReport = if copy {
        sdma1::copy_selftest(&mut engine, &a, parsed.ucode(), rep.ucode_version)
    } else {
        sdma1::run_fill_test(
            &mut engine,
            &a,
            parsed.ucode(),
            rep.ucode_version,
            requested,
        )
    };
    rep.copies_verified = r.copies_verified;
    rep.dma_unconfirmed = u32::from(engine.dma_unconfirmed());
    rep.stage = r.stage as u32;
    rep.error = r.error.map_or_else(
        || {
            if r.stage == SelftestStage::Done {
                0
            } else {
                OWN_ERR_READBACK
            }
        },
        |e| e as u32,
    );
    rep.waited_us = r.waited_us;
    rep.seen = r.seen;
    rep.seen_last = r.seen_last;
    rep.sentinels_ok = r.sentinels_ok;
    rep.status = r.status;
    rep.sample = r.sample;
    rep.fills_verified = r.fills_verified;
    rep
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    /// Hardware mínimo detrás de los callbacks: sin SDMA que ejecute, así que la
    /// prueba debe detenerse con `Timeout` tras arrancar el motor; basta para revisar
    /// la capa C (firmware, consola, admisión y traducción de direcciones).
    #[derive(Default)]
    struct Hw {
        regs: RefCell<BTreeMap<u32, u32>>,
        vram: RefCell<BTreeMap<u64, u32>>,
    }

    unsafe extern "C" fn rr(ctx: *mut core::ffi::c_void, r: u32) -> u32 {
        let hw = unsafe { &*(ctx as *const Hw) };
        hw.regs.borrow().get(&r).copied().unwrap_or(0)
    }
    unsafe extern "C" fn rw(ctx: *mut core::ffi::c_void, r: u32, v: u32) {
        let hw = unsafe { &*(ctx as *const Hw) };
        hw.regs.borrow_mut().insert(r, v);
    }
    unsafe extern "C" fn vr(ctx: *mut core::ffi::c_void, o: u64) -> u32 {
        let hw = unsafe { &*(ctx as *const Hw) };
        hw.vram.borrow().get(&o).copied().unwrap_or(0)
    }
    unsafe extern "C" fn vw(ctx: *mut core::ffi::c_void, o: u64, v: u32) {
        let hw = unsafe { &*(ctx as *const Hw) };
        hw.vram.borrow_mut().insert(o, v);
    }
    unsafe extern "C" fn nop(_: *mut core::ffi::c_void) {}
    unsafe extern "C" fn sleep(_: *mut core::ffi::c_void, _: u32) {}

    fn firmware() -> Vec<u8> {
        // sdma_firmware_header_v1_0: 32 de cabecera común + 16 de sdma, ucode de 8 bytes.
        let mut d = vec![0u8; 64];
        let w = |d: &mut Vec<u8>, o: usize, v: u32| d[o..o + 4].copy_from_slice(&v.to_le_bytes());
        w(&mut d, 0, 64);
        w(&mut d, 4, 48);
        d[8] = 1; // header_version 1.0
        w(&mut d, 16, 0x3a);
        w(&mut d, 20, 8);
        w(&mut d, 24, 56);
        w(&mut d, 44, 1); // jt_size
        let crc = polaris_firmware::crc32(&d[32..]);
        w(&mut d, 28, crc);
        d
    }

    fn device(hw: &Hw, owns: u32, console_phys: u64) -> PolarisOwnDevice {
        hw.regs
            .borrow_mut()
            .insert(sdma1::reg::MC_VM_FB_LOCATION, 0xf5ff_f400);
        hw.regs.borrow_mut().insert(
            sdma1::reg::HDP_NONSURFACE_BASE,
            (0xf4_0000_0000u64 >> 8) as u32,
        );
        hw.regs
            .borrow_mut()
            .insert(sdma1::reg::CONFIG_MEMSIZE, 8192);
        hw.regs.borrow_mut().extend(BOOT_STATE.iter().copied());
        PolarisOwnDevice {
            ctx: hw as *const Hw as *mut _,
            reg_read: rr,
            reg_write: rw,
            vram_read: vr,
            vram_write: vw,
            store_fence: nop,
            delay_us: sleep,
            owns_gpu: owns,
            bar0_bytes: 256 << 20,
            console_phys,
            console_bytes: 1920 * 1080 * 4,
            bar0_phys: 0xe000_0000,
        }
    }

    // La admisión es global: un solo test la consume, en orden.
    #[test]
    fn c_layer_checks_firmware_console_and_ownership_before_one_shot_admission() {
        let fw = firmware();
        let mut rep = PolarisOwnReport::default();

        let hw = Hw::default();
        let mut bad = fw.clone();
        bad[60] ^= 1;
        let dev = device(&hw, 1, 0);
        assert_eq!(
            unsafe { polaris_own_sdma1_selftest(&dev, bad.as_ptr(), bad.len(), &mut rep, false) },
            OWN_ERR_FIRMWARE
        );
        assert!(hw.vram.borrow().is_empty());
        assert!(!hw.regs.borrow().contains_key(&sdma1::reg::UCODE_DATA));

        // Consola dentro de la ventana: veto antes de admitir y sin escrituras.
        let hw = Hw::default();
        let mut dev = device(&hw, 1, 0xe000_0000 + WINDOW_OFFSET);
        dev.console_bytes = 4096;
        assert_eq!(
            unsafe { polaris_own_sdma1_selftest(&dev, fw.as_ptr(), fw.len(), &mut rep, false) },
            EngineError::NearScanout as u32
        );
        assert_eq!(rep.console_mc, 0xf4_0000_0000 + WINDOW_OFFSET);

        // Sin propiedad: tampoco admite.
        let hw = Hw::default();
        let dev = device(&hw, 0, 0xe000_0000);
        assert_eq!(
            unsafe { polaris_own_sdma1_selftest(&dev, fw.as_ptr(), fw.len(), &mut rep, false) },
            EngineError::OwnershipRequired as u32
        );

        let hw = Hw::default();
        let dev = device(&hw, 1, 0xe000_0000);
        hw.regs.borrow_mut().insert(0x0819, 0x502);
        let before = hw.regs.borrow().clone();
        let rejected = run(&dev, &fw, false);
        assert_eq!(rejected.error, OWN_ERR_BOOT_STATE);
        assert_eq!(
            (
                rejected.mismatch_reg,
                rejected.mismatch_seen,
                rejected.mismatch_expected
            ),
            (0x0819, 0x502, 0x503)
        );
        assert_eq!(*hw.regs.borrow(), before);
        assert!(hw.vram.borrow().is_empty());

        // Con todo en orden arranca el motor; sin SDMA que ejecute, vence la fence y
        // el motor queda detenido.
        let hw = Hw::default();
        let dev = device(&hw, 1, 0xe000_0000);
        let preflight = run(&dev, &fw, true);
        assert_eq!((preflight.stage, preflight.error), (5, 0));
        assert_eq!(preflight.window_mc, 0xf4_0000_0000 + WINDOW_OFFSET);
        assert!(hw.vram.borrow().is_empty());
        assert!(!hw.regs.borrow().contains_key(&sdma1::reg::UCODE_DATA));
        assert_eq!(
            unsafe { polaris_own_sdma1_selftest(&dev, fw.as_ptr(), fw.len(), &mut rep, false) },
            EngineError::Timeout as u32
        );
        assert_eq!(rep.stage, SelftestStage::Control as u32);
        assert_eq!(rep.sample[4], 64);
        assert_eq!(rep.fills_verified, 0);
        assert_eq!(rep.dma_unconfirmed, 1);
        assert_eq!(rep.ucode_version, 0x3a);
        assert_eq!(rep.window_mc, 0xf4_0000_0000 + WINDOW_OFFSET);
        assert_eq!(hw.regs.borrow()[&sdma1::reg::F32_CNTL] & 1, 1);

        // Segunda vez en el mismo arranque: rechazada sin tocar nada.
        let hw = Hw::default();
        let dev = device(&hw, 1, 0xe000_0000);
        assert_eq!(
            unsafe { polaris_own_sdma1_selftest(&dev, fw.as_ptr(), fw.len(), &mut rep, false) },
            EngineError::InUse as u32
        );
        assert!(hw.vram.borrow().is_empty());
        assert!(!hw.regs.borrow().contains_key(&sdma1::reg::UCODE_DATA));
    }
}
