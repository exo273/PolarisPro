// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Paquetes MES/PM4 para registrar una cola de usuario en el scheduler de GMC8.
//!
//! La activación directa del HQD no crea una entrada en la runlist del MEC. KFD
//! usa la KIQ para enviar `SET_RESOURCES`, `MAP_PROCESS`, `MAP_QUEUES` y
//! `RUN_LIST` (Linux v6.12, `kfd_packet_manager_vi.c`, `kfd_pm4_headers_vi.h`).
//! Este módulo construye exactamente esa secuencia mínima para una cola y un
//! proceso; no envía trabajo de usuario ni afirma haberlo ejecutado.

use polaris_pm4::{gfx::packet3, Full, Stream};

use crate::{
    gart::{GART_BYTES, GART_START},
    rings::HostMem,
};

/// Una vista de memoria host ya mapeada por VFIO y por una PTE de la GART VMID0.
/// `gpu_addr` corresponde a `mem[offset]`, como `amdgpu_bo_gpu_offset` en KFD.
#[derive(Clone, Copy)]
pub struct GttBuffer<'a> {
    pub gpu_addr: u64,
    pub mem: &'a dyn HostMem,
    pub offset: usize,
}

impl GttBuffer<'_> {
    pub fn fits(&self, bytes: usize) -> bool {
        is_gtt(self.gpu_addr)
            && self.gpu_addr.is_multiple_of(4)
            && self.offset.is_multiple_of(4)
            && self
                .offset
                .checked_add(bytes)
                .is_some_and(|end| end <= self.mem.len())
    }
}

fn is_gtt(addr: u64) -> bool {
    (GART_START..GART_START + GART_BYTES).contains(&addr)
}

pub const SET_RESOURCES: u8 = 0xa0;
pub const MAP_PROCESS: u8 = 0xa1;
pub const MAP_QUEUES: u8 = 0xa2;
pub const RUN_LIST: u8 = 0xa5;

/// Dwords de `pm4_mes_set_resources` (8) y de cada entrada `MAP_QUEUES` (7).
pub const MAP_QUEUE_DWORDS: usize = 7;
pub const RUNLIST_DWORDS: usize = 4;
/// MAP_PROCESS (16) + MAP_QUEUES (7); SET_RESOURCES va aparte en la KIQ.
pub const IB_DWORDS: usize = 23;
/// IB de reconstrucción (KFD `pm_create_runlist_ib`): los procesos ya
/// mapeados más el nuevo.
pub const IB2_DWORDS: usize = 2 * IB_DWORDS;
/// Bit de `queue_mask` (mec*32 + pipe*8 + queue, `amdgpu_queue_mask_bit_to_set_resource_bit`)
/// de nuestra KIQ: MEC1/pipe1/q0. amdgpu la pone en MEC2 (`amdgpu_gfx_kiq_acquire`),
/// fuera de la máscara de KFD; aquí comparte MEC1, así que el HWS no debe poder
/// asignar ese slot a una cola de usuario.
pub const KIQ_QUEUE_BIT: u32 = 8;
/// Slots de HWS para colas de usuario: MEC1/pipe0, colas 0..7. Excluye la KIQ
/// (bit 8) y deja al MEC elegir entre 8 slots (KFD: `cp_queue_bitmap`).
pub const HWS_QUEUE_MASK: u64 = 0xff;
/// `HWS_QUEUE_MASK` sin las ranuras que siguen con CP_HQD_ACTIVE=1 (bit =
/// cola de MEC1/pipe0). KFD solo ofrece al HWS ranuras libres
/// (`cp_queue_bitmap`); una ranura con estado de una cola anterior trabó la
/// siguiente cola en su RELEASE_MEM (run 20261207-044145). `None` si quedan
/// menos de `needed` ranuras.
pub fn hws_queue_mask_excluding(busy: u32, needed: u32) -> Option<u64> {
    let mask = HWS_QUEUE_MASK & !u64::from(busy);
    (mask.count_ones() >= needed).then_some(mask)
}
pub const UNMAP_QUEUES: u8 = 0xa3;
pub const QUERY_STATUS: u8 = 0xa4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueueMap {
    pub doorbell_index: u32,
    /// `q->gart_mqd_addr`: dirección GART del MQD, no su respaldo IOVA ni MC.
    pub mqd_gtt: u64,
    /// Dirección de la variable WPTR del proceso, no el valor actual de WPTR.
    pub wptr_va: u64,
}

