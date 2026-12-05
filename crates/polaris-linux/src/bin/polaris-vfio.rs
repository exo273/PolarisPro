// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 3.3: lee la Polaris por VFIO, con amdgpu ya fuera, y compara con lo que se
//! guardó antes con amdgpu cargado (`polaris-mmio --save`).
//!
//!     sudo ./polaris-vfio --expect esperados.txt
//!
//! Lee el espacio de configuración, los registros estables por el BAR 5 y, ahora que
//! nadie más usa los pares índice/dato, el SMC y el PCIE directamente desde Rust.
//! Solo escribe los registros índice (`SMC_IND_INDEX_11`, `PCIE_INDEX`).
//! Sale con 1 si algo difiere.
//!
//! Con `--pasos <archivo>` anota cada paso antes de darlo y lo baja al disco (fsync).
//! Si la máquina entera se cuelga, la última línea dice dónde.

use std::io::Write;
use std::path::Path;
use std::sync::OnceLock;

static STEPS: OnceLock<std::fs::File> = OnceLock::new();

/// Anota un paso en pantalla y, si hay `--pasos`, en el archivo ya sincronizado.
fn paso(what: &str) {
    println!("   [paso] {what}");
    if let Some(mut f) = STEPS.get() {
        let _ = writeln!(f, "{what}");
        let _ = f.sync_all();
    }
}

use polaris_linux::vfio::{VfioDevice, REGION_CONFIG, REGION_ROM};
use polaris_linux::{
    ctf_temp_celsius, find_polaris, parse_expected, parse_link_speed, pcie_rate_gts, PciDevice,
    PCIE_DATA, PCIE_INDEX, REGS, SMC_DATA, SMC_FW_HEADER_VERSION, SMC_INDEX, SMC_VERSION_KEY,
};
use polaris_pro_core::{Indirect, RegisterWindow};
use polaris_regs::{bif_5_0, byte_offset, smu_7_1_3};

