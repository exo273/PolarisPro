// SPDX-License-Identifier: GPL-3.0-only
use crate::{iokit::Connection, Device, DeviceInfo, Error, MappedBuffer, Status};
use std::{ffi::c_void, ptr};

// Darwin errno.h; these entry points return negative errno like amdgpu_query_info.
const EIO: i32 = 5;
const EACCES: i32 = 13;
const ENODEV: i32 = 19;
const EINVAL: i32 = 22;
const ENOTSUP: i32 = 45;
const AMDGPU_INFO_ACCEL_WORKING: u32 = 0;
const AMDGPU_INFO_MEMORY: u32 = 0x19;

type Handle = Device<Connection>;

// A software IOService is not a DRM render node. Keep discovery explicit until
// the Mesa winsys has a Darwin path that does not open a Linux device file.
#[no_mangle]
pub extern "C" fn polaris_drm_service_present() -> i32 {
    i32::from(Connection::is_present())
}

// out points to writable storage for one opaque handle.
#[no_mangle]
pub unsafe extern "C" fn polaris_drm_open(out: *mut *mut Handle) -> i32 {
    if out.is_null() {
        return -EINVAL;
    }
    unsafe { out.write(ptr::null_mut()) };
    match Connection::open().and_then(Device::new) {
        Ok(device) => {
            unsafe { out.write(Box::into_raw(Box::new(device))) };
            0
        }
        Err(Error::ServiceMissing) => -ENODEV,
        // IOServiceOpen reports BadArgument for a non-admin on PolarisProUC.
        Err(Error::OpenFailed { code })
            if code as u32 == 0xe00002c2 && unsafe { geteuid() } != 0 =>
        {
            -EACCES
        }
        Err(Error::Incompatible { .. }) => -ENOTSUP,
        Err(_) => -EIO,
    }
}

extern "C" {
    fn geteuid() -> u32;
}

// A non-null handle must come from polaris_drm_open and be released once.
#[no_mangle]
pub unsafe extern "C" fn amdgpu_device_deinitialize(device: *mut Handle) -> i32 {
    if device.is_null() {
        return -EINVAL;
    }
    drop(unsafe { Box::from_raw(device) });
    0
}

fn copy_info<T>(value: &T, size: u32, out: *mut c_void) -> i32 {
    let len = (size as usize).min(size_of::<T>());
    unsafe { ptr::copy_nonoverlapping(ptr::from_ref(value).cast::<u8>(), out.cast::<u8>(), len) };
    0
}

fn query_info(info: DeviceInfo, query: u32, size: u32, out: *mut c_void) -> i32 {
    if size == 0 || out.is_null() {
        return -EINVAL;
    }
    match query {
        AMDGPU_INFO_ACCEL_WORKING => copy_info(&0u32, size, out),
        AMDGPU_INFO_MEMORY => copy_info(&info.drm_memory(), size, out),
        _ => -ENOTSUP,
    }
}

// device is a live handle; out is writable for size bytes and does not alias it.
#[no_mangle]
pub unsafe extern "C" fn amdgpu_query_info(
    device: *mut Handle,
    query: u32,
    size: u32,
    out: *mut c_void,
) -> i32 {
    let Some(device) = (unsafe { device.as_ref() }) else {
        return -EINVAL;
    };
    query_info(device.info(), query, size, out)
}

fn buffer_errno(error: Error) -> i32 {
    match error {
        Error::Status(Status::BadArgument | Status::BadHandle) => -EINVAL,
        Error::Status(Status::NoSpace) => -28, // ENOSPC
        Error::Status(Status::Busy) => -16,    // EBUSY
        _ => -EIO,
    }
}

// C callers serialize operations on a device. On success, the caller owns
// the returned BO until polaris_drm_bo_release succeeds.
#[no_mangle]
pub unsafe extern "C" fn polaris_drm_bo_create(
    device: *mut Handle,
    bytes: u64,
    alignment: u64,
    out: *mut *mut MappedBuffer,
    va: *mut u64,
) -> i32 {
    if out.is_null() || va.is_null() {
        return -EINVAL;
    }
    unsafe {
        out.write(ptr::null_mut());
        va.write(0);
    }
    let Some(device) = (unsafe { device.as_mut() }) else {
        return -EINVAL;
    };
    match device.allocate_mapped(bytes, alignment) {
        Ok(bo) => {
            unsafe {
                va.write(bo.va());
                out.write(Box::into_raw(Box::new(bo)));
            }
            0
        }
        Err(e) => buffer_errno(e),
    }
}

#[no_mangle]
pub unsafe extern "C" fn polaris_drm_bo_release(device: *mut Handle, bo: *mut MappedBuffer) -> i32 {
    let (Some(device), Some(mapped)) = (unsafe { (device.as_mut(), bo.as_ref()) }) else {
        return -EINVAL;
    };
    match device.release_mapped(mapped) {
        Ok(()) => {
            drop(unsafe { Box::from_raw(bo) });
            0
        }
        Err(e) => buffer_errno(e),
    }
}

