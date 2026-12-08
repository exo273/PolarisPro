// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
use compute::{kiq_probe, ComputeLayout, DoorbellBar, Error};
use polaris_atombios::atom::Card;
use polaris_linux::compute;
use polaris_linux::rings::HostMem;
use polaris_linux::runlist::GttBuffer;
use polaris_regs::{bif_5_0::mm as b, gfx_8_0::mm as g, gmc_8_1::mm as m, oss_3_0::mm as o};
use std::collections::HashMap;

use std::sync::{Arc, Mutex};
#[derive(Default)]
struct Fake {
    regs: HashMap<u32, u32>,
    vram: HashMap<u64, u32>,
    index: u64,
    hi: u64,
    writes: Vec<(u32, u32)>,
    bells: Arc<Mutex<Vec<(usize, u32)>>>,
    delays: u32,
    execute: bool,
    runlist_result: bool,
    preempt_doorbell: u32,
    release_result: bool,
    iova_backing: Option<TestHost>,
    /// Lecturas de CP_HQD_ACTIVE en MEC1/pipe0/q0 que siguen en 1 tras el
    /// fence de UNMAP (el MEC lo baja después, mientras corre).
    slot0_active_reads: u32,
    /// CP_MEC_CNTL tenía MEC_ME1_HALT cuando q0 aún estaba activa.
    halted_with_slot0_active: bool,
    /// Modela CP_HQD_ACTIVE por ranura de MEC1/pipe0 (q0 = residuo).
    models_slots: bool,
}

impl Card for Fake {
    fn reg_read(&mut self, r: u32) -> u32 {
        if r == b::MM_DATA {
            if self.execute && !self.bells.lock().unwrap().is_empty() {
                if self.index == 0x8100000 + 3 * 4096 + 8 {
                    let valid = if self.runlist_position().is_some() {
                        self.runlist_ib_via_gart().is_ok()
                    } else {
                        // El control WRITE_DATA de J no transporta una runlist.
                        true
                    };
                    return if self.runlist_result && valid {
                        compute::RUNLIST_DONE
                    } else {
                        0x4b49_5121
                    };
                }
                if self.runlist_result
                    && self.release_result
                    && self.index == 0x8100000 + 3 * 4096 + 12
                {
                    let has_runlist = self.runlist_position().is_some();
                    if !has_runlist || self.runlist_ib_via_gart().is_ok() {
                        return compute::RELEASE_SEQ;
                    }
                }
                let ring = layout().kiq_ring;
                if self.index == layout().kiq_wb + 16
                    && self.vram.get(&(ring + 8 * 4)).copied()
                        == Some(polaris_pm4::gfx::packet3(0xa4, 5))
                {
                    self.vram.insert(self.index, compute::RESOURCES_DONE);
                    return compute::RESOURCES_DONE;
                }
                if self.index == layout().kiq_wb + 20
                    && self.vram.get(&(ring + 15 * 4)).copied()
                        == Some(polaris_pm4::gfx::packet3(0x49, 5))
                {
                    self.vram.insert(self.index, compute::RESOURCES_RELEASE_SEQ);
                    return compute::RESOURCES_RELEASE_SEQ;
                }
            }
            if self.index == 0x8100000 + 4096 + compute::MQD_QUEUE_DOORBELL_ID0 {
                return self.preempt_doorbell;
            }
            return *self.vram.get(&self.index).unwrap_or(&0);
        }
        if r == g::CP_HQD_ACTIVE && self.models_slots {
            let srbm = self.regs.get(&o::SRBM_GFX_CNTL).copied().unwrap_or(0);
            // Ranuras de usuario MEC1/pipe0: q0 modela el residuo; el resto libre.
            if srbm & 0xf == 1 << 2 {
                if srbm == 1 << 2 && self.slot0_active_reads > 0 {
                    self.slot0_active_reads -= 1;
                    return 1;
                }
                return 0;
            }
        }
        if self.execute && r == g::CP_HQD_PQ_RPTR {
            return if let Some(at) = self.runlist_position() {
                if self.runlist_ib_via_gart().is_err() {
                    at as u32 + 4
                } else if at == 22 {
                    40
                } else {
                    20
                }
            } else {
                16
            };
        }
        *self.regs.get(&r).unwrap_or(&0)
    }
    fn reg_write(&mut self, r: u32, v: u32) {
        if r == g::CP_MEC_CNTL && v & (1 << 30) != 0 && self.slot0_active_reads > 0 {
            self.halted_with_slot0_active = true;
        }
        self.writes.push((r, v));
        self.regs.insert(r, v);
        if r == b::MM_INDEX {
            self.index = (self.hi << 31) | u64::from(v & 0x7fff_ffff);
        }
        if r == b::MM_INDEX_HI {
            self.hi = u64::from(v);
            self.index = (self.hi << 31) | (self.index & 0x7fff_ffff);
        }
        if r == o::SDMA0_GFX_RB_WPTR {
            self.run_sdma_readback(v);
        }
        if r == b::MM_DATA {
            self.vram.insert(self.index, v);
            // El backing IOVA es una memoria distinta de la VRAM indexada.
            // Solo la región asignada al IB se refleja aquí, al escribir KIQ.
            if (IB_IOVA_BACKING_VRAM..IB_IOVA_BACKING_VRAM + 4096).contains(&self.index) {
                if let Some(host) = &self.iova_backing {
                    host.write32((self.index - IB_IOVA_BACKING_VRAM) as usize, v);
                }
            }
        }
    }
    fn delay_us(&mut self, us: u32) {
        self.delays += us;
    }
}
impl DoorbellBar for Fake {
    fn write32(&mut self, offset: usize, v: u32) -> Result<(), String> {
        self.bells.lock().unwrap().push((offset, v));
        Ok(())
    }
}
const GART_TABLE_VRAM: u64 = 0x1100_0000;
const IB_IOVA_BACKING_VRAM: u64 = 0x1244_2000;
fn layout() -> ComputeLayout {
    // El layout de KIQ conserva su ventana histórica; la GART se valida aparte.
    ComputeLayout::new(0x8100000, 0xf400000000, 0x8200000).unwrap()
}
fn run(f: &mut Fake, bar: bool) -> (Result<compute::Probe, Error>, Vec<String>) {
    let mut steps = vec![];
    // Fake owns both interfaces; split only in the test via a separate BAR proxy.
    let mut bell = Bell(f.bells.clone());
    let result = kiq_probe(
        f,
        bar.then_some(&mut bell as &mut dyn DoorbellBar),
        &layout(),
        0x5fe,
        &mut |s| steps.push(s.to_string()),
    );
    (result, steps)
}
struct Bell(Arc<Mutex<Vec<(usize, u32)>>>);
impl DoorbellBar for Bell {
    fn write32(&mut self, o: usize, v: u32) -> Result<(), String> {
        self.0.lock().unwrap().push((o, v));
        Ok(())
    }
}

