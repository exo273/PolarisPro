// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
//! Resumen de una VBIOS: `cargo run -p polaris-atombios --example dump -- target/vbios/polaris.rom`
use polaris_atombios::{AtomBios, DataTable};

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/vbios/polaris.rom".into());
    let image = std::fs::read(&path).expect("no pude leer la ROM");
    let bios = AtomBios::new(&image).expect("ROM inválida");
    let (vendor, device) = bios.subsystem().unwrap();
    println!(
        "{path}: {} bytes, subsistema {vendor:04x}:{device:04x}",
        image.len()
    );
    for table in [
        DataTable::FirmwareInfo,
        DataTable::PowerPlayInfo,
        DataTable::ObjectHeader,
        DataTable::VramInfo,
    ] {
        match bios.table_header(table) {
            Ok(h) => println!(
                "  {table:?}: offset {:#06x}, rev {}.{}, {} bytes",
                bios.data_table(table).unwrap(),
                h.format_rev,
                h.content_rev,
                h.size
            ),
            Err(e) => println!("  {table:?}: {e:?}"),
        }
    }
}
