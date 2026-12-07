// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 5, etapa X: fallos de VM y páginas no residentes en GMC8.
//!
//! GFX8 no tiene retry faults: con `*_PROTECTION_FAULT_ENABLE_DEFAULT` (lo que
//! deja `gmc_v8_0_gart_enable` con `vm_fault_stop=0`) un acceso a una página no
//! residente o sin permiso se desvía a la página dummy
//! (`VM_CONTEXT1_PROTECTION_FAULT_DEFAULT_ADDR`) y el motor sigue. El GMC guarda
//! el primer fallo en `VM_CONTEXT1_PROTECTION_FAULT_{STATUS,ADDR,MCCLIENT}` y,
//! con los bits `*_ENABLE_INTERRUPT`, deja una IV `GFX_PAGE_INV_FAULT` (0x92) o
//! `GFX_MEM_PROT_FAULT` (0x93) en el IH (`gmc_v8_0_vm_fault_interrupt_state`).
//! `gmc_v8_0_process_interrupt` lee los tres registros, limpia con
//! `VM_CONTEXT1_CNTL2.CLEAR_PROTECTION_FAULT_STATUS_ADDR` y decodifica
//! (VMID, página, PROTECTIONS, lectura/escritura). KFD desaloja las colas del
//! proceso; la recuperación de una página no residente es del driver: hacerla
//! residente, invalidar la TLB del VMID y volver a enviar el trabajo.

use polaris_atombios::atom::Card;
use polaris_pm4::{sdma, Stream};
use polaris_pro_core::vm::{Access, Backing, Vm, Write, PAGE, PD_BYTES};
use polaris_regs::gmc_8_1::{fields as f, mm as m};

use crate::buffers::{invalidate, map_ib, run_ib, Submission};
use crate::rings::{self, HostMem, IvEntry, RingLayout, IH_HOST_BYTES};
use crate::smu_load::Vram;
use crate::vm_context;

/// `VISLANDS30_IV_SRCID_GFX_PAGE_INV_FAULT` y `..._GFX_MEM_PROT_FAULT`. amdgpu
/// registra ambos al mismo handler (`gmc_v8_0_sw_init`).
pub const SRCID_GFX_PAGE_INV_FAULT: u32 = 0x92;
pub const SRCID_GFX_MEM_PROT_FAULT: u32 = 0x93;

/// Bits `*_PROTECTION_FAULT_ENABLE_INTERRUPT` de `VM_CONTEXT1_CNTL`, los mismos
/// siete que activa `gmc_v8_0_vm_fault_interrupt_state(ENABLE)`.
pub fn interrupt_bits() -> u32 {
    use f::VM_CONTEXT1_CNTL as c;
    [
        c::RANGE_PROTECTION_FAULT_ENABLE_INTERRUPT,
        c::DUMMY_PAGE_PROTECTION_FAULT_ENABLE_INTERRUPT,
        c::PDE0_PROTECTION_FAULT_ENABLE_INTERRUPT,
        c::VALID_PROTECTION_FAULT_ENABLE_INTERRUPT,
        c::READ_PROTECTION_FAULT_ENABLE_INTERRUPT,
        c::WRITE_PROTECTION_FAULT_ENABLE_INTERRUPT,
        c::EXECUTE_PROTECTION_FAULT_ENABLE_INTERRUPT,
    ]
    .into_iter()
    .fold(0, |acc, field| field.set(acc, 1))
}

/// Un fallo de VM decodificado como `gmc_v8_0_vm_decode_fault` y
/// `kfd_vm_fault_info`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FaultInfo {
    pub status: u32,
    /// Número de página (VA >> 12), tal como lo guarda el registro.
    pub page: u32,
    pub mcclient: u32,
    pub vmid: u32,
    pub protections: u32,
    pub write: bool,
    pub client_id: u32,
}

