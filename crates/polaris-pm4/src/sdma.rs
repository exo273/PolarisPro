// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Paquetes del SDMA v3 (`tonga_sdma_pkt_open.h`, `sdma_v3_0.c`).

use crate::{hi, lo, Full, Stream};

pub const OP_NOP: u32 = 0;
pub const OP_COPY: u32 = 1;
pub const OP_WRITE: u32 = 2;
pub const OP_INDIRECT: u32 = 4;
pub const OP_FENCE: u32 = 5;
pub const OP_TRAP: u32 = 6;
pub const OP_POLL_REGMEM: u32 = 8;
pub const OP_CONST_FILL: u32 = 11;
pub const OP_SRBM_WRITE: u32 = 14;
pub const SUBOP_COPY_LINEAR: u32 = 0;
pub const SUBOP_WRITE_LINEAR: u32 = 0;

pub const fn header(op: u32, sub_op: u32) -> u32 {
    (op & 0xff) | ((sub_op & 0xff) << 8)
}

/// Relleno del anillo (`.nop` en `sdma_v3_0.c`).
pub const RING_NOP: u32 = header(OP_NOP, 0);

/// Escribe `data` en memoria lineal (`sdma_v3_0_ring_test_ring` con un solo dword).
/// En SDMA v3 `COUNT` es el número de dwords (como en `sdma_v3_0_vm_write_pte`); en
/// SDMA v4 pasa a ser n-1.
pub fn write_linear(s: &mut Stream, addr: u64, data: &[u32]) -> Result<(), Full> {
    debug_assert!(addr & 3 == 0 && !data.is_empty() && data.len() <= 0x3f_ffff);
    let head = [
        header(OP_WRITE, SUBOP_WRITE_LINEAR),
        lo(addr),
        hi(addr),
        data.len() as u32 & 0x3f_ffff,
    ];
    // Todo o nada: comprobar sitio antes de escribir la cabecera.
    if s.len() + head.len() + data.len() > s.capacity() {
        return Err(Full);
    }
    s.emit(&head)?;
    s.emit(data)
}

/// Fence (`sdma_v3_0_ring_emit_fence`): un NOP de workaround, FENCE con los
/// 32 bits bajos, opcionalmente otro NOP/FENCE para los altos en `addr + 4`, y
/// TRAP. El NOP evita el cuelgue aleatorio de FENCE/POLL_REGMEM en SDMA 3.x
/// (Polaris incluido) descrito en el commit `c343a27ed908` de Linux.
pub fn fence(s: &mut Stream, addr: u64, seq: u64, write64: bool) -> Result<(), Full> {
    let mut p = [0u32; 14];
    let mut n = 0;
    let mut put = |v: &[u32]| {
        p[n..n + v.len()].copy_from_slice(v);
        n += v.len();
    };
    put(&[RING_NOP]);
    put(&[header(OP_FENCE, 0), lo(addr), hi(addr), lo(seq)]);
    if write64 {
        let a = addr + 4;
        put(&[RING_NOP]);
        put(&[header(OP_FENCE, 0), lo(a), hi(a), hi(seq)]);
    }
    put(&[header(OP_TRAP, 0), 0]); // INT_CONTEXT 0
    s.emit(&p[..n])
}

/// Máximo de bytes por COPY_LINEAR (`copy_max_bytes`: 0x3fffe0 por un límite del hardware).
pub const COPY_MAX_BYTES: u32 = 0x3f_ffe0;

/// Copia lineal (`sdma_v3_0_emit_copy_buffer`). `bytes` <= [`COPY_MAX_BYTES`].
pub fn copy_linear(s: &mut Stream, src: u64, dst: u64, bytes: u32) -> Result<(), Full> {
    debug_assert!(bytes > 0 && bytes <= COPY_MAX_BYTES);
    s.emit(&[
        header(OP_COPY, SUBOP_COPY_LINEAR),
        bytes,
        0,
        lo(src),
        hi(src),
        lo(dst),
        hi(dst),
    ])
}

/// `sdma_v3_0_ring_emit_ib`: paquete INDIRECT en el anillo de VMID0 que
/// ejecuta un IB con direcciones virtuales del VMID pedido. `ib_va` es la VA
/// del IB en ese VMID (respaldada por VRAM o memoria de sistema) y debe ir
/// alineada a 32 bytes. Sin NOP de alineación: el llamador alinea el WPTR del
/// anillo a 8 dwords como hace amdgpu.
pub fn indirect(s: &mut Stream, vmid: u32, ib_va: u64, len_dw: u32) -> Result<(), Full> {
    debug_assert!((1..16).contains(&vmid) && ib_va & 31 == 0 && len_dw > 0 && len_dw < (1 << 20));
    s.emit(&[
        header(OP_INDIRECT, 0) | (vmid << 16),
        lo(ib_va),
        hi(ib_va),
        len_dw,
        0,
        0,
    ])
}

/// Máximo de bytes por CONSTANT_FILL en SDMA v3 (`fill_max_bytes`, 22 bits alineados a 4).
pub const FILL_MAX_BYTES: u32 = 0x3f_fffc;

