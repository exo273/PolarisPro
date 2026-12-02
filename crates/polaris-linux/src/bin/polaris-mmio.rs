// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
//! Fase 3.1: lee registros de estado de cada Polaris por el BAR de MMIO (solo lectura)
//! y los compara con lo que lee amdgpu por debugfs.
//!
//!     sudo ./polaris-mmio            # en el Linux live, con amdgpu cargado
//!
//! Sale con 1 si un registro estable difiere entre Rust y amdgpu.

use std::path::Path;

use polaris_linux::{find_polaris, DebugfsRegs, MmioMap};
use polaris_pro_core::RegisterWindow;
use polaris_regs::{bif_5_0, byte_offset, gfx_8_0, gmc_8_1, oss_3_0};

/// (bloque, nombre, offset en dwords, estable). Los "estables" no cambian mientras la
/// tarjeta funciona (memoria, straps, configuración): deben dar igual por las dos vías.
const REGS: &[(&str, &str, u32, bool)] = &[
    ("gmc_8_1", "MC_SEQ_MISC0", gmc_8_1::mm::MC_SEQ_MISC0, true),
    ("gmc_8_1", "MC_ARB_RAMCFG", gmc_8_1::mm::MC_ARB_RAMCFG, true),
    (
        "gmc_8_1",
        "MC_SHARED_CHMAP",
        gmc_8_1::mm::MC_SHARED_CHMAP,
        true,
    ),
    (
        "gmc_8_1",
        "MC_VM_FB_LOCATION",
        gmc_8_1::mm::MC_VM_FB_LOCATION,
        true,
    ),
    (
        "bif_5_0",
        "CONFIG_MEMSIZE",
        bif_5_0::mm::CONFIG_MEMSIZE,
        true,
    ),
    (
        "bif_5_0",
        "BIOS_SCRATCH_4",
        bif_5_0::mm::BIOS_SCRATCH_4,
        true,
    ),
    (
        "gfx_8_0",
        "GB_ADDR_CONFIG",
        gfx_8_0::mm::GB_ADDR_CONFIG,
        true,
    ),
    (
        "oss_3_0",
        "CC_DRM_ID_STRAPS",
        oss_3_0::mm::CC_DRM_ID_STRAPS,
        true,
    ),
    ("gfx_8_0", "GRBM_STATUS", gfx_8_0::mm::GRBM_STATUS, false),
    ("gfx_8_0", "GRBM_STATUS2", gfx_8_0::mm::GRBM_STATUS2, false),
    ("gfx_8_0", "CP_STAT", gfx_8_0::mm::CP_STAT, false),
    ("gfx_8_0", "RLC_STAT", gfx_8_0::mm::RLC_STAT, false),
    ("oss_3_0", "SRBM_STATUS", oss_3_0::mm::SRBM_STATUS, false),
    ("oss_3_0", "SRBM_STATUS2", oss_3_0::mm::SRBM_STATUS2, false),
    (
        "oss_3_0",
        "SDMA0_STATUS_REG",
        oss_3_0::mm::SDMA0_STATUS_REG,
        false,
    ),
    (
        "oss_3_0",
        "SDMA1_STATUS_REG",
        oss_3_0::mm::SDMA1_STATUS_REG,
        false,
    ),
];

fn main() {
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
        for &(block, name, dword, stable) in REGS {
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
    }
    println!("\n{failed} problema(s)");
    std::process::exit(i32::from(failed > 0));
}
