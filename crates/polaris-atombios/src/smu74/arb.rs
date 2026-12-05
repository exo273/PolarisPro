// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! `SMU74_Discrete_MCArbDramTimingTable`: los tiempos del árbitro de memoria para cada
//! par (nivel de sclk, nivel de mclk), como `polaris10_program_memory_timing_parameters`.
//!
//! amdgpu no calcula los tiempos: ejecuta la tabla de comandos DynamicMemorySettings
//! (63) en modo `COMPUTE_ENGINE_PLL_PARAM` y lee lo que dejó en `MC_ARB_DRAM_TIMING`,
//! `MC_ARB_DRAM_TIMING2` y `MC_ARB_BURST_TIME`. En la Nitro+ esa tabla solo toca esos
//! tres registros y lee `BIOS_SCRATCH_4` (qué memoria está montada), así que se corre
//! contra una tarjeta simulada.

use crate::atom::{Card, ExecError, Interpreter};

/// Índice de DynamicMemorySettings en la lista maestra de tablas de comandos.
pub const DYNAMIC_MEMORY_SETTINGS: u8 = 63;
const COMPUTE_ENGINE_PLL_PARAM: u32 = 2;
const SET_CLOCK_FREQ_MASK: u32 = 0x00ff_ffff;

// Offsets en dwords (gmc_8_1 y bif_5_0 de `polaris-regs`).
pub const MC_ARB_DRAM_TIMING: u32 = 0x9dd;
pub const MC_ARB_DRAM_TIMING2: u32 = 0x9de;
pub const MC_ARB_BURST_TIME: u32 = 0xa02;
pub const BIOS_SCRATCH_4: u32 = 0x5cd;
/// `MC_ARB_BURST_TIME.STATE0`.
const BURST_TIME_STATE0: u32 = 0x1f;

/// `SMU__NUM_SCLK_DPM_STATE` × `SMU__NUM_MCLK_DPM_LEVELS`.
pub const SCLK_LEVELS: usize = 8;
pub const MCLK_LEVELS: usize = 4;
pub const ENTRY_SIZE: usize = 12;
pub const TABLE_SIZE: usize = SCLK_LEVELS * MCLK_LEVELS * ENTRY_SIZE;

/// `SMU74_Discrete_MCArbDramTimingTableEntry`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ArbEntry {
    pub dram_timing: u32,
    pub dram_timing2: u32,
    pub burst_time: u8,
}

impl ArbEntry {
    pub fn to_smc(&self) -> [u8; ENTRY_SIZE] {
        let mut b = [0u8; ENTRY_SIZE];
        b[0..4].copy_from_slice(&self.dram_timing.to_be_bytes());
        b[4..8].copy_from_slice(&self.dram_timing2.to_be_bytes());
        b[8] = self.burst_time;
        b
    }

    pub fn from_smc(b: &[u8; ENTRY_SIZE]) -> Self {
        Self {
            dram_timing: u32::from_be_bytes([b[0], b[1], b[2], b[3]]),
            dram_timing2: u32::from_be_bytes([b[4], b[5], b[6], b[7]]),
            burst_time: b[8],
        }
    }

