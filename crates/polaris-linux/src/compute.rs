// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Prueba mínima KIQ GFX8: MEC1/pipe1/q0; KCQ MEC1/pipe0/q0 solo inspección.
//! Basada en gfx_v8_0_{mqd_init,mqd_commit,kiq_setting,kiq_init_queue} (Linux v6.12).
//! No equivale a inicializar KCQ ni a ejecutar un kernel de cómputo.
use crate::runlist::{self, GttBuffer, MapRequest};
use crate::smu_load::{flush_hdp, invalidate_hdp, Vram};
use polaris_atombios::atom::Card;
use polaris_pm4::{gfx, Stream};
use polaris_regs::{
    gfx_8_0::{fields as f, mm as g},
    oss_3_0::mm as o,
};

const PAGE: u64 = 4096;
const RING_DW: usize = 1024;
const MQD_DW: usize = 0x810 / 4;
/// `offsetof(struct vi_mqd, queue_doorbell_id0)` (vi_structs.h, dword 240).
/// Ahí el MEC anota el doorbell de una cola que no respondió al desalojo.
pub const MQD_QUEUE_DOORBELL_ID0: u64 = 0x3c0;
const PROOF: u32 = 0x4b49_5121;
const WAIT_US: u32 = 10_000;

/// BAR2 previamente mapeado y validado por el llamador; índices en bytes.
pub trait DoorbellBar {
    fn write32(&mut self, byte_offset: usize, value: u32) -> Result<(), String>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Layout,
    MissingBar,
    MissingMecFirmware(u32),
    SchedulerBusy(u32),
    ActiveQueue(u32),
    Doorbell(String),
    /// SDMA no pudo releer por GART el IB antes de publicar la KIQ.
    GartReadback(String),
    /// HIQ.MQD.queue_doorbell_id0 != 0 tras el fence: el MEC abandonó el unmap.
    PreemptionFailed(u32),
    Timeout {
        active: u32,
        rptr: u32,
        fence: u32,
        seen: KiqSeen,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComputeLayout {
    pub mc_base: u64,
    pub kiq_ring: u64,
    pub kiq_mqd: u64,
    pub kiq_eop: u64,
    pub kiq_wb: u64,
    pub kcq_ring: u64,
    pub kcq_mqd: u64,
    pub kcq_eop: u64,
    pub end: u64,
}
impl ComputeLayout {
    /// `vram_bytes` es el límite exclusivo; la región 0x8000000..0x8004000 pertenece a rings.rs.
    pub fn new(base: u64, mc_base: u64, vram_bytes: u64) -> Result<Self, Error> {
        let end = base.checked_add(7 * PAGE).ok_or(Error::Layout)?;
        if base < 0x8100000
            || !base.is_multiple_of(PAGE)
            || end > vram_bytes
            || mc_base.checked_add(end).is_none()
        {
            return Err(Error::Layout);
        }
        Ok(Self {
            mc_base,
            kiq_ring: base,
            kiq_mqd: base + PAGE,
            kiq_eop: base + 2 * PAGE,
            kiq_wb: base + 3 * PAGE,
            kcq_ring: base + 4 * PAGE,
            kcq_mqd: base + 5 * PAGE,
            kcq_eop: base + 6 * PAGE,
            end,
        })
    }
    pub fn mc(&self, off: u64) -> u64 {
        self.mc_base + off
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Probe {
    pub rptr: u32,
    pub fence: u32,
    pub active: u32,
    /// Solo UNMAP: slots de MEC1/pipe0 (bit = cola) que siguen con
    /// CP_HQD_ACTIVE=1 tras esperar con el MEC aún corriendo.
    pub slots_active: u32,
}

/// CP_HQD_ACTIVE de los slots HWS de usuario (MEC1/pipe0, colas de
/// `runlist::HWS_QUEUE_MASK`) como máscara de bits. Restaura SRBM.
pub fn hws_slots_active(c: &mut dyn Card) -> u32 {
    let saved = c.reg_read(o::SRBM_GFX_CNTL);
    let mut mask = 0;
    for queue in 0..8u32 {
        if runlist::HWS_QUEUE_MASK & (1 << queue) == 0 {
            continue;
        }
        // MEID 1 (MEC1), pipe 0, QUEUEID en bits 8..10.
        c.reg_write(o::SRBM_GFX_CNTL, (1 << 2) | (queue << 8));
        if c.reg_read(g::CP_HQD_ACTIVE) & 1 != 0 {
            mask |= 1 << queue;
        }
    }
    c.reg_write(o::SRBM_GFX_CNTL, saved);
    mask
}

/// Lo que dejó la KIQ: WRITE_DATA a VRAM (+8), RELEASE_MEM con vaciado de caché
/// (+12) y WRITE_DATA a `SCRATCH_REG1`. Distingue "no ejecutó" de "escribió pero
/// quedó en la L2".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KiqSeen {
    pub write_data: u32,
    pub release_mem: u32,
    pub scratch1: u32,
    pub rptr_report: u32,
    pub hqd_error: u32,
    pub cpc_status: u32,
    pub cpc_busy: u32,
    pub resources_done: u32,
    pub resources_release: u32,
}

/// Secuencia de la RELEASE_MEM y valor de SCRATCH_REG1.
pub const RELEASE_SEQ: u32 = 0x4b49_5122;
pub const SCRATCH1_PROOF: u32 = 0x4b49_5123;
/// Frontera posterior a SET_RESOURCES y anterior a RUN_LIST.
pub const RESOURCES_DONE: u32 = 0x5345_5452;
pub const RESOURCES_RELEASE_SEQ: u32 = 0x5345_5453;
/// Fence escrito por QUERY_STATUS cuando el MEC aceptó mapa o desalojo.
pub const RUNLIST_DONE: u32 = 0x524c_494e;

#[derive(Clone, Copy)]
enum Submission<'a> {
    Probe,
    Map {
        request: MapRequest,
        ib: GttBuffer<'a>,
    },
    Unmap,
    /// UNMAP_QUEUES con action=reset_queues.
    Reset(ResetTarget),
}

/// A qué colas apunta un `reset_queues`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetTarget {
    /// Las del proceso (`reset_queues_cpsch` de KFD).
    Pasid(u32),
    /// La cola con este índice de doorbell (`gfx_v8_0_kcq_disable`).
    Doorbell(u32),
}

fn emit_reset(s: &mut Stream, target: ResetTarget) -> Result<(), polaris_pm4::Full> {
    match target {
        ResetTarget::Pasid(pasid) => runlist::reset_queues(s, pasid),
        ResetTarget::Doorbell(index) => runlist::reset_queue_doorbell(s, index),
    }
}

impl Submission<'_> {
    /// UNMAP y reset terminan igual: fence QUERY_STATUS + check de preemption.
    fn removes_queues(&self) -> bool {
        matches!(self, Submission::Unmap | Submission::Reset(_))
    }
}
/// Dwords publicados por J y por UNMAP. MAP añade una frontera propia y usa 64.
pub const KIQ_WPTR: u32 = 32;
pub const KIQ_MAP_WPTR: u32 = 64;

