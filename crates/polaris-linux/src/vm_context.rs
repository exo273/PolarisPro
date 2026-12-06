// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Pruebas de la fase 5: configuración del contexto VMID 1 de GMC8.

use polaris_atombios::atom::Card;
use polaris_pm4::{sdma, Stream};
use polaris_pro_core::vm::{Access, Backing, Vm, Write, PAGE, PD_BYTES};
use polaris_regs::gmc_8_1::{fields as f, mm as m};
use polaris_regs::oss_3_0::{fields as sf, mm as o};

use crate::rings::{self, HostMem, RingLayout, RING_BYTES};
use crate::smu_load::{flush_hdp, wait_for, Vram, TIMEOUT_US};

pub fn enable(c: &mut dyn Card, vm: &Vm, dummy_page_mc: u64) -> Result<(), &'static str> {
    if !(1..16).contains(&vm.vmid)
        || dummy_page_mc & 0xfff != 0
        || dummy_page_mc >> 40 != 0
        || vm.pd_mc & 0xfff != 0
        || vm.pd_mc >> 40 != 0
    {
        return Err("VMID o página dummy inválidos");
    }
    // GMC8 comparte START/END/CNTL entre los contextos 1-15. Se programa el
    // directorio por VMID, nunca la tabla plana de VMID0.
    let base = if vm.vmid < 8 {
        m::VM_CONTEXT0_PAGE_TABLE_BASE_ADDR + vm.vmid
    } else {
        m::VM_CONTEXT8_PAGE_TABLE_BASE_ADDR + vm.vmid - 8
    };
    c.reg_write(m::VM_CONTEXT1_PAGE_TABLE_START_ADDR, 0);
    c.reg_write(
        m::VM_CONTEXT1_PAGE_TABLE_END_ADDR,
        (polaris_pro_core::vm::MAX_PFN - 1) as u32,
    );
    c.reg_write(
        m::VM_CONTEXT1_PROTECTION_FAULT_DEFAULT_ADDR,
        (dummy_page_mc >> 12) as u32,
    );
    c.reg_write(m::VM_CONTEXT1_CNTL2, 4);
    // `gmc_v8_0_gart_enable` deja activado el bit de identidad, pero también
    // anula la apertura en la que ese modo es efectivo. Para usar el directorio
    // recién programado deben quedar ambas aperturas y su offset en cero; si
    // sólo se cambia el bit, una apertura heredada podría seguir capturando la
    // VA del IB/destino antes de consultar la tabla.
    let l2 = c.reg_read(m::VM_L2_CNTL);
    c.reg_write(
        m::VM_L2_CNTL,
        f::VM_L2_CNTL::CONTEXT1_IDENTITY_ACCESS_MODE.set(l2, 1),
    );
    c.reg_write(m::VM_L2_CONTEXT1_IDENTITY_APERTURE_LOW_ADDR, 0);
    c.reg_write(m::VM_L2_CONTEXT1_IDENTITY_APERTURE_HIGH_ADDR, 0);
    c.reg_write(m::VM_L2_CONTEXT_IDENTITY_PHYSICAL_OFFSET, 0);
    c.reg_write(base, (vm.pd_mc >> 12) as u32);
    let ctrl = c.reg_read(m::VM_CONTEXT1_CNTL);
    let ctrl = f::VM_CONTEXT1_CNTL::ENABLE_CONTEXT.set(ctrl, 1);
    let ctrl = f::VM_CONTEXT1_CNTL::PAGE_TABLE_DEPTH.set(ctrl, 1);
    let ctrl = f::VM_CONTEXT1_CNTL::PAGE_TABLE_BLOCK_SIZE.set(ctrl, 1);
    let ctrl = f::VM_CONTEXT1_CNTL::RANGE_PROTECTION_FAULT_ENABLE_DEFAULT.set(ctrl, 1);
    let ctrl = f::VM_CONTEXT1_CNTL::DUMMY_PAGE_PROTECTION_FAULT_ENABLE_DEFAULT.set(ctrl, 1);
    let ctrl = f::VM_CONTEXT1_CNTL::PDE0_PROTECTION_FAULT_ENABLE_DEFAULT.set(ctrl, 1);
    let ctrl = f::VM_CONTEXT1_CNTL::VALID_PROTECTION_FAULT_ENABLE_DEFAULT.set(ctrl, 1);
    let ctrl = f::VM_CONTEXT1_CNTL::READ_PROTECTION_FAULT_ENABLE_DEFAULT.set(ctrl, 1);
    let ctrl = f::VM_CONTEXT1_CNTL::WRITE_PROTECTION_FAULT_ENABLE_DEFAULT.set(ctrl, 1);
    let ctrl = f::VM_CONTEXT1_CNTL::EXECUTE_PROTECTION_FAULT_ENABLE_DEFAULT.set(ctrl, 1);
    c.reg_write(m::VM_CONTEXT1_CNTL, ctrl);
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1 << vm.vmid);
    Ok(())
}

