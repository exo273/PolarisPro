// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 5, etapa U: cola de cómputo de usuario (KCQ) con su propio VMID.
//!
//! A diferencia de la KIQ de la fase 3 (MEC1/pipe1/q0, VMID0, scheduler KMD),
//! esta cola usa `CP_HQD_VMID = 8` y HWS elige su ranura: el anillo, el EOP y
//! el write-back son direcciones virtuales del proceso, y el fence llega a una
//! página host mapeada por esa misma VM. En el camino HWS el MQD vive en una
//! página host publicada por GART/VMID0 (`q->gart_mqd_addr` en KFD), no en una
//! dirección MC de VRAM ni en una VA exclusiva de VMID8. Receta:
//! `init_mqd`/`__update_mqd`
//! de `kfd_mqd_manager_vi.c` y `kgd_hqd_load` de `amdgpu_amdkfd_gfx_v8.c`
//! (Linux v6.12). No toca `RLC_CP_SCHEDULERS`: eso es solo para la KIQ.

use polaris_atombios::atom::Card;
use polaris_pm4::{gfx, Stream};
use polaris_pro_core::vm::{Access, Backing, Vm, Write, PAGE, PD_BYTES, PT_BYTES};
use polaris_regs::{
    gfx_8_0::{fields as f, mm as g},
    gmc_8_1::mm as m,
    oss_3_0::{fields as of, mm as o},
};

use crate::compute::{DoorbellBar, ResetTarget};
use crate::gart::GART_START;
use crate::rings::HostMem;
use crate::runlist::QueueMap;
use crate::smu_load::{flush_hdp, invalidate_hdp, wait_for, Vram, TIMEOUT_US};
use crate::vm_context;

/// Dwords publicados en el anillo de usuario (dos paquetes y relleno NOP).
pub const WPTR: u32 = 32;
/// Índice de doorbell de esta cola. La KIQ usa el 0; no se comparten.
pub const DOORBELL_INDEX: u32 = 4;
/// El mismo doorbell expresado como desplazamiento en bytes dentro de BAR2.
pub const DOORBELL_BYTE: usize = DOORBELL_INDEX as usize * 4;
/// GFX8 reserva VMIDs 1..7 para gráficos y 8..15 para KFD/HWS.
pub const HWS_VMID: u32 = 8;
/// PD + PT + ring/MQD/EOP/WB/dummy, por cola.
pub const REGION_BYTES: u64 = 0x47000;
/// Salida VMID8 + IB MES + MQD HWS en tres páginas host consecutivas.
pub const HOST_BYTES: usize = 3 * PAGE as usize;
pub const RUNLIST_IB_HOST_OFFSET: usize = PAGE as usize;
pub const HWS_MQD_HOST_OFFSET: usize = 2 * PAGE as usize;
pub const RUNLIST_IB_GTT: u64 = GART_START + PAGE;
pub const HWS_MQD_GTT: u64 = GART_START + 2 * PAGE;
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
/// Recuperación: marca escrita después de la puerta (no debe llegar nunca).
const AFTER: u32 = 0x4b43_5103;
/// Puerta en la página WB (VRAM): vale 0 y la cola espera 1.
const GATE_OFF: u64 = 8;
const OUT_AFTER: usize = 16;
/// Cuánto se observa la cola colgada y, después del reset, la puerta abierta.
pub const HANG_US: u32 = 10_000;
pub const OPEN_GATE_US: u32 = 20_000;
/// W: segunda cola concurrente. VMID9 (KFD/HWS reserva 8..15), doorbell 5.
pub const HWS_VMID9: u32 = 9;
pub const DOORBELL9_INDEX: u32 = 5;
const PROOF9: u32 = 0x4b43_5109;
const RELEASE9: u32 = 0x4b43_510a;
/// W: host de 6 páginas para dos colas: [out8, IB8, MQD8, out9, IB9, MQD9].
pub const HOST2_BYTES: usize = 6 * PAGE as usize;
pub const OUT8_HOST_OFF: usize = 0;
pub const IB8_HOST_OFF: usize = PAGE as usize;
pub const MQD8_HOST_OFF: usize = 2 * PAGE as usize;
pub const OUT9_HOST_OFF: usize = 3 * PAGE as usize;
pub const IB9_HOST_OFF: usize = 4 * PAGE as usize;
pub const MQD9_HOST_OFF: usize = 5 * PAGE as usize;
/// W: GTT de los IB/MQD de las dos colas (4 PTE GART, VMID0).
pub const IB8_GTT: u64 = GART_START + PAGE;
pub const MQD8_GTT: u64 = GART_START + 2 * PAGE;
pub const IB9_GTT: u64 = GART_START + 3 * PAGE;
pub const MQD9_GTT: u64 = GART_START + 4 * PAGE;

/// `SH_MEM_CONFIG` del VMID8 de la KCQ, verificado al bit contra amdgpu.
///
/// HWS (QPD de CPSCH, `kfd_device_queue_manager_vi.c`): `MTYPE_UC` por defecto
/// y APE1, alineación `UNALIGNED`; sin `ADDRESS_MODE` (GPUVM64 lo lleva
/// `sh_mem_bases`) ni `PRIVATE_ATC`. Directo (control, `gfx_v8_0_init_compute_vmid`):
/// añade `ADDRESS_MODE_HSA64`, `PRIVATE_ATC` y `MTYPE_CC`.
/// Campos (gfx_8_0_sh_mask.h): ADDRESS_MODE@0(2b), PRIVATE_ATC@2(1b),
/// ALIGNMENT_MODE@3(2b), DEFAULT_MTYPE@5(3b), APE1_MTYPE@8(3b).
/// Valores (gfx_8_0_enum.h): MTYPE_NC=1, MTYPE_CC=2, MTYPE_UC=3;
/// SH_MEM_ALIGNMENT_MODE_UNALIGNED=3, SH_MEM_ADDRESS_MODE_HSA64=2.
pub fn sh_mem_config(hws: bool) -> u32 {
    const MTYPE_CC: u32 = 2;
    const MTYPE_UC: u32 = 3;
    const UNALIGNED: u32 = 3; // SH_MEM_ALIGNMENT_MODE_UNALIGNED
    const HSA64: u32 = 2; // SH_MEM_ADDRESS_MODE_HSA64
    const ALIGN_SHIFT: u32 = 3;
    const DEF_MTYPE_SHIFT: u32 = 5;
    const APE1_MTYPE_SHIFT: u32 = 8;
    const ADDR_SHIFT: u32 = 0;
    const PRIVATE_ATC: u32 = 1 << 2;
    if hws {
        (UNALIGNED << ALIGN_SHIFT) | (MTYPE_UC << DEF_MTYPE_SHIFT) | (MTYPE_UC << APE1_MTYPE_SHIFT)
    } else {
        (HSA64 << ADDR_SHIFT)
            | PRIVATE_ATC
            | (UNALIGNED << ALIGN_SHIFT)
            | (MTYPE_CC << DEF_MTYPE_SHIFT)
    }
}

/// Datos que el MEC necesita para cargar esta KCQ desde la runlist.
/// La página host `HWS_MQD_HOST_OFFSET` debe estar publicada en `HWS_MQD_GTT`.
pub fn queue_map() -> QueueMap {
    QueueMap {
        doorbell_index: DOORBELL_INDEX,
        mqd_gtt: HWS_MQD_GTT,
        wptr_va: VA_WB + 4,
    }
}

pub type RunlistFn<'a> =
    dyn FnMut(&mut dyn Card, &mut dyn DoorbellBar, [u32; 4]) -> Result<(), String> + 'a;

/// Lo que respondió el MEC a `reset_queues` con la fence QUERY_STATUS ya escrita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetOutcome {
    /// `queue_doorbell_id0 == 0`: el MEC dice que descartó la cola.
    Discarded,
    /// `queue_doorbell_id0 != 0`: la cola no respondió y el MEC abandonó la
    /// orden (`check_preemption_failed`). En gfx8 KFD no tiene reset por cola
    /// y escala a un reset de la GPU (`kfd_hws_hang`).
    Abandoned(u32),
}

pub type ResetQueueFn<'a> = dyn FnMut(&mut dyn Card, &mut dyn DoorbellBar, ResetTarget) -> Result<ResetOutcome, String>
    + 'a;

/// PASID del proceso de U/ZK en MAP_PROCESS.
pub const KCQ_PASID: u32 = 1;
/// Tope para que una ranura baje CP_HQD_ACTIVE con MEC1 corriendo.
pub const SLOT_US: u32 = 10_000;

/// Escalón de la recuperación que sacó la cola de su ranura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Removal {
    /// `reset_queues` por PASID (`reset_queues_cpsch`).
    Pasid,
    /// `reset_queues` por doorbell (`gfx_v8_0_kcq_disable`).
    Doorbell,
    /// `CP_HQD_DEQUEUE_REQUEST = RESET_WAVES` en la ranura identificada
    /// (`kgd_hqd_destroy`).
    Dequeue,
}

/// W: mapa único de las dos colas concurrentes. Igual que `pm_send_runlist`
/// de KFD con dos procesos: UNA submission KIQ (SET_RESOURCES + un RUN_LIST
/// con process_cnt=2). KFD nunca envía RUN_LIST con una runlist activa
/// (`map_queues_cpsch` sale si `active_runlist`); en el HW un segundo
/// RUN_LIST encima de la primera dejó la KIQ colgada (run 20261207-032859).
pub type MapQueue2Fn<'a> =
    dyn FnMut(&mut dyn Card, &mut dyn DoorbellBar, [u32; 4]) -> Result<(), String> + 'a;
pub type UnmapQueue2Fn<'a> =
    dyn FnMut(&mut dyn Card, &mut dyn DoorbellBar) -> Result<(), String> + 'a;

/// Registros por slot HQD de MEC1/pipe0 que captura W al timeout (opt-in).
pub const W_SLOT_REGS: [(&str, u32); 8] = [
    ("ACTIVE", g::CP_HQD_ACTIVE),
    ("VMID", g::CP_HQD_VMID),
    ("RPTR", g::CP_HQD_PQ_RPTR),
    ("WPTR", g::CP_HQD_PQ_WPTR),
    ("DOORBELL", g::CP_HQD_PQ_DOORBELL_CONTROL),
    ("EOP_RPTR", g::CP_HQD_EOP_RPTR),
    ("EOP_WPTR", g::CP_HQD_EOP_WPTR),
    ("ERROR", g::CP_HQD_ERROR),
];

/// Foto del CP al timeout de W, antes del reset: estado global de la CPC y los
/// 8 slots HQD de MEC1/pipe0 (los que ofrece `HWS_QUEUE_MASK`). Distingue una
/// cola cargada y detenida (RPTR/EOP) de una que el HWS nunca cargó.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WCapture {
    pub cpc_status: u32,
    pub cpc_busy: u32,
    pub cpc_stalled: u32,
    pub slots: [[u32; 8]; 8],
}

