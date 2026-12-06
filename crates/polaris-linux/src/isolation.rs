// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 5, etapa S: aislamiento de direcciones y datos entre VMID1 y VMID2.

use polaris_atombios::atom::Card;
use polaris_pm4::{sdma, Stream};
use polaris_pro_core::buffer::{BufferPool, Handle, BLOCK};
use polaris_pro_core::vm::{Access, Backing, Vm, Write, PAGE, PD_BYTES};
use polaris_regs::gmc_8_1::mm as m;

use crate::buffers;
use crate::rings::{self, HostMem, RingLayout};
use crate::smu_load::Vram;
use crate::vm_context;

const VA_BUFFER: u64 = 0x1_0001_0000;
const VA_INPUT: u64 = VA_BUFFER + BLOCK;
const VA_OUTPUT: u64 = VA_INPUT + BLOCK;
const VA_IB: u64 = VA_OUTPUT + BLOCK;
const POOL_VRAM: u64 = 0x1120_0000;
const IB_DWORDS: u32 = 16;

#[derive(Debug)]
pub struct IsolationReport {
    pub first_mc: u64,
    pub second_mc: u64,
    pub remapped_mc: u64,
    pub checked: u64,
    pub fault: u32,
}

/// Resultado de la etapa V: la TLB de VMID2 se preservó (stale read devolvió el
/// respaldo OLD tras un remap sin invalidación) y la invalidación por VMID la
/// actualizó (fresh read devolvió NEW) sin perturbar al resto.
#[derive(Debug)]
pub struct TlbReport {
    pub old_mc: u64,
    pub new_mc: u64,
    /// Sal `salt` devuelta por la re-lectura *antes* de invalidar (espera OLD).
    pub stale_read: u32,
    /// Sal devuelta por la re-lectura *tras* invalidar VMID2 (espera NEW).
    pub fresh_read: u32,
    pub fault: u32,
}

fn in_vram(fb: u64, start: u64, bytes: u64) -> bool {
    start >= fb
        && start
            .checked_add(bytes)
            .is_some_and(|end| end <= fb + (8 << 30))
}

fn overlaps(a: u64, ab: u64, b: u64, bb: u64) -> bool {
    a < b + bb && b < a + ab
}

/// Reserva tres buffers de datos y una guarda gestionada por el mismo pool.
fn reserve<const N: usize>(pool: &mut BufferPool<N>) -> Result<[Handle; N], String> {
    let mut handles = [Handle {
        slot: 0,
        generation: 0,
    }; N];
    for (i, h) in handles.iter_mut().enumerate() {
        match pool.allocate(BLOCK) {
            Ok(v) => *h = v,
            Err(e) => {
                for old in handles[..i].iter().copied() {
                    let _ = pool.free(old);
                }
                return Err(format!("reservar buffer {i}: {e:?}"));
            }
        }
    }
    for h in handles {
        pool.retain(h)
            .map_err(|e| format!("retener buffer: {e:?}"))?;
    }
    Ok(handles)
}

fn prepare(
    c: &mut dyn Card,
    vm: &Vm,
    scratch_mc: u64,
    buffer_mc: u64,
    host: &dyn HostMem,
    entries: &mut [Write],
) -> Result<(), String> {
    let fb = crate::smu_load::vram_mc_base(c);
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
        .map_err(|e| format!("directorio VM{}: {e:?}", vm.vmid))?;
    for w in directory[..n].iter().copied() {
        vm_context::write_entry(&mut vram, c, w, fb);
    }
    for (va, backing) in [
        (VA_BUFFER, Backing::Vram { mc: buffer_mc }),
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
    ] {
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
            buffers::map_ib(c, vm, va, backing, access, entries)?;
        } else {
            buffers::map(c, vm, va, backing, access, entries)?;
        }
    }
    Ok(())
}

struct Run<'a> {
    vm: &'a Vm,
    scratch_mc: u64,
    layout: &'a RingLayout,
    fence_va: u64,
    fence: &'a dyn HostMem,
    step: &'a mut dyn FnMut(&str),
}

