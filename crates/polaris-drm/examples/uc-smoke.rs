// SPDX-License-Identifier: GPL-3.0-only
#[cfg(target_os = "macos")]
fn main() -> Result<(), polaris_drm::Error> {
    use polaris_drm::{iokit::Connection, Device, Error, Point, Status};

    let mut dev = Device::new(Connection::open()?)?;
    let ctx = dev.create_context()?;
    let sync = dev.create_timeline(0)?;
    let bo = dev.create_buffer(4096)?;
    let wait = Point {
        timeline: sync,
        value: 1,
    };
    let signal = Point {
        timeline: sync,
        value: 2,
    };
    let read = |dev: &mut Device<Connection>| {
        let mut words = [u32::MAX; 4];
        dev.read_buffer_words(bo, &mut words)?;
        Ok::<_, Error>(words)
    };
    assert_eq!(
        dev.submit_fill(ctx, bo, 4..12, 0xaabbccdd, Some(wait), Some(signal)),
        Err(Error::Status(Status::NotReady))
    );
    assert_eq!(read(&mut dev)?, [0; 4]);
    assert_eq!(dev.timeline_value(sync)?, 0);
    dev.signal(wait)?;
    let fence = dev.submit_fill(ctx, bo, 4..12, 0xaabbccdd, Some(wait), Some(signal))?;
    dev.check_fence(fence)?;
    assert_eq!(read(&mut dev)?, [0, 0xaabbccdd, 0xaabbccdd, 0]);
    assert_eq!(dev.timeline_value(sync)?, 2);
    dev.destroy_timeline(sync)?;
    dev.destroy_context(ctx)?;
    dev.free_buffer(bo)?;
    println!("OK: IOKit ABI 2, dependencia, datos, fence y timeline 2");
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Esta prueba requiere macOS y PolarisProUC");
    std::process::exit(2);
}
