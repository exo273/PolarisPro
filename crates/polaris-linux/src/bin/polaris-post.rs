// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 3.4: ASIC_Init de la VBIOS con el intérprete de Rust sobre la tarjeta real, por
//! VFIO (amdgpu fuera).
//!
//!     sudo ./polaris-post --ensayo <dir-salida> [--pasos <archivo>]
//!     sudo ./polaris-post --real <dir-salida> --expect esperados.txt [--mc-fw <dir> [--gfx <dir>]] [--pasos <archivo>]
//!
//! **Ensayo**: el intérprete lee los registros reales, pero ninguna escritura llega a la
//! tarjeta (quedan en una capa encima; ver `atom_card`). Lo único que se escribe son los
//! índices `SMC_IND_INDEX_11` y `PCIE_INDEX`, como ya hace `polaris-vfio`.
//!
//! **Real**: el POST de verdad, como `amdgpu_device_asic_init` en una Polaris. Solo
//! corre si la tarjeta está sin POST (`BIOS_SCRATCH_7` sin `ASIC_INIT_COMPLETE`), que es
//! como la deja vfio-pci tras su reset de bus. Antes de ASIC_Init deja los scratch de la
//! VBIOS como `amdgpu_atombios_scratch_regs_init`. Después comprueba:
//! - que la VBIOS marcó el POST como hecho;
//! - los registros estables contra lo que leyó amdgpu (`esperados.txt`);
//! - que la VRAM responde: escribe y relee un patrón por `MM_INDEX`/`MM_DATA` en una
//!   página al final de la memoria, y la deja como estaba;
//! - que el SMC volvió a correr (su cabecera y la temperatura).
//!
//! Fase 5: `--fase5-completa` en tools/polaris-linux.sh activa P/Q/R/S, el
//! barrido T de VMID 1-15 y la cola de usuario U (KCQ con VMID propio).
//!
//! Con `--mc-fw <dir>` (fase 3.5), después del POST real carga el firmware del MC que
//! elige `polaris_firmware::plan` para esta tarjeta, como
//! `gmc_v8_0_polaris_mc_load_microcode`: primero en ensayo (debe escribir lo esperado y
//! nada fuera de los registros del MC), luego de verdad, y espera el entrenamiento de la
//! memoria. Con el firmware cargado, `MC_SEQ_MISC0` ya debe ser igual al de amdgpu.
//!
//! Con `--gfx <dir>` (fase 3.6, requiere `--mc-fw`), si el POST y el MC salieron bien,
//! sigue en la misma sesión VFIO (al cerrarla vfio-pci resetea la tarjeta):
//! - A: programa las aperturas del MC y carga los microcódigos GFX/SDMA por el SMU
//!   desde VRAM (`smu_load`); debe quedar `UcodeLoadStatus` = 0x47e;
//! - B: anillo SDMA0 en VRAM, escribe 0xDEADBEEF en VRAM (`rings`);
//! - C: anillo GFX en VRAM, escribe 0xDEADBEEF en `SCRATCH_REG0`.
//!
//! B y C solo si A cargó todo. Cada una deja sus registros en `gfx.txt` aunque falle,
//! y una línea `gfx-X: OK|FALLA|SALTADO` en `gfx-resumen.txt`.
//!
//! Guarda en `<dir>/<bdf>/`: `post-resumen.txt`, `post-escrituras.txt` (en ensayo:
//! registro, valor actual, valor que escribiría), `post-accesos.txt` (los primeros
//! accesos) y, en real, `post-comprobacion.txt`.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use polaris_atombios::atom::{Card, ExecError, Interpreter};
use polaris_firmware::{plan, Firmware, Kind};
use polaris_linux::atom_card::{needs_post, Access, MmioCard};
use polaris_linux::compute;
use polaris_linux::gfx_sdma_firmware;
use polaris_linux::gfx_recovery;
use polaris_linux::kcq;
use polaris_linux::mc_fw;
use polaris_linux::recovery;
use polaris_linux::rings::{self, HostMem, RingLayout, SdmaTest};
use polaris_linux::smu_load;
use polaris_linux::vfio::{choose_window, EventFd, VfioDevice, IRQ_MSI, REGION_ROM};
use polaris_linux::vm_context;
use polaris_linux::vmid_sweep;
use polaris_linux::{
    ctf_temp_celsius, find_polaris, parse_expected, PciDevice, REGS, SMC_DATA,
    SMC_FW_HEADER_VERSION, SMC_INDEX, SMC_VERSION_KEY,
};
use polaris_pro_core::{Indirect, Mmio, RegisterWindow};
use polaris_regs::{bif_5_0, byte_offset, smu_7_1_3};

static STEPS: OnceLock<std::fs::File> = OnceLock::new();

fn paso(what: &str) {
    println!("   [paso] {what}");
    if let Some(mut f) = STEPS.get() {
        let _ = writeln!(f, "{what}");
        let _ = f.sync_all();
    }
}

/// Escribe y baja al disco: si la máquina se cuelga después, el archivo queda entero
/// (con `std::fs::write`, en exFAT quedaban en 0 bytes tras el cuelgue).
fn write_synced(path: &Path, data: impl AsRef<[u8]>) -> std::io::Result<()> {
    let mut f = std::fs::File::create(path)?;
    f.write_all(data.as_ref())?;
    f.sync_all()
}

/// Instrucciones como máximo: ASIC_Init en el simulador da ~670 000 antes de quedarse
/// esperando al hardware. Sobre la tarjeta real debería terminar antes.
const MAX_OPS: u64 = 5_000_000;
const LOG_LINES: usize = 4000;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    DryRun,
    Real,
}

/// `MC_SEQ_MISC0` bit 6: la VBIOS lo deja puesto y amdgpu lo borra al cargar el
/// firmware del MC (`gmc_v8_0_polaris_mc_load_microcode`, fase 3.5). Lo esperado viene
/// de una tarjeta con amdgpu, así que ese bit no cuenta tras un POST solo de la VBIOS.
const MC_SEQ_MISC0_MC_FW_BIT: u32 = 0x40;

// atombios.h
const ATOM_S2_VRI_BRIGHT_ENABLE: u32 = 0x2000_0000;
const ATOM_S2_DEVICE_DPMS_STATE: u32 = 0x0001_0000;
const ATOM_S6_ACC_BLOCK_DISPLAY_SWITCH: u32 = 0x2000_0000;

/// `amdgpu_atombios_scratch_regs_init`: la VBIOS no maneja el brillo ni el cambio de
/// pantalla, y se borra su estado DPMS.
fn scratch_regs_init<M: Mmio>(w: &RegisterWindow<'_, M>) -> Result<(), String> {
    let s2 = byte_offset(bif_5_0::mm::BIOS_SCRATCH_0 + 2);
    let s6 = byte_offset(bif_5_0::mm::BIOS_SCRATCH_0 + 6);
    let e = |e| format!("scratch: {e:?}");
    let v2 = w.read(s2).map_err(e)?;
    let v6 = w.read(s6).map_err(e)?;
    w.write(
        s2,
        v2 & !ATOM_S2_VRI_BRIGHT_ENABLE & !ATOM_S2_DEVICE_DPMS_STATE,
    )
    .map_err(e)?;
    w.write(s6, v6 | ATOM_S6_ACC_BLOCK_DISPLAY_SWITCH)
        .map_err(e)?;
    Ok(())
}

/// `amdgpu_device_mm_access`: un dword de VRAM por `MM_INDEX`/`MM_INDEX_HI`/`MM_DATA`.
fn vram_access<M: Mmio>(
    w: &RegisterWindow<'_, M>,
    pos: u64,
    write: Option<u32>,
) -> Result<u32, String> {
    let e = |e| format!("VRAM {pos:#x}: {e:?}");
    w.write(
        byte_offset(bif_5_0::mm::MM_INDEX),
        (pos as u32) | 0x8000_0000,
    )
    .map_err(e)?;
    w.write(byte_offset(bif_5_0::mm::MM_INDEX_HI), (pos >> 31) as u32)
        .map_err(e)?;
    match write {
        Some(v) => {
            w.write(byte_offset(bif_5_0::mm::MM_DATA), v).map_err(e)?;
            Ok(v)
        }
        None => w.read(byte_offset(bif_5_0::mm::MM_DATA)).map_err(e),
    }
}

/// Después del POST real: ¿la tarjeta quedó como la dejó la BIOS del PC?
fn verify<M: Mmio>(
    w: &RegisterWindow<'_, M>,
    expected: &[(String, u32)],
    mc_loaded: bool,
    text: &mut String,
) -> u32 {
    let mut failed = 0;
    let mut check = |ok: bool, what: &str, detail: String| {
        failed += u32::from(!ok);
        let _ = writeln!(
            text,
            "[{}] {what}: {detail}",
            if ok { " OK " } else { "FALLA" }
        );
    };
    let s7 = w.read(byte_offset(bif_5_0::mm::BIOS_SCRATCH_7));
    check(
        s7.is_ok_and(|v| !needs_post(v)),
        "POST marcado en BIOS_SCRATCH_7",
        format!("{s7:x?}"),
    );
    let want = |name: &str| expected.iter().find(|(n, _)| n == name).map(|e| e.1);
    for r in REGS.iter().filter(|r| r.stable) {
        let ours = w.read(byte_offset(r.dword)).ok();
        let ignore = if r.name == "MC_SEQ_MISC0" && !mc_loaded {
            MC_SEQ_MISC0_MC_FW_BIT
        } else {
            0
        };
        match want(r.name) {
            Some(t) => {
                let same = ours.map(|o| o & !ignore) == Some(t & !ignore);
                let note = match ours {
                    Some(o) if same && o != t => {
                        " — solo el bit 0x40, que amdgpu borra al cargar el firmware del MC"
                    }
                    _ => "",
                };
                check(
                    same,
                    r.name,
                    format!("{ours:x?} (con amdgpu {t:#010x}){note}"),
                )
            }
            None => check(true, r.name, format!("{ours:x?} (sin esperado)")),
        }
    }
    // VRAM: una página al final de la memoria (CONFIG_MEMSIZE en MB). Se guarda lo que
    // había, se escribe un patrón, se relee y se restaura.
    let memsize = w
        .read(byte_offset(bif_5_0::mm::CONFIG_MEMSIZE))
        .unwrap_or(0);
    if memsize == 0 || memsize == 0xffff_ffff {
        check(false, "VRAM", format!("CONFIG_MEMSIZE {memsize:#x}"));
    } else {
        let base = (u64::from(memsize) << 20) - 0x1000;
        let mut bad = 0;
        let mut detail = String::new();
        for i in 0..64u64 {
            let pos = base + 4 * i;
            let pattern = 0xa5a5_0000 | (i as u32) << 8 | 0x5a;
            let r = vram_access(w, pos, None).and_then(|old| {
                vram_access(w, pos, Some(pattern))?;
                let back = vram_access(w, pos, None)?;
                vram_access(w, pos, Some(old))?;
                Ok(back)
            });
            if r.as_ref().ok() != Some(&pattern) {
                bad += 1;
                if detail.is_empty() {
                    detail = format!("{pos:#x}: escrito {pattern:#010x}, leído {r:x?}");
                }
            }
        }
        check(
            bad == 0,
            "VRAM escribe y relee (64 dwords al final)",
            if bad == 0 {
                format!("{} MB", memsize)
            } else {
                format!("{bad} distintos; {detail}")
            },
        );
    }
    let smc = Indirect::new(w, SMC_INDEX, SMC_DATA, false);
    match (smc.read(SMC_FW_HEADER_VERSION), want(SMC_VERSION_KEY)) {
        (Ok(v), Some(t)) => check(
            v == t,
            "cabecera del SMC",
            format!("{v:#010x} (con amdgpu {t:#010x})"),
        ),
        (v, _) => check(false, "cabecera del SMC", format!("{v:x?}")),
    }
    let temp = smc
        .read(smu_7_1_3::ix::CG_MULT_THERMAL_STATUS)
        .ok()
        .and_then(ctf_temp_celsius);
    check(
        temp.is_some_and(|t| (10..=100).contains(&t)),
        "temperatura",
        format!("{temp:?} °C"),
    );
    failed
}

/// El firmware del MC de esta tarjeta, como lo elige amdgpu (`gmc_v8_0_init_microcode`).
/// Polaris12 sin kicker necesita leer un registro: no está soportado aquí.
fn mc_firmware(dev: &PciDevice, dir: &Path) -> Result<(String, Vec<u8>), String> {
    let p = plan(dev.device, dev.revision).ok_or("sin plan de firmware para esta tarjeta")?;
    let r = p
        .iter()
        .flatten()
        .find(|r| r.kind == Kind::Mc)
        .ok_or("esta tarjeta no carga firmware de MC")?;
    if r.suffixes.len() != 1 {
        return Err("Polaris12 sin kicker: el MC depende de un registro (no soportado)".into());
    }
    let name = format!("{}_{}", r.chip, r.suffixes[0]);
    let data = std::fs::read(dir.join(&name)).map_err(|e| format!("{name}: {e}"))?;
    Ok((name, data))
}

/// Registros que la carga del MC puede tocar.
fn mc_register(reg: u32) -> bool {
    use polaris_regs::gmc_8_1::mm;
    [
        mm::MC_SEQ_MISC0,
        mm::MC_SEQ_IO_DEBUG_INDEX,
        mm::MC_SEQ_IO_DEBUG_DATA,
        mm::MC_SEQ_SUP_CNTL,
        mm::MC_SEQ_SUP_PGM,
    ]
    .contains(&reg)
}

/// Fase 3.5: el firmware del MC, primero en ensayo y luego de verdad.
fn load_mc<M: Mmio>(
    w: &RegisterWindow<'_, M>,
    bar_len: u32,
    name: &str,
    data: &[u8],
    text: &mut String,
) -> Result<mc_fw::McReport, String> {
    let fw = Firmware::parse(Kind::Mc, data).map_err(|e| format!("{name}: {e:?}"))?;
    let _ = writeln!(
        text,
        "firmware {name}: versión {:#010x}, {} bytes de microcódigo",
        fw.common.ucode_version, fw.common.ucode_size_bytes
    );

    paso("MC: ensayo de la carga");
    let mut dry = MmioCard::new(w, bar_len, true);
    dry.log_limit = 0;
    let r = mc_fw::load(&mut dry, &fw).map_err(|e| format!("{e:?}"))?;
    let stray: Vec<u32> = dry
        .shadow()
        .keys()
        .copied()
        .filter(|&r| !mc_register(r))
        .collect();
    let _ = writeln!(
        text,
        "ensayo: {} pares io_debug, {} dwords, {} escrituras, MC_SEQ_MISC0 {:#010x}",
        r.io_pairs, r.ucode_dwords, dry.writes, r.misc0_before
    );
    if !stray.is_empty() || dry.errors != 0 || !dry.smc_shadow().is_empty() {
        return Err(format!(
            "el ensayo tocó registros fuera del MC {stray:x?} o tuvo {} errores",
            dry.errors
        ));
    }

    paso("MC: carga REAL del firmware");
    let mut card = MmioCard::new(w, bar_len, false);
    card.log_limit = 0;
    let started = std::time::Instant::now();
    let r = mc_fw::load(&mut card, &fw).map_err(|e| format!("{e:?}"))?;
    let _ = writeln!(
        text,
        "real: {} escrituras, {:.1} ms; MC_SEQ_MISC0 {:#010x} -> {:#010x}; entrenamiento {} ({} us)",
        card.writes,
        started.elapsed().as_secs_f32() * 1000.0,
        r.misc0_before,
        r.misc0_after,
        if r.trained { "hecho" } else { "NO terminó" },
        r.waited_us
    );
    paso("MC: carga terminada");
    Ok(r)
}

/// Firmware del SMC por si hay que arrancarlo (`amdgpu_cgs_get_firmware_info`):
/// clave dura -> el de `plan` (k_smc en P20), si no `<chip>_smc_sk.bin`.
fn smc_firmware(dev: &PciDevice, dir: &Path, hard_key: bool) -> Result<Vec<u8>, String> {
    let p = plan(dev.device, dev.revision).ok_or("sin plan de firmware")?;
    let r = p
        .iter()
        .flatten()
        .find(|r| r.kind == Kind::Smc)
        .ok_or("sin firmware de SMC en el plan")?;
    let name = if hard_key {
        format!("{}_{}", r.chip, r.suffixes[0])
    } else {
        format!("{}_smc_sk.bin", r.chip)
    };
    let data = std::fs::read(dir.join(&name)).map_err(|e| format!("{name}: {e}"))?;
    let fw = Firmware::parse(Kind::Smc, &data).map_err(|e| format!("{name}: {e:?}"))?;
    Ok(fw.ucode().to_vec())
}

/// Dónde van firmware y anillos en VRAM: lejos del inicio (VGA/VBIOS) y del final
/// (la prueba de VRAM del POST).
const GFX_FW_VRAM: u64 = 0x400_0000;
const GFX_RINGS_VRAM: u64 = 0x800_0000;
/// Código ISA de la etapa N, fuera de los rangos usados por A-M.
const SHADER_PROBE_VRAM: u64 = 0x900_0000;
const GFX_SCRATCH_VRAM: u64 = 0x7ff_f000;

