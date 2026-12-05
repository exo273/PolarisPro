// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 4 (sin VFIO): copia las tablas que amdgpu escribió en la RAM del SMC.
//!
//!     sudo ./polaris-smcdump <dir>   # con amdgpu cargado
//!
//! Lee `SMU74_Firmware_Header` en 0x20000 (smu74.h) y luego, por `amdgpu_regs_smc`
//! (amdgpu hace el acceso con su bloqueo), desde la primera tabla hasta `SMC_RAM_END`.
//! No copia el código del firmware: solo la zona de datos donde están DpmTable,
//! SoftRegisters, FanTable, mcRegisterTable, mcArbDramTimingTable, PmFuseTable...
//!
//! Escribe `<dir>/<bdf>/smc-header.txt` (cada puntero) y `smc-tables.bin` (bytes tal
//! cual, con la dirección de inicio en `smc-header.txt`). Además guarda en
//! `smc-regs.txt` los fusibles del SMU (`SMU_EFUSE_*`, con los que la VBIOS calcula los
//! voltajes de fuga) y los registros que amdgpu lee para la tabla del ventilador. Es lo que amdgpu calculó a
//! partir de la VBIOS: la fase 4 lo arma en Rust y lo compara sin hardware.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use polaris_linux::{find_polaris, DebugfsRegs};
use polaris_regs::smu_7_1_3;

const HEADER: u32 = 0x2_0000;
const SMC_RAM_END: u32 = 0x4_0000;

/// Campos de `SMU74_Firmware_Header`, en orden (dwords).
const FIELDS: &[&str] = &[
    "Digest0",
    "Digest1",
    "Digest2",
    "Digest3",
    "Digest4",
    "Version",
    "HeaderSize",
    "Flags",
    "EntryPoint",
    "CodeSize",
    "ImageSize",
    "Rtos",
    "SoftRegisters",
    "DpmTable",
    "FanTable",
    "CacConfigTable",
    "CacStatusTable",
    "mcRegisterTable",
    "mcArbDramTimingTable",
    "PmFuseTable",
    "Globals",
    "ClockStretcherTable",
    "VftTable",
    "Reserved1",
    "AvfsTable",
    "AvfsCksOffGbvTable",
    "AvfsMeanNSigma",
    "AvfsSclkOffsetTable",
];

/// Punteros a tablas de datos (los que sirven para elegir dónde empezar a copiar).
const TABLES: &[&str] = &[
    "SoftRegisters",
    "DpmTable",
    "FanTable",
    "CacConfigTable",
    "mcRegisterTable",
    "mcArbDramTimingTable",
    "PmFuseTable",
    "ClockStretcherTable",
    "AvfsTable",
];

/// Registros SMC que amdgpu lee para armar tablas, además de las tablas mismas.
const SMC_REGS: &[(&str, u32)] = &[
    ("CG_FDO_CTRL1", smu_7_1_3::ix::CG_FDO_CTRL1),
    ("CG_MULT_THERMAL_CTRL", smu_7_1_3::ix::CG_MULT_THERMAL_CTRL),
    ("CG_CLKPIN_CNTL", smu_7_1_3::ix::CG_CLKPIN_CNTL),
    ("CG_CLKPIN_CNTL_2", smu_7_1_3::ix::CG_CLKPIN_CNTL_2),
];
/// `SMU_EFUSE_0` y los 128 dwords siguientes (0xc0100000..0xc01001fc).
const EFUSE_FIRST: u32 = smu_7_1_3::ix::SMU_EFUSE_0;
const EFUSE_DWORDS: u32 = 128;

/// `smc-regs.txt`: una línea `nombre dirección valor` por registro.
fn smc_regs(smc: &DebugfsRegs) -> Result<String, String> {
    let mut text = String::new();
    for (name, addr) in SMC_REGS {
        let v = smc.read32(*addr).map_err(|e| format!("{name}: {e}"))?;
        let _ = writeln!(text, "{name} {addr:#010x} {v:#010x}");
    }
    for i in 0..EFUSE_DWORDS {
        let addr = EFUSE_FIRST + 4 * i;
        let v = smc
            .read32(addr)
            .map_err(|e| format!("efuse {addr:#x}: {e}"))?;
        let _ = writeln!(text, "efuse {addr:#010x} {v:#010x}");
    }
    Ok(text)
}

fn main() {
    let Some(dir) = std::env::args().nth(1).map(PathBuf::from) else {
        eprintln!("uso: polaris-smcdump <dir-salida>");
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
        let smc = match DebugfsRegs::open_named(debugfs, dev, "amdgpu_regs_smc") {
            Ok(s) => s,
            Err(e) => {
                println!("   sin amdgpu_regs_smc: {e}");
                failed += 1;
                continue;
            }
        };
        let mut header = Vec::new();
        let mut text = String::new();
        for (i, name) in FIELDS.iter().enumerate() {
            let addr = HEADER + 4 * i as u32;
            match smc.read32(addr) {
                Ok(v) => {
                    header.push((*name, v));
                    let _ = writeln!(text, "{name} {v:#010x}");
                }
                Err(e) => {
                    println!("   no pude leer {name} ({addr:#x}): {e}");
                    failed += 1;
                    break;
                }
            }
        }
        // Inicio: la tabla más baja que caiga dentro de la RAM del SMC.
        let start = header
            .iter()
            .filter(|(n, v)| TABLES.contains(n) && (HEADER..SMC_RAM_END).contains(v))
            .map(|&(_, v)| v & !3)
            .min();
        let Some(start) = start else {
            println!("   la cabecera no tiene punteros válidos; ¿SMC sin iniciar?");
            failed += 1;
            continue;
        };
        let _ = writeln!(text, "dump_start {start:#010x}");
        let _ = writeln!(text, "dump_end {SMC_RAM_END:#010x}");
        let mut bytes = Vec::with_capacity((SMC_RAM_END - start) as usize);
        let mut ok = true;
        for addr in (start..SMC_RAM_END).step_by(4) {
            match smc.read32(addr) {
                Ok(v) => bytes.extend_from_slice(&v.to_le_bytes()),
                Err(e) => {
                    println!("   lectura cortada en {addr:#x}: {e}");
                    ok = false;
                    break;
                }
            }
        }
        failed += u32::from(!ok);
        let regs = smc_regs(&smc).unwrap_or_else(|e| {
            println!("   registros SMC: {e}");
            failed += 1;
            String::new()
        });
        let out = dir.join(dev.bdf.replace(':', "-"));
        let saved = std::fs::create_dir_all(&out)
            .and_then(|()| std::fs::write(out.join("smc-header.txt"), &text))
            .and_then(|()| std::fs::write(out.join("smc-tables.bin"), &bytes))
            .and_then(|()| std::fs::write(out.join("smc-regs.txt"), &regs));
        match saved {
            Ok(()) => println!(
                "   {} bytes desde {start:#x} en {}",
                bytes.len(),
                out.display()
            ),
            Err(e) => {
                println!("   no pude guardar en {}: {e}", out.display());
                failed += 1;
            }
        }
        for (n, v) in header.iter().filter(|(n, _)| TABLES.contains(n)) {
            println!("   {n:<22} {v:#010x}");
        }
    }
    if seen == 0 {
        eprintln!("Ninguna Polaris con amdgpu");
        std::process::exit(2);
    }
    println!("\n{failed} problema(s)");
    std::process::exit(i32::from(failed > 0));
}
