// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Selección y validación de firmware GFX8/SDMA v3, sin acceso a MMIO.
//!
//! `gfx_v8_0_init_microcode` y `sdma_v3_0_init_microcode` seleccionan los
//! archivos; en Polaris10 la carga posterior pasa por el SMU, no por registros
//! de CP/SDMA. Esta etapa prepara imágenes, no arranca los motores.
use std::fs;
use std::path::Path;

use polaris_firmware::{plan, Extra, Firmware, Kind};

#[derive(Debug, Eq, PartialEq)]
pub enum PrepareError {
    Unsupported,
    Missing(&'static str),
    Invalid(&'static str),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparedImage {
    pub role: &'static str,
    pub file_name: String,
    pub version: u32,
    pub versioned_size: u32,
    /// Tabla de saltos (`jt_offset`, `jt_size`) en dwords desde el inicio del ucode.
    pub jt_offset: u32,
    pub jt_size: u32,
    /// Bytes de microcódigo tal como aparecen en la imagen validada.
    pub ucode: Vec<u8>,
}

/// Selecciona las ocho imágenes GFX/SDMA de una Polaris usando el mismo orden de
/// candidatos del plan de firmware. No incluye SMC ni MC (ya tratados aparte).
pub fn prepare(device: u16, revision: u8, dir: &Path) -> Result<Vec<PreparedImage>, PrepareError> {
    let requests = plan(device, revision).ok_or(PrepareError::Unsupported)?;
    let mut images = Vec::with_capacity(8);
    for request in requests
        .iter()
        .flatten()
        .filter(|r| !matches!(r.kind, Kind::Smc | Kind::Mc))
    {
        let found = request.suffixes.iter().find_map(|suffix| {
            let name = format!("{}_{}", request.chip, suffix);
            fs::read(dir.join(&name)).ok().map(|bytes| (name, bytes))
        });
        let (file_name, bytes) = found.ok_or(PrepareError::Missing(request.role))?;
        let fw = Firmware::parse(request.kind, &bytes)
            .map_err(|_| PrepareError::Invalid(request.role))?;
        let ucode = fw.ucode();
        if ucode.is_empty() || !ucode.len().is_multiple_of(4) {
            return Err(PrepareError::Invalid(request.role));
        }
        let (jt_offset, jt_size) = match fw.extra {
            Extra::Gfx {
                jt_offset, jt_size, ..
            }
            | Extra::Rlc {
                jt_offset, jt_size, ..
            }
            | Extra::Sdma {
                jt_offset, jt_size, ..
            } => (jt_offset, jt_size),
            _ => (0, 0),
        };
        images.push(PreparedImage {
            role: request.role,
            jt_offset,
            jt_size,
            file_name,
            version: fw.common.ucode_version,
            versioned_size: fw.common.ucode_size_bytes,
            ucode: ucode.to_vec(),
        });
    }
    Ok(images)
}
