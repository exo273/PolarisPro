// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! `SMU74_Discrete_GraphicsLevel` y `SMU74_Discrete_MemoryLevel`, como
//! `polaris10_populate_single_graphic_level` y `polaris10_populate_single_memory_level`.
//!
//! Algunos campos dependen del estado del sistema y no de la VBIOS: qué niveles están
//! activos (`enabled_mask`), el nivel PCIe, deep sleep (pantallas conectadas) y el
//! stutter de memoria. Van como parámetros.

use super::voltage::{min_voltage, DepTable, VoltError, VoltageSetup};
use super::SclkSetting;

/// `current_profile_setting` por defecto (`smu7_init_dpm_defaults`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Profile {
    pub sclk_up_hyst: u8,
    pub sclk_down_hyst: u8,
    pub sclk_activity: u16,
    pub mclk_up_hyst: u8,
    pub mclk_down_hyst: u8,
    pub mclk_activity: u16,
}

impl Profile {
    /// Polaris: la histéresis de memoria depende del ancho del bus (bits).
    pub fn polaris(vram_width: u32) -> Self {
        let (mclk_up_hyst, mclk_down_hyst, mclk_activity) = match vram_width {
            256 => (10, 60, 25),
            128 => (5, 16, 20),
            64 => (3, 16, 20),
            // amdgpu no cambia nada para otros anchos: quedan en 0.
            _ => (0, 0, 0),
        };
        Self {
            sclk_up_hyst: 0,
            sclk_down_hyst: 100,
            sclk_activity: 30, // SMU7_SCLK_TARGETACTIVITY_DFLT
            mclk_up_hyst,
            mclk_down_hyst,
            mclk_activity,
        }
    }
}

/// `PPSMC_DISPLAY_WATERMARK_LOW` / `HIGH`.
pub const DISPLAY_WATERMARK_LOW: u8 = 0;
pub const DISPLAY_WATERMARK_HIGH: u8 = 1;
/// `SMU7_MINIMUM_ENGINE_CLOCK` (10 kHz) y `SMU7_MAX_DEEPSLEEP_DIVIDER_ID`.
const MINIMUM_ENGINE_CLOCK: u32 = 2500;
const MAX_DEEPSLEEP_DIVIDER_ID: u8 = 5;

/// `smu7_get_sleep_divider_id_from_clock`.
pub fn sleep_divider_id(clock: u32, clock_in_sr: u32) -> u8 {
    let min = clock_in_sr.max(MINIMUM_ENGINE_CLOCK);
    if clock < min {
        return 0;
    }
    (0..=MAX_DEEPSLEEP_DIVIDER_ID)
        .rev()
        .find(|&i| clock >> i >= min)
        .unwrap_or(0)
}

/// `SMU74_Discrete_GraphicsLevel` (0x38 bytes).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GraphicsLevel {
    pub min_voltage: u32,
    pub pcie_dpm_level: u8,
    pub deep_sleep_div_id: u8,
    pub activity_level: u16,
    pub cg_spll_func_cntl3: u32,
    pub cg_spll_func_cntl4: u32,
    pub cc_pwr_dyn_rm: u32,
    pub cc_pwr_dyn_rm1: u32,
    pub sclk_did: u8,
    pub enabled_for_activity: u8,
    pub enabled_for_throttle: u8,
    pub up_hyst: u8,
    pub down_hyst: u8,
    pub voltage_down_hyst: u8,
    pub power_throttle: u8,
    pub sclk_setting: SclkSetting,
}

pub const GRAPHICS_LEVEL_SIZE: usize = 0x38;
pub const MEMORY_LEVEL_SIZE: usize = 0x18;

