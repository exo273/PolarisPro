// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Firmware de las Polaris (fase 3.5): qué archivos de linux-firmware carga amdgpu para
//! cada tarjeta y lectura de sus cabeceras.
//!
//! - [`chip`] y [`plan`] siguen `amdgpu_drv.c`, `amdgpu_cgs.c`, `gfx_v8_0.c`,
//!   `sdma_v3_0.c` y `gmc_v8_0.c` de Linux: el nombre depende del chip y de la revisión
//!   (las "kicker" usan otro firmware del SMC o del MC).
//! - [`Firmware::parse`] lee las cabeceras de `amdgpu_ucode.h` y comprueba lo mismo que
//!   amdgpu (`amdgpu_ucode_validate`: tamaño del archivo) y además que cada parte quede
//!   dentro del archivo.
//!
//! Solo se leen las cabeceras documentadas que usa el driver. La licencia del firmware
//! (LICENSE.amdgpu) prohíbe desensamblarlo; aquí no se mira su contenido.
#![no_std]

/// Familias de Polaris que maneja amdgpu con `gfx_v8_0`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Chip {
    Polaris10,
    Polaris11,
    Polaris12,
    VegaM,
}

impl Chip {
    pub const fn name(self) -> &'static str {
        match self {
            Chip::Polaris10 => "polaris10",
            Chip::Polaris11 => "polaris11",
            Chip::Polaris12 => "polaris12",
            Chip::VegaM => "vegam",
        }
    }
}

/// Chip a partir del ID PCI, con las excepciones de `asic_type_quirks` (67FF con
/// ciertas revisiones es Polaris10, no Polaris11).
pub fn chip(device: u16, revision: u8) -> Option<Chip> {
    Some(match device {
        0x67ff if matches!(revision, 0xe3 | 0xe7 | 0xf3 | 0xf7) => Chip::Polaris10,
        0x67c0 | 0x67c1 | 0x67c2 | 0x67c4 | 0x67c7 | 0x67c8 | 0x67c9 | 0x67ca | 0x67cc | 0x67cf
        | 0x67d0 | 0x67d4 | 0x67df | 0x6fdf => Chip::Polaris10,
        0x67e0 | 0x67e1 | 0x67e3 | 0x67e7 | 0x67e8 | 0x67e9 | 0x67eb | 0x67ef | 0x67ff => {
            Chip::Polaris11
        }
        0x6980 | 0x6981 | 0x6985 | 0x6986 | 0x6987 | 0x698f | 0x6995 | 0x6997 | 0x699f => {
            Chip::Polaris12
        }
        0x694c | 0x694e | 0x694f => Chip::VegaM,
        _ => return None,
    })
}

// Revisiones "kicker" (amdgpu.h, ASICID_IS_*).
fn is_p20(d: u16, r: u8) -> bool {
    (d == 0x67df && matches!(r, 0xe3 | 0xe4 | 0xe5 | 0xe7 | 0xef))
        || (d == 0x6fdf && matches!(r, 0xe7 | 0xef | 0xff))
}
fn is_p30(d: u16, r: u8) -> bool {
    d == 0x67df && matches!(r, 0xe1 | 0xf7)
}
fn is_p21(d: u16, r: u8) -> bool {
    (d == 0x67ef && matches!(r, 0xe0 | 0xe5)) || (d == 0x67ff && matches!(r, 0xcf | 0xef | 0xff))
}
fn is_p31(d: u16, r: u8) -> bool {
    d == 0x67ef && r == 0xe2
}
fn is_p23(d: u16, r: u8) -> bool {
    (d == 0x6987 && matches!(r, 0xc0 | 0xc1 | 0xc3 | 0xc7))
        || (d == 0x6981 && matches!(r, 0x00 | 0x01 | 0x10))
}

/// Tipo de cabecera de cada firmware.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// pfp, me, ce, mec, mec2: `gfx_firmware_header_v1_0`.
    Gfx,
    /// `rlc_firmware_header_v2_0`.
    Rlc,
    /// `sdma_firmware_header_v1_0`.
    Sdma,
    /// `smc_firmware_header_v1_0`.
    Smc,
    /// `mc_firmware_header_v1_0`.
    Mc,
}

/// Un firmware a cargar. El archivo es `amdgpu/<chip>_<sufijo>`; se prueba cada sufijo
/// en orden y se usa el primero que exista (amdgpu pide `pfp_2.bin` y si no `pfp.bin`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Request {
    pub role: &'static str,
    pub kind: Kind,
    pub chip: &'static str,
    pub suffixes: &'static [&'static str],
}

/// Polaris12 sin kicker: el MC es `polaris12_32_mc.bin` si
/// `MC_SEQ_IO_DEBUG_DATA[ixMC_IO_DEBUG_UP_159] == 0x05b4dc40` (32 bits), si no `polaris12_mc.bin`.
pub const POLARIS12_32BIT_MC_MAGIC: u32 = 0x05b4_dc40;