/// Fase 3.6, etapas A-G. Devuelve las líneas de resumen.
fn gfx_stages<M: Mmio>(
    vfio: &VfioDevice,
    window: &RegisterWindow<'_, M>,
    bar_len: u32,
    dev: &PciDevice,
    fw_dir: &Path,
    out: &Path,
    text: &mut String,
) -> Vec<String> {
    let mut summary = Vec::new();
    // Guarda lo que hay hasta ahora: la etapa siguiente puede colgar la máquina.
    let save = |text: &str, summary: &[String]| {
        let _ = write_synced(&out.join("gfx.txt"), text);
        let _ = write_synced(&out.join("gfx-resumen.txt"), summary.join("\n") + "\n");
    };
    let mut card = MmioCard::new(window, bar_len, false);
    card.log_limit = 0;
    let memsize = u64::from(card.reg_read(bif_5_0::mm::CONFIG_MEMSIZE) & 0xffff) << 20;
    if std::env::var("POLARIS_SHADER_PROBE").ok().as_deref() == Some("1")
        && memsize < SHADER_PROBE_VRAM + 0x1_0000
    {
        return vec!["gfx-N: FALLA (VRAM insuficiente para shader)".into()];
    }
    paso("GFX A: aperturas del MC");
    let _ = writeln!(text, "== A: aperturas del MC y microcódigos por el SMU");
    rings::mc_program(&mut card, memsize, GFX_SCRATCH_VRAM, text);
    paso("GFX A: preparar imágenes");
    let images = match gfx_sdma_firmware::prepare(dev.device, dev.revision, fw_dir) {
        Ok(i) => i,
        Err(e) => {
            let _ = writeln!(text, "imágenes: {e:?}");
            summary.push(format!("gfx-A: FALLA (imágenes {e:?})"));
            summary.push("gfx-B: SALTADO".into());
            summary.push("gfx-C: SALTADO".into());
            for e in ["D", "E", "F", "G", "H", "I", "J", "K", "L"] {
                summary.push(format!("gfx-{e}: SALTADO"));
            }
            return summary;
        }
    };
    for i in &images {
        let _ = writeln!(
            text,
            "imagen {}: {} v{:#x}, {} bytes",
            i.role,
            i.file_name,
            i.version,
            i.ucode.len()
        );
    }
    paso("GFX A: carga por el SMU");
    let started = std::time::Instant::now();
    let a = smu_load::load_ucodes(
        &mut card,
        &images,
        |hard| smc_firmware(dev, fw_dir, hard),
        GFX_FW_VRAM,
        text,
    );
    let _ = writeln!(
        text,
        "A: {:.1} ms, {} escrituras",
        started.elapsed().as_secs_f32() * 1000.0,
        card.writes
    );
    let ucode_status = a.as_ref().map(|(r, _)| r.status).unwrap_or(0);
    let loaded = match &a {
        Ok((r, plan)) => {
            let _ = writeln!(text, "VRAM usada {:#x}..{:#x}", GFX_FW_VRAM, plan.end);
            summary.push(if r.loaded {
                format!("gfx-A: OK (UcodeLoadStatus {:#x})", r.status)
            } else {
                format!(
                    "gfx-A: FALLA (UcodeLoadStatus {:#x}, se espera {:#x})",
                    r.status,
                    smu_load::LOAD_MASK
                )
            });
            r.loaded
        }
        Err(e) => {
            let _ = writeln!(text, "ERROR: {e}");
            summary.push(format!("gfx-A: FALLA ({e})"));
            false
        }
    };
    save(text, &summary);
    if !loaded {
        summary.push("gfx-B: SALTADO (sin microcódigos)".into());
        summary.push("gfx-C: SALTADO (sin microcódigos)".into());
        for e in ["D", "E", "F", "G", "H", "I", "J", "K"] {
            summary.push(format!("gfx-{e}: SALTADO"));
        }
        return summary;
    }
    let layout = RingLayout::new(GFX_RINGS_VRAM, smu_load::vram_mc_base(&mut card));
    paso("GFX B: anillo SDMA0");
    let _ = writeln!(text, "\n== B: anillo SDMA0 (VRAM, sondeo)");
    let b = rings::sdma0_ring_test(&mut card, &layout, text, &mut |s| paso(s));
    summary.push(if b.passed {
        "gfx-B: OK".into()
    } else {
        format!("gfx-B: FALLA (leído {:#010x})", b.seen)
    });
    summary.push(
        "gfx-C: EMPEZADA (si queda así, la máquina se colgó: ver post-real-pasos.txt)".into(),
    );
    save(text, &summary);
    summary.pop();
    paso("GFX C: anillo GFX");
    let _ = writeln!(text, "\n== C: anillo GFX (VRAM, SCRATCH_REG0)");
    let c = rings::gfx_ring_test(&mut card, &layout, text, &mut |s| paso(s));
    summary.push(if c.passed {
        "gfx-C: OK".into()
    } else {
        format!("gfx-C: FALLA (SCRATCH_REG0 {:#010x})", c.seen)
    });
    if !c.passed {
        for e in ["D", "E", "F", "G", "H", "I", "J", "K"] {
            summary.push(format!("gfx-{e}: SALTADO (C no pasó)"));
        }
        paso("GFX: fin");
        return summary;
    }

    let mark = |summary: &mut Vec<String>, text: &str, stage: &str| {
        summary.push(format!(
            "gfx-{stage}: EMPEZADA (si queda así, la máquina se colgó: ver post-real-pasos.txt)"
        ));
        save(text, summary);
        summary.pop();
    };

    // D: SDMA1, igual que B.
    mark(&mut summary, text, "D");
    paso("GFX D: anillo SDMA1");
    let _ = writeln!(text, "\n== D: anillo SDMA1 (VRAM, sondeo)");
    let d = rings::sdma_ring_test(&mut card, &layout, 1, SdmaTest::Write, text, &mut |s| {
        paso(s)
    });
    summary.push(if d.passed {
        "gfx-D: OK".into()
    } else {
        format!("gfx-D: FALLA (leído {:#010x})", d.seen)
    });

    // E: fences por sondeo, sin interrupción.
    mark(&mut summary, text, "E");
    paso("GFX E: fences por sondeo");
    let _ = writeln!(text, "\n== E: fences por sondeo (sin interrupción)");
    let e0 = rings::sdma_ring_test(
        &mut card,
        &layout,
        0,
        SdmaTest::Fence {
            seq: 0x1001,
            trap: false,
        },
        text,
        &mut |s| paso(s),
    );
    let eg = rings::gfx_ring_test_with(&mut card, &layout, Some((0x2001, false)), text, &mut |s| {
        paso(s)
    });
    summary.push(match (e0.passed, eg.passed) {
        (true, true) => "gfx-E: OK (fence SDMA0 0x1001, GFX 0x2001)".into(),
        _ => format!("gfx-E: FALLA (SDMA0 {:#x}, GFX {:#x})", e0.seen, eg.seen),
    });

    // F y G: el IH escribe por el bus PCIe, así que su anillo va en memoria del host
    // mapeada por la IOMMU y con bus master. Se prepara una vez para las dos.
    if !(e0.passed && eg.passed) {
        summary.push("gfx-F: SALTADO (las fences de E no llegaron)".into());
        summary.push("gfx-G: SALTADO (las fences de E no llegaron)".into());
        for e in ["H", "I", "J", "K"] {
            summary.push(format!("gfx-{e}: SALTADO (las fences de E no llegaron)"));
        }
        paso("GFX: fin");
        return summary;
    }
    paso("GFX F/G: memoria del host para el IH");
    let iova = vfio
        .iommu_info()
        .ok()
        .and_then(|i| choose_window(&i, rings::IH_HOST_BYTES))
        .map(|w| w.start);
    let ih_mem = match iova.map(|a| vfio.map_dma(a, rings::IH_HOST_BYTES as usize)) {
        Some(Ok(m)) => m,
        other => {
            let why = match other {
                None => "sin ventana IOVA".to_string(),
                Some(Err(e)) => format!("MAP_DMA: {e}"),
                Some(Ok(_)) => unreachable!(),
            };
            summary.push(format!("gfx-F: FALLA ({why})"));
            for e in ["G", "H", "I", "J", "K"] {
                summary.push(format!("gfx-{e}: SALTADO (sin memoria del host)"));
            }
            paso("GFX: fin");
            return summary;
        }
    };
    paso("GFX F/G: bus master");
    let cmd = vfio.set_bus_master(true);
    let _ = writeln!(
        text,
        "\nIH en memoria del host: IOVA {:#x}, {} bytes; PCI COMMAND antes {cmd:?}",
        ih_mem.iova,
        ih_mem.len()
    );

    // F: entradas en el anillo IH, sin avisar al host (ENABLE_INTR apagado).
    mark(&mut summary, text, "F");
    paso("GFX F: interrupciones al anillo IH");
    let _ = writeln!(text, "\n== F: TRAP de SDMA0 y EOP de GFX en el anillo IH");
    let f_ok = ih_stage(&mut card, &layout, &ih_mem, false, 0x3001, text);
    summary.push(if f_ok {
        "gfx-F: OK (SDMA_TRAP 0xe0 y CP_EOP 0xb5 en el IH)".into()
    } else {
        "gfx-F: FALLA (ver entradas IV en gfx.txt)".into()
    });

    // G: lo mismo, con MSI hacia VFIO.
    mark(&mut summary, text, "G");
    paso("GFX G: MSI por VFIO");
    let _ = writeln!(text, "\n== G: interrupción MSI entregada a VFIO");
    summary.push(msi_stage(vfio, &mut card, &layout, &ih_mem, text));

    // H-K: lo que falta para un driver, cada una con su resultado.
    extra_stages(
        vfio,
        &mut card,
        &layout,
        &ih_mem,
        ucode_status,
        memsize,
        text,
        &mut summary,
        &save,
    );

    paso("GFX F/G: apagar bus master y desmapear");
    if let Ok(old) = cmd {
        if old & 4 == 0 {
            let _ = vfio.set_bus_master(false);
        }
    }
    drop(ih_mem);
    let dpm_ready = dpm_stage(
        &mut card,
        &image_for_dpm(vfio),
        dev,
        text,
        &mut summary,
        &save,
    );
    save(text, &summary);
    if std::env::var("POLARIS_SHADER_PROBE").ok().as_deref() == Some("1") {
        paso("GFX N: prueba de shader gfx803 (EMPEZADA)");
        summary.push("gfx-N: EMPEZADA (escalera de shaders gfx803 N1-N5)".into());
        save(text, &summary);
        let _ = writeln!(
            text,
            "\n== N: shaders gfx803 (un hilo por variante, firma en VRAM)"
        );
        if !summary.iter().any(|line| line.starts_with("gfx-L: OK"))
            || !summary.iter().any(|line| line.starts_with("gfx-I: OK"))
            || !summary.iter().any(|line| line.starts_with("gfx-H: OK"))
        {
            summary.pop();
            summary.push("gfx-N: SALTADO (requiere I, H y L OK)".into());
        } else {
            let bar2 = vfio.map_bar2();
            let result = match bar2 {
                Err(e) => format!("gfx-N: FALLA (BAR2: {e})"),
                Ok(b) => {
                    let old = polaris_linux::doorbell::enable_aperture(&mut card, true);
                    let layout = RingLayout::new(GFX_RINGS_VRAM, smu_load::vram_mc_base(&mut card));
                    let proof = rings::gfx_shader_probe(
                        &mut card,
                        &layout,
                        &b,
                        SHADER_PROBE_VRAM,
                        // N5 (bucle) va al final, después de O: en 20261204-233315 la
                        // wave no murió y bloquearía la carga.
                        &rings::SHADER_LADDER[..4],
                        text,
                        &mut |s| paso(s),
                    );
                    polaris_linux::doorbell::enable_aperture(&mut card, old != 0);
                    match proof.first_pass() {
                        Some(v) => format!(
                            "gfx-N: OK (primera variante que ejecutó: {}, firma {:#x}; {})",
                            v.name,
                            v.signature,
                            proof.brief()
                        ),
                        None => format!(
                            "gfx-N: FALLA (ninguna variante escribió: {})",
                            proof.brief()
                        ),
                    }
                }
            };
            summary.pop();
            summary.push(result);
        }
        save(text, &summary);
        gfx_load_stage(
            vfio,
            &mut card,
            dpm_ready.as_ref(),
            text,
            &mut summary,
            &save,
        );
        loop_diag_stage(vfio, &mut card, text, &mut summary, &save);
    }
    if std::env::var("POLARIS_VMID1").ok().as_deref() == Some("1")
        || std::env::var("POLARIS_FASE5").ok().as_deref() == Some("1")
        || std::env::var("POLARIS_AISLAMIENTO").ok().as_deref() == Some("1")
        || std::env::var("POLARIS_VMID_SWEEP").ok().as_deref() == Some("1")
        || std::env::var("POLARIS_KCQ").ok().as_deref() == Some("1")
        || std::env::var("POLARIS_KCQ2").ok().as_deref() == Some("1")
        || std::env::var("POLARIS_TLB").ok().as_deref() == Some("1")
        || std::env::var("POLARIS_FALLOS").ok().as_deref() == Some("1")
        || std::env::var("POLARIS_RECUPERAR_KCQ").ok().as_deref() == Some("1")
    {
        // F/G restaura PCI COMMAND antes de L. P/Q/R/S usan GART y páginas VFIO:
        // sin Bus Master el SDMA consume el anillo pero no escribe en host.
        paso("P: habilitar bus master para VMID1 y fence por GART");
        match vfio.set_bus_master(true) {
            Ok(old) => {
                vmid1_stage(vfio, &mut card, memsize, text, &mut summary, &save);
                if std::env::var("POLARIS_FASE5").ok().as_deref() == Some("1") {
                    buffers_stage(vfio, &mut card, memsize, text, &mut summary, &save);
                }
                if std::env::var("POLARIS_AISLAMIENTO").ok().as_deref() == Some("1") {
                    isolation_stage(vfio, &mut card, memsize, text, &mut summary, &save);
                }
                if std::env::var("POLARIS_TLB").ok().as_deref() == Some("1") {
                    tlb_stage(vfio, &mut card, memsize, text, &mut summary, &save);
                }
                if std::env::var("POLARIS_VMID_SWEEP").ok().as_deref() == Some("1") {
                    sweep_stage(vfio, &mut card, memsize, text, &mut summary, &save);
                }
                if std::env::var("POLARIS_KCQ").ok().as_deref() == Some("1") {
                    kcq_stage(
                        vfio,
                        &mut card,
                        memsize,
                        ucode_status,
                        false,
                        text,
                        &mut summary,
                        &save,
                    );
                }
                if std::env::var("POLARIS_KCQ2").ok().as_deref() == Some("1") {
                    kcq2_stage(
                        vfio,
                        &mut card,
                        memsize,
                        ucode_status,
                        text,
                        &mut summary,
                        &save,
                    );
                }
                if std::env::var("POLARIS_RECUPERAR_KCQ").ok().as_deref() == Some("1") {
                    kcq_stage(
                        vfio,
                        &mut card,
                        memsize,
                        ucode_status,
                        true,
                        text,
                        &mut summary,
                        &save,
                    );
                }
                // X va al final: provoca fallos de VM a propósito y no debe
                // contaminar etapas ya demostradas.
                if std::env::var("POLARIS_FALLOS").ok().as_deref() == Some("1") {
                    fault_stage(vfio, &mut card, memsize, text, &mut summary, &save);
                }
                if old & 4 == 0 {
                    let _ = vfio.set_bus_master(false);
                }
                paso("P: restaurar bus master");
            }
            Err(e) => {
                summary.push(format!("gfx-P: FALLA (habilitar bus master: {e})"));
                if std::env::var("POLARIS_FASE5").ok().as_deref() == Some("1") {
                    summary.push("gfx-Q: SALTADO (sin bus master)".into());
                    summary.push("gfx-R: SALTADO (sin bus master)".into());
                }
                if std::env::var("POLARIS_AISLAMIENTO").ok().as_deref() == Some("1") {
                    summary.push("gfx-S: SALTADO (sin bus master)".into());
                }
                if std::env::var("POLARIS_TLB").ok().as_deref() == Some("1") {
                    summary.push("gfx-V: SALTADO (sin bus master)".into());
                }
                if std::env::var("POLARIS_VMID_SWEEP").ok().as_deref() == Some("1") {
                    summary.push("gfx-T: SALTADO (sin bus master)".into());
                }
                if std::env::var("POLARIS_KCQ").ok().as_deref() == Some("1") {
                    summary.push("gfx-U: SALTADO (sin bus master)".into());
                }
                if std::env::var("POLARIS_KCQ2").ok().as_deref() == Some("1") {
                    summary.push("gfx-W: SALTADO (sin bus master)".into());
                }
                if std::env::var("POLARIS_FALLOS").ok().as_deref() == Some("1") {
                    summary.push("gfx-X: SALTADO (sin bus master)".into());
                }
                save(text, &summary);
            }
        }
    }
    paso("GFX: fin");
    summary
}

/// Etapa P, primer acceso SDMA con VMID1: tablas en VRAM y destino en memoria
/// de usuario fijada por VFIO. Se ejecuta tras K y siempre en la misma sesión.
fn vmid1_stage(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    memsize: u64,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) {
    use polaris_pro_core::vm::{Vm, PD_BYTES};
    const VM_TABLE_VRAM: u64 = 0x1100_0000;
    const VM_SCRATCH_VRAM: u64 = 0x1105_0000;
    const VM_IB_VRAM: u64 = VM_SCRATCH_VRAM + 0x1000;
    const VA: u64 = 0x1_0000_0000;
    if !summary.iter().any(|l| l.starts_with("gfx-K: OK")) {
        summary.push("gfx-P: SALTADO (K no pasó)".into());
        save(text, summary);
        return;
    }
    if memsize < VM_IB_VRAM + 0x1000 {
        summary.push("gfx-P: FALLA (VRAM insuficiente)".into());
        save(text, summary);
        return;
    }
    paso("P: VMID1, SDMA indirecto (EMPEZADA)");
    summary.push("gfx-P: EMPEZADA (VMID1: IB SDMA -> página host)".into());
    save(text, summary);
    let _ = writeln!(
        text,
        "\n== P: VMID1 (directorio propio, IB SDMA -> usuario)"
    );
    let iova = 0x4010_0000;
    let result = (|| -> Result<String, String> {
        let host = vfio
            .map_dma(iova, 4096)
            .map_err(|e| format!("MAP_DMA {iova:#x}: {e}"))?;
        let fb = smu_load::vram_mc_base(card);
        let vm = Vm::with_tables(1, fb + VM_TABLE_VRAM, fb + VM_TABLE_VRAM + PD_BYTES, VA, 1)
            .map_err(|e| format!("layout: {e:?}"))?;
        let layout = RingLayout::new(GFX_RINGS_VRAM, fb);
        // El fence del anillo (VMID0) va a una palabra distinta de la misma
        // página host por GART. K ya validó ese camino; P lo usa sólo para no
        // depender de leer VRAM tras un posible fallo de VMID1.
        let gart = polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, fb, iova)
            .map_err(|e| format!("layout GART del fence: {e:?}"))?;
        paso("P: GART VMID0 para fence visible en host");
        polaris_linux::gart::enable(card, &gart).map_err(|e| format!("GART para fence: {e:?}"))?;
        paso("P: publicar SDMA con VMID1 y esperar fence + escritura");
        let result = vm_context::probe_sdma(
            card,
            &layout,
            &vm,
            fb + VM_SCRATCH_VRAM,
            &host,
            gart.gpu_page + 8,
            text,
            &mut |s| paso(s),
        );
        paso("P: probe_sdma retornó");
        // `probe_sdma` deshabilita SDMA y VMID1 antes de que `host` se desmapee.
        // GART VMID0 sigue activa hasta que el fence ya no pueda escribir.
        polaris_linux::gart::disable(card);
        paso("P: GART VMID0 deshabilitado");
        match result {
            Ok(()) => Ok(format!(
                "VMID1 IB SDMA: VA {VA:#x} -> IOVA {iova:#x}, host {:#x}",
                host.read32(0)
            )),
            Err(e) => {
                // No desmapear tras un fallo de VM: VFIO_IOMMU_UNMAP_DMA puede
                // quedar esperando una invalidación DMAR y dejar la corrida sin
                // resumen. El kernel limpia la asignación al cerrar VFIO.
                std::mem::forget(host);
                Err(e)
            }
        }
    })();
    summary.pop();
    summary.push(match result {
        Ok(ok) => format!("gfx-P: OK ({ok})"),
        Err(e) => format!("gfx-P: FALLA ({e})"),
    });
    save(text, summary);
}

