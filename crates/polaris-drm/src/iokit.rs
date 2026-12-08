// SPDX-License-Identifier: GPL-3.0-only
use crate::{Backend, Buffer, Device, Error, Selector, Status};
use std::ffi::{c_char, c_void};
use std::ptr;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFStringCreateWithCString(
        alloc: *const c_void,
        text: *const c_char,
        encoding: u32,
    ) -> *mut c_void;
    fn CFNumberCreate(alloc: *const c_void, kind: isize, value: *const c_void) -> *mut c_void;
    fn CFNumberGetValue(number: *const c_void, kind: isize, value: *mut c_void) -> bool;
    fn CFGetTypeID(value: *const c_void) -> usize;
    fn CFNumberGetTypeID() -> usize;
    fn CFEqual(a: *const c_void, b: *const c_void) -> bool;
    fn CFRelease(value: *const c_void);
}

struct Cf(*mut c_void);
impl Drop for Cf {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CFRelease(self.0) }
        }
    }
}
struct Io(u32);
impl Drop for Io {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                IOObjectRelease(self.0);
            }
        }
    }
}

pub(crate) fn sdma1_word(value: u32) -> Result<u32, Error> {
    // kCFNumberSInt64Type, kCFStringEncodingUTF8.
    const S64: isize = 4;
    let string = |s: &std::ffi::CStr| {
        Cf(unsafe { CFStringCreateWithCString(ptr::null(), s.as_ptr(), 0x08000100) })
    };
    let key = string(c"IOMatchCategory");
    let category = string(c"AMDRadeonX4000HWServices");
    let request = string(c"RunSDMA1Word");
    let reply = string(c"SDMA1VerifiedWord");
    let wide = i64::from(value);
    let number = Cf(unsafe { CFNumberCreate(ptr::null(), S64, (&wide as *const i64).cast()) });
    if [&key, &category, &request, &reply, &number]
        .iter()
        .any(|v| v.0.is_null())
    {
        return Err(Error::Protocol);
    }
    let matching = unsafe { IOServiceMatching(c"PolarisProOwn".as_ptr()) };
    if matching.is_null() {
        return Err(Error::ServiceMissing);
    }
    let mut iterator = Io(0);
    check(unsafe { IOServiceGetMatchingServices(0, matching, &mut iterator.0) })?;
    let mut found = None;
    loop {
        let service = Io(unsafe { IOIteratorNext(iterator.0) });
        if service.0 == 0 {
            break;
        }
        let actual =
            Cf(unsafe { IORegistryEntryCreateCFProperty(service.0, key.0, ptr::null(), 0) });
        if !actual.0.is_null() && unsafe { CFEqual(actual.0, category.0) } {
            if found.is_some() {
                return Err(Error::Protocol);
            }
            found = Some(service);
        }
    }
    let service = found.ok_or(Error::ServiceMissing)?;
    check(unsafe { IORegistryEntrySetCFProperty(service.0, request.0, number.0) })?;
    let actual = Cf(unsafe { IORegistryEntryCreateCFProperty(service.0, reply.0, ptr::null(), 0) });
    let mut seen = 0i64;
    if actual.0.is_null()
        || !unsafe {
            CFGetTypeID(actual.0) == CFNumberGetTypeID()
                && CFNumberGetValue(actual.0, S64, (&mut seen as *mut i64).cast())
        }
    {
        return Err(Error::Protocol);
    }
    // IOKit can sign-extend a 32-bit OSNumber during serialization.
    let seen = seen as u32;
    if seen != value {
        return Err(Error::Protocol);
    }
    Ok(seen)
}

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOServiceMatching(name: *const c_char) -> *mut c_void;
    fn IOServiceGetMatchingServices(port: u32, matching: *mut c_void, iterator: *mut u32) -> i32;
    fn IOIteratorNext(iterator: u32) -> u32;
    fn IORegistryEntryCreateCFProperty(
        entry: u32,
        key: *const c_void,
        alloc: *const c_void,
        options: u32,
    ) -> *mut c_void;
    fn IORegistryEntrySetCFProperty(entry: u32, key: *const c_void, value: *const c_void) -> i32;
    fn IOServiceGetMatchingService(port: u32, matching: *mut c_void) -> u32;
    fn IOObjectRelease(object: u32) -> i32;
    fn IOServiceOpen(service: u32, task: u32, kind: u32, connection: *mut u32) -> i32;
    fn IOServiceClose(connection: u32) -> i32;
    fn IOConnectCallScalarMethod(
        c: u32,
        selector: u32,
        input: *const u64,
        count: u32,
        output: *mut u64,
        output_count: *mut u32,
    ) -> i32;
    fn IOConnectMapMemory64(
        c: u32,
        kind: u32,
        task: u32,
        address: *mut u64,
        size: *mut u64,
        options: u32,
    ) -> i32;
    fn IOConnectUnmapMemory64(c: u32, kind: u32, task: u32, address: u64) -> i32;
}
extern "C" {
    static mach_task_self_: u32;
}

