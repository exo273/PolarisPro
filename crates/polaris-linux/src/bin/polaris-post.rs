// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
//! Fase 3.4: ASIC_Init de la VBIOS con el intérprete de Rust sobre la tarjeta real, por
//! VFIO (amdgpu fuera).
//!
//!     sudo ./polaris-post --ensayo <dir-salida> [--pasos <archivo>]
//!
//! Por ahora solo hay **ensayo**: el intérprete lee los registros reales, pero ninguna
//! escritura llega a la tarjeta (quedan en una capa encima; ver `atom_card`). Lo único
//! que se escribe son los índices `SMC_IND_INDEX_11` y `PCIE_INDEX`, como ya hace
//! `polaris-vfio`. La tarjeta ya está iniciada por el POST del arranque, así que el
//! ensayo muestra qué haría la VBIOS sobre ese estado: cuántas escrituras dejarían el
//! registro igual y cuáles lo cambiarían.
//!
//! Guarda en `<dir>/<bdf>/`: `post-resumen.txt`, `post-escrituras.txt` (registro,
//! valor actual, valor que escribiría) y `post-accesos.txt` (los primeros accesos).

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use polaris_atombios::atom::{ExecError, Interpreter};
use polaris_linux::atom_card::{needs_post, Access, MmioCard};
use polaris_linux::vfio::{VfioDevice, REGION_ROM};
use polaris_linux::{find_polaris, PciDevice};
use polaris_pro_core::RegisterWindow;
use polaris_regs::{bif_5_0, byte_offset};

static STEPS: OnceLock<std::fs::File> = OnceLock::new();

fn paso(what: &str) {
    println!("   [paso] {what}");
    if let Some(mut f) = STEPS.get() {
        let _ = writeln!(f, "{what}");
        let _ = f.sync_all();
    }
}

/// Instrucciones como máximo: ASIC_Init en el simulador da ~670 000 antes de quedarse
/// esperando al hardware. Sobre la tarjeta real debería terminar antes.
const MAX_OPS: u64 = 5_000_000;
const LOG_LINES: usize = 4000;