/// Etapas Q/R de fase 5: buffers reales y remapeo sparse, tras el control P.
fn buffers_stage(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    memsize: u64,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) {
    use polaris_pro_core::buffer::{BufferPool, BLOCK};
    use polaris_pro_core::vm::{Vm, PD_BYTES};
    const VM_TABLE_VRAM: u64 = 0x1100_0000;
    const VM_SCRATCH_VRAM: u64 = 0x1105_0000;
    const POOL_VRAM: u64 = 0x1120_0000;
    const VA: u64 = 0x1_0000_0000;
    const HOST_IOVA: u64 = 0x4020_0000;
    const FENCE_IOVA: u64 = 0x4040_0000;
    if !summary.iter().any(|l| l.starts_with("gfx-P: OK")) {
        summary.push("gfx-Q: SALTADO (P no pasó)".into());
        summary.push("gfx-R: SALTADO (P no pasó)".into());
        save(text, summary);
        return;
    }
    if memsize < POOL_VRAM + 3 * BLOCK {
        summary.push("gfx-Q: FALLA (VRAM insuficiente)".into());
        summary.push("gfx-R: SALTADO (Q no pasó)".into());
        save(text, summary);
        return;
    }
    paso("Q/R: buffers reales y remapeo sparse (EMPEZADA)");
    summary.push("gfx-Q: EMPEZADA (64 KiB usuario -> VRAM -> usuario)".into());
    summary.push("gfx-R: SALTADO (Q todavía no terminó)".into());
    save(text, summary);
    let _ = writeln!(text, "\n== Q/R: buffers reales y remapeo sparse de 64 KiB");
    let result = (|| -> Result<polaris_linux::buffers::BufferReport, polaris_linux::buffers::BufferError> {
        let fb = smu_load::vram_mc_base(card);
        let vm = Vm::with_tables(1, fb + VM_TABLE_VRAM, fb + VM_TABLE_VRAM + PD_BYTES, VA, 1)
            .map_err(|e| polaris_linux::buffers::BufferError {
                stage: polaris_linux::buffers::Stage::Buffers,
                message: format!("layout: {e:?}"),
            })?;
        let layout = RingLayout::new(GFX_RINGS_VRAM, fb);
        let host = vfio.map_dma(HOST_IOVA, (2 * BLOCK) as usize).map_err(|e| {
            polaris_linux::buffers::BufferError {
                stage: polaris_linux::buffers::Stage::Buffers,
                message: format!("MAP_DMA {HOST_IOVA:#x}: {e}"),
            }
        })?;
        let fence = match vfio.map_dma(FENCE_IOVA, 4096) {
            Ok(f) => f,
            Err(e) => {
                drop(host);
                return Err(polaris_linux::buffers::BufferError {
                    stage: polaris_linux::buffers::Stage::Buffers,
                    message: format!("MAP_DMA fence {FENCE_IOVA:#x}: {e}"),
                });
            }
        };
        let gart = match polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, fb, FENCE_IOVA) {
            Ok(g) => g,
            Err(e) => {
                drop(host);
                drop(fence);
                return Err(polaris_linux::buffers::BufferError {
                    stage: polaris_linux::buffers::Stage::Buffers,
                    message: format!("layout GART: {e:?}"),
                });
            }
        };
        paso("Q/R: habilitar GART para fences visibles en host");
        polaris_linux::gart::enable(card, &gart).map_err(|e| polaris_linux::buffers::BufferError {
            stage: polaris_linux::buffers::Stage::Buffers,
            message: format!("GART: {e:?}"),
        })?;
        let mut pool = BufferPool::<2>::new(POOL_VRAM, 2 * BLOCK).map_err(|e| {
            polaris_linux::buffers::BufferError {
                stage: polaris_linux::buffers::Stage::Buffers,
                message: format!("pool: {e:?}"),
            }
        })?;
        let mut trace = |line: &str| {
            if line.starts_with("Q: copia bidireccional verificada; R:") {
                summary.pop();
                summary.push("gfx-R: EMPEZADA (desmapear, invalidar TLB y remapear 64 KiB)".into());
                save(text, summary);
            }
            paso(line);
        };
        let result = polaris_linux::buffers::probe_buffers(
            card,
            &layout,
            &vm,
            fb + VM_SCRATCH_VRAM,
            &mut pool,
            &host,
            gart.gpu_page,
            &fence,
            &mut trace,
        );
        paso("Q/R: probe_buffers retornó; apagar GART");
        polaris_linux::gart::disable(card);
        match result {
            Ok(report) => {
                pool.free(report.first).expect("buffer Q libre");
                pool.free(report.second).expect("buffer R libre");
                drop(host);
                drop(fence);
                Ok(report)
            }
            Err(error) => {
                // Tras un fallo de VM/fence no se puede asegurar que UNMAP_DMA no espere
                // una invalidación DMAR. VFIO liberará estas páginas al cerrar.
                std::mem::forget(host);
                std::mem::forget(fence);
                Err(error)
            }
        }
    })();
    summary.pop();
    summary.pop();
    match result {
        Ok(report) => {
            let _ = writeln!(text, "Q/R: {report:?}");
            summary.push(
                "gfx-Q: OK (64 KiB usuario -> VRAM -> usuario, 32768 dwords verificados)".into(),
            );
            summary.push(format!(
                "gfx-R: OK (remap 64 KiB {:#x} -> {:#x}, buffer anterior y guarda intactos, fault {:#x})",
                report.first_mc, report.second_mc, report.fault
            ));
        }
        Err(error) => {
            let _ = writeln!(text, "Q/R: {error:?}");
            match error.stage {
                polaris_linux::buffers::Stage::Buffers => {
                    summary.push(format!("gfx-Q: FALLA ({})", error.message));
                    summary.push("gfx-R: SALTADO (Q no pasó)".into());
                }
                polaris_linux::buffers::Stage::Remap => {
                    summary.push("gfx-Q: OK (copia bidireccional verificada antes de R)".into());
                    summary.push(format!("gfx-R: FALLA ({})", error.message));
                }
            }
        }
    }
    save(text, summary);
}

/// Etapa S: aislamiento real entre VMID1 y VMID2, tras P/Q/R como controles.
fn isolation_stage(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    memsize: u64,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) {
    use polaris_pro_core::buffer::BLOCK;
    use polaris_pro_core::vm::Vm;
    const HOST1: u64 = 0x4020_0000;
    const HOST2: u64 = 0x4040_0000;
    const FENCE: u64 = 0x4060_0000;
    const VA: u64 = 0x1_0000_0000;
    const POOL_VRAM: u64 = 0x1120_0000;
    if !summary.iter().any(|l| l.starts_with("gfx-R: OK")) {
        summary.push("gfx-S: SALTADO (R no pasó)".into());
        save(text, summary);
        return;
    }
    if memsize < POOL_VRAM + 4 * BLOCK {
        summary.push("gfx-S: FALLA (VRAM insuficiente para tres buffers y guarda)".into());
        save(text, summary);
        return;
    }
    paso("S: aislamiento VMID1/VMID2 (EMPEZADA)");
    summary.push("gfx-S: EMPEZADA (misma VA, respaldos distintos y remap solo VMID1)".into());
    save(text, summary);
    let _ = writeln!(text, "\n== S: aislamiento VMID1/VMID2 y remap selectivo");
    let result = (|| -> Result<polaris_linux::isolation::IsolationReport, String> {
        let fb = smu_load::vram_mc_base(card);
        let vms = [
            Vm::with_tables(1, fb + 0x1100_0000, fb + 0x1104_0000, VA, 1)
                .map_err(|e| format!("VMID1: {e:?}"))?,
            Vm::with_tables(2, fb + 0x1108_0000, fb + 0x110c_0000, VA, 1)
                .map_err(|e| format!("VMID2: {e:?}"))?,
        ];
        let host1 = vfio
            .map_dma(HOST1, (2 * BLOCK) as usize)
            .map_err(|e| format!("MAP_DMA VMID1 {HOST1:#x}: {e}"))?;
        let host2 = match vfio.map_dma(HOST2, (2 * BLOCK) as usize) {
            Ok(h) => h,
            Err(e) => {
                drop(host1);
                return Err(format!("MAP_DMA VMID2 {HOST2:#x}: {e}"));
            }
        };
        let fence = match vfio.map_dma(FENCE, 4096) {
            Ok(f) => f,
            Err(e) => {
                drop(host1);
                drop(host2);
                return Err(format!("MAP_DMA fence {FENCE:#x}: {e}"));
            }
        };
        let gart = match polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, fb, FENCE) {
            Ok(g) => g,
            Err(e) => {
                drop(host1);
                drop(host2);
                drop(fence);
                return Err(format!("GART: {e:?}"));
            }
        };
        paso("S: habilitar GART para los fences");
        polaris_linux::gart::enable(card, &gart).map_err(|e| format!("GART: {e:?}"))?;
        let layout = RingLayout::new(GFX_RINGS_VRAM, fb);
        let result = polaris_linux::isolation::probe_isolation(
            card,
            &layout,
            &vms,
            [fb + 0x1110_0000, fb + 0x1111_0000],
            [&host1, &host2],
            gart.gpu_page,
            &fence,
            &mut |s| paso(s),
        );
        paso("S: probe_isolation retornó; apagar GART");
        polaris_linux::gart::disable(card);
        match result {
            Ok(report) => {
                drop(host1);
                drop(host2);
                drop(fence);
                Ok(report)
            }
            Err(error) => {
                // En fallo de VM/fence, VFIO liberará las páginas al cerrar.
                std::mem::forget(host1);
                std::mem::forget(host2);
                std::mem::forget(fence);
                Err(error)
            }
        }
    })();
    summary.pop();
    match result {
        Ok(report) => {
            let _ = writeln!(text, "S: {report:?}");
            summary.push(format!(
                "gfx-S: OK (VMID1 {:#x}, VMID2 {:#x}, remap VMID1 {:#x}; {} dwords, 16 PTE buffer VMID2 intactas, fault {:#x})",
                report.first_mc, report.second_mc, report.remapped_mc, report.checked, report.fault
            ));
        }
        Err(error) => {
            let _ = writeln!(text, "S: {error}");
            summary.push(format!("gfx-S: FALLA ({error})"));
        }
    }
    save(text, summary);
}

/// Etapa V: preservación de la TLB de VMID2. Prueba la entrada *stale* que la
/// etapa S no puede distinguir: remapa la PTE de VMID2 sin invalidar su TLB y
/// verifica que la re-lectura dé el respaldo OLD (TLB preservada); luego invalida
/// solo VMID2 (debe dar NEW) y solo VMID1 (VMID2 sigue NEW, sin fault).
fn tlb_stage(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    memsize: u64,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) {
    use polaris_pro_core::buffer::BLOCK;
    use polaris_pro_core::vm::Vm;
    // IOVAs propios (no chocan con S: 0x4020/0x4040/0x4060).
    const HOST1: u64 = 0x40a0_0000;
    const HOST2: u64 = 0x40c0_0000;
    const FENCE: u64 = 0x40e0_0000;
    const VA: u64 = 0x1_0000_0000;
    const POOL_VRAM: u64 = 0x1120_0000;
    if memsize < POOL_VRAM + 4 * BLOCK {
        summary.push("gfx-V: FALLA (VRAM insuficiente para tres buffers y guarda)".into());
        save(text, summary);
        return;
    }
    paso("V: preservación de la TLB de VMID2 (EMPEZADA)");
    summary.push(
        "gfx-V: EMPEZADA (entrada stale, remap sin invalidación, invalidación por VMID)".into(),
    );
    save(text, summary);
    let _ = writeln!(
        text,
        "\n== V: preservación de la TLB de VMID2 (stale / invalidación por VMID)"
    );
    let result = (|| -> Result<polaris_linux::isolation::TlbReport, String> {
        let fb = smu_load::vram_mc_base(card);
        let vms = [
            Vm::with_tables(1, fb + 0x1100_0000, fb + 0x1104_0000, VA, 1)
                .map_err(|e| format!("VMID1: {e:?}"))?,
            Vm::with_tables(2, fb + 0x1108_0000, fb + 0x110c_0000, VA, 1)
                .map_err(|e| format!("VMID2: {e:?}"))?,
        ];
        let host1 = vfio
            .map_dma(HOST1, (2 * BLOCK) as usize)
            .map_err(|e| format!("MAP_DMA VMID1 {HOST1:#x}: {e}"))?;
        let host2 = match vfio.map_dma(HOST2, (2 * BLOCK) as usize) {
            Ok(h) => h,
            Err(e) => {
                drop(host1);
                return Err(format!("MAP_DMA VMID2 {HOST2:#x}: {e}"));
            }
        };
        let fence = match vfio.map_dma(FENCE, 4096) {
            Ok(f) => f,
            Err(e) => {
                drop(host1);
                drop(host2);
                return Err(format!("MAP_DMA fence {FENCE:#x}: {e}"));
            }
        };
        let gart = match polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, fb, FENCE) {
            Ok(g) => g,
            Err(e) => {
                drop(host1);
                drop(host2);
                drop(fence);
                return Err(format!("GART: {e:?}"));
            }
        };
        paso("V: habilitar GART para los fences");
        polaris_linux::gart::enable(card, &gart).map_err(|e| format!("GART: {e:?}"))?;
        let layout = RingLayout::new(GFX_RINGS_VRAM, fb);
        let result = polaris_linux::isolation::probe_tlb_preservation(
            card,
            &layout,
            &vms,
            [fb + 0x1110_0000, fb + 0x1111_0000],
            [&host1, &host2],
            gart.gpu_page,
            &fence,
            &mut |s| paso(s),
        );
        paso("V: probe_tlb_preservation retornó; apagar GART");
        polaris_linux::gart::disable(card);
        match result {
            Ok(report) => {
                drop(host1);
                drop(host2);
                drop(fence);
                Ok(report)
            }
            Err(error) => {
                // En fallo de VM/fence, VFIO liberará las páginas al cerrar.
                std::mem::forget(host1);
                std::mem::forget(host2);
                std::mem::forget(fence);
                Err(error)
            }
        }
    })();
    summary.pop();
    match result {
        Ok(report) => {
            let _ = writeln!(text, "V: {report:?}");
            summary.push(format!(
                "gfx-V: OK (TLB VMID2: stale {:#x} = OLD preservado, fresh {:#x} = NEW tras invalidar, fault {:#x})",
                report.stale_read, report.fresh_read, report.fault
            ));
        }
        Err(error) => {
            let _ = writeln!(text, "V: {error}");
            summary.push(format!("gfx-V: FALLA ({error})"));
        }
    }
    save(text, summary);
}

/// Etapa X: fallo de página no residente y de protección bajo VMID3, con IV en
/// el IH, limpieza del registro, residencia + invalidación y reenvío.
fn fault_stage(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    memsize: u64,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) {
    use polaris_pro_core::vm::{Vm, PD_BYTES};
    // IOVAs propios: W usa 0x4100_0000..+6 páginas.
    const HOST: u64 = 0x4120_0000;
    const FENCE: u64 = 0x4121_0000;
    const IH: u64 = 0x4130_0000;
    const VM_TABLE_VRAM: u64 = 0x1100_0000;
    const VM_SCRATCH_VRAM: u64 = 0x1105_0000;
    const VA: u64 = 0x1_0000_0000;
    if !summary.iter().any(|l| l.starts_with("gfx-P: OK")) {
        summary.push("gfx-X: SALTADO (P no pasó)".into());
        save(text, summary);
        return;
    }
    if memsize < VM_SCRATCH_VRAM + 2 * 4096 {
        summary.push("gfx-X: FALLA (VRAM insuficiente)".into());
        save(text, summary);
        return;
    }
    paso("X: fallos de VM y recuperación (EMPEZADA)");
    summary.push(
        "gfx-X: EMPEZADA (no residente -> dummy + IV, recuperar; escritura a RO)".into(),
    );
    save(text, summary);
    let _ = writeln!(
        text,
        "\n== X: fallos de VM (página no residente y protección) y recuperación"
    );
    let result = (|| -> Result<polaris_linux::faults::FaultReport, String> {
        let fb = smu_load::vram_mc_base(card);
        let vm = Vm::with_tables(3, fb + VM_TABLE_VRAM, fb + VM_TABLE_VRAM + PD_BYTES, VA, 1)
            .map_err(|e| format!("layout: {e:?}"))?;
        let host = vfio
            .map_dma(HOST, 2 * 4096)
            .map_err(|e| format!("MAP_DMA {HOST:#x}: {e}"))?;
        let fence = match vfio.map_dma(FENCE, 4096) {
            Ok(f) => f,
            Err(e) => {
                drop(host);
                return Err(format!("MAP_DMA fence {FENCE:#x}: {e}"));
            }
        };
        let ih = match vfio.map_dma(IH, rings::IH_HOST_BYTES as usize) {
            Ok(i) => i,
            Err(e) => {
                drop(host);
                drop(fence);
                return Err(format!("MAP_DMA IH {IH:#x}: {e}"));
            }
        };
        let gart = polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, fb, FENCE)
            .map_err(|e| format!("GART: {e:?}"))?;
        paso("X: habilitar GART para los fences");
        polaris_linux::gart::enable(card, &gart).map_err(|e| format!("GART: {e:?}"))?;
        let layout = RingLayout::new(GFX_RINGS_VRAM, fb);
        let result = polaris_linux::faults::probe_fault_recovery(
            card,
            &layout,
            &vm,
            fb + VM_SCRATCH_VRAM,
            &host,
            &ih,
            gart.gpu_page,
            &fence,
            &mut |s| paso(s),
        );
        paso("X: probe_fault_recovery retornó; apagar GART");
        polaris_linux::gart::disable(card);
        match result {
            Ok(report) => {
                drop(host);
                drop(fence);
                drop(ih);
                Ok(report)
            }
            Err(error) => {
                // Tras un fallo de VM/fence VFIO libera las páginas al cerrar.
                std::mem::forget(host);
                std::mem::forget(fence);
                std::mem::forget(ih);
                Err(error)
            }
        }
    })();
    summary.pop();
    match result {
        Ok(r) => {
            let _ = writeln!(text, "X: {r:x?}");
            summary.push(format!(
                "gfx-X: OK (no residente VMID{} página {:#x} PROT {:#x} IV {:#x} -> recuperada {:#x}; RO página {:#x} PROT {:#x} IV {:#x}; cliente {}; STATUS final {:#x})",
                r.not_present.vmid,
                r.not_present.page,
                r.not_present.protections,
                r.not_present_iv.unwrap_or(0),
                r.recovered,
                r.protection.page,
                r.protection.protections,
                r.protection_iv.unwrap_or(0),
                r.not_present.block(),
                r.final_status
            ));
        }
        Err(error) => {
            let _ = writeln!(text, "X: {error}");
            summary.push(format!("gfx-X: FALLA ({error})"));
        }
    }
    save(text, summary);
}

/// Último control que debe pasar antes de otra etapa opcional. P siempre se
/// ejecuta primero; Q/R y S solo se exigen si sus opciones fueron solicitadas,
/// y T únicamente bloquea la KCQ cuando el barrido formaba parte de la tanda.
fn missing_requested_control(
    lines: &[String],
    phase5: bool,
    isolation: bool,
    sweep: bool,
) -> Option<&'static str> {
    let buffers = phase5 || isolation;
    for (required, stage) in [
        (true, "P"),
        (buffers, "Q"),
        (buffers, "R"),
        (isolation, "S"),
        (sweep, "T"),
    ] {
        if required
            && !lines
                .iter()
                .any(|line| line.starts_with(&format!("gfx-{stage}: OK")))
        {
            return Some(stage);
        }
    }
    None
}

/// Etapa T: los quince contextos VMID 1-15 con traducciones independientes.
/// Reutiliza la sonda SDMA de P para cada contexto y comprueba las 15 páginas
/// host después de cada una, de modo que una escritura cruzada queda registrada.
fn sweep_stage(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    memsize: u64,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) {
    const TABLES: u64 = 0x1200_0000;
    const IOVA: u64 = 0x4080_0000;
    let phase5 = std::env::var("POLARIS_FASE5").ok().as_deref() == Some("1");
    let isolation = std::env::var("POLARIS_AISLAMIENTO").ok().as_deref() == Some("1");
    if let Some(control) = missing_requested_control(summary, phase5, isolation, false) {
        summary.push(format!("gfx-T: SALTADO (control {control} no pasó)"));
        save(text, summary);
        return;
    }
    if memsize < TABLES + vmid_sweep::STRIDE * vmid_sweep::CONTEXTS as u64 {
        summary.push("gfx-T: FALLA (VRAM insuficiente para 15 contextos)".into());
        save(text, summary);
        return;
    }
    paso("T: barrido VMID 1-15 (EMPEZADA)");
    summary.push("gfx-T: EMPEZADA (15 VMID, una página host por contexto)".into());
    save(text, summary);
    let _ = writeln!(
        text,
        "\n== T: VMID 1-15, misma VA y respaldo host distinto por contexto"
    );
    let result = (|| -> Result<vmid_sweep::SweepReport, String> {
        let mut targets = Vec::new();
        for i in 0..vmid_sweep::CONTEXTS {
            let iova = IOVA + i as u64 * 0x1000;
            match vfio.map_dma(iova, 4096) {
                Ok(t) => targets.push(t),
                Err(e) => {
                    drop(targets);
                    return Err(format!("MAP_DMA VMID{} {iova:#x}: {e}", i + 1));
                }
            }
        }
        let fb = smu_load::vram_mc_base(card);
        let layout = RingLayout::new(GFX_RINGS_VRAM, fb);
        let refs: [&dyn HostMem; vmid_sweep::CONTEXTS] =
            std::array::from_fn(|i| &targets[i] as &dyn HostMem);
        let result = vmid_sweep::probe_sweep(
            card,
            &layout,
            fb + TABLES,
            refs,
            GART_TABLE_VRAM,
            &mut |s| paso(s),
        );
        match result {
            Ok(report) => {
                drop(targets);
                Ok(report)
            }
            Err(e) => {
                // Como en P/Q/R/S: tras un fallo de VM no se hace UNMAP_DMA.
                std::mem::forget(targets);
                Err(e)
            }
        }
    })();
    summary.pop();
    match result {
        Ok(report) => {
            let _ = writeln!(text, "T: {report:?}");
            summary.push(format!(
                "gfx-T: OK ({} VMID, {} comprobaciones cruzadas, fault {:#x})",
                report.contexts, report.checked, report.fault
            ));
        }
        Err(e) => {
            let _ = writeln!(text, "T: {e}");
            summary.push(format!("gfx-T: FALLA ({e})"));
        }
    }
    save(text, summary);
}