pub struct Connection(u32);

fn matching_service() -> u32 {
    // IOKit consumes the dictionary on lookup.
    unsafe {
        let matching = IOServiceMatching(c"PolarisProUC".as_ptr());
        if matching.is_null() {
            0
        } else {
            IOServiceGetMatchingService(0, matching)
        }
    }
}

impl Connection {
    pub(crate) fn is_present() -> bool {
        let service = matching_service();
        if service == 0 {
            return false;
        }
        unsafe { IOObjectRelease(service) };
        true
    }

    pub fn open() -> Result<Self, Error> {
        // Release the service after opening the connection.
        unsafe {
            let service = matching_service();
            if service == 0 {
                return Err(Error::ServiceMissing);
            }
            let mut connection = 0;
            let kr = IOServiceOpen(service, mach_task_self_, 0, &mut connection);
            IOObjectRelease(service);
            if kr != 0 {
                return Err(Error::OpenFailed { code: kr });
            }
            if connection == 0 {
                return Err(Error::Protocol);
            }
            Ok(Self(connection))
        }
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        unsafe { IOServiceClose(self.0) };
    }
}

fn check(kr: i32) -> Result<(), Error> {
    Err(Error::Status(match kr as u32 {
        0 => return Ok(()),
        0xe00002c2 => Status::BadArgument,
        0xe00002c7 => Status::Unsupported,
        0xe00002d5 => Status::Busy,
        0xe00002d8 => Status::NotReady,
        0xe00002db => Status::NoSpace,
        0xe00002f0 => Status::BadHandle,
        _ => return Err(Error::Iokit(kr)),
    }))
}

impl Backend for Connection {
    fn call(&mut self, selector: Selector, input: &[u64], output: &mut [u64]) -> Result<(), Error> {
        if selector.arity() != (input.len(), output.len()) {
            return Err(Error::Status(Status::BadArgument));
        }
        let mut count = output.len() as u32;
        let (out, out_count) = if output.is_empty() {
            (ptr::null_mut(), ptr::null_mut())
        } else {
            (output.as_mut_ptr(), &mut count as *mut u32)
        };
        let data = if input.is_empty() {
            ptr::null()
        } else {
            input.as_ptr()
        };
        // The arrays and count remain valid for this synchronous call.
        check(unsafe {
            IOConnectCallScalarMethod(
                self.0,
                selector as u32,
                data,
                input.len() as u32,
                out,
                out_count,
            )
        })?;
        if count as usize != output.len() {
            return Err(Error::Protocol);
        }
        Ok(())
    }
}

impl Device<Connection> {
    pub(crate) fn map_cpu(&self, mapped: &crate::MappedBuffer) -> Result<u64, Error> {
        let (bo, active) = self.tracked(mapped)?;
        if !active {
            return Err(Error::Status(Status::NotMapped));
        }
        let kind = u32::try_from(bo.handle).map_err(|_| Error::Protocol)?;
        let (mut address, mut size) = (0, 0);
        let task = unsafe { mach_task_self_ };
        check(unsafe {
            IOConnectMapMemory64(self.backend.0, kind, task, &mut address, &mut size, 1)
        })?;
        if address == 0
            || address % 4 != 0
            || size < bo.bytes
            || address.checked_add(size).is_none()
        {
            let _ = self.unmap_cpu(mapped, address);
            return Err(Error::Protocol);
        }
        Ok(address)
    }

    pub(crate) fn unmap_cpu(
        &self,
        mapped: &crate::MappedBuffer,
        address: u64,
    ) -> Result<(), Error> {
        let (bo, _) = self.tracked(mapped)?;
        let kind = u32::try_from(bo.handle).map_err(|_| Error::Protocol)?;
        check(unsafe { IOConnectUnmapMemory64(self.backend.0, kind, mach_task_self_, address) })
    }

    pub fn read_buffer_words(&mut self, buffer: Buffer, words: &mut [u32]) -> Result<(), Error> {
        let kind = u32::try_from(buffer.handle).map_err(|_| Error::Protocol)?;
        let (mut address, mut size) = (0, 0);
        let task = unsafe { mach_task_self_ };
        check(unsafe {
            IOConnectMapMemory64(self.backend.0, kind, task, &mut address, &mut size, 1)
        })?;
        let valid = address != 0
            && address % 4 == 0
            && (words.len() as u64) <= size / 4
            && address.checked_add(words.len() as u64 * 4).is_some();
        if valid {
            // Do not create a Rust reference into kernel-shared memory.
            for (i, word) in words.iter_mut().enumerate() {
                *word = unsafe { ptr::read_volatile((address as *const u32).add(i)) };
            }
        }
        check(unsafe { IOConnectUnmapMemory64(self.backend.0, kind, task, address) })?;
        if !valid {
            return Err(Error::Protocol);
        }
        Ok(())
    }
}