/// Backing IOVA separado: la escritura de KIQ lo actualiza junto con la
/// memoria indexada; no se prellena con una instantánea del IB esperado.
#[derive(Clone, Default)]
struct TestHost(Arc<Mutex<HashMap<usize, u32>>>);
impl HostMem for TestHost {
    fn bus_addr(&self) -> u64 {
        0x4081_1000
    }
    fn len(&self) -> usize {
        8192
    }
    fn read32(&self, off: usize) -> u32 {
        *self.0.lock().unwrap().get(&off).unwrap_or(&0)
    }
    fn write32(&self, off: usize, value: u32) {
        self.0.lock().unwrap().insert(off, value);
    }
}
fn gtt_ib(host: &TestHost) -> GttBuffer<'_> {
    GttBuffer {
        gpu_addr: polaris_linux::gart::GART_START + 4096,
        mem: host,
        offset: 0,
    }
}

impl Fake {
    /// Traduce una dirección de la GART plana hasta el offset del backing IOVA.
    fn gart_offset(&self, ib: u64) -> Result<usize, &'static str> {
        use polaris_linux::gart::{GART_BYTES, GART_START, PTE_SYSTEM_RW};
        let l = layout();
        if !(GART_START..GART_START + GART_BYTES).contains(&ib) {
            return Err("dirección fuera de la ventana GART");
        }
        let start = u64::from(
            self.regs
                .get(&m::VM_CONTEXT0_PAGE_TABLE_START_ADDR)
                .copied()
                .unwrap_or(0),
        ) << 12;
        let end = (u64::from(
            self.regs
                .get(&m::VM_CONTEXT0_PAGE_TABLE_END_ADDR)
                .copied()
                .unwrap_or(0),
        ) + 1)
            << 12;
        if self.regs.get(&m::VM_CONTEXT0_CNTL).copied().unwrap_or(0) & 1 == 0
            || !(start..end).contains(&ib)
        {
            return Err("VM_CONTEXT0 no habilita esa dirección");
        }
        let table_mc = u64::from(
            self.regs
                .get(&m::VM_CONTEXT0_PAGE_TABLE_BASE_ADDR)
                .copied()
                .unwrap_or(0),
        ) << 12;
        let pte_off = (ib - GART_START) / 4096 * 8;
        let table_vram = table_mc - l.mc_base;
        let pte = u64::from(self.vram.get(&(table_vram + pte_off)).copied().unwrap_or(0))
            | u64::from(
                self.vram
                    .get(&(table_vram + pte_off + 4))
                    .copied()
                    .unwrap_or(0),
            ) << 32;
        if pte & PTE_SYSTEM_RW != PTE_SYSTEM_RW {
            return Err("PTE del IB ausente o sin flags GART");
        }
        let iova = (pte & !(PTE_SYSTEM_RW | 0xfff))
            .checked_add(ib & 0xfff)
            .ok_or("overflow IOVA del IB")?;
        let host = self
            .iova_backing
            .as_ref()
            .ok_or("sin backing IOVA para el IB")?;
        iova.checked_sub(host.bus_addr())
            .map(|offset| offset as usize)
            .ok_or("la PTE apunta antes del backing IOVA")
    }

    fn runlist_position(&self) -> Option<u64> {
        let ring = layout().kiq_ring;
        (0..64).find(|&i| {
            self.vram.get(&(ring + i * 4)).copied() == Some(polaris_pm4::gfx::packet3(0xa5, 2))
        })
    }

    /// Lee el IB por GART (los dwords que RUN_LIST declara), no por un
    /// espejo VRAM prellenado.
    fn runlist_ib_via_gart(&self) -> Result<Vec<u32>, &'static str> {
        let l = layout();
        let at = self.runlist_position().ok_or("falta RUN_LIST")?;
        let ib = u64::from(
            self.vram
                .get(&(l.kiq_ring + (at + 1) * 4))
                .copied()
                .unwrap_or(0),
        ) | u64::from(
            self.vram
                .get(&(l.kiq_ring + (at + 2) * 4))
                .copied()
                .unwrap_or(0),
        ) << 32;
        // bitfields4: ib_size (bits 0..19), valid (bit 23), process_cnt (24..27).
        let flags = self
            .vram
            .get(&(l.kiq_ring + (at + 3) * 4))
            .copied()
            .unwrap_or(0);
        let ib_dwords = (flags & 0xfffff) as usize;
        let process_cnt = (flags >> 24 & 0xf) as usize;
        let offset = self.gart_offset(ib)?;
        let host = self
            .iova_backing
            .as_ref()
            .ok_or("sin backing IOVA para el IB")?;
        if offset + ib_dwords * 4 > host.len() {
            return Err("el IB queda fuera del backing IOVA");
        }
        let ib = (0..ib_dwords)
            .map(|i| host.read32(offset + i * 4))
            .collect::<Vec<_>>();
        // KFD: ib_size = process_cnt * (MAP_PROCESS + MAP_QUEUES).
        if process_cnt == 0 || ib_dwords != process_cnt * polaris_linux::runlist::IB_DWORDS {
            return Err("RUN_LIST: ib_size y process_cnt no corresponden");
        }
        for p in 0..process_cnt {
            let b = p * polaris_linux::runlist::IB_DWORDS;
            if ib[b] != polaris_pm4::gfx::packet3(polaris_linux::runlist::MAP_PROCESS, 14)
                || ib[b + 16] != polaris_pm4::gfx::packet3(polaris_linux::runlist::MAP_QUEUES, 5)
                || ib[b + 13] != (1 << 22)
            // num_queues=1 en bits 22..31 (bitfields10)
            {
                return Err("IB GART no contiene MAP_PROCESS + MAP_QUEUES válidos");
            }
        }
        Ok(ib)
    }

    /// COPY_LINEAR + FENCE del control previo a RUN_LIST. La fuente pasa por
    /// la misma PTE que usará el MEC; un fence no sustituye los datos copiados.
    fn run_sdma_readback(&mut self, wptr: u32) {
        if wptr == 0 {
            return;
        }
        let l = layout();
        let ring = polaris_linux::rings::RingLayout::new(0x800_0000, l.mc_base).sdma_ring;
        let dw = |f: &Self, i: u64| f.vram.get(&(ring + i * 4)).copied().unwrap_or(0);
        if dw(self, 0) & 0xff == 1 {
            let bytes = u64::from(dw(self, 1));
            let src = u64::from(dw(self, 3)) | u64::from(dw(self, 4)) << 32;
            let dst = u64::from(dw(self, 5)) | u64::from(dw(self, 6)) << 32;
            if let Some(host) = self.iova_backing.clone() {
                for i in 0..bytes / 4 {
                    if let Ok(offset) = self.gart_offset(src + i * 4) {
                        let value = host.read32(offset);
                        self.vram.insert(dst - l.mc_base + i * 4, value);
                    }
                }
            }
        }
        for i in 0..u64::from(wptr) / 4 - 3 {
            if dw(self, i) & 0xff == 5 {
                let addr = u64::from(dw(self, i + 1)) | u64::from(dw(self, i + 2)) << 32;
                self.vram.insert(addr - l.mc_base, dw(self, i + 3));
            }
        }
    }
}

