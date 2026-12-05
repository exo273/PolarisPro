// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 4: la parte de `SMU74_Discrete_DpmTable` que sale de la VBIOS (Polaris10/11/12).
//!
//! Sigue `polaris10_smumgr.c` de Linux:
//! - [`sclk_ranges`]: `polaris10_get_sclk_range_table`, de `SMU_Info` v2.1.
//! - [`sclk_setting`]: `polaris10_calculate_sclk_params`, que ejecuta la tabla de
//!   comandos ComputeMemoryEnginePLL. Esa tabla solo calcula: si tocara un registro,
//!   [`sclk_setting`] da error.
//!
//! El SMC es big-endian. amdgpu convierte cada campo (`CONVERT_FROM_HOST_TO_SMC_*`)
//! antes de copiar la tabla. Los `to_smc` de aquí dan esos mismos bytes.
//! Los offsets salen de compilar `smu74.h`/`smu74_discrete.h` (MIT) con clang.

pub mod acpi;
pub mod arb;
pub mod dpm;
pub mod evv;
pub mod fan;
pub mod levels;
pub mod link;
pub mod voltage;

use crate::atom::{Card, ExecError, Interpreter};
use crate::{AtomBios, DataTable, Error};

/// Offsets dentro de `SMU74_Discrete_DpmTable` (0x75c bytes en total).
pub mod dpm_table {
    pub const SIZE: usize = 0x75c;
    pub const GRAPHICS_DPM_LEVEL_COUNT: usize = 0xd0;
    pub const MEMORY_DPM_LEVEL_COUNT: usize = 0xd1;
    pub const LINK_LEVEL_COUNT: usize = 0xd2;
    pub const MEMORY_LEVEL_SIZE: usize = 0x18;
    pub const MAX_MEMORY_LEVELS: usize = 4;
    pub const SHARED_RAILS: usize = 0xde;
    pub const GRAPHICS_LEVEL: usize = 0xec;
    pub const MEMORY_ACPI_LEVEL: usize = 0x2ac;
    pub const MEMORY_LEVEL: usize = 0x2c4;
    pub const LINK_LEVEL: usize = 0x324;
    pub const LINK_LEVEL_SIZE: usize = 0x10;
    pub const MAX_LINK_LEVELS: usize = 8;
    pub const ACPI_LEVEL: usize = 0x3a4;
    pub const ULV: usize = 0x574;
    pub const PCIE_BOOT_LINK_LEVEL: usize = 0x640;
    pub const SCLK_FCW_RANGE_TABLE: usize = 0x6e4;
    pub const GRAPHICS_LEVEL_SIZE: usize = 0x38;
    pub const MAX_GRAPHICS_LEVELS: usize = 8;
    /// `SclkSetting` dentro de cada `SMU74_Discrete_GraphicsLevel`.
    pub const LEVEL_SCLK_SETTING: usize = 0x20;
}

/// Índice de ComputeMemoryEnginePLL en la lista maestra de tablas de comandos.
pub const COMPUTE_MEMORY_ENGINE_PLL: u8 = 60;
const COMPUTE_GPUCLK_INPUT_FLAG_SCLK: u32 = 1;
/// `NUM_SCLK_RANGE`.
pub const NUM_SCLK_RANGE: usize = 8;

/// Una entrada de `SclkFcwRangeTable` (`sclkFcwRange_t`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SclkFcwRange {
    pub vco_setting: u8,
    pub postdiv: u8,
    pub fcw_pcc: u16,
    pub fcw_trans_upper: u16,
    pub fcw_trans_lower: u16,
}

impl SclkFcwRange {
    pub fn to_smc(&self) -> [u8; 8] {
        let mut b = [0u8; 8];
        b[0] = self.vco_setting;
        b[1] = self.postdiv;
        b[2..4].copy_from_slice(&self.fcw_pcc.to_be_bytes());
        b[4..6].copy_from_slice(&self.fcw_trans_upper.to_be_bytes());
        b[6..8].copy_from_slice(&self.fcw_trans_lower.to_be_bytes());
        b
    }
}

/// Lo que se usa de `ATOM_SMU_INFO_V2_1`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SmuInfo {
    pub ranges: [SclkFcwRange; NUM_SCLK_RANGE],
    pub entries: u8,
    /// `ucSharePowerSource`: va a `SharedRails` en las P20 y P30.
    pub share_power_source: u8,
}

