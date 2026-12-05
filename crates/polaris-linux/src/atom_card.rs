// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! El intérprete AtomBIOS sobre registros reales (fase 3.4).
//!
//! [`MmioCard`] implementa [`polaris_atombios::atom::Card`] sobre el BAR de registros,
//! como `cail_reg_read`/`cail_reg_write` de amdgpu (`RREG32`/`WREG32`): un registro
//! dentro del BAR se lee directo; uno más allá, por `PCIE_INDEX`/`PCIE_DATA`.
//!
//! Tiene un modo **ensayo**: las lecturas van a la tarjeta, pero las escrituras no. Se
//! guardan en una capa encima y las lecturas siguientes de ese registro devuelven lo
//! escrito, igual que haría la tarjeta. Los pares índice/dato del SMC
//! (`SMC_IND_INDEX_n`/`DATA_n`) también se simulan: escribir el índice no llega a la
//! tarjeta, pero leer el dato sí lee la dirección pedida (usando un par propio). Así
//! ASIC_Init corre contra el estado real de una tarjeta ya iniciada sin cambiarla.
//!
//! Cada acceso pasa por un registro de eventos, para ver después qué hizo la VBIOS.

use std::collections::BTreeMap;

use polaris_atombios::atom::Card;
use polaris_pro_core::{Mmio, RegisterWindow};
use polaris_regs::{bif_5_0, smu_7_1_3};

/// Un acceso al hardware hecho (o ensayado) por la VBIOS.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Access {
    Read { reg: u32, value: u32 },
    Write { reg: u32, value: u32 },
    SmcRead { addr: u32, value: u32 },
    SmcWrite { addr: u32, value: u32 },
    Delay { us: u32 },
}

/// Pares índice/dato del SMC que usa la VBIOS (`SMC_IND_INDEX_0..7`, 0x80..0x8f), en
/// dwords. El par 11 (0x1ac/0x1ad) es el que usa este programa para leer en ensayo.
const SMC_PAIRS_FIRST: u32 = smu_7_1_3::mm::SMC_IND_INDEX_0;
const SMC_PAIRS_LAST: u32 = smu_7_1_3::mm::SMC_IND_DATA_7;

fn smc_pair(reg: u32) -> Option<(u32, bool)> {
    if (SMC_PAIRS_FIRST..=SMC_PAIRS_LAST).contains(&reg) {
        let base = reg & !1;
        Some((base, reg & 1 == 1))
    } else {
        None
    }
}

pub struct MmioCard<'a, M: Mmio> {
    window: &'a RegisterWindow<'a, M>,
    /// Bytes del BAR: más allá, el registro va por PCIE_INDEX/DATA.
    bar_len: u32,
    dry_run: bool,
    /// Ensayo: lo escrito, por registro MMIO.
    shadow: BTreeMap<u32, u32>,
    /// Ensayo: lo escrito en el SMC, por dirección.
    smc_shadow: BTreeMap<u32, u32>,
    /// Ensayo: el índice de cada par SMC (por dword del índice).
    smc_index: BTreeMap<u32, u32>,
    pub log: Vec<Access>,
    /// Máximo de eventos guardados (el resto solo se cuenta).
    pub log_limit: usize,
    pub reads: u64,
    pub writes: u64,
    pub delay_us: u64,
    pub errors: u64,
}

impl<'a, M: Mmio> MmioCard<'a, M> {
    pub fn new(window: &'a RegisterWindow<'a, M>, bar_len: u32, dry_run: bool) -> Self {
        Self {
            window,
            bar_len,
            dry_run,
            shadow: BTreeMap::new(),
            smc_shadow: BTreeMap::new(),
            smc_index: BTreeMap::new(),
            log: Vec::new(),
            log_limit: 200_000,
            reads: 0,
            writes: 0,
            delay_us: 0,
            errors: 0,
        }
    }

    /// Registros MMIO que el ensayo habría cambiado, con el valor final.
    pub fn shadow(&self) -> &BTreeMap<u32, u32> {
        &self.shadow
    }

    pub fn smc_shadow(&self) -> &BTreeMap<u32, u32> {
        &self.smc_shadow
    }

    fn push(&mut self, a: Access) {
        if self.log.len() < self.log_limit {
            self.log.push(a);
        }
    }

