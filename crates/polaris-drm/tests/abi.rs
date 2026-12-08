use polaris_drm::{Backend, Device, Error, Point};
use polaris_pro_core::uapi::{Client, Selector, Status};

#[derive(Default)]
struct Software(Client);
impl Backend for Software {
    fn call(&mut self, selector: Selector, input: &[u64], output: &mut [u64]) -> Result<(), Error> {
        let status = self.0.call(selector as u32, input, output);
        if status != Status::Ok {
            return Err(Error::Status(status));
        }
        if selector == Selector::SubmitFill {
            assert_eq!(self.0.signal(output[0]), Status::Ok);
        }
        Ok(())
    }
}

#[test]
fn timeline_submission_round_trip() {
    let mut device = Device::new(Software::default()).unwrap();
    let ctx = device.create_context().unwrap();
    let sync = device.create_timeline(0).unwrap();
    let bo = device.create_buffer(4096).unwrap();
    let wait = Point {
        timeline: sync,
        value: 1,
    };
    let signal = Point {
        timeline: sync,
        value: 2,
    };
    assert_eq!(
        device.submit_fill(ctx, bo, 4..12, 42, Some(wait), Some(signal)),
        Err(Error::Status(Status::NotReady))
    );
    assert_eq!(device.timeline_value(sync).unwrap(), 0);
    device.signal(wait).unwrap();
    let fence = device
        .submit_fill(ctx, bo, 4..12, 42, Some(wait), Some(signal))
        .unwrap();
    device.check_fence(fence).unwrap();
    assert_eq!(device.timeline_value(sync).unwrap(), 2);
    device.destroy_timeline(sync).unwrap();
    assert_eq!(
        device.timeline_value(sync),
        Err(Error::Status(Status::BadHandle))
    );
    device.destroy_context(ctx).unwrap();
    device.free_buffer(bo).unwrap();
}

#[test]
fn rejects_incompatible_backend() {
    struct Other;
    impl Backend for Other {
        fn call(&mut self, selector: Selector, _: &[u64], output: &mut [u64]) -> Result<(), Error> {
            assert_eq!(selector, Selector::Info);
            output[..2].copy_from_slice(&[2, 1]);
            Ok(())
        }
    }
    assert!(matches!(
        Device::new(Other),
        Err(Error::Incompatible { abi: 2, backend: 1 })
    ));
}
