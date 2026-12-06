# GFX and SDMA bring-up over VFIO

Before this stage, run `20261203-181949` had verified POST of the RX 580, MC firmware, eight stable registers and a bounded VRAM test. No GFX or SDMA packets had yet executed from a Rust ring.

## Order and dependencies

1. **DMA memory:** pin userspace pages, query the IOVA page sizes and ranges supported by VFIO and map them with `VFIO_IOMMU_MAP_DMA`. They then need a valid GPU address through GART/VM. The mapped BAR5 only provides MMIO; it does not expose host RAM to the GPU. First test mapping, unmapping and bounds without enabling engines.
2. **GFX8 and SDMA v3 firmware:** select and validate PFP/ME/CE/RLC/MEC and SDMA0/1. On Polaris10, amdgpu uses `AMDGPU_FW_LOAD_SMU`; reading files does not load them. Prepare the firmware and TOC buffer in addressable memory, have the SMU load the microcode and check `UcodeLoadStatus`. Stop if any image is missing.
3. **GFX and SDMA rings:** reserve a ring and DMA writeback for each engine, configure RPTR/WPTR, base address and VMID. Follow Linux initialization order and record before/after values. Do not use process virtual addresses as GPU addresses. Test SDMA0 first with `WRITE_LINEAR` and a polled dword writeback, then GFX with amdgpu's `SCRATCH_REG0` register test. Neither alone proves a fence or interrupt.
4. **Phase 3.6 criterion:** execute a write and fence with an interrupt on both engines, with writeback and IH/IRQ delivered to VFIO. A value observed by polling does not satisfy this criterion.

## Implemented

- `polaris_linux::gfx_sdma_firmware::prepare` selects and validates the eight GFX/SDMA images offline.
- `polaris_linux::dma_layout::DmaLayout` reserves aligned, nonoverlapping IOVA ranges.
- `VfioDevice::iommu_info` and `vfio::choose_window` read `VFIO_IOMMU_GET_INFO` (page sizes and IOVA ranges) and choose a window between 1 GiB and 2^40. Tests cover truncated responses, cycles and no usable range.
- `VfioDevice::map_dma` and `DmaBuffer` map anonymous memory readable and writable by the device. `Drop` unmaps and frees memory only if unmapping was confirmed; no-IOMMU mode is rejected.
- `polaris-dma` (live step 5b after `polaris-vfio`) maps 64 KiB, writes and rereads a CPU pattern, then unmaps and remaps the same IOVA. It touches no GPU registers or engines. This tests the host/IOMMU path, not GPU access to that memory; GART handles the latter.

**Tested on the RX 580 (run `20261203-201903`):** IOMMU reported page mask `0x40201000` (4 KiB, 2 MiB, 1 GiB) and two IOVA ranges, `0x0..=0xfedfffff` and `0xfef00000..=0xffffffffffff` (the gap is the MSI window). `polaris-dma` chose `0x40000000`, mapped 64 KiB, reread 16,384 dwords without differences, unmapped and remapped the same IOVA. In that run, the real POST and MC firmware passed their 12 checks again. At this stage, the GPU had not yet read or written the host buffer.

## Next step: load through the SMU with buffers in VRAM

In `smu7_init`, amdgpu reserves the SMU's TOC and work buffer in **VRAM** (`AMDGPU_GEM_DOMAIN_VRAM`). The firmware buffer normally goes to GTT, but `amdgpu_ucode_create_bo` can put it in VRAM with `debug_use_vram_fw_buf`. With everything in VRAM, loading GFX/SDMA microcode through the SMU needs no GART: the MC address of VRAM is sufficient (`MC_VM_FB_LOCATION` = `0xf5fff400`, base `0xF400000000`). Rust already writes and rereads VRAM using `MM_INDEX`/`MM_DATA`.

The plan was to copy images and TOC to VRAM, send `SMU_DRAM_ADDR_*`, `DRV_DRAM_ADDR_*` and `LoadUcodes`, then read `UcodeLoadStatus`. GART and GPU DMA were left for rings and writeback. The dry-run `polaris-post` still ended in `TooManyOps` while waiting for hardware, as expected without real writes; real POST did finish.

Sources consulted: [vi.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/vi.c),
[gmc_v8_0.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/gmc_v8_0.c),
[amdgpu_ucode.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/amdgpu_ucode.c),
[smu7_smumgr.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/pm/powerplay/smumgr/smu7_smumgr.c),
[gfx_v8_0.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/gfx_v8_0.c),
[sdma_v3_0.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/sdma_v3_0.c)
and [amdgpu_ring.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/amdgpu_ring.c).
Before programming hardware, compare the flow with the CachyOS live kernel (7.3.5-2-cachyos); these reference links target Linux v6.12.

