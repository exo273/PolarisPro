// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Índices 32-bit de puerta de Polaris10 (`amdgpu_doorbell.h`).

/// BAR de doorbells: sólo una escritura de 32 bits en un offset acotado.
/// El trait permite probar la secuencia sin mapear BAR2 en macOS.
pub trait DoorbellBar {
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn write32(&self, offset: usize, value: u32);
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DoorbellError {
    BarTooSmall,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DoorbellLayout {
    bar_bytes: usize,
}
impl DoorbellLayout {
    pub fn new(bar_bytes: usize) -> Result<Self, DoorbellError> {
        if bar_bytes < (0x1e1 + 1) * 4 {
            return Err(DoorbellError::BarTooSmall);
        }
        Ok(Self { bar_bytes })
    }
    pub const fn gfx0(&self) -> usize {
        0x20 * 4
    }
    pub const fn sdma0(&self) -> usize {
        0x1e0 * 4
    }
    pub const fn sdma1(&self) -> usize {
        0x1e1 * 4
    }
    pub const fn kiq(&self) -> usize {
        0
    }
    pub fn checked(&self, index: usize) -> Result<usize, DoorbellError> {
        let offset = index.checked_mul(4).ok_or(DoorbellError::BarTooSmall)?;
        if offset + 4 > self.bar_bytes {
            return Err(DoorbellError::BarTooSmall);
        }
        Ok(offset)
    }
}

/// `vi_enable_doorbell_aperture`: abre o cierra la apertura de doorbells del BIF.
/// Devuelve el valor anterior para restaurarlo.
pub fn enable_aperture(c: &mut dyn polaris_atombios::atom::Card, on: bool) -> u32 {
    use polaris_regs::bif_5_0::{fields::BIF_DOORBELL_APER_EN as f, mm};
    let old = c.reg_read(mm::BIF_DOORBELL_APER_EN);
    c.reg_write(
        mm::BIF_DOORBELL_APER_EN,
        f::BIF_DOORBELL_APER_EN.set(old, u32::from(on)),
    );
    old
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_gpu::FakeGpu;
    use polaris_regs::bif_5_0::mm;

    #[test]
    fn aperture_toggles_only_its_bit_and_returns_old_value() {
        let mut g = FakeGpu::new();
        g.regs.insert(mm::BIF_DOORBELL_APER_EN, 0x8000_0000);
        assert_eq!(enable_aperture(&mut g, true), 0x8000_0000);
        assert_eq!(g.reg(mm::BIF_DOORBELL_APER_EN), 0x8000_0001);
        enable_aperture(&mut g, false);
        assert_eq!(g.reg(mm::BIF_DOORBELL_APER_EN), 0x8000_0000);
    }
}
