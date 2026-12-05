// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 4: arma desde la VBIOS la tabla de tiempos de memoria (`MCArbDramTimingTable`),
//! la del ventilador (`FanTable`) y los voltajes de fuga (EVV) y, con la salida de
//! `polaris-smcdump`, los compara con lo que dejó amdgpu.
//!
//!     cargo run -p polaris-atombios --example pp-tables -- <rom> <dir-del-smcdump> [facts.txt]
//!
//! - Tiempos: hace falta `BIOS_SCRATCH_4` (qué memoria está montada). Sale de `facts.txt`
//!   de collect; si no, se usa el módulo del volcado (`BIOS_SCRATCH_4=0x...` también vale).
//! - Ventilador: `FMAX_DUTY100`, el sensor y el reloj de referencia salen de
//!   `smc-regs.txt`. En volcados viejos sin ese archivo se toman de la propia tabla.
//! - EVV: los fusibles salen de `smc-regs.txt`; sin él, se salta.
use std::collections::BTreeMap;

use polaris_atombios::atom::Interpreter;
use polaris_atombios::smu74::arb::{arb_entry, ArbEntry, ENTRY_SIZE, TABLE_SIZE};
use polaris_atombios::smu74::evv::{evv_voltages, Leakage};
use polaris_atombios::smu74::fan::{
    core_reference_clock, fan_table, xclk, FanHardware, SmcFanTable, FAN_TABLE_SIZE,
};
use polaris_atombios::smu74::voltage::DepTable;
use polaris_atombios::smu74::{dpm_table, smc_bytes_from_dump};
use polaris_atombios::{powerplay::PowerPlay, AtomBios};

struct Dump {
    header: BTreeMap<String, u32>,
    smc: Vec<u8>,
    start: u32,
    regs: BTreeMap<String, u32>,
    fuses: BTreeMap<u32, u32>,
}

fn hex(v: &str) -> Option<u32> {
    u32::from_str_radix(v.trim().trim_start_matches("0x"), 16).ok()
}

impl Dump {
    fn read(dir: &str) -> Self {
        let text =
            std::fs::read_to_string(format!("{dir}/smc-header.txt")).expect("smc-header.txt");
        let header: BTreeMap<String, u32> = text
            .lines()
            .filter_map(|l| {
                let (k, v) = l.split_once(' ')?;
                Some((k.to_string(), hex(v)?))
            })
            .collect();
        let raw = std::fs::read(format!("{dir}/smc-tables.bin")).expect("smc-tables.bin");
        let mut smc = vec![0u8; raw.len()];
        smc_bytes_from_dump(&raw, &mut smc);
        let mut regs = BTreeMap::new();
        let mut fuses = BTreeMap::new();
        if let Ok(t) = std::fs::read_to_string(format!("{dir}/smc-regs.txt")) {
            for l in t.lines() {
                let f: Vec<&str> = l.split_whitespace().collect();
                if let [name, addr, val] = f[..] {
                    let (Some(a), Some(v)) = (hex(addr), hex(val)) else {
                        continue;
                    };
                    if name == "efuse" {
                        fuses.insert(a, v);
                    } else {
                        regs.insert(name.to_string(), v);
                    }
                }
            }
        }
        let start = header["dump_start"];
        Self {
            header,
            smc,
            start,
            regs,
            fuses,
        }
    }

    /// `len` bytes de la tabla `name` (puntero de la cabecera), si están en el volcado.
    fn table(&self, name: &str, len: usize) -> Option<&[u8]> {
        let at = self.header.get(name)?.checked_sub(self.start)? as usize;
        self.smc.get(at..at + len)
    }
}