#[test]
fn missing_ib_gart_pte_prevents_query_and_release() {
    let l = layout();
    let queue = polaris_linux::runlist::QueueMap {
        doorbell_index: 4,
        mqd_gtt: polaris_linux::gart::GART_START + 2 * 4096,
        wptr_va: 0x1_0000_4004,
    };
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: true,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let host = TestHost::default();
    f.iova_backing = Some(host.clone());
    // El contexto está habilitado: falta únicamente la PTE del IB.
    let gart =
        polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, l.mc_base, host.bus_addr()).unwrap();
    f.regs.insert(m::MC_VM_FB_LOCATION, 0xf5ff_f400);
    polaris_linux::gart::enable(&mut f, &gart).unwrap();
    let result = compute::kiq_map_queue(
        &mut f,
        Some(&mut bell),
        &l,
        0x5fe,
        polaris_linux::runlist::MapRequest {
            process: polaris_linux::runlist::ProcessMap {
                queue,
                pd_pfn: 1,
                pasid: 1,
            },
            preceding: None,
            sh: [0; 4],
            vmid_mask: 1 << 8,
            queue_mask: 1,
            emit_set_resources: true,
        },
        gtt_ib(&host),
        &mut |_| {},
    );
    assert!(
        matches!(result, Err(Error::GartReadback(_))),
        "sin PTE el readback SDMA debe impedir RUN_LIST: {result:?}"
    );
    assert!(f.bells.lock().unwrap().is_empty());
    assert_ne!(f.regs[&m::VM_CONTEXT0_CNTL] & 1, 0);
    assert!(f
        .gart_offset(polaris_linux::gart::GART_START + 4096)
        .is_err_and(|reason| reason.contains("PTE")));
}

