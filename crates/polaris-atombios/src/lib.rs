// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Lector de AtomBIOS para Polaris: solo lee una copia de la ROM en memoria.
//!
//! Las estructuras siguen `drivers/gpu/drm/amd/include/atombios.h` de Linux (MIT).
//! Todo acceso a la ROM pasa por [`Rom`], que comprueba límites: una ROM corrupta
//! da un [`Error`], nunca un panic ni una lectura fuera del búfer.
#![no_std]

pub mod atom;
pub mod object;
pub mod powerplay;
pub mod smu74;
pub mod vram;

/// Error de lectura de la ROM.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Lectura fuera de la ROM (offset pedido).
    OutOfBounds(usize),
    /// Falta la firma `55 AA` de option ROM.
    NoOptionRom,
    /// La cabecera AtomBIOS no dice "ATOM".
    NoAtomSignature,
    /// La tabla pedida no existe en esta ROM (offset 0 en la lista maestra).
    MissingTable(DataTable),
    /// La tabla existe pero su revisión no está soportada (formato, contenido).
    UnsupportedRevision(DataTable, u8, u8),
}

/// Vista con límites sobre la ROM. Little-endian, como el hardware.
#[derive(Clone, Copy)]
pub struct Rom<'a>(&'a [u8]);

impl<'a> Rom<'a> {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn u8(&self, off: usize) -> Result<u8, Error> {
        self.0.get(off).copied().ok_or(Error::OutOfBounds(off))
    }

    pub fn u16(&self, off: usize) -> Result<u16, Error> {
        Ok(u16::from_le_bytes([self.u8(off)?, self.u8(off + 1)?]))
    }

    pub fn u32(&self, off: usize) -> Result<u32, Error> {
        Ok(u32::from(self.u16(off)?) | (u32::from(self.u16(off + 2)?) << 16))
    }

    pub fn bytes(&self, off: usize, len: usize) -> Result<&'a [u8], Error> {
        let end = off.checked_add(len).ok_or(Error::OutOfBounds(off))?;
        self.0.get(off..end).ok_or(Error::OutOfBounds(end))
    }

    /// Cadena ASCII terminada en NUL a partir de `off` (máximo `max` bytes).
    pub fn cstr(&self, off: usize, max: usize) -> Result<&'a str, Error> {
        let tail = self.0.get(off..).ok_or(Error::OutOfBounds(off))?;
        let tail = &tail[..tail.len().min(max)];
        let len = tail.iter().position(|&b| b == 0).unwrap_or(tail.len());
        core::str::from_utf8(&tail[..len]).map_err(|_| Error::OutOfBounds(off))
    }
}

/// `ATOM_COMMON_TABLE_HEADER`: tamaño y revisión de cada tabla.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TableHeader {
    pub size: u16,
    pub format_rev: u8,
    pub content_rev: u8,
}

impl TableHeader {
    pub fn read(rom: Rom<'_>, off: usize) -> Result<Self, Error> {
        Ok(Self {
            size: rom.u16(off)?,
            format_rev: rom.u8(off + 2)?,
            content_rev: rom.u8(off + 3)?,
        })
    }
}

/// Entradas de `ATOM_MASTER_LIST_OF_DATA_TABLES`, en su orden fijo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum DataTable {
    UtilityPipeLine,
    MultimediaCapabilityInfo,
    MultimediaConfigInfo,
    StandardVesaTiming,
    FirmwareInfo,
    PaletteData,
    LcdInfo,
    DigTransmitterInfo,
    SmuInfo,
    SupportedDevicesInfo,
    GpioI2cInfo,
    VramUsageByFirmware,
    GpioPinLut,
    VesaToInternalModeLut,
    GfxInfo,
    PowerPlayInfo,
    GpuVirtualizationInfo,
    SaveRestoreInfo,
    PpllSsInfo,
    OemInfo,
    XtmdsInfo,
    MclkSsInfo,
    ObjectHeader,
    IndirectIoAccess,
    McInitParameter,
    AsicVddcInfo,
    AsicInternalSsInfo,
    TvVideoMode,
    VramInfo,
    MemoryTrainingInfo,
    IntegratedSystemInfo,
    AsicProfilingInfo,
    VoltageObjectInfo,
    PowerSourceInfo,
    ServiceInfo,
}

const OFFSET_TO_POINTER_TO_ATOM_ROM_HEADER: usize = 0x48;