fn facts_scratch4(path: Option<&String>) -> Option<u32> {
    if let Some(v) = std::env::var("BIOS_SCRATCH_4").ok().and_then(|v| hex(&v)) {
        return Some(v);
    }
    let text = std::fs::read_to_string(path?).ok()?;
    text.lines()
        .find_map(|l| l.strip_prefix("reg.BIOS_SCRATCH_4="))
        .and_then(hex)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(rom), Some(dir)) = (args.first(), args.get(1)) else {
        eprintln!("uso: pp-tables <rom> <dir-del-smcdump> [facts.txt]");
        std::process::exit(2);
    };
    let image = std::fs::read(rom).expect("no pude leer la ROM");
    let bios = AtomBios::new(&image).unwrap();
    let pp = PowerPlay::new(&bios).unwrap();
    let dump = Dump::read(dir);
    let mut scratch = vec![0u32; 5 * 1024];
    let mut it = Interpreter::new(&image, &mut scratch).unwrap();
    let mut bad = 0;

    // ---- Tiempos de memoria.
    let sclk: Vec<u32> = DepTable::sclk(&pp, &|_| Some(0))
        .unwrap()
        .dpm_clocks()
        .collect();
    let mclk: Vec<u32> = DepTable::mclk(&pp, &|_| Some(0))
        .unwrap()
        .dpm_clocks()
        .collect();
    println!(
        "MCArbDramTimingTable: {} niveles de sclk x {} de mclk",
        sclk.len(),
        mclk.len()
    );
    match (
        facts_scratch4(args.get(2)),
        dump.table("mcArbDramTimingTable", TABLE_SIZE),
    ) {
        (None, _) => println!("  sin BIOS_SCRATCH_4 (pásale facts.txt): no sé qué memoria hay"),
        (_, None) => println!("  el volcado no trae la tabla"),
        (Some(s4), Some(t)) => {
            println!("  BIOS_SCRATCH_4 {s4:#010x} (módulo {})", (s4 >> 16) & 0xff);
            let mut diff = 0;
            for (i, &s) in sclk.iter().enumerate() {
                for (j, &m) in mclk.iter().enumerate() {
                    let ours = arb_entry(&mut it, s4, s, m).unwrap();
                    let o = ArbEntry::offset(i, j);
                    let theirs = ArbEntry::from_smc(t[o..o + ENTRY_SIZE].try_into().unwrap());
                    if ours != theirs {
                        diff += 1;
                        println!(
                            "  [{i}][{j}] {} / {} MHz: Rust {ours:x?} SMC {theirs:x?}",
                            s / 100,
                            m / 100
                        );
                    }
                }
            }
            println!("  {} entradas, {diff} distintas", sclk.len() * mclk.len());
            bad += diff;
        }
    }

    // ---- Ventilador.
    println!("\nFanTable:");
    if let Some(t) = dump.table("FanTable", FAN_TABLE_SIZE) {
        let theirs = SmcFanTable::from_smc(t.try_into().unwrap());
        let reference = core_reference_clock(&bios).unwrap();
        let hw = if let (Some(fdo), Some(tc)) = (
            dump.regs.get("CG_FDO_CTRL1"),
            dump.regs.get("CG_MULT_THERMAL_CTRL"),
        ) {
            FanHardware {
                duty100: fdo & 0xff,
                temp_sel: ((tc >> 20) & 0xff) as u8,
                xclk: xclk(
                    reference,
                    dump.regs.get("CG_CLKPIN_CNTL").copied().unwrap_or(0),
                    dump.regs.get("CG_CLKPIN_CNTL_2").copied().unwrap_or(0),
                ),
            }
        } else {
            // Volcado sin smc-regs.txt: los valores del hardware se toman de la tabla.
            println!("  (sin smc-regs.txt: duty100, sensor y xclk tomados del SMC)");
            FanHardware {
                duty100: theirs.fdo_max as u32,
                temp_sel: theirs.temp_src,
                xclk: theirs.refresh_period * 1600 / 100_000,
            }
        };
        println!("  hardware: {hw:?}");
        match fan_table(&pp, &hw).unwrap() {
            None => println!("  amdgpu no carga la tabla en esta tarjeta"),
            Some(mut ours) => {
                // El firmware escribe estos tres mientras corre.
                ours.temp_curr = theirs.temp_curr;
                ours.slope_curr = theirs.slope_curr;
                ours.pwm_curr = theirs.pwm_curr;
                if ours == theirs {
                    println!("  igual: {ours:?}");
                } else {
                    bad += 1;
                    println!("  Rust {ours:?}\n  SMC  {theirs:?}");
                }
            }
        }
    } else {
        println!("  el volcado no trae la tabla");
    }

    // ---- Voltajes de fuga.
    println!("\nEVV (voltajes de fuga):");
    if dump.fuses.is_empty() {
        println!("  sin fusibles en el volcado (smc-regs.txt): se salta");
    } else {
        let fuses = |a: u32| dump.fuses.get(&a).copied();
        let mut out = [Leakage::default(); 8];
        let n = evv_voltages(&pp, &mut it, &fuses, &mut out).unwrap();
        // Lo que puso amdgpu: MinVoltage de cada nivel de sclk que usa un ID.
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
        let gfx = dump.table("DpmTable", dpm_table::SIZE);
        for l in &out[..n] {
            let smc = gfx.and_then(|d| {
                let i = levels
                    .iter()
                    .position(|x| lookup[usize::from(x.vddc_index)] == l.id)?;
                let o = dpm_table::GRAPHICS_LEVEL + i * dpm_table::GRAPHICS_LEVEL_SIZE;
                let v = u32::from_be_bytes(d[o..o + 4].try_into().unwrap());
                Some(((v & 0x7fff) / 4) as u16)
            });
            let ok = smc == Some(l.mv);
            bad += usize::from(!ok);
            println!(
                "  {:#06x} a {} MHz: Rust {} mV, SMC {:?} mV {}",
                l.id,
                l.sclk / 100,
                l.mv,
                smc,
                if ok { "igual" } else { "DIFIERE" }
            );
        }
    }

    println!("\n{bad} diferencia(s)");
    std::process::exit(i32::from(bad > 0));
}