fn copy(c: &mut dyn Card, run: &mut Run<'_>, seq: u32, both_ways: bool) -> Result<(), String> {
    let fb = run.layout.mc_base;
    let mut vram = Vram::new();
    let mut ib = [sdma::RING_NOP; IB_DWORDS as usize];
    let mut s = Stream::new(&mut ib);
    if both_ways {
        sdma::copy_linear(&mut s, VA_INPUT, VA_BUFFER, BLOCK as u32)
            .map_err(|_| "IB de copia lleno")?;
    }
    sdma::copy_linear(&mut s, VA_BUFFER, VA_OUTPUT, BLOCK as u32)
        .map_err(|_| "IB de lectura lleno")?;
    for (i, dw) in ib.into_iter().enumerate() {
        vram.write32(c, run.scratch_mc - fb + PAGE + i as u64 * 4, dw);
    }
    buffers::run_ib(
        c,
        run.vm.vmid,
        VA_IB,
        seq,
        &mut buffers::Submission {
            layout: run.layout,
            fence_va: run.fence_va,
            fence: run.fence,
            step: &mut *run.step,
        },
    )
}

fn check(host: &dyn HostMem, salt: u32, output_salt: u32) -> Result<u64, String> {
    for off in (0..BLOCK).step_by(4) {
        let i = (off / 4) as u32;
        let input = host.read32(off as usize);
        let output = host.read32((BLOCK + off) as usize);
        if input != salt ^ i {
            return Err(format!("origen modificado en {off:#x}: {input:#x}"));
        }
        if output != output_salt ^ i {
            return Err(format!("salida distinta en {off:#x}: {output:#x}"));
        }
    }
    Ok(2 * BLOCK / 4)
}

