// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Comprueba `polaris_firmware::plan` contra lo que cargó amdgpu de verdad.
//!
//!     sudo ./polaris-fwcheck <dir>   # dir: los .bin de /lib/firmware/amdgpu ya descomprimidos
//!
//! Para cada Polaris con amdgpu, elige el archivo de cada motor como lo haría amdgpu,
//! lee su cabecera y compara versión y "feature" con `amdgpu_firmware_info`.
//! Sale con 1 si algo difiere o falta.

use std::path::{Path, PathBuf};

use polaris_firmware::{plan, Extra, Firmware};
use polaris_linux::{dri_dir, find_polaris, firmware_info};

/// Nombre del motor en `amdgpu_firmware_info` para cada papel del plan.
fn engine(role: &str) -> &'static str {
    match role {
        "pfp" => "PFP",
        "me" => "ME",
        "ce" => "CE",
        "rlc" => "RLC",
        "mec" => "MEC",
        "mec2" => "MEC2",
        "sdma0" => "SDMA0",
        "sdma1" => "SDMA1",
        "smc" => "SMC",
        "mc" => "MC",
        _ => "?",
    }
}

fn feature(e: &Extra) -> Option<u32> {
    match *e {
        Extra::Gfx {
            feature_version, ..
        }
        | Extra::Rlc {
            feature_version, ..
        }
        | Extra::Sdma {
            feature_version, ..
        } => Some(feature_version),
        // SMC y MC no tienen "feature" en la cabecera; amdgpu muestra 0.
        Extra::Smc { .. } | Extra::Mc { .. } => None,
    }
}

fn main() {
    let Some(dir) = std::env::args().nth(1).map(PathBuf::from) else {
        eprintln!("uso: polaris-fwcheck <dir-con-los-.bin>");
        std::process::exit(2);
    };
    let debugfs = Path::new("/sys/kernel/debug");
    let devices = find_polaris(Path::new("/sys/bus/pci/devices")).unwrap_or_default();
    let mut failed = 0;
    let mut seen = 0;
    for dev in devices
        .iter()
        .filter(|d| d.driver.as_deref() == Some("amdgpu"))
    {
        seen += 1;
        println!(
            "== {} (1002:{:04x} rev {:02x})",
            dev.bdf, dev.device, dev.revision
        );
        let info = dri_dir(debugfs, dev)
            .and_then(|d| std::fs::read_to_string(d.join("amdgpu_firmware_info")))
            .unwrap_or_else(|e| {
                println!("   sin amdgpu_firmware_info: {e}");
                String::new()
            });
        let Some(p) = plan(dev.device, dev.revision) else {
            println!("   sin plan para esta tarjeta");
            failed += 1;
            continue;
        };
        println!(
            "   {:<6} {:<24} {:>22} {:>22}",
            "motor", "archivo", "archivo (feat, ver)", "amdgpu (feat, ver)"
        );
        for r in p.into_iter().flatten() {
            let found = r.suffixes.iter().find_map(|s| {
                let name = format!("{}_{}", r.chip, s);
                std::fs::read(dir.join(&name)).ok().map(|b| (name, b))
            });
            let Some((name, data)) = found else {
                println!("   {:<6} falta {:?}", r.role, r.suffixes);
                failed += 1;
                continue;
            };
            let fw = match Firmware::parse(r.kind, &data) {
                Ok(f) => f,
                Err(e) => {
                    println!("   {:<6} {name:<24} cabecera mala: {e:?}", r.role);
                    failed += 1;
                    continue;
                }
            };
            let ours = (feature(&fw.extra), fw.common.ucode_version);
            let theirs = firmware_info(&info, engine(r.role));
            let ok = match theirs {
                Some((f, v)) => v == ours.1 && ours.0.is_none_or(|o| o == f),
                None => false,
            };
            failed += u32::from(!ok);
            println!(
                "   {:<6} {name:<24} {:>22} {:>22}  {}",
                r.role,
                format!("{:?}, {:#x}", ours.0, ours.1),
                theirs.map_or("-".into(), |(f, v)| format!("{f}, {v:#x}")),
                if ok { "igual" } else { "DIFIERE" }
            );
        }
    }
    if seen == 0 {
        eprintln!("Ninguna Polaris con amdgpu");
        std::process::exit(2);
    }
    println!("\n{failed} problema(s)");
    std::process::exit(i32::from(failed > 0));
}