/// `atomctrl_get_smc_sclk_range_table`. Las entradas que la ROM no trae quedan en
/// cero, como en amdgpu (que parte de una tabla en cero).
pub fn sclk_ranges(bios: &AtomBios<'_>) -> Result<SmuInfo, Error> {
    let rom = bios.rom();
    let base = bios.data_table(DataTable::SmuInfo)?;
    let h = bios.table_header(DataTable::SmuInfo)?;
    if h.format_rev != 2 || h.content_rev < 1 {
        return Err(Error::UnsupportedRevision(
            DataTable::SmuInfo,
            h.format_rev,
            h.content_rev,
        ));
    }
    let entries = rom.u8(base + 4)?;
    if usize::from(entries) > NUM_SCLK_RANGE {
        return Err(Error::OutOfBounds(base + 4));
    }
    let mut info = SmuInfo {
        entries,
        share_power_source: rom.u8(base + 6)?,
        ..Default::default()
    };
    for (i, r) in info.ranges.iter_mut().take(entries.into()).enumerate() {
        // ATOM_SCLK_FCW_RANGE_ENTRY_V1: ulMaxSclkFreq, ucVco_setting, ucPostdiv,
        // ucFcw_pcc, ucFcw_trans_upper, ucRcw_trans_lower (12 bytes).
        let e = base + 8 + 12 * i;
        *r = SclkFcwRange {
            vco_setting: rom.u8(e + 4)?,
            postdiv: rom.u8(e + 5)?,
            fcw_pcc: rom.u16(e + 6)?,
            fcw_trans_upper: rom.u16(e + 8)?,
            fcw_trans_lower: rom.u16(e + 10)?,
        };
    }
    Ok(info)
}

/// `SMU_SclkSetting`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SclkSetting {
    /// En unidades de 10 kHz.
    pub sclk_frequency: u32,
    pub fcw_int: u16,
    pub fcw_frac: u16,
    pub pcc_fcw_int: u16,
    pub pll_range: u8,
    pub ssc_en: u8,
    pub sclk_slew_rate: u16,
    pub pcc_up_slew_rate: u16,
    pub pcc_down_slew_rate: u16,
    pub fcw1_int: u16,
    pub fcw1_frac: u16,
    pub sclk_ss_slew_rate: u16,
}

impl SclkSetting {
    pub fn to_smc(&self) -> [u8; 24] {
        let mut b = [0u8; 24];
        b[0..4].copy_from_slice(&self.sclk_frequency.to_be_bytes());
        let mut put = |off: usize, v: u16| b[off..off + 2].copy_from_slice(&v.to_be_bytes());
        put(4, self.fcw_int);
        put(6, self.fcw_frac);
        put(8, self.pcc_fcw_int);
        put(12, self.sclk_slew_rate);
        put(14, self.pcc_up_slew_rate);
        put(16, self.pcc_down_slew_rate);
        put(18, self.fcw1_int);
        put(20, self.fcw1_frac);
        put(22, self.sclk_ss_slew_rate);
        b[10] = self.pll_range;
        b[11] = self.ssc_en;
        b
    }

    /// Lee los bytes big-endian que tiene el SMC.
    pub fn from_smc(b: &[u8; 24]) -> Self {
        let h = |o: usize| u16::from_be_bytes([b[o], b[o + 1]]);
        Self {
            sclk_frequency: u32::from_be_bytes([b[0], b[1], b[2], b[3]]),
            fcw_int: h(4),
            fcw_frac: h(6),
            pcc_fcw_int: h(8),
            pll_range: b[10],
            ssc_en: b[11],
            sclk_slew_rate: h(12),
            pcc_up_slew_rate: h(14),
            pcc_down_slew_rate: h(16),
            fcw1_int: h(18),
            fcw1_frac: h(20),
            sclk_ss_slew_rate: h(22),
        }
    }
}

/// Tarjeta para tablas que solo calculan: cualquier acceso al hardware es un error.
struct NoHardware {
    touched: Option<u32>,
}

