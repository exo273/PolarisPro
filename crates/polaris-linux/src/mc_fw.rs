// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Carga del firmware del controlador de memoria (fase 3.5), como
//! `gmc_v8_0_polaris_mc_load_microcode` de amdgpu:
//!
//! 1. borra el bit 0x40 de `MC_SEQ_MISC0`;
//! 2. escribe los pares `io_debug` del firmware en `MC_SEQ_IO_DEBUG_INDEX`/`DATA`;
//! 3. pone el secuenciador en modo escritura (`MC_SEQ_SUP_CNTL` = 8, 0x10), copia el
//!    microcódigo en `MC_SEQ_SUP_PGM` y lo arranca (8, 4, 1);
//! 4. espera hasta 100 ms a que `MC_SEQ_MISC0` tenga el bit 0x80 (entrenamiento hecho).
//!
//! Va sobre [`Card`], así sirve igual con [`crate::atom_card::MmioCard`] en ensayo (las
//! escrituras quedan en la capa) que en real.

use polaris_atombios::atom::Card;
use polaris_firmware::{Extra, Firmware};
use polaris_regs::gmc_8_1::mm;

/// Bit que la VBIOS deja puesto y amdgpu borra antes de cargar.
pub const MISC0_CLEAR: u32 = 0x40;
/// Entrenamiento de la memoria terminado.
pub const MISC0_TRAINED: u32 = 0x80;
/// `AMDGPU_MAX_USEC_TIMEOUT`.
pub const TIMEOUT_US: u32 = 100_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum McError {
    /// El firmware no es de tipo MC.
    NotMc,
    /// El microcódigo no tiene un número entero de dwords.
    Unaligned,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct McReport {
    pub version: u32,
    pub io_pairs: usize,
    pub ucode_dwords: usize,
    pub misc0_before: u32,
    pub misc0_after: u32,
    /// Si se vio el bit de entrenamiento antes del tiempo límite.
    pub trained: bool,
    /// Microsegundos esperados (en pasos de 1 µs, como amdgpu).
    pub waited_us: u32,
}

fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]])
}

/// Pares `(índice, dato)` de la sección `io_debug`.
pub fn io_debug_pairs<'a>(
    fw: &Firmware<'a>,
) -> Result<impl Iterator<Item = (u32, u32)> + 'a, McError> {
    let Extra::Mc {
        io_debug_size_bytes,
        io_debug_array_offset_bytes,
    } = fw.extra
    else {
        return Err(McError::NotMc);
    };
    let s = fw.section(io_debug_size_bytes, io_debug_array_offset_bytes);
    Ok((0..s.len() / 8).map(move |i| (le32(s, 2 * i), le32(s, 2 * i + 1))))
}

