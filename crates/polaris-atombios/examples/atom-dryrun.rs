// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Ejecuta ASIC_Init (u otra tabla) contra una tarjeta simulada, sin hardware.
//! Los registros guardan lo que se escribe y leen 0 al principio. Los pares índice/dato
//! del SMC (`SMC_IND_INDEX_n`/`DATA_n`, 0x80..0x97) se simulan como memoria aparte.
//! Muestra cuántas lecturas y escrituras haría la VBIOS y dónde se queda esperando al
//! hardware: un bit de estado que la simulación nunca pone.
//!     cargo run -p polaris-atombios --example atom-dryrun -- [rom] [tabla]
use std::collections::BTreeMap;

use polaris_atombios::atom::{Card, Interpreter};

#[derive(Default)]
struct Sim {
    regs: BTreeMap<u32, u32>,
    smc: BTreeMap<u32, u32>,
    last_read: (u32, u32),
    reads: u64,
    writes: u64,
    delay_us: u64,
    first: Vec<(char, u32, u32)>,
}

impl Card for Sim {
    fn reg_read(&mut self, reg: u32) -> u32 {
        self.reads += 1;
        let v = match reg {
            0x80..=0x97 if reg % 2 == 1 => {
                let idx = *self.regs.get(&(reg - 1)).unwrap_or(&0);
                *self.smc.get(&idx).unwrap_or(&0)
            }
            _ => *self.regs.get(&reg).unwrap_or(&0),
        };
        self.last_read = (reg, v);
        if self.first.len() < 40 {
            self.first.push(('R', reg, v));
        }
        v
    }
    fn reg_write(&mut self, reg: u32, v: u32) {
        self.writes += 1;
        match reg {
            0x80..=0x97 if reg % 2 == 1 => {
                let idx = *self.regs.get(&(reg - 1)).unwrap_or(&0);
                self.smc.insert(idx, v);
            }
            _ => {
                self.regs.insert(reg, v);
            }
        }
        if self.first.len() < 40 {
            self.first.push(('W', reg, v));
        }
    }
    fn delay_us(&mut self, us: u32) {
        self.delay_us += u64::from(us);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args
        .first()
        .cloned()
        .unwrap_or_else(|| "target/vbios/polaris.rom".into());
    let image = std::fs::read(&path).expect("no pude leer la ROM");
    let mut scratch = vec![0u32; 5 * 1024];
    let mut it = Interpreter::new(&image, &mut scratch).expect("ROM inválida");
    it.max_ops = 2_000_000;
    let mut sim = Sim::default();
    let r = match args.get(1) {
        Some(t) => it.execute_table(&mut sim, t.parse().unwrap(), &mut [0u32; 16]),
        None => it.asic_init(&mut sim),
    };
    println!("resultado: {r:?}");
    let r = r.map(|_| ());
    println!(
        "lecturas {}, escrituras {}, registros tocados {}, esperas {} us",
        sim.reads,
        sim.writes,
        sim.regs.len(),
        sim.delay_us
    );
    println!("avisos: {:?}", it.warnings);
    println!(
        "última lectura: reg {:#07x} (byte {:#07x}) = {:#010x}, SMC {} direcciones",
        sim.last_read.0,
        sim.last_read.0 * 4,
        sim.last_read.1,
        sim.smc.len()
    );
    if let polaris_atombios::atom::ExecError::TooManyOps(at) = r.unwrap_err() {
        let tables: Vec<(u8, usize)> = (0..polaris_atombios::atom::COMMAND_TABLES)
            .filter_map(|i| Some((i, it.table_offset(i).ok().filter(|&b| b != 0)?)))
            .collect();
        let inside = tables
            .iter()
            .filter(|&&(_, b)| b <= at)
            .max_by_key(|&&(_, b)| b);
        println!("se quedó en {at:#06x}, dentro de la tabla {inside:?}");
    }
    for (k, reg, v) in &sim.first {
        println!("  {k} {:#07x} (byte {:#07x}) = {v:#010x}", reg, reg * 4);
    }
}
