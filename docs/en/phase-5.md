# Phase 5: per-process memory and sparse mappings

**Status:** **closed** on 2026-12-07 (see [closure](#closure)). **P, Q, R, S and T have passed on one RX 580:** a VMID1 host-page write (`20261206-011555`), bidirectional 64 KiB userspace/VRAM copies and sparse remapping (`20261206-023337`), VMID1/VMID2 address/data isolation (`20261206-032538`), and all fifteen VMID 1–15 contexts with 225 cross-checks (`20261206-155623`). S checked 131,072 dwords, four fence pairs, the 16 PTEs of the VMID2 buffer and zero VM faults. **U (user KCQ) passed on hardware** (`20261206-212516`): the KIQ Map runlist COMPLETED, the KCQ EXECUTED `WRITE_DATA` (PROOF 0x4b435101) and the fence (`RELEASE_MEM`+`EOP_FLUSH`) arrived (RELEASE 0x4b435102), `fault=0`. The earlier fence stall was a VMID8, READ, at `VA_EOP` (the EOP buffer), client TC4/L2 (`20261206-205227`): the EOP PTE was RW without execute while the CP fetches it through instruction fetch; fixed in PR #62 (EOP/WB PTEs with execute, like amdgpu). **V (VMID2 TLB) and W (two concurrent KCQs, VMID8 + VMID9) also passed on hardware**; the full P/Q/R/S/V/T/U/W batch was green in `20261207-051234` (see [Stage W](#stage-w-two-concurrent-kcqs-validated-on-hardware)). **X (VM faults and non-resident-page recovery) passed on hardware** with the full P/Q/R/S/V/T/U/W/X batch in `20261207-160502` (see [Stage X](#stage-x-vm-faults-and-non-resident-pages-validated-on-hardware)). The `IOUserClient` loaded on macOS and passed its full test (18/18) with a software backend (see [IOUserClient](#iouserclient-validated-on-macos)).

## Stage P: a host page from an SDMA indirect buffer

The portable `polaris-pro-core::vm` crate (`no_std`) generates a 256 KiB directory and 8 KiB tables for the 128 GiB address space reported by this RX 580 in `dmesg` (`vm size is 128 GB, 2 levels, block size is 10-bit`). Each table covers 4 MiB of virtual addresses. Directory and PTE physical addresses are 40 bits wide. The code checks alignment, range, overlap and capacity before changing output buffers. Tests cover isolation between two VMIDs, permissions, mapping/unmapping and 64 KiB windows.

In Linux VFIO, `--vmid1` runs stage P after K in the same `polaris-post --real` process to avoid a VFIO reset. It reserves the directory, a page table, a dummy page and an IB in VRAM, outside the areas used by earlier stages. It programs `VM_CONTEXT1_CNTL` with depth 1 and a 10-bit block size, installs the VMID1 directory base, leaves the identity aperture with no effective range and invalidates its TLB, following `gmc_v8_0_gart_enable`. The SDMA0 ring (VMID0) submits `INDIRECT` with VMID1. The IB executes `WRITE_LINEAR` to virtual address `0x1_0000_0000`, which the PTE translates to a userspace page pinned by VFIO at IOVA `0x4010_0000`. The ring fence goes through GART/VMID0 to another word in the same host page, so polling after a VMID1 failure does not require reading VRAM.

The probe requires signature `0xDEADBEEF`, an unchanged guard, fence `0x51`, a drained ring and no VM1 fault state. Both success and failure stop SDMA, disable VM1 and invalidate its TLB. On failure, the page is retained until VFIO closes so that an outstanding DMA mapping cannot be unmapped while the summary is being saved; safe recovery on that path has not been demonstrated in hardware. The result is `gfx-P: OK|FALLA|SALTADO` in `gfx-resumen.txt`; `EMPEZADA` is synchronized before accessing the GPU.

**Hardware result (CachyOS VFIO, `20261206-011555`):** `gfx-P: OK`. The host saw signature `0xdeadbeef`, guard `0xcafedead`, pre-fence `0x50` and post-fence `0x51`; RPTR=WPTR=`0x80`, VMID1 fault status, address and client all zero. `post-real: OK`, `fin: reinicio` and `revisar-linux.sh` reported zero differences. Evidence is on the Ventoy USB in `resultados/20261206-011555/post-real/0000-02-00.0/gfx.txt`, `gfx-resumen.txt`, `post-real-pasos.txt` and `resumen.txt`.

**Warning:** `AMDGPU_PTE_PRT` (bit 51) is reserved on GMC8/VI according to `gmc_v8_0.c`. Do not claim that a non-resident page returns zero. For now, sparse mapping means an invalid PTE: live mapping/unmapping requires TLB invalidation and a defined response to non-resident accesses, tested on hardware.

## Stages Q/R: real buffers and sparse remapping (validated on hardware)

`--fase5` runs P as a control, then Q/R with Bus Master enabled throughout.

- **Q:** allocates two 64 KiB buffers with `BufferPool`. A VMID1 SDMA IB copies 64 KiB from pinned userspace to the first VRAM allocation and back to another userspace window. It compares all 16,384 dwords in both directions and the unchanged source, not just a fence.
- **R:** clears the first window's 16 PTEs, flushes HDP and writes the VMID1 bit to `VM_INVALIDATE_REQUEST`, following `gmc_v8_0_flush_gpu_tlb`. It maps the same VA to the second allocation, invalidates again and reads its distinct pattern through SDMA. The first buffer and a VRAM guard must remain intact, with no VM fault.

The simulated GPU executes every IB packet and retains translations until invalidation. A negative control proves that R fails when invalidation is ignored. Q/R do not deliberately access an invalid PTE; stage X does.

**Hardware result (CachyOS VFIO, `20261206-023337`):** `gfx-P: OK`, `gfx-Q: OK` and `gfx-R: OK`. Q checked 32,768 dwords across output and source; R checked another 16,384 dwords from the new backing, for 49,152 total. Fences arrived as `0x51/0x50` for Q and `0x62/0x61` for R. Remapping moved from `0xf411200000` to `0xf411210000`, with the old buffer and guard intact and `fault=0`. `post-real: OK`, `fin: reinicio` and `revisar-linux.sh` reported zero differences. Evidence is on the Ventoy USB in `resultados/20261206-023337/post-real/0000-02-00.0/gfx.txt`, `gfx-resumen.txt`, `post-real-pasos.txt` and `resumen.txt`.

From CachyOS live, run `sudo bash polaris-linux.sh --fase5`. The result must contain `gfx-P: OK`, `gfx-Q: OK` and `gfx-R: OK`; `scripts/revisar-linux.sh` requires all three. Do not combine `--fase5` with stress loads or shaders.

## Stage S: VMID1/VMID2 isolation (validated on hardware)

`--aislamiento` also enables `--fase5`, runs P/Q/R as controls, and then runs S with Bus Master enabled. VMID1 and VMID2 receive separate page directories, page tables and userspace memory, but use the same VAs for their IBs and 64 KiB buffers. S checks:

1. A complete bidirectional copy for VMID1 and then VMID2. Each VA must resolve to distinct VRAM backing and return exactly its own pattern.
2. Remapping only VMID1 to a third buffer, with selective TLB invalidation. VMID1 must read the new pattern while VMID2 retains its own.
3. Unchanged 16 PTEs for the VMID2 buffer, intact old buffer and guard, four correct fence pairs, 131,072 dword comparisons, and `VM_CONTEXT1_PROTECTION_FAULT_STATUS = 0`.

The old VMID2 output is cleared before rereading it: an IB consumed with fences but without a copy cannot pass using stale data. `RPTR/WPTR` are not read until the host fence arrives; after a timeout the probe returns to write-only cleanup. Each IB uses one 4 KiB PTE and the guard is a fourth pool allocation, with overlap checks before touching hardware.

`polaris-linux/src/isolation.rs` executes the existing SDMA IBs rather than adding a special copy path for the fixture. Four tests cover the complete flow and negative controls: a TLB that loses VMID, an omitted final copy with fences, scratch overlapping the guard, and the PTE after the IB. A separate `buffers` test requires a missing fence to cause no SDMA status reads. The invalidation mask selects VMID1; **S does not prove that the VMID2 TLB remains intact**, because rereading after an invalidation would produce the same result. The hardware run validates address and data isolation, not that internal TLB property or the failure path.

**Hardware result (CachyOS VFIO, `20261206-032538`):** `gfx-P/Q/R/S: OK` and `post-real: OK`. VMID1 used `0xf411200000`, VMID2 `0xf411210000`, and VMID1's new backing `0xf411220000`. All four fence pairs arrived: `0x51/0x50`, `0x62/0x61`, `0x73/0x72` and `0x74/0x73`. The run checked 131,072 dwords, the 16 PTEs of the VMID2 buffer, original buffers and guard, with `fault=0`. It reached `fin: reinicio`, and `revisar-linux.sh` reported zero differences. Evidence is on the Ventoy USB in `resultados/20261206-032538/post-real/0000-02-00.0/gfx.txt`, `gfx-resumen.txt`, `post-real-pasos.txt` and `resumen.txt`.

To repeat it from CachyOS live, run `sudo bash polaris-linux.sh --aislamiento`. The result must contain `gfx-P/Q/R/S: OK`; `scripts/revisar-linux.sh` requires S in addition to all controls. Hardware reports `gfx-S: OK|FALLA|SALTADO`, with `EMPEZADA` synchronized before accessing the GPU. Do not combine this option with stress loads or shaders.

## Portable buffer allocator

`polaris-pro-core::buffer::BufferPool` does not use `alloc`: it reserves VRAM ranges in 64 KiB blocks with first-fit allocation, generation-checked handles and an in-flight operation counter. A retained range cannot be recycled. Tests cover free holes, fragmentation, exhaustion, overflow and map/unmap/remap of a 64 KiB virtual window using `vm` PTEs. The `no_std` core does not touch MMIO; `polaris-linux` applies those tables and performs the copies, now validated by Q/R. General residency and the result of accessing invalid pages remain unimplemented.

## Stage T: VMID 1–15 sweep (validated on hardware)

`vmid_sweep.rs` reuses the P SDMA probe for all fifteen GMC8 contexts. Each VMID receives its own PD/PT/scratch and IB, plus a distinct host page. `INDIRECT` now carries the VM's ID instead of the original hardcoded VMID1. After every iteration all fifteen host pages are checked: earlier ones retain their signature and pending ones their guard. This gives 225 cross-checks, with GART and the context disabled on both success and failure. The fake covers full execution, duplicate host pages and a stalled engine.

**Hardware result (CachyOS VFIO, `20261206-155623`):** `gfx-T: OK`, with `contexts: 15`, `checked: 225` and `fault: 0`. J and P/Q/R/S also passed in that run. This tests page isolation and translation across all 15 register banks; it does not run fifteen simultaneous processes or stress TLB switching. Evidence is in `resultados/20261206-155623/post-real/0000-02-00.0/gfx.txt` and `gfx-resumen.txt`.

## Stage U: userspace KCQ (validated on hardware)

`kcq.rs` prepares a userspace KCQ with **VMID8**, because GMC8 reserves VMIDs 1–7 for graphics and 8–15 for KFD/HWS. J's KIQ is a mandatory prerequisite. The MQD follows `init_mqd`/`__update_mqd` in `kfd_mqd_manager_vi.c`; ring, EOP and write-back are VM virtual addresses, and the ring, EOP and WB PTEs are `READABLE|WRITEABLE|EXECUTABLE` (the CP fetches the PM4 and the end-of-pipe state through instruction fetch; amdgpu/KFD map them in the same BO with execute), while the data stays RW. Three consecutive host pages are reserved for the VMID8 output, MES IB and HWS MQD. The IB is published at GART `0xff00001000` and the MQD at `0xff00002000`, using PTE1/PTE2 and a VMID0 invalidation. `CP_MQD_CONTROL.VMID=0`, and `CP_MQD_BASE_ADDR` uses the same GART address passed to `MAP_QUEUES`. Only the direct-HQD laboratory control retains an MC/VRAM MQD. `DOORBELL_OFFSET=4` is a dword index and the corresponding BAR2 access is at byte 16.

Activation does not rewrite the HQD directly. In CPSCH the PASID travels in `MAP_PROCESS`; the host does not copy the `nocpsch` `allocate_vmid` path to program ATC/IH. Once PD/PT, ring, MQD, EOP/WB and VMID8 are ready, an SDMA copy reads all 23 IB dwords through their GART address and compares them with the host backing. A missing PTE, different data or an omitted copy prevents the KIQ doorbell.

`runlist.rs` then submits `SET_RESOURCES` (HIQ, VMID8-only mask, one queue and GWS `~0`), a `QUERY_STATUS + RELEASE_MEM` boundary, `RUN_LIST` and the final fences. The boundary distinguishes a resource stall from a runlist stall; MAP publishes WPTR=64, while J and UNMAP keep 32. The IB contains `MAP_PROCESS + MAP_QUEUES`, and `RUN_LIST` receives its GART address, not `FB_MC_BASE + offset`. A field-for-field audit against `kfd_packet_manager_vi.c` + `kfd_pm4_headers_vi.h` (Linux v6.12) caught and fixed two layout bugs the earlier Clang cross-check missed: `MAP_PROCESS.num_queues` lives in `bitfields10` bits 22–31 (the code emitted the whole dword `1`, i.e. `num_gws=1, num_queues=0`, so the MEC saw a process with no queues and `MAP_QUEUES` had no slot), and `QUERY_STATUS` is a 7-dword packet so `count = 7-2 = 5`, not 6 (`count=6` made the CP read 8 dwords and misalign the rest of the ring). Locked values: `SET_RESOURCES=0x20010100`, `MAP_PROCESS=0x14000001` with `bitfields10=0x00400000`, `QUERY_STATUS=0x80000000` count 5, `RUN_LIST.ordinal4=0x01800017` (`valid=bit 23`). `SET_RESOURCES` stays outside the IB and there is no extra `INDIRECT_BUFFER` foreign to KFD's sequence.

SH_MEM follows `update_qpd_vi` for the CPSCH QPD: `SH_MEM_BASES=0x60006000`, `SH_MEM_CONFIG=0x378` (GPUVM64, MTYPE UC, no PRIVATE_ATC), `SH_MEM_APE1_BASE=1`, `SH_MEM_APE1_LIMIT=0`; it does not use the `0x5e` from `gfx_v8_0_init_compute_vmid`. Both values are fixed bit-exact against the amdgpu source — the `kfd_device_queue_manager_vi.c` QPD formula, the `gfx_8_0_sh_mask.h` field layout (ADDRESS_MODE@0, PRIVATE_ATC@2, ALIGNMENT_MODE@3, DEFAULT_MTYPE@5, APE1_MTYPE@8) and the `gfx_8_0_enum.h` MTYPE values (NC=1, CC=2, UC=3) — and locked by the `sh_mem_config` regression test. The initial HWS MQD WPTR remains zero and is published only after the mapping completes. After successful user execution, `UNMAP_QUEUES + QUERY_STATUS` must complete before global cleanup and before releasing the host pages. Because HWS chooses the slot, the mapped path never writes `CP_HQD_DEQUEUE_REQUEST`, RPTR or WPTR to an assumed pipe/queue; only the direct control retains that teardown. If unmap fails, U fails and no direct HQD cleanup is attempted. `HIQ.MQD.queue_doorbell_id0` must also be zero, because MEC can abandon preemption and still complete the fence.

The user packet executes `WRITE_DATA` and `RELEASE_MEM` to the output page. U requires both values, intact guards, write-back RPTR at 32 and no VM fault. `HQD_ERROR=0` is required only for the direct control: HWS chooses the slot, so pipe0/q0 cannot be attributed to this KCQ. The HWS summary says `HQD_ERROR n/a (HWS)`, never an invented zero. If the fence is missing, the probe first persists host values and cleans up with writes from saved state without any GPU reads. It persists `kcq-timeout-plan.txt` without reading the GPU during cleanup. Only with `--diag-post-reset` may the launcher run `polaris-kcq-diag` after the VFIO close/reopen, under `timeout -k 2 20`. That capture is saved as `kcq-post-reset.txt` and explicitly labeled **possible post-reset state**, not the original timeout state or evidence of recovery. It does not affect the verdict and is disabled by default. An incomplete dequeue or unmap is a failure and retains the host mapping.

Tests cover the dword layout, QPD `0x378`, zero initial WPTR, the resource boundary and KIQ sequence. The fake derives the IB from `RUN_LIST`, resolves it through `VM_CONTEXT0` and checks its contents with an SDMA copy. A missing PTE or different data fails the readback before any doorbell; another control omits the copy while preserving the fence and must also fail. The HWS MQD is read through its GART PTE, and publishing an additional PTE requires a fresh invalidation. Coverage still includes “no runlist, no execution”, QUERY_STATUS without RELEASE_MEM, abandoned preemption, a null IB and MC-address rejection without writes. The reviewer requires J/P and accepts only `gfx-U: OK (KCQ VMID8 vía runlist MEC: ...)`; an OK from the old direct-HQD path does not certify this test. This is not an `IOUserClient` or a multi-queue API.

**Hardware result and correction status:** in `20261206-155623`, J and P/Q/R/S/T passed, but U ended at `RPTR=12`, immediately after `SET_RESOURCES + RUN_LIST`, without `QUERY_STATUS` or `RELEASE_MEM`. Auditing KFD's `kfd_device.c → amdgpu_amdkfd_alloc_gtt_mem → amdgpu_ttm_alloc_gart/amdgpu_bo_gpu_offset` chain showed that the IB and MQD had been passed as MC/VRAM addresses, a different domain from KFD's GART address. In `20261206-180827` the new binary published `IB 0xff00001000` and `MQD 0xff00002000`, but produced the same timeout: **GART alone was not sufficient**. The current implementation corrects QPD `SH_MEM_CONFIG=0x378`, keeps the initial WPTR at zero, uses GWS `~0`, rereads the IB through SDMA/GART and adds the resource boundary, with red-to-green controls. In `20261206-192851` (binary `41cd003`) U still timed out, but the stall moved to `RPTR=16` (past `SET_RESOURCES` + the resource-boundary `QUERY_STATUS`, at the `RELEASE_MEM`) with the SDMA/GART readback passing and no fence completed — consistent with the CP misparsing the ring, not with the register values. The field-for-field audit above then fixed `MAP_PROCESS.num_queues` (bits 22–31) and the `QUERY_STATUS` count (5). **Those discrepancies are fixed on hardware:** in `20261206-195547` (binary `0282d7f`, post-PR #60) the KIQ Map runlist COMPLETED (`Probe rptr=64`, fence `RUNLIST_DONE`=0x524C494E) and the user KCQ EXECUTED its first packet (`WRITE_DATA` wrote `PROOF`=0x4b435101 to the host), but the KCQ's fence (`RELEASE_MEM`+`EOP_FLUSH`, which writes `RELEASE` to VA_OUT+8) did not complete (`release=0x0`). The fence encoding matches amdgpu `gfx_v8_0_emit_fence`, so the stall is a runtime issue, not an encoding bug. In `20261206-202511` the post-reset diagnostic (`--diag-post-reset`) reported `VM_CONTEXT1_PROTECTION_FAULT_STATUS=0x0` and CP/MEC at zero, but **the VFIO reset clears that state, so the zero is ambiguous** (either no fault, or the reset wiped it). A **pre-reset** GMC fault capture at the timeout (the 3 latched `STATUS/ADDR/MCCLIENT` regs, via SRBM, behind `--diag-post-reset`) was therefore added: it is the only register that distinguishes a KCQ fault (VMID8, with the VMID in the status field) from an EOP_FLUSH stall. **The pre-reset capture was confirmed on HW** (`20261206-205227`): `status=0x10048020 addr=0x100003 mcclient=0x54433400` = **VMID8, READ, PFN 0x100003 (which is `VA_EOP`), client TC4/L2, PROTECTIONS=0x20** — the CP fetches the EOP buffer through instruction fetch and the EOP PTE, which was RW without execute, faulted on protection. **Fix (PR #62):** the EOP and WB PTEs are now `READABLE|WRITEABLE|EXECUTABLE`, like the ring PTE (which already worked) and like amdgpu/KFD. Confirmed in `20261206-212516` and again in `20261207-051234`: the fence arrives and `fault=0`.

## Stage W: two concurrent KCQs (validated on hardware)

W registers two user queues at once, VMID8 and VMID9, each with its own PD/PT, ring, EOP, write-back, host output page and doorbell (4 and 5). Both go into **one runlist**, like KFD's `pm_send_runlist`: `SET_RESOURCES` (VMID8|VMID9, `queue_mask` without the KIQ slot) and one `RUN_LIST` with `process_cnt=2` over a 46-dword IB (`MAP_PROCESS` PASID 1 + queue 8, `MAP_PROCESS` PASID 2 + queue 9). A pass requires all four values (`WRITE_DATA` and `RELEASE_MEM` of each queue) and `fault=0`.

Hardware path:

| Run | Change | Result |
|---|---|---|
| `20261206-235909`, `20261207-003720` | two maps; quantum off | queue 8 writes without its fence, queue 9 nothing |
| `20261207-032859` | two `RUN_LIST`s | the KIQ hangs on the second: KFD never sends `RUN_LIST` while a runlist is active |
| `20261207-040413` | single runlist (PR #71) | map passes; W unchanged |
| `20261207-044145` | `--diag-w` capture (PR #72) | fault 0; queue 8 in MEC1/pipe0/q0, the slot U had just used, stuck before `RELEASE_MEM`; queue 9 loaded but starved |
| `20261207-045404` | W alone (`--kcq2`) | **OK**: concurrency works |
| `20261207-051234` | PR #73 | **OK with U first**: busy slots `0x1`, `queue_mask 0xfe` |

**Cause:** after U's `UNMAP_QUEUES`, the KIQ teardown stopped MEC1 (`MEC_ME1_HALT`) as soon as the fence arrived, before the MEC cleared the slot's `CP_HQD_ACTIVE`. With the MEC stopped the bit stayed at 1 (the "latched ACTIVE" of runs 221655–233231) and the next queue HWS placed there stalled. amdgpu never stops the MEC between operations. **Fix (PR #73):** after the `UNMAP` fence, wait up to 10 ms with the MEC running for the HWS slots to go inactive and report the ones that do not; before W's map, read busy slots and drop them from `queue_mask` (like KFD's `cp_queue_bitmap`). In `20261207-051234` U's slot stayed busy (`slots_active 1`) and the exclusion is what made W pass. Why the slot does not clear within 10 ms is still open; it no longer matters because HWS no longer receives it.

## Stage X: VM faults and non-resident pages (validated on hardware)

GFX8 has no retry faults: it cannot pause an access and retry it. With the `*_PROTECTION_FAULT_ENABLE_DEFAULT` bits that `gmc_v8_0_gart_enable` sets (`vm_fault_stop=0`), an access to a non-resident or forbidden page is redirected to the dummy page and the engine continues. The GMC latches the first fault in `VM_CONTEXT1_PROTECTION_FAULT_{STATUS,ADDR,MCCLIENT}` and, with the seven `*_ENABLE_INTERRUPT` bits of `gmc_v8_0_vm_fault_interrupt_state`, posts an IV to the IH: `0x92` (`GFX_PAGE_INV_FAULT`) or `0x93` (`GFX_MEM_PROT_FAULT`). The policy follows amdgpu/KFD: read and decode like `gmc_v8_0_process_interrupt`, clear with `VM_CONTEXT1_CNTL2.CLEAR_PROTECTION_FAULT_STATUS_ADDR`, and recover by making the page resident, invalidating the VMID TLB and resubmitting (KFD also evicts the process queues, `cik_event_interrupt.c`).

X (`--fallos`, part of `--fase5-completa`, runs last so it cannot affect the other stages) uses VMID3 and an SDMA IB (`crates/polaris-linux/src/faults.rs`):

| Step | Requires | RX 580 (`20261207-160502`) |
|---|---|---|
| Write to a non-resident page | fence (engine continues), host untouched, VMID3 fault at the right page, write, IV, STATUS 0 after clearing | STATUS `0x070b7014`, page `0x100002`, PROTECTIONS `0x14` (not present + write), client `SDM0`, IV `0x92` |
| Recover | residency + TLB invalidation + resubmit; data reaches the host | `0x58010001` |
| Write to a read-only page | RO page untouched, write fault, IV, STATUS 0 | STATUS `0x070b7010`, page `0x100001`, PROTECTIONS `0x10`, IV `0x93`; final STATUS `0x0` |

The redirected write is dropped: the dummy page stayed 0. The simulator reproduces this run's STATUS, PROTECTIONS and IV and has negative controls: X fails without TLB invalidation, without an IV, if clearing does not clear, or if the engine hangs after the fault (then it reads no register).


## IOUserClient (validated on macOS)

The blocker noted in phase 0 ("IOKit classes do not link with `ld -kext`") does not hold: the panic back then was caused by `_realmain` pointing at `kmod_info` (fixed in `e110199`), and `OSKext::start` runs `OSRuntimeInitializeCPP` (the `OSMetaClass` constructors in `__mod_init_func`) before `kmod_info.start` (xnu `OSKext.cpp`). A kext with IOKit classes linked with `ld -kext` is the normal case; `kmutil libraries` resolves all 339 `PolarisProUC` symbols against `com.apple.kpi.{iokit,libkern,mach}` 25.6.

- **Rust ABI** (`polaris_pro_core::uapi`, no `alloc`, < 4 KiB of state): `INFO`, `BO_CREATE`/`BO_FREE`, `VM_MAP`/`VM_UNMAP`/`VM_QUERY`, `FILL`, `FENCE_WAIT`. BOs live in a GTT aperture backed by the 64 KiB `BufferPool`; every mapping goes through the same GMC8 `Vm::map` validated over VFIO, and `VM_QUERY` returns the resulting PTE. Handles carry a generation and fit in the `clientMemoryForType` `type`. 10 tests, including the C interface.
- **Kext** (`kext/user-client`): `PolarisProUC` matches `IOResources`, **never the GPU**; `PolarisProUCClient` takes scalars only, root only, and delegates all validation to Rust. BOs are shareable `IOBufferMemoryDescriptor`s that userspace maps with `IOConnectMapMemory64`. The kext's Rust is built with its own kernel `core` (`-Zbuild-std`, no SSE/MMX, softfloat, no red zone); `verify.py` rejects SIMD, red zone, PCI and unresolved Rust symbols.
- **Software backend:** the CPU performs the fill, not SDMA. Wiring it to the GPU requires claiming the RX 580 from macOS, still forbidden until recovery is proven.
- **Test:** `polaris-uc-test` (root) creates a BO, maps it into the client VM, fills it in the kernel, waits for the fence and reads 32,768 dwords from userspace, plus the expected errors. Loading on this Tahoe/OCLP: auxiliary collection + reboot (`kext/user-client/install.sh`).

**Result on macOS 26.7.3 (25G342), 2026-12-07:** the kext started from the auxiliary collection (`PolarisProUC: start, backend software, estado Rust 2704 bytes`), `ioreg` shows it `registered, matched, active` on `IOResources`, and `polaris-uc-test` passed 18 of 18: `INFO` (ABI 1, backend 0), a 192 KiB BO at `0xff00000000`, a 128 KiB `VM_MAP` with 32 PTEs, `VM_QUERY` → `0xff00011234` with flags `0x67` (VALID, SYSTEM, SNOOPED, READ, WRITE), `FILL` + fence 1, a userspace read of 32,768 `0xdeadbeef` dwords with the first 64 KiB untouched, and the expected rejections (`Busy`, `BadArgument`, `NotFound`, `Unsupported`, freed BO not mappable). `kernelmanagerd` logs "invalid codeful kernel extension in the restricted lookup table" because of the ad-hoc signature; it does not prevent loading.

## Stage Y: recovering a hung engine (validated on hardware)

This is what macOS needs before it may use the GPU: proof that a hang can be undone without rebooting the machine. It follows amdgpu's ladder on Polaris (`vi_asic_reset_method`, `sdma_v3_0_soft_reset`) with what this card offers:

| Method | Status |
|---|---|
| FLR | not available (`FLReset-` in `lspci`) |
| PCIe bus reset | vfio-pci already does it on open/close (8 times per run, ~140 ms) and leaves the card un-POSTed; our POST brought it back in every run |
| Config-space reset (amdgpu "legacy", `0x7c`) | ruled out: it falls in the PCIe capability VFIO virtualizes |
| BACO | the ROM declares it (`platform_caps 0x01028000`, bit `0x20000`); not implemented |
| Per-engine soft reset (`SRBM_SOFT_RESET`) | Y1 |

`sudo bash polaris-linux.sh --recuperar` runs at the end of the same VFIO process, after B and E:

- **Y1:** SDMA0 writes a marker and then waits in a `POLL_REGMEM` (0xfff retries, like `pipeline_sync`) on a VRAM gate that never opens. From the host: the marker before is there, the marker after and the fence are not, and `SRBM_STATUS2` shows SDMA busy or RPTR stopped before WPTR. Then `sdma_v3_0_enable(false)` + `SRBM_SOFT_RESET` (SDMA|SDMA1, 50 µs), rebuild the ring and require a new fence. The marker after must still be 0: the hung work was discarded, not finished.
- **Y2:** the same hang, then `VFIO_DEVICE_PCI_HOT_RESET` (bus reset, with the group fd). `BIOS_SCRATCH_7` must come back un-POSTed and everything is redone: ASIC_Init, MC firmware with its checks, SMU microcode load, B and a fence. The `gfx-Y` line times each part.

A register reading `0xffffffff` is reported as a dead card. If Y1 fails, Y2 still escalates to the bus reset. `gfx-Y: OK` requires Y1, a real hang in Y2 and the full bring-up. Offline: the fake models the `POLL_REGMEM`, that reprogramming the ring is not enough and that only `SRBM_SOFT_RESET` releases it, with negative controls.

**Result on the RX 580 (`20261207-181657`, `gfx-Y: OK`):**

| Part | Measured |
|---|---|
| Y1 hang | marker before `0x59010001` after 4 µs; marker after and fence 0; `SRBM_STATUS2 0x20` (`SDMA_BUSY`); RPTR `0x18` / WPTR `0x80` |
| Y1 soft reset | `SRBM_STATUS2 0x20 → 0x0`; new fence `0x59010004`; marker after still 0; 11 ms in total |
| Y2 hang | identical (`0x59010001`, 3 µs) |
| Bus reset | 139 ms; `BIOS_SCRATCH_7 0x0` (un-POSTed) |
| Full bring-up | ASIC_Init at 243 ms, MC trained (11 checks OK, 37 °C) at 251, SMU `0x5fe` at 270, B + fence `0x1002` at **286 ms** |

An SDMA waiting in `POLL_REGMEM` does show as busy in `SRBM_STATUS2`. The soft reset drops the hung work without touching the rest of the GPU, and the bus reset brings the whole card back to a usable state in under 0.3 s without rebooting the machine, on Linux with an IOMMU. Still open: GFX/CP soft reset, hung KCQ queues and BACO.

**For macOS:** AppleVTD is inactive in the normal boot; see [phase 6](phase-6.md#applevtd-and-driver-ownership) for the lab boot and the RX 580 is the only GPU, driven by `AMDRadeonX4000`. The diagnostic path is [SSH from a phone](../es/recuperacion-macos.md), not a second GPU. SSH does not replace DMA isolation or make it safe to claim the RX 580.

## Stage Z: GFX0 CP recovery (validated on hardware)

`sudo bash polaris-linux.sh --recuperar-cp` separately tests a hung graphics ring: `WRITE_DATA` leaves a marker, `WAIT_REG_MEM` waits on a VRAM gate that never changes, and the following marker and fence must stay zero. RPTR/WPTR are logged for diagnostics, not used as a gate: both reached `0x100` in run `20261207-204419` without the following marker or fence appearing. The old gate rejected the probe before soft reset; the bus reset and bring-up completed in 279 ms. In `20261207-220958` the soft reset did run, but `DOORBELL_HIT` stayed at 1 (`0x80000080`) and the fresh fence published through MMIO never landed (`0xcafedead`); it is now published through the BAR2 doorbell. The reset follows `gfx_v8_0_soft_reset`: `GMCON_DEBUG` (stall/clear), `GRBM_SOFT_RESET` (RLC/GFX/CP/CPF/CPC/CPG), and `SRBM_SOFT_RESET` (GRBM/SEM), with 100 µs pauses. After rebuilding the ring, it requires a new fence and the following marker still zero. If the soft reset fails, it escalates to a bus reset and repeats POST, MC, SMU, and a fence; the result remains `gfx-Z: FALLA` because engine recovery was not proven.

**Validated on the RX 580 (`20261207-222055`, `gfx-Z: OK`):** marker before `0x5a010001`; marker after and hung fence 0; after the soft reset, new fence `0x5a010004` through the BAR2 doorbell and the hung work did not continue. **28.5 ms**, no bus reset. Run it alone, without `--fase5-completa`, Y, or KCQ. A hung KCQ has its own stage, ZK.

## Stage ZK: recovering a hung KCQ (validated on hardware)

`sudo bash polaris-linux.sh --recuperar-kcq` uses U's HWS KCQ (VMID8, PASID 1) with a `WAIT_REG_MEM` on a VRAM gate holding 0, following KFD's `reset_queues_cpsch`:

1. **Hang:** the marker before arrives and, for 10 ms, neither the marker after nor the fence does.
2. **Discard:** `UNMAP_QUEUES` with `action=reset_queues` filtered by PASID through the KIQ, closed with `QUERY_STATUS`. It passes with the fence and `queue_doorbell_id0 = 0` in the KIQ MQD (`check_preemption_failed`). An HWS-chosen HQD is never written.
3. **No resume:** with MEC1 running, the gate opens and nothing may appear for 20 ms. With MEC1 halted the check would be vacuous.
4. **Bus reset:** the queue's host pages are **never unmapped** in ZK. At the end, `VFIO_DEVICE_PCI_HOT_RESET` and the full bring-up, as in Y2; only then can the GPU no longer DMA.

**First run (`20261207-232610`, FAILED):** the queue hung correctly (marker before, nothing after for 10 ms), `reset_queues` returned its fence in ~126 ms, yet after the gate opened the queue **resumed** (marker after `0x4b435103`, fence `0x4b435102`). The bus reset recovered the card in 284 ms. Cause: the eviction check read `0x1b8` of the KIQ MQD (`gds_cs_ctxsw_cnt2`); `queue_doorbell_id0` lives at `0x3c0` (dword 240 of `vi_mqd`), so it could never see the MEC abandon the request. Fixed, and ZK now follows KFD on gfx8: if the MEC abandons `reset_queues`, the gate stays closed, MEC1 stays halted, and recovery is the bus reset (`kfd_hws_hang`).

**Second run (`20261207-235021`, FAILED):** with the offset fixed the MEC **accepted** `reset_queues` by PASID (`queue_doorbell_id0 = 0`, fence in ~120 ms), but the slot stayed active (`slots_active 1`) and the queue resumed when the gate opened. The bus again recovered the card (290 ms). The KIQ fence does not prove the queue left. ZK now finds the slot by `ACTIVE` + MQD + doorbell (like `detect_queue_hang`) and requires it to drain with MEC1 running after each step: `reset_queues` by PASID, by doorbell (`gfx_v8_0_kcq_disable`), and `DEQUEUE_REQUEST = RESET_WAVES` on that slot (`kgd_hqd_destroy`). If none drains it, gate closed and bus reset.

**Validated on the RX 580 (`20261208-001053`, `gfx-ZK: OK`):** marker before `0x4b435101`, nothing past the gate. Slot found at `MEC1/pipe0/q0`. `reset_queues` by PASID: accepted, but the slot **stayed active**. `reset_queues` by doorbell: the slot drained. With MEC1 running and the gate open for 20 ms, no marker after and no fence. Whole ladder in 150 ms; bus reset and bring-up in 293 ms. On gfx8 KFD's PASID reset does not remove this queue; the doorbell one (`gfx_v8_0_kcq_disable`) does.

`gfx-ZK: OK` requires the discard (or the MEC-reported abandonment) and the bus reset. An accepted reset after which the queue resumes is FAILED. If the discard fails it still escalates to the bus (like `kfd_hws_hang`) but stays FAILED. It runs alone. Simulation: controls for a reset that does not discard, a queue ignoring the gate, and a reset rejected by the MEC.

## Closure

The phase criterion ("userspace reads a buffer filled by SDMA and sparse pages can be mapped/unmapped live") was met on the RX 580 over VFIO (Q/R, then S–X), and the macOS userspace interface exists and works: as with phases 3 and 4, closure rests on the VFIO test plus, here, the `IOUserClient` validated on macOS. **Caveat:** on macOS the backend is software (CPU fill); wiring it to the GPU requires claiming the RX 580 from macOS, still forbidden until recovery is proven.

### Non-blocking follow-ups

- **U, V and W passed on hardware** (full batch in `20261207-051234`): user KCQ with fence, VMID2 TLB preservation and two concurrent KCQs. **X passed on hardware** (`20261207-160502`): non-resident and protection faults with IV, clearing and recovery. **Y passed on hardware** (`20261207-181657`): hung SDMA soft reset in 11 ms and bus reset with full bring-up in 286 ms.
- GPU backend for the `IOUserClient`: real SDMA/KCQ behind the same ABI, continues in [phase 6](phase-6.md): macOS now claims the RX 580 and has run SDMA1; engine recovery (stage [Y](#stage-y-recovering-a-hung-engine-validated-on-hardware)) and a display path remain.
- User-queue eviction on a fault (KFD `kfd_evict_process_device`) is not implemented; X demonstrates recovery with SDMA.

From CachyOS live, the full batch is `sudo bash polaris-linux.sh --fase5-completa`: it runs P/Q/R/S as controls, then V, T, U, W and X in the same VFIO session. `--tlb`, `--vmid-sweep`, `--kcq`, `--kcq2` and `--fallos` are also available separately, and `--recuperar` (Y) always runs on its own because it resets the card; `--diag-w` captures the CP and HQD slots if W times out. The reviewer requires `gfx-P/Q/R/S/T/U: OK` for the full batch; a missing summary, `SALTADO` or `EMPEZADA` is a failure. To repeat only the P control, run `sudo bash polaris-linux.sh --vmid1`. On macOS, review any result with `cd ~/Proyectos/PolarisPro && bash scripts/revisar-linux.sh`. These options cannot be combined with stress loads or `--shader-probe`.