/// VMID1 y VMID2 comparten VAs, no respaldo físico. Remapear VMID1 no puede
/// cambiar las PTE, la TLB ni los datos de VMID2.
#[allow(clippy::too_many_arguments)]
pub fn probe_isolation(
    c: &mut dyn Card,
    layout: &RingLayout,
    vms: &[Vm; 2],
    scratch_mc: [u64; 2],
    host: [&dyn HostMem; 2],
    fence_va: u64,
    fence: &dyn HostMem,
    step: &mut dyn FnMut(&str),
) -> Result<IsolationReport, String> {
    let fb = layout.mc_base;
    if vms[0].vmid != 1 || vms[1].vmid != 2 {
        return Err("S requiere VMID1 y VMID2".into());
    }
    if fence.len() < 8 || fence_va & 3 != 0 || fence_va > (1 << 40) - 8 {
        return Err("fence inválido".into());
    }
    let mut ranges = Vec::new();
    for (i, vm) in vms.iter().enumerate() {
        if vm.tables != 1
            || !in_vram(fb, vm.pd_mc, PD_BYTES)
            || !in_vram(fb, vm.pt_mc, vm.table_bytes())
            || !in_vram(fb, scratch_mc[i], 2 * PAGE)
            || !scratch_mc[i].is_multiple_of(PAGE)
            || VA_IB + BLOCK > vm.window().1
            || host[i].len() < (2 * BLOCK) as usize
            || !host[i].bus_addr().is_multiple_of(PAGE)
        {
            return Err(format!("layout inválido para VM{}", vm.vmid));
        }
        ranges.push((vm.pd_mc, PD_BYTES));
        ranges.push((vm.pt_mc, vm.table_bytes()));
        ranges.push((scratch_mc[i], 2 * PAGE));
    }
    ranges.push((layout.mc(layout.sdma_ring), layout.end - layout.sdma_ring));
    ranges.push((POOL_VRAM + fb, 4 * BLOCK));
    for (i, &(a, ab)) in ranges.iter().enumerate() {
        for &(b, bb) in &ranges[i + 1..] {
            if overlaps(a, ab, b, bb) {
                return Err("tablas, scratch, anillos o buffers solapados".into());
            }
        }
    }
    if host[0].bus_addr() == host[1].bus_addr() {
        return Err("S necesita dos ventanas de usuario distintas".into());
    }
    let mut pool =
        BufferPool::<4>::new(POOL_VRAM, 4 * BLOCK).map_err(|e| format!("pool: {e:?}"))?;
    let handles = reserve(&mut pool)?;
    let buffers = handles.map(|h| pool.get(h).expect("handle reservado"));
    let first_mc = fb + buffers[0].start;
    let second_mc = fb + buffers[1].start;
    let remapped_mc = fb + buffers[2].start;
    let result = (|| -> Result<(u64, u32), String> {
        step("S: inicializar directorios independientes y mismas VAs");
        let mut entries = [Write { at_mc: 0, value: 0 }; 16];
        for i in 0..2 {
            prepare(
                c,
                &vms[i],
                scratch_mc[i],
                [first_mc, second_mc][i],
                host[i],
                &mut entries,
            )?;
            vm_context::enable(c, &vms[i], scratch_mc[i]).map_err(str::to_owned)?;
        }
        let mut vram = Vram::new();
        for i in 0..2 {
            let salt = [0x1110_0000u32, 0x2220_0000][i];
            for off in (0..BLOCK).step_by(4) {
                host[i].write32(off as usize, salt ^ (off / 4) as u32);
                host[i].write32((BLOCK + off) as usize, 0xcafe_dead);
            }
        }
        for off in (0..BLOCK).step_by(4) {
            vram.write32(c, buffers[2].start + off, 0x3330_0000 ^ (off / 4) as u32);
            vram.write32(c, buffers[3].start + off, 0xcafe_dead);
        }
        let vm2_ptes: Vec<u64> = (0..BLOCK / PAGE)
            .map(|i| {
                let at = vms[1].pt_mc - fb + (i + 16) * 8;
                u64::from(vram.read32(c, at)) | u64::from(vram.read32(c, at + 4)) << 32
            })
            .collect();
        let mut checked = 0;
        for i in 0..2 {
            step(&format!("S: copia inicial con VM{}", vms[i].vmid));
            copy(
                c,
                &mut Run {
                    vm: &vms[i],
                    scratch_mc: scratch_mc[i],
                    layout,
                    fence_va,
                    fence,
                    step,
                },
                0x51 + 0x11 * i as u32,
                true,
            )?;
            checked += check(
                host[i],
                [0x1110_0000, 0x2220_0000][i],
                [0x1110_0000, 0x2220_0000][i],
            )?;
        }
        step("S: desmapear VMID1, invalidar solo su TLB y remapear");
        let n = vms[0]
            .unmap(VA_BUFFER, BLOCK, false, &mut entries)
            .map_err(|e| format!("unmap VMID1: {e:?}"))?;
        for w in entries[..n].iter().copied() {
            vm_context::write_entry(&mut vram, c, w, fb);
        }
        buffers::invalidate(c, 1);
        buffers::map(
            c,
            &vms[0],
            VA_BUFFER,
            Backing::Vram { mc: remapped_mc },
            Access::RW,
            &mut entries,
        )?;
        buffers::invalidate(c, 1);
        step("S: leer el respaldo nuevo de VMID1");
        copy(
            c,
            &mut Run {
                vm: &vms[0],
                scratch_mc: scratch_mc[0],
                layout,
                fence_va,
                fence,
                step,
            },
            0x73,
            false,
        )?;
        checked += check(host[0], 0x1110_0000, 0x3330_0000)?;
        // La salida inicial de VMID2 ya tiene el patrón esperado. Sin borrarla,
        // un INDIRECT consumido con fences pero sin copia daría un falso OK.
        for off in (0..BLOCK).step_by(4) {
            host[1].write32((BLOCK + off) as usize, 0xcafe_dead);
        }
        step("S: leer VMID2 tras remapear VMID1");
        copy(
            c,
            &mut Run {
                vm: &vms[1],
                scratch_mc: scratch_mc[1],
                layout,
                fence_va,
                fence,
                step,
            },
            0x74,
            false,
        )?;
        checked += check(host[1], 0x2220_0000, 0x2220_0000)?;
        for (i, expected) in vm2_ptes.iter().enumerate() {
            let at = vms[1].pt_mc - fb + (i as u64 + 16) * 8;
            let got = u64::from(vram.read32(c, at)) | u64::from(vram.read32(c, at + 4)) << 32;
            if got != *expected {
                return Err(format!("PTE de VMID2 cambió al remapear VMID1: {got:#x}"));
            }
        }
        for i in 0..2 {
            for off in (0..BLOCK).step_by(4) {
                let got = vram.read32(c, buffers[i].start + off);
                if got != [0x1110_0000, 0x2220_0000][i] ^ (off / 4) as u32 {
                    return Err(format!("buffer original VM{} modificado", vms[i].vmid));
                }
                if vram.read32(c, buffers[3].start + off) != 0xcafe_dead {
                    return Err("guarda de VRAM modificada".into());
                }
            }
        }
        let fault = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
        if fault != 0 {
            return Err(format!("fallo VM tras aislamiento: {fault:#x}"));
        }
        Ok((checked, fault))
    })();
    rings::sdma_halt_write_only(c);
    // VM_CONTEXT1_CNTL es compartido por los contextos 1-15; apagarlo cierra ambos.
    c.reg_write(m::VM_CONTEXT1_CNTL, 0);
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1 << 1 | 1 << 2);
    step("S: SDMA detenido y contextos apagados");
    for h in handles {
        pool.release(h)
            .map_err(|e| format!("liberar retención: {e:?}"))?;
        pool.free(h).map_err(|e| format!("liberar buffer: {e:?}"))?;
    }
    let (checked, fault) = result?;
    Ok(IsolationReport {
        first_mc,
        second_mc,
        remapped_mc,
        checked,
        fault,
    })
}

