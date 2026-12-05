// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
use polaris_pro_core::{
    Clock, Dma, DmaAllocation, Interrupts, LogLevel, Logger, Mmio, RegisterError, RegisterWindow,
};
use std::cell::{Cell, RefCell};
use std::vec::Vec;

struct FakeMmio {
    words: RefCell<[u32; 4]>,
    writes: RefCell<Vec<(u32, u32)>>,
}
impl Mmio for FakeMmio {
    fn read32(&self, byte_offset: u32) -> u32 {
        self.words.borrow()[(byte_offset / 4) as usize]
    }
    fn write32(&self, byte_offset: u32, value: u32) {
        self.writes.borrow_mut().push((byte_offset, value));
        self.words.borrow_mut()[(byte_offset / 4) as usize] = value;
    }
}

#[test]
fn register_window_reads_and_updates_a_checked_register() {
    let io = FakeMmio {
        words: RefCell::new([0, 0b1010, 0, 0]),
        writes: RefCell::new(Vec::new()),
    };
    let window = RegisterWindow::new(&io, 16);
    assert_eq!(window.read(4), Ok(0b1010));
    assert_eq!(window.update(4, 0b1000, 0b0001), Ok(0b0011));
    assert_eq!(*io.writes.borrow(), vec![(4, 0b0011)]);
}

#[test]
fn invalid_register_offsets_never_reach_mmio() {
    let io = FakeMmio {
        words: RefCell::new([0; 4]),
        writes: RefCell::new(Vec::new()),
    };
    let window = RegisterWindow::new(&io, 16);
    assert_eq!(window.read(2), Err(RegisterError::Unaligned));
    assert_eq!(window.write(16, 1), Err(RegisterError::OutOfRange));
    assert_eq!(window.update(u32::MAX, 0, 1), Err(RegisterError::Unaligned));
    assert!(io.writes.borrow().is_empty());
}

struct FakePlatform {
    ticks: Cell<u64>,
    irq: Cell<bool>,
    logs: RefCell<Vec<(LogLevel, &'static str)>>,
}
impl Clock for FakePlatform {
    fn monotonic_micros(&self) -> u64 {
        self.ticks.get()
    }
}
impl Interrupts for FakePlatform {
    fn enable(&self) {
        self.irq.set(true);
    }
    fn disable(&self) {
        self.irq.set(false);
    }
}
impl Logger for FakePlatform {
    fn log(&self, level: LogLevel, message: &'static str) {
        self.logs.borrow_mut().push((level, message));
    }
}

#[test]
fn platform_clock_irq_and_logger_contracts_are_usable_on_host() {
    let p = FakePlatform {
        ticks: Cell::new(10),
        irq: Cell::new(false),
        logs: RefCell::new(Vec::new()),
    };
    assert_eq!(p.monotonic_micros(), 10);
    p.enable();
    assert!(p.irq.get());
    p.disable();
    assert!(!p.irq.get());
    p.log(LogLevel::Info, "inicio");
    assert_eq!(*p.logs.borrow(), vec![(LogLevel::Info, "inicio")]);
}

struct FakeDma;
impl Dma for FakeDma {
    type Error = ();
    fn allocate(&self, bytes: usize, alignment: usize) -> Result<DmaAllocation, Self::Error> {
        assert_eq!((bytes, alignment), (4096, 4096));
        Ok(DmaAllocation {
            device_address: 0x1000,
            byte_len: bytes,
        })
    }
}

#[test]
fn last_register_is_valid_but_short_windows_reject_it() {
    let io = FakeMmio {
        words: RefCell::new([0; 4]),
        writes: RefCell::new(Vec::new()),
    };
    assert_eq!(RegisterWindow::new(&io, 16).write(12, 7), Ok(()));
    assert_eq!(
        RegisterWindow::new(&io, 15).read(12),
        Err(RegisterError::OutOfRange)
    );
    assert_eq!(
        RegisterWindow::new(&io, 0).read(0),
        Err(RegisterError::OutOfRange)
    );
    assert_eq!(*io.writes.borrow(), vec![(12, 7)]);
}

#[test]
fn c_abi_probe_returns_stable_value_without_platform_state() {
    assert_eq!(polaris_pro_core::polaris_pro_probe_abi(0), 0x50_52_4f_30);
    assert_eq!(
        polaris_pro_core::polaris_pro_probe_abi(0x1234_5678),
        0x4266_1948
    );
}

#[test]
fn dma_contract_reports_device_address_and_length() {
    let a = FakeDma.allocate(4096, 4096).unwrap();
    assert_eq!(a.device_address, 0x1000);
    assert_eq!(a.byte_len, 4096);
}