impl Card for NoHardware {
    fn reg_read(&mut self, reg: u32) -> u32 {
        self.touched.get_or_insert(reg);
        0
    }
    fn reg_write(&mut self, reg: u32, _value: u32) {
        self.touched.get_or_insert(reg);
    }
    fn delay_us(&mut self, _us: u32) {}
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SclkError {
    Exec(ExecError),
    /// La tabla tocó este registro (en dwords): no es puro cálculo.
    TouchedHardware(u32),
}

/// `polaris10_calculate_sclk_params` por la vía de la VBIOS
/// (`atomctrl_get_engine_pll_dividers_ai`). `clock` en unidades de 10 kHz.
pub fn sclk_setting(it: &mut Interpreter<'_>, clock: u32) -> Result<SclkSetting, SclkError> {
    // COMPUTE_GPU_CLOCK_OUTPUT_PARAMETERS_V1_7, 24 bytes.
    let mut ps = [0u32; 16];
    ps[0] = (clock & 0x00ff_ffff) | (COMPUTE_GPUCLK_INPUT_FLAG_SCLK << 24);
    let mut card = NoHardware { touched: None };
    it.execute_table(&mut card, COMPUTE_MEMORY_ENGINE_PLL, &mut ps)
        .map_err(SclkError::Exec)?;
    if let Some(reg) = card.touched {
        return Err(SclkError::TouchedHardware(reg));
    }
    let byte = |i: usize| (ps[i / 4] >> (8 * (i % 4))) as u8;
    let half = |i: usize| u16::from_le_bytes([byte(i), byte(i + 1)]);
    Ok(SclkSetting {
        sclk_frequency: clock,
        fcw_frac: half(4),
        fcw_int: half(6),
        // ucSclkPostDiv (8) y ucSclkVcoMode (9) no van a la tabla del SMC.
        pll_range: byte(10),
        ssc_en: byte(11),
        fcw1_frac: half(12),
        fcw1_int: half(14),
        pcc_fcw_int: half(18),
        sclk_ss_slew_rate: half(20),
        pcc_up_slew_rate: half(22),
        sclk_slew_rate: 0x400,
        pcc_down_slew_rate: 0xffff,
    })
}

/// `atomctrl_get_dfs_pll_dividers_vi`: el divisor DFS (`ucPostDiv`) para `clock`
/// (10 kHz), y el reloj que resulta. Es la misma tabla 60 con el tipo de reloj por defecto.
pub fn dfs_divider(it: &mut Interpreter<'_>, clock: u32) -> Result<(u8, u32), SclkError> {
    // COMPUTE_GPU_CLOCK_OUTPUT_PARAMETERS_V1_6: ulClock:24 | ucPostDiv:8 (entrada 0).
    let mut ps = [0u32; 16];
    ps[0] = clock & 0x00ff_ffff;
    let mut card = NoHardware { touched: None };
    it.execute_table(&mut card, COMPUTE_MEMORY_ENGINE_PLL, &mut ps)
        .map_err(SclkError::Exec)?;
    if let Some(reg) = card.touched {
        return Err(SclkError::TouchedHardware(reg));
    }
    Ok(((ps[0] >> 24) as u8, ps[0] & 0x00ff_ffff))
}

/// Bytes del SMC tal como quedan en el archivo de `polaris-smcdump` (dwords leídos por
/// `amdgpu_regs_smc`, guardados little-endian): se da vuelta cada dword para recuperar
/// el orden de la memoria del SMC.
pub fn smc_bytes_from_dump(dump: &[u8], out: &mut [u8]) -> usize {
    let (src, _) = dump.as_chunks::<4>();
    let (dst, _) = out.as_chunks_mut::<4>();
    let mut n = 0;
    for (d, o) in src.iter().zip(dst.iter_mut()) {
        *o = [d[3], d[2], d[1], d[0]];
        n += 4;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sclk_setting_round_trip() {
        let s = SclkSetting {
            sclk_frequency: 141_100,
            fcw_int: 0x38,
            fcw_frac: 0x70a3,
            pcc_fcw_int: 0x2d,
            pll_range: 2,
            ssc_en: 1,
            sclk_slew_rate: 0x400,
            pcc_up_slew_rate: 0x2ed,
            pcc_down_slew_rate: 0xffff,
            fcw1_int: 0x38,
            fcw1_frac: 0x2c6f,
            sclk_ss_slew_rate: 0xb,
        };
        let b = s.to_smc();
        assert_eq!(
            &b[..12],
            &[0, 2, 0x27, 0x2c, 0, 0x38, 0x70, 0xa3, 0, 0x2d, 2, 1]
        );
        assert_eq!(SclkSetting::from_smc(&b), s);
    }

    #[test]
    fn dump_byte_order() {
        // amdgpu_regs_smc da el dword 0x00022AAC para los bytes 00 02 2A AC del SMC.
        let dump = 0x0002_2aacu32.to_le_bytes();
        let mut out = [0u8; 4];
        assert_eq!(smc_bytes_from_dump(&dump, &mut out), 4);
        assert_eq!(out, [0x00, 0x02, 0x2a, 0xac]);
    }

    #[test]
    fn real_rom_if_present() {
        extern crate std;
        let Ok(image) = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../target/vbios/polaris.rom"
        )) else {
            return;
        };
        let bios = AtomBios::new(&image).unwrap();
        let info = sclk_ranges(&bios).unwrap();
        // Esta ROM trae 4 rangos; amdgpu deja el resto en cero.
        assert_eq!(info.entries, 4);
        assert_eq!(info.ranges[4], SclkFcwRange::default());
        let mut scratch = std::vec![0u32; 5 * 1024];
        let mut it = Interpreter::new(&image, &mut scratch).unwrap();
        let s = sclk_setting(&mut it, 141_100).unwrap();
        // 1411 MHz con referencia de 100 MHz y postdiv 2^2: fcw = 56.44.
        assert_eq!((s.fcw_int, s.fcw_frac, s.pll_range), (0x38, 0x70a3, 2));
        let r = info.ranges[usize::from(s.pll_range)];
        assert_eq!(r.postdiv, 2);
        // DFS: 300 MHz sale exacto con divisor 48; 0 (tabla de BIF sin reloj) da 127.
        assert_eq!(dfs_divider(&mut it, 30000), Ok((48, 30000)));
        assert_eq!(dfs_divider(&mut it, 0).unwrap().0, 127);
    }
}