fn select(c: &mut dyn Card, pipe: u32) {
    c.reg_write(o::SRBM_GFX_CNTL, (1 << 2) | pipe);
}
/// Lee el HQD de KCQ sin modificarlo, restaurando la selección SRBM previa.
pub fn kcq_read_only(c: &mut dyn Card) -> (u32, u32, u32) {
    let saved = c.reg_read(o::SRBM_GFX_CNTL);
    select(c, 0);
    let result = (
        c.reg_read(g::CP_HQD_ACTIVE),
        c.reg_read(g::CP_HQD_PQ_RPTR),
        c.reg_read(g::CP_HQD_PQ_WPTR),
    );
    c.reg_write(o::SRBM_GFX_CNTL, saved);
    result
}

/// El llamador debe haber validado el tamaño de BAR2 (índice KIQ 0), VRAM,
/// firmware y estado GFX/SMU. `step` debe persistir a disco ANTES de cada escritura arriesgada.
/// `ucode_status` es el UcodeLoadStatus leído del SMU (MEC1+JT1/JT2 = 0x182).
/// No desactiva un HQD ajeno ni intenta recuperar automáticamente una cola activa tras fallo.
pub fn kiq_probe(
    c: &mut dyn Card,
    bar: Option<&mut dyn DoorbellBar>,
    l: &ComputeLayout,
    ucode_status: u32,
    step: &mut dyn FnMut(&str),
) -> Result<Probe, Error> {
    kiq_submit(c, bar, l, ucode_status, Submission::Probe, step)
}