/// Un proceso y su cola en la runlist (`pm4_mes_map_process` +
/// `pm4_mes_map_queues`). El proceso se identifica por su PASID: dos
/// procesos con el mismo PASID chocan en la runlist (el segundo
/// `MAP_PROCESS` sobreescribe el estado del primero).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProcessMap {
    pub queue: QueueMap,
    pub pd_pfn: u32,
    pub pasid: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapRequest {
    pub process: ProcessMap,
    /// Reconstrucción completa de KFD (`pm_create_runlist_ib`): los procesos
    /// ya mapeados se reemiten antes del nuevo en el mismo IB.
    pub preceding: Option<ProcessMap>,
    /// SH_MEM_BASES, SH_MEM_CONFIG, SH_MEM_APE1_BASE y SH_MEM_APE1_LIMIT.
    pub sh: [u32; 4],
    /// `res->vmid_mask` de `pm_set_resources_vi`: un bit por VMID KFD (VMID8 =
    /// 1<<8, VMID9 = 1<<9). Sin este campo una segunda cola de usuario no
    /// podría anunciar su VMID al scheduler del MEC.
    pub vmid_mask: u32,
    /// `res->queue_mask` (32 bits): los slots de CP que el scheduler puede
    /// usar. KFD pasa el bitmap completo de MEC0 (todos los 32 slots en
    /// gfx8); con una máscara de un solo slot la segunda cola no tiene slot
    /// disponible si el primero ya está reservado.
    pub queue_mask: u64,
    /// Si este mapa emite `SET_RESOURCES` en la KIQ. KFD solo lo envía en
    /// init (`set_sched_resources`), nunca en cada `map_queues_cpsch`.
    pub emit_set_resources: bool,
}

impl MapRequest {
    /// Tamaño del IB de este mapa en dwords (un `IB_DWORDS` por proceso).
    pub fn ib_dwords(&self) -> usize {
        IB_DWORDS + usize::from(self.preceding.is_some()) * IB_DWORDS
    }
    /// `process_cnt` de `pm_runlist_vi`: los procesos TOTALES de la runlist
    /// tras este mapa (KFD: `process_cnt` en un solo RUN_LIST).
    pub fn process_cnt(&self) -> u32 {
        u32::from(self.preceding.is_some()) + 1
    }
}

/// `pm_set_resources_vi` para el scheduler de colas de usuario.
/// `bitfields2` empaqueta `vmid_mask:16 | unmap_latency:8 | reserved1:5 |
/// queue_type:3` (kfd_pm4_headers_vi.h). KFD copia `res->vmid_mask` y
/// `res->queue_mask` tal cual (kfd_packet_manager_vi.c): VMID8 ->
/// 0x2001_0100, VMID9 -> 0x2001_0200.
pub fn set_resources(s: &mut Stream, vmid_mask: u32, queue_mask: u64) -> Result<(), Full> {
    if vmid_mask >> 16 != 0 {
        return Err(Full);
    }
    let bitfields2 = vmid_mask
        | (1u32 << 16) // unmap_latency = KFD_UNMAP_LATENCY_MS/100 = 1
        | (1u32 << 29); // queue_type = hsa_interface_queue_hiq
    s.emit(&[
        packet3(SET_RESOURCES, 6),
        bitfields2,
        // `res->queue_mask`: los slots de CP (mec*32 + pipe*8 + queue) que el
        // scheduler puede asignar. KFD: todo el bitmap de MEC0 (32 bits en
        // gfx8, ver amdgpu_amdkfd.c + set_sched_resources).
        queue_mask as u32,
        (queue_mask >> 32) as u32,
        u32::MAX, // gws_mask_lo
        u32::MAX,
        0, // oac_mask
        0, // gds_heap_base/gds_heap_size
    ])
}

