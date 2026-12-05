// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Niveles ACPI: `SMU74_Discrete_ACPILevel` (núcleo) y `MemoryACPILevel`, como
//! `polaris10_populate_smc_acpi_level`.
//!
//! Los dos usan los relojes de arranque de FirmwareInfo, no los niveles DPM. En la
//! Nitro+ el sclk de arranque (300 MHz) cae en el nivel 0, que no usa ID de fuga: el
//! nivel ACPI sale entero de la VBIOS.

use super::levels::{MemoryLevel, Profile};
use super::voltage::{min_voltage, Control, DepTable, VoltError, VoltageSetup};
use super::SclkSetting;
use crate::{AtomBios, DataTable, Error};

/// `ulDefaultEngineClock` y `ulDefaultMemoryClock` de `ATOM_FIRMWARE_INFO_V2_2`, en
/// unidades de 10 kHz (`vbios_boot_state.sclk_bootup_value` / `mclk_bootup_value`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BootClocks {
    pub sclk: u32,
    pub mclk: u32,
}

pub fn boot_clocks(bios: &AtomBios<'_>) -> Result<BootClocks, Error> {
    let rom = bios.rom();
    let base = bios.data_table(DataTable::FirmwareInfo)?;
    let h = bios.table_header(DataTable::FirmwareInfo)?;
    if (h.format_rev, h.content_rev) < (2, 2) {
        return Err(Error::UnsupportedRevision(
            DataTable::FirmwareInfo,
            h.format_rev,
            h.content_rev,
        ));
    }
    Ok(BootClocks {
        sclk: rom.u32(base + 8)?,
        mclk: rom.u32(base + 12)?,
    })
}

/// `SMU74_Discrete_ACPILevel` (0x30 bytes).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AcpiLevel {
    pub flags: u32,
    pub min_voltage: u32,
    /// amdgpu no lo llena en Polaris: el reloj va en `sclk_setting`.
    pub sclk_frequency: u32,
    pub sclk_did: u8,
    pub display_watermark: u8,
    pub deep_sleep_div_id: u8,
    pub cc_pwr_dyn_rm: u32,
    pub cc_pwr_dyn_rm1: u32,
    pub sclk_setting: SclkSetting,
}

pub const ACPI_LEVEL_SIZE: usize = 0x30;

impl AcpiLevel {
    pub fn to_smc(&self) -> [u8; ACPI_LEVEL_SIZE] {
        let mut b = [0u8; ACPI_LEVEL_SIZE];
        b[0..4].copy_from_slice(&self.flags.to_be_bytes());
        b[4..8].copy_from_slice(&self.min_voltage.to_be_bytes());
        b[8..12].copy_from_slice(&self.sclk_frequency.to_be_bytes());
        b[12] = self.sclk_did;
        b[13] = self.display_watermark;
        b[14] = self.deep_sleep_div_id;
        b[16..20].copy_from_slice(&self.cc_pwr_dyn_rm.to_be_bytes());
        b[20..24].copy_from_slice(&self.cc_pwr_dyn_rm1.to_be_bytes());
        b[24..48].copy_from_slice(&self.sclk_setting.to_smc());
        b
    }

    pub fn from_smc(b: &[u8; ACPI_LEVEL_SIZE]) -> Self {
        let be32 = |o: usize| u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        Self {
            flags: be32(0),
            min_voltage: be32(4),
            sclk_frequency: be32(8),
            sclk_did: b[12],
            display_watermark: b[13],
            deep_sleep_div_id: b[14],
            cc_pwr_dyn_rm: be32(16),
            cc_pwr_dyn_rm1: be32(20),
            sclk_setting: SclkSetting::from_smc(b[24..48].try_into().unwrap()),
        }
    }
}