/// Registra una cola de usuario en el MEC mediante la KIQ y confirma el mapa
/// con QUERY_STATUS antes de devolver. No publica trabajo en la cola de usuario.
pub fn kiq_map_queue(
    c: &mut dyn Card,
    bar: Option<&mut dyn DoorbellBar>,
    l: &ComputeLayout,
    ucode_status: u32,
    request: MapRequest,
    ib: GttBuffer<'_>,
    step: &mut dyn FnMut(&str),
) -> Result<Probe, Error> {
    // Validación completa antes de escribir siquiera el MQD de la KIQ. En
    // particular, KFD usa gpu_addr GART para el IB y gart_mqd_addr para el MQD.
    let mut check = [0u32; runlist::IB2_DWORDS];
    runlist::build_request_ib(&mut Stream::new(&mut check), &request).map_err(|_| Error::Layout)?;
    if !ib.fits(request.ib_dwords() * 4) {
        return Err(Error::Layout);
    }
    kiq_submit(
        c,
        bar,
        l,
        ucode_status,
        Submission::Map { request, ib },
        step,
    )
}

/// Desaloja las colas no estáticas registradas por esta sonda y espera el fence
/// MEC. Se usa solo después de una ejecución de usuario que sí terminó.
pub fn kiq_unmap_queue(
    c: &mut dyn Card,
    bar: Option<&mut dyn DoorbellBar>,
    l: &ComputeLayout,
    ucode_status: u32,
    step: &mut dyn FnMut(&str),
) -> Result<Probe, Error> {
    kiq_submit(c, bar, l, ucode_status, Submission::Unmap, step)
}

/// Descarta las colas de un proceso que dejó de responder (`reset_queues_cpsch`
/// de KFD: UNMAP_QUEUES con action=reset_queues y filtro por PASID). Pasa solo
/// con el fence QUERY_STATUS y sin `queue_doorbell_id0` en el MQD de la KIQ;
/// si no, el llamador debe escalar al reset del bus como `kfd_hws_hang`.
pub fn kiq_reset_queues(
    c: &mut dyn Card,
    bar: Option<&mut dyn DoorbellBar>,
    l: &ComputeLayout,
    ucode_status: u32,
    target: ResetTarget,
    step: &mut dyn FnMut(&str),
) -> Result<Probe, Error> {
    // Validar antes de tocar la KIQ: PASID 1..=0xffff, doorbell de 21 bits.
    emit_reset(&mut Stream::new(&mut [0u32; 6]), target).map_err(|_| Error::Layout)?;
    kiq_submit(c, bar, l, ucode_status, Submission::Reset(target), step)
}

