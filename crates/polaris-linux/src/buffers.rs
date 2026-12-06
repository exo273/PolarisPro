// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 5, etapas Q/R: buffers reales y remapeo sparse mediante SDMA.

use polaris_atombios::atom::Card;
use polaris_pm4::{sdma, Stream};
use polaris_pro_core::buffer::{BufferPool, Handle, BLOCK};
use polaris_pro_core::vm::{Access, Backing, Vm, Write, PAGE, PD_BYTES};
use polaris_regs::gmc_8_1::mm as m;
use polaris_regs::oss_3_0::{fields as sf, mm as o};

use crate::rings::{self, HostMem, RingLayout, RING_BYTES};
use crate::smu_load::{flush_hdp, wait_for, Vram, TIMEOUT_US};
use crate::vm_context;

const VA_BUFFER: u64 = 0x1_0001_0000;
const VA_INPUT: u64 = VA_BUFFER + BLOCK;
const VA_OUTPUT: u64 = VA_INPUT + BLOCK;
const VA_IB: u64 = VA_OUTPUT + BLOCK;
const IB_DWORDS: u32 = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    Buffers,
    Remap,
}

#[derive(Debug)]
pub struct BufferError {
    pub stage: Stage,
    pub message: String,
}

#[derive(Debug)]
pub struct BufferReport {
    pub first: Handle,
    pub second: Handle,
    pub first_mc: u64,
    pub second_mc: u64,
    pub checked: u64,
    pub fault: u32,
}

fn fail<T>(stage: Stage, message: impl Into<String>) -> Result<T, BufferError> {
    Err(BufferError {
        stage,
        message: message.into(),
    })
}

fn map_len(
    c: &mut dyn Card,
    vm: &Vm,
    va: u64,
    bytes: u64,
    backing: Backing,
    access: Access,
    out: &mut [Write],
) -> Result<(), String> {
    let fb = crate::smu_load::vram_mc_base(c);
    let n = vm
        .map(va, bytes, backing, access, out)
        .map_err(|e| format!("map VA {va:#x}: {e:?}"))?;
    let expected = (bytes / PAGE) as usize;
    if n != expected {
        return Err(format!("map VA {va:#x}: {n} PTE, se esperaban {expected}"));
    }
    let mut vram = Vram::new();
    for w in out[..n].iter().copied() {
        vm_context::write_entry(&mut vram, c, w, fb);
    }
    Ok(())
}

pub(crate) fn map(
    c: &mut dyn Card,
    vm: &Vm,
    va: u64,
    backing: Backing,
    access: Access,
    out: &mut [Write],
) -> Result<(), String> {
    map_len(c, vm, va, BLOCK, backing, access, out)
}

/// Un IB de 16 dwords necesita una página, no una ventana completa de 64 KiB.
pub(crate) fn map_ib(
    c: &mut dyn Card,
    vm: &Vm,
    va: u64,
    backing: Backing,
    access: Access,
    out: &mut [Write],
) -> Result<(), String> {
    map_len(c, vm, va, PAGE, backing, access, out)
}

pub(crate) fn invalidate(c: &mut dyn Card, vmid: u32) {
    flush_hdp(c);
    // gmc_v8_0_flush_gpu_tlb: los bits 0-15 seleccionan el contexto.
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1 << vmid);
}

pub(crate) struct Submission<'a> {
    pub layout: &'a RingLayout,
    pub fence_va: u64,
    pub fence: &'a dyn HostMem,
    pub step: &'a mut dyn FnMut(&str),
}