/// Rellena `bytes` con `value` (`ac_emit_sdma_constant_fill` de Mesa para SDMA < 4.0:
/// FILLSIZE 2 = dwords, la cuenta va en bytes y sin restar 1). `bytes` <= [`FILL_MAX_BYTES`].
pub fn constant_fill(s: &mut Stream, dst: u64, value: u32, bytes: u32) -> Result<(), Full> {
    debug_assert!(dst & 3 == 0 && bytes > 0 && bytes & 3 == 0 && bytes <= FILL_MAX_BYTES);
    s.emit(&[
        header(OP_CONST_FILL, 0) | (2 << 30),
        lo(dst),
        hi(dst),
        value,
        bytes,
    ])
}

/// Escribe un registro (`sdma_v3_0_ring_emit_wreg`), con los cuatro bytes habilitados.
pub fn srbm_write(s: &mut Stream, reg: u32, value: u32) -> Result<(), Full> {
    s.emit(&[header(OP_SRBM_WRITE, 0) | (0xf << 28), reg, value])
}

/// Reintentos de `POLL_REGMEM` que usa amdgpu en todos los sondeos (12 bits).
pub const POLL_RETRY_MAX: u32 = 0xfff;

/// Espera a que `(*addr & mask) == value` en memoria, como
/// `sdma_v3_0_ring_emit_pipeline_sync` (MEM_POLL 1, FUNC 3 = igual, sin HDP flush).
/// `interval` va en los bits 0-15 del último dword y `retry` en los 16-27.
pub fn poll_mem_eq(
    s: &mut Stream,
    addr: u64,
    value: u32,
    mask: u32,
    retry: u32,
    interval: u32,
) -> Result<(), Full> {
    debug_assert!(addr & 3 == 0);
    s.emit(&[
        header(OP_POLL_REGMEM, 0) | (3 << 28) | (1 << 31),
        lo(addr) & 0xffff_fffc,
        hi(addr),
        value,
        mask,
        (retry & 0xfff) << 16 | (interval & 0xffff),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poll_like_sdma_v3_pipeline_sync() {
        let mut b = [0u32; 6];
        let mut s = Stream::new(&mut b);
        poll_mem_eq(&mut s, 0xf4_0000_1040, 7, 0xffff_ffff, POLL_RETRY_MAX, 4).unwrap();
        // HEADER_OP(8) | FUNC(3) << 28 | MEM_POLL(1) << 31; RETRY_COUNT(0xfff) << 16 | 4.
        assert_eq!(
            s.as_slice(),
            &[0xb000_0008, 0x1040, 0xf4, 7, 0xffff_ffff, 0x0fff_0004]
        );
        let mut b = [0u32; 5];
        let mut s = Stream::new(&mut b);
        assert_eq!(poll_mem_eq(&mut s, 0, 0, 0, 0, 0), Err(Full));
        assert_eq!(s.len(), 0);
    }

    #[test]
    fn indirect_vmid1_packet_matches_sdma_v3() {
        let mut b = [0u32; 6];
        let mut s = Stream::new(&mut b);
        indirect(&mut s, 1, 0x1f_ffff_e000, 16).unwrap();
        assert_eq!(s.as_slice(), &[0x1_0004, 0xffff_e000, 0x1f, 16, 0, 0]);
        let mut b = [0u32; 5];
        let mut s = Stream::new(&mut b);
        assert_eq!(indirect(&mut s, 1, 0x1f_ffff_e000, 16), Err(Full));
        assert_eq!(s.len(), 0);
    }

    #[test]
    fn copy_like_sdma_v3() {
        let mut b = [0u32; 7];
        let mut s = Stream::new(&mut b);
        copy_linear(&mut s, 0xf4_0000_1000, 0xf4_0020_0000, 0x10_0000).unwrap();
        assert_eq!(
            s.as_slice(),
            &[1, 0x10_0000, 0, 0x1000, 0xf4, 0x20_0000, 0xf4]
        );
    }

    #[test]
    fn ring_test_write() {
        let mut b = [0u32; 5];
        let mut s = Stream::new(&mut b);
        write_linear(&mut s, 0x1_0000_2000, &[0xdead_beef]).unwrap();
        assert_eq!(s.as_slice(), &[2, 0x2000, 1, 1, 0xdead_beef]);
        assert_eq!(write_linear(&mut s, 0, &[1]), Err(Full));
        assert_eq!(s.len(), 5);
    }

    #[test]
    fn constant_fill_like_mesa_sdma_v3() {
        let mut b = [0u32; 5];
        let mut s = Stream::new(&mut b);
        constant_fill(&mut s, 0xf4_0ff0_2000, 0x1234_5678, 0x1_0000).unwrap();
        assert_eq!(
            s.as_slice(),
            &[0x8000_000b, 0x0ff0_2000, 0xf4, 0x1234_5678, 0x1_0000]
        );
        assert_eq!(constant_fill(&mut s, 0, 0, 4), Err(Full));
    }

    #[test]
    fn fences_and_wreg() {
        let mut b = [0u32; 20];
        let mut s = Stream::new(&mut b);
        fence(&mut s, 0x3000, 0x2_0000_0005, false).unwrap();
        assert_eq!(s.as_slice(), &[0, 5, 0x3000, 0, 5, 6, 0]);
        let mut s = Stream::new(&mut b);
        fence(&mut s, 0x3000, 0x2_0000_0005, true).unwrap();
        assert_eq!(
            s.as_slice(),
            &[0, 5, 0x3000, 0, 5, 0, 5, 0x3004, 0, 2, 6, 0]
        );
        let mut s = Stream::new(&mut b);
        srbm_write(&mut s, 0x3400, 7).unwrap();
        assert_eq!(s.as_slice(), &[0xf000_000e, 0x3400, 7]);
    }
}
