use polaris_linux::doorbell::{DoorbellError, DoorbellLayout};

#[test]
fn polaris10_indexes_are_dword_offsets_on_bar2() {
    let d = DoorbellLayout::new(2 * 1024 * 1024).unwrap();
    assert_eq!(d.gfx0(), 0x20 * 4);
    assert_eq!(d.sdma0(), 0x1e0 * 4);
    assert_eq!(d.sdma1(), 0x1e1 * 4);
    assert_eq!(d.kiq(), 0);
}

#[test]
fn refuses_bar_without_last_doorbell() {
    assert_eq!(
        DoorbellLayout::new(0x1e1 * 4),
        Err(DoorbellError::BarTooSmall)
    );
}
