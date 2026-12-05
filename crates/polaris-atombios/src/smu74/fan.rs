// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! `SMU74_Discrete_FanTable`: la curva del ventilador que maneja el firmware del SMC,
//! como `polaris10_thermal_setup_fan_table`.
//!
//! Sale de la tabla de ventilador de PowerPlay más tres valores del hardware:
//! `CG_FDO_CTRL1.FMAX_DUTY100` (cuánto es el 100 % de PWM), `CG_MULT_THERMAL_CTRL.TEMP_SEL`
//! (qué sensor) y el reloj de referencia (`vi_get_xclk`). Van como [`FanHardware`].

use crate::powerplay::{FanTable, PowerPlay};
use crate::{AtomBios, DataTable, Error};

/// `SMU74_Discrete_FanTable` (36 bytes).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SmcFanTable {
    pub fdo_mode: u16,
    pub temp_min: i16,
    pub temp_med: i16,
    pub temp_max: i16,
    pub slope1: i16,
    pub slope2: i16,
    pub fdo_min: i16,
    pub hyst_up: i16,
    pub hyst_down: i16,
    pub hyst_slope: i16,
    pub temp_resp_lim: i16,
    /// Los tres siguientes los escribe el firmware mientras corre.
    pub temp_curr: i16,
    pub slope_curr: i16,
    pub pwm_curr: i16,
    pub refresh_period: u32,
    pub fdo_max: i16,
    pub temp_src: u8,
}

pub const FAN_TABLE_SIZE: usize = 36;

impl SmcFanTable {
    pub fn to_smc(&self) -> [u8; FAN_TABLE_SIZE] {
        let mut b = [0u8; FAN_TABLE_SIZE];
        let halves = [
            self.fdo_mode as i16,
            self.temp_min,
            self.temp_med,
            self.temp_max,
            self.slope1,
            self.slope2,
            self.fdo_min,
            self.hyst_up,
            self.hyst_down,
            self.hyst_slope,
            self.temp_resp_lim,
            self.temp_curr,
            self.slope_curr,
            self.pwm_curr,
        ];
        for (i, h) in halves.iter().enumerate() {
            b[2 * i..2 * i + 2].copy_from_slice(&h.to_be_bytes());
        }
        b[28..32].copy_from_slice(&self.refresh_period.to_be_bytes());
        b[32..34].copy_from_slice(&self.fdo_max.to_be_bytes());
        b[34] = self.temp_src;
        b
    }

    pub fn from_smc(b: &[u8; FAN_TABLE_SIZE]) -> Self {
        let h = |i: usize| i16::from_be_bytes([b[2 * i], b[2 * i + 1]]);
        Self {
            fdo_mode: h(0) as u16,
            temp_min: h(1),
            temp_med: h(2),
            temp_max: h(3),
            slope1: h(4),
            slope2: h(5),
            fdo_min: h(6),
            hyst_up: h(7),
            hyst_down: h(8),
            hyst_slope: h(9),
            temp_resp_lim: h(10),
            temp_curr: h(11),
            slope_curr: h(12),
            pwm_curr: h(13),
            refresh_period: u32::from_be_bytes([b[28], b[29], b[30], b[31]]),
            fdo_max: h(16),
            temp_src: b[34],
        }
    }
}

/// Lo que amdgpu lee del hardware para la tabla.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FanHardware {
    /// `CG_FDO_CTRL1.FMAX_DUTY100`. 0: amdgpu no usa control del ventilador por firmware.
    pub duty100: u32,
    /// `CG_MULT_THERMAL_CTRL.TEMP_SEL`.
    pub temp_sel: u8,
    /// `vi_get_xclk`, en 10 kHz.
    pub xclk: u32,
}

/// `usCoreReferenceClock` de FirmwareInfo (10 kHz): `adev->clock.spll.reference_freq`.
pub fn core_reference_clock(bios: &AtomBios<'_>) -> Result<u32, Error> {
    let base = bios.data_table(DataTable::FirmwareInfo)?;
    Ok(u32::from(bios.rom().u16(base + 0x52)?))
}

/// `vi_get_xclk` para una GPU dedicada: el reloj de referencia, o un cuarto si
/// `CG_CLKPIN_CNTL.XTALIN_DIVIDE`, o 10 MHz si `CG_CLKPIN_CNTL_2.MUX_TCLK_TO_XCLK`.
pub fn xclk(reference: u32, cg_clkpin_cntl: u32, cg_clkpin_cntl_2: u32) -> u32 {
    const MUX_TCLK_TO_XCLK: u32 = 0x100;
    const XTALIN_DIVIDE: u32 = 0x2;
    if cg_clkpin_cntl_2 & MUX_TCLK_TO_XCLK != 0 {
        1000
    } else if cg_clkpin_cntl & XTALIN_DIVIDE != 0 {
        reference / 4
    } else {
        reference
    }
}