#[test]
fn no_bar_is_read_only_gate() {
    let mut f = Fake::default();
    let (result, steps) = run(&mut f, false);
    assert!(matches!(result, Err(Error::MissingBar)));
    assert!(f.writes.is_empty());
    assert!(f.bells.lock().unwrap().is_empty());
    assert!(!steps.is_empty());
}
#[test]
fn active_queue_is_never_overwritten_and_srbm_is_restored() {
    let mut f = Fake::default();
    f.regs.insert(o::SRBM_GFX_CNTL, 0x107);
    f.regs.insert(g::CP_HQD_ACTIVE, 1);
    let (result, _) = run(&mut f, true);
    assert!(matches!(result, Err(Error::ActiveQueue(1))));
    assert_eq!(
        f.writes,
        vec![(o::SRBM_GFX_CNTL, 5), (o::SRBM_GFX_CNTL, 0x107)]
    );
    assert!(f.bells.lock().unwrap().is_empty());
}
#[test]
fn kiq_commits_ordered_hqd_and_times_out_bounded() {
    let mut f = Fake::default();
    f.regs.insert(g::CP_ME_CNTL, 0);
    f.regs.insert(g::CP_MEC_CNTL, 0);
    let (result, steps) = run(&mut f, true);
    assert!(matches!(result, Err(Error::Timeout { .. })), "{result:?}");
    assert_eq!(*f.bells.lock().unwrap(), vec![(0, compute::KIQ_WPTR)]);
    assert_eq!(
        f.vram[&layout().kiq_wb.saturating_add(4)],
        compute::KIQ_WPTR
    );
    // offsetof(struct vi_mqd, compute_static_thread_mgmt_se0..3), compilado de
    // vi_structs.h: 23, 24, 26, 27 (25 es compute_tmpring_size).
    for i in [23u64, 24, 26, 27] {
        assert_eq!(f.vram[&(layout().kiq_mqd + i * 4)], u32::MAX, "dword {i}");
    }
    assert_eq!(f.vram[&(layout().kiq_mqd + 25 * 4)], 0);
    assert_eq!(f.vram[&(layout().kiq_mqd + 28 * 4)], 0);
    assert!(f.delays <= 100_000);
    let regs: Vec<u32> = f.writes.iter().map(|(r, _)| *r).collect();
    let pos = |r| regs.iter().position(|&x| x == r).unwrap();
    assert!(pos(g::CP_HQD_VMID) < pos(g::CP_HQD_EOP_CONTROL));
    assert!(pos(g::CP_HQD_EOP_CONTROL) < pos(g::CP_HQD_EOP_RPTR));
    assert!(pos(g::CP_HQD_EOP_RPTR) < pos(g::CP_HQD_EOP_EVENTS));
    assert!(pos(g::CP_HQD_EOP_EVENTS) < pos(g::CP_MQD_BASE_ADDR));
    assert!(pos(g::CP_MQD_BASE_ADDR) < pos(g::CP_HQD_ACTIVE));
    // gfx_v8_0_kiq_init_queue: kiq_setting antes de mqd_commit.
    assert!(pos(g::RLC_CP_SCHEDULERS) < pos(g::CP_HQD_VMID));
    // kcq_resume -> cp_compute_enable: MEC1 sale de HALT después del commit.
    let unhalt = f
        .writes
        .iter()
        .position(|&(r, v)| r == g::CP_MEC_CNTL && v & (1 << 30) == 0)
        .expect("MEC1 nunca sale de HALT");
    assert!(pos(g::CP_HQD_ACTIVE) < unhalt);
    // Al fallar: dequeue del HQD y MEC1 detenido otra vez.
    assert!(f
        .writes
        .iter()
        .any(|&(r, v)| r == g::CP_HQD_DEQUEUE_REQUEST && v & 7 != 0));
    assert_ne!(f.regs[&g::CP_MEC_CNTL] & (1 << 30), 0);
    assert_eq!(f.regs[&o::SRBM_GFX_CNTL], 0);
    assert!(steps.iter().any(|s| s.contains("CP_HQD_ACTIVE")));
}
#[test]
fn kiq_fence_success_reports_observed_values() {
    let mut f = Fake {
        execute: true,
        ..Fake::default()
    };
    let (result, _) = run(&mut f, true);
    assert_eq!(result.unwrap().fence, 0x4b49_5121);
    assert_eq!(*f.bells.lock().unwrap(), vec![(0, compute::KIQ_WPTR)]);
}
#[test]
fn kcq_snapshot_does_not_write_hqd() {
    let mut f = Fake::default();
    f.regs.insert(o::SRBM_GFX_CNTL, 0x107);
    f.regs.insert(g::CP_HQD_ACTIVE, 1);
    assert_eq!(compute::kcq_read_only(&mut f), (1, 0, 0));
    assert_eq!(
        f.writes,
        vec![(o::SRBM_GFX_CNTL, 4), (o::SRBM_GFX_CNTL, 0x107)]
    );
}

