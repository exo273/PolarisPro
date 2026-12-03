// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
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
}
