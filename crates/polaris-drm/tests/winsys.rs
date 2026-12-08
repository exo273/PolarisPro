use polaris_drm::{Backend, Device, Error, Selector, Status};
use polaris_pro_core::uapi::Client;

#[derive(Default)]
struct Kernel(Client);
impl Backend for Kernel {
    fn call(&mut self, s: Selector, input: &[u64], output: &mut [u64]) -> Result<(), Error> {
        match self.0.call(s as u32, input, output) {
            Status::Ok => Ok(()),
            e => Err(Error::Status(e)),
        }
    }
}

#[test]
fn maps_aligned_buffers_and_reuses_unmapped_va() {
    let mut dev = Device::new(Kernel::default()).unwrap();
    let first = dev.allocate_mapped(4096, 1 << 20).unwrap();
    let second = dev.allocate_mapped(4096, 1 << 20).unwrap();
    assert_eq!(first.va(), dev.info().va_start);
    assert_eq!(second.va(), first.va() + (1 << 20));
    assert_eq!(first.bytes(), 65536);
    let va = first.va();
    assert_eq!(dev.query_mapped(&first).unwrap()[1] & 0x60, 0x60);
    let mut other = Device::new(Kernel::default()).unwrap();
    assert_eq!(
        other.release_mapped(&first),
        Err(Error::Status(Status::BadHandle))
    );
    dev.release_mapped(&first).unwrap();
    assert_eq!(
        dev.query_mapped(&first),
        Err(Error::Status(Status::BadHandle))
    );
    let third = dev.allocate_mapped(4096, 65536).unwrap();
    assert_eq!(third.va(), va);
    dev.release_mapped(&second).unwrap();
    dev.release_mapped(&third).unwrap();
}

#[test]
fn refuses_out_of_window_without_leaking_capacity() {
    let mut dev = Device::new(Kernel::default()).unwrap();
    let full = dev.allocate_mapped(16 << 20, 4096).unwrap();
    for _ in 0..40 {
        assert!(matches!(
            dev.allocate_mapped(4096, 4096),
            Err(Error::Status(Status::NoSpace))
        ));
    }
    dev.release_mapped(&full).unwrap();
    let next = dev.allocate_mapped(16 << 20, 4096).unwrap();
    dev.release_mapped(&next).unwrap();
}