pub(crate) fn run_ib(
    c: &mut dyn Card,
    vmid: u32,
    ib_va: u64,
    seq: u32,
    submission: &mut Submission<'_>,
) -> Result<(), String> {
    let Submission {
        layout,
        fence_va,
        fence,
        step,
    } = submission;
    step(&format!("SDMA VM{vmid}: publicar IB, fence {seq:#x}"));
    let mut vram = Vram::new();
    for i in 0..RING_BYTES / 4 {
        vram.write32(c, layout.sdma_ring + 4 * i, sdma::RING_NOP);
    }
    vram.write32(c, layout.wb, 0);
    vram.write32(c, layout.wb + 96, 0);
    rings::sdma_start(c, layout, 0, false, false, step);
    let mut ring = [sdma::RING_NOP; 32];
    let mut s = Stream::new(&mut ring);
    sdma::fence(&mut s, *fence_va + 4, u64::from(seq - 1), false).map_err(|_| "anillo lleno")?;
    s.emit(&[sdma::RING_NOP; 3]).map_err(|_| "anillo lleno")?;
    sdma::indirect(&mut s, vmid, ib_va, IB_DWORDS).map_err(|_| "anillo lleno")?;
    sdma::fence(&mut s, *fence_va, u64::from(seq), false).map_err(|_| "anillo lleno")?;
    for (i, dw) in ring.into_iter().enumerate() {
        vram.write32(c, layout.sdma_ring + i as u64 * 4, dw);
    }
    flush_hdp(c);
    fence.write32(0, 0);
    fence.write32(4, 0);
    let halted = c.reg_read(o::SDMA0_F32_CNTL);
    c.reg_write(o::SDMA0_F32_CNTL, sf::SDMA0_F32_CNTL::HALT.set(halted, 0));
    c.reg_write(o::SDMA0_GFX_RB_WPTR, ring.len() as u32 * 4);
    // Mientras no haya fence visible en host no se leen registros del motor: si
    // SDMA/VMID quedó bloqueado, una lectura PCIe puede impedir incluso el cleanup.
    let elapsed = wait_for(c, TIMEOUT_US, |_c| {
        fence.read32(0) == seq && fence.read32(4) == seq - 1
    });
    let seen = fence.read32(0);
    let pre = fence.read32(4);
    step(&format!(
        "SDMA VM{vmid}: fence {seen:#x}/{pre:#x}, espera {elapsed:?}"
    ));
    if elapsed.is_none() {
        return Err(format!("sin fence host: {seen:#x}/{pre:#x}"));
    }
    // El camino host ya completó; solo ahora es razonable consultar el drenado.
    step(&format!(
        "SDMA VM{vmid}: fence host llegó; comprobar RPTR/WPTR"
    ));
    let drained = wait_for(c, TIMEOUT_US, |c| {
        c.reg_read(o::SDMA0_GFX_RB_RPTR) == c.reg_read(o::SDMA0_GFX_RB_WPTR)
    });
    if drained.is_none() {
        return Err(format!(
            "fence {seen:#x}/{pre:#x} llegó, pero el anillo no drenó"
        ));
    }
    Ok(())
}

