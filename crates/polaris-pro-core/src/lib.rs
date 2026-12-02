// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
#![no_std]

/// Prueba del enlace C↔Rust: no usa asignador, punto flotante ni estado global.
#[no_mangle]
pub extern "C" fn polaris_pro_probe_abi(value: u32) -> u32 {
    value ^ 0x50_52_4f_30
}

/// Autoprueba ejecutable en kernel: corre una secuencia MMIO no trivial contra un
/// mock en memoria de pila (sin `alloc`, sin FP/SIMD, sin estado global) y valida
/// alineación, límites y RMW. Devuelve 0 si todo pasa; distinto de 0 si algo falla.
/// Pensada para llamarse desde `start()` del kext de laboratorio.
#[no_mangle]
pub extern "C" fn polaris_pro_lab_selftest() -> u32 {
    // Banco de 16 registros (64 bytes) en la pila; respaldo de un Mmio ordenado.
    let bank = CellMmio::new();
    let window = RegisterWindow::new(&bank, 64);

    // 1. Escritura y lectura básicas.
    if window.write(0, 0xDEAD_BEEF).is_err() {
        return 1;
    }
    if window.read(0) != Ok(0xDEAD_BEEF) {
        return 2;
    }

    // 2. RMW: limpiar el byte 1 (0xFF00) y fijarlo a 0x12; el resto no cambia.
    // (0xDEADBEEF & !0x0000FF00) | 0x00001200 = 0xDEAD12EF.
    if window.update(0, 0x0000_FF00, 0x0000_1200) != Ok(0xDEAD_12EF) {
        return 3;
    }

    // 3. Alineación: un offset no múltiplo de 4 debe rechazarse.
    if window.read(2) != Err(RegisterError::Unaligned) {
        return 4;
    }

    // 4. Límite: el último registro válido entra; el siguiente se rechaza.
    if window.write(60, 0x0000_0001).is_err() {
        return 5;
    }
    if window.read(64) != Err(RegisterError::OutOfRange) {
        return 6;
    }

    // 5. Barrido de escritura/lectura por todo el banco, verificando cada valor.
    let mut offset: u32 = 0;
    while offset < 64 {
        let value = offset.wrapping_mul(0x0101_0101) ^ 0x50_52_4f_30;
        if window.write(offset, value).is_err() {
            return 7;
        }
        if window.read(offset) != Ok(value) {
            return 8;
        }
        offset += 4;
    }

    0
}

/// `Mmio` de laboratorio respaldado por celdas en memoria, con interior mutable
/// sin `alloc`. No modela el ordenamiento real de MMIO; solo ejercita la lógica.
struct CellMmio {
    cells: [core::cell::Cell<u32>; 16],
}

impl CellMmio {
    const fn new() -> Self {
        Self {
            cells: [const { core::cell::Cell::new(0) }; 16],
        }
    }
}

impl Mmio for CellMmio {
    fn read32(&self, byte_offset: u32) -> u32 {
        self.cells[(byte_offset / 4) as usize].get()
    }
    fn write32(&self, byte_offset: u32, value: u32) {
        self.cells[(byte_offset / 4) as usize].set(value);
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_contract_matches_kext() {
        assert_eq!(polaris_pro_probe_abi(0x1234_5678), 0x4266_1948);
    }

    #[test]
    fn selftest_passes() {
        assert_eq!(polaris_pro_lab_selftest(), 0);
    }
}