/// Lee la foto del CP seleccionando cada slot por SRBM y restaura `srbm`.
pub fn capture_w(c: &mut dyn Card, srbm: u32) -> WCapture {
    let cpc_status = c.reg_read(g::CP_CPC_STATUS);
    let cpc_busy = c.reg_read(g::CP_CPC_BUSY_STAT);
    let cpc_stalled = c.reg_read(g::CP_CPC_STALLED_STAT1);
    let mut slots = [[0u32; 8]; 8];
    for (queue, slot) in slots.iter_mut().enumerate() {
        // MEC1 (MEID 1), pipe 0, cola `queue`.
        c.reg_write(
            o::SRBM_GFX_CNTL,
            of::SRBM_GFX_CNTL::QUEUEID.set(of::SRBM_GFX_CNTL::MEID.set(0, 1), queue as u32),
        );
        for (value, (_, reg)) in slot.iter_mut().zip(W_SLOT_REGS) {
            *value = c.reg_read(reg);
        }
    }
    c.reg_write(o::SRBM_GFX_CNTL, srbm);
    WCapture {
        cpc_status,
        cpc_busy,
        cpc_stalled,
        slots,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    MissingBar,
    MissingMecFirmware(u32),
    ActiveQueue(u32),
    Layout(String),
    Doorbell(String),
    Timeout {
        proof: u32,
        release: u32,
        diagnostic: Box<DeferredDiagnostic>,
        // Capturado ANTES del reset (solo si se pidió la captura pre-fault):
        // [STATUS, ADDR, MCCLIENT] del fault del GMC. No-nulo con VMID en el
        // status localiza un fault de la KCQ (VMID8); todo cero sin fault
        // apunta al estancamiento del EOP_FLUSH. La lectura del post-reset se
        // limpia con el reset de VFIO, así que solo esta captura decide.
        pre_fault: Option<[u32; 3]>,
        /// Solo W con la captura pedida: CPC + slots HQD de MEC1/pipe0.
        cp: Option<Box<WCapture>>,
    },
    DequeueTimeout,
    Check(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KcqReport {
    pub proof: u32,
    pub release: u32,
    pub rptr: u32,
    pub hqd_error: Option<u32>,
    pub fault: u32,
    /// Solo en la recuperación: cómo quedó la cola colgada y descartada.
    pub hang: Option<KcqHang>,
}

/// Cola colgada en WAIT_REG_MEM, descartada por `reset_queues` y comprobada con
/// la puerta abierta: ni la marca posterior ni la fence pueden aparecer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KcqHang {
    /// Lo que había en la salida tras `HANG_US` con la puerta cerrada.
    pub after_hung: u32,
    pub release_hung: u32,
    /// Lo mismo tras abrir la puerta `OPEN_GATE_US` después del reset.
    pub after_open: u32,
    pub release_open: u32,
    pub reset_us: u64,
    /// Doorbell que el MEC anotó al abandonar el reset. Con `Some`, la puerta
    /// no se abre y la cola solo se recupera con el reset del bus.
    pub abandoned: Option<u32>,
    /// Ranura MEC1/pipe0 donde el HWS cargó la cola (por MQD y doorbell).
    pub slot: Option<u32>,
    /// Por escalón (PASID, doorbell, dequeue): `Some(true)` si la ranura
    /// seguía activa después, `None` si no se intentó.
    pub still_active: [Option<bool>; 3],
    /// El escalón que la sacó; `None` si ninguno (puerta cerrada, bus).
    pub removed_by: Option<Removal>,
}

/// Ranura de MEC1/pipe0 con esta cola cargada: ACTIVE, el MQD de la cola y su
/// doorbell (`detect_queue_hang` + `queue_address` de KFD). No se adivina:
/// una ranura con otro MQD u otro doorbell no es esta cola. Restaura SRBM.
fn find_slot(c: &mut dyn Card, srbm: u32) -> Option<u32> {
    let mut found = None;
    for queue in 0..8u32 {
        c.reg_write(
            o::SRBM_GFX_CNTL,
            of::SRBM_GFX_CNTL::QUEUEID.set(of::SRBM_GFX_CNTL::MEID.set(0, 1), queue),
        );
        let active = c.reg_read(g::CP_HQD_ACTIVE) & 1 != 0;
        let mqd = u64::from(c.reg_read(g::CP_MQD_BASE_ADDR))
            | u64::from(c.reg_read(g::CP_MQD_BASE_ADDR_HI)) << 32;
        let bell = f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_OFFSET
            .get(c.reg_read(g::CP_HQD_PQ_DOORBELL_CONTROL));
        if active && mqd == HWS_MQD_GTT && bell == DOORBELL_INDEX {
            found = Some(queue);
            break;
        }
    }
    c.reg_write(o::SRBM_GFX_CNTL, srbm);
    found
}

/// Con MEC1 corriendo, espera a que la cola deje su ranura. `true` si sigue.
fn slot_stays(c: &mut dyn Card, state: &QueueState) -> bool {
    c.reg_write(
        g::CP_MEC_CNTL,
        f::CP_MEC_CNTL::MEC_ME1_HALT.set(state.mec, 0),
    );
    wait_for(c, SLOT_US, |c| find_slot(c, state.srbm).is_none()).is_none()
}

/// `kgd_hqd_destroy` con RESET_WAVES sobre la ranura ya identificada.
fn dequeue_slot(c: &mut dyn Card, state: &QueueState, queue: u32) -> bool {
    c.reg_write(
        o::SRBM_GFX_CNTL,
        of::SRBM_GFX_CNTL::QUEUEID.set(of::SRBM_GFX_CNTL::MEID.set(0, 1), queue),
    );
    // El IQ no puede tener una petición pendiente (hasta 500 us, como amdgpu).
    let _ = wait_for(c, 500, |c| {
        f::CP_HQD_DEQUEUE_REQUEST::IQ_REQ_PEND.get(c.reg_read(g::CP_HQD_DEQUEUE_REQUEST)) == 0
    });
    c.reg_write(g::CP_HQD_DEQUEUE_REQUEST, 2); // RESET_WAVES
    let done = wait_for(c, SLOT_US, |c| c.reg_read(g::CP_HQD_ACTIVE) & 1 == 0).is_some();
    c.reg_write(g::CP_HQD_DEQUEUE_REQUEST, 0);
    c.reg_write(o::SRBM_GFX_CNTL, state.srbm);
    done
}

/// Informe de la etapa W (dos colas KCQ concurrentes, VMID8 + VMID9).
/// `ok` exige que llegue el fence de AMBAS colas; cada cola tiene su propio
/// `proof`/`release` y su estado de fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KcqPairReport {
    /// Los dos fences llegaron (ambas colas ejecutaron) y no hubo fault.
    pub ok: bool,
    /// Estado de CP_HQD_ACTIVE tras publicar los WPTR.
    pub active: u32,
    /// `proof[i]`/`release[i]`: lo que vio en la página de salida de la cola i.
    pub proof: [u32; 2],
    pub release: [u32; 2],
    /// VM_CONTEXT1_PROTECTION_FAULT_STATUS global tras los fences (0 = sin
    /// fault; `>> 34` = VMID responsable si hubo).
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
    wptr_poll: u32,
    sh_mem: [u32; 4],
}

fn teardown(
    c: &mut dyn Card,
    state: &QueueState,
    responsive: bool,
    direct_hqd: bool,
    step: &mut dyn FnMut(&str),
) -> bool {
    step("U: teardown global; re-halt MEC");
    let drained = if direct_hqd {
        // Camino directo: nosotros elegimos la ranura (MEC1/pipe0/q0) y
        // publicamos su CP_HQD_ACTIVE=1, así que la desalojamos explícitamente.
        select_user(c);
        c.reg_write(g::CP_HQD_DEQUEUE_REQUEST, 1);
        let drained = responsive
            && wait_for(c, TIMEOUT_US, |c| c.reg_read(g::CP_HQD_ACTIVE) & 1 == 0).is_some();
        c.reg_write(g::CP_HQD_DEQUEUE_REQUEST, 0);
        c.reg_write(g::CP_HQD_PQ_RPTR, 0);
        c.reg_write(g::CP_HQD_PQ_WPTR, 0);
        drained
    } else {
        // Camino HWS: el MEC eligió la ranura de la cola de usuario (no
        // necesariamente MEC1/pipe0/q0) y en este HW el UNMAP_QUEUES deja
        // CP_HQD_ACTIVE latched en 1 en la ranura: ni esperar TIMEOUT_US*4
        // (corrida 230823) ni un dequeue explícito de software (corrida
        // 233231) lo bajan. amdgpu nunca lo lee tras el unmap: el fin del
        // unmap se valida en el callback (fence RUNLIST_DONE + check de
        // preemption queue_doorbell_id0, como check_preemption_failed). No se
        // toca CP_HQD de una ranura no elegida (ver
        // hws_unmap_failure_is_not_success_and_never_writes_a_guessed_hqd).
        true
    };
    c.reg_write(o::SRBM_GFX_CNTL, state.srbm);
    // Todo este estado se capturó antes de activar la cola: ninguna lectura
    // adicional puede bloquear el teardown tras un timeout de ejecución.
    c.reg_write(
        g::CP_MEC_CNTL,
        f::CP_MEC_CNTL::MEC_ME1_HALT.set(f::CP_MEC_CNTL::MEC_ME2_HALT.set(state.mec, 1), 1),
    );
    c.reg_write(g::CP_PQ_STATUS, state.pq_status);
    c.reg_write(g::CP_PQ_WPTR_POLL_CNTL, state.wptr_poll);
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_LOWER, state.doorbell_lower);
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_UPPER, state.doorbell_upper);
    // gfx_v8_0_init_compute_vmid: VMID8, no la selección SRBM previa.
    c.reg_write(o::SRBM_GFX_CNTL, of::SRBM_GFX_CNTL::VMID.set(0, HWS_VMID));
    for (reg, value) in [
        g::SH_MEM_CONFIG,
        g::SH_MEM_APE1_BASE,
        g::SH_MEM_APE1_LIMIT,
        g::SH_MEM_BASES,
    ]
    .into_iter()
    .zip(state.sh_mem)
    {
        c.reg_write(reg, value);
    }
    c.reg_write(o::SRBM_GFX_CNTL, state.srbm);
    c.reg_write(m::VM_CONTEXT1_CNTL, 0);
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1 << HWS_VMID);
    c.delay_us(50);
    drained
}