/// Q: usuario -> VRAM -> usuario con un buffer del gestor. R: invalida las 16 PTE,
/// remapea la misma ventana a otra reserva y comprueba el patrón nuevo por SDMA.
#[allow(clippy::too_many_arguments)]
pub fn probe_buffers(
    c: &mut dyn Card,
    layout: &RingLayout,
    vm: &Vm,
    scratch_mc: u64,
    pool: &mut BufferPool<2>,
    host: &dyn HostMem,
    fence_va: u64,
    fence: &dyn HostMem,
    step: &mut dyn FnMut(&str),
) -> Result<BufferReport, BufferError> {
    let fb = layout.mc_base;
    let host_len = host.len() as u64;
    let table_end = match vm.pt_mc.checked_add(vm.table_bytes()) {
        Some(v) => v,
        None => return fail(Stage::Buffers, "desborde de tablas"),
    };
    let in_vram = |start: u64, bytes: u64| {
        start >= fb
            && start
                .checked_add(bytes)
                .is_some_and(|end| end <= fb + (8 << 30))
    };
    let overlap = |a: u64, ab: u64, b: u64, bb: u64| a < b + bb && b < a + ab;
    if vm.vmid != 1
        || host_len < 2 * BLOCK
        || fence.len() < 8
        || fence_va & 3 != 0
        || fence_va > (1 << 40) - 8
        || !host.bus_addr().is_multiple_of(PAGE)
        || !scratch_mc.is_multiple_of(PAGE)
        || !in_vram(scratch_mc, 2 * PAGE)
        || !in_vram(vm.pd_mc, PD_BYTES)
        || !in_vram(vm.pt_mc, vm.table_bytes())
        || overlap(scratch_mc, 2 * PAGE, vm.pd_mc, PD_BYTES)
        || overlap(scratch_mc, 2 * PAGE, vm.pt_mc, vm.table_bytes())
        || overlap(
            scratch_mc,
            2 * PAGE,
            layout.mc(layout.sdma_ring),
            layout.mc(layout.end) - layout.mc(layout.sdma_ring),
        )
        || VA_IB < vm.window().0
        || VA_IB + BLOCK > vm.window().1
        || vm.tables != 1
        || table_end > scratch_mc && vm.pt_mc < scratch_mc + 2 * PAGE
    {
        return fail(Stage::Buffers, "layout host/VRAM inválido");
    }
    let first = pool.allocate(BLOCK).map_err(|e| BufferError {
        stage: Stage::Buffers,
        message: format!("reservar primer buffer: {e:?}"),
    })?;
    let second = match pool.allocate(BLOCK) {
        Ok(h) => h,
        Err(e) => {
            let _ = pool.free(first);
            return fail(Stage::Buffers, format!("reservar segundo buffer: {e:?}"));
        }
    };
    let first_buf = pool.get(first).expect("handle recién creado");
    let second_buf = pool.get(second).expect("handle recién creado");
    let first_mc = fb + first_buf.start;
    let second_mc = fb + second_buf.start;
    if first_mc == second_mc
        || !in_vram(first_mc, first_buf.bytes)
        || !in_vram(second_mc, second_buf.bytes)
        || first_buf.bytes != BLOCK
        || second_buf.bytes != BLOCK
        || overlap(scratch_mc, 2 * PAGE, first_mc, BLOCK)
        || overlap(scratch_mc, 2 * PAGE, second_mc, BLOCK)
        || overlap(vm.pd_mc, PD_BYTES, first_mc, BLOCK)
        || overlap(vm.pd_mc, PD_BYTES, second_mc, BLOCK)
        || overlap(vm.pt_mc, vm.table_bytes(), first_mc, BLOCK)
        || overlap(vm.pt_mc, vm.table_bytes(), second_mc, BLOCK)
        || overlap(
            layout.mc(layout.sdma_ring),
            layout.end - layout.sdma_ring,
            first_mc,
            BLOCK,
        )
        || overlap(
            layout.mc(layout.sdma_ring),
            layout.end - layout.sdma_ring,
            second_mc,
            BLOCK,
        )
    {
        let _ = pool.free(first);
        let _ = pool.free(second);
        return fail(Stage::Buffers, "buffers solapados o fuera de VRAM");
    }
    pool.retain(first).expect("handle válido");
    pool.retain(second).expect("handle válido");
    let mut checked = 0;
    let result = (|| -> Result<u32, (Stage, String)> {
        step("Q/R: inicializar tablas, buffers y patrón de usuario");
        let mut vram = Vram::new();
        for off in (0..PD_BYTES).step_by(4) {
            vram.write32(c, vm.pd_mc - fb + off, 0);
        }
        for off in (0..vm.table_bytes()).step_by(4) {
            vram.write32(c, vm.pt_mc - fb + off, 0);
        }
        let mut directory = [Write { at_mc: 0, value: 0 }; 1];
        let n = vm
            .init_directory(&mut directory)
            .map_err(|e| (Stage::Buffers, format!("directorio: {e:?}")))?;
        for w in directory[..n].iter().copied() {
            vm_context::write_entry(&mut vram, c, w, fb);
        }
        let mut entries = [Write { at_mc: 0, value: 0 }; 16];
        for (va, backing) in [
            (VA_BUFFER, Backing::Vram { mc: first_mc }),
            (
                VA_INPUT,
                Backing::System {
                    bus: host.bus_addr(),
                },
            ),
            (
                VA_OUTPUT,
                Backing::System {
                    bus: host.bus_addr() + BLOCK,
                },
            ),
            (
                VA_IB,
                Backing::Vram {
                    mc: scratch_mc + PAGE,
                },
            ),
        ]
        .into_iter()
        {
            let access = if va == VA_IB {
                Access {
                    read: true,
                    write: false,
                    execute: true,
                }
            } else {
                Access::RW
            };
            if va == VA_IB {
                map_ib(c, vm, va, backing, access, &mut entries)
            } else {
                map(c, vm, va, backing, access, &mut entries)
            }
            .map_err(|e| (Stage::Buffers, e))?;
        }
        for off in (0..BLOCK).step_by(4) {
            let i = (off / 4) as u32;
            host.write32(off as usize, 0x5150_0000 ^ i);
            host.write32((BLOCK + off) as usize, 0xcafe_dead);
            vram.write32(c, second_buf.start + off, 0x7270_0000 ^ i);
            vram.write32(c, second_buf.start + BLOCK + off, 0xcafe_dead);
        }
        vm_context::enable(c, vm, scratch_mc).map_err(|e| (Stage::Buffers, e.to_owned()))?;
        let mut ib = [sdma::RING_NOP; IB_DWORDS as usize];
        let mut s = Stream::new(&mut ib);
        sdma::copy_linear(&mut s, VA_INPUT, VA_BUFFER, BLOCK as u32)
            .and_then(|_| sdma::copy_linear(&mut s, VA_BUFFER, VA_OUTPUT, BLOCK as u32))
            .map_err(|_| (Stage::Buffers, "IB de copia lleno".into()))?;
        for (i, dw) in ib.into_iter().enumerate() {
            vram.write32(c, scratch_mc - fb + PAGE + i as u64 * 4, dw);
        }
        run_ib(
            c,
            1,
            VA_IB,
            0x51,
            &mut Submission {
                layout,
                fence_va,
                fence,
                step: &mut *step,
            },
        )
        .map_err(|e| (Stage::Buffers, e))?;
        for off in (0..BLOCK).step_by(4) {
            let want = 0x5150_0000 ^ (off / 4) as u32;
            if host.read32((BLOCK + off) as usize) != want {
                return Err((
                    Stage::Buffers,
                    format!(
                        "byte {off:#x}: leído {:#x}, esperado {want:#x}",
                        host.read32((BLOCK + off) as usize)
                    ),
                ));
            }
            if host.read32(off as usize) != want {
                return Err((
                    Stage::Buffers,
                    format!("origen host modificado en {off:#x}"),
                ));
            }
            checked += 2;
        }
        let q_fault = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
        if q_fault != 0 {
            return Err((Stage::Buffers, format!("fallo VM tras copia {q_fault:#x}")));
        }
        step("Q: copia bidireccional verificada; R: desmapear 64 KiB e invalidar TLB");
        for off in (0..BLOCK).step_by(4) {
            host.write32((BLOCK + off) as usize, 0xcafe_dead);
        }
        let n = vm
            .unmap(VA_BUFFER, BLOCK, false, &mut entries)
            .map_err(|e| (Stage::Remap, format!("unmap: {e:?}")))?;
        for w in entries[..n].iter().copied() {
            vm_context::write_entry(&mut vram, c, w, fb);
        }
        invalidate(c, vm.vmid);
        step("R: remapear la misma VA a la segunda reserva");
        map(
            c,
            vm,
            VA_BUFFER,
            Backing::Vram { mc: second_mc },
            Access::RW,
            &mut entries,
        )
        .map_err(|e| (Stage::Remap, e))?;
        invalidate(c, vm.vmid);
        let mut ib = [sdma::RING_NOP; IB_DWORDS as usize];
        let mut s = Stream::new(&mut ib);
        sdma::copy_linear(&mut s, VA_BUFFER, VA_OUTPUT, BLOCK as u32)
            .map_err(|_| (Stage::Remap, "IB de lectura lleno".into()))?;
        for (i, dw) in ib.into_iter().enumerate() {
            vram.write32(c, scratch_mc - fb + PAGE + i as u64 * 4, dw);
        }
        run_ib(
            c,
            1,
            VA_IB,
            0x62,
            &mut Submission {
                layout,
                fence_va,
                fence,
                step: &mut *step,
            },
        )
        .map_err(|e| (Stage::Remap, e))?;
        for off in (0..BLOCK).step_by(4) {
            let i = (off / 4) as u32;
            let got = host.read32((BLOCK + off) as usize);
            let want = 0x7270_0000 ^ i;
            if got != want {
                return Err((
                    Stage::Remap,
                    format!("byte {off:#x}: leído {got:#x}, esperado {want:#x} (¿TLB antigua?)"),
                ));
            }
            if vram.read32(c, first_buf.start + off) != (0x5150_0000 ^ i) {
                return Err((
                    Stage::Remap,
                    format!("primer buffer modificado en {off:#x}"),
                ));
            }
            if vram.read32(c, second_buf.start + BLOCK + off) != 0xcafe_dead {
                return Err((Stage::Remap, format!("guarda VRAM modificada en {off:#x}")));
            }
            checked += 1;
        }
        let fault = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
        if fault != 0 {
            return Err((Stage::Remap, format!("fallo VM {fault:#x}")));
        }
        Ok(fault)
    })();
    rings::sdma_halt_write_only(c);
    c.reg_write(m::VM_CONTEXT1_CNTL, 0);
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1 << vm.vmid);
    step("Q/R: SDMA detenido, VMID1 apagado y TLB invalidada");
    pool.release(first).expect("retain pendiente");
    pool.release(second).expect("retain pendiente");
    match result {
        Ok(fault) => Ok(BufferReport {
            first,
            second,
            first_mc,
            second_mc,
            checked,
            fault,
        }),
        Err((stage, message)) => {
            let _ = pool.free(first);
            let _ = pool.free(second);
            fail(stage, message)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::fake_gpu::{FakeGpu, MC_BASE};
    use crate::gart::{self, GartLayout, GART_START};
    use crate::rings::{HostMem as _, RingLayout};
    use polaris_pro_core::buffer::{BufferPool, BLOCK};
    use polaris_pro_core::vm::{Vm, PD_BYTES};

    const TABLE_VRAM: u64 = 0x1100_0000;
    const SCRATCH_VRAM: u64 = 0x1105_0000;
    const POOL_VRAM: u64 = 0x1120_0000;
    const VA: u64 = 0x1_0000_0000;
    const HOST: u64 = 0x4020_0000;

    fn fixture() -> (FakeGpu, RingLayout, Vm, GartLayout) {
        let g = FakeGpu::new();
        let layout = RingLayout::new(0x800_0000, MC_BASE);
        let vm = Vm::with_tables(
            1,
            MC_BASE + TABLE_VRAM,
            MC_BASE + TABLE_VRAM + PD_BYTES,
            VA,
            1,
        )
        .unwrap();
        let gart = GartLayout::new(0x820_0000, MC_BASE, HOST + 0x20_0000).unwrap();
        (g, layout, vm, gart)
    }

    #[test]
    fn copies_64k_between_user_memory_and_vram_in_both_directions() {
        let (mut g, layout, vm, gart) = fixture();
        let host = g.host_mem(HOST, (2 * BLOCK) as usize);
        let fence = g.host_mem(HOST + 0x20_0000, 4096);
        gart::enable(&mut g, &gart).unwrap();
        for i in 0..BLOCK / 4 {
            host.write32(i as usize * 4, 0x5150_0000 ^ i as u32);
        }
        let mut pool = BufferPool::<2>::new(POOL_VRAM, 2 * BLOCK).unwrap();
        let result = super::probe_buffers(
            &mut g,
            &layout,
            &vm,
            SCRATCH_VRAM + MC_BASE,
            &mut pool,
            &host,
            GART_START,
            &fence,
            &mut |_| {},
        )
        .unwrap();
        assert_eq!(result.checked, 3 * BLOCK / 4);
        assert_eq!(result.first_mc, MC_BASE + POOL_VRAM);
        assert_eq!(result.second_mc, MC_BASE + POOL_VRAM + BLOCK);
        assert_eq!(result.fault, 0);
        for i in 0..BLOCK / 4 {
            assert_eq!(
                host.read32((BLOCK + i * 4) as usize),
                0x7270_0000 ^ i as u32
            );
            assert_eq!(host.read32(i as usize * 4), 0x5150_0000 ^ i as u32);
            assert_eq!(
                g.vram.get(&(POOL_VRAM + i * 4)),
                Some(&(0x5150_0000 ^ i as u32))
            );
            assert_eq!(
                g.vram.get(&(POOL_VRAM + BLOCK + i * 4)),
                Some(&(0x7270_0000 ^ i as u32)),
                "el remapeo debe leer la segunda reserva, no la TLB antigua"
            );
            assert_eq!(
                g.vram.get(&(POOL_VRAM + 2 * BLOCK + i * 4)),
                Some(&0xcafe_dead)
            );
        }
        assert_eq!(fence.read32(0), 0x62);
        assert_eq!(pool.free(result.first).unwrap(), ());
        assert_eq!(pool.free(result.second).unwrap(), ());
        gart::disable(&mut g);
    }

    #[test]
    fn rejects_host_or_pool_ranges_that_do_not_cover_two_64k_buffers() {
        let (mut g, layout, vm, gart) = fixture();
        let host = g.host_mem(HOST, BLOCK as usize);
        let fence = g.host_mem(HOST + 0x20_0000, 4096);
        gart::enable(&mut g, &gart).unwrap();
        let mut pool = BufferPool::<2>::new(POOL_VRAM, BLOCK).unwrap();
        assert!(super::probe_buffers(
            &mut g,
            &layout,
            &vm,
            SCRATCH_VRAM + MC_BASE,
            &mut pool,
            &host,
            GART_START,
            &fence,
            &mut |_| {},
        )
        .is_err());
        assert_eq!(g.reg(polaris_regs::gmc_8_1::mm::VM_CONTEXT1_CNTL), 0);
    }

    #[test]
    fn missing_fence_does_not_read_sdma_status() {
        let (mut g, layout, _vm, _gart) = fixture();
        g.engines_run = false;
        let fence = g.host_mem(HOST + 0x20_0000, 4096);
        let error = super::run_ib(
            &mut g,
            1,
            0x1_0004_0000,
            0x51,
            &mut super::Submission {
                layout: &layout,
                fence_va: GART_START,
                fence: &fence,
                step: &mut |_| {},
            },
        )
        .unwrap_err();
        assert!(error.contains("sin fence"), "{error}");
        assert_eq!(
            g.sdma_status_reads, 0,
            "un SDMA bloqueado no debe recibir lecturas RPTR/WPTR"
        );
    }

    #[test]
    fn fence_without_copy_cannot_pass() {
        let (mut g, layout, vm, gart) = fixture();
        g.engines_run = false;
        let host = g.host_mem(HOST, (2 * BLOCK) as usize);
        let fence = g.host_mem(HOST + 0x20_0000, 4096);
        gart::enable(&mut g, &gart).unwrap();
        let mut pool = BufferPool::<2>::new(POOL_VRAM, 2 * BLOCK).unwrap();
        assert!(super::probe_buffers(
            &mut g,
            &layout,
            &vm,
            SCRATCH_VRAM + MC_BASE,
            &mut pool,
            &host,
            GART_START,
            &fence,
            &mut |_| {},
        )
        .is_err());
        assert_eq!(g.reg(polaris_regs::gmc_8_1::mm::VM_CONTEXT1_CNTL), 0);
    }

    #[test]
    fn remap_fails_when_tlb_invalidation_is_ignored() {
        let (mut g, layout, vm, gart) = fixture();
        g.ignore_tlb_invalidate = true;
        let host = g.host_mem(HOST, (2 * BLOCK) as usize);
        let fence = g.host_mem(HOST + 0x20_0000, 4096);
        gart::enable(&mut g, &gart).unwrap();
        let mut pool = BufferPool::<2>::new(POOL_VRAM, 2 * BLOCK).unwrap();
        let error = super::probe_buffers(
            &mut g,
            &layout,
            &vm,
            SCRATCH_VRAM + MC_BASE,
            &mut pool,
            &host,
            GART_START,
            &fence,
            &mut |_| {},
        )
        .unwrap_err();
        assert_eq!(error.stage, super::Stage::Remap);
        assert!(error.message.contains("TLB"), "{}", error.message);
    }
}