const KCQ_OK_PREFIX: &str = "gfx-U: OK (KCQ VMID8 vía runlist MEC:";
/// ZK descartó la cola; pasa solo si después el reset del bus y el arranque salen bien.
const KCQ_PENDING: &str = "gfx-ZK: PENDIENTE (falta el reset del bus;";

fn kcq_succeeded(lines: &[String]) -> bool {
    lines.iter().any(|line| line.starts_with(KCQ_OK_PREFIX))
}

/// U depende tanto de los controles VM como de la KIQ que transporta su runlist.
fn missing_kcq_control(
    lines: &[String],
    phase5: bool,
    isolation: bool,
    sweep: bool,
) -> Option<&'static str> {
    if !lines.iter().any(|line| line.starts_with("gfx-J: OK")) {
        return Some("J");
    }
    missing_requested_control(lines, phase5, isolation, sweep)
}

/// Etapa U: cola de cómputo de usuario registrada en HWS por la KIQ de J.
/// GFX8 asigna VMID8 a KFD; ring/EOP/WB salen por VA del proceso. El IB MES y
/// el MQD usan direcciones GART/VMID0 como en KFD, con respaldo en páginas host.
#[allow(clippy::too_many_arguments)]
fn kcq_stage(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    memsize: u64,
    ucode_status: u32,
    recover: bool,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) {
    // ZK (recover): la misma cola, colgada en una puerta y descartada con
    // reset_queues. Las páginas host quedan mapeadas: el resultado espera al
    // reset del bus (KCQ_PENDING), que demuestra que la GPU ya no puede hacer DMA.
    let tag = if recover { "gfx-ZK" } else { "gfx-U" };
    const TABLES: u64 = 0x1240_0000;
    const IOVA: u64 = 0x4081_0000;
    let phase5 = std::env::var("POLARIS_FASE5").ok().as_deref() == Some("1");
    let isolation = std::env::var("POLARIS_AISLAMIENTO").ok().as_deref() == Some("1");
    let sweep = std::env::var("POLARIS_VMID_SWEEP").ok().as_deref() == Some("1");
    // Captura pre-reset del fault GMC al timeout (opt-in, vía --diag-post-reset):
    // el único registro que sobrevive a la decisión fault vs estancamiento EOP_FLUSH.
    let pre_fault = std::env::var("POLARIS_PRE_FAULT").ok().as_deref() == Some("1");
    if let Some(control) = missing_kcq_control(summary, phase5, isolation, sweep) {
        summary.push(format!("{tag}: SALTADO (control {control} no pasó)"));
        save(text, summary);
        return;
    }
    if memsize < TABLES + kcq::REGION_BYTES {
        summary.push(format!("{tag}: FALLA (VRAM insuficiente para la KCQ)"));
        save(text, summary);
        return;
    }
    if recover {
        paso("ZK: KCQ colgada y reset_queues (EMPEZADA)");
        summary.push("gfx-ZK: EMPEZADA (KCQ en WAIT_REG_MEM, reset_queues por la KIQ)".into());
    } else {
        paso("U: cola KCQ de usuario con VMID8 y runlist MEC (EMPEZADA)");
        summary.push("gfx-U: EMPEZADA (KCQ HWS con VMID8, fence en host)".into());
    }
    save(text, summary);
    let _ = writeln!(
        text,
        "\n== U: KCQ de usuario, ring/EOP/WB en VA de VMID8; IB/MQD por GART de VMID0"
    );
    // Solo contiene qué leer después, no lecturas hechas mientras la GPU puede
    // estar colgada. El plan se marca post-reset: abrir/cerrar VFIO puede
    // borrar el estado original del timeout.
    let deferred_path = PathBuf::from(std::env::var_os("POLARIS_DIAG_OUT").unwrap_or_default())
        .join("kcq-timeout-plan.txt");
    let result = (|| -> Result<kcq::KcqReport, String> {
        let fb = smu_load::vram_mc_base(card);
        let compute_layout = compute::ComputeLayout::new(COMPUTE_VRAM, fb, memsize)
            .map_err(|e| format!("layout KIQ/runlist: {e:?}"))?;
        let host = vfio
            .map_dma(IOVA, kcq::HOST_BYTES)
            .map_err(|e| format!("MAP_DMA {IOVA:#x}: {e}"))?;
        let gart = match polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, fb, IOVA) {
            Ok(g) => g,
            Err(e) => {
                drop(host);
                return Err(format!("layout GART runlist: {e:?}"));
            }
        };
        paso("U: GART PTE0 salida, PTE1 IB MES y PTE2 MQD HWS");
        if let Err(e) = polaris_linux::gart::enable(card, &gart) {
            drop(host);
            return Err(format!("GART runlist: {e:?}"));
        }
        for (pte_index, host_offset) in [
            (1, kcq::RUNLIST_IB_HOST_OFFSET),
            (2, kcq::HWS_MQD_HOST_OFFSET),
        ] {
            if let Err(e) = polaris_linux::gart::map_host_page(
                card,
                &gart,
                pte_index,
                IOVA + host_offset as u64,
            ) {
                polaris_linux::gart::disable(card);
                drop(host);
                return Err(format!("GART PTE{pte_index} runlist: {e:?}"));
            }
        }
        let ib = polaris_linux::runlist::GttBuffer {
            gpu_addr: kcq::RUNLIST_IB_GTT,
            mem: &host,
            offset: kcq::RUNLIST_IB_HOST_OFFSET,
        };
        let _ = writeln!(
            text,
            "U GTT: IB {:#x} (host +{:#x}), MQD {:#x} (host +{:#x})",
            ib.gpu_addr,
            ib.offset,
            kcq::HWS_MQD_GTT,
            kcq::HWS_MQD_HOST_OFFSET
        );
        let bar = match vfio.map_bar2() {
            Ok(b) => b,
            Err(e) => {
                polaris_linux::gart::disable(card);
                drop(host);
                return Err(format!("BAR2: {e}"));
            }
        };
        let old = polaris_linux::doorbell::enable_aperture(card, true);
        let mut bell = KiqBell(&bar);
        let operation = (|| -> Result<kcq::KcqReport, String> {
            let runlist_log = std::cell::RefCell::new(String::new());
            let request = polaris_linux::runlist::MapRequest {
                process: polaris_linux::runlist::ProcessMap {
                    queue: kcq::queue_map(),
                    pd_pfn: ((fb + TABLES) >> 12) as u32,
                    pasid: 1,
                },
                preceding: None,
                sh: [0; 4],
                vmid_mask: 1 << kcq::HWS_VMID,
                queue_mask: 1,
                emit_set_resources: true,
            };
            let mut map_queue =
                |card: &mut dyn Card, bell: &mut dyn compute::DoorbellBar, sh: [u32; 4]| {
                    let map = compute::kiq_map_queue(
                        card,
                        Some(bell),
                        &compute_layout,
                        ucode_status,
                        polaris_linux::runlist::MapRequest { sh, ..request },
                        ib,
                        &mut |s| paso(s),
                    )
                    .map_err(|e| format!("runlist/MAP_QUEUES: {e:?}"))?;
                    let _ = writeln!(runlist_log.borrow_mut(), "U runlist map: {map:?}");
                    Ok(())
                };
            let mut unmap_queue =
                |card: &mut dyn Card, bell: &mut dyn compute::DoorbellBar, _sh: [u32; 4]| {
                    let unmap = compute::kiq_unmap_queue(
                        card,
                        Some(bell),
                        &compute_layout,
                        ucode_status,
                        &mut |s| paso(s),
                    )
                    .map_err(|e| format!("UNMAP_QUEUES: {e:?}"))?;
                    let _ = writeln!(runlist_log.borrow_mut(), "U runlist unmap: {unmap:?}");
                    Ok(())
                };
            let mut reset_queue = |card: &mut dyn Card,
                                   bell: &mut dyn compute::DoorbellBar,
                                   target: compute::ResetTarget| {
                let reset = compute::kiq_reset_queues(
                    card,
                    Some(bell),
                    &compute_layout,
                    ucode_status,
                    target,
                    &mut |s| paso(s),
                );
                let _ = writeln!(
                    runlist_log.borrow_mut(),
                    "ZK reset_queues {target:?}: {reset:?}"
                );
                match reset {
                    Ok(_) => Ok(kcq::ResetOutcome::Discarded),
                    Err(compute::Error::PreemptionFailed(doorbell)) => {
                        Ok(kcq::ResetOutcome::Abandoned(doorbell))
                    }
                    Err(e) => Err(format!("{e:?}")),
                }
            };
            let report = kcq::probe_kcq(
                card,
                Some(&mut bell),
                fb,
                TABLES,
                &host,
                ucode_status,
                Some(&mut map_queue),
                Some(&mut unmap_queue),
                if recover {
                    Some(&mut reset_queue)
                } else {
                    None
                },
                pre_fault,
                &mut |s| paso(s),
            );
            text.push_str(&runlist_log.borrow());
            let report = report.map_err(|e| match e {
                kcq::Error::Timeout {
                    proof,
                    release,
                    diagnostic,
                    pre_fault,
                    ..
                } => {
                    let pre_fault_line = match pre_fault {
                        Some([status, addr, mcclient]) => {
                            // gmc_8_1 VM_CONTEXT1_PROTECTION_FAULT_STATUS:
                            // VMID bits 25-29, PROTECTIONS bits 0-7 (r=0x8 w=0x10 x=0x20).
                            let vmid = (status >> 25) & 0x1f;
                            let prot = status & 0xff;
                            let desc = if status == 0 {
                                "sin fault -> estancamiento EOP_FLUSH/cache".to_string()
                            } else {
                                format!(
                                    "fault VMID{vmid} prot={prot:#x} (read={} write={} exec={} KCQ={})",
                                    prot & 0x8 != 0,
                                    prot & 0x10 != 0,
                                    prot & 0x20 != 0,
                                    vmid == kcq::HWS_VMID
                                )
                            };
                            format!(
                                "pre-fault GMC (antes del reset): status={status:#x} addr={addr:#x} mcclient={mcclient:#x} => {desc}\n"
                            )
                        }
                        None => String::new(),
                    };
                    let _ = write_synced(
                        &deferred_path,
                        format!(
                            "plan opcional; pre-fault = captura original antes del reset, el resto es post-reset\n\
                             proof={proof:#x} release={release:#x}\n\
                             {}SRBM select={:#x} restore={:#x}\n{}",
                            pre_fault_line,
                            diagnostic.srbm_select,
                            diagnostic.srbm_restore,
                            diagnostic
                                .regs
                                .iter()
                                .map(|(name, reg)| format!("{name}: {reg:#x}\n"))
                                .collect::<String>()
                        ),
                    );
                    match pre_fault {
                        Some([status, addr, mcclient]) => format!(
                            "Timeout: proof={proof:#x}, release={release:#x}; pre-fault status={status:#x} addr={addr:#x} mcclient={mcclient:#x} (ver kcq-timeout-plan.txt)"
                        ),
                        None => format!(
                            "Timeout: proof={proof:#x}, release={release:#x}; ver kcq-timeout-plan.txt (post-reset opcional)"
                        ),
                    }
                }
                other => format!("{other:?}"),
            })?;
            Ok(report)
        })();
        polaris_linux::doorbell::enable_aperture(card, old != 0);
        paso("U: apagar GART antes de liberar las páginas del runlist");
        polaris_linux::gart::disable(card);
        match operation {
            Ok(report) if !recover => {
                drop(host);
                Ok(report)
            }
            other => {
                // Sin desmapear: tras un timeout o un descarte, solo el reset
                // del bus demuestra que la GPU ya no escribe en estas páginas.
                std::mem::forget(host);
                other
            }
        }
    })();
    summary.pop();
    if recover {
        match result {
            Ok(report) => {
                let _ = writeln!(text, "ZK: {report:?}");
                let h = report.hang.expect("ZK siempre informa el cuelgue");
                let steps = format!(
                    "ranura {:?}, sigue tras PASID/doorbell/dequeue {:?}, {} us",
                    h.slot.map(|q| format!("MEC1/pipe0/q{q}")),
                    h.still_active,
                    h.reset_us
                );
                let outcome = match (h.removed_by, h.abandoned) {
                    (Some(by), _) => format!(
                        "sacada por {by:?} ({steps}); puerta abierta {} ms sin avance",
                        kcq::OPEN_GATE_US / 1000
                    ),
                    (None, Some(doorbell)) => format!(
                        "el MEC abandonó reset_queues (queue_doorbell_id0 {doorbell:#x}; {steps}); puerta cerrada"
                    ),
                    (None, None) => format!("la ranura no se vació ({steps}); puerta cerrada"),
                };
                summary.push(format!(
                    "{KCQ_PENDING} marca {:#x}; colgada sin marca posterior ni fence; {outcome})",
                    report.proof
                ));
            }
            Err(e) => {
                let _ = writeln!(text, "ZK: {e}");
                summary.push(format!("gfx-ZK: FALLA ({e})"));
            }
        }
        save(text, summary);
        return;
    }
    match result {
        Ok(report) => {
            let _ = writeln!(text, "U: {report:?}");
            let hqd_error = report
                .hqd_error
                .map_or_else(|| "n/a (HWS)".to_string(), |value| format!("{value:#x}"));
            summary.push(format!(
                "{KCQ_OK_PREFIX} WRITE_DATA {:#x}, RELEASE_MEM {:#x}, RPTR/write-back {:#x}, HQD_ERROR {}, fault {:#x})",
                report.proof, report.release, report.rptr, hqd_error, report.fault
            ));
        }
        Err(e) => {
            let _ = writeln!(text, "U: {e}");
            summary.push(format!("gfx-U: FALLA ({e})"));
        }
    }
    save(text, summary);
}

