// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Genera `crates/polaris-regs/src/<bloque>.rs` desde los headers `asic_reg` de Linux.
//!
//! ```sh
//! cargo run -p regs-gen -- <raiz-linux> crates/polaris-regs/src           # escribe
//! cargo run -p regs-gen -- <raiz-linux> crates/polaris-regs/src --check   # solo compara
//! ```
//!
//! Lee `<bloque>_d.h` (offsets `mm*` e índices `ix*`) y `<bloque>_sh_mask.h`
//! (pares `REG__CAMPO_MASK` / `REG__CAMPO__SHIFT`). Falla si una línea `#define`
//! no tiene el formato esperado, en vez de saltarla en silencio.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Bloques IP de Polaris10/20 (ver plan.md §4) y su ruta bajo `asic_reg/`.
const BLOCKS: &[(&str, &str)] = &[
    ("gfx_8_0", "gca/gfx_8_0"),
    ("gmc_8_1", "gmc/gmc_8_1"),
    ("smu_7_1_3", "smu/smu_7_1_3"),
    ("dce_11_2", "dce/dce_11_2"),
    ("oss_3_0", "oss/oss_3_0"),
    // BIF 5.0: lo usa vi.c; trae BIOS_SCRATCH_*, donde la VBIOS deja el módulo de VRAM.
    ("bif_5_0", "bif/bif_5_0"),
];

const ASIC_REG: &str = "drivers/gpu/drm/amd/include/asic_reg";

#[derive(Default)]
struct Block {
    license: String,
    mm: BTreeMap<String, u32>,
    ix: BTreeMap<String, u32>,
    /// registro -> campo -> (máscara, desplazamiento)
    fields: BTreeMap<String, BTreeMap<String, (u32, u32)>>,
    /// Campos cuyo `__SHIFT` falta en Linux y se derivó de la máscara.
    derived: Vec<String>,
    /// `__SHIFT` sin `_MASK` en Linux: se omiten.
    orphans: Vec<String>,
}

fn parse_hex(text: &str) -> Result<u32, String> {
    let digits = text
        .trim_end_matches('L')
        .strip_prefix("0x")
        .ok_or_else(|| format!("valor sin 0x: {text}"))?;
    u32::from_str_radix(digits, 16).map_err(|e| format!("{text}: {e}"))
}

/// Devuelve los pares (nombre, valor) de cada `#define`, salvo el include guard.
fn defines(path: &Path) -> Result<Vec<(String, u32)>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let Some(rest) = line.strip_prefix("#define ") else {
            continue;
        };
        let mut parts = rest.split_whitespace();
        let name = parts.next().unwrap_or_default();
        match (parts.next(), parts.next()) {
            (None, None) if name.ends_with("_H") => continue,
            (Some(value), None) => out.push((name.to_string(), parse_hex(value)?)),
            _ => {
                return Err(format!(
                    "{}:{}: formato inesperado: {line}",
                    path.display(),
                    number + 1
                ))
            }
        }
    }
    Ok(out)
}

/// Copia el bloque de comentario inicial (aviso de copyright MIT de AMD).
fn license_header(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let end = text.find("*/").ok_or("header sin bloque de licencia")? + 2;
    let mut out = String::new();
    for line in text[..end].lines() {
        let body = line
            .trim_start_matches("/*")
            .trim_start_matches(" *")
            .trim_end_matches("*/");
        let body = body.strip_prefix('/').unwrap_or(body).trim_end();
        writeln!(
            out,
            "//{}{}",
            if body.is_empty() { "" } else { " " },
            body.trim_start()
        )
        .unwrap();
    }
    Ok(out)
}

fn load(linux: &Path, rel: &str) -> Result<Block, String> {
    let base = linux.join(ASIC_REG).join(rel);
    let d = PathBuf::from(format!("{}_d.h", base.display()));
    let mask = PathBuf::from(format!("{}_sh_mask.h", base.display()));
    let mut block = Block {
        license: license_header(&d)?,
        ..Block::default()
    };

    for (name, value) in defines(&d)? {
        let (table, reg) = if let Some(reg) = name.strip_prefix("mm") {
            (&mut block.mm, reg)
        } else if let Some(reg) = name.strip_prefix("ix") {
            (&mut block.ix, reg)
        } else {
            return Err(format!("{}: prefijo desconocido en {name}", d.display()));
        };
        if table.insert(reg.to_string(), value).is_some() {
            return Err(format!("{}: {name} repetido", d.display()));
        }
    }

    let all: BTreeMap<String, u32> = defines(&mask)?.into_iter().collect();
    for (name, &value) in &all {
        if name.ends_with("__SHIFT") {
            continue;
        }
        let key = name
            .strip_suffix("_MASK")
            .ok_or_else(|| format!("{}: ni _MASK ni __SHIFT: {name}", mask.display()))?;
        // Algunos headers traen la máscara sin su __SHIFT (p. ej. CURRENT_PG_STATUS
        // en smu_7_1_3). Se deriva de la máscara y se deja anotado en la salida.
        let shift = match all.get(&format!("{key}__SHIFT")) {
            Some(&shift) => shift,
            None if value != 0 => {
                block.derived.push(key.to_string());
                value.trailing_zeros()
            }
            None => return Err(format!("{}: {name} = 0 y sin __SHIFT", mask.display())),
        };
        let (reg, field) = key
            .split_once("__")
            .ok_or_else(|| format!("{}: {name} sin separador __", mask.display()))?;
        block
            .fields
            .entry(reg.to_string())
            .or_default()
            .insert(field.to_string(), (value, shift));
    }
    // Un __SHIFT sin su _MASK no define un campo usable; se omite y se anota.
    for name in all.keys() {
        if let Some(key) = name.strip_suffix("__SHIFT") {
            if !all.contains_key(&format!("{key}_MASK")) {
                block.orphans.push(key.to_string());
            }
        }
    }
    let masks = block.fields.values().map(BTreeMap::len).sum::<usize>();
    if masks * 2 - block.derived.len() + block.orphans.len() != all.len() {
        return Err(format!(
            "{}: {} defines pero {masks} pares",
            mask.display(),
            all.len()
        ));
    }
    Ok(block)
}

