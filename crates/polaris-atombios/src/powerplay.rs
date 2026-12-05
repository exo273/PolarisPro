// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Tabla PowerPlay de Tonga/Polaris (`ATOM_Tonga_POWERPLAYTABLE`, revisión de formato 7).
//!
//! Estructuras empaquetadas (`#pragma pack(1)`) de `pptable_v1_0.h` de Linux (MIT).
//! Los offsets de las subtablas son relativos al inicio de la tabla PowerPlay, y
//! la lectura de cada una sigue `process_pptables_v1_0.c`.

use crate::{AtomBios, DataTable, Error, Rom, TableHeader};

/// Cabecera de `ATOM_Tonga_POWERPLAYTABLE` y acceso a sus subtablas.
#[derive(Clone, Copy)]
pub struct PowerPlay<'a> {
    rom: Rom<'a>,
    base: usize,
    pub header: TableHeader,
    pub table_revision: u8,
    pub golden_pp_id: u32,
    pub golden_revision: u32,
    pub platform_caps: u32,
    /// Overdrive máximo de núcleo y memoria, en unidades de 10 kHz.
    pub max_od_engine_clock: u32,
    pub max_od_memory_clock: u32,
    pub power_control_limit: u16,
    /// `usUlvVoltageOffset`, en mV. 0: la tarjeta no usa ULV.
    pub ulv_voltage_offset: u16,
}

/// Fila de `ATOM_Tonga_SCLK_Dependency_Record` / `ATOM_Polaris_SCLK_Dependency_Record`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SclkLevel {
    /// Reloj de núcleo, en unidades de 10 kHz.
    pub sclk: u32,
    /// Índice en la tabla de VDDC.
    pub vddc_index: u8,
    pub vddc_offset: u16,
    pub edc_current: u16,
    pub reliability_temperature: u8,
    pub cks_voffset: u8,
    /// Bit 7 de `ucCKSVOffsetandDisable` a 0 significa nivel habilitado.
    pub enabled: bool,
    /// Solo en el registro de Polaris (revisión >= 1).
    pub sclk_offset: Option<u32>,
}

/// Fila de `ATOM_Tonga_MCLK_Dependency_Record`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MclkLevel {
    /// Reloj de memoria, en unidades de 10 kHz.
    pub mclk: u32,
    pub vddc_index: u8,
    /// mV.
    pub vddci: u16,
    pub vddgfx_offset: u16,
    /// mV.
    pub mvdd: u16,
}

/// Fila de `ATOM_Tonga_Voltage_Lookup_Record`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VoltageEntry {
    /// mV, o un ID de fuga `0xff01..` que el driver resuelve con el SMU.
    pub vdd: u16,
    pub cac_low: u16,
    pub cac_mid: u16,
    pub cac_high: u16,
}

/// Fila de `ATOM_Tonga_PCIE_Record` / `ATOM_Polaris10_PCIE_Record`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PcieLevel {
    /// 0 = Gen1, 1 = Gen2, 2 = Gen3 (`PP_PCIEGen`).
    pub gen_speed: u8,
    /// Número de carriles.
    pub lane_width: u8,
    /// Reloj del BIF (10 kHz). Solo en el registro de Polaris (revisión >= 1); si no, 0.
    pub pcie_sclk: u32,
}

/// Lo que usa amdgpu de `ATOM_Tonga_Fan_Table` / `ATOM_Fiji_Fan_Table` /
/// `ATOM_Polaris_Fan_Table` (`init_thermal_controller`). Las tres empiezan igual.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FanTable {
    pub revision: u8,
    /// Histéresis de temperatura, en °C.
    pub t_hyst: u8,
    /// Temperaturas en centésimas de °C.
    pub t_min: u16,
    pub t_med: u16,
    pub t_high: u16,
    /// PWM en centésimas de %.
    pub pwm_min: u16,
    pub pwm_med: u16,
    pub pwm_high: u16,
    pub t_max: u16,
    pub control_mode: u8,
    pub pwm_max: u16,
    /// `ulMinFanSCLKAcousticLimit`, en 10 kHz (amdgpu lo divide por 100 para el SMC).
    pub min_fan_sclk_acoustic_limit: u32,
    pub target_temperature: u8,
    pub minimum_pwm_limit: u8,
}

/// Campos de `ATOM_Polaris_PowerTune_Table` (revisión >= 4) que usa
/// `polaris10_init_smc_table`. Temperaturas en °C, potencias en W.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PowerTune {
    pub revision: u8,
    pub tdp: u16,
    pub tdc: u16,
    pub low_cac_leakage: u16,
    pub high_cac_leakage: u16,
    pub maximum_power_delivery_limit: u16,
    /// `usTjMax`: también `usTargetOperatingTemp` al cargar la tabla.
    pub tj_max: u16,
    pub data_set_id: u16,
    pub software_shutdown_temp: u16,
    pub clock_stretch_amount: u16,
    pub temperature_limit_hotspot: u16,
    pub cks_ldo_refsel: u8,
}