fn check_card(dev: &PciDevice, expected: &[(String, u32)]) -> u32 {
    let mut failed = 0;
    paso(&format!("{}: abrir por VFIO", dev.bdf));
    let vfio = match VfioDevice::open_traced(dev, &mut |s| paso(&format!("  {s}"))) {
        Ok(v) => v,
        Err(e) => {
            println!("   no pude abrir por VFIO: {e}");
            return 1;
        }
    };
    println!(
        "   abierto por VFIO ({})",
        if vfio.noiommu {
            "modo sin IOMMU"
        } else {
            "con IOMMU"
        }
    );

    // Espacio de configuración: vendor/device deben ser los de sysfs.
    paso("leer espacio de configuración");
    match vfio.region(REGION_CONFIG).and_then(|r| vfio.read32(&r, 0)) {
        Ok(id) => {
            let ok = id == (u32::from(dev.device) << 16 | 0x1002);
            failed += u32::from(!ok);
            println!(
                "   config: {:04x}:{:04x}  {}",
                id & 0xffff,
                id >> 16,
                if ok { "igual que sysfs" } else { "DIFIERE" }
            );
        }
        Err(e) => {
            println!("   config: error {e}");
            failed += 1;
        }
    }
    // ROM: solo se mira la firma 55 AA (informativo; puede no estar expuesta).
    paso("leer firma de la ROM");
    match vfio.region(REGION_ROM) {
        Ok(r) if r.size > 0 => {
            let mut sig = [0u8; 2];
            let s = vfio.read(&r, 0, &mut sig);
            println!(
                "   ROM: {} KiB, firma {:02x?} {}",
                r.size / 1024,
                sig,
                if s.is_ok() && sig == [0x55, 0xaa] {
                    "ok"
                } else {
                    "(informativo)"
                }
            );
        }
        _ => println!("   ROM: no expuesta (informativo)"),
    }

    paso("mapear BAR5");
    let bar = match vfio.map_bar5() {
        Ok(b) => b,
        Err(e) => {
            println!("   no pude mapear BAR5: {e}");
            return failed + 1;
        }
    };
    println!("   BAR5: {} KiB mapeado", bar.len() / 1024);
    let window = RegisterWindow::new(&bar, bar.len() as u32);
    let want = |name: &str| expected.iter().find(|(n, _)| n == name).map(|e| e.1);
    if expected.is_empty() {
        println!("   (sin valores esperados para {}; solo muestro)", dev.bdf);
    }
    println!("   {:<20} {:>12} {:>12}", "registro", "VFIO", "con amdgpu");
    paso("leer registros estables por BAR5");
    for r in REGS.iter().filter(|r| r.stable) {
        let ours = window.read(byte_offset(r.dword));
        let w = want(r.name);
        let verdict = match (&ours, w) {
            (Ok(o), Some(t)) if *o == t => "igual",
            (Ok(_), Some(_)) | (Err(_), _) => {
                failed += 1;
                "DIFIERE"
            }
            (Ok(_), None) => "",
        };
        let ours = ours.map_or("error".into(), |o| format!("{o:#010x}"));
        let w = w.map_or("-".into(), |t| format!("{t:#010x}"));
        println!("   {:<20} {ours:>12} {w:>12}  {verdict}", r.name);
    }

    // Indirectos, ahora desde Rust: amdgpu ya no usa los pares índice/dato.
    println!("\n   -- indirectos desde Rust (SMC_IND_INDEX_11, PCIE_INDEX)");
    paso("leer SMC y PCIE por índice/dato");
    let smc = Indirect::new(&window, SMC_INDEX, SMC_DATA, false);
    let pcie = Indirect::new(&window, PCIE_INDEX, PCIE_DATA, true);
    match (smc.read(SMC_FW_HEADER_VERSION), want(SMC_VERSION_KEY)) {
        (Ok(v), Some(t)) => {
            let ok = v == t;
            failed += u32::from(!ok);
            println!(
                "   SMU7 header.Version  {v:#010x} {t:#010x}  {}",
                if ok { "igual" } else { "DIFIERE" }
            );
        }
        (v, t) => println!("   SMU7 header.Version  {v:?} (esperado {t:?})"),
    }
    match smc
        .read(smu_7_1_3::ix::CG_MULT_THERMAL_STATUS)
        .ok()
        .and_then(ctf_temp_celsius)
    {
        Some(t) => {
            let ok = (10..=100).contains(&t);
            failed += u32::from(!ok);
            println!(
                "   temperatura          {t} °C  {}",
                if ok { "razonable" } else { "RARA" }
            );
        }
        None => {
            failed += 1;
            println!("   temperatura          no se pudo leer");
        }
    }
    let sysfs = std::fs::read_to_string(dev.path.join("current_link_speed")).ok();
    match (
        pcie.read(bif_5_0::ix::PCIE_LC_SPEED_CNTL)
            .ok()
            .and_then(pcie_rate_gts),
        sysfs.as_deref().and_then(parse_link_speed),
    ) {
        (Some(o), Some(t)) => {
            let ok = o == t;
            failed += u32::from(!ok);
            println!(
                "   enlace PCIe          {o} GT/s (registro) / {t} GT/s (sysfs)  {}",
                if ok { "igual" } else { "DIFIERE" }
            );
        }
        (o, t) => println!("   enlace PCIe          registro {o:?}, sysfs {t:?}"),
    }
    paso("fin de la tarjeta");
    failed
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let expected_text = args
        .iter()
        .position(|a| a == "--expect")
        .and_then(|i| args.get(i + 1))
        .map(|p| std::fs::read_to_string(p).unwrap_or_else(|e| panic!("no pude leer {p}: {e}")))
        .unwrap_or_default();
    if let Some(p) = args
        .iter()
        .position(|a| a == "--pasos")
        .and_then(|i| args.get(i + 1))
    {
        match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
        {
            Ok(f) => {
                let _ = STEPS.set(f);
            }
            Err(e) => eprintln!("no pude abrir {p}: {e}"),
        }
    }
    let devices = match find_polaris(Path::new("/sys/bus/pci/devices")) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("No pude leer /sys/bus/pci/devices: {e}");
            std::process::exit(2);
        }
    };
    let mut failed = 0;
    let mut seen = 0;
    for dev in devices
        .iter()
        .filter(|d| d.driver.as_deref() == Some("vfio-pci"))
    {
        seen += 1;
        println!(
            "== {} (1002:{:04x} rev {:02x})",
            dev.bdf, dev.device, dev.revision
        );
        failed += check_card(dev, &parse_expected(&expected_text, &dev.bdf));
    }
    if seen == 0 {
        eprintln!("Ninguna Polaris está en vfio-pci (tools/polaris-linux.sh la pasa)");
        std::process::exit(2);
    }
    println!("\n{failed} problema(s)");
    std::process::exit(i32::from(failed > 0));
}