// Drop only the userspace token after a failed release. The BO remains
// tracked by the connection until close; the caller must not use the token again.
#[no_mangle]
pub unsafe extern "C" fn polaris_drm_bo_drop_handle(bo: *mut MappedBuffer) {
    if !bo.is_null() {
        drop(unsafe { Box::from_raw(bo) });
    }
}

#[no_mangle]
pub unsafe extern "C" fn polaris_drm_bo_cpu_map(
    device: *mut Handle,
    bo: *const MappedBuffer,
    address: *mut u64,
) -> i32 {
    let (Some(device), Some(bo), Some(address)) =
        (unsafe { (device.as_ref(), bo.as_ref(), address.as_mut()) })
    else {
        return -EINVAL;
    };
    *address = 0;
    match device.map_cpu(bo) {
        Ok(mapped) => {
            *address = mapped;
            0
        }
        Err(e) => buffer_errno(e),
    }
}

#[no_mangle]
pub unsafe extern "C" fn polaris_drm_bo_cpu_unmap(
    device: *mut Handle,
    bo: *const MappedBuffer,
    address: u64,
) -> i32 {
    let (Some(device), Some(bo)) = (unsafe { (device.as_ref(), bo.as_ref()) }) else {
        return -EINVAL;
    };
    device
        .unmap_cpu(bo, address)
        .map_or_else(buffer_errno, |()| 0)
}

#[no_mangle]
pub unsafe extern "C" fn polaris_drm_ctx_create(device: *mut Handle, out: *mut u64) -> i32 {
    let (Some(device), Some(out)) = (unsafe { (device.as_mut(), out.as_mut()) }) else {
        return -EINVAL;
    };
    *out = 0;
    match device.create_context() {
        Ok(ctx) => {
            *out = ctx.0;
            0
        }
        Err(e) => buffer_errno(e),
    }
}

#[no_mangle]
pub unsafe extern "C" fn polaris_drm_ctx_destroy(device: *mut Handle, ctx: u64) -> i32 {
    let Some(device) = (unsafe { device.as_mut() }) else {
        return -EINVAL;
    };
    device
        .destroy_context(crate::Context(ctx))
        .map_or_else(buffer_errno, |()| 0)
}

// Synchronous fill, with an opt-in one-word SDMA1 staging path. No IB or PM4 is accepted.
#[no_mangle]
pub unsafe extern "C" fn polaris_drm_bo_fill_probe(
    device: *mut Handle,
    bo: *const MappedBuffer,
    ctx: u64,
    offset: u64,
    bytes: u64,
    value: u32,
) -> i32 {
    let (Some(device), Some(bo)) = (unsafe { (device.as_mut(), bo.as_ref()) }) else {
        return -EINVAL;
    };
    if std::env::var("POLARIS_VK_SDMA1_TEST").as_deref() == Ok("1") {
        let result = (|| {
            let (buffer, active) = device.tracked(bo)?;
            if !active
                || bytes != 4
                || !offset.is_multiple_of(4)
                || offset
                    .checked_add(bytes)
                    .is_none_or(|end| end > buffer.bytes)
            {
                return Err(Error::Status(Status::BadArgument));
            }
            let address = device.map_cpu(bo)?;
            let result = crate::iokit::sdma1_word(value).map(|seen| unsafe {
                // Only copy back a word verified in VRAM; never synthesize the requested value.
                ptr::write_volatile(
                    (address as *mut u8).add(offset as usize).cast::<u32>(),
                    seen,
                );
            });
            result.and(device.unmap_cpu(bo, address))
        })();
        return result.map_or_else(buffer_errno, |()| 0);
    }
    let result = (|| {
        let (buffer, active) = device.tracked(bo)?;
        if !active {
            return Err(Error::Status(Status::NotMapped));
        }
        let end = offset
            .checked_add(bytes)
            .ok_or(Error::Status(Status::BadArgument))?;
        let ctx = crate::Context(ctx);
        {
            let sync = device.create_timeline(0)?;
            let point = crate::Point {
                timeline: sync,
                value: 1,
            };
            let result = (|| {
                let fence =
                    device.submit_fill(ctx, buffer, offset..end, value, None, Some(point))?;
                device.check_fence(fence)?;
                if device.timeline_value(sync)? != 1 {
                    return Err(Error::Protocol);
                }
                Ok(())
            })();
            result.and(device.destroy_timeline(sync))
        }
    })();
    result.map_or_else(buffer_errno, |()| 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_writes_at_most_the_caller_size() {
        let info = DeviceInfo {
            va_start: 4096,
            va_end: 8192,
            gtt_bytes: 8192,
            max_bo_bytes: 4096,
        };
        let mut dest = [0xffu8; 5];
        let out = dest.as_mut_ptr().cast();
        assert_eq!(query_info(info, AMDGPU_INFO_MEMORY, 3, out), 0);
        assert_eq!(dest, [0, 0, 0, 255, 255]);
        assert_eq!(query_info(info, AMDGPU_INFO_ACCEL_WORKING, 5, out), 0);
        assert_eq!(dest, [0, 0, 0, 0, 255]);
        assert_eq!(query_info(info, 0xff, 5, out), -ENOTSUP);
        assert_eq!(dest, [0, 0, 0, 0, 255]);
    }
}
