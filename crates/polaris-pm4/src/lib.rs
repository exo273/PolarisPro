// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Paquetes de comandos para las colas de Polaris (fase 3.6).
//!
//! - [`gfx`]: PM4 tipo 3 del CP de GFX8 (`vid.h`), como los emite `gfx_v8_0.c`.
//! - [`sdma`]: paquetes del SDMA v3 (`tonga_sdma_pkt_open.h`), como los emite `sdma_v3_0.c`.
//!
//! Solo arma dwords en un búfer; no toca hardware. Cada función escribe exactamente lo
//! mismo que la función de amdgpu que cita, para poder comparar anillos byte a byte.
#![no_std]

pub mod gfx;
pub mod sdma;

/// No queda sitio en el búfer. No se escribe nada del paquete que no cabe.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Full;

/// Búfer de dwords donde se arman los paquetes (un trozo del anillo o de un IB).
pub struct Stream<'a> {
    buf: &'a mut [u32],
    len: usize,
}

impl<'a> Stream<'a> {
    pub fn new(buf: &'a mut [u32]) -> Self {
        Self { buf, len: 0 }
    }

    /// Dwords escritos.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Dwords que caben en total.
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn as_slice(&self) -> &[u32] {
        &self.buf[..self.len]
    }

    /// Escribe un paquete entero o nada.
    pub fn emit(&mut self, dw: &[u32]) -> Result<(), Full> {
        let end = self.len + dw.len();
        let dst = self.buf.get_mut(self.len..end).ok_or(Full)?;
        dst.copy_from_slice(dw);
        self.len = end;
        Ok(())
    }
}

pub(crate) const fn lo(v: u64) -> u32 {
    v as u32
}

pub(crate) const fn hi(v: u64) -> u32 {
    (v >> 32) as u32
}
