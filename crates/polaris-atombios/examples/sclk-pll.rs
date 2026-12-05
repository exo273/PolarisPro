// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 4: arma desde la VBIOS el `SclkSetting` de cada nivel de sclk y la
//! `SclkFcwRangeTable`, y si se le da la salida de `polaris-smcdump`, los compara con
//! lo que amdgpu dejó en la RAM del SMC.
//!
//!     cargo run -p polaris-atombios --example sclk-pll -- [rom] [dir-del-smcdump]
//!
//! `dir-del-smcdump` es la carpeta de la tarjeta (`.../smc/0000-02-00.0`).
use polaris_atombios::atom::Interpreter;
use polaris_atombios::smu74::{
    dpm_table, sclk_ranges, sclk_setting, smc_bytes_from_dump, SclkSetting, NUM_SCLK_RANGE,
};
use polaris_atombios::{powerplay::PowerPlay, AtomBios};

/// La DpmTable sacada del volcado, en el orden de bytes del SMC.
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args
        .first()
        .cloned()
        .unwrap_or_else(|| "target/vbios/polaris.rom".into());
    let image = std::fs::read(&path).expect("no pude leer la ROM");
    let bios = AtomBios::new(&image).unwrap();
    let pp = PowerPlay::new(&bios).unwrap();
    let clocks: Vec<u32> = pp
        .sclk_levels()
        .unwrap()
        .iter()
        .map(|l| l.unwrap().sclk)
        .collect();
    let info = sclk_ranges(&bios).unwrap();
    let dpm = args.get(1).map(|d| dpm_from_dump(d));
    let mut failed = 0;

    println!(
        "SMU_Info: {} rangos, SharePowerSource {}",
        info.entries, info.share_power_source
    );
    for (i, r) in info.ranges.iter().enumerate().take(NUM_SCLK_RANGE) {
        let verdict = dpm.as_ref().map(|d| {
            let o = dpm_table::SCLK_FCW_RANGE_TABLE + 8 * i;
            if d[o..o + 8] == r.to_smc() {
                "igual".to_string()
            } else {
                failed += 1;
                format!("DIFIERE (SMC {:02x?})", &d[o..o + 8])
            }
        });
        println!("  rango {i}: {r:?} {}", verdict.unwrap_or_default());
    }
    if let Some(d) = &dpm {
        println!(
            "SMC: GraphicsDpmLevelCount {}, SharedRails {}",
            d[dpm_table::GRAPHICS_DPM_LEVEL_COUNT],
            d[dpm_table::SHARED_RAILS]
        );
    }

    let mut scratch = vec![0u32; 5 * 1024];
    let mut it = Interpreter::new(&image, &mut scratch).unwrap();
    for (i, &clk) in clocks.iter().enumerate() {
        let ours = match sclk_setting(&mut it, clk) {
            Ok(s) => s,
            Err(e) => {
                println!("nivel {i} ({} MHz): {e:?}", clk / 100);
                failed += 1;
                continue;
            }
        };
        println!("nivel {i} ({} MHz): {ours:?}", clk / 100);
        if let Some(d) = &dpm {
            let o = dpm_table::GRAPHICS_LEVEL
                + i * dpm_table::GRAPHICS_LEVEL_SIZE
                + dpm_table::LEVEL_SCLK_SETTING;
            let theirs = SclkSetting::from_smc(d[o..o + 24].try_into().unwrap());
            if theirs == ours {
                println!("  igual que en el SMC");
            } else {
                failed += 1;
                println!("  DIFIERE, SMC: {theirs:?}");
            }
        }
    }
    if dpm.is_some() {
        println!("\n{failed} diferencia(s)");
        std::process::exit(i32::from(failed > 0));
    }
}