impl FaultInfo {
    /// `kfd_vm_fault_info.prot_valid`: la página no estaba presente.
    pub fn not_present(&self) -> bool {
        self.protections & 0x7 != 0
    }
    pub fn read_violation(&self) -> bool {
        self.protections & 0x8 != 0
    }
    pub fn write_violation(&self) -> bool {
        self.protections & 0x10 != 0
    }
    pub fn exec_violation(&self) -> bool {
        self.protections & 0x20 != 0
    }
    /// Cliente MC en texto (4 letras ASCII), como el `block` de amdgpu.
    pub fn block(&self) -> String {
        self.mcclient
            .to_be_bytes()
            .iter()
            .map(|&b| if b.is_ascii_graphic() { b as char } else { '.' })
            .collect()
    }
}

/// `None` si no hay fallo registrado (amdgpu: `if (!addr && !status) return`).
pub fn decode(status: u32, addr: u32, mcclient: u32) -> Option<FaultInfo> {
    use f::VM_CONTEXT1_PROTECTION_FAULT_STATUS as s;
    if status == 0 && addr == 0 {
        return None;
    }
    Some(FaultInfo {
        status,
        page: addr,
        mcclient,
        vmid: s::VMID.get(status),
        protections: s::PROTECTIONS.get(status),
        write: s::MEMORY_CLIENT_RW.get(status) == 1,
        client_id: s::MEMORY_CLIENT_ID.get(status),
    })
}

/// Lee y limpia el fallo registrado, como `gmc_v8_0_process_interrupt`.
///
/// amdgpu escribe `WREG32_P(VM_CONTEXT1_CNTL2, 1, ~1)` y deja el bit en 1. Aquí
/// se pulsa (1 y vuelta al valor previo): funciona tanto si el bit se limpia
/// solo como si es un nivel que mantendría el registro siempre en cero y
/// ocultaría el fallo siguiente de esta misma prueba.
pub fn read_and_clear(c: &mut dyn Card) -> Option<FaultInfo> {
    let addr = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_ADDR);
    let status = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
    let mcclient = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_MCCLIENT);
    let cntl2 = c.reg_read(m::VM_CONTEXT1_CNTL2);
    use f::VM_CONTEXT1_CNTL2 as c2;
    c.reg_write(
        m::VM_CONTEXT1_CNTL2,
        c2::CLEAR_PROTECTION_FAULT_STATUS_ADDR.set(cntl2, 1),
    );
    c.reg_write(
        m::VM_CONTEXT1_CNTL2,
        c2::CLEAR_PROTECTION_FAULT_STATUS_ADDR.set(cntl2, 0),
    );
    decode(status, addr, mcclient)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FaultReport {
    /// Escritura a una página no residente (PTE inválida).
    pub not_present: FaultInfo,
    /// IV del IH para el primer fallo.
    pub not_present_iv: Option<u32>,
    /// Lo que quedó en la página dummy tras el desvío (informativo: en la RX 580
    /// la escritura desviada se descarta y queda 0).
    pub dummy: u32,
    /// Dato que llegó al host tras hacer residente la página y reenviar.
    pub recovered: u32,
    /// Escritura a una página de solo lectura.
    pub protection: FaultInfo,
    pub protection_iv: Option<u32>,
    /// STATUS tras la última limpieza (debe ser 0).
    pub final_status: u32,
}

const VA_IB: u64 = 0x1_0000_0000;
const VA_RO: u64 = VA_IB + PAGE;
const VA_HOLE: u64 = VA_IB + 2 * PAGE;
const HOLE_VALUE: u32 = 0x5801_0001;
const RO_VALUE: u32 = 0x5802_0002;
const RO_CONTENT: u32 = 0x0b0b_0b0b;
const GUARD: u32 = 0xcafe_dead;
const IB_DWORDS: usize = 16;