#[test]
fn existing_kiq_scheduler_is_not_overwritten() {
    let mut f = Fake::default();
    f.regs.insert(g::RLC_CP_SCHEDULERS, 0xa0);
    let (result, _) = run(&mut f, true);
    assert_eq!(result, Err(Error::SchedulerBusy(0xa0)));
    assert!(f.writes.is_empty());
    assert!(f.bells.lock().unwrap().is_empty());
}
#[test]
fn mec_firmware_gate_refuses_partial_status() {
    let mut f = Fake::default();
    let mut steps = vec![];
    let mut bell = Bell(f.bells.clone());
    let result = kiq_probe(&mut f, Some(&mut bell), &layout(), 0x180, &mut |s| {
        steps.push(s.to_string())
    });
    assert_eq!(result, Err(Error::MissingMecFirmware(0x180)));
    assert!(f.writes.is_empty());
    assert!(f.bells.lock().unwrap().is_empty());
}
#[test]
fn invalid_layout_rejects_ring_region_and_overlap() {
    assert!(ComputeLayout::new(0x8000000, 0xf400000000, 0x8200000).is_err());
    assert!(ComputeLayout::new(0x8100000, 0xf400000000, 0x8101000).is_err());
}

#[test]
fn runlist_query_without_release_is_not_success() {
    let l = layout();
    let queue = polaris_linux::runlist::QueueMap {
        doorbell_index: 4,
        mqd_gtt: polaris_linux::gart::GART_START + 2 * 4096,
        wptr_va: 0x1_0000_4004,
    };
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: false,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let host = TestHost::default();
    f.iova_backing = Some(host.clone());
    // QUERY_STATUS sí llega: el único fence suprimido es RELEASE_MEM.
    let gart =
        polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, l.mc_base, host.bus_addr()).unwrap();
    f.regs.insert(m::MC_VM_FB_LOCATION, 0xf5ff_f400);
    polaris_linux::gart::enable(&mut f, &gart).unwrap();
    polaris_linux::gart::map_host_page(&mut f, &gart, 1, host.bus_addr()).unwrap();
    // Sin RELEASE_MEM no se acepta QUERY_STATUS por sí solo.
    f.vram.insert(l.kiq_wb + 12, 0);
    let result = compute::kiq_map_queue(
        &mut f,
        Some(&mut bell),
        &l,
        0x5fe,
        polaris_linux::runlist::MapRequest {
            process: polaris_linux::runlist::ProcessMap {
                queue,
                pd_pfn: 1,
                pasid: 1,
            },
            preceding: None,
            sh: [0; 4],
            vmid_mask: 1 << 8,
            queue_mask: 1,
            emit_set_resources: true,
        },
        gtt_ib(&host),
        &mut |_| {},
    );
    match result {
        Err(Error::Timeout {
            fence, rptr, seen, ..
        }) => {
            assert_eq!(fence, compute::RUNLIST_DONE, "faltó QUERY_STATUS");
            assert_eq!(rptr, 40);
            assert_eq!(seen.resources_done, compute::RESOURCES_DONE);
            assert_eq!(seen.resources_release, compute::RESOURCES_RELEASE_SEQ);
            assert_eq!(seen.release_mem, 0, "RELEASE_MEM final debía faltar");
        }
        other => panic!("QUERY_STATUS sin RELEASE_MEM debe ser timeout: {other:?}"),
    }
    assert!(f.runlist_ib_via_gart().is_ok());
}

#[test]
fn mc_runlist_ib_is_rejected_before_any_kiq_write() {
    let l = layout();
    let queue = polaris_linux::runlist::QueueMap {
        doorbell_index: 4,
        mqd_gtt: polaris_linux::gart::GART_START + 2 * 4096,
        wptr_va: 0x1_0000_4004,
    };
    let mut f = Fake::default();
    let mut bell = Bell(f.bells.clone());
    let host = TestHost::default();
    let bad_ib = GttBuffer {
        gpu_addr: l.mc(l.kcq_mqd),
        mem: &host,
        offset: 0,
    };
    let result = compute::kiq_map_queue(
        &mut f,
        Some(&mut bell),
        &l,
        0x5fe,
        polaris_linux::runlist::MapRequest {
            process: polaris_linux::runlist::ProcessMap {
                queue,
                pd_pfn: 1,
                pasid: 1,
            },
            preceding: None,
            sh: [0; 4],
            vmid_mask: 1 << 8,
            queue_mask: 1,
            emit_set_resources: true,
        },
        bad_ib,
        &mut |_| {},
    );
    assert_eq!(result, Err(Error::Layout));
    assert!(f.writes.is_empty());
    assert!(f.bells.lock().unwrap().is_empty());
}

