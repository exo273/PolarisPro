// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 3.1: lee registros de estado de cada Polaris por el BAR de MMIO (solo lectura)
//! y los compara con lo que lee amdgpu por debugfs.
//!
//!     sudo ./polaris-mmio                      # en el Linux live, con amdgpu cargado
//!     sudo ./polaris-mmio --save esperados.txt # además guarda los valores estables
//!
//! El archivo de `--save` lo usa `polaris-vfio` (fase 3.3), sin amdgpu.
//! Sale con 1 si un registro estable difiere entre Rust y amdgpu.

use std::path::Path;

use polaris_linux::{find_polaris, format_expected, DebugfsRegs, MmioMap, REGS, SMC_VERSION_KEY};
use polaris_pro_core::RegisterWindow;
use polaris_regs::byte_offset;

/// Fase 3.2: registros indirectos (SMC y PCIE) leídos por amdgpu, que hace el acceso
/// índice/dato con su propio bloqueo. Se decodifican con polaris-regs y se comparan con
/// otras vías del kernel (hwmon, sysfs). Rust no escribe el índice mientras amdgpu está
/// cargado: los dos usarían el mismo par sin coordinarse. Eso llega en la fase 3.3.
/// Devuelve los problemas y la versión de la cabecera del SMC.
fn indirect(dev: &polaris_linux::PciDevice) -> (u32, Option<u32>) {
    use polaris_linux::{ctf_temp_celsius, parse_link_speed, pcie_rate_gts, SMC_FW_HEADER_VERSION};
    use polaris_regs::{bif_5_0, smu_7_1_3};
    let debugfs = Path::new("/sys/kernel/debug");
    println!("\n   -- indirectos (fase 3.2, leídos por amdgpu)");
    let (smc, pcie) = match (
        DebugfsRegs::open_named(debugfs, dev, "amdgpu_regs_smc"),
        DebugfsRegs::open_named(debugfs, dev, "amdgpu_regs_pcie"),
    ) {
        (Ok(s), Ok(p)) => (s, p),
        (s, p) => {
            println!("   sin debugfs SMC/PCIE: {:?} {:?}", s.err(), p.err());
            return (1, None);
        }
    };
    let mut failed = 0;
    let show = |name: &str, addr: u32, v: Result<u32, std::io::Error>| {
        match &v {
            Ok(x) => println!("   {name:<24} {addr:#010x} {x:#010x}"),
            Err(e) => println!("   {name:<24} {addr:#010x} error: {e}"),
        }
        v.ok()
    };

    // Temperatura: SMC CG_MULT_THERMAL_STATUS contra hwmon (cambia; tolerancia 3 °C).
    let thermal = show(
        "CG_MULT_THERMAL_STATUS",
        smu_7_1_3::ix::CG_MULT_THERMAL_STATUS,
        smc.read32(smu_7_1_3::ix::CG_MULT_THERMAL_STATUS),
    );
    let hwmon = std::fs::read_dir(dev.path.join("hwmon"))
        .ok()
        .and_then(|mut d| {
            let dir = d.next()?.ok()?.path();
            std::fs::read_to_string(dir.join("temp1_input"))
                .ok()?
                .trim()
                .parse::<u32>()
                .ok()
        });
    match (thermal.and_then(ctf_temp_celsius), hwmon) {
        (Some(ours), Some(milli)) => {
            let theirs = milli / 1000;
            let ok = ours.abs_diff(theirs) <= 3;
            failed += u32::from(!ok);
            println!(
                "     temperatura: {ours} °C (registro) / {theirs} °C (hwmon)  {}",
                if ok { "igual" } else { "DIFIERE" }
            );
        }
        (t, h) => println!("     temperatura: registro {t:?}, hwmon {h:?}"),
    }

    // PCIe: velocidad del enlace contra current_link_speed de sysfs.
    let speed = show(
        "PCIE_LC_SPEED_CNTL",
        bif_5_0::ix::PCIE_LC_SPEED_CNTL,
        pcie.read32(bif_5_0::ix::PCIE_LC_SPEED_CNTL),
    );
    let sysfs = std::fs::read_to_string(dev.path.join("current_link_speed")).ok();
    match (
        speed.and_then(pcie_rate_gts),
        sysfs.as_deref().and_then(parse_link_speed),
    ) {
        (Some(ours), Some(theirs)) => {
            let ok = ours == theirs;
            failed += u32::from(!ok);
            println!(
                "     enlace PCIe: {ours} GT/s (registro) / {theirs} GT/s (sysfs)  {}",
                if ok { "igual" } else { "DIFIERE" }
            );
        }
        (r, s) => println!("     enlace PCIe: registro {r:?}, sysfs {s:?}"),
    }

    // Informativos: versión de la cabecera del firmware del SMC y su contador de programa.
    let fw = show(
        "SMU7 header.Version",
        SMC_FW_HEADER_VERSION,
        smc.read32(SMC_FW_HEADER_VERSION),
    );
    if let Ok(info) = std::fs::read_to_string(
        polaris_linux::dri_dir(debugfs, dev)
            .map(|d| d.join("amdgpu_firmware_info"))
            .unwrap_or_default(),
    ) {
        if let Some(line) = info.lines().find(|l| l.starts_with("SMC ")) {
            println!("     amdgpu_firmware_info: {line}  (registro {fw:#x?})");
        }
    }
    show(
        "SMC_PC_C",
        smu_7_1_3::ix::SMC_PC_C,
        smc.read32(smu_7_1_3::ix::SMC_PC_C),
    );
    (failed, fw)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let save = args
        .iter()
        .position(|a| a == "--save")
        .and_then(|i| args.get(i + 1).cloned());
    let mut saved = String::new();
    let devices = match find_polaris(Path::new("/sys/bus/pci/devices")) {
        Ok(d) if !d.is_empty() => d,
        Ok(_) => {
            eprintln!("No encontré ninguna Polaris");
            std::process::exit(2);
        }
        Err(e) => {
            eprintln!("No pude leer /sys/bus/pci/devices: {e}");
            std::process::exit(2);
        }
    };
    let mut failed = 0;
    for dev in &devices {
        println!(
            "== {} (1002:{:04x}), driver {}",
            dev.bdf,
            dev.device,
            dev.driver.as_deref().unwrap_or("ninguno")
        );
        let map = match MmioMap::open(dev) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("   no pude mapear resource5: {e} (¿root?)");
                failed += 1;
                continue;
            }
        };
        println!("   BAR5: {} KiB, mapeado solo lectura", map.len() / 1024);
        let window = RegisterWindow::new(&map, map.len() as u32);
        let debugfs = DebugfsRegs::open(Path::new("/sys/kernel/debug"), dev);
        if let Err(e) = &debugfs {
            println!("   (sin debugfs de amdgpu: {e}; solo muestro lo que lee Rust)");
        }
        println!(
            "   {:<18} {:>8} {:>12} {:>12}",
            "registro", "offset", "Rust", "amdgpu"
        );
        let mut stable_values = Vec::new();
        for r in REGS {
            let (block, name, dword, stable) = (r.block, r.name, r.dword, r.stable);
            let ours = match window.read(byte_offset(dword)) {
                Ok(v) => v,
                Err(e) => {
                    println!(
                        "   {name:<18} {:>#8x} fuera del BAR: {e:?}",
                        byte_offset(dword)
                    );
                    continue;
                }
            };
            if stable {
                stable_values.push((name, ours));
            }
            let theirs = debugfs
                .as_ref()
                .ok()
                .and_then(|d| d.read32(byte_offset(dword)).ok());
            let verdict = match (theirs, stable) {
                (Some(t), true) if t != ours => {
                    failed += 1;
                    "DIFIERE"
                }
                (Some(_), true) => "igual",
                (Some(t), false) if t != ours => "cambia (estado)",
                (Some(_), false) => "igual",
                (None, _) => "",
            };
            let theirs = theirs.map_or("-".to_string(), |t| format!("{t:#010x}"));
            println!(
                "   {name:<18} {:>#8x} {:>12} {theirs:>12}  {verdict}  [{block}]",
                byte_offset(dword),
                format!("{ours:#010x}")
            );
        }
        let (f, fw) = indirect(dev);
        failed += f;
        if let Some(v) = fw {
            stable_values.push((SMC_VERSION_KEY, v));
        }
        saved += &format_expected(&dev.bdf, &stable_values);
    }
    if let Some(path) = save {
        match std::fs::write(&path, &saved) {
            Ok(()) => println!("\nesperados guardados en {path}"),
            Err(e) => {
                eprintln!("no pude escribir {path}: {e}");
                failed += 1;
            }
        }
    }
    println!("\n{failed} problema(s)");
    std::process::exit(i32::from(failed > 0));
}
