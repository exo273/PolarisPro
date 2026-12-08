// SPDX-License-Identifier: GPL-3.0-only
use std::ops::Range;

pub use polaris_pro_core::uapi::{Selector, Status};
use polaris_pro_core::uapi::{ABI_VERSION, BACKEND_SOFTWARE};

#[cfg(target_os = "macos")]
mod drm_ffi;
#[cfg(target_os = "macos")]
pub mod iokit;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Status(Status),
    Iokit(i32),
    ServiceMissing,
    OpenFailed { code: i32 },
    Protocol,
    Incompatible { abi: u64, backend: u64 },
}

pub trait Backend {
    fn call(&mut self, selector: Selector, input: &[u64], output: &mut [u64]) -> Result<(), Error>;
}

#[derive(Clone, Copy, Debug)]
pub struct Buffer {
    handle: u64,
    pub bytes: u64,
}
#[derive(Clone, Copy, Debug)]
pub struct Context(u64);
#[derive(Clone, Copy, Debug)]
pub struct Timeline(u64);
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub timeline: Timeline,
    pub value: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct DeviceInfo {
    pub va_start: u64,
    va_end: u64,
    pub gtt_bytes: u64,
    pub max_bo_bytes: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct DrmHeap {
    pub total_heap_size: u64,
    pub usable_heap_size: u64,
    pub heap_usage: u64,
    pub max_allocation: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct DrmMemory {
    pub vram: DrmHeap,
    pub cpu_accessible_vram: DrmHeap,
    pub gtt: DrmHeap,
}

impl DeviceInfo {
    pub fn va_end(self) -> u64 {
        self.va_end
    }

    pub fn drm_memory(self) -> DrmMemory {
        DrmMemory {
            gtt: DrmHeap {
                total_heap_size: self.gtt_bytes,
                usable_heap_size: self.gtt_bytes,
                max_allocation: self.max_bo_bytes,
                // ABI 2 reports limits, not current heap usage.
                ..DrmHeap::default()
            },
            ..DrmMemory::default()
        }
    }
}

pub struct Device<B> {
    backend: B,
    info: DeviceInfo,
}

impl<B: Backend> Device<B> {
    pub fn new(mut backend: B) -> Result<Self, Error> {
        let mut info = [0; 6];
        backend.call(Selector::Info, &[], &mut info)?;
        let [abi, kind, va_start, va_bytes, gtt_bytes, max_bo_bytes] = info;
        if abi != u64::from(ABI_VERSION) || kind != BACKEND_SOFTWARE {
            return Err(Error::Incompatible { abi, backend: kind });
        }
        let va_end = va_start.checked_add(va_bytes).ok_or(Error::Protocol)?;
        if va_bytes == 0 || max_bo_bytes == 0 || max_bo_bytes > gtt_bytes {
            return Err(Error::Protocol);
        }
        Ok(Self {
            backend,
            info: DeviceInfo {
                va_start,
                va_end,
                gtt_bytes,
                max_bo_bytes,
            },
        })
    }

    pub fn info(&self) -> DeviceInfo {
        self.info
    }

    fn read(&mut self, selector: Selector, input: &[u64]) -> Result<u64, Error> {
        let mut out = [0];
        self.backend.call(selector, input, &mut out)?;
        Ok(out[0])
    }

    pub fn create_buffer(&mut self, bytes: u64) -> Result<Buffer, Error> {
        let mut out = [0; 3];
        self.backend.call(Selector::BoCreate, &[bytes], &mut out)?;
        Ok(Buffer {
            handle: out[0],
            bytes: out[2],
        })
    }

    pub fn free_buffer(&mut self, bo: Buffer) -> Result<(), Error> {
        self.backend.call(Selector::BoFree, &[bo.handle], &mut [])
    }

    pub fn create_context(&mut self) -> Result<Context, Error> {
        self.read(Selector::CtxCreate, &[]).map(Context)
    }

    pub fn destroy_context(&mut self, ctx: Context) -> Result<(), Error> {
        self.backend.call(Selector::CtxDestroy, &[ctx.0], &mut [])
    }

    pub fn create_timeline(&mut self, initial: u64) -> Result<Timeline, Error> {
        self.read(Selector::SyncCreate, &[initial]).map(Timeline)
    }

    pub fn destroy_timeline(&mut self, sync: Timeline) -> Result<(), Error> {
        self.backend.call(Selector::SyncDestroy, &[sync.0], &mut [])
    }

    pub fn timeline_value(&mut self, sync: Timeline) -> Result<u64, Error> {
        self.read(Selector::SyncQuery, &[sync.0])
    }

    pub fn signal(&mut self, point: Point) -> Result<(), Error> {
        self.backend.call(
            Selector::SyncSignal,
            &[point.timeline.0, point.value],
            &mut [],
        )
    }

    pub fn submit_fill(
        &mut self,
        ctx: Context,
        bo: Buffer,
        range: Range<u64>,
        value: u32,
        wait: Option<Point>,
        signal: Option<Point>,
    ) -> Result<u64, Error> {
        let bytes = range
            .end
            .checked_sub(range.start)
            .ok_or(Error::Status(Status::BadArgument))?;
        let (wait, wait_point) = wait.map_or((0, 0), |p| (p.timeline.0, p.value));
        let (signal, signal_point) = signal.map_or((0, 0), |p| (p.timeline.0, p.value));
        self.read(
            Selector::SubmitFill,
            &[
                ctx.0,
                bo.handle,
                range.start,
                bytes,
                value.into(),
                wait,
                wait_point,
                signal,
                signal_point,
            ],
        )
    }

    pub fn check_fence(&mut self, fence: u64) -> Result<(), Error> {
        self.read(Selector::FenceWait, &[fence]).map(|_| ())
    }
}