fn be32(b: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn be16(b: &[u8], o: usize) -> u16 {
    u16::from_be_bytes([b[o], b[o + 1]])
}

impl GraphicsLevel {
    pub fn to_smc(&self) -> [u8; GRAPHICS_LEVEL_SIZE] {
        let mut b = [0u8; GRAPHICS_LEVEL_SIZE];
        b[0..4].copy_from_slice(&self.min_voltage.to_be_bytes());
        b[4] = self.pcie_dpm_level;
        b[5] = self.deep_sleep_div_id;
        b[6..8].copy_from_slice(&self.activity_level.to_be_bytes());
        b[8..12].copy_from_slice(&self.cg_spll_func_cntl3.to_be_bytes());
        b[12..16].copy_from_slice(&self.cg_spll_func_cntl4.to_be_bytes());
        b[16..20].copy_from_slice(&self.cc_pwr_dyn_rm.to_be_bytes());
        b[20..24].copy_from_slice(&self.cc_pwr_dyn_rm1.to_be_bytes());
        b[24] = self.sclk_did;
        b[26] = self.enabled_for_activity;
        b[27] = self.enabled_for_throttle;
        b[28] = self.up_hyst;
        b[29] = self.down_hyst;
        b[30] = self.voltage_down_hyst;
        b[31] = self.power_throttle;
        b[32..56].copy_from_slice(&self.sclk_setting.to_smc());
        b
    }

    pub fn from_smc(b: &[u8; GRAPHICS_LEVEL_SIZE]) -> Self {
        Self {
            min_voltage: be32(b, 0),
            pcie_dpm_level: b[4],
            deep_sleep_div_id: b[5],
            activity_level: be16(b, 6),
            cg_spll_func_cntl3: be32(b, 8),
            cg_spll_func_cntl4: be32(b, 12),
            cc_pwr_dyn_rm: be32(b, 16),
            cc_pwr_dyn_rm1: be32(b, 20),
            sclk_did: b[24],
            enabled_for_activity: b[26],
            enabled_for_throttle: b[27],
            up_hyst: b[28],
            down_hyst: b[29],
            voltage_down_hyst: b[30],
            power_throttle: b[31],
            sclk_setting: SclkSetting::from_smc(b[32..56].try_into().unwrap()),
        }
    }
}

/// Estado del sistema que entra en un nivel de sclk.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GraphicsState {
    /// Bit i: nivel i activo (`sclk_dpm_enable_mask`).
    pub enabled_mask: u32,
    /// Niveles PCIe (`pcie_speed_table.count`); el nivel i usa `min(i, count-1)`.
    pub pcie_levels: u8,
    /// `min_core_set_clock_in_sr` si está el cap de deep sleep; si no, `None`.
    pub deep_sleep_clock_in_sr: Option<u32>,
}

/// `polaris10_populate_single_graphic_level` más lo que pone
/// `polaris10_populate_all_graphic_levels` para el nivel `index`.
pub fn graphics_level(
    setup: &VoltageSetup,
    dep: &DepTable,
    sclk: SclkSetting,
    profile: &Profile,
    index: usize,
    state: &GraphicsState,
) -> Result<GraphicsLevel, VoltError> {
    let (min_voltage, _mvdd) = min_voltage(setup, dep, sclk.sclk_frequency)?;
    let deep_sleep_div_id = match state.deep_sleep_clock_in_sr {
        // Solo los niveles 0 y 1 guardan el divisor de deep sleep.
        Some(sr) if index <= 1 => sleep_divider_id(sclk.sclk_frequency, sr),
        _ => 0,
    };
    let max_pcie = state.pcie_levels.saturating_sub(1);
    Ok(GraphicsLevel {
        min_voltage,
        pcie_dpm_level: (index as u8).min(max_pcie),
        deep_sleep_div_id,
        activity_level: profile.sclk_activity,
        enabled_for_activity: ((state.enabled_mask >> index) & 1) as u8,
        enabled_for_throttle: 1,
        up_hyst: profile.sclk_up_hyst,
        down_hyst: profile.sclk_down_hyst,
        sclk_setting: sclk,
        ..Default::default()
    })
}

/// `SMU74_Discrete_MemoryLevel` (0x18 bytes).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MemoryLevel {
    pub min_voltage: u32,
    pub min_mvdd: u32,
    /// 10 kHz.
    pub mclk_frequency: u32,
    pub stutter_enable: u8,
    pub enabled_for_throttle: u8,
    pub enabled_for_activity: u8,
    pub up_hyst: u8,
    pub down_hyst: u8,
    pub voltage_down_hyst: u8,
    pub activity_level: u16,
    pub display_watermark: u8,
}