#[test]
fn mec_runlist_maps_and_unmaps_through_the_existing_kiq() {
    let l = layout();
    let queue = polaris_linux::runlist::QueueMap {
        doorbell_index: 4,
        mqd_gtt: polaris_linux::gart::GART_START + 2 * 4096,
        wptr_va: 0x1_0000_4004,
    };
    let pd = (0xf4_1240_0000_u64 >> 12) as u32;
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: true,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let host = TestHost::default();
    let gart =
        polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, l.mc_base, host.bus_addr()).unwrap();
    f.regs.insert(m::MC_VM_FB_LOCATION, 0xf5ff_f400);
    polaris_linux::gart::enable(&mut f, &gart).unwrap();
    polaris_linux::gart::map_host_page(&mut f, &gart, 1, host.bus_addr()).unwrap();
    f.iova_backing = Some(host.clone());
    let report = compute::kiq_map_queue(
        &mut f,
        Some(&mut bell),
        &l,
        0x5fe,
        polaris_linux::runlist::MapRequest {
            process: polaris_linux::runlist::ProcessMap {
                queue,
                pd_pfn: pd,
                pasid: 1,
            },
            preceding: None,
            sh: [1, 2, 3, 4],
            vmid_mask: 1 << 8,
            queue_mask: 1,
            emit_set_resources: true,
        },
        gtt_ib(&host),
        &mut |_| {},
    )
    .unwrap();
    assert_eq!(report.fence, compute::RUNLIST_DONE);
    assert_eq!(f.vram[&l.kiq_ring], polaris_pm4::gfx::packet3(0xa0, 6));
    assert_eq!(
        f.vram[&(l.kiq_ring + 8 * 4)],
        polaris_pm4::gfx::packet3(0xa4, 5),
        "frontera QUERY_STATUS después de SET_RESOURCES"
    );
    assert_eq!(
        f.vram[&(l.kiq_ring + 15 * 4)],
        polaris_pm4::gfx::packet3(0x49, 5),
        "frontera RELEASE_MEM antes de RUN_LIST"
    );
    assert_eq!(
        f.vram[&(l.kiq_ring + 22 * 4)],
        polaris_pm4::gfx::packet3(0xa5, 2)
    );
    assert_eq!(
        f.vram[&(l.kiq_ring + 26 * 4)],
        polaris_pm4::gfx::packet3(0xa4, 5)
    );
    assert_eq!(
        f.vram[&(l.kiq_ring + 33 * 4)],
        polaris_pm4::gfx::packet3(0x49, 5)
    );
    assert_eq!(*f.bells.lock().unwrap(), vec![(0, 64)]);
    let seen = compute::seen(&mut f, &l);
    assert_eq!(seen.resources_done, compute::RESOURCES_DONE);
    assert_eq!(seen.resources_release, compute::RESOURCES_RELEASE_SEQ);
    let ib_gtt = polaris_linux::gart::GART_START + 4096;
    assert_eq!(f.vram[&(l.kiq_ring + 23 * 4)], ib_gtt as u32);
    assert_eq!(f.vram[&(l.kiq_ring + 24 * 4)], (ib_gtt >> 32) as u32);
    assert_eq!(host.read32(0), polaris_pm4::gfx::packet3(0xa1, 14));
    assert_eq!(host.read32(16 * 4), polaris_pm4::gfx::packet3(0xa2, 5));
    assert_eq!(host.read32(2 * 4), pd);
    assert_eq!(host.read32(18 * 4), 16);
    assert_eq!(host.read32(19 * 4), queue.mqd_gtt as u32);
    assert_eq!(host.read32(20 * 4), (queue.mqd_gtt >> 32) as u32);
    assert_eq!(host.read32(21 * 4), 0x4004);
    assert_eq!(host.read32(22 * 4), 1);
    assert!(
        !f.vram.contains_key(&l.kcq_mqd),
        "el IB MES no debe quedar en la antigua página MC"
    );

    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: true,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let report = compute::kiq_unmap_queue(&mut f, Some(&mut bell), &l, 0x5fe, &mut |_| {}).unwrap();
    assert_eq!(report.fence, compute::RUNLIST_DONE);
    assert_eq!(f.vram[&l.kiq_ring], polaris_pm4::gfx::packet3(0xa3, 4));
    assert_eq!(
        f.vram[&(l.kiq_ring + 6 * 4)],
        polaris_pm4::gfx::packet3(0xa4, 5)
    );
}

#[test]
fn second_map_rebuilds_full_runlist_without_set_resources() {
    // KFD (map_queues_cpsch + pm_create_runlist_ib): el segundo map envía el
    // IB completo con TODOS los procesos mapeados (46 dwords) y un solo
    // RUN_LIST (process_cnt=2); NO reemite SET_RESOURCES y cada proceso se
    // identifica por su PASID (dos PASID iguales chocan en la runlist).
    let l = layout();
    let q0 = polaris_linux::runlist::QueueMap {
        doorbell_index: 4,
        mqd_gtt: polaris_linux::gart::GART_START + 2 * 4096,
        wptr_va: 0x1_0000_4004,
    };
    let q1 = polaris_linux::runlist::QueueMap {
        doorbell_index: 5,
        mqd_gtt: polaris_linux::gart::GART_START + 6 * 4096,
        wptr_va: 0x1_0000_4004,
    };
    let pd = (0xf4_1240_0000_u64 >> 12) as u32;
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: true,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let host = TestHost::default();
    let gart =
        polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, l.mc_base, host.bus_addr()).unwrap();
    f.regs.insert(m::MC_VM_FB_LOCATION, 0xf5ff_f400);
    polaris_linux::gart::enable(&mut f, &gart).unwrap();
    polaris_linux::gart::map_host_page(&mut f, &gart, 1, host.bus_addr()).unwrap();
    f.iova_backing = Some(host.clone());
    let request = polaris_linux::runlist::MapRequest {
        process: polaris_linux::runlist::ProcessMap {
            queue: q1,
            pd_pfn: pd,
            pasid: 2,
        },
        preceding: Some(polaris_linux::runlist::ProcessMap {
            queue: q0,
            pd_pfn: pd,
            pasid: 1,
        }),
        sh: [0; 4],
        vmid_mask: 0,
        queue_mask: 0,
        emit_set_resources: false,
    };
    let report = compute::kiq_map_queue(
        &mut f,
        Some(&mut bell),
        &l,
        0x5fe,
        request,
        gtt_ib(&host),
        &mut |_| {},
    )
    .unwrap();
    assert_eq!(report.fence, compute::RUNLIST_DONE);
    // El anillo empieza directo con RUN_LIST: no hay SET_RESOURCES en el
    // segundo map (KFD solo lo envía en init con la máscara completa).
    assert_eq!(
        f.vram[&l.kiq_ring],
        polaris_pm4::gfx::packet3(0xa5, 2),
        "el mapa de reconstrucción no reemite SET_RESOURCES"
    );
    assert_eq!(
        f.vram[&(l.kiq_ring + 4 * 4)],
        polaris_pm4::gfx::packet3(0xa4, 5)
    );
    // RUN_LIST: ib_size=46, valid=1, process_cnt=2.
    assert_eq!(f.vram[&(l.kiq_ring + 3 * 4)], 46 | (1 << 23) | (2 << 24));
    // IB completo por GART: proceso A (pasid 1, cola 4) y luego B
    // (pasid 2, cola 5).
    assert_eq!(host.read32(0), polaris_pm4::gfx::packet3(0xa1, 14));
    assert_eq!(host.read32(4), 0x1400_0001, "proceso A: pasid 1");
    assert_eq!(host.read32(2 * 4), pd);
    assert_eq!(host.read32(16 * 4), polaris_pm4::gfx::packet3(0xa2, 5));
    assert_eq!(host.read32(18 * 4), 16, "doorbell 4 en dwords");
    assert_eq!(host.read32(19 * 4), q0.mqd_gtt as u32);
    assert_eq!(host.read32(23 * 4), polaris_pm4::gfx::packet3(0xa1, 14));
    assert_eq!(
        host.read32(24 * 4),
        0x1400_0002,
        "proceso B: pasid 2, distinto"
    );
    assert_eq!(host.read32(39 * 4), polaris_pm4::gfx::packet3(0xa2, 5));
    assert_eq!(host.read32(41 * 4), 20, "doorbell 5 en dwords");
    assert_eq!(host.read32(42 * 4), q1.mqd_gtt as u32);
    assert!(
        f.runlist_ib_via_gart().is_ok(),
        "el fake validó el IB completo de 46 dwords por GART"
    );
    assert_eq!(
        *f.bells.lock().unwrap(),
        vec![(0, 64)],
        "un solo doorbell por mapa, anillo NOP hasta WPTR=64"
    );
}