/// Fila de `ATOM_Tonga_MM_Dependency_Record` (relojes en 10 kHz).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MmLevel {
    pub vddc_index: u8,
    pub dclk: u32,
    pub vclk: u32,
    pub eclk: u32,
    pub aclk: u32,
    pub samclk: u32,
}

/// Lo que agrega `ATOM_Polaris_Fan_Table` (revisión >= 9) a [`FanTable`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FanExtra {
    pub output_sensitivity: u16,
    pub rpm_max: u16,
    pub gain_edge: u16,
    pub gain_hotspot: u16,
    pub zero_rpm: u8,
    pub stop_temperature: u8,
    pub start_temperature: u8,
}

/// Lo que usa amdgpu de `ATOM_Tonga_Thermal_Controller`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ThermalController {
    pub kind: u8,
    pub fan_parameters: u8,
}

impl ThermalController {
    /// `ATOM_TONGA_PP_FANPARAMETERS_NOFAN`.
    pub fn no_fan(&self) -> bool {
        self.fan_parameters & 0x80 != 0
    }
}

/// Subtabla `{ ucRevId, ucNumEntries, entries[] }` con registros de tamaño fijo.
#[derive(Clone, Copy)]
pub struct Records<'a, T> {
    rom: Rom<'a>,
    first: usize,
    pub revision: u8,
    count: u8,
    stride: usize,
    read: fn(Rom<'a>, usize, u8) -> Result<T, Error>,
}

impl<'a, T> Records<'a, T> {
    pub fn len(&self) -> usize {
        usize::from(self.count)
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn get(&self, index: usize) -> Result<T, Error> {
        if index >= self.len() {
            return Err(Error::OutOfBounds(index));
        }
        (self.read)(self.rom, self.first + index * self.stride, self.revision)
    }

    pub fn iter(self) -> impl Iterator<Item = Result<T, Error>> + 'a
    where
        T: 'a,
    {
        (0..self.len()).map(move |i| self.get(i))
    }
}

// Offsets dentro de ATOM_Tonga_POWERPLAYTABLE (empaquetada).
const TABLE_REVISION: usize = 4;
const GOLDEN_PP_ID: usize = 7;
const GOLDEN_REVISION: usize = 11;
const PLATFORM_CAPS: usize = 19;
const MAX_OD_ENGINE: usize = 23;
const MAX_OD_MEMORY: usize = 27;
const POWER_CONTROL_LIMIT: usize = 31;
const ULV_VOLTAGE_OFFSET: usize = 33;
const MCLK_DEP_OFFSET: usize = 43;
const SCLK_DEP_OFFSET: usize = 45;
const VDDC_LOOKUP_OFFSET: usize = 47;
const PCIE_TABLE_OFFSET: usize = 61;
const FAN_TABLE_OFFSET: usize = 37;
const THERMAL_CONTROLLER_OFFSET: usize = 39;
const POWERTUNE_TABLE_OFFSET: usize = 57;
const MM_DEP_OFFSET: usize = 51;
const GPIO_TABLE_OFFSET: usize = 63;
/// `usClockStretchAmount` en `ATOM_Tonga/Fiji/Polaris_PowerTune_Table`.
const POWERTUNE_CLOCK_STRETCH: usize = 0x19;

fn read_sclk(rom: Rom<'_>, at: usize, rev: u8) -> Result<SclkLevel, Error> {
    let cks = rom.u8(at + 10)?;
    Ok(SclkLevel {
        vddc_index: rom.u8(at)?,
        vddc_offset: rom.u16(at + 1)?,
        sclk: rom.u32(at + 3)?,
        edc_current: rom.u16(at + 7)?,
        reliability_temperature: rom.u8(at + 9)?,
        cks_voffset: cks & 0x7f,
        enabled: cks & 0x80 == 0,
        sclk_offset: if rev < 1 {
            None
        } else {
            Some(rom.u32(at + 11)?)
        },
    })
}

fn read_mm(rom: Rom<'_>, at: usize, _rev: u8) -> Result<MmLevel, Error> {
    Ok(MmLevel {
        vddc_index: rom.u8(at)?,
        dclk: rom.u32(at + 3)?,
        vclk: rom.u32(at + 7)?,
        eclk: rom.u32(at + 11)?,
        aclk: rom.u32(at + 15)?,
        samclk: rom.u32(at + 19)?,
    })
}

fn read_mclk(rom: Rom<'_>, at: usize, _rev: u8) -> Result<MclkLevel, Error> {
    Ok(MclkLevel {
        vddc_index: rom.u8(at)?,
        vddci: rom.u16(at + 1)?,
        vddgfx_offset: rom.u16(at + 3)?,
        mvdd: rom.u16(at + 5)?,
        mclk: rom.u32(at + 7)?,
    })
}

fn read_pcie(rom: Rom<'_>, at: usize, rev: u8) -> Result<PcieLevel, Error> {
    Ok(PcieLevel {
        gen_speed: rom.u8(at)?,
        lane_width: rom.u8(at + 1)?,
        pcie_sclk: if rev < 1 { 0 } else { rom.u32(at + 4)? },
    })
}

fn read_voltage(rom: Rom<'_>, at: usize, _rev: u8) -> Result<VoltageEntry, Error> {
    Ok(VoltageEntry {
        vdd: rom.u16(at)?,
        cac_low: rom.u16(at + 2)?,
        cac_mid: rom.u16(at + 4)?,
        cac_high: rom.u16(at + 6)?,
    })
}

impl<'a> PowerPlay<'a> {
    pub fn new(bios: &AtomBios<'a>) -> Result<Self, Error> {
        let rom = bios.rom();
        let base = bios.data_table(DataTable::PowerPlayInfo)?;
        let header = TableHeader::read(rom, base)?;
        if header.format_rev != 7 {
            return Err(Error::UnsupportedRevision(
                DataTable::PowerPlayInfo,
                header.format_rev,
                header.content_rev,
            ));
        }
        Ok(Self {
            rom,
            base,
            header,
            table_revision: rom.u8(base + TABLE_REVISION)?,
            golden_pp_id: rom.u32(base + GOLDEN_PP_ID)?,
            golden_revision: rom.u32(base + GOLDEN_REVISION)?,
            platform_caps: rom.u32(base + PLATFORM_CAPS)?,
            max_od_engine_clock: rom.u32(base + MAX_OD_ENGINE)?,
            max_od_memory_clock: rom.u32(base + MAX_OD_MEMORY)?,
            power_control_limit: rom.u16(base + POWER_CONTROL_LIMIT)?,
            ulv_voltage_offset: rom.u16(base + ULV_VOLTAGE_OFFSET)?,
        })
    }

