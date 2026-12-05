// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
use polaris_linux::clear_state;

use clear_state::{build, emit, write_to_vram, CLEAR_STATE_DW, CSB_DW};
use polaris_pm4::gfx;
use polaris_pm4::Stream;

#[test]
fn csb_reproduces_cada_extent_de_linux_v6_12() {
    let source = include_str!("../src/clearstate_vi.h");
    let extents = [
        (0xa000_u32, 212_usize),
        (0xa0d6, 274),
        (0xa1f5, 6),
        (0xa200, 157),
        (0xa2a0, 2),
        (0xa2a3, 1),
        (0xa2a5, 233),
    ];
    assert_eq!(extents.iter().map(|(_, n)| n).sum::<usize>(), 885);
    let raster = (0x1234_5678, 0x8765_4321);
    let b = build(raster.0, raster.1);
    assert_eq!(b.len(), CLEAR_STATE_DW);
    assert_eq!(CSB_DW, 912);
    assert_eq!(CLEAR_STATE_DW, 916);
    assert_eq!(
        &b[..5],
        &[
            gfx::packet3(0x4a, 0),
            0x2000_0000,
            gfx::packet3(0x28, 1),
            0x8000_0000,
            0x8000_0000
        ]
    );
    let mut at = 5;
    for (i, (reg, n)) in extents.iter().enumerate() {
        let name = format!("vi_SECT_CONTEXT_def_{}[]", i + 1);
        let array = source
            .split_once(&name)
            .unwrap()
            .1
            .split_once('{')
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0;
        let values: Vec<u32> = array
            .lines()
            .filter_map(|line| {
                let word = line.split(',').next()?.trim();
                (!word.is_empty()).then(|| {
                    if let Some(hex) = word.strip_prefix("0x") {
                        u32::from_str_radix(hex, 16).unwrap()
                    } else {
                        word.parse().unwrap()
                    }
                })
            })
            .collect();
        assert_eq!(values.len(), *n, "extent {i}");
        assert_eq!(b[at], gfx::packet3(0x69, *n as u32), "cabecera {i}");
        assert_eq!(b[at + 1], reg - 0xa000, "registro {i}");
        assert_eq!(&b[at + 2..at + 2 + n], values, "datos {i}");
        at += n + 2;
    }
    assert_eq!(at, 904);
    assert_eq!(
        &b[at..],
        &[
            gfx::packet3(0x69, 2),
            0xd4,
            raster.0,
            raster.1,
            gfx::packet3(0x4a, 0),
            0x3000_0000,
            gfx::packet3(0x12, 0),
            0,
            gfx::packet3(0x11, 2),
            3,
            0x8000,
            0x8000,
        ]
    );
    assert_eq!(b[5 + 2 + 13], 0x4000_4000); // PA_SC_SCREEN_SCISSOR_BR
    assert_eq!(b[904 + 3], raster.1);
    assert_eq!(b[915], 0x8000);
}

#[test]
fn raster_proviene_exclusivamente_de_argumentos() {
    let a = build(0x1111_2222, 0x3333_4444);
    let b = build(0xaaaa_bbbb, 0xcccc_dddd);
    assert_eq!(
        &a[904..908],
        &[gfx::packet3(0x69, 2), 0xd4, 0x1111_2222, 0x3333_4444]
    );
    assert_eq!(
        &b[904..908],
        &[gfx::packet3(0x69, 2), 0xd4, 0xaaaa_bbbb, 0xcccc_dddd]
    );
    assert_eq!(&a[..904], &b[..904]);
    assert_eq!(&a[908..], &b[908..]);
}

#[test]
fn ring_emite_todo_o_nada_si_no_cabe() {
    let mut short = [0xdead_beef; CLEAR_STATE_DW - 1];
    let mut s = Stream::new(&mut short);
    assert!(emit(&mut s, 1, 2).is_err());
    assert_eq!(s.len(), 0);
    assert!(short.iter().all(|x| *x == 0xdead_beef));
    let mut ring = [gfx::RING_NOP; 1024];
    let mut s = Stream::new(&mut ring);
    emit(&mut s, 1, 2).unwrap();
    assert_eq!(s.len(), 916);
    assert_eq!(s.as_slice(), build(1, 2));
}

#[derive(Default)]
struct MemoryCard {
    regs: std::collections::BTreeMap<u32, u32>,
    memory: std::collections::BTreeMap<u64, u32>,
    index: u32,
    index_hi: u32,
}
impl polaris_atombios::atom::Card for MemoryCard {
    fn reg_read(&mut self, reg: u32) -> u32 {
        *self.regs.get(&reg).unwrap_or(&0)
    }
    fn reg_write(&mut self, reg: u32, value: u32) {
        use polaris_regs::bif_5_0::mm;
        if reg == mm::MM_INDEX {
            self.index = value;
        } else if reg == mm::MM_INDEX_HI {
            self.index_hi = value;
        } else if reg == mm::MM_DATA {
            let addr = (u64::from(self.index_hi) << 31) | u64::from(self.index & 0x7fff_ffff);
            self.memory.insert(addr, value);
        } else {
            self.regs.insert(reg, value);
        }
    }
    fn delay_us(&mut self, _: u32) {}
}

#[test]
fn escribe_el_bloque_en_vram_por_mm_index_y_sin_activar_el_cp() {
    let mut c = MemoryCard::default();
    let offset = 0x8000_4000_u64;
    write_to_vram(&mut c, offset, 0xdead_beef, 0xabcd_1234);
    let expected = build(0xdead_beef, 0xabcd_1234);
    assert_eq!(c.memory.len(), 916);
    for (i, word) in expected.iter().enumerate() {
        assert_eq!(c.memory.get(&(offset + i as u64 * 4)), Some(word));
    }
    assert!(
        c.regs.is_empty(),
        "la publicación/flush HDP corresponde al caller"
    );
}