/// Los nombres de Linux pueden empezar con dígito (inválido en Rust).
fn ident(name: &str) -> String {
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        format!("_{name}")
    } else {
        name.to_string()
    }
}

fn render(name: &str, rel: &str, linux_rev: &str, block: &Block) -> Result<String, String> {
    let mut out = String::new();
    let w = &mut out;
    writeln!(w, "// @generated por regs-gen; no editar a mano.").unwrap();
    writeln!(
        w,
        "// Fuente: linux {linux_rev}, {ASIC_REG}/{rel}_{{d,sh_mask}}.h"
    )
    .unwrap();
    writeln!(
        w,
        "// Aviso de la fuente original (MIT), que debe acompañar a este archivo:"
    )
    .unwrap();
    writeln!(w, "//").unwrap();
    out.push_str(&block.license);
    let w = &mut out;
    writeln!(w).unwrap();
    writeln!(w, "//! Registros de `{name}`: offsets, índices y campos.").unwrap();
    writeln!(
        w,
        "#![allow(non_upper_case_globals, non_snake_case, clippy::all)]"
    )
    .unwrap();
    writeln!(w).unwrap();
    writeln!(w, "use crate::Field;").unwrap();
    for (module, doc, table) in [
        ("mm", "Offsets MMIO en dwords (`mm*` en Linux).", &block.mm),
        (
            "ix",
            "Índices de registros indirectos (`ix*` en Linux).",
            &block.ix,
        ),
    ] {
        writeln!(w, "\n/// {doc}\npub mod {module} {{").unwrap();
        for (reg, value) in table {
            writeln!(w, "    pub const {}: u32 = {value:#x};", ident(reg)).unwrap();
        }
        writeln!(w, "}}").unwrap();
    }
    writeln!(
        w,
        "\n/// Campos por registro (`REG__CAMPO_MASK` / `__SHIFT` en Linux)."
    )
    .unwrap();
    for key in &block.derived {
        writeln!(w, "// Sin __SHIFT en Linux; derivado de la máscara: {key}").unwrap();
    }
    for key in &block.orphans {
        writeln!(w, "// Omitido: __SHIFT sin _MASK en Linux: {key}").unwrap();
    }
    writeln!(w, "pub mod fields {{\n    use super::Field;").unwrap();
    for (reg, fields) in &block.fields {
        writeln!(
            w,
            "    pub mod {} {{\n        use super::Field;",
            ident(reg)
        )
        .unwrap();
        for (field, (mask, shift)) in fields {
            if *shift > 31 {
                return Err(format!("{reg}.{field}: shift {shift}"));
            }
            writeln!(
                w,
                "        pub const {}: Field = Field::new({mask:#x}, {shift});",
                ident(field)
            )
            .unwrap();
        }
        writeln!(w, "    }}").unwrap();
    }
    writeln!(w, "}}").unwrap();
    Ok(out)
}

fn linux_rev(linux: &Path) -> String {
    std::process::Command::new("git")
        .arg("-C")
        .arg(linux)
        .args(["rev-parse", "--short=12", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "desconocido".into())
}

fn run() -> Result<bool, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (linux, out_dir, check) = match args.as_slice() {
        [l, o] => (Path::new(l), Path::new(o), false),
        [l, o, flag] if flag == "--check" => (Path::new(l), Path::new(o), true),
        _ => return Err("uso: regs-gen <raiz-linux> <dir-salida> [--check]".into()),
    };
    let rev = linux_rev(linux);
    let mut clean = true;
    for (name, rel) in BLOCKS {
        let block = load(linux, rel)?;
        let text = render(name, rel, &rev, &block)?;
        let fields = block.fields.values().map(BTreeMap::len).sum::<usize>();
        println!(
            "{name}: {} mm, {} ix, {} registros con campos, {fields} campos \
             ({} shift derivados, {} shift huérfanos)",
            block.mm.len(),
            block.ix.len(),
            block.fields.len(),
            block.derived.len(),
            block.orphans.len()
        );
        let path = out_dir.join(format!("{name}.rs"));
        if check {
            let current = std::fs::read_to_string(&path).unwrap_or_default();
            if current != text {
                println!("  DIFERENTE: {}", path.display());
                clean = false;
            }
        } else {
            std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(clean)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(2),
        Err(e) => {
            eprintln!("regs-gen: {e}");
            ExitCode::FAILURE
        }
    }
}