impl MemoryLevel {
    pub fn to_smc(&self) -> [u8; MEMORY_LEVEL_SIZE] {
        let mut b = [0u8; MEMORY_LEVEL_SIZE];
        b[0..4].copy_from_slice(&self.min_voltage.to_be_bytes());
        b[4..8].copy_from_slice(&self.min_mvdd.to_be_bytes());
        b[8..12].copy_from_slice(&self.mclk_frequency.to_be_bytes());
        b[12] = self.stutter_enable;
        b[13] = self.enabled_for_throttle;
        b[14] = self.enabled_for_activity;
        b[16] = self.up_hyst;
        b[17] = self.down_hyst;
        b[18] = self.voltage_down_hyst;
        b[20..22].copy_from_slice(&self.activity_level.to_be_bytes());
        b[22] = self.display_watermark;
        b
    }

    pub fn from_smc(b: &[u8; MEMORY_LEVEL_SIZE]) -> Self {
        Self {
            min_voltage: be32(b, 0),
            min_mvdd: be32(b, 4),
            mclk_frequency: be32(b, 8),
            stutter_enable: b[12],
            enabled_for_throttle: b[13],
            enabled_for_activity: b[14],
            up_hyst: b[16],
            down_hyst: b[17],
            voltage_down_hyst: b[18],
            activity_level: be16(b, 20),
            display_watermark: b[22],
        }
    }
}

/// Estado del sistema que entra en un nivel de memoria.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoryState {
    /// Bit i: nivel i activo (`mclk_dpm_enable_mask`).
    pub enabled_mask: u32,
    /// Stutter de pantalla encendido (`DPG_PIPE_STUTTER_CONTROL`) con 1 o 2 pantallas.
    pub stutter_allowed: bool,
}

/// `MCLK_STUTTER_MODE_THRESHOLD`: hasta 400 MHz se permite stutter.
const MCLK_STUTTER_MODE_THRESHOLD: u32 = 40000;

/// `polaris10_populate_single_memory_level` más lo de
/// `polaris10_populate_all_memory_levels` para el nivel `index` de `count`.
pub fn memory_level(
    setup: &VoltageSetup,
    dep: &DepTable,
    clock: u32,
    profile: &Profile,
    index: usize,
    count: usize,
    state: &MemoryState,
) -> Result<MemoryLevel, VoltError> {
    let (min_voltage, min_mvdd) = min_voltage(setup, dep, clock)?;
    Ok(MemoryLevel {
        min_voltage,
        min_mvdd,
        mclk_frequency: clock,
        stutter_enable: u8::from(state.stutter_allowed && clock <= MCLK_STUTTER_MODE_THRESHOLD),
        enabled_for_throttle: 1,
        enabled_for_activity: ((state.enabled_mask >> index) & 1) as u8,
        up_hyst: profile.mclk_up_hyst,
        down_hyst: profile.mclk_down_hyst,
        voltage_down_hyst: 0,
        activity_level: profile.mclk_activity,
        display_watermark: if index + 1 == count {
            DISPLAY_WATERMARK_HIGH
        } else {
            DISPLAY_WATERMARK_LOW
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleep_divider() {
        // 300 MHz con mínimo 25 MHz: 300/8 = 37,5 >= 25, 300/16 < 25 -> 3.
        assert_eq!(sleep_divider_id(30000, 0), 3);
        assert_eq!(sleep_divider_id(141_100, 0), 5);
        assert_eq!(sleep_divider_id(2000, 0), 0);
    }

    #[test]
    fn level_bytes_round_trip() {
        let m = MemoryLevel {
            min_voltage: 0x4064_0bb8,
            min_mvdd: 4000,
            mclk_frequency: 200_000,
            enabled_for_throttle: 1,
            up_hyst: 10,
            down_hyst: 60,
            activity_level: 25,
            display_watermark: 1,
            ..Default::default()
        };
        let b = m.to_smc();
        assert_eq!(&b[8..12], &[0x00, 0x03, 0x0d, 0x40]);
        assert_eq!(MemoryLevel::from_smc(&b), m);
        let g = GraphicsLevel {
            min_voltage: 0x4064_0bb8,
            activity_level: 30,
            enabled_for_throttle: 1,
            down_hyst: 100,
            ..Default::default()
        };
        assert_eq!(GraphicsLevel::from_smc(&g.to_smc()), g);
    }
}
