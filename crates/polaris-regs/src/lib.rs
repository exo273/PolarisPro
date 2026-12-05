// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Registros de Polaris10/20, generados por `regs-gen` desde `asic_reg` de Linux.
//!
//! Cada bloque IP es un módulo con tres partes, con los nombres de Linux sin su
//! prefijo: `mm` (offsets MMIO en dwords), `ix` (índices indirectos) y
//! `fields::<REGISTRO>::<CAMPO>`. Los archivos de bloque llevan el aviso MIT de AMD.
//!
//! Regenerar: `cargo run -p regs-gen -- <raiz-linux> crates/polaris-regs/src`.
#![no_std]

/// Un campo de bits dentro de un registro de 32 bits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Field {
    pub mask: u32,
    pub shift: u32,
}

impl Field {
    pub const fn new(mask: u32, shift: u32) -> Self {
        Self { mask, shift }
    }

    /// Extrae el valor del campo de un registro leído.
    pub const fn get(self, reg: u32) -> u32 {
        (reg & self.mask) >> self.shift
    }

    /// Devuelve `reg` con el campo reemplazado por `value` (se recorta a la máscara).
    pub const fn set(self, reg: u32, value: u32) -> u32 {
        (reg & !self.mask) | ((value << self.shift) & self.mask)
    }
}

/// Offset MMIO en bytes de un registro `mm*` (Linux usa dwords).
pub const fn byte_offset(dword: u32) -> u32 {
    dword * 4
}

// Bloques generados por regs-gen.
#[rustfmt::skip]
pub mod gfx_8_0;
#[rustfmt::skip]
pub mod gmc_8_1;
#[rustfmt::skip]
pub mod smu_7_1_3;
#[rustfmt::skip]
pub mod dce_11_2;
#[rustfmt::skip]
pub mod oss_3_0;
#[rustfmt::skip]
pub mod bif_5_0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_get_set() {
        let f = Field::new(0x0000_ff00, 8);
        assert_eq!(f.get(0x1234_5678), 0x56);
        assert_eq!(f.set(0x1234_5678, 0xab), 0x1234_ab78);
        assert_eq!(f.set(0, 0x1ff), 0x0000_ff00, "se recorta a la máscara");
    }
}
