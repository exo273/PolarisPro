// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 5, etapa U: cola de cómputo de usuario (KCQ) con su propio VMID.
//!
//! A diferencia de la KIQ de la fase 3 (MEC1/pipe1/q0, VMID0, scheduler KMD),
//! esta cola vive en MEC1/pipe0/q0 con `CP_HQD_VMID = 1`: el anillo, el EOP y
//! el write-back son direcciones virtuales del proceso, y el fence llega a una
//! página host mapeada por esa misma VM. El MQD queda en VRAM direccionada por
//! VMID0, como el GTT que reserva KFD; no es una VA exclusiva de VMID1. Receta:
//! `init_mqd`/`__update_mqd`
//! de `kfd_mqd_manager_vi.c` y `kgd_hqd_load` de `amdgpu_amdkfd_gfx_v8.c`
//! (Linux v6.12). No toca `RLC_CP_SCHEDULERS`: eso es solo para la KIQ.

use polaris_atombios::atom::Card;
use polaris_pm4::{gfx, Stream};
use polaris_pro_core::vm::{Access, Backing, Vm, Write, PAGE, PD_BYTES, PT_BYTES};
use polaris_regs::{
    gfx_8_0::{fields as f, mm as g},
    gmc_8_1::mm as m,
    oss_3_0::mm as o,
};

use crate::compute::DoorbellBar;
use crate::rings::HostMem;
use crate::smu_load::{flush_hdp, invalidate_hdp, wait_for, Vram, TIMEOUT_US};
use crate::vm_context;

/// Dwords publicados en el anillo de usuario (dos paquetes y relleno NOP).
pub const WPTR: u32 = 32;
/// Índice de doorbell de esta cola. La KIQ usa el 0; no se comparten.
pub const DOORBELL_INDEX: u32 = 4;
/// El mismo doorbell expresado como desplazamiento en bytes dentro de BAR2.
pub const DOORBELL_BYTE: usize = DOORBELL_INDEX as usize * 4;
/// PD + PT + ring/MQD/EOP/WB/dummy, por cola.
pub const REGION_BYTES: u64 = 0x47000;
const VA: u64 = 0x1_0000_0000;
const VA_RING: u64 = VA + 0x1000;
const VA_EOP: u64 = VA + 0x3000;
const VA_WB: u64 = VA + 0x4000;
const VA_OUT: u64 = VA + 0x5000;
const RING_OFF: u64 = PD_BYTES + PT_BYTES;
const MQD_OFF: u64 = RING_OFF + PAGE;
const EOP_OFF: u64 = MQD_OFF + PAGE;
const WB_OFF: u64 = EOP_OFF + PAGE;
const DUMMY_OFF: u64 = WB_OFF + PAGE;
const MQD_DW: usize = 0x810 / 4;
const PROOF: u32 = 0x4b43_5101;
const RELEASE: u32 = 0x4b43_5102;
const GUARD: u32 = 0xcafe_dead;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    MissingBar,
    MissingMecFirmware(u32),
    ActiveQueue(u32),
    Layout(String),
    Doorbell(String),
    Timeout { proof: u32, release: u32 },
    DequeueTimeout,
    Check(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KcqReport {
    pub proof: u32,
    pub release: u32,
    pub rptr: u32,
    pub hqd_error: u32,
    pub fault: u32,
}

fn select_user(c: &mut dyn Card) {
    // lock_srbm(mec = 1, pipe = 0, queue = 0, vmid = 0), como acquire_queue.
    c.reg_write(o::SRBM_GFX_CNTL, 1 << 2);
}

/// Teardown de la cola de usuario. En el camino de fallo (`responsive = false`)
/// solo se escribe: esperar registros podría dejar la corrida colgada con la GPU
/// en mal estado. En el camino sano sí se espera el dequeue.
#[derive(Clone, Copy)]
struct QueueState {
    srbm: u32,
    pq_status: u32,
    doorbell_lower: u32,
    doorbell_upper: u32,
    mec: u32,
}

fn teardown(
    c: &mut dyn Card,
    state: &QueueState,
    responsive: bool,
    step: &mut dyn FnMut(&str),
) -> bool {
    step("U: dequeue, MEC1 detenido, VMID1 apagado");
    select_user(c);
    c.reg_write(g::CP_HQD_DEQUEUE_REQUEST, 1);
    // Solo el camino con evidencia host completa puede permitirse leer ACTIVE.
    // Si no completa, el llamador conserva la página host y reporta fallo.
    let drained =
        responsive && wait_for(c, TIMEOUT_US, |c| c.reg_read(g::CP_HQD_ACTIVE) & 1 == 0).is_some();
    c.reg_write(g::CP_HQD_DEQUEUE_REQUEST, 0);
    c.reg_write(g::CP_HQD_PQ_RPTR, 0);
    c.reg_write(g::CP_HQD_PQ_WPTR, 0);
    c.reg_write(o::SRBM_GFX_CNTL, state.srbm);
    // Todo este estado se capturó antes de activar la cola: ninguna lectura
    // adicional puede bloquear el teardown tras un timeout de ejecución.
    c.reg_write(
        g::CP_MEC_CNTL,
        f::CP_MEC_CNTL::MEC_ME1_HALT.set(f::CP_MEC_CNTL::MEC_ME2_HALT.set(state.mec, 1), 1),
    );
    c.reg_write(g::CP_PQ_STATUS, state.pq_status);
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_LOWER, state.doorbell_lower);
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_UPPER, state.doorbell_upper);
    c.reg_write(m::VM_CONTEXT1_CNTL, 0);
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1 << 1);
    c.delay_us(50);
    drained
}