    fn hw_read(&mut self, reg: u32) -> u32 {
        let byte = reg.wrapping_mul(4);
        let r = if byte < self.bar_len {
            self.window.read(byte)
        } else {
            // vi_pcie_rreg: índice, relectura del índice, dato.
            let idx = bif_5_0::mm::PCIE_INDEX * 4;
            let data = bif_5_0::mm::PCIE_DATA * 4;
            self.window
                .write(idx, byte)
                .and_then(|()| self.window.read(idx))
                .and_then(|_| self.window.read(data))
        };
        r.unwrap_or_else(|_| {
            self.errors += 1;
            0
        })
    }

    fn hw_write(&mut self, reg: u32, value: u32) {
        let byte = reg.wrapping_mul(4);
        let r = if byte < self.bar_len {
            self.window.write(byte, value)
        } else {
            let idx = bif_5_0::mm::PCIE_INDEX * 4;
            let data = bif_5_0::mm::PCIE_DATA * 4;
            self.window
                .write(idx, byte)
                .and_then(|()| self.window.read(idx))
                .and_then(|_| self.window.write(data, value))
        };
        if r.is_err() {
            self.errors += 1;
        }
    }

    /// Lectura real del SMC por el par 11, que la VBIOS no usa.
    fn smc_read_real(&mut self, addr: u32) -> u32 {
        let idx = smu_7_1_3::mm::SMC_IND_INDEX_11 * 4;
        let data = smu_7_1_3::mm::SMC_IND_DATA_11 * 4;
        self.window
            .write(idx, addr)
            .and_then(|()| self.window.read(data))
            .unwrap_or_else(|_| {
                self.errors += 1;
                0
            })
    }
}

impl<M: Mmio> Card for MmioCard<'_, M> {
    fn reg_read(&mut self, reg: u32) -> u32 {
        self.reads += 1;
        if self.dry_run {
            if let Some((base, is_data)) = smc_pair(reg) {
                let addr = self.smc_index.get(&base).copied().unwrap_or(0);
                if !is_data {
                    return addr;
                }
                let value = match self.smc_shadow.get(&addr) {
                    Some(&v) => v,
                    None => self.smc_read_real(addr),
                };
                self.push(Access::SmcRead { addr, value });
                return value;
            }
            if let Some(&v) = self.shadow.get(&reg) {
                self.push(Access::Read { reg, value: v });
                return v;
            }
        }
        let value = self.hw_read(reg);
        self.push(Access::Read { reg, value });
        value
    }

    fn reg_write(&mut self, reg: u32, value: u32) {
        self.writes += 1;
        if self.dry_run {
            if let Some((base, is_data)) = smc_pair(reg) {
                if is_data {
                    let addr = self.smc_index.get(&base).copied().unwrap_or(0);
                    self.smc_shadow.insert(addr, value);
                    self.push(Access::SmcWrite { addr, value });
                } else {
                    self.smc_index.insert(base, value);
                }
                return;
            }
            self.shadow.insert(reg, value);
            self.push(Access::Write { reg, value });
            return;
        }
        self.push(Access::Write { reg, value });
        self.hw_write(reg, value);
    }

    fn delay_us(&mut self, us: u32) {
        self.delay_us += u64::from(us);
        self.push(Access::Delay { us });
        if !self.dry_run {
            std::thread::sleep(std::time::Duration::from_micros(u64::from(us)));
        }
    }
}

/// `ATOM_S7_ASIC_INIT_COMPLETE_MASK` en `BIOS_SCRATCH_7`: la VBIOS ya hizo el POST.
pub const ASIC_INIT_COMPLETE: u32 = 0x200;