/// Después de un timeout no se hace ni una lectura GPU: el estado que se
/// necesitaba para cleanup ya está guardado. El plan opcional solo puede
/// producir una captura post-reset tras cerrar/reabrir VFIO; no es una captura
/// del estado original del timeout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeferredDiagnostic {
    pub srbm_select: u32,
    pub srbm_restore: u32,
    pub regs: [(&'static str, u32); 10],
}

pub fn deferred_timeout_diagnostic(srbm_restore: u32, hws: bool) -> DeferredDiagnostic {
    DeferredDiagnostic {
        srbm_select: 1 << 2,
        srbm_restore,
        regs: if hws {
            // HWS eligió la ranura: solo estado global, no un HQD arbitrario.
            [
                ("CP_MEC_CNTL", g::CP_MEC_CNTL),
                ("CP_CPC_STATUS", g::CP_CPC_STATUS),
                ("CP_CPC_BUSY_STAT", g::CP_CPC_BUSY_STAT),
                ("CP_PQ_STATUS", g::CP_PQ_STATUS),
                (
                    "CP_MEC_DOORBELL_RANGE_LOWER",
                    g::CP_MEC_DOORBELL_RANGE_LOWER,
                ),
                (
                    "CP_MEC_DOORBELL_RANGE_UPPER",
                    g::CP_MEC_DOORBELL_RANGE_UPPER,
                ),
                (
                    "VM_CONTEXT1_PROTECTION_FAULT_STATUS",
                    m::VM_CONTEXT1_PROTECTION_FAULT_STATUS,
                ),
                (
                    "VM_CONTEXT1_PROTECTION_FAULT_ADDR",
                    m::VM_CONTEXT1_PROTECTION_FAULT_ADDR,
                ),
                (
                    "VM_CONTEXT1_PROTECTION_FAULT_MCCLIENT",
                    m::VM_CONTEXT1_PROTECTION_FAULT_MCCLIENT,
                ),
                ("CP_PQ_WPTR_POLL_CNTL", g::CP_PQ_WPTR_POLL_CNTL),
            ]
        } else {
            [
                ("CP_HQD_ACTIVE", g::CP_HQD_ACTIVE),
                ("CP_HQD_PQ_RPTR", g::CP_HQD_PQ_RPTR),
                ("CP_HQD_PQ_WPTR", g::CP_HQD_PQ_WPTR),
                ("CP_HQD_ERROR", g::CP_HQD_ERROR),
                (
                    "VM_CONTEXT1_PROTECTION_FAULT_STATUS",
                    m::VM_CONTEXT1_PROTECTION_FAULT_STATUS,
                ),
                (
                    "VM_CONTEXT1_PROTECTION_FAULT_ADDR",
                    m::VM_CONTEXT1_PROTECTION_FAULT_ADDR,
                ),
                (
                    "VM_CONTEXT1_PROTECTION_FAULT_MCCLIENT",
                    m::VM_CONTEXT1_PROTECTION_FAULT_MCCLIENT,
                ),
                ("CP_HQD_VMID", g::CP_HQD_VMID),
                ("CP_MEC_CNTL", g::CP_MEC_CNTL),
                ("CP_HQD_PQ_DOORBELL_CONTROL", g::CP_HQD_PQ_DOORBELL_CONTROL),
            ]
        },
    }
}

/// Crea y ejecuta una cola de usuario con VMID8. `tables_vram` es el desplazamiento
/// de la región dentro de VRAM (PD/PT y las páginas de la cola). `out` es la página
/// host mapeada por VFIO cuya IOVA se instala como destino del WRITE_DATA/fence.
#[allow(clippy::too_many_arguments)]
pub fn probe_kcq(
    c: &mut dyn Card,
    bar: Option<&mut dyn DoorbellBar>,
    mc_base: u64,
    tables_vram: u64,
    out: &dyn HostMem,
    ucode_status: u32,
    // Some: enviar la runlist HWS aquí, después de preparar todos los recursos.
    // None: activación directa del HQD como control de laboratorio.
    map_queue: Option<&mut RunlistFn<'_>>,
    unmap_queue: Option<&mut RunlistFn<'_>>,
    // Some: recuperación. La cola se cuelga en una puerta, se descarta con
    // este callback (UNMAP_QUEUES reset_queues) en vez del UNMAP normal y se
    // comprueba que no continúa al abrir la puerta.
    reset_queue: Option<&mut ResetQueueFn<'_>>,
    // Si es true, un timeout lee los 3 registros de fault del GMC ANTES del
    // reset (captura original, no post-reset). Camina por el SRBM, no por la
    // vía de memoria, pero en una GPU colgada cualquier lectura tiene riesgo:
    // por eso el usuario debe pedirla explícitamente.
    capture_pre_fault: bool,
    step: &mut dyn FnMut(&str),
) -> Result<KcqReport, Error> {
    step("U: puerta BAR2/firmware/layout de la KCQ");
    if map_queue.is_some() != unmap_queue.is_some() {
        return Err(Error::Check(
            "HWS requiere callbacks de mapa y desalojo juntos".into(),
        ));
    }
    let hws = map_queue.is_some();
    if reset_queue.is_some() && !hws {
        return Err(Error::Check(
            "la recuperación necesita HWS: reset_queues va por la KIQ".into(),
        ));
    }
    let hang = reset_queue.is_some();
    let bar = bar.ok_or(Error::MissingBar)?;
    // MEC1 + JT1/JT2 (bits 1, 7, 8 de UcodeLoadStatus).
    if ucode_status & 0x182 != 0x182 {
        return Err(Error::MissingMecFirmware(ucode_status));
    }
    if !tables_vram.is_multiple_of(PAGE)
        || mc_base
            .checked_add(tables_vram + REGION_BYTES)
            .is_none_or(|end| end > mc_base + (8 << 30))
        || out.len() < if hws { HOST_BYTES } else { PAGE as usize }
        || !out.bus_addr().is_multiple_of(PAGE)
    {
        return Err(Error::Layout("región KCQ o página host inválida".into()));
    }
    // Inspeccionar la cola antes de escribir tablas o habilitar VMID8. La
    // sonda posee la GPU por VFIO, así que no puede cambiar hasta el commit.
    let srbm = c.reg_read(o::SRBM_GFX_CNTL);
    select_user(c);
    let active = c.reg_read(g::CP_HQD_ACTIVE);
    c.reg_write(o::SRBM_GFX_CNTL, srbm);
    if active & 1 != 0 {
        return Err(Error::ActiveQueue(active));
    }
    // update_qpd_vi para el QPD del proceso (GPUVM64, UC, sin PRIVATE_ATC).
    // gfx_v8_0_init_compute_vmid configura otro contexto y no es la fuente de
    // estos campos de MAP_PROCESS. El control directo conserva su receta previa.
    let sh_mem = [0x6000_6000, sh_mem_config(hws), 1, 0];
    let state = QueueState {
        srbm,
        sh_mem,
        pq_status: c.reg_read(g::CP_PQ_STATUS),
        doorbell_lower: c.reg_read(g::CP_MEC_DOORBELL_RANGE_LOWER),
        doorbell_upper: c.reg_read(g::CP_MEC_DOORBELL_RANGE_UPPER),
        mec: c.reg_read(g::CP_MEC_CNTL),
        wptr_poll: c.reg_read(g::CP_PQ_WPTR_POLL_CNTL),
    };
    step("U: SH_MEM de VMID8; HWS usa los campos QPD de update_qpd_vi");
    c.reg_write(o::SRBM_GFX_CNTL, of::SRBM_GFX_CNTL::VMID.set(0, HWS_VMID));
    for (reg, value) in [
        g::SH_MEM_BASES,
        g::SH_MEM_CONFIG,
        g::SH_MEM_APE1_BASE,
        g::SH_MEM_APE1_LIMIT,
    ]
    .into_iter()
    .zip(state.sh_mem)
    {
        c.reg_write(reg, value);
    }
    c.reg_write(o::SRBM_GFX_CNTL, state.srbm);
    let fb = mc_base;
    let vm = Vm::with_tables(
        HWS_VMID,
        fb + tables_vram,
        fb + tables_vram + PD_BYTES,
        VA,
        1,
    )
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
        // amdgpu/KFD aloja anillo, EOP y WPTR en el mismo BO y lo mapea con
        // execute: el CP trae el PM4 y el estado de end-of-pipe por la vía de
        // instruction fetch. Una PTE del EOP sin EXECUTABLE produce un fault de
        // protección (PROTECTIONS 0x20) al leer el buffer EOP bajo VMID8.
        (
            VA_EOP,
            Backing::Vram {
                mc: fb + tables_vram + EOP_OFF,
            },
            Access {
                read: true,
                write: true,
                execute: true,
            },
        ),
        (
            VA_WB,
            Backing::Vram {
                mc: fb + tables_vram + WB_OFF,
            },
            Access {
                read: true,
                write: true,
                execute: true,
            },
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

    step("U: escribir MQD con CP_HQD_VMID = 8 y anillo PM4");
    let idx = |reg: u32| (reg - g::CP_MQD_BASE_ADDR) as usize + 128;
    let mut mqd = [0u32; MQD_DW];
    mqd[0] = 0xc031_0800;
    mqd[11] = 1;
    for i in [23, 24, 26, 27] {
        mqd[i] = u32::MAX;
    }
    mqd[idx(g::CP_HQD_PERSISTENT_STATE)] = f::CP_HQD_PERSISTENT_STATE::PRELOAD_REQ.set(0, 1)
        | f::CP_HQD_PERSISTENT_STATE::PRELOAD_SIZE.set(0, 0x53);
    // KFD allocate_mqd usa GTT y CP_MQD_CONTROL.VMID queda en cero. HWS recibe
    // la dirección GART; el control directo conserva el respaldo MC de laboratorio.
    let mqd_addr = if hws {
        HWS_MQD_GTT
    } else {
        fb + tables_vram + MQD_OFF
    };
    mqd[idx(g::CP_MQD_BASE_ADDR)] = mqd_addr as u32 & !3;
    mqd[idx(g::CP_MQD_BASE_ADDR_HI)] = (mqd_addr >> 32) as u32;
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
    // __update_mqd guarda solo el índice; kgd_hqd_load activa DOORBELL_EN en
    // el camino directo. HWS lo configura al procesar MAP_QUEUES.
    mqd[idx(g::CP_HQD_PQ_DOORBELL_CONTROL)] = f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_OFFSET.set(
        f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_EN.set(0, u32::from(map_queue.is_none())),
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
    mqd[idx(g::CP_HQD_VMID)] = HWS_VMID;
    // En HWS no hay kgd_hqd_load que lea el WPTR anticipadamente. Se publica
    // solamente después de aceptar la runlist; el camino directo sí precarga.
    mqd[idx(g::CP_HQD_PQ_WPTR)] = if hws { 0 } else { WPTR };
    mqd[idx(g::CP_HQD_ACTIVE)] = u32::from(map_queue.is_none());
    for (i, &word) in mqd.iter().enumerate() {
        // Sombra MC solo para inspección/control directo. HWS lee la copia GTT.
        vram.write32(c, tables_vram + MQD_OFF + i as u64 * 4, word);
        if hws {
            out.write32(HWS_MQD_HOST_OFFSET + i * 4, word);
        }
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
    out.write32(OUT_AFTER, 0);
    let mut packet = [gfx::RING_NOP; WPTR as usize];
    let mut stream = Stream::new(&mut packet);
    gfx::write_data_mem(&mut stream, VA_OUT, PROOF).expect("caben");
    if hang {
        // gfx_v8_0_ring_emit_pipeline_sync en cómputo: espera el ME (pfp=false).
        gfx::wait_mem_eq(&mut stream, false, VA_WB + GATE_OFF, 1).expect("caben");
        gfx::write_data_mem(&mut stream, VA_OUT + OUT_AFTER as u64, AFTER).expect("caben");
    }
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

    step("U: seleccionar pipe0/q0 solo para control directo; HWS elegirá su ranura");
    select_user(c);
    step("U: rango doorbell MEC; commit directo solo si no hay runlist HWS");
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_LOWER, 0);
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_UPPER, 0x17 << 2);
    c.reg_write(
        g::CP_PQ_STATUS,
        f::CP_PQ_STATUS::DOORBELL_ENABLE.set(state.pq_status, 1),
    );
    // Como en la KIQ: evita que el sondeo de WPTR quede activo antes de que la
    // cola de usuario pueda publicar su propio valor.
    c.reg_write(
        g::CP_PQ_WPTR_POLL_CNTL,
        f::CP_PQ_WPTR_POLL_CNTL::EN.set(state.wptr_poll, 0),
    );
    let result = (|| -> Result<KcqReport, Error> {
        if let Some(map_queue) = map_queue {
            step("U: recursos listos; MAP_PROCESS/MAP_QUEUES mediante la KIQ");
            map_queue(c, bar, state.sh_mem).map_err(Error::Check)?;
            step("U: runlist MEC confirmada; no se reescribe el HQD");
        } else {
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
        if let Some(reset_queue) = reset_queue {
            return hang_and_reset(
                c,
                bar,
                &mut vram,
                tables_vram,
                out,
                &state,
                reset_queue,
                step,
            );
        }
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
            // Por defecto no se lee nada (teardown sin lecturas GPU). Si el
            // usuario pidió la captura, lee los 3 regs de fault del GMC
            // (latched, vía SRBM) ANTES del reset: es el único registro que
            // distingue un fault de la KCQ de un estancamiento en el EOP_FLUSH.
            let pre_fault = if capture_pre_fault {
                step("U: timeout host; captura pre-reset del fault GMC (opt-in)");
                Some([
                    c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS),
                    c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_ADDR),
                    c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_MCCLIENT),
                ])
            } else {
                step("U: timeout host; teardown sin lecturas GPU (plan post-reset opcional)");
                None
            };
            return Err(Error::Timeout {
                proof,
                release,
                diagnostic: Box::new(deferred_timeout_diagnostic(state.srbm, hws)),
                pre_fault,
                cp: None,
            });
        }
        if out.read32(4) != GUARD || out.read32(12) != GUARD {
            return Err(Error::Check("guarda host modificada".into()));
        }
        // Ya completó el camino host: ahora es seguro inspeccionar el HQD.
        invalidate_hdp(c);
        let report_rptr = vram.read32(c, tables_vram + WB_OFF);
        // HWS eligió la ranura: no se puede atribuir pipe0/q0 a esta cola.
        // El write-back de RPTR sí pertenece al MQD de esta KCQ. HQD_ERROR solo
        // se informa en el control directo, nunca como un cero inventado.
        let (rptr, hqd_error) = if hws {
            (report_rptr, None)
        } else {
            select_user(c);
            let rptr = c.reg_read(g::CP_HQD_PQ_RPTR);
            let hqd_error = c.reg_read(g::CP_HQD_ERROR);
            c.reg_write(o::SRBM_GFX_CNTL, state.srbm);
            (rptr, Some(hqd_error))
        };
        let fault = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
        step(&format!(
            "U: RPTR {rptr:#x}, report {report_rptr:#x}, HQD_ERROR {hqd_error:?}, fault {fault:#x}"
        ));
        if rptr != WPTR
            || report_rptr != WPTR
            || hqd_error.is_some_and(|error| error != 0)
            || fault != 0
        {
            return Err(Error::Check(format!(
                "RPTR {rptr:#x}, report {report_rptr:#x}, error {hqd_error:?}, fault {fault:#x}"
            )));
        }
        if let Some(unmap_queue) = unmap_queue {
            step("U: ejecución verificada; UNMAP_QUEUES por la KIQ");
            unmap_queue(c, bar, state.sh_mem).map_err(Error::Check)?;
            step("U: runlist desalojada y preemption MEC verificada");
        }
        Ok(KcqReport {
            proof,
            release,
            rptr,
            hqd_error,
            fault,
            hang: None,
        })
    })();
    let drained = teardown(c, &state, result.is_ok(), !hws, step);
    if result.is_ok() && !drained {
        return Err(Error::DequeueTimeout);
    }
    result
}

/// Recuperación de una KCQ colgada (`reset_queues_cpsch` de KFD). Exige la
/// marca previa, nada después de la puerta, el reset aceptado por el MEC y que
/// la cola no continúe al abrir la puerta. El llamador conserva las páginas
/// host hasta un reset del bus: esto prueba el descarte, no que el DMA paró.
#[allow(clippy::too_many_arguments)]
fn hang_and_reset(
    c: &mut dyn Card,
    bar: &mut dyn DoorbellBar,
    vram: &mut Vram,
    tables_vram: u64,
    out: &dyn HostMem,
    state: &QueueState,
    reset_queue: &mut ResetQueueFn<'_>,
    step: &mut dyn FnMut(&str),
) -> Result<KcqReport, Error> {
    let started = wait_for(c, TIMEOUT_US, |_c| out.read32(0) == PROOF);
    let proof = out.read32(0);
    if started.is_none() {
        return Err(Error::Timeout {
            proof,
            release: out.read32(8),
            diagnostic: Box::new(deferred_timeout_diagnostic(state.srbm, true)),
            pre_fault: None,
            cp: None,
        });
    }
    let moved = |_c: &mut dyn Card| out.read32(OUT_AFTER) != 0 || out.read32(8) != 0;
    let passed = wait_for(c, HANG_US, moved);
    let (after_hung, release_hung) = (out.read32(OUT_AFTER), out.read32(8));
    step(&format!(
        "KCQ colgada: marca {proof:#x}, después {after_hung:#x}, fence {release_hung:#x}"
    ));
    if passed.is_some() {
        return Err(Error::Check(format!(
            "la cola pasó la puerta cerrada (después {after_hung:#x}, fence {release_hung:#x}): no hubo cuelgue"
        )));
    }
    let t = std::time::Instant::now();
    let slot = find_slot(c, state.srbm);
    step(&format!(
        "KCQ: ranura identificada {slot:?} (MQD {HWS_MQD_GTT:#x}, doorbell {DOORBELL_INDEX})"
    ));
    let mut still_active = [None; 3];
    let mut removed_by = None;
    let mut abandoned = None;
    // Escalones 1 y 2 por la KIQ; el 3 escribe solo la ranura identificada.
    for (i, (target, removal)) in [
        (ResetTarget::Pasid(KCQ_PASID), Removal::Pasid),
        (ResetTarget::Doorbell(DOORBELL_INDEX), Removal::Doorbell),
    ]
    .into_iter()
    .enumerate()
    {
        step(&format!("KCQ: UNMAP_QUEUES reset_queues {target:?}"));
        let outcome = reset_queue(c, bar, target)
            .map_err(|e| Error::Check(format!("reset_queues {target:?}: {e}")))?;
        if let ResetOutcome::Abandoned(doorbell) = outcome {
            abandoned = Some(doorbell);
            break;
        }
        let stays = slot.is_some() && slot_stays(c, state);
        still_active[i] = Some(stays);
        if !stays {
            removed_by = Some(removal);
            break;
        }
    }
    if removed_by.is_none() && abandoned.is_none() {
        if let Some(queue) = slot {
            step(&format!("KCQ: DEQUEUE RESET_WAVES en MEC1/pipe0/q{queue}"));
            let gone = dequeue_slot(c, state, queue) && !slot_stays(c, state);
            still_active[2] = Some(!gone);
            if gone {
                removed_by = Some(Removal::Dequeue);
            }
        }
    }
    let reset_us = t.elapsed().as_micros() as u64;
    if removed_by.is_none() {
        // La cola sigue en su ranura (o el MEC la abandonó): abrir la puerta la
        // dejaría correr. MEC1 a HALT y el llamador escala al reset del bus con
        // las páginas aún mapeadas.
        c.reg_write(
            g::CP_MEC_CNTL,
            f::CP_MEC_CNTL::MEC_ME1_HALT.set(state.mec, 1),
        );
        step(&format!(
            "KCQ: la cola sigue (abandono {abandoned:?}, ranura {slot:?}, {still_active:?}); puerta cerrada, escalar al bus"
        ));
        return Ok(KcqReport {
            proof,
            release: release_hung,
            rptr: 0,
            hqd_error: None,
            fault: 0,
            hang: Some(KcqHang {
                after_hung,
                release_hung,
                after_open: after_hung,
                release_open: release_hung,
                reset_us,
                abandoned,
                slot,
                still_active,
                removed_by,
            }),
        });
    }
    // MEC1 ya corre (slot_stays lo soltó): una cola viva podría seguir.
    step("KCQ: abrir la puerta; la cola descartada no puede seguir");
    vram.write32(c, tables_vram + WB_OFF + GATE_OFF, 1);
    flush_hdp(c);
    let resumed = wait_for(c, OPEN_GATE_US, moved);
    let (after_open, release_open) = (out.read32(OUT_AFTER), out.read32(8));
    let hang = KcqHang {
        after_hung,
        release_hung,
        after_open,
        release_open,
        reset_us,
        abandoned: None,
        slot,
        still_active,
        removed_by,
    };
    if resumed.is_some() {
        return Err(Error::Check(format!(
            "la cola siguió tras reset_queues: {hang:x?}"
        )));
    }
    if out.read32(4) != GUARD || out.read32(12) != GUARD {
        return Err(Error::Check("guarda host modificada".into()));
    }
    invalidate_hdp(c);
    let rptr = vram.read32(c, tables_vram + WB_OFF);
    Ok(KcqReport {
        proof,
        release: release_open,
        rptr,
        hqd_error: None,
        fault: c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS),
        hang: Some(hang),
    })
}