/// Fase 5, etapa V: preservación de la TLB de VMID2.
///
/// La etapa S demuestra no-interferencia y aislamiento de datos, pero re-leer
/// tras invalidar VMID1 da el mismo dato aunque la TLB de VMID2 se hubiera
/// re-andado: no distingue "TLB preservada" de "TLB re-andada". Esta etapa lo
/// distingue con una entrada *stale* de la TLB del SDMA (cachea por (VMID,
/// página); un remap no la cambia hasta `VM_INVALIDATE_REQUEST`):
///   1. Prime la TLB de VMID2 leyendo `VA_BUFFER` (respaldo OLD).
///   2. Remapea la PTE de VMID2 a un respaldo NEW *sin* invalidar su TLB.
///   3. Re-leer VMID2: TLB preservada -> OLD (stale); re-andada -> NEW.
///   4. Invalidar SOLO VMID2 (`VM_INVALIDATE_REQUEST = 1<<2`): debe re-andar y leer NEW.
///   5. Invalidar SOLO VMID1: VMID2 sigue leyendo NEW, fault 0 (no-interferencia).
///
/// Esto demuestra la preservación de la TLB del motor SDMA por VMID. La TLB del
/// CP/L2 que usa la KCQ (etapa U) es distinta; queda fuera del alcance de esta sonda.
#[allow(clippy::too_many_arguments)]
pub fn probe_tlb_preservation(
    c: &mut dyn Card,
    layout: &RingLayout,
    vms: &[Vm; 2],
    scratch_mc: [u64; 2],
    host: [&dyn HostMem; 2],
    fence_va: u64,
    fence: &dyn HostMem,
    step: &mut dyn FnMut(&str),
) -> Result<TlbReport, String> {
    const SALT_OLD: u32 = 0x2220_0000;
    const SALT_NEW: u32 = 0x3330_0000;
    let fb = layout.mc_base;
    if vms[0].vmid != 1 || vms[1].vmid != 2 {
        return Err("V requiere VMID1 y VMID2".into());
    }
    if fence.len() < 8 || fence_va & 3 != 0 || fence_va > (1 << 40) - 8 {
        return Err("fence inválido".into());
    }
    let mut ranges = Vec::new();
    for (i, vm) in vms.iter().enumerate() {
        if vm.tables != 1
            || !in_vram(fb, vm.pd_mc, PD_BYTES)
            || !in_vram(fb, vm.pt_mc, vm.table_bytes())
            || !in_vram(fb, scratch_mc[i], 2 * PAGE)
            || !scratch_mc[i].is_multiple_of(PAGE)
            || VA_IB + BLOCK > vm.window().1
            || host[i].len() < (2 * BLOCK) as usize
            || !host[i].bus_addr().is_multiple_of(PAGE)
        {
            return Err(format!("layout inválido para VM{}", vm.vmid));
        }
        ranges.push((vm.pd_mc, PD_BYTES));
        ranges.push((vm.pt_mc, vm.table_bytes()));
        ranges.push((scratch_mc[i], 2 * PAGE));
    }
    ranges.push((layout.mc(layout.sdma_ring), layout.end - layout.sdma_ring));
    ranges.push((POOL_VRAM + fb, 4 * BLOCK));
    for (i, &(a, ab)) in ranges.iter().enumerate() {
        for &(b, bb) in &ranges[i + 1..] {
            if overlaps(a, ab, b, bb) {
                return Err("tablas, scratch, anillos o buffers solapados".into());
            }
        }
    }
    if host[0].bus_addr() == host[1].bus_addr() {
        return Err("V necesita dos ventanas de usuario distintas".into());
    }
    let mut pool =
        BufferPool::<4>::new(POOL_VRAM, 4 * BLOCK).map_err(|e| format!("pool: {e:?}"))?;
    let handles = reserve(&mut pool)?;
    let buffers = handles.map(|h| pool.get(h).expect("handle reservado"));
    let vmid1_mc = fb + buffers[0].start;
    let old_mc = fb + buffers[1].start;
    let new_mc = fb + buffers[2].start;
    let result = (|| -> Result<(u32, u32, u32), String> {
        step("V: directorios independientes; VA_BUFFER de VMID2 -> OLD, remap a NEW");
        let mut entries = [Write { at_mc: 0, value: 0 }; 16];
        prepare(c, &vms[0], scratch_mc[0], vmid1_mc, host[0], &mut entries)?;
        prepare(c, &vms[1], scratch_mc[1], old_mc, host[1], &mut entries)?;
        vm_context::enable(c, &vms[0], scratch_mc[0]).map_err(str::to_owned)?;
        vm_context::enable(c, &vms[1], scratch_mc[1]).map_err(str::to_owned)?;
        let mut vram = Vram::new();
        for off in (0..BLOCK).step_by(4) {
            vram.write32(c, old_mc - fb + off, SALT_OLD ^ (off / 4) as u32);
            vram.write32(c, new_mc - fb + off, SALT_NEW ^ (off / 4) as u32);
            vram.write32(c, buffers[3].start + off, 0xcafe_dead);
            host[1].write32(off as usize, 0xdead_beef);
            host[1].write32((BLOCK + off) as usize, 0);
        }
        let mut seq = 0x60u32;
        // 1. Prime la TLB de VMID2 leyendo VA_BUFFER (respaldo OLD).
        step("V: prime la TLB de VMID2 (VA_BUFFER -> OLD)");
        copy(
            c,
            &mut Run {
                vm: &vms[1],
                scratch_mc: scratch_mc[1],
                layout,
                fence_va,
                fence,
                step,
            },
            seq,
            false,
        )?;
        seq += 1;
        let primed = output_salt(host[1]).ok_or("prime: salida de VMID2 sin patrón")?;
        if primed != SALT_OLD {
            return Err(format!("prime: esperaba OLD {SALT_OLD:#x}, leyó {primed:#x}"));
        }
        // 2. Remapea la PTE de VMID2 a NEW sin invalidar su TLB.
        step("V: remapear la PTE de VMID2 a NEW sin invalidar la TLB");
        buffers::map(
            c,
            &vms[1],
            VA_BUFFER,
            Backing::Vram { mc: new_mc },
            Access::RW,
            &mut entries,
        )?;
        // 3. Re-leer: TLB stale -> OLD; re-andada -> NEW.
        step("V: re-leer VMID2 (stale espera OLD)");
        copy(
            c,
            &mut Run {
                vm: &vms[1],
                scratch_mc: scratch_mc[1],
                layout,
                fence_va,
                fence,
                step,
            },
            seq,
            false,
        )?;
        seq += 1;
        let stale = output_salt(host[1]).ok_or("stale: salida de VMID2 sin patrón")?;
        if stale != SALT_OLD {
            return Err(format!(
                "la TLB de VMID2 no conservó la entrada stale: remap sin invalidación dio {stale:#x} (esperaba OLD {SALT_OLD:#x}); el SDMA re-andó"
            ));
        }
        // 4. Invalidar SOLO VMID2: debe re-andar y leer NEW.
        step("V: invalidar SOLO VMID2 (VM_INVALIDATE_REQUEST = 1<<2)");
        buffers::invalidate(c, 2);
        copy(
            c,
            &mut Run {
                vm: &vms[1],
                scratch_mc: scratch_mc[1],
                layout,
                fence_va,
                fence,
                step,
            },
            seq,
            false,
        )?;
        seq += 1;
        let fresh = output_salt(host[1]).ok_or("fresh: salida de VMID2 sin patrón")?;
        if fresh != SALT_NEW {
            return Err(format!(
                "tras invalidar VMID2 debía leer NEW {SALT_NEW:#x}, leyó {fresh:#x}"
            ));
        }
        // 5. Invalidar SOLO VMID1: VMID2 sigue NEW, fault 0 (no-interferencia).
        step("V: invalidar SOLO VMID1; VMID2 debe seguir NEW sin fault");
        buffers::invalidate(c, 1);
        copy(
            c,
            &mut Run {
                vm: &vms[1],
                scratch_mc: scratch_mc[1],
                layout,
                fence_va,
                fence,
                step,
            },
            seq,
            false,
        )?;
        let isolated =
            output_salt(host[1]).ok_or("post-VMID1: salida de VMID2 sin patrón")?;
        if isolated != SALT_NEW {
            return Err(format!(
                "invalidar VMID1 perturbó a VMID2: leyó {isolated:#x} (esperaba NEW {SALT_NEW:#x})"
            ));
        }
        for off in (0..BLOCK).step_by(4) {
            if vram.read32(c, buffers[3].start + off) != 0xcafe_dead {
                return Err("guarda de VRAM modificada".into());
            }
        }
        let fault = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
        if fault != 0 {
            return Err(format!("fault VM tras la prueba de TLB: {fault:#x}"));
        }
        Ok((stale, fresh, fault))
    })();
    rings::sdma_halt_write_only(c);
    // VM_CONTEXT1_CNTL es compartido por los contextos 1-15; apagarlo cierra ambos.
    c.reg_write(m::VM_CONTEXT1_CNTL, 0);
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1 << 1 | 1 << 2);
    step("V: SDMA detenido y contextos apagados");
    for h in handles {
        pool.release(h)
            .map_err(|e| format!("liberar retención: {e:?}"))?;
        pool.free(h).map_err(|e| format!("liberar buffer: {e:?}"))?;
    }
    let (stale, fresh, fault) = result?;
    Ok(TlbReport {
        old_mc,
        new_mc,
        stale_read: stale,
        fresh_read: fresh,
        fault,
    })
}

