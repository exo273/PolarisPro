// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 5, etapa T: barrido de los quince contextos VMID 1-15 de GMC8.
//!
//! Cada contexto recibe su propio directorio, tabla, scratch y página host. El
//! mismo IB SDMA indirecto debe escribir únicamente en la página de ese VMID;
//! después de cada sonda se comprueban las quince páginas, así una traducción
//! cruzada o un banco de registros equivocado queda detectado de inmediato.

use polaris_atombios::atom::Card;
use polaris_pro_core::vm::{Vm, PD_BYTES, PT_BYTES};

use crate::gart::{self, GartLayout, GART_START};
use crate::rings::{HostMem, RingLayout};
use crate::vm_context;

/// Contextos de usuario de GMC8 (VMID 0 es la GART del kernel).
pub const CONTEXTS: usize = 15;
/// PD (256 KiB) + PT (8 KiB) + scratch (dos páginas), por contexto.
pub const STRIDE: u64 = 0x44000;
const VA: u64 = 0x1_0000_0000;
const GUARD: u32 = 0xcafe_dead;
const SIGNATURE: u32 = 0xdead_beef;

#[derive(Debug)]
pub struct SweepReport {
    pub contexts: u32,
    pub checked: u32,
    pub fault: u32,
}

/// Barrido VMID 1-15 con tablas consecutivas a partir de `tables_base_mc`.
/// `targets[i]` es la página host del VMID `i + 1`. La fence de cada sonda va
/// por GART/VMID0 a esa misma página, remapeada antes de cada iteración.
pub fn probe_sweep(
    c: &mut dyn Card,
    layout: &RingLayout,
    tables_base_mc: u64,
    targets: [&dyn HostMem; CONTEXTS],
    gart_table_vram: u64,
    step: &mut dyn FnMut(&str),
) -> Result<SweepReport, String> {
    let fb = layout.mc_base;
    let bytes = STRIDE * CONTEXTS as u64;
    if tables_base_mc < fb
        || !tables_base_mc.is_multiple_of(0x1000)
        || tables_base_mc
            .checked_add(bytes)
            .is_none_or(|end| end > fb + (8 << 30))
    {
        return Err("T: región de tablas fuera de VRAM o desalineada".into());
    }
    for (i, target) in targets.iter().enumerate() {
        if target.len() < 4096 || !target.bus_addr().is_multiple_of(4096) {
            return Err(format!("T: página host inválida para VMID{}", i + 1));
        }
        if targets[..i]
            .iter()
            .any(|other| other.bus_addr() == target.bus_addr())
        {
            return Err(format!("T: VMID{} comparte página host con otro", i + 1));
        }
    }
    for target in targets {
        target.write32(0, GUARD);
        target.write32(4, GUARD);
        target.write32(8, 0);
        target.write32(12, 0);
    }
    let mut checked = 0;
    for (index, target) in targets.into_iter().enumerate() {
        let vmid = (index + 1) as u32;
        let base = tables_base_mc + index as u64 * STRIDE;
        let vm = Vm::with_tables(vmid, base, base + PD_BYTES, VA, 1)
            .map_err(|e| format!("T VMID{vmid}: layout {e:?}"))?;
        let scratch = base + PD_BYTES + PT_BYTES;
        step(&format!("T: sonda VMID{vmid} de 15"));
        let gart = GartLayout::new(gart_table_vram, fb, target.bus_addr())
            .map_err(|e| format!("T VMID{vmid}: GART {e:?}"))?;
        gart::enable(c, &gart).map_err(|e| format!("T VMID{vmid}: GART {e:?}"))?;
        let mut log = String::new();
        let result = vm_context::probe_sdma(
            c,
            layout,
            &vm,
            scratch,
            target,
            GART_START + 8,
            &mut log,
            step,
        );
        gart::disable(c);
        if let Err(error) = result {
            return Err(format!("T VMID{vmid}: {error}; {log}"));
        }
        // La página propia ya quedó validada por la sonda. Las otras catorce
        // deben conservar su estado: firma en las anteriores, guarda en las que
        // todavía no se ejecutan. Así se detecta cualquier escritura cruzada.
        for (other, page) in targets.iter().enumerate() {
            let got = page.read32(0);
            let want = if other <= index { SIGNATURE } else { GUARD };
            if got != want {
                return Err(format!(
                    "T VMID{vmid}: página de VMID{} contiene {got:#x}, esperaba {want:#x}",
                    other + 1
                ));
            }
            checked += 1;
        }
    }
    Ok(SweepReport {
        contexts: CONTEXTS as u32,
        checked,
        fault: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_gpu::{FakeGpu, MC_BASE};

    const TABLES: u64 = MC_BASE + 0x1200_0000;

    fn fixture() -> (FakeGpu, RingLayout, Vec<crate::fake_gpu::FakeHost>) {
        let g = FakeGpu::new();
        let layout = RingLayout::new(0x800_0000, MC_BASE);
        let targets = (0..CONTEXTS)
            .map(|i| g.host_mem(0x4080_0000 + i as u64 * 0x1000, 4096))
            .collect();
        (g, layout, targets)
    }

    #[test]
    fn all_fifteen_vmids_write_only_their_own_page() {
        let (mut g, layout, targets) = fixture();
        let refs: [&dyn HostMem; CONTEXTS] = std::array::from_fn(|i| &targets[i] as &dyn HostMem);
        let report =
            super::probe_sweep(&mut g, &layout, TABLES, refs, 0x820_0000, &mut |_| {}).unwrap();
        assert_eq!(report.contexts, 15);
        assert_eq!(report.checked, 15 * 15);
        assert_eq!(report.fault, 0);
        for target in &targets {
            assert_eq!(target.read32(0), SIGNATURE);
            assert_eq!(target.read32(4), GUARD);
            assert_eq!(target.read32(8), 0x51);
            assert_eq!(target.read32(12), 0x50);
        }
        assert_eq!(
            g.reg(polaris_regs::gmc_8_1::mm::VM_CONTEXT0_CNTL) & 1,
            0,
            "la GART queda deshabilitada al terminar"
        );
        assert_eq!(
            g.reg(polaris_regs::gmc_8_1::mm::VM_CONTEXT1_CNTL),
            0,
            "el contexto de usuario queda apagado"
        );
    }

    #[test]
    fn tlb_that_ignores_vmid_cannot_pass_the_cross_checks() {
        let (mut g, layout, targets) = fixture();
        g.tlb_ignores_vmid = true;
        let refs: [&dyn HostMem; CONTEXTS] = std::array::from_fn(|i| &targets[i] as &dyn HostMem);
        let error =
            super::probe_sweep(&mut g, &layout, TABLES, refs, 0x820_0000, &mut |_| {}).unwrap_err();
        assert!(error.contains("T VMID2"), "{error}");
        assert_eq!(targets[0].read32(0), SIGNATURE);
        assert_eq!(targets[1].read32(0), GUARD);
        assert_eq!(g.reg(polaris_regs::gmc_8_1::mm::VM_CONTEXT0_CNTL) & 1, 0);
    }

    #[test]
    fn shared_host_pages_are_rejected_before_touching_hardware() {
        let (mut g, layout, targets) = fixture();
        let alias = g.host_mem(0x4080_0000, 4096);
        let mut refs: [&dyn HostMem; CONTEXTS] =
            std::array::from_fn(|i| &targets[i] as &dyn HostMem);
        refs[7] = &alias;
        let error =
            super::probe_sweep(&mut g, &layout, TABLES, refs, 0x820_0000, &mut |_| {}).unwrap_err();
        assert!(error.contains("comparte página host"), "{error}");
        assert_eq!(g.reg(polaris_regs::gmc_8_1::mm::VM_CONTEXT1_CNTL), 0);
    }

    #[test]
    fn engine_failure_is_reported_and_gart_is_disabled() {
        let (mut g, layout, targets) = fixture();
        g.engines_run = false;
        let refs: [&dyn HostMem; CONTEXTS] = std::array::from_fn(|i| &targets[i] as &dyn HostMem);
        let error =
            super::probe_sweep(&mut g, &layout, TABLES, refs, 0x820_0000, &mut |_| {}).unwrap_err();
        assert!(error.contains("T VMID1"), "{error}");
        assert_eq!(g.reg(polaris_regs::gmc_8_1::mm::VM_CONTEXT0_CNTL) & 1, 0);
        assert_eq!(g.reg(polaris_regs::gmc_8_1::mm::VM_CONTEXT1_CNTL), 0);
    }
}
