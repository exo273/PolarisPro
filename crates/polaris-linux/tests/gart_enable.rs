use polaris_atombios::atom::Card;
use polaris_linux::gart::{enable, GartLayout, GART_BYTES, GART_START, PTE_SYSTEM_RW, TABLE_BYTES};
use polaris_regs::gmc_8_1::mm;

#[derive(Default)]
struct TestCard {
    regs: std::collections::BTreeMap<u32, u32>,
    vram: std::collections::BTreeMap<u64, u32>,
    pos: u64,
}
impl Card for TestCard {
    fn reg_read(&mut self, r: u32) -> u32 {
        if r == polaris_regs::bif_5_0::mm::MM_DATA {
            *self.vram.get(&self.pos).unwrap_or(&0)
        } else {
            *self.regs.get(&r).unwrap_or(&0)
        }
    }
    fn reg_write(&mut self, r: u32, v: u32) {
        use polaris_regs::bif_5_0::mm as b;
        self.regs.insert(r, v);
        if r == b::MM_INDEX {
            self.pos = (self.pos & !0x7fff_ffff) | u64::from(v & 0x7fff_ffff);
        } else if r == b::MM_INDEX_HI {
            self.pos = (self.pos & 0x7fff_ffff) | (u64::from(v) << 31);
        } else if r == b::MM_DATA {
            self.vram.insert(self.pos, v);
        }
    }
    fn delay_us(&mut self, _: u32) {}
}
#[test]
fn enable_writes_one_pte_and_protects_unmapped_pages() {
    let mut c = TestCard::default();
    c.regs.insert(mm::MC_VM_FB_LOCATION, 0xf5ff_f400);
    let g = GartLayout::new(0x8002_0000, 0xf4_0000_0000, 0x4000_0000).unwrap();
    enable(&mut c, &g).unwrap();
    assert_eq!(
        c.regs[&mm::VM_CONTEXT0_PAGE_TABLE_START_ADDR],
        (GART_START >> 12) as u32
    );
    assert_eq!(
        c.regs[&mm::VM_CONTEXT0_PAGE_TABLE_END_ADDR],
        ((GART_START + GART_BYTES - 1) >> 12) as u32
    );
    assert_eq!(
        c.regs[&mm::VM_CONTEXT0_PAGE_TABLE_BASE_ADDR],
        (g.table_mc >> 12) as u32
    );
    assert_eq!(
        c.regs[&mm::VM_CONTEXT0_PROTECTION_FAULT_DEFAULT_ADDR],
        ((g.table_mc + TABLE_BYTES) >> 12) as u32
    );
    assert_eq!(c.regs[&mm::VM_INVALIDATE_REQUEST], 1);
    assert_eq!(
        c.vram[&(0x8002_0000 + g.table_entry_offset())],
        g.pte_value() as u32
    );
    assert_eq!(
        c.vram[&(0x8002_0000 + g.table_entry_offset() + 4)],
        (g.pte_value() >> 32) as u32
    );
    assert_eq!(c.vram.len(), (TABLE_BYTES / 4) as usize + 1);
    assert_eq!(c.vram[&(0x8002_0000 + TABLE_BYTES - 4)], 0);
}

#[test]
fn additional_gtt_page_gets_its_own_pte_and_invalidation() {
    let mut c = TestCard::default();
    c.regs.insert(mm::MC_VM_FB_LOCATION, 0xf5ff_f400);
    let g = GartLayout::new(0x8002_0000, 0xf4_0000_0000, 0x4000_0000).unwrap();
    enable(&mut c, &g).unwrap();
    c.regs.insert(mm::VM_INVALIDATE_REQUEST, 0);
    polaris_linux::gart::map_host_page(&mut c, &g, 2, 0x4000_2000).unwrap();
    let at = 0x8002_0000 + 2 * 8;
    assert_eq!(c.vram[&at], 0x4000_2000 | PTE_SYSTEM_RW as u32);
    assert_eq!(c.vram[&(at + 4)], 0);
    assert_eq!(c.regs[&mm::VM_INVALIDATE_REQUEST], 1);
    assert_eq!(
        polaris_linux::gart::map_host_page(&mut c, &g, 2, 0x4000_2001),
        Err(polaris_linux::gart::GartError::Alignment)
    );
}

#[test]
fn disable_turns_off_context0_and_invalidates_before_unmap() {
    let mut c = TestCard::default();
    c.regs.insert(mm::MC_VM_FB_LOCATION, 0xf5ff_f400);
    let g = GartLayout::new(0x8002_0000, 0xf4_0000_0000, 0x4000_0000).unwrap();
    enable(&mut c, &g).unwrap();
    c.regs.insert(mm::VM_INVALIDATE_REQUEST, 0);
    polaris_linux::gart::disable(&mut c);
    assert_eq!(c.regs[&mm::VM_CONTEXT0_CNTL] & 1, 0);
    assert_eq!(c.regs[&mm::VM_INVALIDATE_REQUEST], 1);
}