/// `pm_map_process_vi`: PASID local (bits 0..15), quantum 10 (bits 25..31),
/// un directorio de páginas y una cola. `pdd->pasid` en KFD es distinto por
/// proceso; los cuatro campos SH_MEM se pasan desde el estado del hardware,
/// no se inventan.
pub fn map_process(
    s: &mut Stream,
    pasid: u32,
    pd_pfn: u32,
    sh_mem_bases: u32,
    sh_mem_config: u32,
    sh_mem_ape1_base: u32,
    sh_mem_ape1_limit: u32,
) -> Result<(), Full> {
    if pasid >> 16 != 0 {
        return Err(Full);
    }
    s.emit(&[
        packet3(MAP_PROCESS, 14),
        pasid | 0x1400_0000, // PASID (bits 0..15), quantum 10 (bits 25..31)
        pd_pfn & 0x0fff_ffff,
        0,
        sh_mem_bases,
        sh_mem_config,
        sh_mem_ape1_base,
        sh_mem_ape1_limit,
        0, // sh_hidden_private_base_vmid
        0, // reserved2
        0, // reserved3
        0, // gds_addr_lo
        0, // gds_addr_hi
        // bitfields10: num_queues en bits 22..31, num_gws en bits 0..5.
        // KFD: num_queues = queue_count (1); num_gws = 0 (sin GDS en esta sonda).
        1 << 22, // num_queues = 1
        0,       // completion_signal_lo
        0,       // completion_signal_hi
    ])
}

/// `pm_map_queues_vi`: slots elegidos por HWS, compute normal, doorbell en dwords.
pub fn map_queue(s: &mut Stream, q: QueueMap) -> Result<(), Full> {
    if q.doorbell_index >= (1 << 21)
        || !is_gtt(q.mqd_gtt)
        || q.mqd_gtt & 3 != 0
        || q.wptr_va & 3 != 0
    {
        return Err(Full);
    }
    s.emit(&[
        packet3(MAP_QUEUES, 5),
        // queue_sel=HWS determined (bit 4), queue_type=normal_compute,
        // engine_sel=compute, num_queues=1 (bits 29..31).
        (1 << 4) | (1 << 29),
        q.doorbell_index << 2,
        q.mqd_gtt as u32,
        (q.mqd_gtt >> 32) as u32,
        q.wptr_va as u32,
        (q.wptr_va >> 32) as u32,
    ])
}

/// `pm_runlist_vi`: RUN_LIST válida para `process_cnt` procesos y un IB de
/// `ib_dwords` dwords (reconstrucción completa de la runlist en cada mapa de
/// KFD). KFD pasa `ib_buffer_obj->gpu_addr`, asignado en GART; no una
/// dirección MC.
pub fn run_list(s: &mut Stream, ib_gtt: u64, ib_dwords: u32, process_cnt: u32) -> Result<(), Full> {
    if !is_gtt(ib_gtt) || ib_gtt & 3 != 0 || process_cnt == 0 || process_cnt >= 16 {
        return Err(Full);
    }
    s.emit(&[
        packet3(RUN_LIST, 2),
        ib_gtt as u32,
        (ib_gtt >> 32) as u32 & 0xffff,
        ib_dwords & 0xfffff | (1 << 23) | (process_cnt << 24), // valid=1
    ])
}

