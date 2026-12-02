// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
//! Tabla `VRAM_Info` 2.2 (`ATOM_VRAM_INFO_HEADER_V2_2` con módulos `ATOM_VRAM_MODULE_V8`).
//!
//! La ROM trae un módulo por cada memoria que el fabricante pudo montar. Cuál está
//! en la tarjeta no sale de la ROM: el driver lo lee de un strap del hardware
//! (`MC_SEQ_MISC0`), cosa que corresponde a la fase 3.

use crate::{AtomBios, DataTable, Error, Rom, TableHeader};

/// Tipo de memoria según el nibble alto (`MC_MISC0__MEMORY_TYPE__*` de Linux).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryType {
    Gddr1,
    Ddr2,
    Gddr3,
    Gddr4,
    Gddr5,
    Hbm,
    Ddr3,
    Other(u8),
}

impl MemoryType {
    fn from_byte(b: u8) -> Self {
        match b >> 4 {
            0x1 => Self::Gddr1,
            0x2 => Self::Ddr2,
            0x3 => Self::Gddr3,
            0x4 => Self::Gddr4,
            0x5 => Self::Gddr5,
            0x6 => Self::Hbm,
            0xb => Self::Ddr3,
            _ => Self::Other(b),
        }
    }
}

/// Fabricante según `ucMemoryVenderID[3:0]` (constantes `SAMSUNG`.. de atombios.h).
pub fn vendor_name(id: u8) -> &'static str {
    match id & 0xf {
        0x1 => "Samsung",
        0x2 => "Infineon/Qimonda",
        0x3 => "Elpida",
        0x4 => "Etron",
        0x5 => "Nanya",
        0x6 => "Hynix",
        0x7 => "Mosel/ProMOS",
        0x8 => "Winbond",
        0x9 => "ESMT",
        0xf => "Micron",
        _ => "desconocido",
    }
}

/// Un `ATOM_VRAM_MODULE_V8`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VramModule<'a> {
    pub ext_memory_id: u8,
    pub memory_type: MemoryType,
    /// Valor crudo de `ucChannelNum`. En la Nitro+ vale 3 y `channel_width` 5:
    /// coincide con log2(8 canales) y log2(32 bits) = bus de 256 bits, pero
    /// atombios.h no documenta esa codificación; sin confirmar.
    pub channel_num: u8,
    /// Valor crudo de `ucChannelWidth` (ver `channel_num`).
    pub channel_width: u8,
    pub density: u8,
    /// `ucMcTunningSetId`: distingue módulos que comparten `ucExtMemoryID`.
    pub mc_tuning_set_id: u8,
    /// Tamaño total en MB.
    pub memory_size_mb: u16,
    /// `[7:4]` revisión, `[3:0]` fabricante (ver [`vendor_name`]).
    pub vendor_id: u8,
    pub mc_ram_cfg: u16,
    pub part_number: &'a str,
}

/// Cabecera de VRAM_Info 2.2 y sus módulos.
#[derive(Clone, Copy)]
pub struct VramInfo<'a> {
    rom: Rom<'a>,
    base: usize,
    pub header: TableHeader,
    pub module_count: u8,
    pub module_version: u8,
    pub mem_clk_patch_version: u8,
}

const NUM_MODULES: usize = 16;
const MODULE_VER: usize = 18;
const CLK_PATCH_VER: usize = 17;
const FIRST_MODULE: usize = 20;
/// Offset de `strMemPNString`. La ROM recorta cada módulo justo tras el NUL del
/// número de parte, así que `usModuleSize` va de 45 (cadena vacía) a 64.
const PART_NUMBER: usize = 44;
const MODULE_V8_MIN: usize = PART_NUMBER + 1;

impl<'a> VramInfo<'a> {
    pub fn new(bios: &AtomBios<'a>) -> Result<Self, Error> {
        let rom = bios.rom();
        let base = bios.data_table(DataTable::VramInfo)?;
        let header = TableHeader::read(rom, base)?;
        let module_version = rom.u8(base + MODULE_VER)?;
        if (header.format_rev, header.content_rev, module_version) != (2, 2, 8) {
            return Err(Error::UnsupportedRevision(
                DataTable::VramInfo,
                header.format_rev,
                header.content_rev,
            ));
        }
        Ok(Self {
            rom,
            base,
            header,
            module_count: rom.u8(base + NUM_MODULES)?,
            module_version,
            mem_clk_patch_version: rom.u8(base + CLK_PATCH_VER)?,
        })
    }

    /// Recorre los módulos usando `usModuleSize` de cada uno, como Linux.
    pub fn modules(&self) -> impl Iterator<Item = Result<VramModule<'a>, Error>> + 'a {
        let rom = self.rom;
        let end = self.base + usize::from(self.header.size);
        let mut at = self.base + FIRST_MODULE;
        let mut left = self.module_count;
        core::iter::from_fn(move || {
            if left == 0 {
                return None;
            }
            left -= 1;
            let module = read_module(rom, at, end);
            match rom.u16(at + 4) {
                Ok(size) if usize::from(size) >= MODULE_V8_MIN => at += usize::from(size),
                Ok(_) => left = 0, // tamaño imposible: se corta después de informar este módulo
                Err(_) => left = 0,
            }
            Some(module)
        })
    }
}

fn read_module(rom: Rom<'_>, at: usize, end: usize) -> Result<VramModule<'_>, Error> {
    let size = usize::from(rom.u16(at + 4)?);
    if size < MODULE_V8_MIN || at + size > end {
        return Err(Error::OutOfBounds(at + size));
    }
    Ok(VramModule {
        mc_ram_cfg: rom.u16(at + 6)?,
        ext_memory_id: rom.u8(at + 10)?,
        memory_type: MemoryType::from_byte(rom.u8(at + 11)?),
        channel_num: rom.u8(at + 12)?,
        channel_width: rom.u8(at + 13)?,
        density: rom.u8(at + 14)?,
        memory_size_mb: rom.u16(at + 20)?,
        mc_tuning_set_id: rom.u8(at + 22)?,
        vendor_id: rom.u8(at + 28)?,
        part_number: rom.cstr(at + PART_NUMBER, size - PART_NUMBER)?,
    })
}