/// Un fallo que el driver debería ver: VMID, página y tipo correctos.
fn expect_fault(
    what: &str,
    got: Option<FaultInfo>,
    vmid: u32,
    va: u64,
    kind: fn(&FaultInfo) -> bool,
) -> Result<FaultInfo, String> {
    let info = got.ok_or_else(|| format!("{what}: sin fallo registrado en el GMC"))?;
    if info.vmid != vmid || u64::from(info.page) != va >> 12 || !info.write || !kind(&info) {
        return Err(format!(
            "{what}: fallo inesperado {info:x?} (se esperaba VMID{vmid}, página {:#x}, escritura)",
            va >> 12
        ));
    }
    Ok(info)
}

fn fault_iv(iv: &[IvEntry]) -> Option<u32> {
    iv.iter()
        .map(|e| e.src_id)
        .find(|&s| s == SRCID_GFX_PAGE_INV_FAULT || s == SRCID_GFX_MEM_PROT_FAULT)
}

/// X: provoca un fallo de página no residente y uno de protección con un IB de
/// SDMA bajo `vm`, comprueba que el motor sigue vivo (fence), que el host no
/// cambió, que el GMC y el IH informan el fallo correcto, lo limpia, hace
/// residente la página, invalida la TLB y verifica que el reenvío escribe.
///
/// `host` son dos páginas del usuario: la 0 respalda la página que se hace
/// residente y la 1 la página de solo lectura. `scratch_mc` es la página dummy
/// y la siguiente guarda el IB. Igual que P/Q/R, mientras no haya fence en host
/// no se lee ningún registro.
#[allow(clippy::too_many_arguments)]
pub fn probe_fault_recovery(
    c: &mut dyn Card,
    layout: &RingLayout,
    vm: &Vm,
    scratch_mc: u64,
    host: &dyn HostMem,
    ih: &dyn HostMem,
    fence_va: u64,
    fence: &dyn HostMem,
    step: &mut dyn FnMut(&str),
) -> Result<FaultReport, String> {
    let fb = layout.mc_base;
    let vmid = vm.vmid;
    let overlap = |a: u64, ab: u64, b: u64, bb: u64| a < b + bb && b < a + ab;
    if host.len() < 2 * PAGE as usize
        || !host.bus_addr().is_multiple_of(PAGE)
        || (ih.len() as u64) < IH_HOST_BYTES
        || fence.len() < 8
        || !scratch_mc.is_multiple_of(PAGE)
        || scratch_mc < fb
        || vm.window().0 > VA_IB
        || vm.window().1 < VA_HOLE + PAGE
        || overlap(scratch_mc, 2 * PAGE, vm.pd_mc, PD_BYTES)
        || overlap(scratch_mc, 2 * PAGE, vm.pt_mc, vm.table_bytes())
    {
        return Err(format!(
            "VMID{vmid}: layout de la prueba de fallos inválido"
        ));
    }
    step(&format!(
        "X: VMID{vmid}: tablas, IB, página RO y hueco no residente"
    ));
    let mut vram = Vram::new();
    for off in (0..PD_BYTES).step_by(4) {
        vram.write32(c, vm.pd_mc - fb + off, 0);
    }
    for off in (0..vm.table_bytes()).step_by(4) {
        vram.write32(c, vm.pt_mc - fb + off, 0);
    }
    let mut entries = [Write { at_mc: 0, value: 0 }; 16];
    let n = vm
        .init_directory(&mut entries)
        .map_err(|e| format!("directorio: {e:?}"))?;
    for w in entries[..n].iter().copied() {
        vm_context::write_entry(&mut vram, c, w, fb);
    }
    map_ib(
        c,
        vm,
        VA_IB,
        Backing::Vram {
            mc: scratch_mc + PAGE,
        },
        Access {
            read: true,
            write: false,
            execute: true,
        },
        &mut entries,
    )?;
    map_ib(
        c,
        vm,
        VA_RO,
        Backing::System {
            bus: host.bus_addr() + PAGE,
        },
        Access::RO,
        &mut entries,
    )?;
    // Página dummy en cero para ver el desvío; host con guardas conocidas.
    for off in (0..PAGE).step_by(4) {
        vram.write32(c, scratch_mc - fb + off, 0);
    }
    host.write32(0, 0);
    host.write32(4, GUARD);
    host.write32(PAGE as usize, RO_CONTENT);
    host.write32(PAGE as usize + 4, GUARD);

    rings::ih_init(c, ih, false, step);
    vm_context::enable(c, vm, scratch_mc).map_err(str::to_owned)?;
    // gmc_v8_0_vm_fault_interrupt_state(ENABLE) sobre los contextos 1-15.
    let cntl = c.reg_read(m::VM_CONTEXT1_CNTL);
    c.reg_write(m::VM_CONTEXT1_CNTL, cntl | interrupt_bits());
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1 << vmid);
    // Un fallo previo (de otra etapa) quedaría registrado y taparía el nuestro.
    let stale = read_and_clear(c);
    step(&format!("X: fallo previo limpiado: {stale:x?}"));

    let mut ih_rptr = 0;
    let mut ih_log = String::new();
    let result = (|| -> Result<FaultReport, String> {
        let write_ib = |c: &mut dyn Card, va: u64, value: u32| -> Result<(), String> {
            let mut ib = [sdma::RING_NOP; IB_DWORDS];
            let mut s = Stream::new(&mut ib);
            sdma::write_linear(&mut s, va, &[value]).map_err(|_| "IB lleno")?;
            let mut vram = Vram::new();
            for (i, dw) in ib.into_iter().enumerate() {
                vram.write32(c, scratch_mc - fb + PAGE + i as u64 * 4, dw);
            }
            Ok(())
        };
        let submit = |c: &mut dyn Card, seq: u32, step: &mut dyn FnMut(&str)| {
            run_ib(
                c,
                vmid,
                VA_IB,
                seq,
                &mut Submission {
                    layout,
                    fence_va,
                    fence,
                    step,
                },
            )
        };

        // 1. Escritura a una página no residente.
        step("X: escritura a página no residente (debe desviarse a la dummy)");
        write_ib(c, VA_HOLE, HOLE_VALUE)?;
        submit(c, 0x71, step).map_err(|e| format!("no residente: el motor no siguió: {e}"))?;
        if host.read32(0) != 0 || host.read32(4) != GUARD {
            return Err(format!(
                "no residente: el host cambió ({:#x}, guarda {:#x})",
                host.read32(0),
                host.read32(4)
            ));
        }
        let iv = rings::ih_drain(c, ih, &mut ih_rptr, &mut ih_log);
        step(&format!("X: IH tras el primer fallo: {iv:x?}"));
        let not_present = expect_fault(
            "no residente",
            read_and_clear(c),
            vmid,
            VA_HOLE,
            FaultInfo::not_present,
        )?;
        step(&format!(
            "X: fallo 1 {not_present:x?} ({})",
            not_present.block()
        ));
        // Sin IV se sigue: la recuperación también es evidencia; falla al final.
        let not_present_iv = fault_iv(&iv);
        let after = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
        if after != 0 {
            return Err(format!("no residente: STATUS {after:#x} tras limpiar"));
        }
        let mut vram = Vram::new();
        let dummy = vram.read32(c, scratch_mc - fb + (VA_HOLE & (PAGE - 1)));

        // 2. Recuperación: hacer residente la página, invalidar y reenviar.
        step("X: hacer residente la página, invalidar TLB y reenviar el IB");
        map_ib(
            c,
            vm,
            VA_HOLE,
            Backing::System {
                bus: host.bus_addr(),
            },
            Access::RW,
            &mut entries,
        )?;
        invalidate(c, vmid);
        submit(c, 0x73, step).map_err(|e| format!("reenvío: {e}"))?;
        let recovered = host.read32(0);
        if recovered != HOLE_VALUE || host.read32(4) != GUARD {
            return Err(format!(
                "reenvío: host {recovered:#x}, guarda {:#x} (¿TLB sin invalidar?)",
                host.read32(4)
            ));
        }
        let status = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
        if status != 0 {
            return Err(format!("reenvío: fallo nuevo {status:#x}"));
        }

        // 3. Escritura a una página de solo lectura.
        step("X: escritura a página de solo lectura (fallo de protección)");
        write_ib(c, VA_RO, RO_VALUE)?;
        submit(c, 0x75, step).map_err(|e| format!("protección: el motor no siguió: {e}"))?;
        if host.read32(PAGE as usize) != RO_CONTENT || host.read32(PAGE as usize + 4) != GUARD {
            return Err(format!(
                "protección: la página RO cambió ({:#x})",
                host.read32(PAGE as usize)
            ));
        }
        let iv = rings::ih_drain(c, ih, &mut ih_rptr, &mut ih_log);
        step(&format!("X: IH tras el segundo fallo: {iv:x?}"));
        let protection = expect_fault(
            "protección",
            read_and_clear(c),
            vmid,
            VA_RO,
            FaultInfo::write_violation,
        )?;
        step(&format!(
            "X: fallo 2 {protection:x?} ({})",
            protection.block()
        ));
        let protection_iv = fault_iv(&iv);
        let final_status = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
        if final_status != 0 {
            return Err(format!("protección: STATUS {final_status:#x} tras limpiar"));
        }
        if host.read32(0) != HOLE_VALUE {
            return Err("la página recuperada cambió tras el fallo de protección".into());
        }
        if not_present_iv.is_none() || protection_iv.is_none() {
            return Err(format!(
                "fallos y recuperación OK, pero sin IV de fallo en el IH (no residente {not_present_iv:x?}, protección {protection_iv:x?})"
            ));
        }
        Ok(FaultReport {
            not_present,
            not_present_iv,
            dummy,
            recovered,
            protection,
            protection_iv,
            final_status,
        })
    })();
    rings::sdma_halt_write_only(c);
    let cntl = c.reg_read(m::VM_CONTEXT1_CNTL);
    c.reg_write(m::VM_CONTEXT1_CNTL, cntl & !interrupt_bits());
    c.reg_write(m::VM_CONTEXT1_CNTL, 0);
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1 << vmid);
    rings::ih_disable(c);
    step("X: SDMA detenido, contexto e IH apagados");
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_gpu::{FakeGpu, MC_BASE};
    use crate::gart::{self, GartLayout, GART_START};

    const TABLE_VRAM: u64 = 0x1100_0000;
    const SCRATCH_VRAM: u64 = 0x1105_0000;
    const HOST: u64 = 0x4120_0000;
    const FENCE: u64 = 0x4121_0000;
    const IH: u64 = 0x4130_0000;

    fn setup() -> (FakeGpu, RingLayout, Vm) {
        let mut g = FakeGpu::new();
        let layout = RingLayout::new(0x800_0000, MC_BASE);
        let vm = Vm::with_tables(
            3,
            MC_BASE + TABLE_VRAM,
            MC_BASE + TABLE_VRAM + PD_BYTES,
            VA_IB,
            1,
        )
        .unwrap();
        let gart = GartLayout::new(0x820_0000, MC_BASE, FENCE).unwrap();
        gart::enable(&mut g, &gart).unwrap();
        (g, layout, vm)
    }

    fn run(g: &mut FakeGpu, layout: &RingLayout, vm: &Vm) -> Result<FaultReport, String> {
        let host = g.host_mem(HOST, 2 * PAGE as usize);
        let fence = g.host_mem(FENCE, PAGE as usize);
        let ih = g.host_mem(IH, IH_HOST_BYTES as usize);
        probe_fault_recovery(
            g,
            layout,
            vm,
            MC_BASE + SCRATCH_VRAM,
            &host,
            &ih,
            GART_START,
            &fence,
            &mut |_| {},
        )
    }

    #[test]
    fn decode_matches_amdgpu_fields() {
        // VMID 3, cliente 0x12, escritura, PROTECTIONS 0x10.
        let status = (3 << 25) | (1 << 24) | (0x12 << 12) | 0x10;
        let info = decode(status, 0x10_0001, u32::from_be_bytes(*b"CB0 ")).unwrap();
        assert_eq!(info.vmid, 3);
        assert!(info.write);
        assert_eq!(info.client_id, 0x12);
        assert!(info.write_violation() && !info.not_present() && !info.read_violation());
        assert_eq!(info.page, 0x10_0001);
        assert_eq!(info.block(), "CB0.");
        assert_eq!(
            decode(0, 0, 0x1234),
            None,
            "sin STATUS ni ADDR no hay fallo"
        );
    }

    #[test]
    fn interrupt_bits_are_the_seven_amdgpu_enables() {
        assert_eq!(
            interrupt_bits(),
            0x8 | 0x40 | 0x200 | 0x1000 | 0x8000 | 0x40000 | 0x200000
        );
    }

    #[test]
    fn not_present_and_protection_faults_are_reported_cleared_and_recovered() {
        let (mut g, layout, vm) = setup();
        let r = run(&mut g, &layout, &vm).unwrap();
        assert!(r.not_present.not_present());
        assert_eq!(u64::from(r.not_present.page), VA_HOLE >> 12);
        assert_eq!(r.not_present.vmid, 3);
        assert_eq!(r.not_present_iv, Some(SRCID_GFX_PAGE_INV_FAULT));
        assert_eq!(
            r.dummy, 0,
            "la escritura desviada se descarta, como en la RX 580"
        );
        assert_eq!(
            r.not_present.protections, 0x14,
            "no presente + escritura (HW)"
        );
        assert_eq!(r.recovered, HOLE_VALUE);
        assert!(r.protection.write_violation());
        assert_eq!(u64::from(r.protection.page), VA_RO >> 12);
        assert_eq!(r.protection_iv, Some(SRCID_GFX_MEM_PROT_FAULT));
        assert_eq!(r.final_status, 0);
        // Teardown: SDMA detenido, contexto y bits de interrupción apagados.
        assert_eq!(g.reg(polaris_regs::oss_3_0::mm::SDMA0_F32_CNTL) & 1, 1);
        assert_eq!(g.reg(m::VM_CONTEXT1_CNTL), 0);
    }

    #[test]
    fn recovery_without_tlb_invalidation_cannot_pass() {
        let (mut g, layout, vm) = setup();
        // La TLB guarda la traducción inválida del primer fallo y no se invalida.
        g.tlb_stores_invalid = true;
        g.ignore_tlb_invalidate = true;
        let e = run(&mut g, &layout, &vm).unwrap_err();
        assert!(e.contains("reenvío"), "{e}");
    }

    #[test]
    fn recovery_survives_a_tlb_that_caches_the_invalid_entry() {
        let (mut g, layout, vm) = setup();
        g.tlb_stores_invalid = true;
        let r = run(&mut g, &layout, &vm).unwrap();
        assert_eq!(r.recovered, HOLE_VALUE);
    }

    #[test]
    fn missing_fault_interrupt_is_a_failure() {
        let (mut g, layout, vm) = setup();
        g.ih_works = false;
        let e = run(&mut g, &layout, &vm).unwrap_err();
        assert!(e.contains("sin IV de fallo"), "{e}");
    }

    #[test]
    fn a_clear_that_does_not_clear_is_detected() {
        let (mut g, layout, vm) = setup();
        g.fault_clear_ignored = true;
        let e = run(&mut g, &layout, &vm).unwrap_err();
        assert!(e.contains("tras limpiar"), "{e}");
    }

    #[test]
    fn a_hung_engine_after_the_fault_reads_no_registers() {
        let (mut g, layout, vm) = setup();
        g.sdma_stops_on_fault = true;
        let e = run(&mut g, &layout, &vm).unwrap_err();
        assert!(e.contains("el motor no siguió"), "{e}");
        assert_eq!(g.sdma_status_reads, 0);
    }
}