/// Etapa W: dos colas KCQ concurrentes (VMID8 y VMID9). Cada cola tiene su
/// propio anillo/EOP/WB/salida (región VRAM `TABLES2`, 2 x REGION_BYTES) y su
/// IB/MQD por GART (4 PTE). El registro en la runlist del MEC sigue
/// `pm_send_runlist` de KFD: UNA submission KIQ con SET_RESOURCES
/// (vmid_mask VMID8|VMID9, slots HWS sin la KIQ) y un RUN_LIST con
/// process_cnt=2 sobre un IB de 46 dwords (PASID 1 y 2). El pase exige el
/// fence de ambas.
fn kcq2_stage(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    memsize: u64,
    ucode_status: u32,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) {
    const TABLES2: u64 = 0x1300_0000;
    const IOVA2: u64 = 0x4100_0000;
    // Captura pre-reset de los 3 registros de fault del GMC si W hace timeout
    // (los latched distinguen un fault de KCQ de una cola sin EOP_FLUSH).
    let pre_fault = std::env::var("POLARIS_PRE_FAULT").ok().as_deref() == Some("1");
    if memsize < TABLES2 + 2 * kcq::REGION_BYTES {
        summary.push("gfx-W: FALLA (VRAM insuficiente para 2 KCQ)".into());
        save(text, summary);
        return;
    }
    paso("W: dos colas KCQ concurrentes VMID8+VMID9 (EMPEZADA)");
    summary.push("gfx-W: EMPEZADA (2 KCQ concurrentes, cada una fencea)".into());
    save(text, summary);
    let _ = writeln!(
        text,
        "\n== W: 2 KCQ concurrentes (VMID8 y VMID9), cada una con anillo/EOP/WB/salida"
    );
    let result = (|| -> Result<kcq::KcqPairReport, String> {
        let fb = smu_load::vram_mc_base(card);
        let compute_layout = compute::ComputeLayout::new(COMPUTE_VRAM, fb, memsize)
            .map_err(|e| format!("layout KIQ/runlist: {e:?}"))?;
        let host = vfio
            .map_dma(IOVA2, kcq::HOST2_BYTES)
            .map_err(|e| format!("MAP_DMA {IOVA2:#x}: {e}"))?;
        let gart = match polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, fb, IOVA2) {
            Ok(g) => g,
            Err(e) => {
                drop(host);
                return Err(format!("layout GART runlist2: {e:?}"));
            }
        };
        paso("W: GART PTE1-4 = IB8/MQD8/IB9/MQD9");
        if let Err(e) = polaris_linux::gart::enable(card, &gart) {
            drop(host);
            return Err(format!("GART runlist2: {e:?}"));
        }
        for (pte_index, host_offset) in [
            (1, kcq::IB8_HOST_OFF),
            (2, kcq::MQD8_HOST_OFF),
            (3, kcq::IB9_HOST_OFF),
            (4, kcq::MQD9_HOST_OFF),
        ] {
            if let Err(e) = polaris_linux::gart::map_host_page(
                card,
                &gart,
                pte_index,
                IOVA2 + host_offset as u64,
            ) {
                polaris_linux::gart::disable(card);
                drop(host);
                return Err(format!("GART PTE{pte_index} runlist2: {e:?}"));
            }
        }
        let ib8 = polaris_linux::runlist::GttBuffer {
            gpu_addr: kcq::IB8_GTT,
            mem: &host,
            offset: kcq::IB8_HOST_OFF,
        };
        let bar = match vfio.map_bar2() {
            Ok(b) => b,
            Err(e) => {
                polaris_linux::gart::disable(card);
                drop(host);
                return Err(format!("BAR2: {e}"));
            }
        };
        let old = polaris_linux::doorbell::enable_aperture(card, true);
        let mut bell = KiqBell(&bar);
        let operation: Result<kcq::KcqPairReport, String> = {
            let runlist_log = std::cell::RefCell::new(String::new());
            let queue9 = polaris_linux::runlist::QueueMap {
                doorbell_index: kcq::DOORBELL9_INDEX,
                mqd_gtt: kcq::MQD9_GTT,
                wptr_va: kcq::queue_map().wptr_va,
            };
            // Una sola runlist con los dos procesos, como pm_send_runlist de
            // KFD: SET_RESOURCES (unión de VMIDs, slots HWS sin la KIQ) + IB de
            // 46 dwords [MAP_PROCESS pasid 1 + MAP_QUEUES cola 8, MAP_PROCESS
            // pasid 2 + MAP_QUEUES cola 9] + un RUN_LIST con process_cnt=2.
            // KFD nunca envía un RUN_LIST con una runlist activa; el segundo
            // RUN_LIST encima colgó la KIQ (run 20261207-032859, RPTR 4).
            let request = polaris_linux::runlist::MapRequest {
                process: polaris_linux::runlist::ProcessMap {
                    queue: queue9,
                    pd_pfn: ((fb + TABLES2 + kcq::REGION_BYTES) >> 12) as u32,
                    pasid: 2,
                },
                preceding: Some(polaris_linux::runlist::ProcessMap {
                    queue: kcq::queue_map(),
                    pd_pfn: ((fb + TABLES2) >> 12) as u32,
                    pasid: 1,
                }),
                sh: [0; 4],
                vmid_mask: (1 << kcq::HWS_VMID) | (1 << kcq::HWS_VMID9),
                queue_mask: polaris_linux::runlist::HWS_QUEUE_MASK,
                emit_set_resources: true,
            };
            let mut map_queue = |card: &mut dyn Card,
                                 bell: &mut dyn compute::DoorbellBar,
                                 sh: [u32; 4]| {
                // Ranuras con CP_HQD_ACTIVE=1 de una cola anterior (U): el
                // HWS no debe recibirlas (044145: W en la ranura de U se
                // trabó en RELEASE_MEM; 045404, W sola: OK).
                let busy = compute::hws_slots_active(card);
                let queue_mask = polaris_linux::runlist::hws_queue_mask_excluding(busy, 2)
                    .ok_or_else(|| format!("ranuras HWS ocupadas {busy:#x}: faltan 2 libres"))?;
                let _ = writeln!(
                    runlist_log.borrow_mut(),
                    "W ranuras ocupadas {busy:#x}; queue_mask {queue_mask:#x}"
                );
                let map = compute::kiq_map_queue(
                    card,
                    Some(bell),
                    &compute_layout,
                    ucode_status,
                    polaris_linux::runlist::MapRequest {
                        sh,
                        queue_mask,
                        ..request
                    },
                    ib8,
                    &mut |s| paso(s),
                )
                .map_err(|e| format!("runlist/MAP_QUEUES 2 procesos: {e:?}"))?;
                let _ = writeln!(
                    runlist_log.borrow_mut(),
                    "W runlist map (2 procesos): {map:?}"
                );
                Ok(())
            };
            let mut unmap_queue = |card: &mut dyn Card, bell: &mut dyn compute::DoorbellBar| {
                let unmap = compute::kiq_unmap_queue(
                    card,
                    Some(bell),
                    &compute_layout,
                    ucode_status,
                    &mut |s| paso(s),
                )
                .map_err(|e| format!("UNMAP_QUEUES: {e:?}"))?;
                let _ = writeln!(runlist_log.borrow_mut(), "W runlist unmap: {unmap:?}");
                Ok(())
            };
            let report = kcq::probe_kcq_pair(
                card,
                Some(&mut bell),
                fb,
                TABLES2,
                &host,
                ucode_status,
                Some(&mut map_queue),
                Some(&mut unmap_queue),
                pre_fault,
                &mut |s| paso(s),
            );
            let report = report.map_err(|e| match e {
                kcq::Error::Timeout {
                    proof,
                    release,
                    pre_fault,
                    cp,
                    ..
                } => {
                    // proof: 16 bits bajos = cola 0 (VMID8), altos = cola 1 (VMID9).
                    let mut msg = format!(
                        "Timeout: proof8 {:#x}/proof9 {:#x}, rel8 {:#x}/rel9 {:#x}",
                        proof & 0xffff,
                        proof >> 16,
                        release & 0xffff,
                        release >> 16
                    );
                    if let Some([status, addr, client]) = pre_fault {
                        // Fault latched del GMC: distingue un fault de KCQ de una
                        // cola que no llegó a EOP_FLUSH. vmid = bits 25-29.
                        let vmid = (status >> 25) & 0x1f;
                        msg.push_str(&format!(
                            "; GMC fault status {status:#x} (vmid {vmid}) addr {addr:#x} client {client:#x}"
                        ));
                    }
                    if let Some(cp) = cp {
                        // Detalle completo en post-real.txt; en el resumen solo
                        // los slots con algo (ACTIVE o VMID != 0).
                        let _ = writeln!(
                            runlist_log.borrow_mut(),
                            "W CP: CPC_STATUS {:#x} BUSY {:#x} STALLED1 {:#x}",
                            cp.cpc_status,
                            cp.cpc_busy,
                            cp.cpc_stalled
                        );
                        let mut used = Vec::new();
                        for (q, slot) in cp.slots.iter().enumerate() {
                            let regs = kcq::W_SLOT_REGS
                                .iter()
                                .zip(slot)
                                .map(|((name, _), v)| format!("{name} {v:#x}"))
                                .collect::<Vec<_>>()
                                .join(" ");
                            let _ = writeln!(runlist_log.borrow_mut(), "W CP q{q}: {regs}");
                            if slot[0] & 1 != 0 || slot[1] != 0 {
                                used.push(format!(
                                    "q{q} vmid {} rptr {:#x} wptr {:#x} eop {:#x}/{:#x} err {:#x}",
                                    slot[1], slot[2], slot[3], slot[5], slot[6], slot[7]
                                ));
                            }
                        }
                        msg.push_str(&format!(
                            "; CPC {:#x}/{:#x}; slots [{}]",
                            cp.cpc_status,
                            cp.cpc_busy,
                            used.join(", ")
                        ));
                    }
                    msg
                }
                other => format!("{other:?}"),
            });
            text.push_str(&runlist_log.borrow());
            report
        };
        polaris_linux::doorbell::enable_aperture(card, old != 0);
        paso("W: apagar GART antes de liberar las páginas del runlist");
        polaris_linux::gart::disable(card);
        match operation {
            Ok(report) => {
                drop(host);
                Ok(report)
            }
            Err(e) => {
                std::mem::forget(host);
                Err(e)
            }
        }
    })();
    summary.pop();
    match result {
        Ok(report) => {
            let _ = writeln!(text, "W: {report:?}");
            summary.push(format!(
                "gfx-W: OK (VMID8 proof {:#x}/rel {:#x}, VMID9 proof {:#x}/rel {:#x}, ACTIVE {:#x}, fault {:#x})",
                report.proof[0],
                report.release[0],
                report.proof[1],
                report.release[1],
                report.active,
                report.fault
            ));
        }
        Err(e) => {
            let _ = writeln!(text, "W: {e}");
            summary.push(format!("gfx-W: FALLA ({e})"));
        }
    }
    save(text, summary);
}

/// La ROM otra vez (la etapa L la necesita para el intérprete).
fn image_for_dpm(vfio: &VfioDevice) -> Vec<u8> {
    let Ok(r) = vfio.region(REGION_ROM) else {
        return Vec::new();
    };
    let mut image = vec![0u8; r.size as usize];
    if vfio.read(&r, 0, &mut image).is_err() {
        return Vec::new();
    }
    if image.len() > 2 && image[..2] == [0x55, 0xaa] {
        let len = usize::from(image[2]) * 512;
        if len > 0 && len <= image.len() {
            image.truncate(len);
        }
    }
    image
}

/// Lo que vive en sysfs y no en la tarjeta: el enlace PCIe y si la CPU es Intel
/// (amdgpu apaga el PCIe DPM con CPU Intel).
fn pcie_caps(dev: &PciDevice) -> polaris_atombios::smu74::link::PcieCaps {
    use polaris_atombios::smu74::link::PcieCaps;
    let read = |p: &Path, f: &str| std::fs::read_to_string(p.join(f)).unwrap_or_default();
    let gen = |t: String| match t.split_whitespace().next() {
        Some("2.5") => 1,
        Some("5.0") => 2,
        Some("8.0") => 3,
        Some("16.0") => 4,
        Some("32.0") => 5,
        _ => 0,
    };
    let width = |t: String| t.trim().parse::<u8>().unwrap_or(0);
    let port = std::fs::canonicalize(&dev.path)
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default();
    let caps = PcieCaps::new(
        gen(read(&dev.path, "max_link_speed")),
        width(read(&dev.path, "max_link_width")),
        gen(read(&port, "max_link_speed")),
        width(read(&port, "max_link_width")),
    );
    let intel = std::fs::read_to_string("/proc/cpuinfo")
        .map(|c| c.contains("GenuineIntel"))
        .unwrap_or(false);
    if intel {
        caps.without_dpm()
    } else {
        caps
    }
}

/// Etapa L (fase 4): DpmTable desde la VBIOS, DPM encendido, cada nivel forzado y
/// leído de vuelta, ventilador manual y automático. Al final deja el DPM encendido con
/// todos los niveles (al cerrar VFIO la tarjeta se resetea igual).
fn dpm_stage(
    card: &mut dyn Card,
    image: &[u8],
    dev: &PciDevice,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) -> Option<DpmReady> {
    use polaris_atombios::smu74::dpm::{build, System};
    use polaris_atombios::smu74::fan::{core_reference_clock, xclk, FanHardware};
    use polaris_atombios::AtomBios;
    use polaris_linux::dpm;
    use smu_7_1_3::{fields as sf, ix};

    let _ = writeln!(text, "== L: PowerPlay (DPM, temperatura y ventilador)");
    if !summary.iter().any(|l| l.starts_with("gfx-A: OK")) {
        summary.push("gfx-L: SALTADO (el SMC no cargó en A)".into());
        return None;
    }
    paso("L: tablas desde la VBIOS");
    let Ok(bios) = AtomBios::new(image) else {
        summary.push("gfx-L: FALLA (ROM por VFIO)".into());
        return None;
    };
    let mut scratch = vec![0u32; 5 * 1024];
    let Ok(mut it) = Interpreter::new(image, &mut scratch) else {
        summary.push("gfx-L: FALLA (intérprete)".into());
        return None;
    };
    it.max_ops = MAX_OPS;
    // Los fusibles se leen ahora, por SMC_IND_*_11.
    let mut fuses = std::collections::BTreeMap::new();
    for i in 0..128u32 {
        let a = ix::SMU_EFUSE_0 + 4 * i;
        fuses.insert(a, smu_load::smc_read(card, a));
    }
    let fuse = |a: u32| fuses.get(&a).copied();
    let reference = core_reference_clock(&bios).unwrap_or(2500);
    let x = xclk(
        reference,
        smu_load::smc_read(card, ix::CG_CLKPIN_CNTL),
        smu_load::smc_read(card, ix::CG_CLKPIN_CNTL_2),
    );
    let chmap = card.reg_read(polaris_regs::gmc_8_1::mm::MC_SHARED_CHMAP);
    let channels = [1, 2, 4, 8, 3, 6, 10, 12, 16][((chmap >> 12) & 0xf).min(8) as usize];
    let pcie = pcie_caps(dev);
    let sys = System {
        device: dev.device,
        revision: dev.revision,
        fuses: &fuse,
        pcie,
        bios_scratch_4: card.reg_read(bif_5_0::mm::BIOS_SCRATCH_4),
        gddr5: card.reg_read(polaris_regs::gmc_8_1::mm::MC_SEQ_MISC0) >> 28 == 5,
        vram_width: channels * 32,
        fan: FanHardware {
            duty100: sf::CG_FDO_CTRL1::FMAX_DUTY100.get(smu_load::smc_read(card, ix::CG_FDO_CTRL1)),
            temp_sel: sf::CG_MULT_THERMAL_CTRL::TEMP_SEL
                .get(smu_load::smc_read(card, ix::CG_MULT_THERMAL_CTRL))
                as u8,
            xclk: x,
        },
    };
    let _ = writeln!(
        text,
        "sistema: PCIe {pcie:?}, BIOS_SCRATCH_4 {:#x}, GDDR5 {}, bus {} bits, xclk {x}, \
         ventilador {:?}",
        sys.bios_scratch_4, sys.gddr5, sys.vram_width, sys.fan
    );
    let tables = match build(&bios, &mut it, &sys) {
        Ok(t) => t,
        Err(e) => {
            summary.push(format!("gfx-L: FALLA (tablas: {e:?})"));
            return None;
        }
    };
    let _ = writeln!(
        text,
        "tablas: sclk {} niveles, mclk {}, ULV {}, AVFS {}, ventilador {}",
        tables.sclk_levels,
        tables.mclk_levels,
        tables.ulv,
        tables.avfs.is_some(),
        tables.fan.is_some()
    );
    // Lo que había antes, para el informe.
    let h0 = dpm::Header::read(card);
    let before = dpm::status(card, &h0, x);
    let _ = writeln!(text, "antes: {before:?}");

    paso("L: encender el DPM (EMPEZADA)");
    summary.push("gfx-L: EMPEZADA (encender DPM)".into());
    save(text, summary);
    let mut log = String::new();
    let r = dpm::enable(card, &tables, &mut log, &mut |s| paso(s));
    text.push_str(&log);
    summary.pop();
    let en = match r {
        Ok(en) => en,
        Err(e) => {
            summary.push(format!("gfx-L: FALLA ({e})"));
            return None;
        }
    };
    let _ = writeln!(text, "DPM encendido: {en:x?}");

    // Cada nivel, de abajo arriba y de vuelta: núcleo con la memoria libre, luego
    // memoria con el núcleo libre.
    let mut reached = Vec::new();
    let mut missed = Vec::new();
    for mclk in [false, true] {
        let n = if mclk {
            tables.mclk_levels
        } else {
            tables.sclk_levels
        };
        let order: Vec<u32> = (0..u32::from(n)).chain((0..u32::from(n)).rev()).collect();
        for lvl in order {
            let kind = if mclk { "mclk" } else { "sclk" };
            paso(&format!("L: forzar {kind} {lvl}"));
            let mut log = String::new();
            let waited = dpm::force_level(card, mclk, lvl, 500_000, &mut log);
            let target = if mclk {
                tables.mclk_clocks[lvl as usize]
            } else {
                tables.sclk_clocks[lvl as usize]
            };
            // El índice cambia al instante; la frecuencia medida es un promedio.
            let (s, settled) = dpm::settle(card, &en.header, x, mclk, target, 3, 2000);
            let _ = writeln!(
                text,
                "{kind} {lvl} ({} MHz): índice {} | medido {} | sclk {} MHz (índice {}), \
                 mclk {} MHz (índice {}), {} °C, ventilador {} RPM / PWM {}",
                target / 100,
                waited.map_or("NO LLEGÓ".to_string(), |us| format!("en {us} us")),
                settled.map_or("NO LLEGÓ en 2 s".to_string(), |ms| format!("en {ms} ms")),
                s.sclk / 100,
                s.sclk_index,
                s.mclk / 100,
                s.mclk_index,
                s.temp_c,
                s.fan_rpm,
                s.fan_pwm
            );
            text.push_str(&log);
            match (waited, settled) {
                (Some(_), Some(_)) => reached.push(format!("{kind}{lvl}")),
                _ => missed.push(format!("{kind}{lvl}")),
            }
        }
        // Liberar todos los niveles otra vez.
        let m = if mclk {
            dpm::msg::MCLK_SET_ENABLED_MASK
        } else {
            dpm::msg::SCLK_SET_ENABLED_MASK
        };
        let _ = smu_load::send_msg(card, m, Some((1 << n) - 1));
        save(text, summary);
    }

    // Ventilador: manual al 50 % unos segundos, luego automático.
    paso("L: ventilador manual (50 %)");
    let mut log = String::new();
    let fan_ok = if tables.fan.is_some() {
        let r = dpm::fan_pwm(card, 128, &mut log);
        std::thread::sleep(std::time::Duration::from_secs(3));
        let s = dpm::status(card, &en.header, x);
        let _ = writeln!(text, "ventilador manual 50 %: {s:?}");
        dpm::fan_auto(card, &tables, &mut log);
        std::thread::sleep(std::time::Duration::from_secs(1));
        let s2 = dpm::status(card, &en.header, x);
        let _ = writeln!(text, "ventilador automático: {s2:?}");
        r.is_ok() && s.fan_pwm.abs_diff(128) <= 8
    } else {
        true
    };
    text.push_str(&log);
    let after = dpm::status(card, &en.header, x);
    let _ = writeln!(text, "después: {after:?}");
    let temp_ok = (5..=110).contains(&after.temp_c);
    let l_ok = missed.is_empty() && fan_ok && temp_ok;
    summary.push(if l_ok {
        format!(
            "gfx-L: OK (DPM: {} cambios de nivel, {} °C, ventilador {} RPM)",
            reached.len(),
            after.temp_c,
            after.fan_rpm
        )
    } else {
        format!(
            "gfx-L: FALLA (niveles que no llegaron: {missed:?}; ventilador {}; {} °C)",
            if fan_ok { "bien" } else { "no obedeció" },
            after.temp_c
        )
    });
    save(text, summary);

    // Etapa M: carga sostenida (POLARIS_CARGA_S segundos; 0 o sin definir = no).
    let secs: u32 = std::env::var("POLARIS_CARGA_S")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let ready = l_ok.then_some(DpmReady {
        header: en.header,
        xclk: x,
        levels: (tables.sclk_levels, tables.mclk_levels),
    });
    if secs == 0 {
        return ready;
    }
    if !l_ok {
        summary.push("gfx-M: SALTADO (L no pasó)".into());
        return None;
    }
    let layout = RingLayout::new(GFX_RINGS_VRAM, smu_load::vram_mc_base(card));
    let mut plan = polaris_linux::load::Plan::hour(LOAD_VRAM);
    plan.seconds = secs;
    let _ = writeln!(
        text,
        "== M: carga {secs} s (SDMA0+SDMA1 copiando {} MiB de VRAM en lotes; DPM cada {} s)",
        polaris_linux::load::Plan::vram_bytes() >> 20,
        plan.dpm_every
    );
    paso("M: carga (EMPEZADA)");
    summary.push(format!("gfx-M: EMPEZADA (carga {secs} s)"));
    save(text, summary);
    let clock = polaris_linux::load::RealClock::default();
    let out = polaris_linux::load::run(
        card,
        &layout,
        &en.header,
        x,
        (tables.sclk_levels, tables.mclk_levels),
        &plan,
        &clock,
        &mut |l| {
            let _ = writeln!(text, "{l}");
            // Guardar cada línea: si se cuelga, queda hasta dónde llegó.
            save(text, summary);
        },
    );
    summary.pop();
    let _ = writeln!(text, "M: {out:?}");
    summary.push(if out.passed() {
        format!(
            "gfx-M: OK ({} s de carga, {:.0} GiB copiados, {} cambios de DPM, máx {} °C, \
             ventilador {}-{} RPM)",
            out.seconds,
            out.gib_copied,
            out.dpm_changes,
            out.max_temp_c,
            out.min_fan_rpm,
            out.max_fan_rpm
        )
    } else {
        format!(
            "gfx-M: FALLA ({}; {} s; lotes {:?}; {} dwords distintos; {} cambios de DPM sin llegar)",
            out.stopped.as_deref().unwrap_or("duración/carga insuficiente"),
            out.seconds,
            out.batches,
            out.corrupt,
            out.dpm_missed
        )
    });
    ready
}

