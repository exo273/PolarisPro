// SPDX-License-Identifier: GPL-3.0-only
use polaris_pro_core::uapi::{Client, Status};

#[test]
fn context_and_timeline_have_independent_lifetimes() {
    let mut c = Client::new();
    let mut info = [0; 6];
    assert_eq!(c.call(0, &[], &mut info), Status::Ok);
    assert_eq!(&info[..2], &[2, 0]);
    let mut ctx = [0];
    let mut sync = [0];
    assert_eq!(c.call(8, &[], &mut ctx), Status::Ok);
    assert_eq!(c.call(10, &[2], &mut sync), Status::Ok);
    assert_ne!(ctx, sync);
    assert_eq!(c.call(9, &sync, &mut []), Status::BadHandle);
    assert_eq!(c.call(11, &ctx, &mut []), Status::BadHandle);
    let mut point = [0];
    assert_eq!(c.call(12, &sync, &mut point), Status::Ok);
    assert_eq!(point, [2]);
    assert_eq!(c.call(14, &[sync[0], 3], &mut []), Status::NotReady);
    assert_eq!(c.call(13, &[sync[0], 4], &mut []), Status::Ok);
    assert_eq!(c.call(13, &[sync[0], 2], &mut []), Status::BadArgument);
    assert_eq!(c.call(14, &[sync[0], 4], &mut []), Status::Ok);
    assert_eq!(c.call(11, &sync, &mut []), Status::Ok);
    assert_eq!(c.call(12, &sync, &mut point), Status::BadHandle);
    assert_eq!(c.call(9, &ctx, &mut []), Status::Ok);
    let old = ctx;
    assert_eq!(c.call(8, &[], &mut ctx), Status::Ok);
    assert_ne!(old, ctx);
    assert_eq!(c.call(9, &old, &mut []), Status::BadHandle);
}

#[test]
fn submit_fill_signals_only_after_backend_completion() {
    let mut c = Client::new();
    let mut ctx = [0];
    let mut sync = [0];
    let mut bo = [0; 3];
    assert_eq!(c.call(8, &[], &mut ctx), Status::Ok);
    assert_eq!(c.call(10, &[0], &mut sync), Status::Ok);
    assert_eq!(c.call(1, &[4096], &mut bo), Status::Ok);
    let mut submit = [ctx[0], bo[0], 4, 16, 0x1234, sync[0], 1, sync[0], 2];
    let mut fence = [0];
    assert_eq!(c.call(15, &submit, &mut fence), Status::NotReady);
    assert!(c.fill.is_none());
    assert_eq!(c.call(13, &[sync[0], 1], &mut []), Status::Ok);
    submit[3] = u64::MAX;
    assert_eq!(c.call(15, &submit, &mut fence), Status::BadArgument);
    assert!(c.fill.is_none());
    submit[3] = 16;
    assert_eq!(c.call(15, &submit, &mut fence), Status::Ok);
    let fill = c.fill.unwrap();
    assert_eq!(
        (fill.offset, fill.bytes, fill.value, fill.seq),
        (4, 16, 0x1234, fence[0])
    );
    assert_eq!(c.call(9, &ctx, &mut []), Status::Busy);
    assert_eq!(c.call(11, &sync, &mut []), Status::Busy);
    assert_eq!(c.call(2, &bo[..1], &mut []), Status::Busy);
    assert_eq!(c.call(7, &fence, &mut [0]), Status::NotReady);
    assert_eq!(c.call(14, &[sync[0], 2], &mut []), Status::NotReady);
    assert_eq!(c.signal(fence[0] + 1), Status::BadArgument);
    assert_eq!(c.signal(fence[0]), Status::Ok);
    assert_eq!(c.call(7, &fence, &mut [0]), Status::Ok);
    assert_eq!(c.call(14, &[sync[0], 2], &mut []), Status::Ok);
    assert_eq!(c.call(9, &ctx, &mut []), Status::Ok);
    assert_eq!(c.call(11, &sync, &mut []), Status::Ok);
    assert_eq!(c.call(2, &bo[..1], &mut []), Status::Ok);
}