## Accumulated stages for the next run

Switching between macOS and the live environment costs much more than the short probe itself, so this run chains three stages. They execute in the same real-POST process (`polaris-post --real --mc-fw --gfx`) because closing VFIO resets the card. Each stage saves its logs to `gfx.txt` even on failure and writes a line to `gfx-resumen.txt`; the next stage runs only if the previous one passed.

| Stage | Action | Pass condition |
|---|---|---|
| A | Program MC apertures as `gmc_v8_0_mc_program` (no GART). Copy GFX/SDMA images (including MEC JT) and TOC to VRAM; issue `SMU_DRAM_ADDR`, `DRV_DRAM_ADDR`, `LoadUcodes(0x47e)`. If the SMC is not running, start it with firmware as `polaris10_start_smu`. | `UcodeLoadStatus` = `0x47e` |
| B | Configure SDMA0 as `sdma_v3_0_gfx_resume`, with ring, RPTR and destination in VRAM, no doorbell; `WRITE_LINEAR` of `0xDEADBEEF`. Halt SDMA afterward. | `0xDEADBEEF` read in VRAM |
| C | Reset RLC and CP as `gfx_v8_0_cp_gfx_resume`, ring in VRAM, no clear state or KIQ; `SET_UCONFIG_REG` to `SCRATCH_REG0`. Stop the CP afterward. | `SCRATCH_REG0` = `0xDEADBEEF` |

All addresses are MC addresses in VRAM (`0xF4_0000_0000` plus offset), so no stage needs host DMA or GART. These are polling tests and do not yet satisfy the 3.6 fence-plus-interrupt criterion.

Offline tests with a simulated GPU (`fake_gpu`) cover message order, the SMC reading TOC from VRAM, MEC ucode/JT placement, ring size/base, stopped engines and diagnostics when nothing responds.

## RX 580 result (run `20261203-223139`)

All three stages passed in one VFIO session after real POST and MC:

- **A:** the SMC was already running in protected mode with a hard key. With TOC and images in VRAM, it replied `0x1` to all five messages and left `UcodeLoadStatus` = `0x5fe`: the requested bits (`0x47e`) plus `MEC_JT1` and `MEC_JT2` (`0x180`). 20.9 ms.
- **B:** SDMA0 executed `WRITE_LINEAR` from its VRAM ring, producing `0xDEADBEEF`; RPTR = WPTR = `0x40`, with RPTR also in writeback. No VM fault.
- **C:** the CP executed `SET_UCONFIG_REG`, setting `SCRATCH_REG0` = `0xDEADBEEF` and RPTR = WPTR = `0x100`. No VM fault.

The two previous runs (`211903`, `212846`) hung the machine in C. This version added `GRBM_CNTL.READ_TIMEOUT` and a broadcast write to `GRBM_GFX_INDEX` before reading `RLC_SERDES_*`; the run did not isolate which change fixed it. CP RPTR writeback remained zero while the register advanced, pending review.

This showed that SMU-loaded microcode ran and both engines read their VRAM rings. Fences, interrupts (IH), SDMA1 and host-memory destinations (GART) remained pending.

## Stages D–G (next run)

These run after A–C in the same VFIO session. Each writes `gfx.txt` and marks `EMPEZADA` in `gfx-resumen.txt` before starting in case the machine hangs.

| Stage | Action | Pass condition |
|---|---|---|
| D | SDMA1 with B's code (`+0x200`, `SDMA1_REGISTER_OFFSET`) | `0xDEADBEEF` in VRAM |
| E | Polling fences: SDMA0 `FENCE` (`sdma_v3_0_ring_emit_fence`, TRAP disabled) and paired GFX `EVENT_WRITE_EOP` (`gfx_v8_0_ring_emit_fence_gfx`) | sequence appears in VRAM |
| F | IH as `tonga_ih_irq_init`, 64 KiB ring and WPTR writeback in VRAM, `ENABLE_INTR` off; SDMA0 fence with `TRAP_ENABLE`, GFX with `INT_SEL 2` and `TIME_STAMP_INT_ENABLE` | `SDMA_TRAP` (0xe0) and `CP_EOP` (0xb5) in the IH ring |
| G | Same with `ENABLE_INTR`, MSI through `VFIO_DEVICE_SET_IRQS` to an eventfd, bus mastering and an IOMMU-mapped host page (IH dummy reads) | eventfd counts at least one MSI and F passes again |