/// `amdgpu_device_need_post` en VI: el POST falta si `BIOS_SCRATCH_7` no tiene el bit.
pub fn needs_post(bios_scratch_7: u32) -> bool {
    bios_scratch_7 & ASIC_INIT_COMPLETE == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// BAR simulado: memoria plana, con el par SMC 11 apuntando a una SRAM aparte.
    struct FakeBar {
        regs: RefCell<BTreeMap<u32, u32>>,
        smc: RefCell<BTreeMap<u32, u32>>,
        writes: RefCell<u32>,
    }

    impl Mmio for FakeBar {
        fn read32(&self, off: u32) -> u32 {
            if off == smu_7_1_3::mm::SMC_IND_DATA_11 * 4 {
                let a = *self
                    .regs
                    .borrow()
                    .get(&(smu_7_1_3::mm::SMC_IND_INDEX_11 * 4))
                    .unwrap_or(&0);
                return *self.smc.borrow().get(&a).unwrap_or(&0);
            }
            *self.regs.borrow().get(&off).unwrap_or(&0)
        }
        fn write32(&self, off: u32, v: u32) {
            if off != smu_7_1_3::mm::SMC_IND_INDEX_11 * 4 {
                *self.writes.borrow_mut() += 1;
            }
            self.regs.borrow_mut().insert(off, v);
        }
    }

    fn bar() -> FakeBar {
        let b = FakeBar {
            regs: RefCell::new(BTreeMap::new()),
            smc: RefCell::new(BTreeMap::new()),
            writes: RefCell::new(0),
        };
        b.regs.borrow_mut().insert(0x100 * 4, 7);
        b.smc.borrow_mut().insert(0xc020_0000, 0x55);
        b
    }

    #[test]
    fn dry_run_never_writes_hardware() {
        let b = bar();
        let w = RegisterWindow::new(&b, 0x4_0000);
        let mut c = MmioCard::new(&w, 0x4_0000, true);
        assert_eq!(c.reg_read(0x100), 7);
        c.reg_write(0x100, 9);
        // La lectura siguiente ve lo escrito, pero la tarjeta no cambió.
        assert_eq!(c.reg_read(0x100), 9);
        assert_eq!(b.read32(0x100 * 4), 7);
        // SMC por el par 1: el índice queda en la capa, el dato se lee de verdad.
        c.reg_write(0x82, 0xc020_0000);
        assert_eq!(c.reg_read(0x83), 0x55);
        c.reg_write(0x83, 0x66);
        assert_eq!(c.reg_read(0x83), 0x66);
        assert_eq!(*b.smc.borrow().get(&0xc020_0000).unwrap(), 0x55);
        assert_eq!(*b.writes.borrow(), 0);
        assert_eq!(c.shadow().get(&0x100), Some(&9));
        assert_eq!(c.smc_shadow().get(&0xc020_0000), Some(&0x66));
        c.delay_us(10);
        assert_eq!(c.delay_us, 10);
    }

    #[test]
    fn real_mode_writes_and_uses_pcie_beyond_bar() {
        let b = bar();
        let w = RegisterWindow::new(&b, 0x4_0000);
        let mut c = MmioCard::new(&w, 0x4_0000, false);
        c.reg_write(0x100, 9);
        assert_eq!(b.read32(0x100 * 4), 9);
        // Registro fuera del BAR: va por PCIE_INDEX con el offset en bytes.
        c.reg_write(0x2_0000, 1);
        assert_eq!(b.read32(bif_5_0::mm::PCIE_INDEX * 4), 0x8_0000);
        assert_eq!(b.read32(bif_5_0::mm::PCIE_DATA * 4), 1);
    }

    #[test]
    fn post_flag() {
        assert!(needs_post(0));
        assert!(!needs_post(0x200));
    }

    #[test]
    fn asic_init_dry_run_on_fake_bar() {
        use polaris_atombios::atom::{ExecError, Interpreter};
        let Ok(image) = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../target/vbios/polaris.rom"
        )) else {
            return;
        };
        // Tarjeta en cero: igual que atom-dryrun, ASIC_Init se queda esperando un bit
        // del SMC en la tabla 71, y nada llega al BAR.
        let b = bar();
        let w = RegisterWindow::new(&b, 0x4_0000);
        let mut c = MmioCard::new(&w, 0x4_0000, true);
        c.log_limit = 0;
        let mut scratch = vec![0u32; 5 * 1024];
        let mut it = Interpreter::new(&image, &mut scratch).unwrap();
        it.max_ops = 2_000_000;
        let r = it.asic_init(&mut c);
        assert!(matches!(r, Err(ExecError::TooManyOps(_))), "{r:?}");
        assert!(c.reads > 600_000);
        assert_eq!(*b.writes.borrow(), 0);
        assert_eq!(c.errors, 0);
    }
}
