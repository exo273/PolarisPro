// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Decodifica todas las tablas de comandos de una VBIOS sin ejecutarlas.
//!     cargo run -p polaris-atombios --example atom-walk -- target/vbios/polaris.rom
use polaris_atombios::atom::{decode, Interpreter, COMMAND_TABLES};

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/vbios/polaris.rom".into());
    let image = std::fs::read(&path).expect("no pude leer la ROM");
    let mut scratch = vec![0u32; 5 * 1024];
    let it = Interpreter::new(&image, &mut scratch).expect("ROM inválida");
    let (mut tables, mut bad, mut ops) = (0, 0, 0u128);
    for idx in 0..COMMAND_TABLES {
        let base = it.table_offset(idx).unwrap();
        if base == 0 {
            continue;
        }
        tables += 1;
        let info = decode::table_info(it.rom(), base).unwrap();
        match decode::walk(it.rom(), base) {
            Ok(w) => {
                ops |= w.opcodes;
                let calls: Vec<u32> = (0..128).filter(|i| w.calls >> i & 1 == 1).collect();
                let flag = if w.bad_jumps > 0 || w.unimplemented > 0 {
                    "  <-- revisar"
                } else {
                    ""
                };
                if w.bad_jumps > 0 || w.unimplemented > 0 {
                    bad += 1;
                }
                println!("tabla {idx:2} @{base:#06x} {:5} B ws={:2} ps={:2}: {:4} instr, {} EOT, saltos malos {}, no impl {}, llama {calls:?}{flag}",
                    info.size, info.ws, info.ps, w.insns, w.eots, w.bad_jumps, w.unimplemented);
            }
            Err(e) => {
                bad += 1;
                println!("tabla {idx:2} @{base:#06x} {:5} B: ERROR {e:?}", info.size);
            }
        }
    }
    let used: Vec<u32> = (0..128).filter(|i| ops >> i & 1 == 1).collect();
    println!("\n{tables} tablas, {bad} con problemas; opcodes usados: {used:?}");
    std::process::exit(i32::from(bad > 0));
}
