use polaris_linux::gart::{GartError, GartLayout, PTE_SYSTEM_RW};

#[test]
fn single_host_page_is_inside_2m_gart_and_iova_not_vram() {
    let g = GartLayout::new(0x8002_0000, 0xf4_0000_0000, 0x4000_0000).unwrap();
    assert_eq!(g.gpu_page, 0xff_0000_0000);
    assert_eq!(g.table_mc, 0xf4_8002_0000);
    assert_eq!(g.pte_index, 0);
    assert_eq!(g.pte_value(), 0x4000_0000 | PTE_SYSTEM_RW);
    assert_eq!(g.table_entry_offset(), 0);
}

#[test]
fn rejects_bad_alignment_and_physical_address_above_40_bits() {
    assert_eq!(
        GartLayout::new(0x8002_0001, 0xf4_0000_0000, 0x4000_0000),
        Err(GartError::Alignment)
    );
    assert_eq!(
        GartLayout::new(0x8002_0000, 0xf4_0000_0000, 0x4000_0001),
        Err(GartError::Alignment)
    );
    assert_eq!(
        GartLayout::new(0x8002_0000, 0xf4_0000_0000, 1 << 40),
        Err(GartError::PhysicalAddress)
    );
}
