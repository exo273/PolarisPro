// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Captura OPCIONAL posterior a una corrida KCQ fallida, no diagnóstico del
//! estado original del timeout.
//!
//!     sudo timeout -k 2 20 ./polaris-kcq-diag <plan> <salida>
//!
//! `polaris-post` escribe el plan sin leer la GPU durante el teardown. Este
//! proceso abre VFIO después de cerrarlo; vfio-pci puede resetear la GPU en
//! ese intervalo. Por eso la captura se etiqueta como post-reset y no se usa
//! para validar la ejecución ni para explicar por sí sola el timeout. No vuelve
//! a enviar trabajo, no desaloja la cola y no afirma recuperación. El llamador
//! lo ejecuta bajo timeout: incluso una lectura PCIe sin respuesta no debe
//! impedir el cierre de la corrida.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use polaris_linux::{find_polaris, vfio::VfioDevice};
use polaris_pro_core::RegisterWindow;
use polaris_regs::oss_3_0::mm;

fn hex(s: &str, what: &str) -> Result<u32, String> {
    u32::from_str_radix(s.strip_prefix("0x").unwrap_or(s), 16)
        .map_err(|e| format!("{what} {s:?}: {e}"))
}

type DiagnosticPlan = (u32, u32, Vec<(String, u32)>);

fn plan(path: &Path) -> Result<DiagnosticPlan, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("plan: {e}"))?;
    if !text.lines().any(|line| line == "modo=post-reset") {
        return Err("el plan no declara modo=post-reset".into());
    }
    let mut select = None;
    let mut restore = None;
    let mut regs = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("SRBM select=") {
            let mut words = rest.split_whitespace();
            select = Some(hex(words.next().unwrap_or(""), "SRBM select")?);
            restore = Some(hex(
                words
                    .next()
                    .and_then(|word| word.strip_prefix("restore="))
                    .unwrap_or(""),
                "SRBM restore",
            )?);
        } else if let Some((name, value)) = line.split_once(": ") {
            regs.push((name.to_string(), hex(value, name)?));
        }
    }
    Ok((
        select.ok_or("plan sin SRBM select")?,
        restore.ok_or("plan sin SRBM restore")?,
        regs,
    ))
}

fn run(plan_path: &Path, output: &Path) -> Result<(), String> {
    let (select, restore, regs) = plan(plan_path)?;
    if regs.len() != 10 {
        return Err(format!("plan con {} registros; se esperan 10", regs.len()));
    }
    let dev = find_polaris(Path::new("/sys/bus/pci/devices"))
        .map_err(|e| format!("sin Polaris: {e}"))?
        .into_iter()
        .next()
        .ok_or("sin Polaris en sysfs")?;
    let vfio = VfioDevice::open(&dev).map_err(|e| format!("VFIO: {e}"))?;
    let bar = vfio.map_bar5().map_err(|e| format!("BAR5: {e}"))?;
    let window = RegisterWindow::new(&bar, bar.len() as u32);
    window
        .write(mm::SRBM_GFX_CNTL * 4, select)
        .map_err(|e| format!("SRBM select: {e:?}"))?;
    let mut text = String::from(
        "captura post-reset posterior al cierre/reapertura de VFIO; no es el estado original del timeout\n\
         no valida ejecución ni recuperación\n",
    );
    for (name, reg) in regs {
        let value = window.read(reg * 4).map_err(|e| format!("{name}: {e:?}"))?;
        let _ = writeln!(text, "{name} {reg:#x}: {value:#010x}");
    }
    window
        .write(mm::SRBM_GFX_CNTL * 4, restore)
        .map_err(|e| format!("SRBM restore: {e:?}"))?;
    std::fs::write(output, text).map_err(|e| format!("salida: {e}"))
}

fn main() {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if args.len() != 2 {
        eprintln!("uso: polaris-kcq-diag <plan> <salida>");
        std::process::exit(2);
    }
    if let Err(e) = run(&args[0], &args[1]) {
        eprintln!("FALLA: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_a_bounded_post_diagnostic_plan() {
        let dir = std::env::temp_dir().join(format!("polaris-kcq-diag-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("plan.txt");
        std::fs::write(
            &path,
            "diagnóstico diferido tras cleanup sin lecturas GPU\n\
             modo=post-reset\n\
             proof=0x0 release=0x0\nSRBM select=0x4 restore=0x107\n\
             CP_HQD_ACTIVE: 0x3205\nCP_HQD_PQ_RPTR: 0x3218\n",
        )
        .unwrap();
        let (select, restore, regs) = plan(&path).unwrap();
        assert_eq!(select, 4);
        assert_eq!(restore, 0x107);
        assert_eq!(regs.len(), 2);
        assert_eq!(regs[0], ("CP_HQD_ACTIVE".to_string(), 0x3205));
        std::fs::write(
            &path,
            "SRBM select=0x4 restore=0x107\nCP_HQD_ACTIVE: 0x3205\n",
        )
        .unwrap();
        assert!(plan(&path).unwrap_err().contains("modo=post-reset"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