/// IB completo en el orden de KFD (`pm_create_runlist_ib`): el proceso
/// precedente (si lo hay) y luego el actual, cada uno con `MAP_PROCESS` +
/// `MAP_QUEUES`. El RUN_LIST de la KIQ apunta a estos dwords; SET_RESOURCES
/// es otro paquete de la KIQ, igual que en `initialize_cpsch` +
/// `pm_send_runlist`.
pub fn build_request_ib(s: &mut Stream, r: &MapRequest) -> Result<(), Full> {
    if let Some(p) = r.preceding {
        map_process(s, p.pasid, p.pd_pfn, r.sh[0], r.sh[1], r.sh[2], r.sh[3])?;
        map_queue(s, p.queue)?;
    }
    map_process(
        s,
        r.process.pasid,
        r.process.pd_pfn,
        r.sh[0],
        r.sh[1],
        r.sh[2],
        r.sh[3],
    )?;
    map_queue(s, r.process.queue)
}

/// `pm_unmap_queues_vi`: desaloja todas las colas no estáticas. En esta sonda
/// solo existe la KCQ registrada por `build_request_ib`, y QUERY_STATUS delimita el fin.
pub fn unmap_queues(s: &mut Stream) -> Result<(), Full> {
    s.emit(&[
        packet3(UNMAP_QUEUES, 4),
        3 << 4, // queue_sel=unmap_all_non_static_queues, action=preempt, compute
        0,
        0,
        0,
        0,
    ])
}

/// `pm_unmap_queues_vi(filter = BY_PASID, reset = true)`, como
/// `reset_queues_cpsch`: el MEC descarta (no guarda) las colas del proceso.
/// Una cola colgada en un WAIT_REG_MEM no vuelve a ejecutar tras este paquete.
pub fn reset_queues(s: &mut Stream, pasid: u32) -> Result<(), Full> {
    if pasid == 0 || pasid > 0xffff {
        return Err(Full);
    }
    s.emit(&[
        packet3(UNMAP_QUEUES, 4),
        1 | (1 << 4), // action=reset_queues, queue_sel=perform_request_on_pasid_queues, compute
        pasid,
        0,
        0,
        0,
    ])
}

/// `gfx_v8_0_kcq_disable`: UNMAP_QUEUES action=reset_queues sobre la cola
/// cuyo doorbell es `doorbell_index` (queue_sel=0, num_queues=1). Es el reset
/// que amdgpu usa con sus propias KCQ.
pub fn reset_queue_doorbell(s: &mut Stream, doorbell_index: u32) -> Result<(), Full> {
    if doorbell_index >= 1 << 21 {
        return Err(Full);
    }
    s.emit(&[
        packet3(UNMAP_QUEUES, 4),
        1 | (1 << 29), // action=reset_queues, queue_sel=specified, compute, num_queues=1
        doorbell_index << 2,
        0,
        0,
        0,
    ])
}