/// El patrón `salt ^ (off/4)` en la salida: devuelve `salt` si es consistente.
fn output_salt(host: &dyn HostMem) -> Option<u32> {
    let salt = host.read32(BLOCK as usize);
    for off in (0..BLOCK).step_by(4) {
        if host.read32((BLOCK + off) as usize) != salt ^ (off / 4) as u32 {
            return None;
        }
    }
    Some(salt)
}

#[cfg(test)]
mod tests {
    use crate::fake_gpu::{FakeGpu, MC_BASE};
    use crate::gart::{self, GartLayout, GART_START};
    use crate::rings::{HostMem as _, RingLayout};
    use polaris_pro_core::buffer::BLOCK;
    use polaris_pro_core::vm::Vm;

    const HOST1: u64 = 0x4020_0000;
    const HOST2: u64 = 0x4040_0000;
    const FENCE: u64 = 0x4060_0000;
    const VA: u64 = 0x1_0000_0000;

    fn vm(id: u32, pd: u64, pt: u64) -> Vm {
        Vm::with_tables(id, MC_BASE + pd, MC_BASE + pt, VA, 1).unwrap()
    }

    #[test]
    fn tlb_that_ignores_vmid_cannot_pass_isolation() {
        let mut g = FakeGpu::new();
        g.tlb_ignores_vmid = true;
        let layout = RingLayout::new(0x800_0000, MC_BASE);
        let vms = [
            vm(1, 0x1100_0000, 0x1104_0000),
            vm(2, 0x1108_0000, 0x110c_0000),
        ];
        let host1 = g.host_mem(HOST1, (2 * BLOCK) as usize);
        let host2 = g.host_mem(HOST2, (2 * BLOCK) as usize);
        let fence = g.host_mem(FENCE, 4096);
        let gart = GartLayout::new(0x820_0000, MC_BASE, FENCE).unwrap();
        gart::enable(&mut g, &gart).unwrap();
        let error = super::probe_isolation(
            &mut g,
            &layout,
            &vms,
            [MC_BASE + 0x1110_0000, MC_BASE + 0x1111_0000],
            [&host1, &host2],
            GART_START,
            &fence,
            &mut |_| {},
        )
        .unwrap_err();
        assert!(error.contains("salida distinta"), "{error}");
    }