    /// Bytes de la tabla completa, tal como Linux los expone en `pp_table`.
    pub fn raw(&self) -> Result<&'a [u8], Error> {
        self.rom.bytes(self.base, usize::from(self.header.size))
    }

    fn records<T>(
        &self,
        pointer: usize,
        stride: impl Fn(u8) -> usize,
        read: fn(Rom<'a>, usize, u8) -> Result<T, Error>,
    ) -> Result<Records<'a, T>, Error> {
        let at = self.base + usize::from(self.rom.u16(self.base + pointer)?);
        let revision = self.rom.u8(at)?;
        let count = self.rom.u8(at + 1)?;
        let stride = stride(revision);
        // Comprueba de una vez que toda la subtabla cabe en la ROM.
        self.rom.bytes(at + 2, usize::from(count) * stride)?;
        Ok(Records {
            rom: self.rom,
            first: at + 2,
            revision,
            count,
            stride,
            read,
        })
    }

    /// Niveles DPM de núcleo (`usSclkDependencyTableOffset`).
    pub fn sclk_levels(&self) -> Result<Records<'a, SclkLevel>, Error> {
        self.records(
            SCLK_DEP_OFFSET,
            |rev| if rev < 1 { 11 } else { 15 },
            read_sclk,
        )
    }

    /// Niveles DPM de memoria (`usMclkDependencyTableOffset`).
    pub fn mclk_levels(&self) -> Result<Records<'a, MclkLevel>, Error> {
        self.records(MCLK_DEP_OFFSET, |_| 13, read_mclk)
    }

    /// Voltajes VDDC a los que apuntan `vddc_index` (`usVddcLookupTableOffset`).
    pub fn vddc_lookup(&self) -> Result<Records<'a, VoltageEntry>, Error> {
        self.records(VDDC_LOOKUP_OFFSET, |_| 8, read_voltage)
    }

    /// Niveles de enlace PCIe (`usPCIETableOffset`). `None` si la ROM no la trae: amdgpu
    /// usa entonces una tabla fija.
    pub fn pcie_table(&self) -> Result<Option<Records<'a, PcieLevel>>, Error> {
        if self.rom.u16(self.base + PCIE_TABLE_OFFSET)? == 0 {
            return Ok(None);
        }
        self.records(
            PCIE_TABLE_OFFSET,
            |rev| if rev < 1 { 4 } else { 8 },
            read_pcie,
        )
        .map(Some)
    }

    fn subtable(&self, pointer: usize) -> Result<Option<usize>, Error> {
        match self.rom.u16(self.base + pointer)? {
            0 => Ok(None),
            off => Ok(Some(self.base + usize::from(off))),
        }
    }

    /// `usFanTableOffset`. `None` si no hay: amdgpu deja el ventilador al hardware.
    pub fn fan_table(&self) -> Result<Option<FanTable>, Error> {
        let Some(at) = self.subtable(FAN_TABLE_OFFSET)? else {
            return Ok(None);
        };
        let r = self.rom;
        Ok(Some(FanTable {
            revision: r.u8(at)?,
            t_hyst: r.u8(at + 1)?,
            t_min: r.u16(at + 2)?,
            t_med: r.u16(at + 4)?,
            t_high: r.u16(at + 6)?,
            pwm_min: r.u16(at + 8)?,
            pwm_med: r.u16(at + 10)?,
            pwm_high: r.u16(at + 12)?,
            t_max: r.u16(at + 14)?,
            control_mode: r.u8(at + 16)?,
            pwm_max: r.u16(at + 17)?,
            min_fan_sclk_acoustic_limit: r.u32(at + 23)?,
            target_temperature: r.u8(at + 27)?,
            minimum_pwm_limit: r.u8(at + 28)?,
        }))
    }

    /// `usThermalControllerOffset`.
    pub fn thermal_controller(&self) -> Result<Option<ThermalController>, Error> {
        let Some(at) = self.subtable(THERMAL_CONTROLLER_OFFSET)? else {
            return Ok(None);
        };
        Ok(Some(ThermalController {
            kind: self.rom.u8(at + 1)?,
            fan_parameters: self.rom.u8(at + 4)?,
        }))
    }

    /// `ATOM_Polaris_PowerTune_Table`. `None` sin tabla; las revisiones viejas (Tonga,
    /// Fiji) tienen otro formato y dan error.
    pub fn power_tune(&self) -> Result<Option<PowerTune>, Error> {
        let Some(at) = self.subtable(POWERTUNE_TABLE_OFFSET)? else {
            return Ok(None);
        };
        let r = self.rom;
        let revision = r.u8(at)?;
        if revision < 4 {
            return Err(Error::UnsupportedRevision(
                DataTable::PowerPlayInfo,
                revision,
                0,
            ));
        }
        Ok(Some(PowerTune {
            revision,
            tdp: r.u16(at + 1)?,
            tdc: r.u16(at + 5)?,
            low_cac_leakage: r.u16(at + 11)?,
            high_cac_leakage: r.u16(at + 13)?,
            maximum_power_delivery_limit: r.u16(at + 15)?,
            tj_max: r.u16(at + 17)?,
            data_set_id: r.u16(at + 19)?,
            software_shutdown_temp: r.u16(at + 23)?,
            clock_stretch_amount: r.u16(at + 25)?,
            temperature_limit_hotspot: r.u16(at + 27)?,
            cks_ldo_refsel: r.u8(at + 48)?,
        }))
    }

    /// `usMMDependencyTableOffset` (UVD/VCE/SAMU). `None` si no hay.
    pub fn mm_levels(&self) -> Result<Option<Records<'a, MmLevel>>, Error> {
        if self.subtable(MM_DEP_OFFSET)?.is_none() {
            return Ok(None);
        }
        self.records(MM_DEP_OFFSET, |_| 23, read_mm).map(Some)
    }

    /// `ucVRHotTriggeredSclkDpmIndex` de `ATOM_Tonga_GPIO_Table`.
    pub fn vrhot_sclk_level(&self) -> Result<Option<u8>, Error> {
        match self.subtable(GPIO_TABLE_OFFSET)? {
            Some(at) => Ok(Some(self.rom.u8(at + 1)?)),
            None => Ok(None),
        }
    }

    /// Campos de `ATOM_Polaris_Fan_Table` (revisión >= 9). `None` sin tabla o si es
    /// de otra revisión.
    pub fn fan_extra(&self) -> Result<Option<FanExtra>, Error> {
        let Some(at) = self.subtable(FAN_TABLE_OFFSET)? else {
            return Ok(None);
        };
        let r = self.rom;
        if r.u8(at)? < 9 {
            return Ok(None);
        }
        Ok(Some(FanExtra {
            output_sensitivity: r.u16(at + 19)?,
            rpm_max: r.u16(at + 21)?,
            gain_edge: r.u16(at + 29)?,
            gain_hotspot: r.u16(at + 31)?,
            zero_rpm: r.u8(at + 43)?,
            stop_temperature: r.u8(at + 44)?,
            start_temperature: r.u8(at + 45)?,
        }))
    }

    /// `usClockStretchAmount` de la tabla PowerTune (0 si no hay tabla).
    pub fn clock_stretch_amount(&self) -> Result<u16, Error> {
        match self.subtable(POWERTUNE_TABLE_OFFSET)? {
            Some(at) => self.rom.u16(at + POWERTUNE_CLOCK_STRETCH),
            None => Ok(0),
        }
    }
}
