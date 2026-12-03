use polaris_linux::dma_layout::{DmaLayout, LayoutError};

#[test]
fn reserves_page_aligned_nonoverlapping_ranges() {
    let mut layout = DmaLayout::new(0x1000_0000, 0x1001_0000, 4096).unwrap();
    let fw = layout.reserve("firmware", 9000).unwrap();
    let ring = layout.reserve("sdma0-ring", 4096).unwrap();
    let wb = layout.reserve("writeback", 4).unwrap();
    assert_eq!((fw.iova, fw.size), (0x1000_0000, 12288));
    assert_eq!(ring.iova, 0x1000_3000);
    assert_eq!(wb.iova, 0x1000_4000);
    assert_eq!(layout.regions().len(), 3);
}

#[test]
fn rejects_invalid_or_exhausted_ranges_without_mutating_layout() {
    assert!(matches!(
        DmaLayout::new(0, 0x10000, 3000),
        Err(LayoutError::BadPageSize)
    ));
    let mut layout = DmaLayout::new(0x1001, 0x3001, 4096).unwrap();
    assert_eq!(layout.reserve("ring", 4096).unwrap().iova, 0x2000);
    assert_eq!(layout.reserve("wb", 1), Err(LayoutError::NoSpace));
    assert_eq!(layout.reserve("zero", 0), Err(LayoutError::Empty));
    assert_eq!(layout.regions().len(), 1);
}

#[test]
fn detects_duplicate_names_and_integer_overflow() {
    let mut layout = DmaLayout::new(0x1000, 0x8000, 4096).unwrap();
    layout.reserve("ring", 1).unwrap();
    assert_eq!(layout.reserve("ring", 1), Err(LayoutError::Duplicate));
    assert_eq!(layout.reserve("huge", u64::MAX), Err(LayoutError::NoSpace));
    assert_eq!(layout.regions().len(), 1);
}
