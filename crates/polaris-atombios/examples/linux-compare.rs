// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Coteja el lector de VBIOS con lo que vio amdgpu en Linux (`collect/` de `tools/polaris-linux.sh`).
//!
//! ```sh
//! cargo run -p polaris-atombios --example linux-compare -- <dir-tarjeta> [rom-del-mac]
//! ```
//!
//! No trae valores fijos de ninguna tarjeta: todo se compara contra la ROM y los
//! datos de esa misma tarjeta, así sirve para cualquier Polaris y cualquier memoria.
//! Sale con 1 si algún chequeo falla.
use std::collections::BTreeMap;
use std::path::Path;

use polaris_atombios::object::ObjectTable;
use polaris_atombios::powerplay::PowerPlay;
use polaris_atombios::vram::{memory_type_from_mc_seq_misc0, module_index, vendor_name, VramInfo};
use polaris_atombios::AtomBios;

struct Report {
    failed: usize,
}

impl Report {
    fn check(&mut self, ok: bool, what: &str, detail: String) {
        println!("[{}] {what}: {detail}", if ok { " OK " } else { "FALLA" });
        if !ok {
            self.failed += 1;
        }
    }

    fn skip(&self, what: &str, why: &str) {
        println!("[ -- ] {what}: {why}");
    }
}

fn facts(dir: &Path) -> (BTreeMap<String, String>, Vec<String>) {
    let text = std::fs::read_to_string(dir.join("facts.txt")).expect("falta facts.txt");
    let mut map = BTreeMap::new();
    let mut connectors = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("connector=") {
            connectors.push(rest.split_whitespace().next().unwrap_or("").to_string());
        } else if let Some((k, v)) = line.split_once('=') {
            map.insert(k.to_string(), v.to_string());
        }
    }
    (map, connectors)
}

fn hex(map: &BTreeMap<String, String>, key: &str) -> Option<u32> {
    u32::from_str_radix(map.get(key)?.trim_start_matches("0x"), 16).ok()
}

/// `0: 300Mhz *` -> 300
fn dpm_levels(dir: &Path, file: &str) -> Option<Vec<u32>> {
    let text = std::fs::read_to_string(dir.join(file)).ok()?;
    Some(
        text.lines()
            .filter_map(|l| l.split_whitespace().nth(1))
            .filter_map(|mhz| {
                mhz.trim_end_matches("Mhz")
                    .trim_end_matches("MHz")
                    .parse()
                    .ok()
            })
            .collect(),
    )
}

/// Valores distintos en orden, como `smu7_setup_dpm_tables` arma su tabla.
fn distinct(values: impl Iterator<Item = u32>) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    for v in values {
        if out.last() != Some(&v) {
            out.push(v);
        }
    }
    out
}