G was the first stage allowing the GPU to write outside VRAM (the MSI message), with a host page mapped only for that purpose. At the end it disables MSI, restores bus mastering, disables IH and stops engines. G runs once E's fences pass, even if F fails (IH may only write with `ENABLE_INTR`).

The simulated GPU covers separate SDMA1 registers/ring, fences for both engines, IV decoding as `tonga_ih_decode_iv`, a nonresponsive IH and nonoverlapping VRAM ranges.

## D–G result (run `20261203-225845`)

- **D and E passed:** SDMA1 wrote from its ring; SDMA0 (`0x1001`) and GFX (`0x2001`) fences appeared in VRAM. CP RPTR writeback arrived (`0x100`); the previous zero came from the first CP startup before that write.
- **F and G:** fences and TRAP/EOP worked, but no IH entries were read. `IH_RB_WPTR` advanced (`0x30`, three entries), while the IOMMU logged `DMA Write ... fault addr 0xf408005000 / 0xf408002000, PTE Write access is not set`. The IH writes over the PCIe bus, not the MC, so the VRAM MC address reached the IOMMU as if it were a host address. amdgpu puts the IH ring in host memory (`amdgpu_ih_ring_init(..., use_bus_addr = true)`).
- **G still received three MSI interrupts** in the eventfd, proving delivery to VFIO.

Correction: put the IH ring, its WPTR and the dummy-read page in 72 KiB of IOMMU-mapped host memory (bus address = IOVA), with bus mastering enabled for F and G. The simulated GPU now models IH writes in a separate host space, like hardware.

## Result after the correction (run `20261203-231226`)

All seven stages passed with no IOMMU faults in `dmesg-vfio.txt`:

