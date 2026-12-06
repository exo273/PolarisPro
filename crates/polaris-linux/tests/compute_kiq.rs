// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
use compute::{kiq_probe, ComputeLayout, DoorbellBar, Error};
use polaris_atombios::atom::Card;
use polaris_linux::compute;
use polaris_regs::{bif_5_0::mm as b, gfx_8_0::mm as g, oss_3_0::mm as o};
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
}
impl Card for Fake {
    fn reg_read(&mut self, r: u32) -> u32 {
        if r == b::MM_DATA {
            if self.execute && !self.bells.lock().unwrap().is_empty() {
                if self.index == 0x8100000 + 3 * 4096 + 8 {
                    return if self.runlist_result {
                        compute::RUNLIST_DONE
                    } else {
                        0x4b49_5121
                    };
                }
                if self.runlist_result
                    && self.release_result
                    && self.index == 0x8100000 + 3 * 4096 + 12
                {
                    return compute::RELEASE_SEQ;
                }
            }
            if self.index == 0x8100000 + 4096 + 0x1b8 {
                return self.preempt_doorbell;
            }
            return *self.vram.get(&self.index).unwrap_or(&0);
        }
        if self.execute && r == g::CP_HQD_PQ_RPTR {
            return 16;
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
fn layout() -> ComputeLayout {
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
        mqd_mc: 0xf4_1244_2000,
        wptr_va: 0x1_0000_4004,
    };
    let mut f = Fake {
        execute: true,
        runlist_result: true,
        release_result: false,
        ..Fake::default()
    };
    let mut bell = Bell(f.bells.clone());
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
        &mut |_| {},
    );
    assert!(matches!(result, Err(Error::Timeout { .. })), "{result:?}");
}

#[test]
fn mec_runlist_maps_and_unmaps_through_the_existing_kiq() {
    let l = layout();
    let queue = polaris_linux::runlist::QueueMap {
        doorbell_index: 4,
        mqd_mc: 0xf4_1244_2000,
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
    assert_eq!(f.vram[&l.kcq_mqd], polaris_pm4::gfx::packet3(0xa1, 14));
    assert_eq!(
        f.vram[&(l.kcq_mqd + 16 * 4)],
        polaris_pm4::gfx::packet3(0xa2, 5)
    );
    assert_eq!(f.vram[&(l.kcq_mqd + 2 * 4)], pd);
    assert_eq!(f.vram[&(l.kcq_mqd + 18 * 4)], 16);
    assert_eq!(f.vram[&(l.kcq_mqd + 19 * 4)], 0x1244_2000);
    assert_eq!(f.vram[&(l.kcq_mqd + 21 * 4)], 0x4004);
    assert_eq!(f.vram[&(l.kcq_mqd + 22 * 4)], 1);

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
