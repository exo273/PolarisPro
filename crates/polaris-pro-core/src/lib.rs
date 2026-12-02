// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
#![no_std]

/// Prueba del enlace C↔Rust: no usa asignador, punto flotante ni estado global.
#[no_mangle]
pub extern "C" fn polaris_pro_probe_abi(value: u32) -> u32 {
    value ^ 0x50_52_4f_30
}

pub trait Mmio {
    /// El adaptador de plataforma garantiza que estas operaciones son volátiles y ordenadas.
    fn read32(&self, byte_offset: u32) -> u32;
    fn write32(&self, byte_offset: u32, value: u32);
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegisterError {
    Unaligned,
    OutOfRange,
}

pub struct RegisterWindow<'a, M: Mmio> {
    mmio: &'a M,
    byte_len: u32,
}

impl<'a, M: Mmio> RegisterWindow<'a, M> {
    pub const fn new(mmio: &'a M, byte_len: u32) -> Self {
        Self { mmio, byte_len }
    }

    fn validate(&self, byte_offset: u32) -> Result<(), RegisterError> {
        if !byte_offset.is_multiple_of(4) {
            return Err(RegisterError::Unaligned);
        }
        if byte_offset
            .checked_add(4)
            .is_none_or(|end| end > self.byte_len)
        {
            return Err(RegisterError::OutOfRange);
        }
        Ok(())
    }

    pub fn read(&self, byte_offset: u32) -> Result<u32, RegisterError> {
        self.validate(byte_offset)?;
        Ok(self.mmio.read32(byte_offset))
    }

    pub fn write(&self, byte_offset: u32, value: u32) -> Result<(), RegisterError> {
        self.validate(byte_offset)?;
        self.mmio.write32(byte_offset, value);
        Ok(())
    }

    /// No es atómico: úsese solo con exclusión externa frente a CPU/IRQ y con registros RMW.
    pub fn update(&self, byte_offset: u32, clear: u32, set: u32) -> Result<u32, RegisterError> {
        let old = self.read(byte_offset)?;
        let value = (old & !clear) | set;
        self.mmio.write32(byte_offset, value);
        Ok(value)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DmaAllocation {
    pub device_address: u64,
    pub byte_len: usize,
}

pub trait Dma {
    type Error;
    fn allocate(&self, bytes: usize, alignment: usize) -> Result<DmaAllocation, Self::Error>;
}

pub trait Interrupts {
    fn enable(&self);
    fn disable(&self);
}

pub trait Clock {
    fn monotonic_micros(&self) -> u64;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
}

pub trait Logger {
    fn log(&self, level: LogLevel, message: &'static str);
}