/// Etapa O (fase 4): carga de shaders GFX con DPM durante POLARIS_CARGA_GFX_S segundos.
/// Requiere N (algún shader escribió) y L (DPM encendido).
fn gfx_load_stage(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    dpm: Option<&DpmReady>,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) {
    use polaris_linux::load_gfx;
    let secs: u32 = std::env::var("POLARIS_CARGA_GFX_S")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if secs == 0 {
        return;
    }
    let Some(dpm) = dpm else {
        summary.push("gfx-O: SALTADO (L no pasó)".into());
        return;
    };
    if !summary.iter().any(|l| l.starts_with("gfx-N: OK")) {
        summary.push("gfx-O: SALTADO (N no pasó)".into());
        return;
    }
    let bar = match vfio.map_bar2() {
        Ok(b) => b,
        Err(e) => {
            summary.push(format!("gfx-O: FALLA (BAR2: {e})"));
            return;
        }
    };
    let work = load_gfx::Work::rx580();
    let mut plan = polaris_linux::load::Plan::hour(GFX_LOAD_VRAM);
    plan.seconds = secs;
    let _ = writeln!(
        text,
        "\n== O: carga GFX {secs} s ({} grupos x {} hilos, {} vueltas de LCG por hilo; DPM cada {} s)",
        work.groups,
        load_gfx::THREADS,
        work.iters,
        plan.dpm_every
    );
    paso("O: carga GFX (EMPEZADA)");
    summary.push(format!("gfx-O: EMPEZADA (carga GFX {secs} s)"));
    save(text, summary);
    let old = polaris_linux::doorbell::enable_aperture(card, true);
    let layout = RingLayout::new(GFX_RINGS_VRAM, smu_load::vram_mc_base(card));
    let clock = polaris_linux::load::RealClock::default();
    let out = load_gfx::run(
        card,
        &layout,
        &bar,
        &dpm.header,
        dpm.xclk,
        dpm.levels,
        &plan,
        &work,
        &clock,
        &mut |l| {
            let _ = writeln!(text, "{l}");
            save(text, summary);
        },
    );
    polaris_linux::doorbell::enable_aperture(card, old != 0);
    summary.pop();
    let _ = writeln!(text, "O: {out:?}");
    summary.push(if out.passed() {
        format!(
            "gfx-O: OK ({} s de carga GFX, {} lotes de {} hilos, {} resultados comprobados, \
             {} cambios de DPM, máx {} °C, ventilador {}-{} RPM)",
            out.seconds,
            out.batches,
            out.threads_per_batch,
            out.checked,
            out.dpm_changes,
            out.max_temp_c,
            out.min_fan_rpm,
            out.max_fan_rpm
        )
    } else {
        format!(
            "gfx-O: FALLA ({}; {} s; {} lotes; {} resultados incorrectos; guarda {:#x}; \
             {} cambios de DPM sin llegar)",
            out.stopped
                .as_deref()
                .unwrap_or("duración/carga insuficiente"),
            out.seconds,
            out.batches,
            out.wrong,
            out.guard,
            out.dpm_missed
        )
    });
    save(text, summary);
}

/// N5, diagnóstico al final: una wave que no termina, vista por SQ_IND_INDEX y matada
/// con SQ_CMD sin filtro de VMID. No decide el resultado de la corrida (DIAG).
fn loop_diag_stage(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) {
    if !summary.iter().any(|l| l.starts_with("gfx-N: OK")) {
        return;
    }
    let Ok(bar) = vfio.map_bar2() else {
        summary.push("gfx-N5: DIAG (sin BAR2)".into());
        return;
    };
    paso("N5: bucle (EMPEZADA)");
    summary.push("gfx-N5: EMPEZADA (wave en bucle y kill)".into());
    save(text, summary);
    let _ = writeln!(
        text,
        "\n== N5: wave en bucle, SQ_IND_INDEX y SQ_CMD (diagnóstico)"
    );
    let old = polaris_linux::doorbell::enable_aperture(card, true);
    let layout = RingLayout::new(GFX_RINGS_VRAM, smu_load::vram_mc_base(card));
    let proof = rings::gfx_shader_probe(
        card,
        &layout,
        &bar,
        SHADER_PROBE_VRAM,
        &rings::SHADER_LADDER[4..],
        text,
        &mut |s| paso(s),
    );
    polaris_linux::doorbell::enable_aperture(card, old != 0);
    summary.pop();
    summary.push(format!("gfx-N5: DIAG ({})", proof.brief()));
    save(text, summary);
}

/// Lo que la etapa O necesita del DPM encendido en L.
struct DpmReady {
    header: polaris_linux::dpm::Header,
    xclk: u32,
    levels: (u8, u8),
}

/// VRAM de la etapa O: código, salida (36 CU × 64 × 64 hilos × 4 B) y guarda.
const GFX_LOAD_VRAM: u64 = 0xa00_0000;

/// VRAM de la etapa M: 32 MiB (origen y destino de los dos SDMA), lejos de lo demás.
const LOAD_VRAM: u64 = 0x1000_0000;

/// VRAM de la etapa K (tabla GART + página de fallo) y de la J (KIQ).
const GART_TABLE_VRAM: u64 = 0x820_0000;
const COMPUTE_VRAM: u64 = 0x810_0000;

/// BAR2 de VFIO visto como el `DoorbellBar` de `compute`.
struct KiqBell<'a>(&'a dyn polaris_linux::doorbell::DoorbellBar);
impl compute::DoorbellBar for KiqBell<'_> {
    fn write32(&mut self, off: usize, v: u32) -> Result<(), String> {
        if off + 4 > self.0.len() {
            return Err(format!("BAR2: {off:#x} fuera de {} bytes", self.0.len()));
        }
        self.0.write32(off, v);
        Ok(())
    }
}

/// Etapas H-K, tras F/G (bus master encendido): H doorbells, I clear state,
/// J KIQ (MEC1/pipe1/q0) y K GART de VMID 0. Cada una deja su línea en el resumen
/// y marca EMPEZADA antes de tocar la tarjeta.
#[allow(clippy::too_many_arguments)]
fn extra_stages(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    layout: &RingLayout,
    ih_mem: &dyn HostMem,
    ucode_status: u32,
    memsize: u64,
    text: &mut String,
    summary: &mut Vec<String>,
    save: &dyn Fn(&str, &[String]),
) {
    let mark = |summary: &mut Vec<String>, text: &str, stage: &str| {
        summary.push(format!(
            "gfx-{stage}: EMPEZADA (si queda así, la máquina se colgó: ver post-real-pasos.txt)"
        ));
        save(text, summary);
        summary.pop();
    };

    // I: clear state completo (gfx_v8_0_cp_gfx_start) y luego la prueba SCRATCH_REG0.
    // Va antes de H: en las corridas 012537 y 014918 corrió después de los doorbells y
    // el WPTR por MMIO se releyó 0. Así se separa "clear state" de "estado de H".
    mark(summary, text, "I");
    paso("GFX I: clear state");
    let _ = writeln!(text, "\n== I: clear state GFX8 (CSB 912 dw + SET_BASE)");
    match polaris_linux::clear_state::polaris10_raster_config(card) {
        Err(active) => summary.push(format!(
            "gfx-I: SALTADO (RB recortados, máscara {active:#x}: harvested no portado)"
        )),
        Ok(raster) => {
            let r = rings::gfx_ring_test_clear_state(card, layout, raster, text, &mut |s| paso(s));
            summary.push(if r.passed {
                "gfx-I: OK (clear state ejecutado, SCRATCH_REG0 después)".into()
            } else {
                format!("gfx-I: FALLA (SCRATCH_REG0 {:#010x})", r.seen)
            });
        }
    }

    // H: doorbells por BAR2 (SDMA0, SDMA1, GFX0).
    mark(summary, text, "H");
    paso("GFX H: mapear BAR2 (doorbells)");
    let _ = writeln!(text, "\n== H: WPTR por doorbell (BAR2)");
    let bar2 = vfio.map_bar2();
    let mut doorbell_ok = false;
    match &bar2 {
        Err(e) => {
            let _ = writeln!(text, "BAR2: {e}");
            summary.push(format!("gfx-H: FALLA (BAR2: {e})"));
        }
        Ok(b) => {
            let _ = writeln!(text, "BAR2: {} bytes", b.len());
            paso("GFX H: BIF_DOORBELL_APER_EN = 1");
            let old = polaris_linux::doorbell::enable_aperture(card, true);
            let _ = writeln!(text, "BIF_DOORBELL_APER_EN antes {old:#x}");
            let s0 = rings::sdma_ring_test_doorbell(card, layout, 0, b, text, &mut |s| paso(s));
            let s1 = rings::sdma_ring_test_doorbell(card, layout, 1, b, text, &mut |s| paso(s));
            let g0 = rings::gfx_ring_test_doorbell(card, layout, b, text, &mut |s| paso(s));
            doorbell_ok = s0.passed && s1.passed && g0.passed;
            // Control: el mismo C por MMIO después de usar doorbells. Si falla, H deja
            // al CP ignorando el WPTR por registro (lo que se vio en I).
            paso("GFX H: control MMIO después de los doorbells");
            let _ = writeln!(text, "control: anillo GFX por MMIO tras doorbells");
            let ctl = rings::gfx_ring_test(card, layout, text, &mut |s| paso(s));
            let _ = writeln!(
                text,
                "control MMIO tras doorbells: {}",
                if ctl.passed {
                    "OK"
                } else {
                    "no anda (esperado: DOORBELL_HIT queda en 1, por eso I va antes de H)"
                }
            );
            summary.push(if doorbell_ok {
                "gfx-H: OK (SDMA0 0x1e0, SDMA1 0x1e1, GFX 0x20 por BAR2)".into()
            } else {
                format!(
                    "gfx-H: FALLA (SDMA0 {}, SDMA1 {}, GFX {})",
                    s0.passed, s1.passed, g0.passed
                )
            });
        }
    }

    // J: KIQ en MEC1/pipe1/q0, WPTR por doorbell 0.
    let _ = writeln!(text, "\n== J: KIQ (MEC1/pipe1/q0), WRITE_DATA a VRAM");
    match (&bar2, doorbell_ok) {
        (Ok(b), true) => {
            let l = match compute::ComputeLayout::new(
                COMPUTE_VRAM,
                smu_load::vram_mc_base(card),
                memsize,
            ) {
                Ok(l) => l,
                Err(e) => {
                    summary.push(format!("gfx-J: FALLA (layout {e:?})"));
                    return;
                }
            };
            let (a, r, w) = compute::kcq_read_only(card);
            let _ = writeln!(
                text,
                "KCQ MEC1/pipe0/q0 (solo lectura): ACTIVE {a:#x} RPTR {r:#x} WPTR {w:#x}"
            );
            mark(summary, text, "J");
            let mut bell = KiqBell(b);
            let res = compute::kiq_probe(card, Some(&mut bell), &l, ucode_status, &mut |s| paso(s));
            let _ = writeln!(text, "KIQ: {res:?}");
            summary.push(match res {
                Ok(p) => {
                    let s = compute::seen(card, &l);
                    let _ = writeln!(text, "KIQ: {s:?}");
                    format!(
                            "gfx-J: OK (KIQ: WRITE_DATA {:#x}, RELEASE_MEM {:#x}, SCRATCH_REG1 {:#x}, RPTR {:#x})",
                        s.write_data, s.release_mem, s.scratch1, p.rptr
                    )
                }
                Err(compute::Error::Timeout {
                    active,
                    rptr,
                    fence,
                    seen,
                }) => format!(
                    "gfx-J: FALLA (sin escritura: ACTIVE {active:#x} RPTR {rptr:#x} \
                     WRITE_DATA {fence:#x} RELEASE_MEM {:#x} SCRATCH_REG1 {:#x} \
                     HQD_ERROR {:#x})",
                    seen.release_mem, seen.scratch1, seen.hqd_error
                ),
                Err(e) => format!("gfx-J: SALTADO ({e:?})"),
            });
        }
        _ => summary.push("gfx-J: SALTADO (doorbells de H no pasaron)".into()),
    }
    if bar2.is_ok() {
        polaris_linux::doorbell::enable_aperture(card, false);
    }

    // K: GART de VMID 0 con una página del host; SDMA0 escribe ahí por la apertura GART.
    mark(summary, text, "K");
    paso("GFX K: GART VMID 0");
    let _ = writeln!(text, "\n== K: GART VMID 0 (una página del host)");
    let iova = ih_mem.bus_addr() + 0x10_0000;
    let page = match vfio.map_dma(iova, 4096) {
        Ok(p) => p,
        Err(e) => {
            summary.push(format!("gfx-K: FALLA (MAP_DMA {iova:#x}: {e})"));
            return;
        }
    };
    let fb = smu_load::vram_mc_base(card);
    let g = match polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, fb, page.iova) {
        Ok(g) => g,
        Err(e) => {
            summary.push(format!("gfx-K: FALLA (GART {e:?})"));
            return;
        }
    };
    let _ = writeln!(
        text,
        "GART: GPU {:#x} -> IOVA {:#x}, tabla MC {:#x}, PTE {:#x}",
        g.gpu_page,
        g.iova,
        g.table_mc,
        g.pte_value()
    );
    if let Err(e) = polaris_linux::gart::enable(card, &g) {
        summary.push(format!("gfx-K: FALLA (enable {e:?})"));
        return;
    }
    let r = rings::sdma_host_write(card, layout, g.gpu_page, &page, text, &mut |s| paso(s));
    summary.push(if r.passed {
        format!(
            "gfx-K: OK (SDMA0 escribió 0xDEADBEEF en el host por GART {:#x})",
            g.gpu_page
        )
    } else {
        format!("gfx-K: FALLA (host leído {:#010x})", r.seen)
    });
    paso("GFX K: apagar GART antes de desmapear la página");
    polaris_linux::gart::disable(card);
    drop(page);
    save(text, summary);
}

/// TRAP de SDMA0 y EOP de GFX con el IH encendido; `true` si ambas entradas llegan.
fn ih_stage(
    card: &mut dyn Card,
    layout: &RingLayout,
    mem: &dyn HostMem,
    interrupts: bool,
    seq: u32,
    text: &mut String,
) -> bool {
    rings::ih_init(card, mem, interrupts, &mut |s| paso(s));
    let s0 = rings::sdma_ring_test(
        card,
        layout,
        0,
        SdmaTest::Fence { seq, trap: true },
        text,
        &mut |s| paso(s),
    );
    let sg = rings::gfx_ring_test_with(card, layout, Some((seq + 1, true)), text, &mut |s| paso(s));
    paso("IH: leer entradas");
    let mut rptr = 0;
    let iv = rings::ih_drain(card, mem, &mut rptr, text);
    rings::ih_disable(card);
    let trap = iv.iter().any(|e| e.src_id == rings::SRCID_SDMA_TRAP);
    let eop = iv.iter().any(|e| e.src_id == rings::SRCID_CP_EOP);
    let _ = writeln!(
        text,
        "fences: SDMA0 {}, GFX {}; IH: SDMA_TRAP {}, CP_EOP {}",
        s0.passed, sg.passed, trap, eop
    );
    s0.passed && sg.passed && trap && eop
}

/// Etapa G. Siempre deja MSI apagado y el IH detenido.
fn msi_stage(
    vfio: &VfioDevice,
    card: &mut dyn Card,
    layout: &RingLayout,
    mem: &dyn HostMem,
    text: &mut String,
) -> String {
    let info = vfio.irq_info(IRQ_MSI);
    let _ = writeln!(text, "MSI: {info:?} (flags, vectores)");
    let Ok((_, n)) = info else {
        return "gfx-G: FALLA (VFIO_DEVICE_GET_IRQ_INFO)".into();
    };
    if n == 0 {
        return "gfx-G: FALLA (la tarjeta no ofrece MSI)".into();
    }
    let ev = match EventFd::new() {
        Ok(e) => e,
        Err(e) => return format!("gfx-G: FALLA (eventfd: {e})"),
    };
    paso("G: VFIO_DEVICE_SET_IRQS (MSI)");
    if let Err(e) = vfio.enable_msi(&ev) {
        return format!("gfx-G: FALLA ({e})");
    }
    let ok = ih_stage(card, layout, mem, true, 0x4001, text);
    paso("G: esperar el eventfd");
    let count = ev.wait(200);
    let _ = writeln!(text, "eventfd: {count:?} interrupción(es)");
    paso("G: apagar MSI");
    let _ = vfio.disable_msi();
    match count {
        Ok(n) if n > 0 && ok => format!("gfx-G: OK ({n} MSI recibida(s))"),
        Ok(n) => format!(
            "gfx-G: FALLA ({n} MSI, IH {})",
            if ok { "bien" } else { "mal" }
        ),
        Err(e) => format!("gfx-G: FALLA (eventfd: {e})"),
    }
}

fn validate_gfx_requirement(mode: Mode, has_gfx: bool, vm_requested: bool) -> Result<(), String> {
    if mode == Mode::Real && vm_requested && !has_gfx {
        return Err("las etapas VMID/fase 5 requieren --gfx en --real".into());
    }
    Ok(())
}

