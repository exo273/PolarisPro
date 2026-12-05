// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Lee el firmware real de `target/firmware/amdgpu` (lo baja `tools/get-firmware.sh`).
//! Si no está, el test no hace nada: el firmware no va en el repositorio.

use polaris_firmware::{plan, Firmware};
use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/firmware/amdgpu")
}

#[test]
fn parse_plan_for_known_cards() {
    let d = dir();
    if !d.is_dir() {
        eprintln!("sin firmware en {}: se salta", d.display());
        return;
    }
    // RX 580 P20 (esta tarjeta), RX 480, RX 590 (P30).
    for (dev, rev) in [(0x67df_u16, 0xe7_u8), (0x67df, 0xc7), (0x67df, 0xe1)] {
        for r in plan(dev, rev).unwrap().into_iter().flatten() {
            let (name, data) = r
                .suffixes
                .iter()
                .find_map(|s| {
                    let n = format!("{}_{}", r.chip, s);
                    std::fs::read(d.join(&n)).ok().map(|b| (n, b))
                })
                .unwrap_or_else(|| panic!("falta {} {:?}", r.role, r.suffixes));
            let f = Firmware::parse(r.kind, &data).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            let c = f.common;
            assert_eq!(f.ucode().len(), c.ucode_size_bytes as usize);
            eprintln!(
                "{dev:04x}:{rev:02x} {:5} {name:24} v{}.{} ucode=0x{:08x} {} B crc={:08x} {}",
                r.role,
                c.header_version.0,
                c.header_version.1,
                c.ucode_version,
                c.ucode_size_bytes,
                c.crc32,
                if f.crc_matches() {
                    "crc ok"
                } else {
                    "crc distinta (amdgpu no la usa)"
                }
            );
        }
    }
}