    #[test]
    fn final_vmid2_read_rejects_fence_without_copy() {
        let mut g = FakeGpu::new();
        let skip = g.sdma_skips_copies.clone();
        let layout = RingLayout::new(0x800_0000, MC_BASE);
        let vms = [
            vm(1, 0x1100_0000, 0x1104_0000),
            vm(2, 0x1108_0000, 0x110c_0000),
        ];
        let host1 = g.host_mem(HOST1, (2 * BLOCK) as usize);
        let host2 = g.host_mem(HOST2, (2 * BLOCK) as usize);
        let fence = g.host_mem(FENCE, 4096);
        let gart = GartLayout::new(0x820_0000, MC_BASE, FENCE).unwrap();
        gart::enable(&mut g, &gart).unwrap();
        let error = super::probe_isolation(
            &mut g,
            &layout,
            &vms,
            [MC_BASE + 0x1110_0000, MC_BASE + 0x1111_0000],
            [&host1, &host2],
            GART_START,
            &fence,
            &mut |line| {
                if line == "S: leer VMID2 tras remapear VMID1" {
                    skip.set(true);
                }
            },
        )
        .unwrap_err();
        assert!(error.contains("salida distinta"), "{error}");
    }

    #[test]
    fn scratch_over_guard_is_rejected_before_running() {
        let mut g = FakeGpu::new();
        let layout = RingLayout::new(0x800_0000, MC_BASE);
        let vms = [
            vm(1, 0x1100_0000, 0x1104_0000),
            vm(2, 0x1108_0000, 0x110c_0000),
        ];
        let host1 = g.host_mem(HOST1, (2 * BLOCK) as usize);
        let host2 = g.host_mem(HOST2, (2 * BLOCK) as usize);
        let fence = g.host_mem(FENCE, 4096);
        let gart = GartLayout::new(0x820_0000, MC_BASE, FENCE).unwrap();
        gart::enable(&mut g, &gart).unwrap();
        let error = super::probe_isolation(
            &mut g,
            &layout,
            &vms,
            [MC_BASE + 0x1110_0000, MC_BASE + 0x1123_0000],
            [&host1, &host2],
            GART_START,
            &fence,
            &mut |_| {},
        )
        .unwrap_err();
        assert!(error.contains("solapados"), "{error}");
    }

