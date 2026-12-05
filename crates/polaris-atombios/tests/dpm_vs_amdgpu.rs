// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 4: la `SMU74_Discrete_DpmTable` que arma Rust contra la que dejó amdgpu en el
//! SMC de la RX 580 (volcado `20261204-022420`, `polaris-smcdump`).
//!
//! Necesita la ROM (`target/vbios/polaris.rom`, no versionada) y el volcado en
//! `target/smc-fixture/` (`smc-header.txt`, `smc-regs.txt`, `smc-tables.bin`). Sin
//! ellos se salta.
use std::collections::BTreeMap;

use polaris_atombios::atom::Interpreter;
use polaris_atombios::smu74::dpm::{build, layout, System};
use polaris_atombios::smu74::fan::FanHardware;
use polaris_atombios::smu74::link::PcieCaps;
use polaris_atombios::smu74::{dpm_table, smc_bytes_from_dump};
use polaris_atombios::AtomBios;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target");

struct Dump {
    header: BTreeMap<String, u32>,
    regs: BTreeMap<String, u32>,
    fuses: BTreeMap<u32, u32>,
    smc: Vec<u8>,
    start: u32,
}

impl Dump {
    fn read() -> Option<Self> {
        let d = format!("{DIR}/smc-fixture");
        let hex = |v: &str| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok();
        let mut header = BTreeMap::new();
        for l in std::fs::read_to_string(format!("{d}/smc-header.txt"))
            .ok()?
            .lines()
        {
            let mut w = l.split_whitespace();
            if let (Some(k), Some(v)) = (w.next(), w.next()) {
                header.insert(k.to_string(), hex(v)?);
            }
        }
        let (mut regs, mut fuses) = (BTreeMap::new(), BTreeMap::new());
        for l in std::fs::read_to_string(format!("{d}/smc-regs.txt"))
            .ok()?
            .lines()
        {
            let w: Vec<&str> = l.split_whitespace().collect();
            if w.len() == 3 {
                if w[0] == "efuse" {
                    fuses.insert(hex(w[1])?, hex(w[2])?);
                } else {
                    regs.insert(w[0].to_string(), hex(w[2])?);
                }
            }
        }
        let raw = std::fs::read(format!("{d}/smc-tables.bin")).ok()?;
        let mut smc = vec![0u8; raw.len()];
        smc_bytes_from_dump(&raw, &mut smc);
        let start = header["dump_start"];
        Some(Self {
            header,
            regs,
            fuses,
            smc,
            start,
        })
    }

    fn table(&self, name: &str, len: usize) -> &[u8] {
        let o = (self.header[name] - self.start) as usize;
        &self.smc[o..o + len]
    }
}

fn inputs() -> Option<(Vec<u8>, Dump)> {
    let image = std::fs::read(format!("{DIR}/vbios/polaris.rom")).ok()?;
    if AtomBios::new(&image).ok()?.subsystem().ok()? != (0x1da2, 0xe366) {
        return None;
    }
    Some((image, Dump::read()?))
}

/// Campos que amdgpu cambia después de `init_smc_table` o que dependen del estado del
/// sistema, y no de la VBIOS: se comparan aparte o se excluyen.
fn runtime_field(o: usize) -> Option<&'static str> {
    let in_level = |base: usize, size: usize, n: usize, field: usize, len: usize| {
        (0..n).any(|i| {
            let f = base + i * size + field;
            (f..f + len).contains(&o)
        })
    };
    if in_level(dpm_table::GRAPHICS_LEVEL, 0x38, 8, 26, 1) {
        return Some(
            "GraphicsLevel.EnabledForActivity (amdgpu activa los niveles según el estado)",
        );
    }
    if in_level(dpm_table::MEMORY_LEVEL, 0x18, 4, 14, 1) {
        return Some("MemoryLevel.EnabledForActivity");
    }
    if in_level(dpm_table::MEMORY_LEVEL, 0x18, 4, 12, 1) {
        return Some("MemoryLevel.StutterEnable (depende de las pantallas)");
    }
    if (layout::CURR_SCLK_PLL_RANGE..layout::CURR_SCLK_PLL_RANGE + 4).contains(&o) {
        return Some("CurrSclkPllRange (lo escribe el firmware)");
    }
    if (0x584..0x5a4).contains(&o) {
        return Some("DisplayWatermark (smu7_program_display_gap / watermarks)");
    }
    if o == 0xd3 {
        return Some("MasterDeepSleepControl (lo escribe el firmware)");
    }
    None
}

