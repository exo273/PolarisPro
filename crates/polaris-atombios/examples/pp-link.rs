// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 4: arma desde la VBIOS los niveles de enlace PCIe, ULV y los niveles ACPI de
//! la tabla del SMC y, con la salida de `polaris-smcdump`, los compara campo por campo.
//!
//!     cargo run -p polaris-atombios --example pp-link -- [rom] [dir-del-smcdump]
//!
//! Lo que no sale de la VBIOS va en variables de entorno:
//! - `PCIE=gpu_gen,gpu_ancho,puerto_gen,puerto_ancho` (por defecto `3,16,3,16`): lo que
//!   anuncian la GPU y el puerto en `lspci -vv` (LnkCap). 0 = no se sabe.
//! - `PCIE_DPM=0` si amdgpu apaga el PCIe DPM: CPU Intel o Ryzen 2000. Por defecto 1.
//! - `KICKER=1` (por defecto) para Polaris12 y las revisiones P20/P21/P30/P31 (la RX 580
//!   `67df` rev `e7` es P20); `KICKER=0` para las RX 470/480 originales.
use polaris_atombios::atom::Interpreter;
use polaris_atombios::smu74::acpi::{
    acpi_level, boot_clocks, memory_acpi_level, AcpiLevel, ACPI_LEVEL_SIZE,
};
use polaris_atombios::smu74::levels::{MemoryLevel, Profile, MEMORY_LEVEL_SIZE};
use polaris_atombios::smu74::link::{
    link_levels, ulv, LinkLevel, PcieCaps, PcieDpm, PhaseShed, Ulv, LINK_LEVEL_SIZE, ULV_SIZE,
};
use polaris_atombios::smu74::voltage::{DepTable, VoltageSetup};
use polaris_atombios::smu74::{dfs_divider, dpm_table, sclk_setting, smc_bytes_from_dump};
use polaris_atombios::{powerplay::PowerPlay, AtomBios};

fn dpm_from_dump(dir: &str) -> Vec<u8> {
    let header = std::fs::read_to_string(format!("{dir}/smc-header.txt")).expect("smc-header.txt");
    let field = |name: &str| {
        header
            .lines()
            .find_map(|l| l.strip_prefix(name)?.trim().strip_prefix("0x"))
            .and_then(|v| u32::from_str_radix(v, 16).ok())
            .unwrap_or_else(|| panic!("falta {name} en smc-header.txt"))
    };
    let (start, table) = (field("dump_start "), field("DpmTable "));
    let raw = std::fs::read(format!("{dir}/smc-tables.bin")).expect("smc-tables.bin");
    let mut smc = vec![0u8; raw.len()];
    smc_bytes_from_dump(&raw, &mut smc);
    let off = (table - start) as usize;
    smc[off..off + dpm_table::SIZE].to_vec()
}

/// Compara campo por campo. Devuelve cuántos campos difieren.
macro_rules! compare {
    ($ours:expr, $theirs:expr, [$($f:ident),*]) => {{
        let (o, t) = (&$ours, &$theirs);
        let mut bad = 0;
        $(if o.$f != t.$f {
            bad += 1;
            println!("    {}: Rust {:?} SMC {:?}", stringify!($f), o.$f, t.$f);
        })*
        if bad == 0 { println!("    igual"); }
        bad
    }};
}

