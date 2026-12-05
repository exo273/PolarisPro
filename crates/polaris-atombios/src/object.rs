// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Tabla `Object_Header` 1.3 (`ATOM_OBJECT_HEADER_V3`): rutas de pantalla.
//!
//! Cada ruta (`ATOM_DISPLAY_OBJECT_PATH`) une un conector con la cadena de
//! encoders que lo alimenta, igual que la recorre amdgpu para crear conectores.
//! Los IDs siguen `ObjectID.h` de Linux (MIT).

use crate::{AtomBios, DataTable, Error, Rom, TableHeader};

/// ID de objeto gráfico: `[14:12]` tipo, `[10:8]` enumeración, `[7:0]` ID.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObjectId(pub u16);

impl ObjectId {
    /// `GRAPH_OBJECT_TYPE_*`: 1 GPU, 2 encoder, 3 conector, 4 router.
    pub const fn kind(self) -> u8 {
        ((self.0 & 0x7000) >> 12) as u8
    }

    /// Número de instancia (`ENUM_ID_*`), empieza en 1.
    pub const fn instance(self) -> u8 {
        ((self.0 & 0x0700) >> 8) as u8
    }

    pub const fn id(self) -> u8 {
        (self.0 & 0x00ff) as u8
    }
}

pub const GRAPH_OBJECT_TYPE_GPU: u8 = 1;
pub const GRAPH_OBJECT_TYPE_ENCODER: u8 = 2;
pub const GRAPH_OBJECT_TYPE_CONNECTOR: u8 = 3;

/// Nombre de `CONNECTOR_OBJECT_ID_*`.
pub fn connector_name(id: u8) -> &'static str {
    match id {
        0x01 => "DVI-I single link",
        0x02 => "DVI-I dual link",
        0x03 => "DVI-D single link",
        0x04 => "DVI-D dual link",
        0x05 => "VGA",
        0x0c => "HDMI tipo A",
        0x0d => "HDMI tipo B",
        0x0e => "LVDS",
        0x13 => "DisplayPort",
        0x14 => "eDP",
        0x17 => "USB-C",
        _ => "otro",
    }
}

/// Nombre de los `ENCODER_OBJECT_ID_*` que usan las Polaris.
pub fn encoder_name(id: u8) -> &'static str {
    match id {
        0x1e => "UNIPHY",
        0x20 => "UNIPHY1",
        0x21 => "UNIPHY2",
        0x25 => "UNIPHY3",
        0x04 => "DAC1",
        0x15 => "KLDSCP_DAC1",
        _ => "otro",
    }
}

/// Una ruta de pantalla.
#[derive(Clone, Copy)]
pub struct DisplayPath<'a> {
    rom: Rom<'a>,
    at: usize,
    /// `ATOM_DEVICE_*_SUPPORT`: un bit por dispositivo lógico (DFP1, CRT1, ...).
    pub device_tag: u16,
    pub connector: ObjectId,
    pub gpu: ObjectId,
    /// Número de objetos en `usGraphicObjIds` (encoders y routers, GPU → conector).
    pub graphic_count: usize,
}

impl DisplayPath<'_> {
    pub fn graphic(&self, index: usize) -> Result<ObjectId, Error> {
        if index >= self.graphic_count {
            return Err(Error::OutOfBounds(index));
        }
        Ok(ObjectId(self.rom.u16(self.at + 8 + 2 * index)?))
    }
}

/// `ATOM_OBJECT_HEADER_V3` y su tabla de rutas.
#[derive(Clone, Copy)]
pub struct ObjectTable<'a> {
    rom: Rom<'a>,
    paths: usize,
    pub header: TableHeader,
    pub device_support: u16,
    pub path_count: u8,
}

const DEVICE_SUPPORT: usize = 4;
const DISPLAY_PATH_OFFSET: usize = 14;
/// `usDeviceTag`, `usSize`, `usConnObjectId`, `usGPUObjectId`.
const PATH_FIXED: usize = 8;

impl<'a> ObjectTable<'a> {
    pub fn new(bios: &AtomBios<'a>) -> Result<Self, Error> {
        let rom = bios.rom();
        let base = bios.data_table(DataTable::ObjectHeader)?;
        let header = TableHeader::read(rom, base)?;
        if (header.format_rev, header.content_rev) != (1, 3) {
            return Err(Error::UnsupportedRevision(
                DataTable::ObjectHeader,
                header.format_rev,
                header.content_rev,
            ));
        }
        let paths = base + usize::from(rom.u16(base + DISPLAY_PATH_OFFSET)?);
        Ok(Self {
            rom,
            paths,
            header,
            device_support: rom.u16(base + DEVICE_SUPPORT)?,
            path_count: rom.u8(paths)?,
        })
    }

    /// Recorre `asDispPath[]` por `usSize`, como `amdgpu_atombios_get_connector_info_from_object_table`.
    pub fn paths(&self) -> impl Iterator<Item = Result<DisplayPath<'a>, Error>> + 'a {
        let rom = self.rom;
        let mut at = self.paths + 4;
        let mut left = self.path_count;
        core::iter::from_fn(move || {
            if left == 0 {
                return None;
            }
            left -= 1;
            let path = (|| {
                let size = usize::from(rom.u16(at + 2)?);
                if size < PATH_FIXED || size % 2 != 0 {
                    return Err(Error::OutOfBounds(at));
                }
                rom.bytes(at, size)?;
                let path = DisplayPath {
                    rom,
                    at,
                    device_tag: rom.u16(at)?,
                    connector: ObjectId(rom.u16(at + 4)?),
                    gpu: ObjectId(rom.u16(at + 6)?),
                    graphic_count: (size - PATH_FIXED) / 2,
                };
                at += size;
                Ok(path)
            })();
            if path.is_err() {
                left = 0;
            }
            Some(path)
        })
    }
}