fn run(
    dev: &PciDevice,
    out: &Path,
    mode: Mode,
    expected: &[(String, u32)],
    mc_dir: Option<&Path>,
    gfx_dir: Option<&Path>,
) -> Result<bool, String> {
    let vm_requested = [
        "POLARIS_VMID1",
        "POLARIS_FASE5",
        "POLARIS_AISLAMIENTO",
        "POLARIS_VMID_SWEEP",
        "POLARIS_KCQ",
        "POLARIS_KCQ2",
        "POLARIS_TLB",
        "POLARIS_FALLOS",
        "POLARIS_RECUPERAR",
        "POLARIS_RECUPERAR_CP",
        "POLARIS_RECUPERAR_KCQ",
    ]
    .iter()
    .any(|name| std::env::var(name).ok().as_deref() == Some("1"));
    validate_gfx_requirement(mode, gfx_dir.is_some(), vm_requested)?;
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
    write_synced(&out.join("vbios-vfio.rom"), &image).map_err(|e| e.to_string())?;

    paso("mapear BAR5");
    let bar = vfio.map_bar5().map_err(|e| format!("BAR5: {e}"))?;
    let window = RegisterWindow::new(&bar, bar.len() as u32);
    let scratch7 = window
        .read(byte_offset(bif_5_0::mm::BIOS_SCRATCH_7))
        .map_err(|e| format!("{e:?}"))?;

    if mode == Mode::Real && !needs_post(scratch7) {
        let msg = format!(
            "BIOS_SCRATCH_7 {scratch7:#010x}: la tarjeta ya tiene POST; no se corre el real"
        );
        write_synced(&out.join("post-resumen.txt"), &msg).map_err(|e| e.to_string())?;
        println!("   {msg}");
        return Ok(false);
    }
    if mode == Mode::Real {
        paso("scratch de la VBIOS como amdgpu");
        scratch_regs_init(&window)?;
    }

    paso(if mode == Mode::Real {
        "ASIC_Init REAL (escribe en la tarjeta)"
    } else {
        "ASIC_Init en ensayo"
    });
    let mut scratch = vec![0u32; 5 * 1024];
    let mut it = Interpreter::new(&image, &mut scratch).map_err(|e| format!("ROM: {e:?}"))?;
    it.max_ops = MAX_OPS;
    let mut card = MmioCard::new(&window, bar.len() as u32, mode == Mode::DryRun);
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

    // En ensayo, quedarse esperando al hardware es lo normal (la escritura que lo haría
    // avanzar no llega a la tarjeta): basta con que no haya errores de acceso ni de ROM.
    let mut ok = match mode {
        Mode::Real => matches!(result, Ok(())),
        Mode::DryRun => matches!(result, Ok(()) | Err(ExecError::TooManyOps(_))),
    };
    let mut verified = String::new();
    let mut mc_loaded = false;
    if mode == Mode::Real && ok {
        if let Some(dir) = mc_dir {
            let mut mc_text = String::new();
            let r = mc_firmware(dev, dir).and_then(|(name, data)| {
                load_mc(&window, bar.len() as u32, &name, &data, &mut mc_text)
            });
            match r {
                Ok(r) => {
                    mc_loaded = true;
                    ok &= r.trained;
                }
                Err(e) => {
                    let _ = writeln!(mc_text, "ERROR: {e}");
                    ok = false;
                }
            }
            print!("{mc_text}");
            write_synced(&out.join("mc-firmware.txt"), &mc_text).map_err(|e| e.to_string())?;
        }
    }
    if mode == Mode::Real {
        paso("comprobar después del POST");
        let failed = verify(&window, expected, mc_loaded, &mut verified);
        let _ = writeln!(verified, "\n{failed} comprobación(es) fallaron");
        ok &= failed == 0;
        print!("{verified}");
        write_synced(&out.join("post-comprobacion.txt"), &verified).map_err(|e| e.to_string())?;
        if let Some(dir) = gfx_dir {
            let mut gfx_text = String::new();
            let lines = if ok && mc_loaded {
                gfx_stages(
                    &vfio,
                    &window,
                    bar.len() as u32,
                    dev,
                    dir,
                    out,
                    &mut gfx_text,
                )
            } else {
                vec!["gfx-A: SALTADO (POST o MC no salieron bien)".into()]
            };
            let resumen = lines.join("\n") + "\n";
            if gfx_failed_phase5(&lines)
                && std::env::var("POLARIS_FASE5").ok().as_deref() == Some("1")
            {
                ok = false;
            }
            if gfx_failed_isolation(&lines)
                && std::env::var("POLARIS_AISLAMIENTO").ok().as_deref() == Some("1")
            {
                ok = false;
            }
            if std::env::var("POLARIS_VMID_SWEEP").ok().as_deref() == Some("1")
                && !lines.iter().any(|line| line.starts_with("gfx-T: OK"))
            {
                ok = false;
            }
            if std::env::var("POLARIS_KCQ").ok().as_deref() == Some("1") && !kcq_succeeded(&lines) {
                ok = false;
            }
            if std::env::var("POLARIS_KCQ2").ok().as_deref() == Some("1")
                && !lines.iter().any(|line| line.starts_with("gfx-W: OK"))
            {
                ok = false;
            }
            if std::env::var("POLARIS_FALLOS").ok().as_deref() == Some("1")
                && !lines.iter().any(|line| line.starts_with("gfx-X: OK"))
            {
                ok = false;
            }
            if gfx_failed(
                &lines,
                std::env::var("POLARIS_CARGA_S")
                    .ok()
                    .is_some_and(|v| v.parse::<u32>().is_ok_and(|n| n > 0)),
                std::env::var("POLARIS_SHADER_PROBE").ok().as_deref() == Some("1"),
                std::env::var("POLARIS_CARGA_GFX_S")
                    .ok()
                    .is_some_and(|v| v.parse::<u32>().is_ok_and(|n| n > 0)),
                std::env::var("POLARIS_VMID1").ok().as_deref() == Some("1"),
            ) {
                ok = false;
            }
            print!("{gfx_text}{resumen}");
            write_synced(&out.join("gfx.txt"), &gfx_text).map_err(|e| e.to_string())?;
            write_synced(&out.join("gfx-resumen.txt"), &resumen).map_err(|e| e.to_string())?;
            // Y va al final de todo: cuelga motores a propósito y resetea la tarjeta.
            if std::env::var("POLARIS_RECUPERAR").ok().as_deref() == Some("1") {
                let mut lines = lines.clone();
                let mut text = String::new();
                recovery_stage(
                    &RecoveryCtx {
                        vfio: &vfio,
                        dev,
                        image: &image,
                        expected,
                        mc_dir,
                        fw_dir: dir,
                        out,
                    },
                    &mut text,
                    &mut lines,
                );
                let resumen = lines.join("\n") + "\n";
                print!("{text}");
                let _ = writeln!(gfx_text, "{text}");
                write_synced(&out.join("gfx.txt"), &gfx_text).map_err(|e| e.to_string())?;
                write_synced(&out.join("gfx-resumen.txt"), &resumen).map_err(|e| e.to_string())?;
                if !lines.iter().any(|l| l.starts_with("gfx-Y: OK")) {
                    ok = false;
                }
            }
            if std::env::var("POLARIS_RECUPERAR_CP").ok().as_deref() == Some("1") {
                let mut lines = lines.clone();
                let mut text = String::new();
                cp_recovery_stage(
                    &RecoveryCtx {
                        vfio: &vfio,
                        dev,
                        image: &image,
                        expected,
                        mc_dir,
                        fw_dir: dir,
                        out,
                    },
                    &mut text,
                    &mut lines,
                );
                let resumen = lines.join("\n") + "\n";
                print!("{text}");
                let _ = writeln!(gfx_text, "{text}");
                write_synced(&out.join("gfx.txt"), &gfx_text).map_err(|e| e.to_string())?;
                write_synced(&out.join("gfx-resumen.txt"), &resumen).map_err(|e| e.to_string())?;
                if !lines.iter().any(|l| l.starts_with("gfx-Z: OK")) {
                    ok = false;
                }
            }
            if std::env::var("POLARIS_RECUPERAR_KCQ").ok().as_deref() == Some("1") {
                let mut lines = lines;
                let mut text = String::new();
                kcq_bus_stage(
                    &RecoveryCtx {
                        vfio: &vfio,
                        dev,
                        image: &image,
                        expected,
                        mc_dir,
                        fw_dir: dir,
                        out,
                    },
                    &mut text,
                    &mut lines,
                );
                let resumen = lines.join("\n") + "\n";
                print!("{text}");
                let _ = writeln!(gfx_text, "{text}");
                write_synced(&out.join("gfx.txt"), &gfx_text).map_err(|e| e.to_string())?;
                write_synced(&out.join("gfx-resumen.txt"), &resumen).map_err(|e| e.to_string())?;
                if !lines.iter().any(|l| l.starts_with("gfx-ZK: OK")) {
                    ok = false;
                }
            }
        }
    }
    let mut summary = String::new();
    let _ = writeln!(
        summary,
        "modo: {}",
        if mode == Mode::Real { "REAL" } else { "ensayo" }
    );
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
        "instrucciones {}, lecturas {}, escrituras {}, esperas pedidas {} us, {:.1} s",
        it.ops(),
        card.reads,
        card.writes,
        card.delay_us,
        elapsed.as_secs_f32()
    );
    if mode == Mode::DryRun {
        let _ = writeln!(
            summary,
            "registros que escribiría: {} MMIO ({changed} cambiarían), {} SMC",
            card.shadow().len(),
            card.smc_shadow().len()
        );
    }
    let _ = writeln!(summary, "errores de acceso: {}", card.errors);
    let _ = writeln!(summary, "avisos del intérprete: {:?}", it.warnings);
    print!("{summary}");
    write_synced(&out.join("post-resumen.txt"), &summary).map_err(|e| e.to_string())?;
    write_synced(&out.join("post-escrituras.txt"), &writes).map_err(|e| e.to_string())?;
    write_synced(&out.join("post-accesos.txt"), &log).map_err(|e| e.to_string())?;
    paso("fin de la tarjeta");
    Ok(ok && card.errors == 0)
}

/// Lo que la etapa Y necesita para rehacer el arranque completo tras el reset.
struct RecoveryCtx<'a> {
    vfio: &'a VfioDevice,
    dev: &'a PciDevice,
    image: &'a [u8],
    expected: &'a [(String, u32)],
    mc_dir: Option<&'a Path>,
    fw_dir: &'a Path,
    out: &'a Path,
}

/// Página de VRAM para la puerta, las marcas y la fence de Y (fuera de todo lo demás).
const RECOVERY_SCRATCH_VRAM: u64 = 0x1300_0000;

/// Etapa Y: Y1 cuelga SDMA0 y lo recupera con soft reset; Y2 lo vuelve a colgar
/// y recupera la tarjeta entera con el reset del bus (VFIO) y el arranque
/// completo: POST, firmware del MC, microcódigos por el SMU y anillos B/E.
fn recovery_stage(ctx: &RecoveryCtx<'_>, text: &mut String, summary: &mut Vec<String>) {
    let save = |text: &str, summary: &[String]| {
        let _ = write_synced(&ctx.out.join("recuperar.txt"), text);
        let _ = write_synced(&ctx.out.join("gfx-resumen.txt"), summary.join("\n") + "\n");
    };
    for (stage, req) in [("B", "gfx-B: OK"), ("E", "gfx-E: OK")] {
        if !summary.iter().any(|l| l.starts_with(req)) {
            summary.push(format!("gfx-Y: SALTADO ({stage} no pasó)"));
            save(text, summary);
            return;
        }
    }
    let bar = match ctx.vfio.map_bar5() {
        Ok(b) => b,
        Err(e) => {
            summary.push(format!("gfx-Y: FALLA (BAR5: {e})"));
            save(text, summary);
            return;
        }
    };
    let window = RegisterWindow::new(&bar, bar.len() as u32);
    let mut card = MmioCard::new(&window, bar.len() as u32, false);
    card.log_limit = 0;
    let memsize = u64::from(card.reg_read(bif_5_0::mm::CONFIG_MEMSIZE) & 0xffff) << 20;
    if memsize < RECOVERY_SCRATCH_VRAM + recovery::SCRATCH_BYTES {
        summary.push("gfx-Y: FALLA (VRAM insuficiente)".into());
        save(text, summary);
        return;
    }
    let layout = RingLayout::new(GFX_RINGS_VRAM, smu_load::vram_mc_base(&mut card));

    // Y1: soft reset del SDMA.
    paso("Y1: colgar SDMA0 y soft reset (EMPEZADA)");
    summary.push("gfx-Y: EMPEZADA (Y1: SDMA0 colgado en POLL_REGMEM, soft reset)".into());
    save(text, summary);
    let _ = writeln!(text, "\n== Y1: SDMA0 colgado y soft reset");
    let y1 = recovery::probe_sdma_soft_reset(
        &mut card,
        &layout,
        RECOVERY_SCRATCH_VRAM,
        text,
        &mut |s| paso(s),
    );
    summary.pop();
    let y1 = match y1 {
        Ok(r) => {
            let _ = writeln!(text, "Y1: {r:x?}");
            Ok(r)
        }
        Err(e) => {
            let _ = writeln!(text, "Y1: {e}");
            Err(e)
        }
    };
    let y1_text = match &y1 {
        Ok(r) => format!(
            "Y1 soft reset: marca {:#x}, SRBM_STATUS2 {:#x} -> {:#x}, fence nueva {:#x} en {} us",
            r.hang.before,
            r.hang.srbm_status2,
            r.status2_after_reset,
            r.recovered_fence,
            r.recovery_us,
        ),
        Err(e) => format!("Y1 FALLA: {e}"),
    };
    summary.push(format!("gfx-Y: EMPEZADA ({y1_text}; Y2 sigue)"));
    save(text, summary);
    summary.pop();

    // Y2: colgar otra vez (si Y1 dejó el SDMA usable) y reset de toda la tarjeta.
    // Si Y1 falló, el motor ya está en mal estado: se escala directo al reset.
    paso("Y2: colgar SDMA0 y reset del bus (EMPEZADA)");
    let _ = writeln!(
        text,
        "\n== Y2: SDMA0 colgado, reset del bus y arranque completo"
    );
    let hung = if y1.is_ok() {
        let hang =
            recovery::hang_sdma0(&mut card, &layout, RECOVERY_SCRATCH_VRAM, &mut |s| paso(s));
        let _ = writeln!(text, "Y2: cuelgue {hang:x?}");
        matches!(hang, Ok(h) if h.is_hung())
    } else {
        let _ = writeln!(text, "Y2: sin cuelgue nuevo (Y1 falló; se escala al reset)");
        false
    };
    summary.push(format!(
        "gfx-Y: EMPEZADA ({y1_text}; Y2: reset del bus por VFIO y arranque completo)"
    ));
    save(text, summary);
    let started = std::time::Instant::now();
    let y2 = full_reset_and_bring_up(ctx, &window, bar.len() as u32, text);
    let total_ms = started.elapsed().as_millis();
    summary.pop();
    let y2_text = match &y2 {
        Ok(steps) => format!(
            "Y2 reset del bus{}: {steps}, total {total_ms} ms",
            if hung {
                " con SDMA0 colgado"
            } else {
                " sin cuelgue nuevo"
            }
        ),
        Err(e) => format!("Y2 FALLA: {e} ({total_ms} ms)"),
    };
    let _ = writeln!(text, "{y2_text}");
    summary.push(format!(
        "gfx-Y: {} ({y1_text}; {y2_text})",
        if recovery_passed(y1.is_ok(), hung, y2.is_ok()) {
            "OK"
        } else {
            "FALLA"
        }
    ));
    save(text, summary);
}

/// Z: CP GFX0 colgado y soft reset; si la fence nueva no llega, escalar al
/// reset del bus y repetir POST/MC/SMU/B. No se prueba una KCQ ajena aquí.
fn cp_recovery_stage(ctx: &RecoveryCtx<'_>, text: &mut String, summary: &mut Vec<String>) {
    let save = |text: &str, summary: &[String]| {
        let _ = write_synced(&ctx.out.join("recuperar-cp.txt"), text);
        let _ = write_synced(&ctx.out.join("gfx-resumen.txt"), summary.join("\n") + "\n");
    };
    for (stage, req) in [("C", "gfx-C: OK"), ("H", "gfx-H: OK"), ("J", "gfx-J: OK")] {
        if !summary.iter().any(|l| l.starts_with(req)) {
            summary.push(format!("gfx-Z: SALTADO ({stage} no pasó)"));
            save(text, summary);
            return;
        }
    }
    const SCRATCH: u64 = 0x1301_0000;
    let bar5 = match ctx.vfio.map_bar5() {
        Ok(b) => b,
        Err(e) => {
            summary.push(format!("gfx-Z: FALLA (BAR5: {e})"));
            save(text, summary);
            return;
        }
    };
    let bar2 = match ctx.vfio.map_bar2() {
        Ok(b) => b,
        Err(e) => {
            summary.push(format!("gfx-Z: FALLA (BAR2: {e})"));
            save(text, summary);
            return;
        }
    };
    let window = RegisterWindow::new(&bar5, bar5.len() as u32);
    let mut card = MmioCard::new(&window, bar5.len() as u32, false);
    card.log_limit = 0;
    let memsize = u64::from(card.reg_read(bif_5_0::mm::CONFIG_MEMSIZE) & 0xffff) << 20;
    if memsize < SCRATCH + 64 {
        summary.push("gfx-Z: FALLA (VRAM insuficiente)".into());
        save(text, summary);
        return;
    }
    let l = RingLayout::new(GFX_RINGS_VRAM, smu_load::vram_mc_base(&mut card));
    paso("Z: colgar el CP de GFX0 (EMPEZADA)");
    summary.push("gfx-Z: EMPEZADA (CP WAIT_REG_MEM y soft reset)".into());
    save(text, summary);
    let _ = writeln!(text, "\n== Z: cuelgue y reset del CP GFX0");
    let old_aperture = polaris_linux::doorbell::enable_aperture(&mut card, true);
    let probe = gfx_recovery::probe_cp_soft_reset(
        &mut card, &bar2, &l, SCRATCH, text, &mut |s| paso(s),
    );
    summary.pop();
    // Si la recuperación suave falló, NO leer más estado del CP: el motor puede
    // estar atascado. Y ya demostró que el reset del bus permite arrancar.
    match probe {
        Ok(r) => {
            let _ = writeln!(text, "Z: CP recuperado en {} us", r.recovery_us);
            summary.push(format!(
                "gfx-Z: OK (CP WAIT_REG_MEM: marca {:#x}, RPTR {:#x}/WPTR {:#x}; nueva fence {:#x}, trabajo colgado no continuó; {} us)",
                r.before, r.rptr, r.wptr, r.recovered_fence, r.recovery_us
            ));
            // Ya hay fence host-visible; es seguro restaurar el BIF.
            card.reg_write(bif_5_0::mm::BIF_DOORBELL_APER_EN, old_aperture);
        }
        Err(e) => {
            let _ = writeln!(text, "Z: soft reset sin prueba suficiente: {e}; escalar a bus");
            summary.push(format!("gfx-Z: EMPEZADA (soft reset falló: {e}; reset del bus)"));
            save(text, summary);
            // El ioctl resetea el dispositivo incluso si el CP no responde. El
            // mapeo BAR5 se reutiliza como en Y2, que pasó en HW.
            let t = std::time::Instant::now();
            let fallback = full_reset_and_bring_up(ctx, &window, bar5.len() as u32, text);
            summary.pop();
            summary.push(format!(
                "gfx-Z: FALLA (soft reset: {e}; fallback bus: {} en {} ms)",
                fallback.map(|s| format!("OK, {s}")).unwrap_or_else(|f| format!("FALLA: {f}")),
                t.elapsed().as_millis(),
            ));
        }
    }
    save(text, summary);
}

/// ZK, segunda mitad: el reset del bus con las páginas host de la KCQ aún
/// mapeadas y el arranque completo. Corre siempre que ZK empezó (si el descarte
/// falló es el escalón siguiente, como `kfd_hws_hang`).
fn kcq_bus_stage(ctx: &RecoveryCtx<'_>, text: &mut String, summary: &mut Vec<String>) {
    let Some(at) = summary.iter().position(|l| l.starts_with("gfx-ZK:")) else {
        summary.push("gfx-ZK: FALLA (la etapa no corrió: ¿bus master o J?)".into());
        return;
    };
    let stage = summary.remove(at);
    if stage.starts_with("gfx-ZK: SALTADO") {
        summary.push(stage);
        return;
    }
    let bar5 = match ctx.vfio.map_bar5() {
        Ok(b) => b,
        Err(e) => {
            summary.push(format!("gfx-ZK: FALLA (BAR5: {e}; {stage})"));
            return;
        }
    };
    let window = RegisterWindow::new(&bar5, bar5.len() as u32);
    paso("ZK: reset del bus con las páginas host aún mapeadas");
    let _ = writeln!(text, "\n== ZK: reset del bus tras la KCQ ({stage})");
    let t = std::time::Instant::now();
    let bus = full_reset_and_bring_up(ctx, &window, bar5.len() as u32, text);
    let ms = t.elapsed().as_millis();
    summary.push(kcq_recovery_line(&stage, bus, ms));
}

/// ZK pasa solo con el descarte verificado Y el reset del bus con arranque.
fn kcq_recovery_line(stage: &str, bus: Result<String, String>, ms: u128) -> String {
    let detail = stage
        .strip_prefix(KCQ_PENDING)
        .map(|rest| rest.trim_end_matches(')').trim());
    match (detail, bus) {
        (Some(detail), Ok(steps)) => {
            format!("gfx-ZK: OK (KCQ:{detail}; bus: {steps}, {ms} ms)")
        }
        (_, bus) => format!(
            "gfx-ZK: FALLA ({stage}; bus: {})",
            bus.map(|s| format!("OK, {s}"))
                .unwrap_or_else(|e| format!("FALLA: {e}"))
        ),
    }
}

/// Y pasa solo con las dos recuperaciones y un cuelgue real antes del reset del
/// bus: un Y2 sin cuelgue prueba el arranque, no la recuperación.
fn recovery_passed(y1_ok: bool, y2_hung: bool, y2_ok: bool) -> bool {
    y1_ok && y2_hung && y2_ok
}

