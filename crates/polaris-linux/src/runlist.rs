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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapRequest {
    pub queue: QueueMap,
    pub pd_pfn: u32,
    /// SH_MEM_BASES, SH_MEM_CONFIG, SH_MEM_APE1_BASE y SH_MEM_APE1_LIMIT.
    pub sh: [u32; 4],
    /// `res->vmid_mask` de `pm_set_resources_vi`: un bit por VMID KFD (VMID8 =
    /// 1<<8, VMID9 = 1<<9). Sin este campo una segunda cola de usuario no
    /// podría anunciar su VMID al scheduler del MEC.
    pub vmid_mask: u32,
}

/// `pm_set_resources_vi` para una cola de usuario. `bitfields2` empaqueta
/// `vmid_mask:16 | unmap_latency:8 | reserved1:5 | queue_type:3`
/// (kfd_pm4_headers_vi.h). KFD copia `res->vmid_mask` tal cual
/// (kfd_packet_manager_vi.c): VMID8 -> 0x2001_0100, VMID9 -> 0x2001_0200.
pub fn set_resources(s: &mut Stream, vmid_mask: u32) -> Result<(), Full> {
    if vmid_mask >> 16 != 0 {
        return Err(Full);
    }
    let bitfields2 = vmid_mask
        | (1u32 << 16) // unmap_latency = KFD_UNMAP_LATENCY_MS/100 = 1
        | (1u32 << 29); // queue_type = hsa_interface_queue_hiq
    s.emit(&[
        packet3(SET_RESOURCES, 6),
        bitfields2,
        // Cola única de esta sonda. El bitmap completo de KFD depende de
        // cp_queue_bitmap y de la transformación pipe*8+queue del ASIC; no se
        // sustituye por una máscara inventada. GWS sí es literalmente ~0.
        1,
        0,
        u32::MAX, // gws_mask_lo
        u32::MAX,
        0, // oac_mask
        0, // gds_heap_base/gds_heap_size
    ])
}

/// `pm_map_process_vi`: un PASID local, un directorio de páginas y una cola.
/// Los cuatro campos SH_MEM se pasan desde el estado del hardware, no se inventan.
pub fn map_process(
    s: &mut Stream,
    pd_pfn: u32,
    sh_mem_bases: u32,
    sh_mem_config: u32,
    sh_mem_ape1_base: u32,
    sh_mem_ape1_limit: u32,
) -> Result<(), Full> {
    s.emit(&[
        packet3(MAP_PROCESS, 14),
        0x1400_0001, // PASID 1 (local de esta sonda), quantum 10 (bits 25..31)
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

/// `pm_runlist_vi`: RUN_LIST válida para un proceso y un IB de 23 dwords.
/// KFD pasa `ib_buffer_obj->gpu_addr`, asignado en GART; no una dirección MC.
pub fn run_list(s: &mut Stream, ib_gtt: u64) -> Result<(), Full> {
    if !is_gtt(ib_gtt) || ib_gtt & 3 != 0 {
        return Err(Full);
    }
    s.emit(&[
        packet3(RUN_LIST, 2),
        ib_gtt as u32,
        (ib_gtt >> 32) as u32 & 0xffff,
        IB_DWORDS as u32 | (1 << 23) | (1 << 24), // valid=1, process_cnt=1
    ])
}

/// IB completo: MAP_PROCESS + MAP_QUEUES.
/// El RUN_LIST de la KIQ apunta a estos 23 dwords; SET_RESOURCES es otro
/// paquete de la KIQ, igual que en `initialize_cpsch` + `pm_send_runlist`.
pub fn build_ib(s: &mut Stream, q: QueueMap, pd_pfn: u32, sh: [u32; 4]) -> Result<(), Full> {
    map_process(s, pd_pfn, sh[0], sh[1], sh[2], sh[3])?;
    map_queue(s, q)
}

/// `pm_unmap_queues_vi`: desaloja todas las colas no estáticas. En esta sonda
/// solo existe la KCQ registrada por `build_ib`, y QUERY_STATUS delimita el fin.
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
        set_resources(&mut Stream::new(&mut resources), 1 << 8).unwrap();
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
        set_resources(&mut Stream::new(&mut resources9), 1 << 9).unwrap();
        assert_eq!(resources9[1], 0x2001_0200, "VMID9 -> vmid_mask bit 9");
        assert_eq!(resources9[0], packet3(SET_RESOURCES, 6));
        // vmid_mask de 17 bits no cabe en el campo: se rechaza antes de emitir.
        assert_eq!(
            set_resources(&mut Stream::new(&mut [0u32; 8]), 1 << 16),
            Err(Full)
        );

        let mut ib = [0u32; 23];
        let q = QueueMap {
            doorbell_index: 4,
            mqd_gtt: crate::gart::GART_START + 2 * crate::smu_load::PAGE + 0x2000,
            wptr_va: 0x1_0000_4004,
        };
        let pd = (0xf4_1240_0000_u64 >> 12) as u32;
        build_ib(
            &mut Stream::new(&mut ib),
            q,
            pd,
            [0x1111, 0x2222, 0x3333, 0x4444],
        )
        .unwrap();
        assert_eq!(
            &ib[..16],
            &[
                packet3(MAP_PROCESS, 14),
                0x1400_0001,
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
        assert_eq!(run_list(&mut Stream::new(&mut [0; 4]), 0x1001), Err(Full));
        assert_eq!(
            run_list(&mut Stream::new(&mut [0; 4]), 0xf4_1250_0000),
            Err(Full),
            "RUN_LIST debe apuntar al IB GART, no a MC/VRAM"
        );
    }
}