/// `gmc_v8_0_polaris_mc_load_microcode`.
pub fn load(card: &mut dyn Card, fw: &Firmware<'_>) -> Result<McReport, McError> {
    let ucode = fw.ucode();
    if !ucode.len().is_multiple_of(4) {
        return Err(McError::Unaligned);
    }
    let pairs = io_debug_pairs(fw)?;
    let mut r = McReport {
        version: fw.common.ucode_version,
        ucode_dwords: ucode.len() / 4,
        ..Default::default()
    };

    r.misc0_before = card.reg_read(mm::MC_SEQ_MISC0);
    card.reg_write(mm::MC_SEQ_MISC0, r.misc0_before & !MISC0_CLEAR);

    for (index, data) in pairs {
        card.reg_write(mm::MC_SEQ_IO_DEBUG_INDEX, index);
        card.reg_write(mm::MC_SEQ_IO_DEBUG_DATA, data);
        r.io_pairs += 1;
    }

    card.reg_write(mm::MC_SEQ_SUP_CNTL, 0x08);
    card.reg_write(mm::MC_SEQ_SUP_CNTL, 0x10);
    for i in 0..r.ucode_dwords {
        card.reg_write(mm::MC_SEQ_SUP_PGM, le32(ucode, i));
    }
    card.reg_write(mm::MC_SEQ_SUP_CNTL, 0x08);
    card.reg_write(mm::MC_SEQ_SUP_CNTL, 0x04);
    card.reg_write(mm::MC_SEQ_SUP_CNTL, 0x01);

    for i in 0..TIMEOUT_US {
        let v = card.reg_read(mm::MC_SEQ_MISC0);
        r.misc0_after = v;
        if v & MISC0_TRAINED != 0 {
            r.trained = true;
            r.waited_us = i;
            break;
        }
        card.delay_us(1);
        r.waited_us = i + 1;
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Fake {
        regs: BTreeMap<u32, u32>,
        io: Vec<(u32, u32)>,
        pgm: Vec<u32>,
        cntl: Vec<u32>,
        trains_after: u32,
        reads_misc0: u32,
    }

    impl Card for Fake {
        fn reg_read(&mut self, reg: u32) -> u32 {
            if reg == mm::MC_SEQ_MISC0 {
                self.reads_misc0 += 1;
                let v = self.regs.get(&reg).copied().unwrap_or(0);
                // El entrenamiento termina después de unas lecturas tras arrancar.
                if self.cntl.last() == Some(&1) && self.reads_misc0 > self.trains_after {
                    return v | MISC0_TRAINED;
                }
                return v;
            }
            self.regs.get(&reg).copied().unwrap_or(0)
        }
        fn reg_write(&mut self, reg: u32, v: u32) {
            match reg {
                r if r == mm::MC_SEQ_IO_DEBUG_DATA => {
                    let i = self.regs[&mm::MC_SEQ_IO_DEBUG_INDEX];
                    self.io.push((i, v));
                }
                r if r == mm::MC_SEQ_SUP_PGM => self.pgm.push(v),
                r if r == mm::MC_SEQ_SUP_CNTL => self.cntl.push(v),
                _ => {}
            }
            self.regs.insert(reg, v);
        }
        fn delay_us(&mut self, _us: u32) {}
    }

    fn mc_file() -> Option<Vec<u8>> {
        std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../target/firmware/amdgpu/polaris10_mc.bin"
        ))
        .ok()
    }

    #[test]
    fn sequence_like_amdgpu() {
        let Some(data) = mc_file() else { return };
        let fw = Firmware::parse(polaris_firmware::Kind::Mc, &data).unwrap();
        let mut c = Fake {
            trains_after: 5,
            ..Default::default()
        };
        // Tras el POST de la VBIOS: MC_SEQ_MISC0 con el bit 0x40 (y sin 0x80 aquí).
        c.regs.insert(mm::MC_SEQ_MISC0, 0x5060_7672);
        let r = load(&mut c, &fw).unwrap();
        assert_eq!(r.version, 0x03b4_dc40);
        assert_eq!((r.io_pairs, r.ucode_dwords), (24, 8071));
        assert_eq!(c.io.len(), 24);
        assert_eq!(c.io[0], (0x7c, 0));
        assert_eq!(c.io[23], (0x9f, 0x03b4_dc40));
        assert_eq!(c.pgm.len(), 8071);
        assert_eq!(c.cntl, [8, 0x10, 8, 4, 1]);
        assert_eq!(r.misc0_before, 0x5060_7672);
        // Bit 0x40 borrado; el 0x80 lo pone el entrenamiento.
        assert_eq!(c.regs[&mm::MC_SEQ_MISC0], 0x5060_7632);
        assert!(r.trained);
        assert_eq!(r.misc0_after, 0x5060_76b2);
    }

    #[test]
    fn times_out_without_training() {
        let Some(data) = mc_file() else { return };
        let fw = Firmware::parse(polaris_firmware::Kind::Mc, &data).unwrap();
        let mut c = Fake {
            trains_after: u32::MAX,
            ..Default::default()
        };
        let r = load(&mut c, &fw).unwrap();
        assert!(!r.trained);
        assert_eq!(r.waited_us, TIMEOUT_US);
    }

    #[test]
    fn rejects_other_firmware_kinds() {
        let Ok(data) = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../target/firmware/amdgpu/polaris10_sdma.bin"
        )) else {
            return;
        };
        let fw = Firmware::parse(polaris_firmware::Kind::Sdma, &data).unwrap();
        assert!(matches!(io_debug_pairs(&fw), Err(McError::NotMc)));
    }
}
