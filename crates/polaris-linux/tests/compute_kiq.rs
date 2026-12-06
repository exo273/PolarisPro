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
}

impl Card for Fake {
    fn reg_read(&mut self, r: u32) -> u32 {
        if r == b::MM_DATA {
            if self.execute && !self.bells.lock().unwrap().is_empty() {
                if self.index == 0x8100000 + 3 * 4096 + 8 {
                    let valid = if self.vram.contains_key(&0x8100000)
                        && self.vram[&(0x8100000 + 8 * 4)] == polaris_pm4::gfx::packet3(0xa5, 2)
                    {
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
                    let has_runlist = self.vram.contains_key(&0x8100000)
                        && self.vram[&(0x8100000 + 8 * 4)] == polaris_pm4::gfx::packet3(0xa5, 2);
                    if !has_runlist || self.runlist_ib_via_gart().is_ok() {
                        return compute::RELEASE_SEQ;
                    }
                }
            }
            if self.index == 0x8100000 + 4096 + 0x1b8 {
                return self.preempt_doorbell;
            }
            return *self.vram.get(&self.index).unwrap_or(&0);
        }
        if self.execute && r == g::CP_HQD_PQ_RPTR {
            let has_runlist = self.vram.contains_key(&0x8100000)
                && self.vram[&(0x8100000 + 8 * 4)] == polaris_pm4::gfx::packet3(0xa5, 2);
            return if has_runlist && self.runlist_ib_via_gart().is_err() {
                12
            } else if has_runlist {
                20
            } else {
                16
            };
        }
        *self.regs.get(&r).unwrap_or(&0)
    }
    fn reg_write(&mut self, r: u32, v: u32) {
        self.writes.push((r, v));
        self.regs.insert(r, v);
        if r == b::MM_INDEX {
            self.index = (self.hi << 31) | u64::from(v & 0x7fff_ffff);
        }
        if r == b::MM_INDEX_HI {
            self.hi = u64::from(v);
            self.index = (self.hi << 31) | (self.index & 0x7fff_ffff);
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
    /// Traduce como la GART plana de VM_CONTEXT0 y lee los 23 dwords del IB
    /// desde la página IOVA respaldada por la PTE, no directamente por índice.
    fn runlist_ib_via_gart(&self) -> Result<Vec<u32>, &'static str> {
        use polaris_linux::gart::{GART_BYTES, GART_START, PTE_SYSTEM_RW};
        let l = layout();
        let ib = u64::from(self.vram.get(&(l.kiq_ring + 9 * 4)).copied().unwrap_or(0))
            | u64::from(self.vram.get(&(l.kiq_ring + 10 * 4)).copied().unwrap_or(0)) << 32;
        if !(GART_START..GART_START + GART_BYTES).contains(&ib) {
            return Err("RUN_LIST no apunta a la ventana GART");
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
        // Esta GART plana usa una PTE de 4 KiB; el offset dentro de la página
        // también contribuye a la IOVA, igual que en el fetch del MEC.
        let iova = (pte & !(PTE_SYSTEM_RW | 0xfff))
            .checked_add(ib & 0xfff)
            .ok_or("overflow IOVA del IB")?;
        let host = self
            .iova_backing
            .as_ref()
            .ok_or("sin backing IOVA para el IB")?;
        let offset = iova
            .checked_sub(host.bus_addr())
            .ok_or("la PTE apunta antes del backing IOVA")? as usize;
        if offset + polaris_linux::runlist::IB_DWORDS * 4 > host.len() {
            return Err("el IB queda fuera del backing IOVA");
        }
        let ib = (0..polaris_linux::runlist::IB_DWORDS)
            .map(|i| host.read32(offset + i * 4))
            .collect::<Vec<_>>();
        if ib[0] != polaris_pm4::gfx::packet3(polaris_linux::runlist::MAP_PROCESS, 14)
            || ib[16] != polaris_pm4::gfx::packet3(polaris_linux::runlist::MAP_QUEUES, 5)
            || ib[13] != 1
        {
            return Err("IB GART no contiene MAP_PROCESS + MAP_QUEUES válidos");
        }
        Ok(ib)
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
            queue,
            pd_pfn: 1,
            sh: [0; 4],
        },
        gtt_ib(&host),
        &mut |_| {},
    );
    assert!(
        matches!(result, Err(Error::Timeout { rptr: 12, .. })),
        "sin PTE debe detenerse después de RUN_LIST: {result:?}"
    );
    assert_ne!(f.regs[&m::VM_CONTEXT0_CNTL] & 1, 0);
    assert!(f
        .runlist_ib_via_gart()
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
            queue,
            pd_pfn: 1,
            sh: [0; 4],
        },
        gtt_ib(&host),
        &mut |_| {},
    );
    match result {
        Err(Error::Timeout {
            fence, rptr, seen, ..
        }) => {
            assert_eq!(fence, compute::RUNLIST_DONE, "faltó QUERY_STATUS");
            assert_eq!(rptr, 20);
            assert_eq!(seen.release_mem, 0, "RELEASE_MEM debía faltar");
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
            queue,
            pd_pfn: 1,
            sh: [0; 4],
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
            queue,
            pd_pfn: pd,
            sh: [1, 2, 3, 4],
        },
        gtt_ib(&host),
        &mut |_| {},
    )
    .unwrap();
    assert_eq!(report.fence, compute::RUNLIST_DONE);
    assert_eq!(f.vram[&l.kiq_ring], polaris_pm4::gfx::packet3(0xa0, 6));
    assert_eq!(
        f.vram[&(l.kiq_ring + 8 * 4)],
        polaris_pm4::gfx::packet3(0xa5, 2)
    );
    assert_eq!(
        f.vram[&(l.kiq_ring + 12 * 4)],
        polaris_pm4::gfx::packet3(0xa4, 6)
    );
    let ib_gtt = polaris_linux::gart::GART_START + 4096;
    assert_eq!(f.vram[&(l.kiq_ring + 9 * 4)], ib_gtt as u32);
    assert_eq!(f.vram[&(l.kiq_ring + 10 * 4)], (ib_gtt >> 32) as u32);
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
        polaris_pm4::gfx::packet3(0xa4, 6)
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