    #[test]
    fn same_va_uses_distinct_buffers_and_vmid1_remap_preserves_vmid2() {
        let mut g = FakeGpu::new();
        let layout = RingLayout::new(0x800_0000, MC_BASE);
        let vms = [
            vm(1, 0x1100_0000, 0x1104_0000),
            vm(2, 0x1108_0000, 0x110c_0000),
        ];
        let host1 = g.host_mem(HOST1, (2 * BLOCK) as usize);
        let host2 = g.host_mem(HOST2, (2 * BLOCK) as usize);
        let fence = g.host_mem(FENCE, 4096);
        let gart = GartLayout::new(0x820_0000, MC_BASE, FENCE).unwrap();
        gart::enable(&mut g, &gart).unwrap();
        let report = super::probe_isolation(
            &mut g,
            &layout,
            &vms,
            [MC_BASE + 0x1110_0000, MC_BASE + 0x1111_0000],
            [&host1, &host2],
            GART_START,
            &fence,
            &mut |_| {},
        )
        .unwrap();
        assert_eq!(report.fault, 0);
        assert_eq!(report.checked, 8 * BLOCK / 4);
        assert_ne!(report.first_mc, report.second_mc);
        assert_eq!(g.vram.get(&0x1123_0000), Some(&0xcafe_dead));
        for i in 0..BLOCK / 4 {
            assert_eq!(
                host1.read32((BLOCK + i * 4) as usize),
                0x3330_0000 ^ i as u32
            );
            assert_eq!(
                host2.read32((BLOCK + i * 4) as usize),
                0x2220_0000 ^ i as u32
            );
            assert_eq!(host1.read32(i as usize * 4), 0x1110_0000 ^ i as u32);
            assert_eq!(host2.read32(i as usize * 4), 0x2220_0000 ^ i as u32);
            assert_eq!(
                g.vram.get(&(0x1120_0000 + i * 4)),
                Some(&(0x1110_0000 ^ i as u32))
            );
            assert_eq!(
                g.vram.get(&(0x1121_0000 + i * 4)),
                Some(&(0x2220_0000 ^ i as u32))
            );
            assert_eq!(
                g.vram.get(&(0x1122_0000 + i * 4)),
                Some(&(0x3330_0000 ^ i as u32))
            );
        }
        assert_eq!(fence.read32(0), 0x74);
        assert_eq!(fence.read32(4), 0x73);
        // VA_IB es la página 64 de la ventana. Su IB de 64 B no debe mapear
        // las quince páginas siguientes ni invadir el scratch del otro VMID.
        let at = 0x1104_0000 + 65 * 8;
        let next_ib_pte = u64::from(g.vram.get(&at).copied().unwrap_or(0))
            | u64::from(g.vram.get(&(at + 4)).copied().unwrap_or(0)) << 32;
        assert_eq!(next_ib_pte, 0, "el IB debe ocupar una sola PTE");
    }