/// Crea y ejecuta una cola de usuario con VMID1. `tables_vram` es el desplazamiento
/// de la región dentro de VRAM (PD/PT y las páginas de la cola). `out` es la página
/// host mapeada por VFIO cuya IOVA se instala como destino del WRITE_DATA/fence.
pub fn probe_kcq(
    c: &mut dyn Card,
    bar: Option<&mut dyn DoorbellBar>,
    mc_base: u64,
    tables_vram: u64,
    out: &dyn HostMem,
    ucode_status: u32,
    step: &mut dyn FnMut(&str),
) -> Result<KcqReport, Error> {
    step("U: puerta BAR2/firmware/layout de la KCQ");
    let bar = bar.ok_or(Error::MissingBar)?;
    // MEC1 + JT1/JT2 (bits 1, 7, 8 de UcodeLoadStatus).
    if ucode_status & 0x182 != 0x182 {
        return Err(Error::MissingMecFirmware(ucode_status));
    }
    if !tables_vram.is_multiple_of(PAGE)
        || mc_base
            .checked_add(tables_vram + REGION_BYTES)
            .is_none_or(|end| end > mc_base + (8 << 30))
        || out.len() < PAGE as usize
        || !out.bus_addr().is_multiple_of(PAGE)
    {
        return Err(Error::Layout("región KCQ o página host inválida".into()));
    }
    // Inspeccionar la cola antes de escribir tablas o habilitar VMID1. La
    // sonda posee la GPU por VFIO, así que no puede cambiar hasta el commit.
    let srbm = c.reg_read(o::SRBM_GFX_CNTL);
    select_user(c);
    let active = c.reg_read(g::CP_HQD_ACTIVE);
    c.reg_write(o::SRBM_GFX_CNTL, srbm);
    if active & 1 != 0 {
        return Err(Error::ActiveQueue(active));
    }
    let state = QueueState {
        srbm,
        pq_status: c.reg_read(g::CP_PQ_STATUS),
        doorbell_lower: c.reg_read(g::CP_MEC_DOORBELL_RANGE_LOWER),
        doorbell_upper: c.reg_read(g::CP_MEC_DOORBELL_RANGE_UPPER),
        mec: c.reg_read(g::CP_MEC_CNTL),
    };
    let fb = mc_base;
    let vm = Vm::with_tables(1, fb + tables_vram, fb + tables_vram + PD_BYTES, VA, 1)
        .map_err(|e| Error::Layout(format!("VM: {e:?}")))?;
    let mut vram = Vram::new();
    step("U: inicializar PD/PT y mapear ring/EOP/WB/salida");
    for off in (0..PD_BYTES).step_by(4) {
        vram.write32(c, tables_vram + off, 0);
    }
    for off in (0..PT_BYTES).step_by(4) {
        vram.write32(c, tables_vram + PD_BYTES + off, 0);
    }
    let mut directory = [Write { at_mc: 0, value: 0 }; 1];
    let n = vm
        .init_directory(&mut directory)
        .map_err(|e| Error::Layout(format!("directorio: {e:?}")))?;
    for w in directory[..n].iter().copied() {
        vm_context::write_entry(&mut vram, c, w, fb);
    }
    let mut entries = [Write { at_mc: 0, value: 0 }; 1];
    for (va, backing, access) in [
        (
            VA_RING,
            Backing::Vram {
                mc: fb + tables_vram + RING_OFF,
            },
            Access {
                read: true,
                write: true,
                // El CP hace instruction fetch del PM4 del anillo: una PTE RW
                // sin EXECUTABLE provoca una protección antes de la escritura.
                execute: true,
            },
        ),
        (
            VA_EOP,
            Backing::Vram {
                mc: fb + tables_vram + EOP_OFF,
            },
            Access::RW,
        ),
        (
            VA_WB,
            Backing::Vram {
                mc: fb + tables_vram + WB_OFF,
            },
            Access::RW,
        ),
        (
            VA_OUT,
            Backing::System {
                bus: out.bus_addr(),
            },
            Access::RW,
        ),
    ] {
        let n = vm
            .map(va, PAGE, backing, access, &mut entries)
            .map_err(|e| Error::Layout(format!("map {va:#x}: {e:?}")))?;
        if n != 1 {
            return Err(Error::Layout(format!("map {va:#x}: {n} PTE")));
        }
        vm_context::write_entry(&mut vram, c, entries[0], fb);
    }

    step("U: escribir MQD con CP_HQD_VMID = 1 y anillo PM4");
    let idx = |reg: u32| (reg - g::CP_MQD_BASE_ADDR) as usize + 128;
    let mut mqd = [0u32; MQD_DW];
    mqd[0] = 0xc031_0800;
    mqd[11] = 1;
    for i in [23, 24, 26, 27] {
        mqd[i] = u32::MAX;
    }
    mqd[idx(g::CP_HQD_PERSISTENT_STATE)] = f::CP_HQD_PERSISTENT_STATE::PRELOAD_REQ.set(0, 1)
        | f::CP_HQD_PERSISTENT_STATE::PRELOAD_SIZE.set(0, 0x53);
    // KFD allocate_mqd usa el subasignador GTT y CP_MQD_CONTROL.VMID queda en
    // cero. En esta sonda el respaldo está en VRAM, direccionado por MC/VMID0.
    let mqd_mc = fb + tables_vram + MQD_OFF;
    mqd[idx(g::CP_MQD_BASE_ADDR)] = mqd_mc as u32 & !3;
    mqd[idx(g::CP_MQD_BASE_ADDR_HI)] = (mqd_mc >> 32) as u32;
    // KFD init_mqd: PRIV_STATE (bit 8) + MTYPE_UC en cp_mqd_control.
    mqd[idx(g::CP_MQD_CONTROL)] = f::CP_MQD_CONTROL::MTYPE.set(1 << 8, 3);
    let ring = VA_RING >> 8;
    mqd[idx(g::CP_HQD_PQ_BASE)] = ring as u32;
    mqd[idx(g::CP_HQD_PQ_BASE_HI)] = (ring >> 32) as u32;
    let mut pq = 0;
    pq = f::CP_HQD_PQ_CONTROL::QUEUE_SIZE.set(pq, 9);
    pq = f::CP_HQD_PQ_CONTROL::RPTR_BLOCK_SIZE.set(pq, 5);
    pq = f::CP_HQD_PQ_CONTROL::MTYPE.set(pq, 3);
    // Cola de usuario: sin PRIV_STATE ni KMD_QUEUE en cp_hqd_pq_control.
    mqd[idx(g::CP_HQD_PQ_CONTROL)] = pq;
    mqd[idx(g::CP_HQD_PQ_RPTR_REPORT_ADDR)] = VA_WB as u32 & !3;
    mqd[idx(g::CP_HQD_PQ_RPTR_REPORT_ADDR_HI)] = (VA_WB >> 32) as u32 & 0xffff;
    mqd[idx(g::CP_HQD_PQ_WPTR_POLL_ADDR)] = (VA_WB + 4) as u32 & !3;
    mqd[idx(g::CP_HQD_PQ_WPTR_POLL_ADDR_HI)] = ((VA_WB + 4) >> 32) as u32 & 0xffff;
    mqd[idx(g::CP_HQD_PQ_DOORBELL_CONTROL)] = f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_OFFSET.set(
        f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_EN.set(0, 1),
        DOORBELL_INDEX,
    );
    let eop = VA_EOP >> 8;
    mqd[idx(g::CP_HQD_EOP_BASE_ADDR)] = eop as u32;
    mqd[idx(g::CP_HQD_EOP_BASE_ADDR_HI)] = (eop >> 32) as u32;
    mqd[idx(g::CP_HQD_EOP_CONTROL)] =
        f::CP_HQD_EOP_CONTROL::EOP_SIZE.set(0, 9) | f::CP_HQD_EOP_CONTROL::MTYPE.set(0, 3);
    mqd[idx(g::CP_HQD_IB_CONTROL)] =
        f::CP_HQD_IB_CONTROL::MIN_IB_AVAIL_SIZE.set(0, 3) | f::CP_HQD_IB_CONTROL::MTYPE.set(0, 3);
    mqd[idx(g::CP_HQD_IQ_TIMER)] = f::CP_HQD_IQ_TIMER::MTYPE.set(0, 3);
    mqd[idx(g::CP_HQD_CTX_SAVE_CONTROL)] = f::CP_HQD_CTX_SAVE_CONTROL::MTYPE.set(0, 3);
    mqd[idx(g::CP_HQD_EOP_RPTR)] = f::CP_HQD_EOP_RPTR::INIT_FETCHER.set(0, 1);
    let quantum = f::CP_HQD_QUANTUM::QUANTUM_EN.set(0, 1);
    let quantum = f::CP_HQD_QUANTUM::QUANTUM_SCALE.set(quantum, 1);
    mqd[idx(g::CP_HQD_QUANTUM)] = f::CP_HQD_QUANTUM::QUANTUM_DURATION.set(quantum, 1);
    mqd[idx(g::CP_HQD_VMID)] = 1;
    mqd[idx(g::CP_HQD_PQ_WPTR)] = WPTR;
    mqd[idx(g::CP_HQD_ACTIVE)] = 1;
    for (i, &word) in mqd.iter().enumerate() {
        vram.write32(c, tables_vram + MQD_OFF + i as u64 * 4, word);
    }
    for i in 0..1024u64 {
        vram.write32(c, tables_vram + RING_OFF + i * 4, gfx::RING_NOP);
        vram.write32(c, tables_vram + EOP_OFF + i * 4, 0);
    }
    for i in 0..4u64 {
        vram.write32(c, tables_vram + WB_OFF + i * 4, 0);
    }
    out.write32(0, 0);
    out.write32(4, GUARD);
    out.write32(8, 0);
    out.write32(12, GUARD);
    let mut packet = [gfx::RING_NOP; WPTR as usize];
    let mut stream = Stream::new(&mut packet);
    gfx::write_data_mem(&mut stream, VA_OUT, PROOF).expect("caben");
    gfx::fence_compute(
        &mut stream,
        VA_OUT + 8,
        u64::from(RELEASE),
        gfx::FenceFlags::default(),
    )
    .expect("caben");
    for (i, &word) in packet.iter().enumerate() {
        vram.write32(c, tables_vram + RING_OFF + i as u64 * 4, word);
    }
    flush_hdp(c);
    vm_context::enable(c, &vm, fb + tables_vram + DUMMY_OFF)
        .map_err(|e| Error::Layout(e.into()))?;

    step("U: seleccionar MEC1/pipe0/q0 para el commit HQD");
    select_user(c);
    step("U: rango doorbell MEC y commit HQD (sin scheduler KIQ)");
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_LOWER, 0);
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_UPPER, 0x17 << 2);
    c.reg_write(
        g::CP_PQ_STATUS,
        f::CP_PQ_STATUS::DOORBELL_ENABLE.set(state.pq_status, 1),
    );
    let result = (|| -> Result<KcqReport, Error> {
        for r in g::CP_HQD_VMID..=g::CP_HQD_EOP_CONTROL {
            c.reg_write(r, mqd[idx(r)]);
        }
        for r in [
            g::CP_HQD_EOP_RPTR,
            g::CP_HQD_EOP_WPTR,
            g::CP_HQD_EOP_WPTR_MEM,
        ] {
            c.reg_write(r, mqd[idx(r)]);
        }
        for r in g::CP_HQD_EOP_EVENTS..=g::CP_HQD_ERROR {
            c.reg_write(r, mqd[idx(r)]);
        }
        // kgd_hqd_load: doorbell habilitado y WPTR del usuario salen del MQD;
        // CP_HQD_ACTIVE es la última escritura de este mismo rango.
        for r in g::CP_MQD_BASE_ADDR..=g::CP_HQD_ACTIVE {
            c.reg_write(r, mqd[idx(r)]);
        }
        c.reg_write(o::SRBM_GFX_CNTL, state.srbm);
        step("U: MEC1 fuera de pausa y publicación WPTR/doorbell");
        c.reg_write(
            g::CP_MEC_CNTL,
            f::CP_MEC_CNTL::MEC_ME1_HALT.set(state.mec, 0),
        );
        c.delay_us(50);
        vram.write32(c, tables_vram + WB_OFF + 4, WPTR);
        flush_hdp(c);
        bar.write32(DOORBELL_BYTE, WPTR).map_err(Error::Doorbell)?;
        // El camino de fallo no consulta registros: espera solo memoria host.
        let elapsed = wait_for(c, TIMEOUT_US, |_c| {
            out.read32(0) == PROOF && out.read32(8) == RELEASE
        });
        let proof = out.read32(0);
        let release = out.read32(8);
        step(&format!(
            "U: host proof {proof:#x}, release {release:#x}, espera {elapsed:?}"
        ));
        if elapsed.is_none() {
            return Err(Error::Timeout { proof, release });
        }
        if out.read32(4) != GUARD || out.read32(12) != GUARD {
            return Err(Error::Check("guarda host modificada".into()));
        }
        // Ya completó el camino host: ahora es seguro inspeccionar el HQD.
        invalidate_hdp(c);
        let report_rptr = vram.read32(c, tables_vram + WB_OFF);
        select_user(c);
        let rptr = c.reg_read(g::CP_HQD_PQ_RPTR);
        let hqd_error = c.reg_read(g::CP_HQD_ERROR);
        c.reg_write(o::SRBM_GFX_CNTL, state.srbm);
        let fault = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
        step(&format!(
            "U: RPTR {rptr:#x}, report {report_rptr:#x}, HQD_ERROR {hqd_error:#x}, fault {fault:#x}"
        ));
        if rptr != WPTR || report_rptr != WPTR || hqd_error != 0 || fault != 0 {
            return Err(Error::Check(format!(
                "RPTR {rptr:#x}, report {report_rptr:#x}, error {hqd_error:#x}, fault {fault:#x}"
            )));
        }
        Ok(KcqReport {
            proof,
            release,
            rptr,
            hqd_error,
            fault,
        })
    })();
    let drained = teardown(c, &state, result.is_ok(), step);
    if result.is_ok() && !drained {
        return Err(Error::DequeueTimeout);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use polaris_pro_core::vm::translate;
    use polaris_regs::bif_5_0::mm as b;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    const MC: u64 = 0xf4_0000_0000;
    const TABLES: u64 = 0x1240_0000;
    const IOVA: u64 = 0x4081_0000;

    struct Inner {
        regs: HashMap<u32, u32>,
        vram: HashMap<u64, u32>,
        host: Rc<RefCell<HashMap<u64, u32>>>,
        index: u64,
        hi: u64,
        writes: Vec<(u32, u32)>,
        bells: Vec<(usize, u32)>,
        execute: bool,
        skip_write: bool,
        watch_reads: bool,
        reads_after_host: u32,
        dequeue_completes: bool,
    }

    impl Inner {
        fn new() -> Self {
            let mut regs = HashMap::new();
            regs.insert(m::MC_VM_FB_LOCATION, 0xf5ff_f400);
            Self {
                regs,
                vram: HashMap::new(),
                host: Rc::new(RefCell::new(HashMap::new())),
                index: 0,
                hi: 0,
                writes: Vec::new(),
                bells: Vec::new(),
                execute: true,
                skip_write: false,
                watch_reads: false,
                reads_after_host: 0,
                dequeue_completes: true,
            }
        }

        fn read_vram(&self, mc: u64) -> u32 {
            *self.vram.get(&(mc - MC)).unwrap_or(&0)
        }

        fn translate_va(&self, va: u64) -> Option<(u64, u64)> {
            let pd = u64::from(
                *self
                    .regs
                    .get(&(m::VM_CONTEXT0_PAGE_TABLE_BASE_ADDR + 1))
                    .unwrap_or(&0),
            ) << 12;
            translate(pd, va, &mut |mc| {
                u64::from(self.read_vram(mc)) | u64::from(self.read_vram(mc + 4)) << 32
            })
        }

        fn ring_word(&self, ring: u64, i: u32) -> u32 {
            let (phys, flags) = self
                .translate_va(ring + u64::from(i) * 4)
                .expect("ring mapeado");
            assert_ne!(
                flags & polaris_pro_core::vm::pte::EXECUTABLE,
                0,
                "el fetch PM4 requiere una PTE ejecutable"
            );
            self.read_vram(phys)
        }

        fn run_queue(&mut self) {
            // El MEC no puede ejecutar una cola de usuario si el commit dejó otro VMID.
            if self.regs.get(&g::CP_HQD_VMID).copied().unwrap_or(0) != 1 {
                self.regs.insert(g::CP_HQD_ERROR, 1);
                return;
            }
            // init_mqd: el descriptor vive en GTT/VMID0, no en la VA del proceso.
            let mqd_base = u64::from(*self.regs.get(&g::CP_MQD_BASE_ADDR).unwrap_or(&0))
                | u64::from(*self.regs.get(&g::CP_MQD_BASE_ADDR_HI).unwrap_or(&0)) << 32;
            let mqd_vmid =
                f::CP_MQD_CONTROL::VMID.get(*self.regs.get(&g::CP_MQD_CONTROL).unwrap_or(&0));
            if mqd_base != MC + TABLES + MQD_OFF || mqd_vmid != 0 {
                self.regs.insert(g::CP_HQD_ERROR, 2);
                return;
            }
            let ring = (u64::from(*self.regs.get(&g::CP_HQD_PQ_BASE).unwrap_or(&0)) << 8)
                | (u64::from(*self.regs.get(&g::CP_HQD_PQ_BASE_HI).unwrap_or(&0)) << 32);
            let wptr = *self.regs.get(&g::CP_HQD_PQ_WPTR).unwrap_or(&0);
            let mut i = 0;
            while i < wptr {
                let h = self.ring_word(ring, i);
                match (h >> 8) & 0xff {
                    0x37 => {
                        let addr = u64::from(self.ring_word(ring, i + 2))
                            | u64::from(self.ring_word(ring, i + 3)) << 32;
                        let value = self.ring_word(ring, i + 4);
                        if !self.skip_write {
                            let dest = self.translate_va(addr).expect("salida mapeada").0;
                            self.host.borrow_mut().insert(dest, value);
                        }
                        i += 5;
                    }
                    0x49 => {
                        // fence_compute: [0] header, [1] EOP_FLUSH, [2] control,
                        // [3..4] dirección, [5..6] secuencia.
                        let addr = u64::from(self.ring_word(ring, i + 3))
                            | u64::from(self.ring_word(ring, i + 4)) << 32;
                        let seq = self.ring_word(ring, i + 5);
                        let dest = self.translate_va(addr).expect("fence mapeado").0;
                        self.host.borrow_mut().insert(dest, seq);
                        i += 7;
                    }
                    0x10 => i += 1,
                    _ => i += ((h >> 16) & 0x3fff) + 2,
                }
            }
            self.regs.insert(g::CP_HQD_PQ_RPTR, wptr);
            let wb = u64::from(*self.regs.get(&g::CP_HQD_PQ_RPTR_REPORT_ADDR).unwrap_or(&0))
                | (u64::from(
                    *self
                        .regs
                        .get(&g::CP_HQD_PQ_RPTR_REPORT_ADDR_HI)
                        .unwrap_or(&0),
                ) << 32);
            let phys = self.translate_va(wb).expect("write-back mapeado").0;
            self.vram.insert(phys - MC, wptr);
        }
    }

    struct FakeCard(Rc<RefCell<Inner>>);
    struct FakeBar(Rc<RefCell<Inner>>);

    impl Card for FakeCard {
        fn reg_read(&mut self, r: u32) -> u32 {
            let mut g = self.0.borrow_mut();
            if g.watch_reads {
                g.reads_after_host += 1;
            }
            if r == b::MM_DATA {
                return *g.vram.get(&g.index).unwrap_or(&0);
            }
            *g.regs.get(&r).unwrap_or(&0)
        }
        fn reg_write(&mut self, r: u32, v: u32) {
            let mut g = self.0.borrow_mut();
            g.writes.push((r, v));
            g.regs.insert(r, v);
            match r {
                b::MM_INDEX => g.index = (g.hi << 31) | u64::from(v & 0x7fff_ffff),
                b::MM_INDEX_HI => {
                    g.hi = u64::from(v);
                    g.index = (g.hi << 31) | (g.index & 0x7fff_ffff);
                }
                b::MM_DATA => {
                    let index = g.index;
                    g.vram.insert(index, v);
                }
                gmc::CP_HQD_DEQUEUE_REQUEST if v != 0 && g.dequeue_completes => {
                    g.regs.insert(gmc::CP_HQD_ACTIVE, 0);
                }
                _ => {}
            }
        }
        fn delay_us(&mut self, _us: u32) {}
    }

    use polaris_regs::gfx_8_0::mm as gmc;

    impl DoorbellBar for FakeBar {
        fn write32(&mut self, offset: usize, value: u32) -> Result<(), String> {
            let mut g = self.0.borrow_mut();
            g.bells.push((offset, value));
            let control = *g.regs.get(&g::CP_HQD_PQ_DOORBELL_CONTROL).unwrap_or(&0);
            let routed = f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_EN.get(control) == 1
                && f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_OFFSET.get(control) as usize
                    == offset / 4;
            if g.execute && routed {
                g.run_queue();
            } else if g.execute {
                g.regs.insert(g::CP_HQD_ERROR, 3);
            }
            Ok(())
        }
    }

    struct SharedHost(Rc<RefCell<HashMap<u64, u32>>>);
    impl HostMem for SharedHost {
        fn bus_addr(&self) -> u64 {
            IOVA
        }
        fn len(&self) -> usize {
            4096
        }
        fn read32(&self, off: usize) -> u32 {
            *self.0.borrow().get(&(IOVA + off as u64)).unwrap_or(&0)
        }
        fn write32(&self, off: usize, v: u32) {
            self.0.borrow_mut().insert(IOVA + off as u64, v);
        }
    }

    fn run(inner: &Rc<RefCell<Inner>>, ucode: u32) -> Result<KcqReport, Error> {
        run_watched(inner, ucode, false)
    }

    fn run_watched(
        inner: &Rc<RefCell<Inner>>,
        ucode: u32,
        watch_reads_after_host: bool,
    ) -> Result<KcqReport, Error> {
        let mut card = FakeCard(inner.clone());
        let mut bar = FakeBar(inner.clone());
        let host = SharedHost(inner.borrow().host.clone());
        probe_kcq(
            &mut card,
            Some(&mut bar),
            MC,
            TABLES,
            &host,
            ucode,
            &mut |line| {
                if watch_reads_after_host && line.starts_with("U: host proof") {
                    inner.borrow_mut().watch_reads = true;
                }
            },
        )
    }

    #[test]
    fn user_queue_executes_with_its_own_vmid() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        let report = run(&inner, 0x5fe).unwrap();
        assert_eq!(report.proof, PROOF);
        assert_eq!(report.release, RELEASE);
        assert_eq!(report.rptr, WPTR);
        assert_eq!(report.hqd_error, 0);
        assert_eq!(report.fault, 0);
        let g = inner.borrow();
        assert_eq!(g.bells, vec![(DOORBELL_BYTE, WPTR)]);
        assert_eq!(*g.regs.get(&gmc::CP_HQD_VMID).unwrap(), 1);
        assert!(g.writes.iter().all(|&(r, _)| r != gmc::RLC_CP_SCHEDULERS));
        assert_eq!(*g.regs.get(&m::VM_CONTEXT1_CNTL).unwrap(), 0);
        assert_eq!(*g.host.borrow().get(&IOVA).unwrap(), PROOF);
        assert_eq!(*g.host.borrow().get(&(IOVA + 8)).unwrap(), RELEASE);
        assert_eq!(*g.host.borrow().get(&(IOVA + 4)).unwrap(), GUARD);
        assert_eq!(*g.host.borrow().get(&(IOVA + 12)).unwrap(), GUARD);
    }

    #[test]
    fn missing_mec_firmware_refuses_before_writes() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        let error = run(&inner, 0x180).unwrap_err();
        assert_eq!(error, Error::MissingMecFirmware(0x180));
        assert!(inner.borrow().bells.is_empty());
        assert!(inner.borrow().writes.is_empty());
    }

    #[test]
    fn missing_execution_times_out_with_write_only_teardown() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().execute = false;
        let error = run(&inner, 0x5fe).unwrap_err();
        assert_eq!(
            error,
            Error::Timeout {
                proof: 0,
                release: 0
            }
        );
        let g = inner.borrow();
        assert!(g
            .writes
            .iter()
            .any(|&(r, v)| r == gmc::CP_HQD_DEQUEUE_REQUEST && v == 1));
        assert_ne!(*g.regs.get(&gmc::CP_MEC_CNTL).unwrap() & (1 << 30), 0);
        assert_eq!(*g.regs.get(&m::VM_CONTEXT1_CNTL).unwrap(), 0);
        assert_eq!(g.host.borrow().get(&IOVA), Some(&0));
    }

    #[test]
    fn ring_pte_allows_pm4_instruction_fetch() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        run(&inner, 0x5fe).unwrap();
        let g = inner.borrow();
        let (_, flags) = g.translate_va(VA_RING).expect("ring traducido");
        assert_ne!(flags & polaris_pro_core::vm::pte::EXECUTABLE, 0);
        assert_ne!(flags & polaris_pro_core::vm::pte::READABLE, 0);
        assert_ne!(flags & polaris_pro_core::vm::pte::WRITEABLE, 0);
    }

    #[test]
    fn mqd_uses_vmid0_and_doorbell_field_uses_an_index() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        run(&inner, 0x5fe).unwrap();
        let g = inner.borrow();
        let base = u64::from(*g.regs.get(&gmc::CP_MQD_BASE_ADDR).unwrap())
            | u64::from(*g.regs.get(&gmc::CP_MQD_BASE_ADDR_HI).unwrap()) << 32;
        assert_eq!(base, MC + TABLES + MQD_OFF);
        assert_eq!(
            f::CP_MQD_CONTROL::VMID.get(*g.regs.get(&gmc::CP_MQD_CONTROL).unwrap()),
            0
        );
        assert_eq!(
            f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_OFFSET
                .get(*g.regs.get(&gmc::CP_HQD_PQ_DOORBELL_CONTROL).unwrap()),
            4
        );
    }

    #[test]
    fn dequeue_timeout_is_a_failure_not_an_ok_report() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().dequeue_completes = false;
        let error = run(&inner, 0x5fe).unwrap_err();
        assert!(matches!(error, Error::DequeueTimeout));
    }

    #[test]
    fn timeout_cleanup_does_not_read_gpu_registers() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().execute = false;
        let error = run_watched(&inner, 0x5fe, true).unwrap_err();
        assert!(matches!(error, Error::Timeout { .. }));
        assert_eq!(inner.borrow().reads_after_host, 0);
    }

    #[test]
    fn fence_without_write_data_cannot_pass() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().skip_write = true;
        let error = run(&inner, 0x5fe).unwrap_err();
        assert_eq!(
            error,
            Error::Timeout {
                proof: 0,
                release: RELEASE
            }
        );
    }

    #[test]
    fn active_queue_is_not_overwritten() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().regs.insert(gmc::CP_HQD_ACTIVE, 1);
        let error = run(&inner, 0x5fe).unwrap_err();
        assert_eq!(error, Error::ActiveQueue(1));
        assert!(inner.borrow().bells.is_empty());
        assert_eq!(
            inner
                .borrow()
                .regs
                .get(&m::VM_CONTEXT1_CNTL)
                .copied()
                .unwrap_or(0),
            0
        );
    }
}