#[test]
fn w_single_runlist_maps_both_processes_after_set_resources() {
    // W como pm_send_runlist de KFD: UNA submission con SET_RESOURCES (unión
    // de VMIDs, slots HWS sin la KIQ) y un RUN_LIST con process_cnt=2 sobre
    // un IB de 46 dwords. Nunca un segundo RUN_LIST con la runlist activa.
    let l = layout();
    let q0 = polaris_linux::runlist::QueueMap {
        doorbell_index: 4,
        mqd_gtt: polaris_linux::gart::GART_START + 2 * 4096,
        wptr_va: 0x1_0000_4004,
    };
    let q1 = polaris_linux::runlist::QueueMap {
        doorbell_index: 5,
        mqd_gtt: polaris_linux::gart::GART_START + 4 * 4096,
        wptr_va: 0x1_0000_4004,
    };
    let pd = (0xf4_1240_0000_u64 >> 12) as u32;
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: true,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let host = TestHost::default();
    let gart =
        polaris_linux::gart::GartLayout::new(GART_TABLE_VRAM, l.mc_base, host.bus_addr()).unwrap();
    f.regs.insert(m::MC_VM_FB_LOCATION, 0xf5ff_f400);
    polaris_linux::gart::enable(&mut f, &gart).unwrap();
    polaris_linux::gart::map_host_page(&mut f, &gart, 1, host.bus_addr()).unwrap();
    f.iova_backing = Some(host.clone());
    let request = polaris_linux::runlist::MapRequest {
        process: polaris_linux::runlist::ProcessMap {
            queue: q1,
            pd_pfn: pd + 0x47,
            pasid: 2,
        },
        preceding: Some(polaris_linux::runlist::ProcessMap {
            queue: q0,
            pd_pfn: pd,
            pasid: 1,
        }),
        sh: [0; 4],
        vmid_mask: (1 << 8) | (1 << 9),
        queue_mask: polaris_linux::runlist::HWS_QUEUE_MASK,
        emit_set_resources: true,
    };
    let report = compute::kiq_map_queue(
        &mut f,
        Some(&mut bell),
        &l,
        0x5fe,
        request,
        gtt_ib(&host),
        &mut |_| {},
    )
    .unwrap();
    assert_eq!(report.fence, compute::RUNLIST_DONE);
    let ring = |i: u64| f.vram[&(l.kiq_ring + i * 4)];
    assert_eq!(ring(0), polaris_pm4::gfx::packet3(0xa0, 6), "SET_RESOURCES");
    assert_eq!(ring(1), 0x2001_0300, "vmid_mask VMID8|VMID9");
    assert_eq!(ring(2), 0xff, "queue_mask sin el slot de la KIQ (bit 8)");
    assert_eq!(ring(22), polaris_pm4::gfx::packet3(0xa5, 2), "un RUN_LIST");
    assert_eq!(
        ring(25),
        46 | (1 << 23) | (2 << 24),
        "ib_size 46, process_cnt 2"
    );
    let runlists = (0..64)
        .filter(|&i| {
            f.vram.get(&(l.kiq_ring + i * 4)).copied() == Some(polaris_pm4::gfx::packet3(0xa5, 2))
        })
        .count();
    assert_eq!(runlists, 1, "un solo RUN_LIST para las dos colas");
    assert_eq!(host.read32(4), 0x1400_0001);
    assert_eq!(host.read32(24 * 4), 0x1400_0002);
    assert_eq!(host.read32(25 * 4), pd + 0x47, "PD propio del proceso B");
    assert!(f.runlist_ib_via_gart().is_ok());
    assert_eq!(*f.bells.lock().unwrap(), vec![(0, 64)]);
}