/// `ulCycleDelay` fijo de `init_thermal_controller`.
const CYCLE_DELAY: u32 = 100_000;

/// `polaris10_thermal_setup_fan_table`. `None` cuando amdgpu no carga la tabla: sin
/// ventilador, sin tabla de ventilador en PowerPlay (control por hardware) o
/// `duty100` = 0.
pub fn fan_table(pp: &PowerPlay<'_>, hw: &FanHardware) -> Result<Option<SmcFanTable>, Error> {
    if pp.thermal_controller()?.is_some_and(|t| t.no_fan()) || hw.duty100 == 0 {
        return Ok(None);
    }
    let Some(f) = pp.fan_table()? else {
        return Ok(None);
    };
    Ok(Some(build(&f, hw)))
}

fn build(f: &FanTable, hw: &FanHardware) -> SmcFanTable {
    let d = hw.duty100;
    let fdo_min = (u32::from(f.pwm_min) * d / 10000) as i16;
    let t_diff1 = u32::from(f.t_med.wrapping_sub(f.t_min)).max(1);
    let t_diff2 = u32::from(f.t_high.wrapping_sub(f.t_med)).max(1);
    let pwm_diff1 = u32::from(f.pwm_med.wrapping_sub(f.pwm_min));
    let pwm_diff2 = u32::from(f.pwm_high.wrapping_sub(f.pwm_med));
    let slope = |pwm: u32, t: u32| ((50 + 16 * d * pwm / t) / 100) as i16;
    let deg = |t: u16| ((50 + u32::from(t)) / 100) as i16;
    SmcFanTable {
        // FDO_MODE_HARDWARE.
        fdo_mode: 0,
        temp_min: deg(f.t_min),
        temp_med: deg(f.t_med),
        temp_max: deg(f.t_max),
        slope1: slope(pwm_diff1, t_diff1),
        slope2: slope(pwm_diff2, t_diff2),
        fdo_min,
        hyst_up: 1,
        hyst_down: i16::from(f.t_hyst),
        hyst_slope: 1,
        temp_resp_lim: 5,
        refresh_period: CYCLE_DELAY * hw.xclk / 1600,
        fdo_max: d as i16,
        temp_src: hw.temp_sel,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xclk_like_vi() {
        assert_eq!(xclk(10000, 0, 0), 10000);
        assert_eq!(xclk(10000, 0x2, 0), 2500);
        assert_eq!(xclk(10000, 0x2, 0x100), 1000);
    }

    #[test]
    fn bytes_round_trip() {
        let t = SmcFanTable {
            temp_min: 40,
            temp_max: 109,
            refresh_period: 156_250,
            fdo_max: 135,
            temp_src: 1,
            ..Default::default()
        };
        let b = t.to_smc();
        assert_eq!(&b[2..4], &[0, 40]);
        assert_eq!(&b[28..35], &[0, 2, 0x62, 0x5a, 0, 135, 1]);
        assert_eq!(SmcFanTable::from_smc(&b), t);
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
        if bios.subsystem() != Ok((0x1da2, 0xe366)) {
            return;
        }
        let pp = PowerPlay::new(&bios).unwrap();
        assert_eq!(core_reference_clock(&bios).unwrap(), 10000);
        // En el SMC del 2026-12-03: FdoMax 135 y RefreshPeriod 156250, que sale de
        // xclk = 25 MHz (XTALIN_DIVIDE).
        let hw = FanHardware {
            duty100: 135,
            temp_sel: 0,
            xclk: xclk(10000, 0x2, 0),
        };
        let t = fan_table(&pp, &hw).unwrap().unwrap();
        assert_eq!((t.temp_min, t.temp_med, t.temp_max), (40, 65, 109));
        assert_eq!((t.slope1, t.slope2, t.fdo_min), (17, 22, 27));
        assert_eq!(
            (t.hyst_up, t.hyst_down, t.hyst_slope, t.temp_resp_lim),
            (1, 3, 1, 5)
        );
        assert_eq!((t.refresh_period, t.fdo_max), (156_250, 135));
        // Sin FMAX_DUTY100 amdgpu no carga la tabla.
        assert_eq!(
            fan_table(&pp, &FanHardware { duty100: 0, ..hw }).unwrap(),
            None
        );
    }
}