fn run(dev: &PciDevice, out: &Path) -> Result<bool, String> {
    paso(&format!("{}: abrir por VFIO", dev.bdf));
    let vfio = VfioDevice::open_traced(dev, &mut |s| paso(&format!("  {s}")))
        .map_err(|e| format!("VFIO: {e}"))?;

    paso("leer la ROM por VFIO");
    let rom_region = vfio.region(REGION_ROM).map_err(|e| format!("ROM: {e}"))?;
    let mut image = vec![0u8; rom_region.size as usize];
    vfio.read(&rom_region, 0, &mut image)
        .map_err(|e| format!("leer ROM: {e}"))?;
    // La option ROM dice su tamaño en bloques de 512 bytes (byte 2).
    if image.len() > 2 && image[..2] == [0x55, 0xaa] {
        let len = usize::from(image[2]) * 512;
        if len > 0 && len <= image.len() {
            image.truncate(len);
        }
    }
    std::fs::write(out.join("vbios-vfio.rom"), &image).map_err(|e| e.to_string())?;

    paso("mapear BAR5");
    let bar = vfio.map_bar5().map_err(|e| format!("BAR5: {e}"))?;
    let window = RegisterWindow::new(&bar, bar.len() as u32);
    let scratch7 = window
        .read(byte_offset(bif_5_0::mm::BIOS_SCRATCH_7))
        .map_err(|e| format!("{e:?}"))?;

    paso("ASIC_Init en ensayo");
    let mut scratch = vec![0u32; 5 * 1024];
    let mut it = Interpreter::new(&image, &mut scratch).map_err(|e| format!("ROM: {e:?}"))?;
    it.max_ops = MAX_OPS;
    let mut card = MmioCard::new(&window, bar.len() as u32, true);
    let started = std::time::Instant::now();
    let result = it.asic_init(&mut card);
    let elapsed = started.elapsed();
    paso("ASIC_Init terminó");

    // Escrituras que cambiarían la tarjeta: valor final de la capa contra el real.
    let mut writes = String::new();
    let mut changed = 0;
    for (&reg, &value) in card.shadow() {
        let now = if reg * 4 < bar.len() as u32 {
            window.read(reg * 4).ok()
        } else {
            None
        };
        let same = now == Some(value);
        changed += usize::from(!same);
        let _ = writeln!(
            writes,
            "mm  {reg:#07x} actual {} escribiría {value:#010x} {}",
            now.map_or("     -    ".into(), |v| format!("{v:#010x}")),
            if same { "igual" } else { "CAMBIA" }
        );
    }
    for (&addr, &value) in card.smc_shadow() {
        let _ = writeln!(writes, "smc {addr:#010x} escribiría {value:#010x}");
    }

    let mut log = String::new();
    for a in card.log.iter().take(LOG_LINES) {
        let _ = match a {
            Access::Read { reg, value } => writeln!(log, "R   {reg:#07x} {value:#010x}"),
            Access::Write { reg, value } => writeln!(log, "W   {reg:#07x} {value:#010x}"),
            Access::SmcRead { addr, value } => writeln!(log, "RS  {addr:#010x} {value:#010x}"),
            Access::SmcWrite { addr, value } => writeln!(log, "WS  {addr:#010x} {value:#010x}"),
            Access::Delay { us } => writeln!(log, "D   {us} us"),
        };
    }

    let ok = matches!(result, Ok(()));
    let mut summary = String::new();
    let _ = writeln!(
        summary,
        "tarjeta {} 1002:{:04x} rev {:02x}",
        dev.bdf, dev.device, dev.revision
    );
    let _ = writeln!(summary, "ROM por VFIO: {} bytes", image.len());
    let _ = writeln!(
        summary,
        "BIOS_SCRATCH_7 {scratch7:#010x}: {}",
        if needs_post(scratch7) {
            "sin POST"
        } else {
            "ya con POST"
        }
    );
    let _ = writeln!(summary, "resultado: {result:?}");
    if let Err(ExecError::TooManyOps(at)) = result {
        let _ = writeln!(
            summary,
            "  se quedó en {at:#06x} (esperando algo del hardware)"
        );
    }
    let _ = writeln!(
        summary,
        "instrucciones {}, lecturas {}, escrituras {} (ensayo), esperas pedidas {} us, {:.1} s",
        it.ops(),
        card.reads,
        card.writes,
        card.delay_us,
        elapsed.as_secs_f32()
    );
    let _ = writeln!(
        summary,
        "registros que escribiría: {} MMIO ({changed} cambiarían), {} SMC",
        card.shadow().len(),
        card.smc_shadow().len()
    );
    let _ = writeln!(summary, "errores de acceso: {}", card.errors);
    let _ = writeln!(summary, "avisos del intérprete: {:?}", it.warnings);
    print!("{summary}");
    std::fs::write(out.join("post-resumen.txt"), &summary).map_err(|e| e.to_string())?;
    std::fs::write(out.join("post-escrituras.txt"), &writes).map_err(|e| e.to_string())?;
    std::fs::write(out.join("post-accesos.txt"), &log).map_err(|e| e.to_string())?;
    paso("fin de la tarjeta");
    Ok(ok && card.errors == 0)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let Some(dir) = arg("--ensayo").map(PathBuf::from) else {
        eprintln!("uso: polaris-post --ensayo <dir-salida> [--pasos <archivo>]");
        eprintln!("(solo existe el ensayo: no escribe en la tarjeta)");
        std::process::exit(2);
    };
    if let Some(p) = arg("--pasos") {
        match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&p)
        {
            Ok(f) => {
                let _ = STEPS.set(f);
            }
            Err(e) => eprintln!("no pude abrir {p}: {e}"),
        }
    }
    let devices = find_polaris(Path::new("/sys/bus/pci/devices")).unwrap_or_default();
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
        let out = dir.join(dev.bdf.replace(':', "-"));
        if let Err(e) = std::fs::create_dir_all(&out) {
            println!("   no pude crear {}: {e}", out.display());
            failed += 1;
            continue;
        }
        match run(dev, &out) {
            Ok(true) => {}
            Ok(false) => failed += 1,
            Err(e) => {
                println!("   {e}");
                failed += 1;
            }
        }
    }
    if seen == 0 {
        eprintln!("Ninguna Polaris está en vfio-pci (tools/polaris-linux.sh la pasa)");
        std::process::exit(2);
    }
    println!("\n{failed} tarjeta(s) con problemas");
    std::process::exit(i32::from(failed > 0));
}
