// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Resumen de una VBIOS: `cargo run -p polaris-atombios --example dump -- target/vbios/polaris.rom`
use polaris_atombios::object::{connector_name, encoder_name, ObjectTable};
use polaris_atombios::powerplay::PowerPlay;
use polaris_atombios::vram::{vendor_name, VramInfo};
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

    let pp = PowerPlay::new(&bios).expect("PowerPlay");
    println!(
        "\nPowerPlay rev {}, caps {:#010x}, OD max {} / {} MHz, límite potencia {}",
        pp.table_revision,
        pp.platform_caps,
        pp.max_od_engine_clock / 100,
        pp.max_od_memory_clock / 100,
        pp.power_control_limit
    );
    let vddc = pp.vddc_lookup().unwrap();
    println!("VDDC ({} entradas, rev {}):", vddc.len(), vddc.revision);
    for (i, v) in vddc.iter().enumerate() {
        println!("  [{i}] {:#06x} ({} mV)", v.unwrap().vdd, v.unwrap().vdd);
    }
    let sclk = pp.sclk_levels().unwrap();
    println!("SCLK ({} niveles, rev {}):", sclk.len(), sclk.revision);
    for (i, l) in sclk.iter().enumerate() {
        let l = l.unwrap();
        println!(
            "  [{i}] {} MHz  vddc[{}]  enabled={}",
            l.sclk / 100,
            l.vddc_index,
            l.enabled
        );
    }
    let mclk = pp.mclk_levels().unwrap();
    println!("MCLK ({} niveles, rev {}):", mclk.len(), mclk.revision);
    for (i, l) in mclk.iter().enumerate() {
        let l = l.unwrap();
        println!(
            "  [{i}] {} MHz  vddc[{}]  vddci {} mV  mvdd {} mV",
            l.mclk / 100,
            l.vddc_index,
            l.vddci,
            l.mvdd
        );
    }

    let vram = VramInfo::new(&bios).expect("VRAM_Info");
    println!(
        "\nVRAM_Info {} módulos (V{}):",
        vram.module_count, vram.module_version
    );
    for m in vram.modules() {
        let m = m.unwrap();
        println!(
            "  id {} {:?} {} MB, {} canales x {} bits, {} rev {}, {:?}",
            m.ext_memory_id,
            m.memory_type,
            m.memory_size_mb,
            m.channel_num,
            m.channel_width,
            vendor_name(m.vendor_id),
            m.vendor_id >> 4,
            m.part_number
        );
    }

    let objects = ObjectTable::new(&bios).expect("Object_Header");
    println!(
        "\nRutas de pantalla ({}), device_support {:#06x}:",
        objects.path_count, objects.device_support
    );
    for p in objects.paths() {
        let p = p.unwrap();
        let encoders: Vec<String> = (0..p.graphic_count)
            .map(|i| {
                let o = p.graphic(i).unwrap();
                format!("{}#{}", encoder_name(o.id()), o.instance())
            })
            .collect();
        println!(
            "  tag {:#06x}: {} #{} <- {}",
            p.device_tag,
            connector_name(p.connector.id()),
            p.connector.instance(),
            encoders.join(" <- ")
        );
    }
}