/// Prefijo del conector en sysfs para un `CONNECTOR_OBJECT_ID_*`.
fn sysfs_kind(id: u8) -> &'static str {
    match id {
        0x01 | 0x02 => "DVI-I",
        0x03 | 0x04 => "DVI-D",
        0x05 => "VGA",
        0x0c => "HDMI-A",
        0x0d => "HDMI-B",
        0x0e => "LVDS",
        0x13 => "DP",
        0x14 => "eDP",
        _ => "?",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = Path::new(
        args.first()
            .expect("uso: linux-compare <dir-tarjeta> [rom-del-mac]"),
    );
    let (facts, connectors) = facts(dir);
    let image = std::fs::read(dir.join("vbios.rom")).expect("falta vbios.rom");
    let mut r = Report { failed: 0 };
    println!(
        "{}: 1002:{} subsistema {}",
        dir.display(),
        facts["device"],
        facts["subsystem"]
    );

    let bios = match AtomBios::new(&image) {
        Ok(b) => b,
        Err(e) => {
            r.check(false, "ROM", format!("{e:?}"));
            std::process::exit(1);
        }
    };
    let (sv, sd) = bios.subsystem().unwrap();
    r.check(
        format!("{sv:04x}:{sd:04x}") == facts["subsystem"],
        "subsistema ROM = PCI",
        format!("{sv:04x}:{sd:04x}"),
    );
    if let Some(mac) = args.get(1) {
        let other = std::fs::read(mac).expect("no pude leer la ROM del Mac");
        let n = other.len().min(image.len());
        r.check(
            other[..n] == image[..n],
            "ROM Linux = ROM Mac",
            format!("{n} bytes comparados"),
        );
    }

    // PowerPlay: bytes y niveles DPM.
    match PowerPlay::new(&bios) {
        Ok(pp) => {
            match std::fs::read(dir.join("pp_table")) {
                Ok(linux) => r.check(
                    linux == pp.raw().unwrap(),
                    "pp_table = PowerPlay de la ROM",
                    format!("{} bytes", linux.len()),
                ),
                Err(_) => r.skip("pp_table", "no está"),
            }
            let sclk = distinct(
                pp.sclk_levels()
                    .unwrap()
                    .iter()
                    .map(|l| l.unwrap().sclk / 100),
            );
            let mclk = distinct(
                pp.mclk_levels()
                    .unwrap()
                    .iter()
                    .map(|l| l.unwrap().mclk / 100),
            );
            for (file, ours) in [("pp_dpm_sclk", sclk), ("pp_dpm_mclk", mclk)] {
                match dpm_levels(dir, file) {
                    Some(linux) => r.check(
                        linux == ours,
                        file,
                        format!("Linux {linux:?}, ROM {ours:?}"),
                    ),
                    None => r.skip(file, "no está"),
                }
            }
        }
        Err(e) => r.check(false, "PowerPlay", format!("{e:?}")),
    }

    // VRAM: el módulo montado sale de BIOS_SCRATCH_4; hay que cotejarlo con el hardware.
    match (VramInfo::new(&bios), hex(&facts, "reg.BIOS_SCRATCH_4")) {
        (Ok(vram), Some(scratch)) => {
            let index = module_index(scratch);
            match vram.installed(scratch) {
                Ok(m) => {
                    r.check(
                        true,
                        "módulo montado",
                        format!(
                            "índice {index} de {}: {} {:?} ({:?})",
                            vram.module_count,
                            vendor_name(m.vendor_id),
                            m.part_number,
                            m.memory_type
                        ),
                    );
                    if let Some(misc0) = hex(&facts, "reg.MC_SEQ_MISC0") {
                        let hw = memory_type_from_mc_seq_misc0(misc0);
                        r.check(
                            hw == m.memory_type,
                            "tipo ROM = MC_SEQ_MISC0",
                            format!("{hw:?}"),
                        );
                    }
                    if let Ok(total) = std::fs::read_to_string(dir.join("mem_info_vram_total")) {
                        let mb = total.trim().parse::<u64>().unwrap_or(0) >> 20;
                        r.check(
                            mb == u64::from(m.memory_size_mb),
                            "tamaño ROM = mem_info_vram_total",
                            format!("ROM {} MB, Linux {mb} MB", m.memory_size_mb),
                        );
                    }
                    match std::fs::read_to_string(dir.join("mem_info_vram_vendor")) {
                        Ok(v) => r.check(
                            vendor_name(m.vendor_id).to_lowercase().contains(v.trim()),
                            "fabricante ROM = mem_info_vram_vendor",
                            format!("ROM {}, Linux {}", vendor_name(m.vendor_id), v.trim()),
                        ),
                        Err(_) => r.skip("mem_info_vram_vendor", "Linux no lo expone en esta GPU"),
                    }
                }
                Err(e) => r.check(false, "módulo montado", format!("índice {index}: {e:?}")),
            }
        }
        (Err(e), _) => r.check(false, "VRAM_Info", format!("{e:?}")),
        (_, None) => r.skip("módulo montado", "falta reg.BIOS_SCRATCH_4"),
    }

    // Conectores: mismos tipos y cantidades que sysfs.
    match ObjectTable::new(&bios) {
        Ok(objects) => {
            let mut ours: Vec<&str> = objects
                .paths()
                .map(|p| sysfs_kind(p.unwrap().connector.id()))
                .collect();
            let mut linux: Vec<&str> = connectors
                .iter()
                .map(|c| c.rsplit_once('-').map_or(c.as_str(), |(kind, _)| kind))
                .collect();
            ours.sort_unstable();
            linux.sort_unstable();
            r.check(
                ours == linux,
                "conectores",
                format!("ROM {ours:?}, Linux {linux:?}"),
            );
        }
        Err(e) => r.check(false, "Object_Header", format!("{e:?}")),
    }

    println!("\n{} chequeo(s) fallaron", r.failed);
    std::process::exit(i32::from(r.failed > 0));
}
