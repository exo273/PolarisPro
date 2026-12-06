# Phase 5: per-process memory and sparse mappings

**Status:** in development. **P, Q, R and S have passed on one RX 580:** a VMID1 host-page write (`20261206-011555`), bidirectional 64 KiB userspace/VRAM copies and sparse remapping (`20261206-023337`), and VMID1/VMID2 address/data isolation with selective remapping (`20261206-032538`). S checked 131,072 dwords, four fence pairs, the 16 PTEs of the VMID2 buffer and zero VM faults. **T (VMID 1–15) and U (user KCQ) are implemented and pass in simulation, but not on hardware yet.** VMID2 TLB preservation, the failure path and recovery from non-resident accesses are also unproven. The macOS `IOUserClient` remains blocked and phase 5 is not closed.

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

The simulated GPU executes every IB packet and retains translations until invalidation. A negative control proves that R fails when invalidation is ignored. The probe does not deliberately access an invalid PTE because recovery from that fault is not implemented yet.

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

## Stage T: VMID 1–15 sweep (implemented; hardware validation pending)

`vmid_sweep.rs` reuses the P SDMA probe for all fifteen GMC8 contexts. Each VMID receives its own PD/PT/scratch and IB, plus a distinct host page. `INDIRECT` now carries the VM's ID instead of the original hardcoded VMID1. After every iteration all fifteen host pages are checked: earlier ones retain their signature and pending ones their guard. This gives 225 cross-checks, with GART and the context disabled on both success and failure. The fake covers full execution, duplicate host pages and a stalled engine.

This tests page isolation and translation across all 15 register banks; it does not run fifteen simultaneous processes or stress TLB switching. T has not run on hardware yet.

## Stage U: userspace KCQ (implemented; hardware validation pending)

`kcq.rs` prepares a userspace KCQ with **VMID8**, because GMC8 reserves VMIDs 1–7 for graphics and 8–15 for KFD/HWS. J's KIQ is a mandatory prerequisite. The MQD follows `init_mqd`/`__update_mqd` in `kfd_mqd_manager_vi.c`; ring, EOP and write-back are VM virtual addresses, the ring PTE is `READABLE|WRITEABLE|EXECUTABLE` for PM4 fetch, and EOP/WB/data remain RW. Output is a host page mapped by that VM. Like KFD's GTT allocation, the MQD resides in MC/VMID0-addressed VRAM (`CP_MQD_CONTROL.VMID=0`). `DOORBELL_OFFSET=4` is a dword index and the corresponding BAR2 access is at byte 16.

Activation does not rewrite the HQD directly. Once PD/PT, ring, MQD, EOP/WB and VMID8 are ready, `runlist.rs` submits `SET_RESOURCES` (HIQ, VMID8-only mask) and `RUN_LIST` through the KIQ. The 23-dword IB contains `MAP_PROCESS + MAP_QUEUES`; `QUERY_STATUS` and `RELEASE_MEM` confirm that the MEC accepted the mapping. Bitfields and structure sizes were checked by compiling `kfd_pm4_headers_vi.h` with Clang: `SET_RESOURCES=0x20010100`, `MAP_PROCESS=0x14000001`, `QUERY_STATUS=0x80000000`, `RUN_LIST.ordinal4=0x01800017` (`valid=bit 23`). `SET_RESOURCES` stays outside the IB and there is no extra `INDIRECT_BUFFER` foreign to KFD's sequence. Before mapping, VMID8 gets the apertures from `gfx_v8_0_init_compute_vmid`: `SH_MEM_BASES=0x60006000`, `SH_MEM_CONFIG=0x5e`, `SH_MEM_APE1_BASE=1`, `SH_MEM_APE1_LIMIT=0`; the same four values go into `MAP_PROCESS`. After successful user execution, `UNMAP_QUEUES + QUERY_STATUS` must complete before global cleanup and before releasing the host page. Because HWS chooses the slot, the mapped path never writes `CP_HQD_DEQUEUE_REQUEST`, RPTR or WPTR to an assumed pipe/queue; only the direct control retains that teardown. If unmap fails, U fails and no direct HQD cleanup is attempted. `HIQ.MQD.queue_doorbell_id0` must also be zero, because MEC can abandon preemption and still complete the fence.

The user packet executes `WRITE_DATA` and `RELEASE_MEM` to that host page. U requires both values, intact guards, write-back RPTR at 32 and no VM fault. `HQD_ERROR=0` is required only for the direct control: HWS chooses the slot, so pipe0/q0 cannot be attributed to this KCQ. The HWS summary says `HQD_ERROR n/a (HWS)`, never an invented zero. If the fence is missing, the probe first persists host values and cleans up with writes from saved state without any GPU reads. It persists `kcq-timeout-plan.txt` without reading the GPU during cleanup. Only with `--diag-post-reset` may the launcher run `polaris-kcq-diag` after the VFIO close/reopen, under `timeout -k 2 20`. That capture is saved as `kcq-post-reset.txt` and explicitly labeled **possible post-reset state**, not the original timeout state or evidence of recovery. It does not affect the verdict and is disabled by default. An incomplete dequeue or unmap is a failure and retains the host mapping. Tests cover the dword layout, KIQ sequence, mapping only after resources are ready, HWS execution without a direct commit and the negative control “no runlist, no execution”, QUERY_STATUS without RELEASE_MEM, abandoned preemption with fences and a null runlist IB, plus missing firmware/busy queue, fence without data and incomplete dequeue. The reviewer requires J/P and accepts only `gfx-U: OK (KCQ VMID8 vía runlist MEC: ...)`; an OK from the old direct-HQD path does not certify this test. This is not an `IOUserClient` or a multi-queue API; **there is no hardware result yet**.

### Remaining work before closing phase 5

- Run `--fase5-completa` to validate P/Q/R/S, T and U on the RX 580. T does not demonstrate simultaneous processes; U does not yet demonstrate concurrent queues.
- Implement the macOS `IOUserClient` and a recovery policy for non-resident pages. The current laboratory kext documents that IOKit classes do not link with `ld -kext` on Tahoe; that blocker cannot be replaced by a completion claim.
- VMID2 TLB preservation and fault recovery remain unproven. The acceptance criterion in [the plan](plan.md) remains open.

From CachyOS live, the full batch is `sudo bash polaris-linux.sh --fase5-completa`: it runs P/Q/R/S as controls, then T and U in the same VFIO session. `--vmid-sweep` and `--kcq` are also available separately. The reviewer requires `gfx-P/Q/R/S/T/U: OK` for the full batch; a missing summary, `SALTADO` or `EMPEZADA` is a failure. To repeat only the P control, run `sudo bash polaris-linux.sh --vmid1`. On macOS, review any result with `cd ~/Proyectos/PolarisPro && bash scripts/revisar-linux.sh`. These options cannot be combined with stress loads or `--shader-probe`.
