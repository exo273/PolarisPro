// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 3.6, paso previo: mapeo DMA por la IOMMU sin habilitar ningún motor.
//!
//!     sudo ./polaris-dma [--pasos archivo]
//!
//! Abre la Polaris por VFIO, lee los tamaños de página y rangos IOVA del contenedor,
//! elige una ventana, mapea 64 KiB, escribe y relee un patrón desde la CPU y desmapea.
//! No escribe registros de la GPU ni le pide hacer DMA: prueba la ruta host/IOMMU, no
//! que la GPU pueda leer esa memoria (eso requiere GART). Sale con 1 si algo falla.

use std::io::Write;
use std::sync::OnceLock;

use polaris_linux::dma_layout::DmaLayout;
use polaris_linux::find_polaris;
use polaris_linux::vfio::{choose_window, VfioDevice};

static STEPS: OnceLock<std::fs::File> = OnceLock::new();

fn paso(what: &str) {
    println!("   [paso] {what}");
    if let Some(mut f) = STEPS.get() {
        let _ = writeln!(f, "{what}");
        let _ = f.sync_all();
    }
}

const SIZE: u64 = 64 * 1024;

fn run() -> Result<(), String> {
    let cards = find_polaris(std::path::Path::new("/sys/bus/pci/devices"))
        .map_err(|e| format!("sin Polaris: {e}"))?;
    let dev = cards.first().ok_or("sin Polaris en sysfs")?;
    paso(&format!("{}: abrir por VFIO", dev.bdf));
    let vfio = VfioDevice::open_traced(dev, &mut |s| paso(&format!("  {s}")))
        .map_err(|e| format!("VFIO: {e}"))?;
    if vfio.noiommu {
        return Err("modo sin IOMMU: no se hace DMA".into());
    }
    paso("VFIO_IOMMU_GET_INFO");
    let info = vfio.iommu_info().map_err(|e| format!("GET_INFO: {e}"))?;
    println!("   páginas IOMMU: {:#x}", info.page_sizes);
    for r in &info.ranges {
        println!("   rango IOVA: {:#x}..={:#x}", r.start, r.end);
    }
    let w = choose_window(&info, SIZE).ok_or("ningún rango IOVA admite 64 KiB bajo 2^40")?;
    println!(
        "   ventana: {:#x}..{:#x}, página {:#x}",
        w.start, w.end, w.page
    );
    let mut layout = DmaLayout::new(w.start, w.end, w.page).map_err(|e| format!("{e:?}"))?;
    let region = layout
        .reserve("prueba", SIZE)
        .map_err(|e| format!("{e:?}"))?;
    paso(&format!(
        "VFIO_IOMMU_MAP_DMA {:#x} + {:#x}",
        region.iova, region.size
    ));
    let buf = vfio
        .map_dma(region.iova, region.size as usize)
        .map_err(|e| format!("MAP_DMA: {e}"))?;
    paso("patrón CPU");
    let words = buf.len() / 4;
    for i in 0..words {
        buf.write32(i * 4, 0xC0DE_0000 ^ i as u32);
    }
    let bad = (0..words)
        .filter(|&i| buf.read32(i * 4) != 0xC0DE_0000 ^ i as u32)
        .count();
    println!("   patrón: {} de {words} dwords distintos", bad);
    paso("VFIO_IOMMU_UNMAP_DMA");
    drop(buf);
    // Un segundo mapeo en la misma IOVA solo funciona si el primero se soltó.
    paso("remapear la misma IOVA");
    let again = vfio
        .map_dma(region.iova, region.size as usize)
        .map_err(|e| format!("remapeo: {e}"))?;
    drop(again);
    paso("fin");
    if bad != 0 {
        return Err(format!("{bad} dwords no coinciden"));
    }
    println!("   DMA host/IOMMU: OK (sin acceso de la GPU)");
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(p) = args
        .iter()
        .position(|a| a == "--pasos")
        .and_then(|i| args.get(i + 1))
    {
        if let Ok(f) = std::fs::File::create(p) {
            let _ = STEPS.set(f);
        }
    }
    if let Err(e) = run() {
        println!("   FALLA: {e}");
        std::process::exit(1);
    }
}