/// Reset del bus con la tarjeta colgada y el arranque completo de nuevo.
fn full_reset_and_bring_up<M: Mmio>(
    ctx: &RecoveryCtx<'_>,
    window: &RegisterWindow<'_, M>,
    bar_len: u32,
    text: &mut String,
) -> Result<String, String> {
    let t = std::time::Instant::now();
    let ms = |t: &std::time::Instant| t.elapsed().as_millis();
    paso("Y2: VFIO_DEVICE_PCI_HOT_RESET");
    ctx.vfio
        .hot_reset()
        .map_err(|e| format!("hot reset: {e}"))?;
    let reset_ms = ms(&t);
    paso("Y2: reset hecho; leer BIOS_SCRATCH_7");
    let mut card = MmioCard::new(window, bar_len, false);
    card.log_limit = 0;
    if !recovery::card_alive(&mut card) {
        return Err("la tarjeta no responde tras el reset (0xffffffff)".into());
    }
    let s7 = card.reg_read(bif_5_0::mm::BIOS_SCRATCH_7);
    let _ = writeln!(
        text,
        "Y2: reset en {reset_ms} ms, BIOS_SCRATCH_7 {s7:#010x}"
    );
    if !needs_post(s7) {
        return Err(format!(
            "el reset no borró el POST (BIOS_SCRATCH_7 {s7:#010x}): no fue un reset completo"
        ));
    }
    paso("Y2: scratch de la VBIOS como amdgpu");
    scratch_regs_init(window)?;
    paso("Y2: ASIC_Init REAL");
    let mut scratch = vec![0u32; 5 * 1024];
    let mut it = Interpreter::new(ctx.image, &mut scratch).map_err(|e| format!("ROM: {e:?}"))?;
    it.max_ops = MAX_OPS;
    it.asic_init(&mut card)
        .map_err(|e| format!("ASIC_Init: {e:?}"))?;
    if card.errors != 0 {
        return Err(format!("ASIC_Init: {} errores de acceso", card.errors));
    }
    let post_ms = ms(&t);
    let mc_dir = ctx.mc_dir.ok_or("sin --mc-fw")?;
    let mut mc_text = String::new();
    let (name, data) = mc_firmware(ctx.dev, mc_dir)?;
    let mc = load_mc(window, bar_len, &name, &data, &mut mc_text)?;
    let _ = write!(text, "{mc_text}");
    if !mc.trained {
        return Err("firmware del MC sin entrenamiento".into());
    }
    paso("Y2: comprobar después del POST");
    let mut verified = String::new();
    let failed = verify(window, ctx.expected, true, &mut verified);
    let _ = write!(text, "{verified}");
    if failed != 0 {
        return Err(format!("{failed} comprobación(es) del POST fallaron"));
    }
    let mc_ms = ms(&t);
    paso("Y2: aperturas del MC y microcódigos por el SMU");
    let mut card = MmioCard::new(window, bar_len, false);
    card.log_limit = 0;
    let memsize = u64::from(card.reg_read(bif_5_0::mm::CONFIG_MEMSIZE) & 0xffff) << 20;
    rings::mc_program(&mut card, memsize, GFX_SCRATCH_VRAM, text);
    let images = gfx_sdma_firmware::prepare(ctx.dev.device, ctx.dev.revision, ctx.fw_dir)
        .map_err(|e| format!("imágenes: {e:?}"))?;
    let (r, _) = smu_load::load_ucodes(
        &mut card,
        &images,
        |hard| smc_firmware(ctx.dev, ctx.fw_dir, hard),
        GFX_FW_VRAM,
        text,
    )?;
    if !r.loaded {
        return Err(format!("UcodeLoadStatus {:#x}", r.status));
    }
    let smu_ms = ms(&t);
    paso("Y2: anillo SDMA0 y fence (B/E de nuevo)");
    let layout = RingLayout::new(GFX_RINGS_VRAM, smu_load::vram_mc_base(&mut card));
    let b = rings::sdma0_ring_test(&mut card, &layout, text, &mut |s| paso(s));
    if !b.passed {
        return Err(format!("B tras el reset: leído {:#x}", b.seen));
    }
    let e = rings::sdma_ring_test(
        &mut card,
        &layout,
        0,
        SdmaTest::Fence {
            seq: 0x1002,
            trap: false,
        },
        text,
        &mut |s| paso(s),
    );
    if !e.passed {
        return Err(format!("fence tras el reset: leído {:#x}", e.seen));
    }
    Ok(format!(
        "reset {reset_ms} ms, POST {post_ms} ms, MC {mc_ms} ms, SMU {smu_ms} ms, B+fence {:#x} {} ms",
        e.seen,
        ms(&t)
    ))
}

fn gfx_failed(
    lines: &[String],
    requested_load: bool,
    requested_shader: bool,
    requested_gfx_load: bool,
    requested_vmid1: bool,
) -> bool {
    let ok = |p: &str| lines.iter().any(|line| line.starts_with(p));
    (requested_shader && !ok("gfx-N: OK"))
        || (requested_load && !ok("gfx-M: OK"))
        || (requested_gfx_load && !ok("gfx-O: OK"))
        || (requested_vmid1 && !ok("gfx-P: OK"))
}

/// `--fase5` exige el control P, la copia real Q y el remapeo R.
fn gfx_failed_phase5(lines: &[String]) -> bool {
    ["gfx-P: OK", "gfx-Q: OK", "gfx-R: OK"]
        .iter()
        .any(|prefix| !lines.iter().any(|line| line.starts_with(prefix)))
}

/// `--aislamiento` exige todos los controles y S.
fn gfx_failed_isolation(lines: &[String]) -> bool {
    gfx_failed_phase5(lines) || !lines.iter().any(|line| line.starts_with("gfx-S: OK"))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let (mode, dir) = match (arg("--ensayo"), arg("--real")) {
        (Some(d), None) => (Mode::DryRun, PathBuf::from(d)),
        (None, Some(d)) => (Mode::Real, PathBuf::from(d)),
        _ => {
            eprintln!("uso: polaris-post --ensayo <dir-salida> [--pasos <archivo>]");
            eprintln!(
                "     polaris-post --real <dir-salida> --expect esperados.txt [--pasos <archivo>]"
            );
            std::process::exit(2);
        }
    };
    let expected_text = match (mode, arg("--expect")) {
        (_, Some(p)) => std::fs::read_to_string(&p).unwrap_or_else(|e| {
            eprintln!("no pude leer {p}: {e}");
            std::process::exit(2);
        }),
        (Mode::Real, None) => {
            eprintln!("--real necesita --expect esperados.txt para comprobar el resultado");
            std::process::exit(2);
        }
        (Mode::DryRun, None) => String::new(),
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
        let mc_dir = arg("--mc-fw").map(PathBuf::from);
        let gfx_dir = arg("--gfx").map(PathBuf::from);
        match run(
            dev,
            &out,
            mode,
            &parse_expected(&expected_text, &dev.bdf),
            mc_dir.as_deref(),
            gfx_dir.as_deref(),
        ) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    #[test]
    fn kcq_recovery_needs_the_discard_and_the_bus_reset() {
        let pending = format!("{KCQ_PENDING} marca 0x4b435101; reset_queues 80 us)");
        let ok = kcq_recovery_line(&pending, Ok("reset 138 ms".into()), 300);
        assert!(ok.starts_with("gfx-ZK: OK"), "{ok}");
        assert!(ok.contains("marca 0x4b435101"), "{ok}");
        // Descarte bien, pero la tarjeta no volvió: FALLA.
        let no_bus = kcq_recovery_line(&pending, Err("sin POST".into()), 300);
        assert!(no_bus.starts_with("gfx-ZK: FALLA"), "{no_bus}");
        // El MEC abandonó el reset y el bus recuperó la tarjeta: es la
        // escalera de KFD en gfx8 (kfd_hws_hang), y pasa.
        let abandoned = format!(
            "{KCQ_PENDING} el MEC abandonó reset_queues (queue_doorbell_id0 0x4); puerta cerrada)"
        );
        let escalated = kcq_recovery_line(&abandoned, Ok("reset 135 ms".into()), 300);
        assert!(escalated.starts_with("gfx-ZK: OK"), "{escalated}");
        assert!(escalated.contains("abandonó"), "{escalated}");
        // El bus salvó la tarjeta, pero el descarte falló: sigue siendo FALLA.
        let failed = kcq_recovery_line("gfx-ZK: FALLA (no hubo cuelgue)", Ok("reset".into()), 300);
        assert!(failed.starts_with("gfx-ZK: FALLA"), "{failed}");
        assert!(failed.contains("bus: OK"), "{failed}");
    }

    /// BAR con MM_INDEX/MM_INDEX_HI/MM_DATA sobre una VRAM simulada.
    #[derive(Default)]
    struct Fake {
        regs: RefCell<BTreeMap<u32, u32>>,
        vram: RefCell<BTreeMap<u64, u32>>,
    }

    impl Fake {
        fn pos(&self) -> u64 {
            let r = self.regs.borrow();
            let lo = u64::from(
                r.get(&byte_offset(bif_5_0::mm::MM_INDEX))
                    .copied()
                    .unwrap_or(0)
                    & 0x7fff_ffff,
            );
            let hi = u64::from(
                r.get(&byte_offset(bif_5_0::mm::MM_INDEX_HI))
                    .copied()
                    .unwrap_or(0),
            );
            lo | (hi << 31)
        }
    }

    impl Mmio for Fake {
        fn read32(&self, off: u32) -> u32 {
            if off == byte_offset(bif_5_0::mm::MM_DATA) {
                return self
                    .vram
                    .borrow()
                    .get(&self.pos())
                    .copied()
                    .unwrap_or(0x1234);
            }
            self.regs.borrow().get(&off).copied().unwrap_or(0)
        }
        fn write32(&self, off: u32, v: u32) {
            if off == byte_offset(bif_5_0::mm::MM_DATA) {
                let p = self.pos();
                self.vram.borrow_mut().insert(p, v);
            } else {
                self.regs.borrow_mut().insert(off, v);
            }
        }
    }

    #[test]
    fn shader_probe_failure_fails_post_even_without_long_load() {
        assert!(gfx_failed(
            &["gfx-N: FALLA (firma ausente)".into()],
            false,
            true,
            false,
            false
        ));
        assert!(gfx_failed(
            &["gfx-N: EMPEZADA".into()],
            false,
            true,
            false,
            false
        ));
        assert!(gfx_failed(&["gfx-L: OK".into()], false, true, false, false));
        assert!(!gfx_failed(
            &["gfx-N: OK (firma y fence)".into()],
            false,
            true,
            false,
            false
        ));
    }

    /// `20261205-001519` mostró `gfx-O: OK (... comprobados, \\` y la línea siguiente
    /// con espacios: un `\\\\` en lugar de la continuación de cadena de Rust.
    #[test]
    fn summary_lines_have_no_literal_backslash() {
        let src = include_str!("polaris-post.rs");
        for (i, line) in src.lines().enumerate() {
            let t = line.trim_start();
            if t.starts_with('"') && t.contains("gfx-") {
                assert!(!t.contains("\\\\"), "línea {}: {t}", i + 1);
            }
        }
    }

    #[test]
    fn requested_vmid1_must_pass() {
        let lines = vec!["gfx-K: OK".into(), "gfx-P: SALTADO".into()];
        assert!(gfx_failed(&lines, false, false, false, true));
        assert!(!gfx_failed(
            &["gfx-P: OK (VMID1)".into()],
            false,
            false,
            false,
            true
        ));
    }

    #[test]
    fn requested_phase5_requires_control_buffers_and_remap() {
        let complete = vec!["gfx-P: OK".into(), "gfx-Q: OK".into(), "gfx-R: OK".into()];
        assert!(!gfx_failed_phase5(&complete));
        for missing in 0..3 {
            let mut lines = complete.clone();
            lines[missing] = "gfx-X: SALTADO".into();
            assert!(gfx_failed_phase5(&lines), "falta etapa {missing}");
        }
        assert!(gfx_failed_phase5(&[
            "gfx-P: OK".into(),
            "gfx-Q: OK".into(),
            "gfx-R: EMPEZADA".into(),
        ]));
    }

    #[test]
    fn real_vm_stages_require_gfx_before_opening_vfio() {
        assert!(validate_gfx_requirement(Mode::Real, false, true).is_err());
        assert!(validate_gfx_requirement(Mode::Real, true, true).is_ok());
        assert!(validate_gfx_requirement(Mode::Real, false, false).is_ok());
        assert!(validate_gfx_requirement(Mode::DryRun, false, true).is_ok());
    }

    #[test]
    fn recovery_needs_both_levels_and_a_real_hang() {
        assert!(recovery_passed(true, true, true));
        assert!(!recovery_passed(false, false, true), "Y1 falló");
        assert!(!recovery_passed(true, false, true), "Y2 sin cuelgue");
        assert!(!recovery_passed(true, true, false), "Y2 no arrancó");
    }

    #[test]
    fn requested_isolation_requires_every_control_and_s() {
        let complete = vec![
            "gfx-P: OK".into(),
            "gfx-Q: OK".into(),
            "gfx-R: OK".into(),
            "gfx-S: OK".into(),
        ];
        assert!(!gfx_failed_isolation(&complete));
        for missing in 0..4 {
            let mut lines = complete.clone();
            lines[missing] = "gfx-X: SALTADO".into();
            assert!(gfx_failed_isolation(&lines), "falta etapa {missing}");
        }
        assert!(gfx_failed_isolation(&[
            "gfx-P: OK".into(),
            "gfx-Q: OK".into(),
            "gfx-R: OK".into(),
            "gfx-S: EMPEZADA".into(),
        ]));
    }

    #[test]
    fn requested_gfx_load_must_pass() {
        let n = "gfx-N: OK (N2)".to_string();
        assert!(gfx_failed(
            std::slice::from_ref(&n),
            false,
            true,
            true,
            false
        ));
        assert!(gfx_failed(
            &[n.clone(), "gfx-O: EMPEZADA (carga)".into()],
            false,
            true,
            true,
            false
        ));
        assert!(gfx_failed(
            &[n.clone(), "gfx-O: FALLA (x)".into()],
            false,
            true,
            true,
            false
        ));
        assert!(!gfx_failed(
            &[n.clone(), "gfx-O: OK (3600 s)".into()],
            false,
            true,
            true,
            false
        ));
        // N5 es diagnóstico: no cambia el resultado.
        assert!(!gfx_failed(
            &[
                n,
                "gfx-N5: DIAG (N5 bucle=sin-fence tras matar (2 waves))".into()
            ],
            false,
            true,
            false,
            false
        ));
    }

    #[test]
    fn requested_load_missing_or_skipped_fails_post() {
        assert!(gfx_failed(
            &["gfx-L: FALLA (DPM)".into()],
            true,
            false,
            false,
            false
        ));
        assert!(gfx_failed(
            &["gfx-M: SALTADO (L no pasó)".into()],
            true,
            false,
            false,
            false
        ));
        assert!(gfx_failed(&["gfx-L: OK".into()], true, false, false, false));
        assert!(!gfx_failed(
            &["gfx-M: OK (600 s)".into()],
            true,
            false,
            false,
            false
        ));
        assert!(!gfx_failed(
            &["gfx-L: OK".into()],
            false,
            false,
            false,
            false
        ));
    }

    #[test]
    fn failed_load_stage_fails_post() {
        assert!(gfx_failed(
            &["gfx-M: FALLA (motor detenido)".into()],
            true,
            false,
            false,
            false
        ));
        assert!(gfx_failed(
            &["gfx-M: EMPEZADA (carga)".into()],
            true,
            false,
            false,
            false
        ));
        assert!(!gfx_failed(
            &["gfx-M: OK (600 s)".into()],
            true,
            false,
            false,
            false
        ));
    }

    #[test]
    fn vram_by_mm_index_above_4g() {
        let f = Fake::default();
        let w = RegisterWindow::new(&f, 0x4_0000);
        // 8 GB - 4 KiB: hace falta MM_INDEX_HI.
        let pos = (8192u64 << 20) - 0x1000;
        assert_eq!(vram_access(&w, pos, None), Ok(0x1234));
        vram_access(&w, pos, Some(0xa5a5_005a)).unwrap();
        assert_eq!(vram_access(&w, pos, None), Ok(0xa5a5_005a));
        assert_eq!(f.vram.borrow().keys().copied().collect::<Vec<_>>(), [pos]);
        assert_eq!(f.regs.borrow()[&byte_offset(bif_5_0::mm::MM_INDEX_HI)], 3);
    }

    #[test]
    fn scratch_init_like_amdgpu() {
        let f = Fake::default();
        let w = RegisterWindow::new(&f, 0x4_0000);
        let s2 = byte_offset(bif_5_0::mm::BIOS_SCRATCH_0 + 2);
        let s6 = byte_offset(bif_5_0::mm::BIOS_SCRATCH_0 + 6);
        w.write(s2, 0x2001_0001).unwrap();
        w.write(s6, 0x1).unwrap();
        scratch_regs_init(&w).unwrap();
        assert_eq!(w.read(s2), Ok(0x1));
        assert_eq!(w.read(s6), Ok(0x2000_0001));
    }

    #[test]
    fn later_stages_stop_at_the_first_failed_requested_control() {
        let lines = |p: &str, q: &str, r: &str, s: &str, t: &str| {
            vec![
                format!("gfx-P: {p}"),
                format!("gfx-Q: {q}"),
                format!("gfx-R: {r}"),
                format!("gfx-S: {s}"),
                format!("gfx-T: {t}"),
            ]
        };
        let good = lines("OK", "OK", "OK", "OK", "OK");
        assert_eq!(missing_requested_control(&good, true, true, true), None);
        for (index, expected) in [(0, "P"), (1, "Q"), (2, "R"), (3, "S"), (4, "T")] {
            let mut bad = good.clone();
            bad[index] = bad[index].replace("OK", "FALLA");
            assert_eq!(
                missing_requested_control(&bad, true, true, true),
                Some(expected),
                "debe detenerse en {expected}: {bad:?}"
            );
        }
    }

    #[test]
    fn unrequested_controls_do_not_block_standalone_stages() {
        let only_p = vec!["gfx-P: OK".into()];
        assert_eq!(
            missing_requested_control(&only_p, false, false, false),
            None
        );
        assert_eq!(
            missing_requested_control(&only_p, true, false, false),
            Some("Q")
        );
        assert_eq!(
            missing_requested_control(&only_p, false, true, false),
            Some("Q")
        );
        let through_s = vec![
            "gfx-P: OK".into(),
            "gfx-Q: OK".into(),
            "gfx-R: OK".into(),
            "gfx-S: OK".into(),
        ];
        assert_eq!(
            missing_requested_control(&through_s, true, true, true),
            Some("T")
        );
    }

    #[test]
    fn kcq_requires_a_working_kiq_and_the_runlist_success_line() {
        let good = vec!["gfx-J: OK".to_string(), "gfx-P: OK".to_string()];
        assert_eq!(missing_kcq_control(&good, false, false, false), None);
        let no_kiq = vec!["gfx-J: FALLA".to_string(), "gfx-P: OK".to_string()];
        assert_eq!(missing_kcq_control(&no_kiq, false, false, false), Some("J"));
        let no_p = vec!["gfx-J: OK".to_string(), "gfx-P: FALLA".to_string()];
        assert_eq!(missing_kcq_control(&no_p, false, false, false), Some("P"));
        assert!(kcq_succeeded(&[
            "gfx-U: OK (KCQ VMID8 vía runlist MEC: prueba)".to_string()
        ]));
        assert!(!kcq_succeeded(&[
            "gfx-U: OK (KCQ VMID1: activación directa)".to_string()
        ]));
    }

    #[test]
    fn mc_firmware_like_amdgpu() {
        let dir = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../target/firmware/amdgpu"
        ));
        if !dir.exists() {
            return;
        }
        let dev = |device, revision| PciDevice {
            path: PathBuf::new(),
            bdf: "0000:02:00.0".into(),
            device,
            revision,
            driver: None,
        };
        // RX 580 rev e7 (P20): polaris10_mc.bin, igual que fwcheck en el live.
        let (name, data) = mc_firmware(&dev(0x67df, 0xe7), dir).unwrap();
        assert_eq!(name, "polaris10_mc.bin");
        let mut text = String::new();
        // Contra el BAR simulado: el ensayo pasa y la carga real espera los 100 ms.
        let f = Fake::default();
        let w = RegisterWindow::new(&f, 0x4_0000);
        let r = load_mc(&w, 0x4_0000, &name, &data, &mut text).unwrap();
        assert!(!r.trained);
        assert!(text.contains("24 pares io_debug, 8071 dwords"), "{text}");
        // P30 (rev e1) usa k_mc.
        assert_eq!(
            mc_firmware(&dev(0x67df, 0xe1), dir).unwrap().0,
            "polaris10_k_mc.bin"
        );
    }
}