/// Etapa W: dos colas KCQ concurrentes (VMID8 y VMID9), cada una con su propio
/// VMID, anillo, EOP, write-back, página de salida y fence. El registro en la
/// runlist del MEC sigue el flujo de KFD (una submission por mapa: el primero
/// con SET_RESOURCES de la máscara completa y el segundo con la
/// reconstrucción completa del IB, PASID distinto por proceso y sin
/// reemitir SET_RESOURCES) y quedan activas a la vez; se publican los dos
/// WPTR y se suenan los dos doorbells, y el pase exige que llegue el fence
/// de AMBAS.
///
/// A diferencia de U (una cola), esto demuestra ejecución concurrente real de
/// dos colas de usuario con VMIDs distintos: la prueba de "memoria por proceso"
/// de la fase 5. Las dos colas comparten la misma ventana VA (diferentes VMIDs,
/// backings distintos en VRAM y en la página host de salida).
#[allow(clippy::too_many_arguments)]
pub fn probe_kcq_pair(
    c: &mut dyn Card,
    bar: Option<&mut dyn DoorbellBar>,
    mc_base: u64,
    tables_vram: u64,
    host: &dyn HostMem,
    ucode_status: u32,
    map_queue: Option<&mut MapQueue2Fn<'_>>,
    unmap_queue: Option<&mut UnmapQueue2Fn<'_>>,
    pre_fault: bool,
    step: &mut dyn FnMut(&str),
) -> Result<KcqPairReport, Error> {
    step("W: puerta BAR2/firmware/layout de 2 KCQ");
    if map_queue.is_some() != unmap_queue.is_some() {
        return Err(Error::Check(
            "HWS requiere callbacks de mapa y desalojo juntos".into(),
        ));
    }
    let bar = bar.ok_or(Error::MissingBar)?;
    if ucode_status & 0x182 != 0x182 {
        return Err(Error::MissingMecFirmware(ucode_status));
    }
    if !tables_vram.is_multiple_of(PAGE)
        || mc_base
            .checked_add(tables_vram + 2 * REGION_BYTES)
            .is_none_or(|end| end > mc_base + (8 << 30))
        || host.len() < HOST2_BYTES
        || !host.bus_addr().is_multiple_of(PAGE)
    {
        return Err(Error::Layout("región KCQ2 o host inválido".into()));
    }
    let srbm = c.reg_read(o::SRBM_GFX_CNTL);
    select_user(c);
    let active = c.reg_read(g::CP_HQD_ACTIVE);
    c.reg_write(o::SRBM_GFX_CNTL, srbm);
    if active & 1 != 0 {
        // Esperado tras U: el UNMAP_QUEUES gestionado por el MEC deja
        // CP_HQD_ACTIVE latched en 1 en MEC1/pipe0/q0 (corridas HW 221655,
        // 230823 y 233231: ni el wait de 400 ms ni el dequeue explícito lo
        // bajan). amdgpu nunca lo lee tras el unmap: valida con el check de
        // preemption (queue_doorbell_id0), que pasó en las tres corridas.
        // Las ranuras las asigna el MEC (no las duplica); si no puede
        // asignar, el fence del mapa de W timeouts limpio. Se registra y se
        // continúa.
        step(&format!(
            "W: MEC1/pipe0/q0 ACTIVE {active:#x} (residuo latched de U; continúo)"
        ));
    }
    let fb = mc_base;
    let idx = |reg: u32| (reg - g::CP_MQD_BASE_ADDR) as usize + 128;
    let vmid = [HWS_VMID, HWS_VMID9];
    let proof = [PROOF, PROOF9];
    let release = [RELEASE, RELEASE9];
    let doorbell = [DOORBELL_INDEX, DOORBELL9_INDEX];
    let out_off = [OUT8_HOST_OFF, OUT9_HOST_OFF];
    let mqd_gtt = [MQD8_GTT, MQD9_GTT];
    let mqd_off = [MQD8_HOST_OFF, MQD9_HOST_OFF];
    let tables = [tables_vram, tables_vram + REGION_BYTES];
    let sh_mem = [0x6000_6000u32, sh_mem_config(true), 1, 0];
    let state = QueueState {
        srbm,
        sh_mem,
        pq_status: c.reg_read(g::CP_PQ_STATUS),
        doorbell_lower: c.reg_read(g::CP_MEC_DOORBELL_RANGE_LOWER),
        doorbell_upper: c.reg_read(g::CP_MEC_DOORBELL_RANGE_UPPER),
        mec: c.reg_read(g::CP_MEC_CNTL),
        wptr_poll: c.reg_read(g::CP_PQ_WPTR_POLL_CNTL),
    };
    // SH_MEM del proceso (GPUVM64, UC) para AMBOS VMIDs.
    for v in [HWS_VMID, HWS_VMID9] {
        c.reg_write(o::SRBM_GFX_CNTL, of::SRBM_GFX_CNTL::VMID.set(0, v));
        for (reg, value) in [
            g::SH_MEM_BASES,
            g::SH_MEM_CONFIG,
            g::SH_MEM_APE1_BASE,
            g::SH_MEM_APE1_LIMIT,
        ]
        .into_iter()
        .zip(sh_mem)
        {
            c.reg_write(reg, value);
        }
    }
    c.reg_write(o::SRBM_GFX_CNTL, srbm);
    let mut vram = Vram::new();
    for q in 0..2 {
        step(&format!(
            "W: cola {q} (VMID{}): PD/PT + ring/EOP/WB/salida",
            vmid[q]
        ));
        let vm = Vm::with_tables(vmid[q], fb + tables[q], fb + tables[q] + PD_BYTES, VA, 1)
            .map_err(|e| Error::Layout(format!("VM: {e:?}")))?;
        for off in (0..PD_BYTES).step_by(4) {
            vram.write32(c, tables[q] + off, 0);
        }
        for off in (0..PT_BYTES).step_by(4) {
            vram.write32(c, tables[q] + PD_BYTES + off, 0);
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
                    mc: fb + tables[q] + RING_OFF,
                },
                // El CP hace instruction fetch del PM4 del anillo: una PTE RW
                // sin EXECUTABLE provoca una protección antes de la escritura.
                Access {
                    read: true,
                    write: true,
                    execute: true,
                },
            ),
            (
                VA_EOP,
                Backing::Vram {
                    mc: fb + tables[q] + EOP_OFF,
                },
                Access {
                    read: true,
                    write: true,
                    execute: true,
                },
            ),
            (
                VA_WB,
                Backing::Vram {
                    mc: fb + tables[q] + WB_OFF,
                },
                Access {
                    read: true,
                    write: true,
                    execute: true,
                },
            ),
            (
                VA_OUT,
                Backing::System {
                    bus: host.bus_addr() + out_off[q] as u64,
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
        // MQD (GART) + sombra host, con CP_HQD_VMID y DOORBELL de esta cola.
        let mut mqd = [0u32; MQD_DW];
        mqd[0] = 0xc031_0800;
        mqd[11] = 1;
        for i in [23, 24, 26, 27] {
            mqd[i] = u32::MAX;
        }
        mqd[idx(g::CP_HQD_PERSISTENT_STATE)] = f::CP_HQD_PERSISTENT_STATE::PRELOAD_REQ.set(0, 1)
            | f::CP_HQD_PERSISTENT_STATE::PRELOAD_SIZE.set(0, 0x53);
        mqd[idx(g::CP_MQD_BASE_ADDR)] = mqd_gtt[q] as u32 & !3;
        mqd[idx(g::CP_MQD_BASE_ADDR_HI)] = (mqd_gtt[q] >> 32) as u32;
        mqd[idx(g::CP_MQD_CONTROL)] = f::CP_MQD_CONTROL::MTYPE.set(1 << 8, 3);
        let ring = VA_RING >> 8;
        mqd[idx(g::CP_HQD_PQ_BASE)] = ring as u32;
        mqd[idx(g::CP_HQD_PQ_BASE_HI)] = (ring >> 32) as u32;
        let mut pq = 0;
        pq = f::CP_HQD_PQ_CONTROL::QUEUE_SIZE.set(pq, 9);
        pq = f::CP_HQD_PQ_CONTROL::RPTR_BLOCK_SIZE.set(pq, 5);
        pq = f::CP_HQD_PQ_CONTROL::MTYPE.set(pq, 3);
        mqd[idx(g::CP_HQD_PQ_CONTROL)] = pq;
        mqd[idx(g::CP_HQD_PQ_RPTR_REPORT_ADDR)] = VA_WB as u32 & !3;
        mqd[idx(g::CP_HQD_PQ_RPTR_REPORT_ADDR_HI)] = (VA_WB >> 32) as u32 & 0xffff;
        mqd[idx(g::CP_HQD_PQ_WPTR_POLL_ADDR)] = (VA_WB + 4) as u32 & !3;
        mqd[idx(g::CP_HQD_PQ_WPTR_POLL_ADDR_HI)] = ((VA_WB + 4) >> 32) as u32 & 0xffff;
        mqd[idx(g::CP_HQD_PQ_DOORBELL_CONTROL)] = f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_OFFSET
            .set(
                f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_EN.set(0, 0),
                doorbell[q],
            );
        let eop = VA_EOP >> 8;
        mqd[idx(g::CP_HQD_EOP_BASE_ADDR)] = eop as u32;
        mqd[idx(g::CP_HQD_EOP_BASE_ADDR_HI)] = (eop >> 32) as u32;
        mqd[idx(g::CP_HQD_EOP_CONTROL)] =
            f::CP_HQD_EOP_CONTROL::EOP_SIZE.set(0, 9) | f::CP_HQD_EOP_CONTROL::MTYPE.set(0, 3);
        mqd[idx(g::CP_HQD_IB_CONTROL)] = f::CP_HQD_IB_CONTROL::MIN_IB_AVAIL_SIZE.set(0, 3)
            | f::CP_HQD_IB_CONTROL::MTYPE.set(0, 3);
        mqd[idx(g::CP_HQD_IQ_TIMER)] = f::CP_HQD_IQ_TIMER::MTYPE.set(0, 3);
        mqd[idx(g::CP_HQD_CTX_SAVE_CONTROL)] = f::CP_HQD_CTX_SAVE_CONTROL::MTYPE.set(0, 3);
        mqd[idx(g::CP_HQD_EOP_RPTR)] = f::CP_HQD_EOP_RPTR::INIT_FETCHER.set(0, 1);
        let quantum = f::CP_HQD_QUANTUM::QUANTUM_EN.set(0, 0);
        let quantum = f::CP_HQD_QUANTUM::QUANTUM_SCALE.set(quantum, 1);
        // Sin área de CWSR ni CTX_SAVE (el MQD no define ninguna), un tick de
        // quantum expira la cola al punto de chequeo; con dos colas pendientas el
        // MEC las puede matar entre sí (235909: la cola 9 nunca corrió y la 8 se
        // quedó sin su RELEASE_MEM). amdgpu/KFD solo habilita el quantum cuando
        // existe el área; aquí va deshabilitado para que cada cola corra hasta el
        // fin (las colas no se compiten por preemption en esta prueba).
        mqd[idx(g::CP_HQD_QUANTUM)] = f::CP_HQD_QUANTUM::QUANTUM_DURATION.set(quantum, 1);
        mqd[idx(g::CP_HQD_VMID)] = u32::from(vmid[q]);
        // HWS: el usuario publica el WPTR después de aceptar la runlist.
        mqd[idx(g::CP_HQD_PQ_WPTR)] = 0;
        mqd[idx(g::CP_HQD_ACTIVE)] = 0;
        for (d, &word) in mqd.iter().enumerate() {
            vram.write32(c, tables[q] + MQD_OFF + d as u64 * 4, word);
            host.write32(mqd_off[q] + d * 4, word);
        }
        for i in 0..1024u64 {
            vram.write32(c, tables[q] + RING_OFF + i * 4, gfx::RING_NOP);
            vram.write32(c, tables[q] + EOP_OFF + i * 4, 0);
        }
        for i in 0..4u64 {
            vram.write32(c, tables[q] + WB_OFF + i * 4, 0);
        }
        host.write32(out_off[q], 0);
        host.write32(out_off[q] + 4, GUARD);
        host.write32(out_off[q] + 8, 0);
        host.write32(out_off[q] + 12, GUARD);
        let mut packet = [gfx::RING_NOP; WPTR as usize];
        let mut stream = Stream::new(&mut packet);
        gfx::write_data_mem(&mut stream, VA_OUT, proof[q]).expect("caben");
        gfx::fence_compute(
            &mut stream,
            VA_OUT + 8,
            u64::from(release[q]),
            gfx::FenceFlags::default(),
        )
        .expect("caben");
        for (i, &word) in packet.iter().enumerate() {
            vram.write32(c, tables[q] + RING_OFF + i as u64 * 4, word);
        }
        flush_hdp(c);
        vm_context::enable(c, &vm, fb + tables[q] + DUMMY_OFF)
            .map_err(|e| Error::Layout(e.into()))?;
    }
    select_user(c);
    // Rango de doorbell que cubre los dos doorbells (4 y 5).
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_LOWER, 0);
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_UPPER, 0x17 << 2);
    c.reg_write(
        g::CP_PQ_STATUS,
        f::CP_PQ_STATUS::DOORBELL_ENABLE.set(state.pq_status, 1),
    );
    c.reg_write(
        g::CP_PQ_WPTR_POLL_CNTL,
        f::CP_PQ_WPTR_POLL_CNTL::EN.set(state.wptr_poll, 0),
    );
    let result = (|| -> Result<KcqPairReport, Error> {
        if let Some(map_queue) = map_queue {
            step("W: recursos listos; una runlist con los 2 procesos vía KIQ");
            map_queue(c, bar, sh_mem).map_err(|e| Error::Check(format!("HWS runlist W: {e}")))?;
            step("W: runlist con VMID8 y VMID9 confirmada");
        }
        c.reg_write(o::SRBM_GFX_CNTL, srbm);
        c.reg_write(
            g::CP_MEC_CNTL,
            f::CP_MEC_CNTL::MEC_ME1_HALT.set(state.mec, 0),
        );
        c.delay_us(50);
        // Publicar los dos WPTR y sonar los dos doorbells: ambas colas activas.
        for q in 0..2 {
            vram.write32(c, tables[q] + WB_OFF + 4, WPTR);
        }
        flush_hdp(c);
        for q in 0..2 {
            bar.write32(doorbell[q] as usize * 4, WPTR)
                .map_err(Error::Doorbell)?;
        }
        // El camino de fallo no consulta registros: espera solo memoria host.
        let elapsed = wait_for(c, TIMEOUT_US, |_c| {
            host.read32(OUT8_HOST_OFF) == PROOF
                && host.read32(OUT8_HOST_OFF + 8) == RELEASE
                && host.read32(OUT9_HOST_OFF) == PROOF9
                && host.read32(OUT9_HOST_OFF + 8) == RELEASE9
        });
        let proof0 = host.read32(OUT8_HOST_OFF);
        let release0 = host.read32(OUT8_HOST_OFF + 8);
        let proof1 = host.read32(OUT9_HOST_OFF);
        let release1 = host.read32(OUT9_HOST_OFF + 8);
        step(&format!(
            "W: proof8 {proof0:#x}/rel8 {release0:#x}, proof9 {proof1:#x}/rel9 {release1:#x}, espera {elapsed:?}"
        ));
        if elapsed.is_none() {
            // Por defecto no se lee nada (teardown sin lecturas GPU). Con la
            // captura pedida se leen los 3 registros de fault del GMC (latched,
            // por SRBM) antes del reset: es el único registro que distingue un
            // fault de KCQ de una cola que se quedó sin EOP_FLUSH.
            let (pre_fault, cp) = if pre_fault {
                step("W: timeout host; captura pre-reset del fault GMC (opt-in)");
                let fault = [
                    c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS),
                    c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_ADDR),
                    c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_MCCLIENT),
                ];
                // CP tras el cuelgue: la KIQ de 032859 ya leyó CPC/HQD tras un
                // timeout sin colgar la máquina. Se registra antes de leer.
                step("W: captura CPC y slots HQD MEC1/pipe0 q0..7 (opt-in)");
                (Some(fault), Some(Box::new(capture_w(c, srbm))))
            } else {
                step("W: timeout host; teardown sin lecturas GPU (plan post-reset opcional)");
                (None, None)
            };
            return Err(Error::Timeout {
                proof: proof0 | (proof1 << 16),
                release: release0 | (release1 << 16),
                diagnostic: Box::new(deferred_timeout_diagnostic(state.srbm, true)),
                pre_fault,
                cp,
            });
        }
        if host.read32(OUT8_HOST_OFF + 4) != GUARD
            || host.read32(OUT8_HOST_OFF + 12) != GUARD
            || host.read32(OUT9_HOST_OFF + 4) != GUARD
            || host.read32(OUT9_HOST_OFF + 12) != GUARD
        {
            return Err(Error::Check("guarda host modificada".into()));
        }
        invalidate_hdp(c);
        select_user(c);
        let active = c.reg_read(g::CP_HQD_ACTIVE);
        let fault = c.reg_read(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS);
        c.reg_write(o::SRBM_GFX_CNTL, srbm);
        step(&format!("W: ACTIVE {active:#x}, fault {fault:#x}"));
        if fault != 0 {
            return Err(Error::Check(format!("fault {fault:#x}")));
        }
        if let Some(unmap_queue) = unmap_queue {
            // UNMAP_QUEUES con queue_sel=unmap_all: desaloja las dos colas a la vez.
            step("W: ejecución verificada; UNMAP_QUEUES (todas) vía KIQ");
            unmap_queue(c, bar).map_err(|e| Error::Check(format!("HWS desalojo: {e}")))?;
        }
        Ok(KcqPairReport {
            ok: active != 0,
            active,
            proof: [proof0, proof1],
            release: [release0, release1],
            fault,
        })
    })();
    let drained = teardown(c, &state, result.is_ok(), false, step);
    // El teardown restaura VMID8; limpiar también el contexto de VMID9.
    c.reg_write(o::SRBM_GFX_CNTL, of::SRBM_GFX_CNTL::VMID.set(0, HWS_VMID9));
    c.reg_write(m::VM_CONTEXT1_CNTL, 0);
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1 << HWS_VMID9);
    c.reg_write(o::SRBM_GFX_CNTL, srbm);
    if result.is_ok() && !drained {
        return Err(Error::DequeueTimeout);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// W: el layout de dos colas concurrentes es autoconsistente — 6 páginas
    /// host sin solapamiento (out/IB/MQD por cola en páginas consecutivas), 4
    /// PTE GART distintos, y VMIDs/doorbells/proof/release distintos por cola.
    /// Un solapamiento aquí haría que una cola pisara la salida u otro MQD de la
    /// otra; un doorbell/VMID compartido rompería el aislamiento de la fase 5.
    #[test]
    fn kcq_pair_layout_is_disjoint_and_complete() {
        assert_eq!(HOST2_BYTES, 6 * PAGE as usize);
        let offs = [
            OUT8_HOST_OFF,
            IB8_HOST_OFF,
            MQD8_HOST_OFF,
            OUT9_HOST_OFF,
            IB9_HOST_OFF,
            MQD9_HOST_OFF,
        ];
        let unique = offs
            .iter()
            .cloned()
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(offs.len(), unique.len(), "páginas host solapadas");
        // Cada cola tiene su triple (out, IB, MQD) en páginas consecutivas.
        assert_eq!(
            [OUT8_HOST_OFF, IB8_HOST_OFF, MQD8_HOST_OFF],
            [0usize, PAGE as usize, 2 * PAGE as usize]
        );
        assert_eq!(
            [OUT9_HOST_OFF, IB9_HOST_OFF, MQD9_HOST_OFF],
            [3 * PAGE as usize, 4 * PAGE as usize, 5 * PAGE as usize]
        );
        // GTT: los 4 PTE (IB/MQD x2) son distintos y dentro del GART.
        let gtts = [IB8_GTT, MQD8_GTT, IB9_GTT, MQD9_GTT];
        let unique_g = gtts
            .iter()
            .cloned()
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(gtts.len(), unique_g.len(), "PTE GART solapados");
        assert_eq!(IB8_GTT, crate::gart::GART_START + PAGE);
        assert_eq!(MQD9_GTT, crate::gart::GART_START + 4 * PAGE);
        // Dos colas = dos VMIDs y dos doorbells distintos, y fence distinto.
        assert_eq!(HWS_VMID9, 9);
        assert_eq!(DOORBELL9_INDEX, 5);
        assert_ne!(HWS_VMID, HWS_VMID9);
        assert_ne!(DOORBELL_INDEX, DOORBELL9_INDEX);
        assert_ne!(PROOF, PROOF9);
        assert_ne!(RELEASE, RELEASE9);
    }
    use polaris_pro_core::vm::translate;
    use polaris_regs::bif_5_0::mm as b;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    const MC: u64 = 0xf4_0000_0000;
    const TABLES: u64 = 0x1240_0000;
    const IOVA: u64 = 0x4081_0000;

    /// `SH_MEM_CONFIG` verificado al bit contra amdgpu (2026-12-06).
    /// Campos (gfx_8_0_sh_mask.h): ADDRESS_MODE@0(2b), PRIVATE_ATC@2(1b),
    /// ALIGNMENT_MODE@3(2b), DEFAULT_MTYPE@5(3b), APE1_MTYPE@8(3b).
    /// Valores (gfx_8_0_enum.h): MTYPE_NC=1, MTYPE_CC=2, MTYPE_UC=3;
    /// SH_MEM_ALIGNMENT_MODE_UNALIGNED=3, SH_MEM_ADDRESS_MODE_HSA64=2.
    /// HWS/QPD (kfd_device_queue_manager_vi.c): MTYPE_UC + UNALIGNED, sin
    /// ADDRESS_MODE ni PRIVATE_ATC -> 0x378. Directo (gfx_v8_0_init_compute_vmid):
    /// HSA64 + ATC + UNALIGNED + MTYPE_CC -> 0x5e.
    #[test]
    fn sh_mem_config_matches_amdgpu_qpd_and_direct() {
        assert_eq!(
            super::sh_mem_config(true),
            0x378,
            "HWS: MTYPE_UC + UNALIGNED"
        );
        assert_eq!(
            super::sh_mem_config(false),
            0x5e,
            "directo: HSA64 + ATC + MTYPE_CC"
        );
        let hws = super::sh_mem_config(true);
        assert_eq!((hws >> 5) & 0x7, 3, "DEFAULT_MTYPE = MTYPE_UC (3)");
        assert_eq!((hws >> 8) & 0x7, 3, "APE1_MTYPE = MTYPE_UC (3)");
        assert_eq!((hws >> 3) & 0x3, 3, "ALIGNMENT_MODE = UNALIGNED (3)");
        assert_eq!(hws & 0x7, 0, "HWS no fija ADDRESS_MODE ni PRIVATE_ATC");
    }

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
        hws: bool,
        mapped: bool,
        runlist_present: bool,
        unmap_completes: bool,
        gart_table_mc: u64,
        published_wptr: u32,
        // doorbell -> (GTT del MQD, VMID de la cola): la JT que el MEC arma al
        // procesar MAP_QUEUES (el callback de mapa lo registra en el fake).
        doorbells: std::collections::HashMap<usize, (u64, u32)>,
        // W: runlist activa en el MEC y número de RUN_LIST enviados.
        runlist_active: bool,
        map_calls: u32,
        // Recuperación: cola detenida en WAIT_REG_MEM (VMID, siguiente dword).
        waiting: Option<(u32, u32)>,
        // El MEC ignora WAIT_REG_MEM (control: no hay cuelgue que recuperar).
        wait_ignored: bool,
        // reset_queues acepta el fence pero no descarta la cola (control).
        reset_ignored: bool,
        // El MEC abandona el reset: fence escrita y queue_doorbell_id0 = 4.
        reset_abandoned: bool,
        // Control: el reset baja ACTIVE pero la cola sigue (no basta mirar ACTIVE).
        reset_clears_slot_only: bool,
        reset_calls: u32,
        reset_targets: Vec<ResetTarget>,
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
                hws: false,
                mapped: false,
                runlist_present: false,
                unmap_completes: true,
                gart_table_mc: MC + 0x1280_0000,
                published_wptr: 0,
                doorbells: std::collections::HashMap::new(),
                runlist_active: false,
                map_calls: 0,
                waiting: None,
                wait_ignored: false,
                reset_ignored: false,
                reset_abandoned: false,
                reset_clears_slot_only: false,
                reset_calls: 0,
                reset_targets: Vec::new(),
            }
        }

        fn read_vram(&self, mc: u64) -> u32 {
            let Some(offset) = mc.checked_sub(MC) else {
                return 0;
            };
            *self.vram.get(&offset).unwrap_or(&0)
        }

        /// Resuelve una dirección GART mediante la PTE real de VM_CONTEXT0.
        /// Un fallo es distinto de una palabra cero en IOVA o en la sombra MC.
        fn gart_host_addr(&self, gtt: u64) -> Option<u64> {
            use crate::gart::{GART_BYTES, GART_START, PTE_SYSTEM_RW};
            if self.gart_table_mc == 0
                || !(GART_START..GART_START + GART_BYTES).contains(&gtt)
                || self.regs.get(&m::VM_CONTEXT0_CNTL).copied().unwrap_or(0) & 1 == 0
            {
                return None;
            }
            let table_mc = u64::from(
                self.regs
                    .get(&m::VM_CONTEXT0_PAGE_TABLE_BASE_ADDR)
                    .copied()
                    .unwrap_or(0),
            ) << 12;
            let table_vram = table_mc.checked_sub(MC)?;
            let pte_off = (gtt - GART_START) / PAGE * 8;
            let pte = u64::from(self.read_vram(MC + table_vram + pte_off))
                | u64::from(self.read_vram(MC + table_vram + pte_off + 4)) << 32;
            (pte & PTE_SYSTEM_RW == PTE_SYSTEM_RW).then_some(pte & !(PTE_SYSTEM_RW | (PAGE - 1)))
        }

        /// Traduce una VA del proceso mediante su PD por VMID (VM_CONTEXT8+).
        fn translate_va(&self, vmid: u32, va: u64) -> Option<(u64, u64)> {
            let pd = u64::from(
                *self
                    .regs
                    .get(&(m::VM_CONTEXT8_PAGE_TABLE_BASE_ADDR + vmid - 8))
                    .unwrap_or(&0),
            ) << 12;
            translate(pd, va, &mut |mc| {
                u64::from(self.read_vram(mc)) | u64::from(self.read_vram(mc + 4)) << 32
            })
        }

        fn ring_word(&self, vmid: u32, ring: u64, i: u32) -> u32 {
            let (phys, flags) = self
                .translate_va(vmid, ring + u64::from(i) * 4)
                .expect("ring mapeado");
            assert_ne!(
                flags & polaris_pro_core::vm::pte::EXECUTABLE,
                0,
                "el fetch PM4 requiere una PTE ejecutable"
            );
            self.read_vram(phys)
        }

        fn load_hqd_from_runlist(&mut self, mqd_gtt: u64) {
            // En HWS el MEC lee la copia host a través de GART/VMID0. El control
            // directo sí usa la sombra MC; compartirla aquí ocultaría el bug.
            let mqd_word = |g: &Self, byte_offset: u64| {
                if g.hws {
                    let host = g
                        .gart_host_addr(mqd_gtt + byte_offset)
                        .expect("MQD GART debe tener una PTE válida");
                    *g.host.borrow().get(&(host + byte_offset)).unwrap_or(&0)
                } else {
                    g.read_vram(MC + TABLES + MQD_OFF + byte_offset)
                }
            };
            let idx = |reg: u32| (reg - g::CP_MQD_BASE_ADDR) as u64 + 128;
            for r in g::CP_HQD_VMID..=g::CP_HQD_EOP_CONTROL {
                let value = mqd_word(self, idx(r) * 4);
                self.regs.insert(r, value);
            }
            for r in g::CP_MQD_BASE_ADDR..=g::CP_HQD_ACTIVE {
                let value = mqd_word(self, idx(r) * 4);
                self.regs.insert(r, value);
            }
            // MAP_QUEUES activa el doorbell; __update_mqd solo guarda su índice.
            let control = *self.regs.get(&g::CP_HQD_PQ_DOORBELL_CONTROL).unwrap_or(&0);
            self.regs.insert(
                g::CP_HQD_PQ_DOORBELL_CONTROL,
                f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_EN.set(control, 1),
            );
            self.regs.insert(g::CP_HQD_ACTIVE, 1);
        }

        fn run_queue(&mut self, vmid: u32, expected_mqd: u64) {
            // El MEC no puede ejecutar una cola de usuario si el commit dejó otro VMID.
            if self.regs.get(&g::CP_HQD_VMID).copied().unwrap_or(0) != vmid {
                self.regs.insert(g::CP_HQD_ERROR, 1);
                return;
            }
            // init_mqd: el descriptor vive en GTT/VMID0, no en la VA del proceso.
            let mqd_base = u64::from(*self.regs.get(&g::CP_MQD_BASE_ADDR).unwrap_or(&0))
                | u64::from(*self.regs.get(&g::CP_MQD_BASE_ADDR_HI).unwrap_or(&0)) << 32;
            let mqd_vmid =
                f::CP_MQD_CONTROL::VMID.get(*self.regs.get(&g::CP_MQD_CONTROL).unwrap_or(&0));
            if mqd_base != expected_mqd || mqd_vmid != 0 {
                self.regs.insert(g::CP_HQD_ERROR, 2);
                return;
            }
            self.exec_from(vmid, 0);
        }

        /// Ejecuta el anillo desde `start`. Un WAIT_REG_MEM no satisfecho deja
        /// la cola en `waiting`; abrir la puerta la reanuda si nadie la descartó.
        fn exec_from(&mut self, vmid: u32, start: u32) {
            let ring = (u64::from(*self.regs.get(&g::CP_HQD_PQ_BASE).unwrap_or(&0)) << 8)
                | (u64::from(*self.regs.get(&g::CP_HQD_PQ_BASE_HI).unwrap_or(&0)) << 32);
            let wptr = self
                .regs
                .get(&g::CP_HQD_PQ_WPTR)
                .copied()
                .unwrap_or(0)
                .max(self.published_wptr);
            let mut i = start;
            while i < wptr {
                let h = self.ring_word(vmid, ring, i);
                match (h >> 8) & 0xff {
                    0x37 => {
                        let addr = u64::from(self.ring_word(vmid, ring, i + 2))
                            | u64::from(self.ring_word(vmid, ring, i + 3)) << 32;
                        let value = self.ring_word(vmid, ring, i + 4);
                        if !self.skip_write {
                            let dest = self.translate_va(vmid, addr).expect("salida mapeada").0;
                            self.host.borrow_mut().insert(dest, value);
                        }
                        i += 5;
                    }
                    0x49 => {
                        // fence_compute: [0] header, [1] EOP_FLUSH, [2] control,
                        // [3..4] dirección, [5..6] secuencia.
                        let addr = u64::from(self.ring_word(vmid, ring, i + 3))
                            | u64::from(self.ring_word(vmid, ring, i + 4)) << 32;
                        let seq = self.ring_word(vmid, ring, i + 5);
                        let dest = self.translate_va(vmid, addr).expect("fence mapeado").0;
                        self.host.borrow_mut().insert(dest, seq);
                        i += 7;
                    }
                    0x3c if !self.wait_ignored => {
                        // WAIT_REG_MEM sobre memoria, función "igual".
                        let addr = u64::from(self.ring_word(vmid, ring, i + 2))
                            | u64::from(self.ring_word(vmid, ring, i + 3)) << 32;
                        let want = self.ring_word(vmid, ring, i + 4);
                        let at = self.translate_va(vmid, addr).expect("puerta mapeada").0;
                        if self.read_vram(at) != want {
                            self.waiting = Some((vmid, i));
                            self.regs.insert(g::CP_HQD_PQ_RPTR, i);
                            return;
                        }
                        i += 7;
                    }
                    0x10 => i += 1,
                    _ => i += ((h >> 16) & 0x3fff) + 2,
                }
            }
            self.waiting = None;
            self.regs.insert(g::CP_HQD_PQ_RPTR, wptr);
            let wb = u64::from(*self.regs.get(&g::CP_HQD_PQ_RPTR_REPORT_ADDR).unwrap_or(&0))
                | (u64::from(
                    *self
                        .regs
                        .get(&g::CP_HQD_PQ_RPTR_REPORT_ADDR_HI)
                        .unwrap_or(&0),
                ) << 32);
            let phys = self.translate_va(vmid, wb).expect("write-back mapeado").0;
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
                    // Una cola viva detenida en la puerta la vuelve a sondear,
                    // pero solo si el MEC1 corre (con ME1_HALT nadie sondea).
                    let mec = g.regs.get(&g::CP_MEC_CNTL).copied().unwrap_or(0);
                    if let Some((vmid, at)) = g.waiting {
                        if f::CP_MEC_CNTL::MEC_ME1_HALT.get(mec) == 0 {
                            g.exec_from(vmid, at);
                        }
                    }
                }
                gmc::CP_HQD_DEQUEUE_REQUEST if v != 0 && g.dequeue_completes => {
                    // kgd_hqd_destroy: la ranura se vacía y la cola deja de existir.
                    g.regs.insert(gmc::CP_HQD_ACTIVE, 0);
                    g.waiting = None;
                    g.doorbells.clear();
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
            g.published_wptr = value;
            if !g.execute {
                return Ok(());
            }
            let idx = offset / 4;
            // HWS: el MEC registra doorbell -> (MQD, VMID) al procesar
            // MAP_QUEUES; el callback de mapa del test lo simula.
            if let Some(&(mqd_gtt, vmid)) = g.doorbells.get(&idx) {
                g.load_hqd_from_runlist(mqd_gtt);
                let control = *g.regs.get(&g::CP_HQD_PQ_DOORBELL_CONTROL).unwrap_or(&0);
                let routed = f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_EN.get(control) == 1
                    && f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_OFFSET.get(control) as usize == idx;
                if routed {
                    g.run_queue(vmid, mqd_gtt);
                } else {
                    // El doorbell no coincide con el OFFSET del MQD: el MEC no
                    // programa la cola (mismo modo de fallo que CP_HQD_ERROR=3).
                    g.regs.insert(g::CP_HQD_ERROR, 3);
                }
                return Ok(());
            }
            // Commit directo (sin HWS): el HQD ya está en los registros; la
            // ruteo lo da el DOORBELL_EN/OFFSET del MQD comprometido.
            let control = *g.regs.get(&g::CP_HQD_PQ_DOORBELL_CONTROL).unwrap_or(&0);
            let routed = f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_EN.get(control) == 1
                && f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_OFFSET.get(control) as usize == idx;
            if routed {
                g.run_queue(HWS_VMID, MC + TABLES + MQD_OFF);
            } else {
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
            HOST_BYTES
        }
        fn read32(&self, off: usize) -> u32 {
            *self.0.borrow().get(&(IOVA + off as u64)).unwrap_or(&0)
        }
        fn write32(&self, off: usize, v: u32) {
            self.0.borrow_mut().insert(IOVA + off as u64, v);
        }
    }

    fn run(inner: &Rc<RefCell<Inner>>, ucode: u32) -> Result<KcqReport, Error> {
        run_watched(inner, ucode, false, false)
    }

    fn run_watched(
        inner: &Rc<RefCell<Inner>>,
        ucode: u32,
        watch_reads_after_host: bool,
        capture_pre_fault: bool,
    ) -> Result<KcqReport, Error> {
        run_full(
            inner,
            ucode,
            watch_reads_after_host,
            capture_pre_fault,
            false,
        )
    }

    fn run_full(
        inner: &Rc<RefCell<Inner>>,
        ucode: u32,
        watch_reads_after_host: bool,
        capture_pre_fault: bool,
        recover: bool,
    ) -> Result<KcqReport, Error> {
        let mut card = FakeCard(inner.clone());
        let mut bar = FakeBar(inner.clone());
        let host = SharedHost(inner.borrow().host.clone());
        let hws = inner.borrow().hws;
        let runlist_present = inner.borrow().runlist_present;
        let missing_mqd_pte = inner.borrow().gart_table_mc == 0;
        if hws {
            let gart = crate::gart::GartLayout::new(0x1280_0000, MC, IOVA).unwrap();
            crate::gart::enable(&mut card, &gart).unwrap();
            for (pte_index, offset) in [(1, RUNLIST_IB_HOST_OFFSET), (2, HWS_MQD_HOST_OFFSET)] {
                if missing_mqd_pte && pte_index == 2 {
                    continue;
                }
                crate::gart::map_host_page(&mut card, &gart, pte_index, IOVA + offset as u64)
                    .unwrap();
            }
            inner.borrow_mut().gart_table_mc = gart.table_mc;
        }
        let mut map = |_c: &mut dyn Card, _b: &mut dyn DoorbellBar, sh: [u32; 4]| {
            assert_eq!(
                sh,
                [0x6000_6000, 0x378, 1, 0],
                "MAP_PROCESS sigue update_qpd_vi, no gfx_v8_0_init_compute_vmid"
            );
            let mut g = inner.borrow_mut();
            // La runlist no puede preceder a los recursos que le ordena cargar.
            let idx = |reg: u32| (reg - g::CP_MQD_BASE_ADDR) as u64 + 128;
            let mqd_host = g
                .gart_host_addr(HWS_MQD_GTT)
                .expect("MAP_QUEUES no puede leer un MQD sin PTE GART");
            assert_eq!(
                g.host
                    .borrow()
                    .get(&(mqd_host + idx(g::CP_MQD_BASE_ADDR) * 4)),
                Some(&(HWS_MQD_GTT as u32))
            );
            assert_eq!(mqd_host, IOVA + HWS_MQD_HOST_OFFSET as u64);
            let ib_host = g
                .gart_host_addr(RUNLIST_IB_GTT)
                .expect("RUN_LIST no puede leer un IB sin PTE GART");
            assert_eq!(ib_host, IOVA + RUNLIST_IB_HOST_OFFSET as u64);
            assert!(g.translate_va(HWS_VMID, VA_RING).is_some());
            assert_ne!(
                g.translate_va(HWS_VMID, VA_RING).unwrap().1
                    & polaris_pro_core::vm::pte::EXECUTABLE,
                0
            );
            assert_ne!(*g.regs.get(&m::VM_CONTEXT1_CNTL).unwrap() & 1, 0);
            let wptr = ((g::CP_HQD_PQ_WPTR - g::CP_MQD_BASE_ADDR) as u64 + 128) * 4;
            assert_eq!(
                g.host.borrow().get(&(mqd_host + wptr)),
                Some(&0),
                "WPTR no puede publicarse antes de aceptar MAP_QUEUES"
            );
            g.mapped = runlist_present;
            if runlist_present {
                // MAP_QUEUES aceptada: el MEC registra doorbell -> (MQD, VMID).
                g.doorbells
                    .insert(DOORBELL_INDEX as usize, (HWS_MQD_GTT, HWS_VMID));
            }
            Ok(())
        };
        let map_queue: Option<&mut RunlistFn<'_>> = if hws { Some(&mut map) } else { None };
        let mut unmap = |_c: &mut dyn Card, _b: &mut dyn DoorbellBar, _sh: [u32; 4]| {
            let mut g = inner.borrow_mut();
            assert!(g.mapped, "UNMAP sin runlist previa");
            if !g.unmap_completes {
                return Err("UNMAP_QUEUES simulado incompleto".into());
            }
            g.mapped = false;
            // El UNMAP_QUEUES (HWS) NO limpia CP_HQD_ACTIVE en gfx8: la cola
            // sale de la runlist, pero el flag de la ranura queda latched en 1
            // (verificado en HW: ni el wait ni el dequeue explícito lo bajan).
            // El teardown HWS no lo lee ni lo escribe: el fin del unmap se
            // valida con el fence + el check de preemption (como amdgpu).
            Ok(())
        };
        let unmap_queue: Option<&mut RunlistFn<'_>> = if hws { Some(&mut unmap) } else { None };
        let mut reset = |c: &mut dyn Card, _b: &mut dyn DoorbellBar, target: ResetTarget| {
            // kiq_submit termina con su teardown: MEC1 en HALT.
            let mec = c.reg_read(g::CP_MEC_CNTL);
            c.reg_write(g::CP_MEC_CNTL, f::CP_MEC_CNTL::MEC_ME1_HALT.set(mec, 1));
            let mut g = inner.borrow_mut();
            // El primer reset necesita la runlist; los siguientes escalones
            // van sobre la ranura que quedó aunque la runlist ya no la liste.
            assert!(
                g.mapped || g.reset_calls > 0,
                "reset_queues sin runlist previa"
            );
            g.reset_calls += 1;
            g.reset_targets.push(target);
            if !g.unmap_completes {
                return Err("reset_queues simulado incompleto".into());
            }
            if g.reset_abandoned {
                // La cola sigue en su ranura; solo el reset del bus la quita.
                return Ok(ResetOutcome::Abandoned(DOORBELL_INDEX));
            }
            g.mapped = false;
            if g.reset_clears_slot_only {
                g.regs.insert(g::CP_HQD_ACTIVE, 0);
            } else if !g.reset_ignored {
                // El MEC descarta la cola: deja la ranura y no sondea la puerta.
                g.waiting = None;
                g.doorbells.clear();
                g.regs.insert(g::CP_HQD_ACTIVE, 0);
            }
            Ok(ResetOutcome::Discarded)
        };
        let reset_queue: Option<&mut ResetQueueFn<'_>> =
            if recover { Some(&mut reset) } else { None };
        probe_kcq(
            &mut card,
            Some(&mut bar),
            MC,
            TABLES,
            &host,
            ucode,
            map_queue,
            unmap_queue,
            reset_queue,
            capture_pre_fault,
            &mut |line| {
                if watch_reads_after_host && line.starts_with("U: timeout host;") {
                    inner.borrow_mut().watch_reads = true;
                }
            },
        )
    }

    fn run_hws(inner: &Rc<RefCell<Inner>>, mapped: bool) -> Result<KcqReport, Error> {
        inner.borrow_mut().hws = true;
        inner.borrow_mut().runlist_present = mapped;
        run(inner, 0x5fe)
    }

    fn run_recover(inner: &Rc<RefCell<Inner>>) -> Result<KcqReport, Error> {
        inner.borrow_mut().hws = true;
        inner.borrow_mut().runlist_present = true;
        run_full(inner, 0x5fe, false, false, true)
    }

    #[test]
    fn hung_kcq_is_discarded_by_reset_queues_and_never_resumes() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        let report = run_recover(&inner).unwrap();
        let hang = report.hang.expect("informe de cuelgue");
        assert_eq!(hang.slot, Some(0), "ranura por MQD y doorbell");
        assert_eq!(hang.removed_by, Some(Removal::Pasid));
        assert_eq!(hang.still_active, [Some(false), None, None]);
        assert_eq!(report.proof, PROOF);
        assert_eq!((hang.after_hung, hang.release_hung), (0, 0));
        assert_eq!((hang.after_open, hang.release_open), (0, 0));
        let g = inner.borrow();
        assert_eq!(g.reset_calls, 1);
        // Control de la aserción de la puerta: aquí sí se abrió.
        assert_eq!(g.vram.get(&(TABLES + WB_OFF + GATE_OFF)), Some(&1));
        assert!(!g.mapped, "el reset desaloja la runlist");
        assert!(
            g.waiting.is_none(),
            "la cola descartada no espera la puerta"
        );
        assert_eq!(g.host.borrow().get(&(IOVA + OUT_AFTER as u64)), Some(&0));
        // Igual que U: el camino HWS nunca escribe un HQD que eligió el MEC.
        assert!(g.writes.iter().all(|&(r, _)| {
            r != gmc::CP_HQD_DEQUEUE_REQUEST && r != gmc::CP_HQD_PQ_RPTR && r != gmc::CP_HQD_PQ_WPTR
        }));
    }

    #[test]
    fn ignored_resets_escalate_to_doorbell_then_dequeue_of_the_found_slot() {
        // 20261207-235021: reset_queues por PASID devolvió la fence, la
        // ranura siguió activa (slots_active 1) y la cola continuó.
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().reset_ignored = true;
        let report = run_recover(&inner).unwrap();
        let hang = report.hang.unwrap();
        assert_eq!(hang.removed_by, Some(Removal::Dequeue));
        assert_eq!(hang.still_active, [Some(true), Some(true), Some(false)]);
        assert_eq!((hang.after_open, hang.release_open), (0, 0));
        let g = inner.borrow();
        assert_eq!(
            g.reset_targets,
            vec![
                ResetTarget::Pasid(KCQ_PASID),
                ResetTarget::Doorbell(DOORBELL_INDEX)
            ]
        );
        // RESET_WAVES (2) en la ranura identificada, como kgd_hqd_destroy.
        assert!(g
            .writes
            .iter()
            .any(|&(r, v)| r == gmc::CP_HQD_DEQUEUE_REQUEST && v == 2));
        assert_eq!(g.vram.get(&(TABLES + WB_OFF + GATE_OFF)), Some(&1));
    }

    #[test]
    fn slot_that_never_drains_keeps_the_gate_closed_for_the_bus() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().reset_ignored = true;
        inner.borrow_mut().dequeue_completes = false;
        let report = run_recover(&inner).unwrap();
        let hang = report.hang.unwrap();
        assert_eq!(hang.removed_by, None);
        assert_eq!(hang.still_active, [Some(true), Some(true), Some(true)]);
        let g = inner.borrow();
        assert!(g.waiting.is_some(), "la cola sigue hasta el reset del bus");
        assert_eq!(g.vram.get(&(TABLES + WB_OFF + GATE_OFF)), Some(&0));
        let mec = *g.regs.get(&g::CP_MEC_CNTL).unwrap();
        assert_eq!(f::CP_MEC_CNTL::MEC_ME1_HALT.get(mec), 1);
    }

    #[test]
    fn inactive_slot_is_not_enough_if_the_queue_still_runs() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().reset_clears_slot_only = true;
        let error = run_recover(&inner).unwrap_err();
        assert!(
            matches!(&error, Error::Check(m) if m.contains("siguió tras reset_queues")),
            "{error:?}"
        );
        assert_eq!(
            inner.borrow().host.borrow().get(&(IOVA + OUT_AFTER as u64)),
            Some(&AFTER),
            "la cola viva sí pasó la puerta"
        );
    }

    #[test]
    fn queue_that_ignores_the_gate_is_not_a_hang() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().wait_ignored = true;
        let error = run_recover(&inner).unwrap_err();
        assert!(
            matches!(&error, Error::Check(m) if m.contains("no hubo cuelgue")),
            "{error:?}"
        );
        assert_eq!(inner.borrow().reset_calls, 0, "sin cuelgue no se resetea");
    }

    #[test]
    fn reset_rejected_by_mec_is_a_failure_and_keeps_state_for_bus_reset() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().unmap_completes = false;
        let error = run_recover(&inner).unwrap_err();
        assert!(
            matches!(&error, Error::Check(m) if m.contains("reset_queues")),
            "{error:?}"
        );
        assert!(
            inner.borrow().mapped,
            "sin reset aceptado la cola sigue en la runlist"
        );
    }

    #[test]
    fn abandoned_reset_keeps_the_gate_closed_and_mec_halted() {
        // 20261207-232610: reset_queues tardó ~126 ms (unmap_latency 100 ms)
        // y la cola siguió al abrir la puerta; el MEC había abandonado la orden
        // y el check leía el offset equivocado del MQD.
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().reset_abandoned = true;
        let report = run_recover(&inner).unwrap();
        let hang = report.hang.unwrap();
        assert_eq!(hang.abandoned, Some(DOORBELL_INDEX));
        let g = inner.borrow();
        assert!(
            g.waiting.is_some(),
            "la cola sigue viva hasta el reset del bus"
        );
        assert!(g.mapped, "la runlist no se da por desalojada");
        assert_eq!(g.host.borrow().get(&(IOVA + OUT_AFTER as u64)), Some(&0));
        let mec = *g.regs.get(&g::CP_MEC_CNTL).unwrap();
        assert_eq!(
            f::CP_MEC_CNTL::MEC_ME1_HALT.get(mec),
            1,
            "MEC1 sigue en HALT"
        );
        let gate = TABLES + WB_OFF + GATE_OFF;
        assert_eq!(g.vram.get(&gate), Some(&0), "la puerta no se abre");
    }

    #[test]
    fn recovery_requires_hws() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        let error = run_full(&inner, 0x5fe, false, false, true).unwrap_err();
        assert!(matches!(&error, Error::Check(m) if m.contains("necesita HWS")));
        assert!(inner.borrow().writes.is_empty());
    }

    #[test]
    fn hws_without_runlist_never_executes() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        let error = run_hws(&inner, false).unwrap_err();
        let Error::Timeout { diagnostic, .. } = error else {
            panic!("esperaba timeout HWS");
        };
        assert!(diagnostic
            .regs
            .iter()
            .all(|(name, _)| !name.starts_with("CP_HQD_")));
        assert_eq!(inner.borrow().host.borrow().get(&IOVA), Some(&0));
    }

    #[test]
    fn hws_runlist_loads_mqd_and_executes_without_direct_commit() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        let report = run_hws(&inner, true).unwrap();
        assert_eq!(report.proof, PROOF);
        assert_eq!(report.release, RELEASE);
        assert_eq!(report.rptr, WPTR);
        assert_eq!(report.hqd_error, None);
        let g = inner.borrow();
        assert!(g.writes.iter().all(|&(r, _)| {
            r != gmc::CP_MQD_BASE_ADDR
                && r != gmc::CP_HQD_ACTIVE
                && r != gmc::CP_HQD_DEQUEUE_REQUEST
                && r != gmc::CP_HQD_PQ_RPTR
                && r != gmc::CP_HQD_PQ_WPTR
        }));
        assert!(!g.mapped);
        assert!(!g.mapped);
        let wptr = ((g::CP_HQD_PQ_WPTR - g::CP_MQD_BASE_ADDR) as usize + 128) * 4;
        assert_eq!(
            g.host
                .borrow()
                .get(&(IOVA + HWS_MQD_HOST_OFFSET as u64 + wptr as u64)),
            Some(&0),
            "HWS publica WPTR después del mapa, no anticipado en el MQD"
        );
        assert!(g.writes.iter().all(|&(r, _)| {
            r != m::ATC_VMID0_PASID_MAPPING + HWS_VMID && r != o::IH_VMID_0_LUT + HWS_VMID
        }));
    }

    #[test]
    #[should_panic(expected = "MAP_QUEUES no puede leer un MQD sin PTE GART")]
    fn hws_cannot_load_mqd_without_a_gart_pte() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().gart_table_mc = 0;
        let _ = run_hws(&inner, true);
    }

    #[test]
    fn hws_unmap_failure_is_not_success_and_never_writes_a_guessed_hqd() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().unmap_completes = false;
        let error = run_hws(&inner, true).unwrap_err();
        assert!(matches!(error, Error::Check(message) if message.contains("UNMAP_QUEUES")));
        let g = inner.borrow();
        assert!(g.mapped, "el fallo conserva el estado para VFIO reset");
        // El camino HWS nunca toca el HQD de una ranura que el MEC eligió:
        // ni dequeue, ni RPTR, ni WPTR (aunque el UNMAP haya fallado). El
        // flag CP_HQD_ACTIVE latched en 1 tras el UNMAP es esperado en este
        // HW y no se intenta limpiar (ver corrida 233231).
        assert!(g.writes.iter().all(|&(r, _)| {
            r != gmc::CP_HQD_DEQUEUE_REQUEST && r != gmc::CP_HQD_PQ_RPTR && r != gmc::CP_HQD_PQ_WPTR
        }));
    }

    #[test]
    fn user_queue_executes_with_its_own_vmid() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        let report = run(&inner, 0x5fe).unwrap();
        assert_eq!(report.proof, PROOF);
        assert_eq!(report.release, RELEASE);
        assert_eq!(report.rptr, WPTR);
        assert_eq!(report.hqd_error, Some(0));
        assert_eq!(report.fault, 0);
        let g = inner.borrow();
        assert_eq!(g.bells, vec![(DOORBELL_BYTE, WPTR)]);
        assert_eq!(*g.regs.get(&gmc::CP_HQD_VMID).unwrap(), HWS_VMID);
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
        assert!(matches!(
            error,
            Error::Timeout {
                proof: 0,
                release: 0,
                ..
            }
        ));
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
        let error = run_watched(&inner, 0x5fe, true, false).unwrap_err();
        assert!(matches!(error, Error::Timeout { .. }));
        assert_eq!(inner.borrow().reads_after_host, 0);
    }

    #[test]
    fn timeout_returns_deferred_diagnostic_without_gpu_reads() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().execute = false;
        let error = run_watched(&inner, 0x5fe, true, false).unwrap_err();
        let Error::Timeout { diagnostic, .. } = error else {
            panic!("esperaba Timeout");
        };
        assert_eq!(diagnostic.srbm_select, 4);
        assert_eq!(diagnostic.regs[0].1, gmc::CP_HQD_ACTIVE);
        assert_eq!(diagnostic.regs[1].1, gmc::CP_HQD_PQ_RPTR);
        assert_eq!(diagnostic.regs[2].1, gmc::CP_HQD_PQ_WPTR);
        assert_eq!(inner.borrow().reads_after_host, 0);
    }

    #[test]
    fn pre_reset_fault_capture_reads_gmc_status_before_teardown() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().execute = false;
        // Fault latente en VMID8 (KCQ) con una VA, para que la captura lo reporte.
        inner
            .borrow_mut()
            .regs
            .insert(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS, HWS_VMID << 25 | 0x1);
        inner
            .borrow_mut()
            .regs
            .insert(m::VM_CONTEXT1_PROTECTION_FAULT_ADDR, 0x1_005_000);
        let error = run_watched(&inner, 0x5fe, true, true).unwrap_err();
        let Error::Timeout { pre_fault, .. } = error else {
            panic!("esperaba Timeout");
        };
        let Some([status, addr, _mcclient]) = pre_fault else {
            panic!("la captura pre-fault debe estar presente");
        };
        assert_eq!(status, HWS_VMID << 25 | 0x1);
        assert_eq!(addr, 0x1_005_000);
        // Las 3 lecturas del GMC ocurren DESPUÉS del timeout host (opt-in).
        assert_eq!(inner.borrow().reads_after_host, 3);
    }

    #[test]
    fn fence_without_write_data_cannot_pass() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().skip_write = true;
        let error = run(&inner, 0x5fe).unwrap_err();
        assert!(matches!(
            error,
            Error::Timeout {
                proof: 0,
                release: RELEASE,
                ..
            }
        ));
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

    // ===== W: dos colas KCQ concurrentes (VMID8 + VMID9) =====

    const IOVA2: u64 = 0x4100_0000;
    const TABLES2: u64 = 0x1300_0000;

    struct SharedHost2(Rc<RefCell<HashMap<u64, u32>>>);
    impl HostMem for SharedHost2 {
        fn bus_addr(&self) -> u64 {
            IOVA2
        }
        fn len(&self) -> usize {
            HOST2_BYTES
        }
        fn read32(&self, off: usize) -> u32 {
            *self.0.borrow().get(&(IOVA2 + off as u64)).unwrap_or(&0)
        }
        fn write32(&self, off: usize, v: u32) {
            self.0.borrow_mut().insert(IOVA2 + off as u64, v);
        }
    }

    /// W en el fake: el mapa (MEC) registra doorbell -> (MQD, VMID) por cola,
    /// cada doorbell carga el MQD por GART y ejecuta el anillo por el PD de su
    /// VMID; el pase exige el fence de AMBAS colas.
    fn run_pair(
        inner: &Rc<RefCell<Inner>>,
        mapped: bool,
        pre_fault: bool,
    ) -> Result<KcqPairReport, Error> {
        let mut card = FakeCard(inner.clone());
        let mut bar = FakeBar(inner.clone());
        let host = SharedHost2(inner.borrow().host.clone());
        inner.borrow_mut().hws = true;
        // GART: los 4 PTE (IB8/MQD8/IB9/MQD9) los mapea el llamador antes de W,
        // igual que la etapa real.
        let gart = crate::gart::GartLayout::new(0x1280_0000, MC, IOVA2).unwrap();
        crate::gart::enable(&mut card, &gart).unwrap();
        for (pte_index, offset) in [
            (1, IB8_HOST_OFF),
            (2, MQD8_HOST_OFF),
            (3, IB9_HOST_OFF),
            (4, MQD9_HOST_OFF),
        ] {
            crate::gart::map_host_page(&mut card, &gart, pte_index, IOVA2 + offset as u64).unwrap();
        }
        inner.borrow_mut().gart_table_mc = gart.table_mc;
        let mut map = |_c: &mut dyn Card, _b: &mut dyn DoorbellBar, _sh: [u32; 4]| {
            let mut g = inner.borrow_mut();
            // Modelo de KFD/MEC: un RUN_LIST encima de una runlist activa
            // cuelga la KIQ (HW run 20261207-032859).
            assert!(
                g.doorbells.is_empty() && !g.runlist_active,
                "RUN_LIST con una runlist activa: KFD desaloja antes"
            );
            g.runlist_active = true;
            g.map_calls += 1;
            for (idx, (mqd_gtt, vmid, doorbell)) in [
                (MQD8_GTT, HWS_VMID, DOORBELL_INDEX),
                (MQD9_GTT, HWS_VMID9, DOORBELL9_INDEX),
            ]
            .into_iter()
            .enumerate()
            {
                // El MEC lee el MQD de esta cola por GART/VMID0: los campos clave
                // deben ser los de ESTA cola.
                let w = |reg: u32| -> u32 {
                    let host = g
                        .gart_host_addr(mqd_gtt)
                        .expect("MAP_QUEUES no puede leer un MQD sin PTE GART");
                    *g.host
                        .borrow()
                        .get(&(host + ((reg - g::CP_MQD_BASE_ADDR) as u64 + 128) * 4))
                        .unwrap_or(&0)
                };
                assert_eq!(w(g::CP_HQD_VMID), vmid, "MQD cola {idx}: VMID equivocado");
                assert_eq!(
                    f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_OFFSET
                        .get(w(g::CP_HQD_PQ_DOORBELL_CONTROL)),
                    doorbell,
                    "MQD cola {idx}: doorbell equivocado"
                );
                assert_eq!(
                    w(g::CP_HQD_PQ_WPTR),
                    0,
                    "HWS: WPTR no publicado antes del mapa (cola {idx})"
                );
                // Sin área de CWSR ni CTX_SAVE, un tick de quantum expira la cola
                // al punto de chequeo; con dos colas pendientas el MEC las puede
                // matar entre sí. amdgpu/KFD solo habilita quantum con área.
                assert_eq!(
                    f::CP_HQD_QUANTUM::QUANTUM_EN.get(w(g::CP_HQD_QUANTUM)),
                    0,
                    "MQD cola {idx}: quantum debe ir deshabilitado (sin CWSR/CTX_SAVE)"
                );
                if mapped {
                    g.doorbells.insert(doorbell as usize, (mqd_gtt, vmid));
                }
            }
            Ok(())
        };
        let mut unmap = |_c: &mut dyn Card, _b: &mut dyn DoorbellBar| {
            let mut g = inner.borrow_mut();
            assert_eq!(g.doorbells.len(), 2, "UNMAP sin los dos mapas previos");
            g.doorbells.clear();
            g.runlist_active = false;
            Ok(())
        };
        probe_kcq_pair(
            &mut card,
            Some(&mut bar),
            MC,
            TABLES2,
            &host,
            0x5fe,
            Some(&mut map),
            Some(&mut unmap),
            pre_fault,
            &mut |line| {
                if line.starts_with("W: timeout host;") {
                    inner.borrow_mut().watch_reads = true;
                }
            },
        )
    }

    #[test]
    fn w_two_queues_execute_concurrently_and_unmap() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        // Residuo latched de U: CP_HQD_ACTIVE=1 no puede bloquear a W.
        inner.borrow_mut().regs.insert(gmc::CP_HQD_ACTIVE, 1);
        let report = run_pair(&inner, true, false).unwrap();
        assert!(report.ok);
        assert_eq!(report.proof, [PROOF, PROOF9]);
        assert_eq!(report.release, [RELEASE, RELEASE9]);
        assert_eq!(report.fault, 0);
        let g = inner.borrow();
        // Los dos doorbells, en orden, con el WPTR publicado.
        assert_eq!(g.bells, [(16, WPTR), (20, WPTR)]);
        // Las cuatro palabras de salida host llegaron; las guardas intactas.
        let h = g.host.borrow();
        assert_eq!(h.get(&(IOVA2 + OUT8_HOST_OFF as u64)), Some(&PROOF));
        assert_eq!(h.get(&(IOVA2 + OUT8_HOST_OFF as u64 + 8)), Some(&RELEASE));
        assert_eq!(h.get(&(IOVA2 + OUT9_HOST_OFF as u64)), Some(&PROOF9));
        assert_eq!(h.get(&(IOVA2 + OUT9_HOST_OFF as u64 + 8)), Some(&RELEASE9));
        // El UNMAP desalojó las dos colas.
        assert!(g.doorbells.is_empty());
        // Una sola runlist para las dos colas (KFD pm_send_runlist).
        assert_eq!(g.map_calls, 1, "W debe enviar un solo RUN_LIST");
    }

    #[test]
    fn w_without_runlist_maps_never_executes() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        let error = run_pair(&inner, false, false).unwrap_err();
        let Error::Timeout {
            proof,
            release,
            pre_fault,
            ..
        } = error
        else {
            panic!("esperaba timeout W");
        };
        assert_eq!(proof, 0, "ni una cola ejecutó sin runlist");
        assert_eq!(release, 0);
        assert!(pre_fault.is_none());
        // Ningún mapa aceptado: no hay doorbell registrado y no se pidió UNMAP.
        let g = inner.borrow();
        assert!(g.doorbells.is_empty());
    }

    #[test]
    fn w_timeout_captures_pre_fault_when_opted_in() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().execute = false;
        // Fault latente en VMID9 (KCQ) con una VA, para que la captura lo reporte.
        inner.borrow_mut().regs.insert(
            m::VM_CONTEXT1_PROTECTION_FAULT_STATUS,
            HWS_VMID9 << 25 | 0x1,
        );
        inner
            .borrow_mut()
            .regs
            .insert(m::VM_CONTEXT1_PROTECTION_FAULT_ADDR, 0x1_005_000);
        let error = run_pair(&inner, true, true).unwrap_err();
        let Error::Timeout { pre_fault, .. } = error else {
            panic!("esperaba Timeout W");
        };
        let Some([status, addr, _mcclient]) = pre_fault else {
            panic!("la captura pre-fault debe estar presente");
        };
        assert_eq!(status, HWS_VMID9 << 25 | 0x1);
        assert_eq!(addr, 0x1_005_000);
        // GMC (3) + CPC (3) + 8 slots x 8 registros, todo DESPUÉS del timeout.
        assert_eq!(inner.borrow().reads_after_host, 3 + 3 + 64);
    }

    #[test]
    fn w_timeout_without_capture_does_not_read_gpu() {
        let inner = Rc::new(RefCell::new(Inner::new()));
        inner.borrow_mut().execute = false;
        let error = run_pair(&inner, true, false).unwrap_err();
        let Error::Timeout { pre_fault, cp, .. } = error else {
            panic!("esperaba Timeout W");
        };
        assert!(pre_fault.is_none());
        assert!(cp.is_none());
        assert_eq!(inner.borrow().reads_after_host, 0);
    }
}