/// Firmware que carga amdgpu para esta tarjeta, en el orden de inicio del driver. Para
/// Polaris12 sin kicker el MC depende de un registro: se devuelven los dos candidatos.
pub fn plan(device: u16, revision: u8) -> Option<[Option<Request>; 10]> {
    let chip = chip(device, revision)?;
    let c = chip.name();
    let gfx = |role, s| {
        Some(Request {
            role,
            kind: Kind::Gfx,
            chip: c,
            suffixes: s,
        })
    };
    let smc: &'static [&'static str] = match chip {
        Chip::Polaris10 if is_p20(device, revision) => &["k_smc.bin"],
        Chip::Polaris10 if is_p30(device, revision) => &["k2_smc.bin"],
        Chip::Polaris11 if is_p21(device, revision) => &["k_smc.bin"],
        Chip::Polaris11 if is_p31(device, revision) => &["k2_smc.bin"],
        Chip::Polaris12 if is_p23(device, revision) => &["k_smc.bin"],
        _ => &["smc.bin"],
    };
    let mc: Option<&'static [&'static str]> = match chip {
        Chip::Polaris10 if is_p30(device, revision) => Some(&["k_mc.bin"]),
        Chip::Polaris11 if is_p21(device, revision) || is_p31(device, revision) => {
            Some(&["k_mc.bin"])
        }
        Chip::Polaris12 if is_p23(device, revision) => Some(&["k_mc.bin"]),
        Chip::Polaris12 => Some(&["32_mc.bin", "mc.bin"]),
        Chip::VegaM => None,
        _ => Some(&["mc.bin"]),
    };
    // VegaM no tiene variantes _2 de gfx (gfx_v8_0 solo las pide para Polaris10-12).
    let two = chip != Chip::VegaM;
    Some([
        gfx(
            "pfp",
            if two {
                &["pfp_2.bin", "pfp.bin"]
            } else {
                &["pfp.bin"]
            },
        ),
        gfx(
            "me",
            if two {
                &["me_2.bin", "me.bin"]
            } else {
                &["me.bin"]
            },
        ),
        gfx(
            "ce",
            if two {
                &["ce_2.bin", "ce.bin"]
            } else {
                &["ce.bin"]
            },
        ),
        Some(Request {
            role: "rlc",
            kind: Kind::Rlc,
            chip: c,
            suffixes: &["rlc.bin"],
        }),
        gfx(
            "mec",
            if two {
                &["mec_2.bin", "mec.bin"]
            } else {
                &["mec.bin"]
            },
        ),
        gfx(
            "mec2",
            if two {
                &["mec2_2.bin", "mec2.bin"]
            } else {
                &["mec2.bin"]
            },
        ),
        Some(Request {
            role: "sdma0",
            kind: Kind::Sdma,
            chip: c,
            suffixes: &["sdma.bin"],
        }),
        Some(Request {
            role: "sdma1",
            kind: Kind::Sdma,
            chip: c,
            suffixes: &["sdma1.bin"],
        }),
        Some(Request {
            role: "smc",
            kind: Kind::Smc,
            chip: c,
            suffixes: smc,
        }),
        mc.map(|s| Request {
            role: "mc",
            kind: Kind::Mc,
            chip: c,
            suffixes: s,
        }),
    ])
}

/// `common_firmware_header`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Common {
    pub size_bytes: u32,
    pub header_size_bytes: u32,
    pub header_version: (u16, u16),
    pub ip_version: (u16, u16),
    pub ucode_version: u32,
    pub ucode_size_bytes: u32,
    pub ucode_array_offset_bytes: u32,
    pub crc32: u32,
}