fn kiq_submit(
    c: &mut dyn Card,
    bar: Option<&mut dyn DoorbellBar>,
    l: &ComputeLayout,
    ucode_status: u32,
    submission: Submission<'_>,
    step: &mut dyn FnMut(&str),
) -> Result<Probe, Error> {
    step("KIQ: puerta de seguridad BAR2/firmware/layout");
    let bar = bar.ok_or(Error::MissingBar)?;
    // MEC1 + JT1/JT2 (los bits 1, 7, 8 en UcodeLoadStatus).
    if ucode_status & 0x182 != 0x182 {
        return Err(Error::MissingMecFirmware(ucode_status));
    }
    if l.kiq_ring < 0x8100000
        || l.end > 0x8200000
        || l.kiq_mqd != l.kiq_ring + PAGE
        || l.kiq_eop != l.kiq_ring + 2 * PAGE
        || l.kiq_wb != l.kiq_ring + 3 * PAGE
        || l.kcq_ring != l.kiq_ring + 4 * PAGE
        || l.kcq_mqd != l.kiq_ring + 5 * PAGE
        || l.kcq_eop != l.kiq_ring + 6 * PAGE
        || l.end != l.kiq_ring + 7 * PAGE
    {
        return Err(Error::Layout);
    }
    let saved = c.reg_read(o::SRBM_GFX_CNTL);
    let sched = c.reg_read(g::RLC_CP_SCHEDULERS);
    if sched & 0x80 != 0 {
        return Err(Error::SchedulerBusy(sched));
    }
    step("KIQ: seleccionar MEC1/pipe1/q0 y leer CP_HQD_ACTIVE");
    select(c, 1);
    let active = c.reg_read(g::CP_HQD_ACTIVE);
    if active & 1 != 0 {
        c.reg_write(o::SRBM_GFX_CNTL, saved);
        return Err(Error::ActiveQueue(active));
    }
    // Snapshot bajo SRBM, como las lecturas RREG32 de gfx_v8_0_mqd_init.
    let mut mqd = [0u32; MQD_DW];
    let idx = |reg: u32| (reg - g::CP_MQD_BASE_ADDR) as usize + 128;
    mqd[0] = 0xc0310800;
    mqd[11] = 1;
    // offsetof(vi_mqd, compute_static_thread_mgmt_se0..3) = 23, 24, 26, 27.
    for i in [23, 24, 26, 27] {
        mqd[i] = u32::MAX;
    }
    mqd[32] = 3;
    let dyn_mask = l.mc(l.kiq_mqd + 0x808);
    mqd[126] = dyn_mask as u32;
    mqd[127] = (dyn_mask >> 32) as u32;
    let eop = l.mc(l.kiq_eop) >> 8;
    mqd[idx(g::CP_HQD_EOP_BASE_ADDR)] = eop as u32;
    mqd[idx(g::CP_HQD_EOP_BASE_ADDR_HI)] = (eop >> 32) as u32;
    mqd[idx(g::CP_HQD_EOP_CONTROL)] =
        f::CP_HQD_EOP_CONTROL::EOP_SIZE.set(c.reg_read(g::CP_HQD_EOP_CONTROL), 9);
    mqd[idx(g::CP_MQD_BASE_ADDR)] = l.mc(l.kiq_mqd) as u32 & !3;
    mqd[idx(g::CP_MQD_BASE_ADDR_HI)] = (l.mc(l.kiq_mqd) >> 32) as u32;
    mqd[idx(g::CP_MQD_CONTROL)] = f::CP_MQD_CONTROL::VMID.set(c.reg_read(g::CP_MQD_CONTROL), 0);
    let ring = l.mc(l.kiq_ring) >> 8;
    mqd[idx(g::CP_HQD_PQ_BASE)] = ring as u32;
    mqd[idx(g::CP_HQD_PQ_BASE_HI)] = (ring >> 32) as u32;
    let mut pq = c.reg_read(g::CP_HQD_PQ_CONTROL);
    pq = f::CP_HQD_PQ_CONTROL::QUEUE_SIZE.set(pq, 9);
    pq = f::CP_HQD_PQ_CONTROL::RPTR_BLOCK_SIZE.set(pq, 9);
    pq = f::CP_HQD_PQ_CONTROL::UNORD_DISPATCH.set(pq, 0);
    pq = f::CP_HQD_PQ_CONTROL::ROQ_PQ_IB_FLIP.set(pq, 0);
    pq = f::CP_HQD_PQ_CONTROL::PRIV_STATE.set(pq, 1);
    pq = f::CP_HQD_PQ_CONTROL::KMD_QUEUE.set(pq, 1);
    mqd[idx(g::CP_HQD_PQ_CONTROL)] = pq;
    let wb = l.mc(l.kiq_wb);
    mqd[idx(g::CP_HQD_PQ_RPTR_REPORT_ADDR)] = wb as u32 & !3;
    mqd[idx(g::CP_HQD_PQ_RPTR_REPORT_ADDR_HI)] = (wb >> 32) as u32 & 0xffff;
    mqd[idx(g::CP_HQD_PQ_WPTR_POLL_ADDR)] = (wb + 4) as u32 & !3;
    mqd[idx(g::CP_HQD_PQ_WPTR_POLL_ADDR_HI)] = ((wb + 4) >> 32) as u32 & 0xffff;
    mqd[idx(g::CP_HQD_PQ_DOORBELL_CONTROL)] = f::CP_HQD_PQ_DOORBELL_CONTROL::DOORBELL_EN.set(0, 1);
    mqd[idx(g::CP_HQD_PQ_RPTR)] = c.reg_read(g::CP_HQD_PQ_RPTR);
    mqd[idx(g::CP_HQD_PERSISTENT_STATE)] =
        f::CP_HQD_PERSISTENT_STATE::PRELOAD_SIZE.set(c.reg_read(g::CP_HQD_PERSISTENT_STATE), 0x53);
    mqd[idx(g::CP_HQD_IB_CONTROL)] = f::CP_HQD_IB_CONTROL::MTYPE.set(
        f::CP_HQD_IB_CONTROL::MIN_IB_AVAIL_SIZE.set(c.reg_read(g::CP_HQD_IB_CONTROL), 3),
        3,
    );
    mqd[idx(g::CP_HQD_IQ_TIMER)] = f::CP_HQD_IQ_TIMER::MTYPE.set(c.reg_read(g::CP_HQD_IQ_TIMER), 3);
    mqd[idx(g::CP_HQD_CTX_SAVE_CONTROL)] =
        f::CP_HQD_CTX_SAVE_CONTROL::MTYPE.set(c.reg_read(g::CP_HQD_CTX_SAVE_CONTROL), 3);
    mqd[idx(g::CP_HQD_QUANTUM)] = c.reg_read(g::CP_HQD_QUANTUM);
    for r in [
        g::CP_HQD_EOP_RPTR,
        g::CP_HQD_EOP_WPTR,
        g::CP_HQD_EOP_WPTR_MEM,
        g::CP_HQD_EOP_EVENTS,
        g::CP_HQD_CTX_SAVE_BASE_ADDR_LO,
        g::CP_HQD_CTX_SAVE_BASE_ADDR_HI,
        g::CP_HQD_CNTL_STACK_OFFSET,
        g::CP_HQD_CNTL_STACK_SIZE,
        g::CP_HQD_WG_STATE_OFFSET,
        g::CP_HQD_CTX_SAVE_SIZE,
        g::CP_HQD_ERROR,
    ] {
        mqd[idx(r)] = c.reg_read(r);
    }
    mqd[idx(g::CP_HQD_ACTIVE)] = 1;
    c.reg_write(o::SRBM_GFX_CNTL, saved);
    let mut v = Vram::new();
    step("KIQ: escribir MQD 0x810, EOP, WB y anillo NOP en VRAM");
    for (i, &word) in mqd.iter().enumerate() {
        v.write32(c, l.kiq_mqd + i as u64 * 4, word);
    }
    v.write32(c, l.kiq_mqd + 0x808, u32::MAX);
    v.write32(c, l.kiq_mqd + 0x80c, u32::MAX);
    // vi_mqd.queue_doorbell_id0/1: el MEC registra aquí una preemption fallida.
    v.write32(c, l.kiq_mqd + MQD_QUEUE_DOORBELL_ID0, 0);
    v.write32(c, l.kiq_mqd + MQD_QUEUE_DOORBELL_ID0 + 4, 0);
    for i in 0..RING_DW {
        v.write32(c, l.kiq_ring + i as u64 * 4, gfx::RING_NOP);
    }
    for i in 0..1024 {
        v.write32(c, l.kiq_eop + i * 4, 0);
    }
    for i in 0..6 {
        v.write32(c, l.kiq_wb + i * 4, 0);
    }
    c.reg_write(g::SCRATCH_REG1, 0xCAFE_DEAD);
    let mut packet = [gfx::RING_NOP; KIQ_MAP_WPTR as usize];
    let mut stream = Stream::new(&mut packet);
    match submission {
        Submission::Probe => {
            gfx::write_data_mem(&mut stream, l.mc(l.kiq_wb + 8), PROOF).expect("caben");
            gfx::write_reg(&mut stream, false, g::SCRATCH_REG1, SCRATCH1_PROOF).expect("caben");
        }
        Submission::Map { request, ib } => {
            step("KIQ: IB MAP_PROCESS/MAP_QUEUES en GART y RUN_LIST para la KCQ");
            let n = request.ib_dwords();
            let mut words = [0u32; runlist::IB2_DWORDS];
            runlist::build_request_ib(&mut Stream::new(&mut words), &request)
                .expect("IB de runlist prevalidado");
            for (i, &word) in words[..n].iter().enumerate() {
                ib.mem.write32(ib.offset + i * 4, word);
            }
            // El MEC fetches el IB mediante GART; que el respaldo host llegue
            // antes de publicar el RUN_LIST que lo referencia.
            std::sync::atomic::fence(std::sync::atomic::Ordering::Release);
            flush_hdp(c);
            let sdma = crate::rings::RingLayout::new(0x800_0000, l.mc_base);
            crate::gart::readback_matches(
                c,
                &sdma,
                ib.gpu_addr,
                ib.mem,
                ib.offset,
                n * 4,
                l.end,
                step,
            )
            .map_err(Error::GartReadback)?;
            if request.emit_set_resources {
                // KFD (set_sched_resources): SET_RESOURCES se envía una sola
                // vez con la máscara completa; el mapa de reconstrucción no
                // lo reemite.
                runlist::set_resources(&mut stream, request.vmid_mask, request.queue_mask)
                    .expect("caben");
                // Sonda de frontera: si el fence final vuelve a faltar, estos
                // dos valores distinguen SET_RESOURCES del procesamiento de la
                // runlist.
                runlist::query_status(&mut stream, l.mc(l.kiq_wb + 16), RESOURCES_DONE)
                    .expect("caben");
                gfx::fence_compute(
                    &mut stream,
                    l.mc(l.kiq_wb + 20),
                    u64::from(RESOURCES_RELEASE_SEQ),
                    gfx::FenceFlags::default(),
                )
                .expect("caben");
            }
            runlist::run_list(&mut stream, ib.gpu_addr, n as u32, request.process_cnt())
                .expect("IB GART prevalidado");
            runlist::query_status(&mut stream, l.mc(l.kiq_wb + 8), RUNLIST_DONE).expect("caben");
        }
        Submission::Unmap => {
            step("KIQ: UNMAP_QUEUES de las colas no estáticas");
            runlist::unmap_queues(&mut stream).expect("caben");
            runlist::query_status(&mut stream, l.mc(l.kiq_wb + 8), RUNLIST_DONE).expect("caben");
        }
        Submission::Reset(target) => {
            step(&format!("KIQ: UNMAP_QUEUES reset_queues {target:?}"));
            emit_reset(&mut stream, target).expect("destino prevalidado");
            runlist::query_status(&mut stream, l.mc(l.kiq_wb + 8), RUNLIST_DONE).expect("caben");
        }
    }
    // gfx_v8_0_ring_emit_fence_compute: RELEASE_MEM con vaciado de L1/L2.
    gfx::fence_compute(
        &mut stream,
        l.mc(l.kiq_wb + 12),
        u64::from(RELEASE_SEQ),
        gfx::FenceFlags::default(),
    )
    .expect("caben");
    for (i, &word) in packet.iter().enumerate() {
        v.write32(c, l.kiq_ring + i as u64 * 4, word);
    }
    flush_hdp(c);
    step("KIQ: configurar rango doorbell MEC y commit HQD (ACTIVE al final)");
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_LOWER, 0);
    c.reg_write(g::CP_MEC_DOORBELL_RANGE_UPPER, 0x17 << 2);
    let status = c.reg_read(g::CP_PQ_STATUS);
    c.reg_write(
        g::CP_PQ_STATUS,
        f::CP_PQ_STATUS::DOORBELL_ENABLE.set(status, 1),
    );
    // gfx_v8_0_kiq_setting antes de mqd_commit, como gfx_v8_0_kiq_init_queue.
    step("KIQ: RLC_CP_SCHEDULERS low=0x28 y luego |0x80");
    let sched = c.reg_read(g::RLC_CP_SCHEDULERS);
    let low = (sched & !0xff) | 0x28;
    c.reg_write(g::RLC_CP_SCHEDULERS, low);
    c.reg_write(g::RLC_CP_SCHEDULERS, low | 0x80);
    step("KIQ: commit HQD bajo SRBM MEC1/pipe1/q0");
    select(c, 1);
    let poll = c.reg_read(g::CP_PQ_WPTR_POLL_CNTL);
    c.reg_write(
        g::CP_PQ_WPTR_POLL_CNTL,
        f::CP_PQ_WPTR_POLL_CNTL::EN.set(poll, 0),
    );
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
    for r in g::CP_MQD_BASE_ADDR..=g::CP_HQD_ACTIVE {
        c.reg_write(r, mqd[idx(r)]);
    }
    c.reg_write(o::SRBM_GFX_CNTL, saved);
    // gfx_v8_0_cp_compute_enable(true) solo para MEC1: no toca MEC2 (sin firmware).
    step("KIQ: CP_MEC_CNTL quitar MEC_ME1_HALT");
    let mec = c.reg_read(g::CP_MEC_CNTL);
    c.reg_write(g::CP_MEC_CNTL, f::CP_MEC_CNTL::MEC_ME1_HALT.set(mec, 0));
    c.delay_us(50);
    let wptr = if matches!(submission, Submission::Map { .. }) {
        KIQ_MAP_WPTR
    } else {
        KIQ_WPTR
    };
    step(&format!(
        "KIQ: publicar WPTR={wptr} en VRAM y BAR2[0], sondear fence (10 ms)"
    ));
    v.write32(c, l.kiq_wb + 4, wptr);
    flush_hdp(c);
    bar.write32(0, wptr).map_err(Error::Doorbell)?;
    let mut elapsed = 0;
    loop {
        invalidate_hdp(c);
        let query_status = v.read32(c, l.kiq_wb + 8);
        let old = c.reg_read(o::SRBM_GFX_CNTL);
        select(c, 1);
        let rptr = c.reg_read(g::CP_HQD_PQ_RPTR);
        let active = c.reg_read(g::CP_HQD_ACTIVE);
        c.reg_write(o::SRBM_GFX_CNTL, old);
        let release = v.read32(c, l.kiq_wb + 12);
        let scratch1 = c.reg_read(g::SCRATCH_REG1);
        let complete = match submission {
            Submission::Probe => {
                query_status == PROOF || release == RELEASE_SEQ || scratch1 == SCRATCH1_PROOF
            }
            Submission::Map { .. } | Submission::Unmap | Submission::Reset(_) => {
                query_status == RUNLIST_DONE && release == RELEASE_SEQ
            }
        };
        if complete {
            // kfd_mqd_manager_vi::check_preemption_failed: un fence completo
            // no basta si HIQ.MQD.queue_doorbell_id0 quedó distinto de cero.
            let preempt_doorbell = if submission.removes_queues() {
                invalidate_hdp(c);
                v.read32(c, l.kiq_mqd + MQD_QUEUE_DOORBELL_ID0)
            } else {
                0
            };
            if preempt_doorbell != 0 {
                step(&format!(
                    "KIQ: UNMAP abandonado por MEC, queue_doorbell_id0={preempt_doorbell:#x}"
                ));
            }
            // El teardown de abajo pone MEC1 en HALT. El fence de UNMAP no
            // garantiza que el MEC ya haya bajado CP_HQD_ACTIVE de la ranura
            // de usuario; con el MEC detenido nadie lo baja y la siguiente
            // cola que el HWS ponga ahí se traba (W tras U: 044145 vs 045404).
            // amdgpu nunca detiene el MEC entre operaciones; aquí se espera,
            // con el MEC corriendo, a que las ranuras HWS queden inactivas.
            let slots_active = if submission.removes_queues() && preempt_doorbell == 0 {
                let mut waited = 0;
                let mut mask = hws_slots_active(c);
                while mask != 0 && waited < WAIT_US {
                    c.delay_us(10);
                    waited += 10;
                    mask = hws_slots_active(c);
                }
                step(&format!(
                    "KIQ: ranuras HWS activas tras UNMAP {mask:#x} ({waited} us, MEC corriendo)"
                ));
                mask
            } else {
                0
            };
            teardown(c, saved, step);
            if preempt_doorbell != 0 {
                return Err(Error::PreemptionFailed(preempt_doorbell));
            }
            return Ok(Probe {
                rptr,
                fence: query_status,
                active,
                slots_active,
            });
        }
        if elapsed >= WAIT_US {
            let seen = seen(c, l);
            teardown(c, saved, step);
            return Err(Error::Timeout {
                active,
                rptr,
                fence: query_status,
                seen,
            });
        }
        c.delay_us(10);
        elapsed += 10;
    }
}