#[test]
fn unmap_waits_for_user_slots_before_halting_the_mec() {
    // 044145: tras el UNMAP de U el teardown detenía MEC1 con la ranura q0
    // aún activa y W, puesta ahí, se trababa en RELEASE_MEM. El fence de
    // UNMAP no basta: hay que esperar ACTIVE=0 con el MEC corriendo.
    let l = layout();
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: true,
        slot0_active_reads: 5,
        models_slots: true,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let report = compute::kiq_unmap_queue(&mut f, Some(&mut bell), &l, 0x5fe, &mut |_| {}).unwrap();
    assert_eq!(report.slots_active, 0, "la ranura bajó antes del HALT");
    assert!(
        !f.halted_with_slot0_active,
        "MEC1 detenido con la ranura de usuario aún activa"
    );
}

#[test]
fn unmap_reports_a_slot_that_never_clears() {
    let l = layout();
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: true,
        slot0_active_reads: u32::MAX,
        models_slots: true,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let report = compute::kiq_unmap_queue(&mut f, Some(&mut bell), &l, 0x5fe, &mut |_| {}).unwrap();
    assert_eq!(
        report.slots_active, 0b1,
        "q0 queda marcada para que W la excluya"
    );
}

#[test]
fn unmap_rejects_hiq_mqd_preemption_doorbell_even_with_fences() {
    let l = layout();
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: true,
        preempt_doorbell: 4,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let result = compute::kiq_unmap_queue(&mut f, Some(&mut bell), &l, 0x5fe, &mut |_| {});
    assert_eq!(result, Err(Error::PreemptionFailed(4)));
    // La prueba lee el campo real del MQD, no un valor host inventado.
    assert_eq!(f.preempt_doorbell, 4);
}

#[test]
fn reset_queues_sends_kfd_reset_by_pasid_and_checks_preemption() {
    // reset_queues_cpsch: UNMAP_QUEUES action=reset_queues, filtro PASID,
    // luego QUERY_STATUS. Mismo criterio de éxito que el UNMAP.
    let l = layout();
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: true,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let target = compute::ResetTarget::Pasid(1);
    let report =
        compute::kiq_reset_queues(&mut f, Some(&mut bell), &l, 0x5fe, target, &mut |_| {}).unwrap();
    assert_eq!(report.fence, compute::RUNLIST_DONE);
    assert_eq!(f.vram[&l.kiq_ring], polaris_pm4::gfx::packet3(0xa3, 4));
    assert_eq!(f.vram[&(l.kiq_ring + 4)], 0x11, "reset_queues + por PASID");
    assert_eq!(f.vram[&(l.kiq_ring + 8)], 1, "PASID 1");
    assert_eq!(
        f.vram[&(l.kiq_ring + 6 * 4)],
        polaris_pm4::gfx::packet3(0xa4, 5)
    );
}

#[test]
fn reset_queues_abandoned_by_mec_is_an_error() {
    let l = layout();
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: true,
        preempt_doorbell: 4,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let target = compute::ResetTarget::Pasid(1);
    let result = compute::kiq_reset_queues(&mut f, Some(&mut bell), &l, 0x5fe, target, &mut |_| {});
    assert_eq!(result, Err(Error::PreemptionFailed(4)));
}

#[test]
fn reset_queues_rejects_invalid_pasid_before_any_write() {
    let l = layout();
    let mut f = Fake {
        execute: true,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    for target in [
        compute::ResetTarget::Pasid(0),
        compute::ResetTarget::Pasid(1 << 16),
        compute::ResetTarget::Doorbell(1 << 21),
    ] {
        let result =
            compute::kiq_reset_queues(&mut f, Some(&mut bell), &l, 0x5fe, target, &mut |_| {});
        assert_eq!(result, Err(Error::Layout));
    }
    assert!(f.writes.is_empty());
    assert!(f.bells.lock().unwrap().is_empty());
}

#[test]
fn preemption_check_reads_vi_mqd_queue_doorbell_id0() {
    // vi_structs.h: queue_doorbell_id0 es el dword 240 de vi_mqd. El valor
    // previo 0x1b8 era gds_cs_ctxsw_cnt2 y nunca podía ver un desalojo fallido.
    assert_eq!(compute::MQD_QUEUE_DOORBELL_ID0, 240 * 4);
}

#[test]
fn reset_queue_by_doorbell_matches_gfx_v8_0_kcq_disable() {
    let l = layout();
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: true,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
    let target = compute::ResetTarget::Doorbell(4);
    compute::kiq_reset_queues(&mut f, Some(&mut bell), &l, 0x5fe, target, &mut |_| {}).unwrap();
    assert_eq!(
        f.vram[&(l.kiq_ring + 4)],
        0x2000_0001,
        "reset_queues, num_queues=1"
    );
    assert_eq!(f.vram[&(l.kiq_ring + 8)], 4 << 2, "doorbell_offset0");
}