/// Una VBIOS AtomBIOS ya validada.
#[derive(Clone, Copy)]
pub struct AtomBios<'a> {
    rom: Rom<'a>,
    header: usize,
    master_data: usize,
}

impl<'a> AtomBios<'a> {
    pub fn new(image: &'a [u8]) -> Result<Self, Error> {
        let rom = Rom(image);
        if rom.bytes(0, 2)? != [0x55, 0xaa] {
            return Err(Error::NoOptionRom);
        }
        let header = usize::from(rom.u16(OFFSET_TO_POINTER_TO_ATOM_ROM_HEADER)?);
        if rom.bytes(header + 4, 4)? != b"ATOM" {
            return Err(Error::NoAtomSignature);
        }
        // usMasterDataTableOffset: cabecera común (4) + firma (4) + 12 USHORT.
        let master_data = usize::from(rom.u16(header + 4 + 4 + 2 * 12)?);
        Ok(Self {
            rom,
            header,
            master_data,
        })
    }

    pub fn rom(&self) -> Rom<'a> {
        self.rom
    }

    /// `usSubsystemVendorID` y `usSubsystemID` (p. ej. Sapphire `1da2`).
    pub fn subsystem(&self) -> Result<(u16, u16), Error> {
        Ok((
            self.rom.u16(self.header + 8 + 2 * 8)?,
            self.rom.u16(self.header + 8 + 2 * 9)?,
        ))
    }

    /// Offset en la ROM de una tabla de datos, o `MissingTable` si vale 0.
    pub fn data_table(&self, table: DataTable) -> Result<usize, Error> {
        let off = usize::from(self.rom.u16(self.master_data + 4 + 2 * table as usize)?);
        if off == 0 {
            Err(Error::MissingTable(table))
        } else {
            Ok(off)
        }
    }

    /// Cabecera común de una tabla de datos.
    pub fn table_header(&self, table: DataTable) -> Result<TableHeader, Error> {
        TableHeader::read(self.rom, self.data_table(table)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ROM mínima: cabecera en 0x100, lista maestra en 0x180, PowerPlay en 0x1c0.
    fn tiny_rom() -> [u8; 0x200] {
        let mut rom = [0u8; 0x200];
        rom[0..2].copy_from_slice(&[0x55, 0xaa]);
        rom[0x48..0x4a].copy_from_slice(&0x100u16.to_le_bytes());
        rom[0x104..0x108].copy_from_slice(b"ATOM");
        rom[0x118..0x11a].copy_from_slice(&0x1da2u16.to_le_bytes());
        rom[0x11a..0x11c].copy_from_slice(&0xe366u16.to_le_bytes());
        rom[0x120..0x122].copy_from_slice(&0x180u16.to_le_bytes());
        let pp = 0x180 + 4 + 2 * DataTable::PowerPlayInfo as usize;
        rom[pp..pp + 2].copy_from_slice(&0x1c0u16.to_le_bytes());
        rom[0x1c0..0x1c4].copy_from_slice(&[0x40, 0x00, 7, 1]);
        rom
    }

    #[test]
    fn reads_header_and_tables() {
        let rom = tiny_rom();
        let bios = AtomBios::new(&rom).unwrap();
        assert_eq!(bios.subsystem(), Ok((0x1da2, 0xe366)));
        assert_eq!(bios.data_table(DataTable::PowerPlayInfo), Ok(0x1c0));
        let h = bios.table_header(DataTable::PowerPlayInfo).unwrap();
        assert_eq!((h.size, h.format_rev, h.content_rev), (0x40, 7, 1));
        assert_eq!(
            bios.data_table(DataTable::VramInfo),
            Err(Error::MissingTable(DataTable::VramInfo))
        );
    }

    #[test]
    fn rejects_bad_images() {
        assert!(matches!(AtomBios::new(&[]), Err(Error::OutOfBounds(_))));
        let mut rom = tiny_rom();
        rom[0x104] = b'X';
        assert_eq!(AtomBios::new(&rom).err(), Some(Error::NoAtomSignature));
        rom[0] = 0;
        assert_eq!(AtomBios::new(&rom).err(), Some(Error::NoOptionRom));
        // Puntero de cabecera fuera de la ROM: error, no panic.
        let mut rom = tiny_rom();
        rom[0x48..0x4a].copy_from_slice(&0xfff0u16.to_le_bytes());
        assert!(matches!(AtomBios::new(&rom), Err(Error::OutOfBounds(_))));
    }
}