/// Estado completo tras la prueba, para el informe.
pub fn seen(c: &mut dyn Card, l: &ComputeLayout) -> KiqSeen {
    invalidate_hdp(c);
    let mut v = Vram::new();
    let saved = c.reg_read(o::SRBM_GFX_CNTL);
    select(c, 1);
    let hqd_error = c.reg_read(g::CP_HQD_ERROR);
    c.reg_write(o::SRBM_GFX_CNTL, saved);
    KiqSeen {
        write_data: v.read32(c, l.kiq_wb + 8),
        release_mem: v.read32(c, l.kiq_wb + 12),
        scratch1: c.reg_read(g::SCRATCH_REG1),
        rptr_report: v.read32(c, l.kiq_wb),
        hqd_error,
        cpc_status: c.reg_read(g::CP_CPC_STATUS),
        cpc_busy: c.reg_read(g::CP_CPC_BUSY_STAT),
        resources_done: v.read32(c, l.kiq_wb + 16),
        resources_release: v.read32(c, l.kiq_wb + 20),
    }
}

/// `gfx_v8_0_deactivate_hqd` + `cp_compute_enable(false)`: deja la KIQ fuera y
/// MEC1 en HALT pase lo que pase, con plazo acotado.
fn teardown(c: &mut dyn Card, saved: u32, step: &mut dyn FnMut(&str)) {
    step("KIQ: dequeue del HQD, MEC1 en HALT, RLC_CP_SCHEDULERS sin KIQ");
    select(c, 1);
    if c.reg_read(g::CP_HQD_ACTIVE) & 1 != 0 {
        let d = c.reg_read(g::CP_HQD_DEQUEUE_REQUEST);
        c.reg_write(
            g::CP_HQD_DEQUEUE_REQUEST,
            f::CP_HQD_DEQUEUE_REQUEST::DEQUEUE_REQ.set(d, 1),
        );
        let mut waited = 0;
        while c.reg_read(g::CP_HQD_ACTIVE) & 1 != 0 && waited < WAIT_US {
            c.delay_us(10);
            waited += 10;
        }
    }
    c.reg_write(g::CP_HQD_DEQUEUE_REQUEST, 0);
    c.reg_write(g::CP_HQD_PQ_RPTR, 0);
    c.reg_write(g::CP_HQD_PQ_WPTR, 0);
    c.reg_write(o::SRBM_GFX_CNTL, saved);
    let mec = c.reg_read(g::CP_MEC_CNTL);
    c.reg_write(
        g::CP_MEC_CNTL,
        f::CP_MEC_CNTL::MEC_ME1_HALT.set(f::CP_MEC_CNTL::MEC_ME2_HALT.set(mec, 1), 1),
    );
    let sched = c.reg_read(g::RLC_CP_SCHEDULERS);
    c.reg_write(g::RLC_CP_SCHEDULERS, sched & !0x80);
    c.delay_us(50);
}