#[test]
fn dpm_table_matches_amdgpu() {
    let Some((image, dump)) = inputs() else {
        eprintln!("sin ROM o volcado del SMC; se salta");
        return;
    };
    let bios = AtomBios::new(&image).unwrap();
    let mut scratch = vec![0u32; 5 * 1024];
    let mut it = Interpreter::new(&image, &mut scratch).unwrap();
    let fuses = |a: u32| dump.fuses.get(&a).copied();
    let sys = System {
        device: 0x67df,
        revision: 0xe7,
        fuses: &fuses,
        // collect/pcie.txt: Gen3 x16 en ambos lados, PCIe DPM apagado (CPU Intel).
        pcie: PcieCaps::new(3, 16, 3, 16).without_dpm(),
        bios_scratch_4: 0x0002_0000,
        gddr5: true,
        vram_width: 256,
        fan: FanHardware {
            duty100: dump.regs["CG_FDO_CTRL1"] & 0xff,
            temp_sel: ((dump.regs["CG_MULT_THERMAL_CTRL"] >> 20) & 0xff) as u8,
            xclk: 2500,
        },
    };
    let t = build(&bios, &mut it, &sys).unwrap();
    let smc = dump.table("DpmTable", dpm_table::SIZE);
    let mut diffs = Vec::new();
    for o in layout::UPLOAD_START..dpm_table::SIZE {
        if t.dpm[o] != smc[o] && runtime_field(o).is_none() {
            diffs.push(format!(
                "{o:#05x}: Rust {:#04x} SMC {:#04x}",
                t.dpm[o], smc[o]
            ));
        }
    }
    for o in layout::UPLOAD_START..dpm_table::SIZE {
        if let Some(why) = runtime_field(o) {
            if t.dpm[o] != smc[o] {
                eprintln!(
                    "excluido {o:#05x}: Rust {:#04x} SMC {:#04x} ({why})",
                    t.dpm[o], smc[o]
                );
            }
        }
    }
    assert!(
        diffs.is_empty(),
        "{} bytes distintos:\n{}",
        diffs.len(),
        diffs.join("\n")
    );

    let arb = dump.table("mcArbDramTimingTable", t.arb.len());
    assert_eq!(&t.arb[..], arb, "MCArbDramTimingTable");

    let fan = dump.table("FanTable", 36);
    let mut ours = t.fan.unwrap().to_smc();
    // TempCurr, SlopeCurr y PwmCurr los escribe el firmware.
    ours[22..28].copy_from_slice(&fan[22..28]);
    assert_eq!(&ours[..], fan, "FanTable");

    let pm = dump.table("PmFuseTable", 84);
    let dw8 = u32::from_be_bytes(pm[32..36].try_into().unwrap());
    assert_eq!(&t.pm_fuses_with(dw8)[..], pm, "PmFuses");

    assert_eq!(
        &t.mean_nsigma[..],
        dump.table("AvfsMeanNSigma", 28),
        "AVFS meanNsigma"
    );
    assert_eq!(
        &t.sclk_offset[..],
        dump.table("AvfsSclkOffsetTable", 16),
        "AVFS SclkOffset"
    );
    assert_eq!((t.sclk_levels, t.mclk_levels), (8, 3));
    assert_eq!(t.sclk_clocks[7], 141_100);
    assert_eq!(t.mclk_clocks[..3], [30_000, 100_000, 200_000]);
    assert!(t.ulv);
    assert_eq!(t.avfs.unwrap().vdroop_override(), 0b0101);
}
