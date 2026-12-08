use polaris_drm::{Backend, Device, Error, Selector};

struct Info([u64; 6]);
impl Backend for Info {
    fn call(&mut self, selector: Selector, input: &[u64], output: &mut [u64]) -> Result<(), Error> {
        assert_eq!(selector, Selector::Info);
        assert!(input.is_empty());
        output.copy_from_slice(&self.0);
        Ok(())
    }
}

#[test]
fn projects_negotiated_limits_into_software_profile() {
    let d = Device::new(Info([2, 0, 0x1_0000_0000, 16 << 20, 256 << 20, 16 << 20])).unwrap();
    let info = d.info();
    assert_eq!(info.va_end(), 0x1_0100_0000);
    let memory = info.drm_memory();
    assert_eq!(memory.vram.total_heap_size, 0);
    assert_eq!(memory.cpu_accessible_vram.usable_heap_size, 0);
    assert_eq!(memory.gtt.total_heap_size, 256 << 20);
    assert_eq!(memory.gtt.max_allocation, 16 << 20);
}

#[test]
fn rejects_overflowing_va_range() {
    assert!(matches!(
        Device::new(Info([2, 0, u64::MAX - 4095, 4096, 8192, 4096])),
        Err(Error::Protocol)
    ));
}

#[test]
fn rejects_bo_limit_larger_than_gtt() {
    assert!(matches!(
        Device::new(Info([2, 0, 4096, 8192, 8192, 16384])),
        Err(Error::Protocol)
    ));
}