    /// Offset de la entrada `[sclk][mclk]` dentro de la tabla.
    pub const fn offset(sclk: usize, mclk: usize) -> usize {
        (sclk * MCLK_LEVELS + mclk) * ENTRY_SIZE
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArbError {
    Exec(ExecError),
    /// La tabla tocó un registro que no es de los tres del árbitro ni BIOS_SCRATCH_4.
    UnexpectedRegister(u32),
}

/// Tarjeta simulada con solo los registros que usa la tabla 63.
struct ArbCard {
    scratch4: u32,
    timing: u32,
    timing2: u32,
    burst: u32,
    unexpected: Option<u32>,
}

impl Card for ArbCard {
    fn reg_read(&mut self, reg: u32) -> u32 {
        match reg {
            BIOS_SCRATCH_4 => self.scratch4,
            MC_ARB_DRAM_TIMING => self.timing,
            MC_ARB_DRAM_TIMING2 => self.timing2,
            MC_ARB_BURST_TIME => self.burst,
            _ => {
                self.unexpected.get_or_insert(reg);
                0
            }
        }
    }
    fn reg_write(&mut self, reg: u32, value: u32) {
        match reg {
            MC_ARB_DRAM_TIMING => self.timing = value,
            MC_ARB_DRAM_TIMING2 => self.timing2 = value,
            MC_ARB_BURST_TIME => self.burst = value,
            _ => {
                self.unexpected.get_or_insert(reg);
            }
        }
    }
    fn delay_us(&mut self, _us: u32) {}
}

/// `polaris10_populate_memory_timing_parameters` para un par de relojes (10 kHz).
/// `bios_scratch_4` dice qué módulo de memoria está montado (bits 23:16), igual que en
/// [`crate::vram::VramInfo::installed`]: la VBIOS elige los tiempos de ese módulo.
pub fn arb_entry(
    it: &mut Interpreter<'_>,
    bios_scratch_4: u32,
    sclk: u32,
    mclk: u32,
) -> Result<ArbEntry, ArbError> {
    // SET_ENGINE_CLOCK_PS_ALLOCATION: reloj de núcleo con la orden en el byte alto, y
    // el de memoria en el dword siguiente.
    let mut ps = [0u32; 16];
    ps[0] = (sclk & SET_CLOCK_FREQ_MASK) | (COMPUTE_ENGINE_PLL_PARAM << 24);
    ps[1] = mclk & SET_CLOCK_FREQ_MASK;
    let mut card = ArbCard {
        scratch4: bios_scratch_4,
        timing: 0,
        timing2: 0,
        burst: 0,
        unexpected: None,
    };
    it.execute_table(&mut card, DYNAMIC_MEMORY_SETTINGS, &mut ps)
        .map_err(ArbError::Exec)?;
    if let Some(reg) = card.unexpected {
        return Err(ArbError::UnexpectedRegister(reg));
    }
    Ok(ArbEntry {
        dram_timing: card.timing,
        dram_timing2: card.timing2,
        burst_time: (card.burst & BURST_TIME_STATE0) as u8,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout() {
        assert_eq!(TABLE_SIZE, 384);
        assert_eq!(ArbEntry::offset(1, 0), 48);
        let e = ArbEntry {
            dram_timing: 0x0909_0304,
            dram_timing2: 0x0b0e_0b1f,
            burst_time: 2,
        };
        let b = e.to_smc();
        assert_eq!(&b[..9], &[9, 9, 3, 4, 0x0b, 0x0e, 0x0b, 0x1f, 2]);
        assert_eq!(ArbEntry::from_smc(&b), e);
    }

    #[test]
    fn real_rom_if_present() {
        extern crate std;
        use crate::AtomBios;
        let Ok(image) = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../target/vbios/polaris.rom"
        )) else {
            return;
        };
        if AtomBios::new(&image).and_then(|b| b.subsystem()) != Ok((0x1da2, 0xe366)) {
            return;
        }
        let mut scratch = std::vec![0u32; 5 * 1024];
        let mut it = Interpreter::new(&image, &mut scratch).unwrap();
        // Hynix montada (BIOS_SCRATCH_4 = 0x20000). Valores del SMC del 2026-12-03.
        let e = arb_entry(&mut it, 0x0002_0000, 30000, 30000).unwrap();
        assert_eq!(
            e,
            ArbEntry {
                dram_timing: 0x0909_0304,
                dram_timing2: 0x0b0e_0b1f,
                burst_time: 2
            }
        );
        let e = arb_entry(&mut it, 0x0002_0000, 141_100, 200_000).unwrap();
        assert_eq!(
            (e.dram_timing, e.dram_timing2, e.burst_time),
            (0x2d27_0e13, 0x102e_2299, 1)
        );
    }
}
