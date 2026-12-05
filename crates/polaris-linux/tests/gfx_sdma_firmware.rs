// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! La preparación del firmware no escribe en la GPU.
use polaris_linux::gfx_sdma_firmware::{prepare, PrepareError};
use std::fs;
use std::path::PathBuf;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/firmware/amdgpu")
}

#[test]
fn polaris10_selects_gfx_and_both_sdma_images() {
    let dir = fixture();
    if !dir.join("polaris10_pfp_2.bin").is_file() {
        eprintln!("sin firmware descargado; se salta");
        return;
    }
    let images = prepare(0x67df, 0xe7, &dir).unwrap();
    let roles: Vec<_> = images.iter().map(|i| i.role).collect();
    assert_eq!(
        roles,
        ["pfp", "me", "ce", "rlc", "mec", "mec2", "sdma0", "sdma1"]
    );
    assert_eq!(images[0].file_name, "polaris10_pfp_2.bin");
    assert_eq!(images[6].file_name, "polaris10_sdma.bin");
    assert_eq!(images[7].file_name, "polaris10_sdma1.bin");
    for i in &images {
        assert!(!i.ucode.is_empty(), "{}", i.file_name);
        assert_eq!(i.ucode.len() as u32, i.versioned_size);
    }
}

#[test]
fn missing_firmware_does_not_silently_select_another_chip() {
    let dir = std::env::temp_dir().join(format!("polaris-fw-missing-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let result = prepare(0x67df, 0xe7, &dir);
    fs::remove_dir(&dir).unwrap();
    assert!(matches!(result, Err(PrepareError::Missing("pfp"))));
}

#[test]
fn falls_back_to_original_pfp_when_v2_is_absent() {
    let source = fixture();
    if !source.join("polaris10_pfp.bin").is_file() {
        return;
    }
    let dir = std::env::temp_dir().join(format!("polaris-fw-fallback-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for entry in fs::read_dir(&source).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if name == "polaris10_pfp_2.bin" {
            continue;
        }
        if name.to_string_lossy().starts_with("polaris10_") {
            fs::copy(entry.path(), dir.join(name)).unwrap();
        }
    }
    let images = prepare(0x67df, 0xe7, &dir).unwrap();
    assert_eq!(images[0].file_name, "polaris10_pfp.bin");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unsupported_chip_is_explicit() {
    assert!(matches!(
        prepare(0xffff, 0, &fixture()),
        Err(PrepareError::Unsupported)
    ));
}