    #[test]
    fn tlb_vmid2_stale_preserved_then_invalidated_and_noninterfering() {
        let mut g = FakeGpu::new();
        let layout = RingLayout::new(0x800_0000, MC_BASE);
        let vms = [
            vm(1, 0x1100_0000, 0x1104_0000),
            vm(2, 0x1108_0000, 0x110c_0000),
        ];
        let host1 = g.host_mem(HOST1, (2 * BLOCK) as usize);
        let host2 = g.host_mem(HOST2, (2 * BLOCK) as usize);
        let fence = g.host_mem(FENCE, 4096);
        let gart = GartLayout::new(0x820_0000, MC_BASE, FENCE).unwrap();
        gart::enable(&mut g, &gart).unwrap();
        let report = super::probe_tlb_preservation(
            &mut g,
            &layout,
            &vms,
            [MC_BASE + 0x1110_0000, MC_BASE + 0x1111_0000],
            [&host1, &host2],
            GART_START,
            &fence,
            &mut |_| {},
        )
        .unwrap();
        assert_eq!(report.fault, 0, "sin fault VM");
        assert_eq!(report.stale_read, 0x2220_0000, "stale: TLB preservada leyó OLD");
        assert_eq!(report.fresh_read, 0x3330_0000, "fresh: tras invalidar leyó NEW");
        assert_ne!(report.old_mc, report.new_mc, "OLD y NEW son respaldos distintos");
    }

    #[test]
    fn tlb_that_ignores_vmid_cannot_pass_preservation() {
        // Control negativo: si la TLB indexa solo por VA (pierde el VMID), la
        // invalidación dirigida a VMID2 no borra la entrada compartida y la
        // re-lectura "fresh" sigue dando OLD. La etapa debe fallar.
        let mut g = FakeGpu::new();
        g.tlb_ignores_vmid = true;
        let layout = RingLayout::new(0x800_0000, MC_BASE);
        let vms = [
            vm(1, 0x1100_0000, 0x1104_0000),
            vm(2, 0x1108_0000, 0x110c_0000),
        ];
        let host1 = g.host_mem(HOST1, (2 * BLOCK) as usize);
        let host2 = g.host_mem(HOST2, (2 * BLOCK) as usize);
        let fence = g.host_mem(FENCE, 4096);
        let gart = GartLayout::new(0x820_0000, MC_BASE, FENCE).unwrap();
        gart::enable(&mut g, &gart).unwrap();
        let error = super::probe_tlb_preservation(
            &mut g,
            &layout,
            &vms,
            [MC_BASE + 0x1110_0000, MC_BASE + 0x1111_0000],
            [&host1, &host2],
            GART_START,
            &fence,
            &mut |_| {},
        )
        .unwrap_err();
        assert!(error.contains("tras invalidar VMID2"), "{error}");
    }
}