/// Campos propios de cada tipo de cabecera.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Extra {
    /// `jt_offset` y `jt_size` en dwords, desde el comienzo del ucode.
    Gfx {
        feature_version: u32,
        jt_offset: u32,
        jt_size: u32,
    },
    Rlc {
        feature_version: u32,
        jt_offset: u32,
        jt_size: u32,
        save_and_restore_offset: u32,
        clear_state_descriptor_offset: u32,
        avail_scratch_ram_locations: u32,
        reg_restore_list_size: u32,
        reg_list_format_start: u32,
        reg_list_format_separate_start: u32,
        starting_offsets_start: u32,
        /// (tamaño, offset) en bytes de las cuatro listas de registros.
        reg_list_format: (u32, u32),
        reg_list: (u32, u32),
        reg_list_format_separate: (u32, u32),
        reg_list_separate: (u32, u32),
    },
    Sdma {
        feature_version: u32,
        change_version: u32,
        jt_offset: u32,
        jt_size: u32,
    },
    Smc {
        ucode_start_addr: u32,
    },
    /// Pares (índice, dato) de `MC_SEQ_IO_DEBUG`: tamaño y offset en bytes.
    Mc {
        io_debug_size_bytes: u32,
        io_debug_array_offset_bytes: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FwError {
    /// El archivo es más corto que la cabecera.
    Truncated,
    /// `size_bytes` no es el tamaño del archivo (amdgpu lo rechaza igual).
    SizeMismatch { header: u32, file: usize },
    /// Versión de cabecera distinta de la que usa amdgpu para este tipo.
    HeaderVersion(u16, u16),
    /// Una parte (`what`) cae fuera del archivo o del ucode.
    OutOfBounds(&'static str),
}

/// Un firmware ya validado.
#[derive(Clone, Copy, Debug)]
pub struct Firmware<'a> {
    pub common: Common,
    pub extra: Extra,
    data: &'a [u8],
}

fn u16_at(d: &[u8], off: usize) -> Result<u16, FwError> {
    let b = d.get(off..off + 2).ok_or(FwError::Truncated)?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

fn u32_at(d: &[u8], off: usize) -> Result<u32, FwError> {
    let b = d.get(off..off + 4).ok_or(FwError::Truncated)?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn range(len: usize, offset: u32, size: u32, what: &'static str) -> Result<(), FwError> {
    let end = (offset as usize)
        .checked_add(size as usize)
        .ok_or(FwError::OutOfBounds(what))?;
    if end > len {
        return Err(FwError::OutOfBounds(what));
    }
    Ok(())
}

impl<'a> Firmware<'a> {
    pub fn parse(kind: Kind, data: &'a [u8]) -> Result<Self, FwError> {
        let common = Common {
            size_bytes: u32_at(data, 0)?,
            header_size_bytes: u32_at(data, 4)?,
            header_version: (u16_at(data, 8)?, u16_at(data, 10)?),
            ip_version: (u16_at(data, 12)?, u16_at(data, 14)?),
            ucode_version: u32_at(data, 16)?,
            ucode_size_bytes: u32_at(data, 20)?,
            ucode_array_offset_bytes: u32_at(data, 24)?,
            crc32: u32_at(data, 28)?,
        };
        if common.size_bytes as usize != data.len() {
            return Err(FwError::SizeMismatch {
                header: common.size_bytes,
                file: data.len(),
            });
        }
        let major = match kind {
            Kind::Rlc => 2,
            _ => 1,
        };
        if common.header_version.0 != major {
            return Err(FwError::HeaderVersion(
                common.header_version.0,
                common.header_version.1,
            ));
        }
        range(data.len(), 0, common.header_size_bytes, "cabecera")?;
        range(
            data.len(),
            common.ucode_array_offset_bytes,
            common.ucode_size_bytes,
            "ucode",
        )?;
        let ucode_dwords = common.ucode_size_bytes / 4;
        let jt = |off: u32, size: u32| {
            if off.checked_add(size).is_some_and(|e| e <= ucode_dwords) {
                Ok(())
            } else {
                Err(FwError::OutOfBounds("tabla de saltos (jt)"))
            }
        };
        let e = 32; // fin de common_firmware_header
        let extra = match kind {
            Kind::Gfx => {
                let (jo, js) = (u32_at(data, e + 4)?, u32_at(data, e + 8)?);
                jt(jo, js)?;
                Extra::Gfx {
                    feature_version: u32_at(data, e)?,
                    jt_offset: jo,
                    jt_size: js,
                }
            }
            Kind::Sdma => {
                let (jo, js) = (u32_at(data, e + 8)?, u32_at(data, e + 12)?);
                jt(jo, js)?;
                Extra::Sdma {
                    feature_version: u32_at(data, e)?,
                    change_version: u32_at(data, e + 4)?,
                    jt_offset: jo,
                    jt_size: js,
                }
            }
            Kind::Smc => Extra::Smc {
                ucode_start_addr: u32_at(data, e)?,
            },
            Kind::Mc => {
                let (s, o) = (u32_at(data, e)?, u32_at(data, e + 4)?);
                range(data.len(), o, s, "io_debug")?;
                Extra::Mc {
                    io_debug_size_bytes: s,
                    io_debug_array_offset_bytes: o,
                }
            }
            Kind::Rlc => {
                let w = |i: usize| u32_at(data, e + 4 * i);
                let pair = |i: usize, what| -> Result<(u32, u32), FwError> {
                    let (s, o) = (w(i)?, w(i + 1)?);
                    range(data.len(), o, s, what)?;
                    Ok((s, o))
                };
                let (jo, js) = (w(1)?, w(2)?);
                jt(jo, js)?;
                Extra::Rlc {
                    feature_version: w(0)?,
                    jt_offset: jo,
                    jt_size: js,
                    save_and_restore_offset: w(3)?,
                    clear_state_descriptor_offset: w(4)?,
                    avail_scratch_ram_locations: w(5)?,
                    reg_restore_list_size: w(6)?,
                    reg_list_format_start: w(7)?,
                    reg_list_format_separate_start: w(8)?,
                    starting_offsets_start: w(9)?,
                    reg_list_format: pair(10, "reg_list_format")?,
                    reg_list: pair(12, "reg_list")?,
                    reg_list_format_separate: pair(14, "reg_list_format_separate")?,
                    reg_list_separate: pair(16, "reg_list_separate")?,
                }
            }
        };
        Ok(Self {
            common,
            extra,
            data,
        })
    }

    /// El microcódigo que se carga en el motor (ya comprobado que está dentro del archivo).
    pub fn ucode(&self) -> &'a [u8] {
        let o = self.common.ucode_array_offset_bytes as usize;
        &self.data[o..o + self.common.ucode_size_bytes as usize]
    }

    /// Si `common.crc32` coincide con la CRC-32 de todo lo que sigue a `common_firmware_header`
    /// (bytes 32 hasta el final). amdgpu no comprueba este campo. En linux-firmware 95cb632
    /// coincide en pfp, me, ce, rlc, sdma y `polaris10_mc.bin`, pero no en mec_2, mec2_2,
    /// los SMC ni `k_mc.bin`: un `false` no indica un archivo dañado.
    pub fn crc_matches(&self) -> bool {
        crc32(&self.data[32..]) == self.common.crc32
    }

    /// Una sección en bytes del archivo (ya validada en `parse`).
    pub fn section(&self, size: u32, offset: u32) -> &'a [u8] {
        &self.data[offset as usize..offset as usize + size as usize]
    }
}

/// CRC-32 (IEEE 802.3, la de zlib), sin tablas.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chips_and_kickers() {
        assert_eq!(chip(0x67df, 0xe7), Some(Chip::Polaris10)); // RX 580 Nitro+
        assert_eq!(chip(0x67ff, 0xe7), Some(Chip::Polaris10)); // quirk de amdgpu_drv.c
        assert_eq!(chip(0x67ff, 0xcf), Some(Chip::Polaris11));
        assert_eq!(chip(0x687f, 0xc1), None); // Vega 10
        let p = plan(0x67df, 0xe7).unwrap();
        let smc = p[8].unwrap();
        let mc = p[9].unwrap();
        // Polaris20 (P20): SMC kicker, pero MC normal (el MC kicker es solo para P30).
        assert_eq!((smc.chip, smc.suffixes), ("polaris10", &["k_smc.bin"][..]));
        assert_eq!(mc.suffixes, &["mc.bin"][..]);
        let p30 = plan(0x67df, 0xe1).unwrap();
        assert_eq!(p30[8].unwrap().suffixes, &["k2_smc.bin"][..]);
        assert_eq!(p30[9].unwrap().suffixes, &["k_mc.bin"][..]);
        assert!(plan(0x694c, 0).unwrap()[9].is_none()); // VegaM sin MC
    }

    #[test]
    fn crc_known_value() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    fn fake_gfx(jt_offset: u32) -> [u8; 64] {
        let mut d = [0u8; 64];
        let w = |d: &mut [u8; 64], i: usize, v: u32| d[i..i + 4].copy_from_slice(&v.to_le_bytes());
        w(&mut d, 0, 64); // size_bytes
        w(&mut d, 4, 44); // header_size_bytes
        d[8] = 1; // header v1.0
        w(&mut d, 16, 0x99); // ucode_version
        w(&mut d, 20, 16); // ucode_size_bytes = 4 dwords
        w(&mut d, 24, 48); // ucode_array_offset
        w(&mut d, 32, 46); // feature version
        w(&mut d, 36, jt_offset);
        w(&mut d, 40, 2); // jt_size
        d
    }

    #[test]
    fn parses_and_rejects() {
        let d = fake_gfx(2);
        let f = Firmware::parse(Kind::Gfx, &d).unwrap();
        assert_eq!(f.common.ucode_version, 0x99);
        assert_eq!(f.ucode().len(), 16);
        assert_eq!(
            f.extra,
            Extra::Gfx {
                feature_version: 46,
                jt_offset: 2,
                jt_size: 2
            }
        );
        // jt de 2 dwords desde el 3 se pasa de los 4 dwords del ucode
        assert_eq!(
            Firmware::parse(Kind::Gfx, &fake_gfx(3)).err(),
            Some(FwError::OutOfBounds("tabla de saltos (jt)"))
        );
        assert_eq!(
            Firmware::parse(Kind::Gfx, &d[..60]).err(),
            Some(FwError::SizeMismatch {
                header: 64,
                file: 60
            })
        );
        assert_eq!(
            Firmware::parse(Kind::Rlc, &d).err(),
            Some(FwError::HeaderVersion(1, 0))
        );
    }
}
