// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Lectura de `vfio_iommu_type1_info` y elección de ventana IOVA, sin hardware.
use polaris_linux::vfio::{choose_window, parse_iommu_info, IommuInfo, IovaRange};

/// Arma la respuesta del kernel: cabecera de 24 bytes y la capacidad de rangos.
fn info_bytes(flags: u32, pgsizes: u64, ranges: &[(u64, u64)]) -> Vec<u8> {
    let mut b = Vec::new();
    let cap_offset = if ranges.is_empty() { 0u32 } else { 24 };
    let total = 24
        + if ranges.is_empty() {
            0
        } else {
            16 + 16 * ranges.len()
        };
    b.extend((total as u32).to_le_bytes());
    b.extend(flags.to_le_bytes());
    b.extend(pgsizes.to_le_bytes());
    b.extend(cap_offset.to_le_bytes());
    b.extend(0u32.to_le_bytes());
    if !ranges.is_empty() {
        b.extend(1u16.to_le_bytes()); // VFIO_IOMMU_TYPE1_INFO_CAP_IOVA_RANGE
        b.extend(1u16.to_le_bytes());
        b.extend(0u32.to_le_bytes()); // next
        b.extend((ranges.len() as u32).to_le_bytes());
        b.extend(0u32.to_le_bytes());
        for &(s, e) in ranges {
            b.extend(s.to_le_bytes());
            b.extend(e.to_le_bytes());
        }
    }
    b
}

#[test]
fn parses_page_sizes_and_iova_ranges() {
    let b = info_bytes(
        3,
        0x4020_1000,
        &[(0, 0xfedf_ffff), (0xfef0_0000, 0xffff_ffff_ffff)],
    );
    let info = parse_iommu_info(&b).unwrap();
    assert_eq!(info.page_sizes, 0x4020_1000);
    assert_eq!(
        info.ranges,
        [
            IovaRange {
                start: 0,
                end: 0xfedf_ffff
            },
            IovaRange {
                start: 0xfef0_0000,
                end: 0xffff_ffff_ffff
            }
        ]
    );
}

#[test]
fn missing_capability_means_unrestricted_range() {
    let info = parse_iommu_info(&info_bytes(1, 0x1000, &[])).unwrap();
    assert_eq!(
        info.ranges,
        [IovaRange {
            start: 0,
            end: u64::MAX
        }]
    );
}

#[test]
fn rejects_truncated_or_cyclic_capabilities() {
    let mut b = info_bytes(3, 0x1000, &[(0, 0xffff)]);
    b.truncate(40);
    assert!(parse_iommu_info(&b).is_err());
    let mut b = info_bytes(3, 0x1000, &[(0, 0xffff)]);
    b[28..32].copy_from_slice(&24u32.to_le_bytes()); // next apunta a sí misma
    assert!(parse_iommu_info(&b).is_err());
    assert!(parse_iommu_info(&info_bytes(3, 0, &[])).is_err()); // sin páginas
}

#[test]
fn window_skips_low_memory_and_reserved_holes() {
    let info = IommuInfo {
        page_sizes: 0x4020_1000,
        ranges: vec![
            IovaRange {
                start: 0,
                end: 0xfedf_ffff,
            },
            IovaRange {
                start: 0xfef0_0000,
                end: 0xffff_ffff_ffff,
            },
        ],
    };
    // Por debajo de 4 GiB sólo entra si el tamaño cabe tras 1 GiB.
    let w = choose_window(&info, 0x10_0000).unwrap();
    assert_eq!((w.start, w.page), (0x4000_0000, 0x1000));
    assert_eq!(w.end, 0xfee0_0000);
    // Algo más grande que el hueco bajo salta al segundo rango, recortado a 40 bits.
    let w = choose_window(&info, 0xd000_0000).unwrap();
    assert_eq!((w.start, w.end), (0xfef0_0000, 1 << 40));
}

#[test]
fn window_fails_cleanly_when_nothing_fits() {
    let info = IommuInfo {
        page_sizes: 0x1000,
        ranges: vec![IovaRange {
            start: 0x4000_0000,
            end: 0x4000_0fff,
        }],
    };
    assert!(choose_window(&info, 0x2000).is_none());
    let info = IommuInfo {
        page_sizes: 0x200,
        ranges: vec![IovaRange {
            start: 0,
            end: u64::MAX,
        }],
    };
    assert!(choose_window(&info, 0x1000).is_none()); // páginas menores a 4 KiB
}