| Stage | Result |
|---|---|
| A | Microcode loaded by SMU. `UcodeLoadStatus` 0x5fe: requested bits (0x47e) plus 7 and 8, MEC jump tables in TOC |
| B, D | SDMA0 and SDMA1 wrote `0xDEADBEEF` to VRAM |
| C | GFX wrote `0xDEADBEEF` to `SCRATCH_REG0` |
| E | Polling fences: SDMA0 `0x1001`, GFX `0x2001` |
| F | IH ring in host memory: WPTR writeback 0x30, entries `0xe0` (SDMA_TRAP) and two `0xb5` (CP_EOP, one per `EVENT_WRITE_EOP` in amdgpu's pair) |
| G | Same with `ENABLE_INTR`: eventfd counted 2 MSI (the counter accumulates those received before it is read) |

This satisfied the minimal phase 3.6 criterion. It did not cover:

- GART or page tables: rings and buffers remained in VRAM using VMID 0 and the MC system aperture. Only IH wrote to the host.
- Doorbells or in-memory WPTR polling: WPTR was published by MMIO.
- Clear state, KIQ, MEC compute queues or VMIDs other than 0.
- Useful `ring_id` or `src_data` in IH entries (all zero): enough to distinguish the engine, not identify the fence; amdgpu does not use these on VI either.

## Stages H–K (next run): remaining phase 3 driver work

Phase 3.6 had passed (A–G). These stages covered what the minimal version omitted. They ran in the same `polaris-post --real`, after G with bus mastering enabled; each marked `EMPEZADA` and wrote a result line to `gfx-resumen.txt`.

| Stage | Action | Pass condition | Origin |
|---|---|---|---|
| H | Map BAR2 through VFIO, set `BIF_DOORBELL_APER_EN=1` and publish WPTR by doorbell: SDMA0 `0x1e0`, SDMA1 `0x1e1`, GFX `0x20` | all three write `0xDEADBEEF` | `vi_enable_doorbell_aperture`, `sdma_v3_0_gfx_resume`, `gfx_v8_0_set_cpg_door_bell` |
| I | Full clear state before GFX test: 912-dword CSB (7 extents, 885 `clearstate_vi.h` values) plus CE `SET_BASE`, on an 8 KiB ring | `SCRATCH_REG0` after clear state | `gfx_v8_0_cp_gfx_start` |
| J | KIQ on MEC1/pipe1/queue0: 0x810-byte MQD, `RLC_CP_SCHEDULERS`, HQD commit in amdgpu order, MEC1 out of HALT, WPTR by doorbell 0, `WRITE_DATA` to VRAM. KCQ is read-only | KIQ writes the test value | `gfx_v8_0_kiq_init_queue`, `mqd_init`, `mqd_commit` |
| K | VMID0 GART: flat 2 MiB table in VRAM, one PTE `IOVA|0x77`, aperture `0xFF_0000_0000`; SDMA0 writes to the GART address | value appears in the host page | `gmc_v8_0_gart_enable`, `amdgpu_ttm_tt_pte_flags` |

Gates:

- J runs only if H passed and `UcodeLoadStatus` contains MEC1 and JT1/JT2.
- Do not overwrite an active queue or a busy `RLC_CP_SCHEDULERS`.
- Whether it passes or fails, dequeue KIQ and halt MEC1/MEC2.
- Skip I with harvested RBs: `setup_rb`'s harvested case has not been ported.
- K uses the GART address, never the raw IOVA.

Offline tests covered a simulated GPU with separate BAR2/MMIO, GART translation through a PTE and refusal without a valid PTE, clear state compared extent-by-extent with the Linux header, and KIQ commit order, bounded timeout and teardown.

This batch did not include KCQ queues mapped by `MAP_QUEUES`, VMID 1–15 or the full 256 MiB GART; those belong to phase 5 and the driver.

## H–K result (run `20261204-012537`)

No hangs or IOMMU faults; A–G passed again.

| Stage | Result | Interpretation |
|---|---|---|
| H | **OK:** SDMA0 (`0x1e0`), SDMA1 (`0x1e1`) and GFX (`0x20`) ran with WPTR by doorbell in BAR2 (2 MiB) | doorbells tested |
| I | FAILED: `SCRATCH_REG0` stayed `0xcafedead`; `CP_RB0_WPTR` reread 0, RPTR 0 | initially suspected WPTR wrap with `RB_BUFSZ` 10 (8 KiB ring) at 1024 dwords |
| J | FAILED: `ACTIVE 1`, `RPTR 0x10`, `WRITE_DATA` not visible in VRAM | KIQ was active and consumed the 16 dwords, but the write did not appear |
| K | **OK:** SDMA0 wrote `0xDEADBEEF` to a host page via GART (`0xFF_0000_0000` → IOVA `0x40100000`, PTE `0x40100077`) | VMID0 GART tested |

Changes for the next run:

- I: 16 KiB ring; report both published and reread WPTR.
- J: three KIQ tests: `WRITE_DATA` to VRAM, `WRITE_DATA` to `SCRATCH_REG1` and `RELEASE_MEM` with flush (`gfx_v8_0_ring_emit_fence_compute`), with `CP_HQD_ERROR` and `CP_CPC_STATUS`.

## Result (run `20261204-014918`)

- **J: OK.** KIQ (MEC1/pipe1/q0, WPTR by doorbell 0) executed all three commands: `WRITE_DATA` to VRAM (`0x4b495121`), `RELEASE_MEM` (`0x4b495122`) and `SCRATCH_REG1` (`0x4b495123`); RPTR `0x20`, `HQD_ERROR` 0. The first VRAM read raced the write; the summary now uses the final diagnostic.
- **I failed the same way** with a 16 KiB ring: WPTR published 1024 by MMIO, reread 0, RPTR 0.
  - The WPTR-wrap explanation was **wrong**: `gfx_v8_0_cp_gfx_resume` makes the ring `2 * 2^RB_BUFSZ` dwords, so 8 KiB was already large enough.
  - Both failures ran I immediately after H, which left the GFX doorbell (`CP_RB_DOORBELL_RANGE_*`) configured.
  - Hypothesis: after doorbells are used, the CP ignores WPTR written by register.

For the next run, I moved before H. H repeated C by MMIO immediately after doorbells as a control. The dump included `CP_RB_DOORBELL_CONTROL` and `CP_RB_DOORBELL_RANGE_*`; the register path now zeroed the range. If I passed before H and the control failed, the issue would be doorbell state rather than clear state.

## Final result (run `20261204-022420`): A–K OK

- **I: OK** when run before H: clear state (916 dwords) executed and then `SCRATCH_REG0` = `0xDEADBEEF`, with WPTR 1024 rereading 1024.
- **J: OK:** `WRITE_DATA` to VRAM `0x4b495121`, `RELEASE_MEM` `0x4b495122` and `SCRATCH_REG1` `0x4b495123`.
- **H and K: OK** again.
- **H's control explained I's previous failures.** After using the GFX doorbell, the same register test failed: WPTR 256 reread 0.
  - `CP_RB_DOORBELL_CONTROL` remained `0x80000080`: `DOORBELL_EN` was off, but `DOORBELL_HIT` (bit 31) stayed set.
  - Once the doorbell had been used, the CP did not accept WPTR written by register.
  - Clear state was never the problem.
  - The driver can use one mode per ring; returning from doorbell to register would require clearing `DOORBELL_HIT` or restarting the CP and is not used.