/// Nivel ACPI del núcleo. `sclk` es el `SclkSetting` del reloj de arranque
/// ([`super::sclk_setting`] con [`BootClocks::sclk`]).
pub fn acpi_level(
    setup: &VoltageSetup,
    dep_sclk: &DepTable,
    sclk: SclkSetting,
) -> Result<AcpiLevel, VoltError> {
    let (min_voltage, _mvdd) = min_voltage(setup, dep_sclk, sclk.sclk_frequency)?;
    Ok(AcpiLevel {
        // Flags parte en 0 y amdgpu solo le quita PPSMC_SWSTATE_FLAG_DC.
        flags: 0,
        min_voltage,
        sclk_setting: sclk,
        ..Default::default()
    })
}

/// `MemoryACPILevel`: el reloj de memoria de arranque, sin actividad ni throttle.
pub fn memory_acpi_level(
    setup: &VoltageSetup,
    dep_mclk: &DepTable,
    boot_mclk: u32,
    profile: &Profile,
) -> Result<MemoryLevel, VoltError> {
    let (min_voltage, _mvdd) = min_voltage(setup, dep_mclk, boot_mclk)?;
    // polaris10_populate_mvdd_value(hwmgr, 0): con control de MVDD toma la fila de la
    // tabla de MVDD con el mismo índice que la primera fila de la tabla de dependencia
    // (sin VOLTAGE_SCALE, como amdgpu); sin control, 0.
    let min_mvdd = match setup.mvdd_control {
        Control::None => 0,
        _ => setup
            .mvdd_table
            .values()
            .first()
            .copied()
            .map_or(0, u32::from),
    };
    Ok(MemoryLevel {
        min_voltage,
        min_mvdd,
        mclk_frequency: boot_mclk,
        stutter_enable: 0,
        enabled_for_throttle: 0,
        enabled_for_activity: 0,
        up_hyst: 0,
        down_hyst: 100,
        voltage_down_hyst: 0,
        // "Para alinearse con otros sistemas": la actividad de sclk, no la de mclk.
        activity_level: profile.sclk_activity,
        display_watermark: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acpi_bytes_round_trip() {
        let a = AcpiLevel {
            min_voltage: 0x4064_0bb8,
            sclk_setting: SclkSetting {
                sclk_frequency: 30000,
                fcw_int: 0x30,
                ..Default::default()
            },
            ..Default::default()
        };
        let b = a.to_smc();
        assert_eq!(&b[4..8], &[0x40, 0x64, 0x0b, 0xb8]);
        assert_eq!(&b[24..28], &[0, 0, 0x75, 0x30]);
        assert_eq!(AcpiLevel::from_smc(&b), a);
    }

    #[test]
    fn real_rom_if_present() {
        extern crate std;
        use crate::atom::Interpreter;
        use crate::powerplay::PowerPlay;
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
        let setup = VoltageSetup::new(&bios, &pp).unwrap();
        let boot = boot_clocks(&bios).unwrap();
        assert_eq!(
            boot,
            BootClocks {
                sclk: 30000,
                mclk: 30000
            }
        );
        // El nivel 0 de sclk no tiene ID de fuga: el resto no hace falta resolverlo.
        let dep = DepTable::sclk(&pp, &|_| Some(1000)).unwrap();
        let mut scratch = std::vec![0u32; 5 * 1024];
        let mut it = Interpreter::new(&image, &mut scratch).unwrap();
        let s = super::super::sclk_setting(&mut it, boot.sclk).unwrap();
        let a = acpi_level(&setup, &dep, s).unwrap();
        // 750 mV de VDDC; VDDCI: el primero >= 750-200 en 800..950 = 800.
        assert_eq!(a.min_voltage, 3000 | (3200 << 15) | (1 << 30));
        let m = memory_acpi_level(
            &setup,
            &DepTable::mclk(&pp, &|_| None).unwrap(),
            boot.mclk,
            &Profile::polaris(256),
        )
        .unwrap();
        assert_eq!(
            (m.min_voltage, m.min_mvdd),
            (3000 | (3200 << 15) | (1 << 30), 0)
        );
        assert_eq!((m.down_hyst, m.activity_level), (100, 30));
    }
}