/// `pm_query_status_vi`: fence MEC después de aceptar los comandos anteriores.
pub fn query_status(s: &mut Stream, addr: u64, value: u32) -> Result<(), Full> {
    if addr & 3 != 0 {
        return Err(Full);
    }
    // pm4_mes_query_status son 7 dwords -> count = 7-2 = 5 (pm_build_pm4_header).
    // Con count=6 el CP lee 8 dwords y desalinea el resto del anillo.
    s.emit(&[
        packet3(QUERY_STATUS, 5),
        0x8000_0000, // command=fence_only_after_write_ack (bits 30..31)
        0,
        addr as u32,
        (addr >> 32) as u32,
        value,
        0,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vi_layout_matches_kfd_field_for_field() {
        // Valores generados por clang con kfd_pm4_headers_vi.h, no calculados
        // otra vez por la implementación Rust.
        let mut resources = [0u32; 8];
        set_resources(&mut Stream::new(&mut resources), 1 << 8, 1).unwrap();
        assert_eq!(
            resources,
            [
                packet3(SET_RESOURCES, 6),
                0x2001_0100,
                1,
                0,
                u32::MAX,
                u32::MAX,
                0,
                0
            ],
            "GWS sigue set_sched_resources (~0); la cola única conserva su bitmap"
        );
        // VMID9: solo cambia vmid_mask (bit 9 de bitfields2); el resto es igual.
        let mut resources9 = [0u32; 8];
        set_resources(&mut Stream::new(&mut resources9), 1 << 9, 1).unwrap();
        assert_eq!(resources9[1], 0x2001_0200, "VMID9 -> vmid_mask bit 9");
        assert_eq!(resources9[0], packet3(SET_RESOURCES, 6));
        // KFD (amdgpu_amdkfd.c + set_sched_resources): queue_mask completo de
        // MEC0 (32 slots en gfx8) y la unión de los VMIDs de la sonda.
        let mut resources2 = [0u32; 8];
        set_resources(
            &mut Stream::new(&mut resources2),
            (1 << 8) | (1 << 9),
            0xffff,
        )
        .unwrap();
        assert_eq!(resources2[1], 0x2001_0300, "vmid_mask VMID8+VMID9");
        assert_eq!(
            resources2[2], 0xffff,
            "queue_mask_lo = todos los slots de MEC0"
        );
        assert_eq!(resources2[3], 0, "queue_mask_hi: MEC0 cabe en 32 bits");
        // vmid_mask de 17 bits no cabe en el campo: se rechaza antes de emitir.
        assert_eq!(
            set_resources(&mut Stream::new(&mut [0u32; 8]), 1 << 16, 0),
            Err(Full)
        );

        let mut ib = [0u32; 23];
        let q = QueueMap {
            doorbell_index: 4,
            mqd_gtt: crate::gart::GART_START + 2 * crate::smu_load::PAGE + 0x2000,
            wptr_va: 0x1_0000_4004,
        };
        let pd = (0xf4_1240_0000_u64 >> 12) as u32;
        let request = MapRequest {
            process: ProcessMap {
                queue: q,
                pd_pfn: pd,
                pasid: 1,
            },
            preceding: None,
            sh: [0x1111, 0x2222, 0x3333, 0x4444],
            vmid_mask: 1 << 8,
            queue_mask: 1,
            emit_set_resources: true,
        };
        build_request_ib(&mut Stream::new(&mut ib), &request).unwrap();
        assert_eq!(
            &ib[..16],
            &[
                packet3(MAP_PROCESS, 14),
                0x1400_0001, // pasid 1 (bits 0..15), quantum 10 (bits 25..31)
                pd,
                0,
                0x1111,
                0x2222,
                0x3333,
                0x4444,
                0,
                0,
                0,
                0,
                0,
                0x0040_0000, // bitfields10: num_queues=1 en bits 22..31; num_gws=0
                0,
                0,
            ]
        );
        assert_eq!(
            &ib[16..23],
            &[
                packet3(MAP_QUEUES, 5),
                0x2000_0010,
                0x0000_0010,
                0x0000_4000,
                0xff,
                0x4004,
                1,
            ]
        );

        let mut rl = [0u32; 4];
        run_list(
            &mut Stream::new(&mut rl),
            crate::gart::GART_START + crate::smu_load::PAGE,
            23,
            1,
        )
        .unwrap();
        assert_eq!(
            rl,
            [
                packet3(RUN_LIST, 2),
                0x0000_1000,
                0xff,
                23 | (1 << 23) | (1 << 24)
            ]
        );

        let mut unmap = [0u32; 6];
        unmap_queues(&mut Stream::new(&mut unmap)).unwrap();
        assert_eq!(unmap, [packet3(UNMAP_QUEUES, 4), 3 << 4, 0, 0, 0, 0]);
        // kfd_pm4_headers_vi.h: action:2 (reset_queues = 1), queue_sel:2 en
        // los bits 4..5 (pasid = 1), pasid:16 en ordinal3.
        let mut reset = [0u32; 6];
        reset_queues(&mut Stream::new(&mut reset), 1).unwrap();
        assert_eq!(reset, [packet3(UNMAP_QUEUES, 4), 0x11, 1, 0, 0, 0]);
        assert_eq!(reset_queues(&mut Stream::new(&mut [0u32; 6]), 0), Err(Full));
        assert_eq!(
            reset_queues(&mut Stream::new(&mut [0u32; 6]), 1 << 16),
            Err(Full)
        );
        // gfx_v8_0_kcq_disable: ACTION(1) | NUM_QUEUES(1), DOORBELL_OFFSET0(idx).
        let mut by_bell = [0u32; 6];
        reset_queue_doorbell(&mut Stream::new(&mut by_bell), 4).unwrap();
        assert_eq!(
            by_bell,
            [packet3(UNMAP_QUEUES, 4), 0x2000_0001, 0x10, 0, 0, 0]
        );
        assert_eq!(
            reset_queue_doorbell(&mut Stream::new(&mut [0u32; 6]), 1 << 21),
            Err(Full)
        );
        let mut query = [0u32; 7];
        query_status(&mut Stream::new(&mut query), 0xf4_1234_5678, 0x1234_5678).unwrap();
        assert_eq!(
            query,
            [
                packet3(QUERY_STATUS, 5),
                0x8000_0000,
                0,
                0x1234_5678,
                0xf4,
                0x1234_5678,
                0
            ]
        );
    }

    #[test]
    fn map_queue_rejects_misaligned_or_out_of_range_addresses() {
        let q = QueueMap {
            doorbell_index: 1 << 21,
            mqd_gtt: 0x1000,
            wptr_va: 0x2000,
        };
        assert_eq!(map_queue(&mut Stream::new(&mut [0; 7]), q), Err(Full));
        let mc_backed = QueueMap {
            doorbell_index: 4,
            mqd_gtt: 0xf4_1244_2000,
            wptr_va: 0x1_0000_4004,
        };
        assert_eq!(
            map_queue(&mut Stream::new(&mut [0; 7]), mc_backed),
            Err(Full),
            "KFD pasa q->gart_mqd_addr, no una dirección MC de VRAM"
        );
        assert_eq!(
            run_list(&mut Stream::new(&mut [0; 4]), 0x1001, 23, 1),
            Err(Full)
        );
        assert_eq!(
            run_list(&mut Stream::new(&mut [0; 4]), 0xf4_1250_0000, 23, 1),
            Err(Full),
            "RUN_LIST debe apuntar al IB GART, no a MC/VRAM"
        );
        // process_cnt de 0 o 16 no cabe en el campo de 4 bits de pm_runlist_vi.
        assert_eq!(
            run_list(&mut Stream::new(&mut [0; 4]), 0x1000, 23, 0),
            Err(Full)
        );
        assert_eq!(
            run_list(&mut Stream::new(&mut [0; 4]), 0x1000, 23, 16),
            Err(Full)
        );
    }

    #[test]
    fn hws_queue_mask_never_offers_the_kiq_slot() {
        // compute::select: SRBM_GFX_CNTL = MEID 1 | pipe 1, queue 0 -> bit 8.
        // mec 0 (MEC1), pipe 1, queue 0.
        assert_eq!(KIQ_QUEUE_BIT, 8);
        assert_eq!(HWS_QUEUE_MASK & (1 << KIQ_QUEUE_BIT), 0);
        assert_ne!(
            HWS_QUEUE_MASK.count_ones(),
            1,
            "más de un slot para 2 colas"
        );
    }

    #[test]
    fn busy_slots_are_never_offered_to_hws() {
        assert_eq!(hws_queue_mask_excluding(0, 2), Some(0xff));
        // Residuo de U en q0: W recibe q1..q7.
        assert_eq!(hws_queue_mask_excluding(0b1, 2), Some(0xfe));
        // Bits fuera de pipe0 no agregan ranuras.
        assert_eq!(hws_queue_mask_excluding(1 << 8, 2), Some(0xff));
        assert_eq!(
            hws_queue_mask_excluding(0x7f, 2),
            None,
            "una sola ranura libre"
        );
        assert_eq!(hws_queue_mask_excluding(0x7f, 1), Some(0x80));
    }

    #[test]
    fn rebuild_runlist_emits_all_processes_with_distinct_pasids() {
        // KFD (map_queues_cpsch + pm_create_runlist_ib): en cada map se
        // reconstruye el IB completo con TODOS los procesos mapeados y un solo
        // RUN_LIST con process_cnt = total. El proceso se identifica por su
        // PASID: dos procesos con el mismo PASID chocan en la runlist (el
        // segundo MAP_PROCESS sobreescribe el estado del primero).
        let q0 = QueueMap {
            doorbell_index: 4,
            mqd_gtt: crate::gart::GART_START + 2 * crate::smu_load::PAGE,
            wptr_va: 0x1_0000_4004,
        };
        let q1 = QueueMap {
            doorbell_index: 5,
            mqd_gtt: crate::gart::GART_START + 6 * crate::smu_load::PAGE,
            wptr_va: 0x1_0000_4004,
        };
        let pd = (0xf4_1240_0000_u64 >> 12) as u32;
        let request = MapRequest {
            process: ProcessMap {
                queue: q1,
                pd_pfn: pd,
                pasid: 2,
            },
            preceding: Some(ProcessMap {
                queue: q0,
                pd_pfn: pd,
                pasid: 1,
            }),
            sh: [0; 4],
            vmid_mask: 0,
            queue_mask: 0,
            emit_set_resources: false,
        };
        assert_eq!(request.ib_dwords(), IB2_DWORDS);
        assert_eq!(request.process_cnt(), 2);
        let mut ib = [0u32; IB2_DWORDS];
        build_request_ib(&mut Stream::new(&mut ib), &request).unwrap();
        // Proceso 0 (ya en la runlist): pasid 1, luego su cola.
        assert_eq!(ib[0], packet3(MAP_PROCESS, 14));
        assert_eq!(ib[1], 0x1400_0001, "pasid 1 en los bits 0..15");
        assert_eq!(ib[16], packet3(MAP_QUEUES, 5));
        assert_eq!(ib[18], 4 << 2, "doorbell de la cola 0 en dwords");
        assert_eq!(ib[19], q0.mqd_gtt as u32);
        // Proceso 1 (nuevo): PASID distinto (2), luego su cola.
        assert_eq!(ib[23], packet3(MAP_PROCESS, 14));
        assert_eq!(ib[24], 0x1400_0002, "pasid 2: proceso distinto");
        assert_eq!(ib[39], packet3(MAP_QUEUES, 5));
        assert_eq!(ib[41], 5 << 2, "doorbell de la cola 1 en dwords");
        assert_eq!(ib[42], q1.mqd_gtt as u32);
        // RUN_LIST: ib_size=46, valid=1, process_cnt=2.
        let mut rl = [0u32; 4];
        run_list(
            &mut Stream::new(&mut rl),
            crate::gart::GART_START + crate::smu_load::PAGE,
            IB2_DWORDS as u32,
            request.process_cnt(),
        )
        .unwrap();
        assert_eq!(
            rl,
            [
                packet3(RUN_LIST, 2),
                0x0000_1000,
                0xff,
                IB2_DWORDS as u32 | (1 << 23) | (2 << 24)
            ]
        );
        // El mapa inicial (sin precedentes) sigue siendo un solo proceso.
        let initial = MapRequest {
            process: ProcessMap {
                queue: q0,
                pd_pfn: pd,
                pasid: 1,
            },
            preceding: None,
            sh: [0; 4],
            vmid_mask: 1 << 8,
            queue_mask: 1,
            emit_set_resources: true,
        };
        assert_eq!(initial.ib_dwords(), IB_DWORDS);
        assert_eq!(initial.process_cnt(), 1);
    }
}
