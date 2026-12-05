// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 4: arma desde la VBIOS los niveles de sclk y de memoria de la tabla del SMC, y
//! si se le da la salida de `polaris-smcdump`, los compara campo por campo.
//!
//!     cargo run -p polaris-atombios --example pp-levels -- [rom] [dir-del-smcdump]
//!
//! Sin hardware no se conocen los voltajes de fuga (IDs 0xff01..): con el volcado se
//! toman del propio SMC y se muestran. Los campos que dependen del estado del sistema
//! (niveles activos, deep sleep, stutter) se marcan como "estado".
use polaris_atombios::atom::Interpreter;
use polaris_atombios::smu74::levels::{
    graphics_level, memory_level, GraphicsLevel, GraphicsState, MemoryLevel, MemoryState, Profile,
    GRAPHICS_LEVEL_SIZE, MEMORY_LEVEL_SIZE,
};
use polaris_atombios::smu74::voltage::{DepTable, VoltageSetup, LEAKAGE_ID_FIRST, LEAKAGE_ID_LAST};
use polaris_atombios::smu74::{dpm_table, sclk_setting, smc_bytes_from_dump};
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

/// Compara campo por campo. Devuelve cuántos campos "de VBIOS" difieren.
macro_rules! compare {
    ($ours:expr, $theirs:expr, vbios: [$($v:ident),*], estado: [$($s:ident),*]) => {{
        let (o, t) = (&$ours, &$theirs);
        let mut bad = 0;
        let mut notes = Vec::new();
        $(if o.$v != t.$v { bad += 1; notes.push(format!("{}: Rust {:?} SMC {:?}", stringify!($v), o.$v, t.$v)); })*
        $(if o.$s != t.$s { notes.push(format!("{} (estado): Rust {:?} SMC {:?}", stringify!($s), o.$s, t.$s)); })*
        if notes.is_empty() { println!("    igual"); }
        for n in notes { println!("    {n}"); }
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
    // RX 470/480/570/580: bus de 256 bits. Otras Polaris: 128 o 64.
    let vram_width = std::env::var("VRAM_WIDTH")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(256);
    let profile = Profile::polaris(vram_width);
    println!(
        "VDDCI: {:?} {:?} mV; MVDD: {:?}; arranque {:?}",
        setup.vddci_control,
        setup.vddci_table.values(),
        setup.mvdd_control,
        setup.boot
    );

    let smc_gfx = |i: usize| {
        dpm.as_ref().map(|d| {
            let o = dpm_table::GRAPHICS_LEVEL + i * GRAPHICS_LEVEL_SIZE;
            GraphicsLevel::from_smc(d[o..o + GRAPHICS_LEVEL_SIZE].try_into().unwrap())
        })
    };
    let smc_mem = |i: usize| {
        dpm.as_ref().map(|d| {
            let o = dpm_table::MEMORY_LEVEL + i * MEMORY_LEVEL_SIZE;
            MemoryLevel::from_smc(d[o..o + MEMORY_LEVEL_SIZE].try_into().unwrap())
        })
    };

    // Voltajes de fuga: del SMC, si hay volcado (nivel i -> su ID en la tabla de búsqueda).
    let lookup: Vec<u16> = pp
        .vddc_lookup()
        .unwrap()
        .iter()
        .map(|e| e.unwrap().vdd)
        .collect();
    let levels: Vec<_> = pp
        .sclk_levels()
        .unwrap()
        .iter()
        .map(|l| l.unwrap())
        .collect();
    let mut leak = Vec::new();
    for (i, l) in levels.iter().enumerate() {
        let id = lookup[usize::from(l.vddc_index)];
        if (LEAKAGE_ID_FIRST..=LEAKAGE_ID_LAST).contains(&id) {
            if let Some(g) = smc_gfx(i) {
                leak.push((id, mv(g.min_voltage).0 as u16));
            }
        }
    }
    if !leak.is_empty() {
        println!("Voltajes de fuga tomados del SMC (EVV de este chip):");
        for (id, v) in &leak {
            println!("  {id:#06x} -> {v} mV");
        }
    }
    let resolve = |id: u16| leak.iter().find(|(i, _)| *i == id).map(|e| e.1);
    let mut bad = 0;

    let link_levels = dpm
        .as_ref()
        .map_or(1, |d| d[dpm_table::GRAPHICS_DPM_LEVEL_COUNT + 2]);
    println!("\nsclk (LinkLevelCount del SMC: {link_levels}):");
    match DepTable::sclk(&pp, &resolve) {
        Err(e) => println!("  sin voltajes: {e:?} (hace falta el volcado del SMC)"),
        Ok(dep) => {
            let mut scratch = vec![0u32; 5 * 1024];
            let mut it = Interpreter::new(&image, &mut scratch).unwrap();
            let state = GraphicsState {
                enabled_mask: 1, // amdgpu arranca con solo el nivel 0 activo
                pcie_levels: link_levels,
                deep_sleep_clock_in_sr: None,
            };
            for (i, clk) in dep.dpm_clocks().enumerate() {
                let s = sclk_setting(&mut it, clk).unwrap();
                let g = graphics_level(&setup, &dep, s, &profile, i, &state).unwrap();
                let (vddc, vddci) = mv(g.min_voltage);
                println!("  [{i}] {} MHz VDDC {vddc} mV VDDCI {vddci} mV", clk / 100);
                if let Some(t) = smc_gfx(i) {
                    bad += compare!(g, t,
                        vbios: [min_voltage, activity_level, cg_spll_func_cntl3, cg_spll_func_cntl4,
                                cc_pwr_dyn_rm, cc_pwr_dyn_rm1, sclk_did, enabled_for_throttle,
                                voltage_down_hyst, power_throttle, sclk_setting, pcie_dpm_level],
                        estado: [enabled_for_activity, deep_sleep_div_id, up_hyst, down_hyst]);
                }
            }
        }
    }

    println!("\nmclk (bus de {vram_width} bits):");
    let dep = DepTable::mclk(&pp, &resolve).unwrap();
    let clocks: Vec<u32> = dep.dpm_clocks().collect();
    let state = MemoryState {
        enabled_mask: 1,
        stutter_allowed: false,
    };
    for (i, &clk) in clocks.iter().enumerate() {
        let m = memory_level(&setup, &dep, clk, &profile, i, clocks.len(), &state).unwrap();
        let (vddc, vddci) = mv(m.min_voltage);
        println!(
            "  [{i}] {} MHz VDDC {vddc} mV VDDCI {vddci} mV MVDD {} mV",
            clk / 100,
            m.min_mvdd / 4
        );
        if let Some(t) = smc_mem(i) {
            bad += compare!(m, t,
                vbios: [min_voltage, min_mvdd, mclk_frequency, enabled_for_throttle,
                        voltage_down_hyst, display_watermark],
                estado: [enabled_for_activity, stutter_enable, up_hyst, down_hyst, activity_level]);
        }
    }
    if let Some(d) = &dpm {
        println!(
            "\nSMC: GraphicsDpmLevelCount {} MemoryDpmLevelCount {}",
            d[dpm_table::GRAPHICS_DPM_LEVEL_COUNT],
            d[dpm_table::MEMORY_DPM_LEVEL_COUNT]
        );
        println!("{bad} diferencia(s) en campos de VBIOS");
        std::process::exit(i32::from(bad > 0));
    }
}