/// Escribe las 64 bits de una entrada de tabla mediante MM_INDEX/MM_DATA.
pub(crate) fn write_entry(vram: &mut Vram, c: &mut dyn Card, w: Write, fb: u64) {
    let off = w.at_mc - fb;
    vram.write32(c, off, w.value as u32);
    vram.write32(c, off + 4, (w.value >> 32) as u32);
}

/// VMID1: un IB SDMA escribe por VA en una página del host (VFIO IOVA), no por
/// GART/VMID0. El anillo, las tablas y el IB se escriben por sus direcciones MC.
/// En todo fallo se detiene SDMA y se deshabilita el contexto antes de desmapear
/// la memoria host, incluso si el fence llegó pero el dato no apareció.
#[allow(clippy::too_many_arguments)]
pub fn probe_sdma(
    c: &mut dyn Card,
    layout: &RingLayout,
    vm: &Vm,
    scratch_mc: u64,
    target: &dyn HostMem,
    fence_va: u64,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> Result<(), String> {
    use std::fmt::Write as _;
    const VA: u64 = 0x1_0000_0000;
    const SIGNATURE: u32 = 0xdead_beef;
    const GUARD: u32 = 0xcafe_dead;
    if vm.vmid != 1
        || target.len() < PAGE as usize
        || !target.bus_addr().is_multiple_of(PAGE)
        || !scratch_mc.is_multiple_of(PAGE)
        || fence_va & 3 != 0
        || fence_va >= (1 << 40)
        || vm.window().0 > VA
        || vm.window().1 < VA + 2 * PAGE
    {
        return Err("VMID1: layout o IOVA inválidos".into());
    }
    let fb = layout.mc_base;
    let all_end = vm
        .pt_mc
        .checked_add(vm.table_bytes())
        .ok_or("desborde de tablas")?;
    let in_vram = |start: u64, bytes: u64| {
        start >= fb
            && start
                .checked_add(bytes)
                .is_some_and(|end| end <= fb + (8 << 30))
    };
    if !in_vram(vm.pd_mc, PD_BYTES)
        || !in_vram(vm.pt_mc, vm.table_bytes())
        || !in_vram(scratch_mc, 2 * PAGE)
        || (scratch_mc < vm.pd_mc + PD_BYTES && vm.pd_mc < scratch_mc + 2 * PAGE)
        || (scratch_mc < all_end && vm.pt_mc < scratch_mc + 2 * PAGE)
        || (scratch_mc < layout.mc(layout.end)
            && layout.mc(layout.sdma_ring) < scratch_mc + 2 * PAGE)
    {
        return Err("VMID1: tablas/scratch fuera de VRAM o solapados".into());
    }
    step("VMID1: inicializar directorio, tabla y página dummy");
    let mut vram = Vram::new();
    for off in (0..PD_BYTES).step_by(4) {
        vram.write32(c, vm.pd_mc - fb + off, 0);
    }
    for off in (0..vm.table_bytes()).step_by(4) {
        vram.write32(c, vm.pt_mc - fb + off, 0);
    }
    vram.write32(c, scratch_mc - fb, 0);
    let mut entries = [Write { at_mc: 0, value: 0 }; 16];
    let n = vm
        .init_directory(&mut entries)
        .map_err(|e| format!("directorio: {e:?}"))?;
    for w in entries[..n].iter().copied() {
        write_entry(&mut vram, c, w, fb);
    }
    // El INDIRECT de SDMA v3 recibe una VA del VMID, no una dirección MC: el
    // hardware también traduce la lectura del IB. Se dejan el IB y el destino en
    // PTEs separadas para que un fallo de lectura del IB no se confunda con uno
    // de la escritura.
    const IB_VA: u64 = VA + PAGE;
    const IB_DWORDS: u32 = 16;
    for (what, va, backing, access) in [
        (
            "destino",
            VA,
            Backing::System {
                bus: target.bus_addr(),
            },
            Access::RW,
        ),
        (
            "IB",
            IB_VA,
            Backing::Vram {
                mc: scratch_mc + PAGE,
            },
            Access {
                read: true,
                write: false,
                execute: true,
            },
        ),
    ] {
        let n = vm
            .map(va, PAGE, backing, access, &mut entries)
            .map_err(|e| format!("map {what}: {e:?}"))?;
        if n != 1 {
            return Err(format!("VMID1: esperaba una PTE para {what}"));
        }
        write_entry(&mut vram, c, entries[0], fb);
    }
    target.write32(0, GUARD);
    target.write32(4, GUARD);
    target.write32(8, 0);
    target.write32(12, 0);
    step("VMID1: configurar traducción y preparar SDMA");
    flush_hdp(c);
    enable(c, vm, scratch_mc).map_err(str::to_owned)?;
    let result = (|| {
        let mut ib = [sdma::RING_NOP; IB_DWORDS as usize];
        let mut ib_stream = Stream::new(&mut ib);
        sdma::write_linear(&mut ib_stream, VA, &[SIGNATURE]).map_err(|_| "IB lleno")?;
        let ib_off = scratch_mc - fb + PAGE;
        let ring_off = layout.sdma_ring;
        // Guardar el IB en una página distinta; la primera página es el destino
        // de fallos y permanece vacía. La VA IB_VA apunta a esta misma página.
        for (i, dw) in ib.into_iter().enumerate() {
            vram.write32(c, ib_off + i as u64 * 4, dw);
        }
        for i in 0..RING_BYTES / 4 {
            vram.write32(c, ring_off + 4 * i, sdma::RING_NOP);
        }
        vram.write32(c, layout.wb, 0);
        vram.write32(c, layout.wb + 96, 0);
        rings::sdma_start(c, layout, 0, false, false, step);
        let mut ring = [sdma::RING_NOP; 32];
        let mut s = Stream::new(&mut ring);
        // FENCE previo VMID0: si llega pero el posterior no, el anillo se
        // detuvo al traer/ejecutar el IB de VMID1. Si ambos llegan y falta la
        // firma, el IB se ejecutó y falló la traducción del destino host.
        sdma::fence(&mut s, fence_va + 4, 0x50, false).map_err(|_| "anillo lleno")?;
        // sdma_v3_0_ring_emit_ib: el IB debe terminar en frontera de 8 dwords.
        // El FENCE (con su NOP de workaround) ocupa 7: tres NOP dejan el
        // INDIRECT en el dword 10 y su final en el 16.
        s.emit(&[sdma::RING_NOP; 3]).map_err(|_| "anillo lleno")?;
        sdma::indirect(&mut s, 1, IB_VA, IB_DWORDS).map_err(|_| "anillo lleno")?;
        // FENCE VMID0 por GART hacia una palabra separada de la misma página
        // host. Así el fence del anillo y el dato del IB se comprueban sin
        // depender de lecturas VRAM después de un posible fallo VMID1.
        sdma::fence(&mut s, fence_va, 0x51, false).map_err(|_| "anillo lleno")?;
        // SDMA3 tiene align_mask=0xf: el WPTR se publica en bloques de 16
        // dwords (`amdgpu_ring_commit`). Un WPTR de 24 dwords deja el anillo
        // sin consumir; el resto del búfer ya está relleno con NOP.
        debug_assert_eq!(ring.len() % 16, 0);
        for (i, dw) in ring.into_iter().enumerate() {
            vram.write32(c, ring_off + i as u64 * 4, dw);
        }
        flush_hdp(c);
        step("VMID1: publicar IB por WPTR y sondear host/fence");
        let halted = c.reg_read(o::SDMA0_F32_CNTL);
        c.reg_write(o::SDMA0_F32_CNTL, sf::SDMA0_F32_CNTL::HALT.set(halted, 0));
        c.reg_write(o::SDMA0_GFX_RB_WPTR, ring.len() as u32 * 4);
        // Todo el sondeo posterior es memoria host (coherente) y registros.
        let elapsed = wait_for(c, TIMEOUT_US, |c| {
            target.read32(0) == SIGNATURE
                && target.read32(8) == 0x51
                && c.reg_read(o::SDMA0_GFX_RB_RPTR) == c.reg_read(o::SDMA0_GFX_RB_WPTR)
        });
        let seen = target.read32(0);
        let guard = target.read32(4);
        let fence = target.read32(8);
        let pre = target.read32(12);
        // Persistir los datos host antes de tocar registros de fallo: si una
        // lectura MMIO posterior bloquea la corrida, el diagnóstico base queda
        // igualmente en post-real-pasos.txt.
        step(&format!(
            "VMID1: sondeo terminado: host {seen:#x}, guarda {guard:#x}, pre {pre:#x}, fence {fence:#x}, espera {elapsed:?}"
        ));
        if seen != SIGNATURE || guard != GUARD || fence != 0x51 || pre != 0x50 {
            // Primero los registros del anillo: distinguen un SDMA que no arrancó
            // (RPTR/WPTR quietos) de uno que consumió y quedó detenido en la
            // traducción. Cada lectura queda registrada antes de ejecutarse por
            // si el acceso MMIO no completa.
            let regs = [
                ("SDMA0_GFX_RB_CNTL", o::SDMA0_GFX_RB_CNTL),
                ("SDMA0_GFX_RB_BASE", o::SDMA0_GFX_RB_BASE),
                ("SDMA0_GFX_RB_BASE_HI", o::SDMA0_GFX_RB_BASE_HI),
                ("SDMA0_GFX_RB_RPTR", o::SDMA0_GFX_RB_RPTR),
                ("SDMA0_GFX_RB_WPTR", o::SDMA0_GFX_RB_WPTR),
                ("SDMA0_F32_CNTL", o::SDMA0_F32_CNTL),
                ("SDMA0_GFX_IB_CNTL", o::SDMA0_GFX_IB_CNTL),
                ("VM_CONTEXT0_CNTL", m::VM_CONTEXT0_CNTL),
                ("VM_CONTEXT1_CNTL", m::VM_CONTEXT1_CNTL),
                (
                    "VM_CONTEXT0_PROTECTION_FAULT_STATUS",
                    m::VM_CONTEXT0_PROTECTION_FAULT_STATUS,
                ),
                (
                    "VM_CONTEXT0_PROTECTION_FAULT_ADDR",
                    m::VM_CONTEXT0_PROTECTION_FAULT_ADDR,
                ),
                (
                    "VM_CONTEXT1_PROTECTION_FAULT_STATUS",
                    m::VM_CONTEXT1_PROTECTION_FAULT_STATUS,
                ),
                (
                    "VM_CONTEXT1_PROTECTION_FAULT_ADDR",
                    m::VM_CONTEXT1_PROTECTION_FAULT_ADDR,
                ),
                ("VM_L2_CNTL", m::VM_L2_CNTL),
                ("SRBM_STATUS", o::SRBM_STATUS),
            ];
            for (name, reg) in regs {
                step(&format!("VMID1: leyendo {name}"));
                let value = c.reg_read(reg);
                step(&format!("VMID1: {name} {value:#010x}"));
                let _ = writeln!(log, "VMID1 diag: {name} {value:#010x}");
            }
            let msg = format!(
                "VMID1: escritura/fence no verificados (host {seen:#x}, guarda {guard:#x}, pre {pre:#x}, fence {fence:#x})"
            );
            let _ = writeln!(log, "{msg}");
            step(&msg);
            return Err(msg);
        }
        let fault = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
        step("VMID1: leído VM_CONTEXT1_PROTECTION_FAULT_STATUS");
        let fault_addr = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_ADDR);
        step("VMID1: leído VM_CONTEXT1_PROTECTION_FAULT_ADDR");
        let fault_client = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_MCCLIENT);
        step("VMID1: leído VM_CONTEXT1_PROTECTION_FAULT_MCCLIENT");
        let rptr = c.reg_read(o::SDMA0_GFX_RB_RPTR);
        let wptr = c.reg_read(o::SDMA0_GFX_RB_WPTR);
        step(&format!(
            "VMID1: diagnóstico: RPTR {rptr:#x}, WPTR {wptr:#x}, fault {fault:#x}, fault_addr {fault_addr:#x}, cliente {fault_client:#x}"
        ));
        let _ = writeln!(log, "VMID1: host {seen:#x}, guarda {guard:#x}, fence {fence:#x}, RPTR {rptr:#x}, WPTR {wptr:#x}, fault {fault:#x}, fault_addr {fault_addr:#x}, cliente {fault_client:#x}, espera {elapsed:?}");
        if elapsed.is_none()
            || seen != SIGNATURE
            || fence != 0x51
            || pre != 0x50
            || guard != GUARD
            || fault != 0
            || rptr != wptr
        {
            return Err(
                "VMID1: sin escritura/fence verificado, fallo de VM o anillo no drenado".into(),
            );
        }
        Ok(())
    })();
    rings::sdma_halt_write_only(c);
    step("VMID1: SDMA detenido tras el sondeo");
    c.reg_write(m::VM_CONTEXT1_CNTL, 0);
    step("VMID1: contexto deshabilitado");
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1 << vm.vmid);
    step("VMID1: invalidación final solicitada");
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_gpu::{FakeGpu, MC_BASE};
    use polaris_pro_core::vm::{PAGE, PD_BYTES};
    use polaris_regs::gmc_8_1::fields::VM_CONTEXT1_CNTL as f;

    #[test]
    fn vmid1_programs_two_level_translation_without_touching_vmid0() {
        use polaris_atombios::atom::Card;
        use polaris_regs::gmc_8_1::fields as gf;
        let mut g = FakeGpu::new();
        let vm = Vm::with_tables(
            1,
            MC_BASE + 0x1100_0000,
            MC_BASE + 0x1100_0000 + PD_BYTES,
            0x1_0000_0000,
            2,
        )
        .unwrap();
        let context0 = g.reg(m::VM_CONTEXT0_CNTL);
        let l2 = gf::VM_L2_CNTL::CONTEXT1_IDENTITY_ACCESS_MODE.set(g.reg(m::VM_L2_CNTL), 0);
        g.reg_write(m::VM_L2_CNTL, l2);
        g.reg_write(m::VM_L2_CONTEXT1_IDENTITY_APERTURE_LOW_ADDR, 0x123);
        enable(&mut g, &vm, MC_BASE + 0x1105_0000).unwrap();
        assert_eq!(g.reg(m::VM_CONTEXT0_CNTL), context0);
        assert_eq!(
            gf::VM_L2_CNTL::CONTEXT1_IDENTITY_ACCESS_MODE.get(g.reg(m::VM_L2_CNTL)),
            1
        );
        assert_eq!(g.reg(m::VM_L2_CONTEXT1_IDENTITY_APERTURE_LOW_ADDR), 0);
        assert_eq!(g.reg(m::VM_L2_CONTEXT1_IDENTITY_APERTURE_HIGH_ADDR), 0);
        assert_eq!(g.reg(m::VM_L2_CONTEXT_IDENTITY_PHYSICAL_OFFSET), 0);
        assert_eq!(
            g.reg(m::VM_CONTEXT1_PAGE_TABLE_BASE_ADDR),
            (vm.pd_mc >> 12) as u32
        );
        assert_eq!(g.reg(m::VM_CONTEXT1_PAGE_TABLE_START_ADDR), 0);
        assert_eq!(
            g.reg(m::VM_CONTEXT1_PAGE_TABLE_END_ADDR),
            (128u64 << 30 >> 12) as u32 - 1
        );
        let ctrl = g.reg(m::VM_CONTEXT1_CNTL);
        assert_eq!(f::ENABLE_CONTEXT.get(ctrl), 1);
        assert_eq!(f::PAGE_TABLE_DEPTH.get(ctrl), 1);
        assert_eq!(f::PAGE_TABLE_BLOCK_SIZE.get(ctrl), 1);
        assert_eq!(g.reg(m::VM_INVALIDATE_REQUEST), 1 << 1);
        assert_eq!(
            g.reg(m::VM_CONTEXT1_PROTECTION_FAULT_DEFAULT_ADDR),
            ((MC_BASE + 0x1105_0000) >> 12) as u32
        );
        let _ = PAGE;
    }

    #[test]
    fn vmid1_sdma_indirect_writes_host_through_page_table() {
        use crate::gart::{self, GartLayout, GART_START};
        use crate::rings::{HostMem, RingLayout};
        let mut g = FakeGpu::new();
        let host = g.host_mem(0x4000_0000, 4096);
        let layout = RingLayout::new(0x800_0000, MC_BASE);
        let vm = Vm::with_tables(
            1,
            MC_BASE + 0x1100_0000,
            MC_BASE + 0x1104_0000,
            0x1_0000_0000,
            1,
        )
        .unwrap();
        // K deja activo el modo identidad heredado del GART de arranque.
        let gart = GartLayout::new(0x820_0000, MC_BASE, 0x4000_0000).unwrap();
        gart::enable(&mut g, &gart).unwrap();
        assert_eq!(
            polaris_regs::gmc_8_1::fields::VM_L2_CNTL::CONTEXT1_IDENTITY_ACCESS_MODE
                .get(g.reg(m::VM_L2_CNTL)),
            1
        );
        let mut log = String::new();
        let result = probe_sdma(
            &mut g,
            &layout,
            &vm,
            MC_BASE + 0x1104_4000,
            &host,
            GART_START + 8,
            &mut log,
            &mut |_| {},
        );
        assert!(result.is_ok(), "{result:?}; {log}");
        assert_eq!(
            polaris_regs::gmc_8_1::fields::VM_L2_CNTL::CONTEXT1_IDENTITY_ACCESS_MODE
                .get(g.reg(m::VM_L2_CNTL)),
            1
        );
        assert_eq!(g.reg(m::VM_L2_CONTEXT1_IDENTITY_APERTURE_LOW_ADDR), 0);
        assert_eq!(g.reg(m::VM_L2_CONTEXT1_IDENTITY_APERTURE_HIGH_ADDR), 0);
        assert_eq!(g.reg(m::VM_L2_CONTEXT_IDENTITY_PHYSICAL_OFFSET), 0);
        assert_eq!(host.read32(0), 0xdead_beef);
        assert_eq!(host.read32(4), 0xcafe_dead);
        assert_eq!(host.read32(8), 0x51);
        assert_eq!(host.read32(12), 0x50);
    }

    #[test]
    fn vmid1_sdma_fails_without_engine() {
        use crate::rings::RingLayout;
        let mut g = FakeGpu::new();
        g.engines_run = false;
        let host = g.host_mem(0x4000_0000, 4096);
        let layout = RingLayout::new(0x800_0000, MC_BASE);
        let vm = Vm::with_tables(
            1,
            MC_BASE + 0x1100_0000,
            MC_BASE + 0x1104_0000,
            0x1_0000_0000,
            1,
        )
        .unwrap();
        let mut log = String::new();
        assert!(probe_sdma(
            &mut g,
            &layout,
            &vm,
            MC_BASE + 0x1104_4000,
            &host,
            0x1000,
            &mut log,
            &mut |_| {}
        )
        .is_err());
    }
}