fn mv(v: u32) -> (u32, u32) {
    ((v & 0x7fff) / 4, ((v >> 15) & 0x7fff) / 4)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args
        .first()
        .cloned()
        .unwrap_or_else(|| "target/vbios/polaris.rom".into());
    let image = std::fs::read(&path).expect("no pude leer la ROM");
    let bios = AtomBios::new(&image).unwrap();
    let pp = PowerPlay::new(&bios).unwrap();
    let setup = VoltageSetup::new(&bios, &pp).unwrap();
    let dpm = args.get(1).map(|d| dpm_from_dump(d));

    let pcie: Vec<u8> = std::env::var("PCIE")
        .unwrap_or_else(|_| "3,16,3,16".into())
        .split(',')
        .map(|v| v.trim().parse().expect("PCIE=gen,ancho,gen,ancho"))
        .collect();
    assert_eq!(pcie.len(), 4, "PCIE=gen,ancho,gen,ancho");
    let mut caps = PcieCaps::new(pcie[0], pcie[1], pcie[2], pcie[3]);
    if std::env::var("PCIE_DPM").is_ok_and(|v| v == "0") {
        caps = caps.without_dpm();
    }
    let kicker = std::env::var("KICKER").map_or(true, |v| v != "0");

    let mut scratch = vec![0u32; 5 * 1024];
    let mut it = Interpreter::new(&image, &mut scratch).unwrap();
    let mut bad = 0;
    let slice = |off: usize, len: usize| dpm.as_ref().map(|d| d[off..off + len].to_vec());

    // Enlace PCIe.
    let speeds = PcieDpm::new(&pp, &caps).unwrap();
    let dfs: Vec<u8> = speeds.bif_sclk[..speeds.count + 1]
        .iter()
        .map(|&c| dfs_divider(&mut it, c).unwrap().0)
        .collect();
    println!(
        "PCIe: GPU Gen{} x{}, puerto Gen{} x{}, DPM {}; {} niveles + arranque; reloj BIF {:?} -> DFS {:?}",
        pcie[0],
        pcie[1],
        pcie[2],
        pcie[3],
        if caps.dpm { "sí" } else { "no" },
        speeds.count,
        &speeds.bif_sclk[..speeds.count + 1],
        dfs
    );
    let links = link_levels(&speeds, &caps, &dfs);
    if let Some(d) = &dpm {
        println!(
            "  LinkLevelCount: Rust {} SMC {}; PCIeBootLinkLevel: Rust {} SMC {}",
            speeds.count,
            d[dpm_table::LINK_LEVEL_COUNT],
            speeds.count,
            d[dpm_table::PCIE_BOOT_LINK_LEVEL]
        );
        bad += usize::from(d[dpm_table::LINK_LEVEL_COUNT] as usize != speeds.count);
        bad += usize::from(d[dpm_table::PCIE_BOOT_LINK_LEVEL] as usize != speeds.count);
    }
    for (i, l) in links.iter().enumerate() {
        let used = i <= speeds.count;
        if used {
            let s = speeds.levels[i];
            let tag = if i == speeds.count { " (arranque)" } else { "" };
            println!("  [{i}] Gen{} x{}{tag}", s.gen + 1, s.lanes);
        }
        if let Some(b) = slice(dpm_table::LINK_LEVEL + i * LINK_LEVEL_SIZE, LINK_LEVEL_SIZE) {
            let t = LinkLevel::from_smc(b.as_slice().try_into().unwrap());
            if !used && t == LinkLevel::default() {
                continue;
            }
            if !used {
                println!("  [{i}] (vacío en Rust)");
            }
            bad += compare!(
                l,
                t,
                [
                    pcie_gen_speed,
                    pcie_lane_count,
                    enabled_for_activity,
                    spc,
                    down_threshold,
                    up_threshold,
                    bif_sclk_dfs
                ]
            );
        }
    }

    // ULV.
    let phase = PhaseShed::from_bios(&bios, kicker).unwrap();
    println!("\nULV ({phase:?}):");
    match ulv(&pp, phase, &dfs) {
        None => println!("  la VBIOS no pide ULV (desplazamiento 0)"),
        Some(u) => {
            println!(
                "  -{} mV ({} pasos de VID), VddcPhase {}",
                u.vddc_offset, u.vddc_offset_vid, u.vddc_phase
            );
            if let Some(b) = slice(dpm_table::ULV, ULV_SIZE) {
                let t = Ulv::from_smc(b.as_slice().try_into().unwrap());
                bad += compare!(
                    u,
                    t,
                    [
                        cc_pwr_dyn_rm,
                        cc_pwr_dyn_rm1,
                        vddc_offset,
                        vddc_offset_vid,
                        vddc_phase,
                        bif_sclk_dfs
                    ]
                );
            }
        }
    }

    // ACPI: relojes de arranque.
    let boot = boot_clocks(&bios).unwrap();
    println!(
        "\nACPI: sclk {} MHz, mclk {} MHz (arranque)",
        boot.sclk / 100,
        boot.mclk / 100
    );
    // Solo hace falta el voltaje del nivel donde cae el sclk de arranque; si es un ID de
    // fuga, se avisa.
    match DepTable::sclk(&pp, &|_| None) {
        Err(e) if boot.sclk > pp.sclk_levels().unwrap().get(0).unwrap().sclk => {
            println!("  sclk de arranque sobre un nivel con voltaje de fuga: {e:?}");
        }
        r => {
            let dep = r.or_else(|_| DepTable::sclk(&pp, &|_| Some(0))).unwrap();
            let s = sclk_setting(&mut it, boot.sclk).unwrap();
            let a = acpi_level(&setup, &dep, s).unwrap();
            let (vddc, vddci) = mv(a.min_voltage);
            println!("  núcleo: VDDC {vddc} mV VDDCI {vddci} mV");
            if let Some(b) = slice(dpm_table::ACPI_LEVEL, ACPI_LEVEL_SIZE) {
                let t = AcpiLevel::from_smc(b.as_slice().try_into().unwrap());
                bad += compare!(
                    a,
                    t,
                    [
                        flags,
                        min_voltage,
                        sclk_frequency,
                        sclk_did,
                        display_watermark,
                        deep_sleep_div_id,
                        cc_pwr_dyn_rm,
                        cc_pwr_dyn_rm1,
                        sclk_setting
                    ]
                );
            }
        }
    }
    let vram_width = std::env::var("VRAM_WIDTH")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(256);
    let dep_m = DepTable::mclk(&pp, &|_| None).unwrap();
    let m = memory_acpi_level(&setup, &dep_m, boot.mclk, &Profile::polaris(vram_width)).unwrap();
    let (vddc, vddci) = mv(m.min_voltage);
    println!(
        "  memoria: VDDC {vddc} mV VDDCI {vddci} mV MVDD {}",
        m.min_mvdd
    );
    if let Some(b) = slice(dpm_table::MEMORY_ACPI_LEVEL, MEMORY_LEVEL_SIZE) {
        let t = MemoryLevel::from_smc(b.as_slice().try_into().unwrap());
        bad += compare!(
            m,
            t,
            [
                min_voltage,
                min_mvdd,
                mclk_frequency,
                stutter_enable,
                enabled_for_throttle,
                enabled_for_activity,
                up_hyst,
                down_hyst,
                voltage_down_hyst,
                activity_level,
                display_watermark
            ]
        );
    }

    if dpm.is_some() {
        println!("\n{bad} diferencia(s)");
        std::process::exit(i32::from(bad > 0));
    }
}
