# Phase 5: per-process memory and sparse mappings

**Status:** in development. **P, Q and R have now passed on one RX 580:** a VMID1 host-page write (`20261206-011555`), bidirectional 64 KiB userspace/VRAM copies and sparse remapping of the same window to another allocation (`20261206-023337`). The latest run received both Q/R fence pairs, preserved the old buffer and guards, and reported no VM fault. Phase 5 is not closed: real process/VMID isolation, VMID 2–15, KCQ queues and `IOUserClient` remain. There is still no recovery policy for accesses to non-resident pages.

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

## Portable buffer allocator

`polaris-pro-core::buffer::BufferPool` does not use `alloc`: it reserves VRAM ranges in 64 KiB blocks with first-fit allocation, generation-checked handles and an in-flight operation counter. A retained range cannot be recycled. Tests cover free holes, fragmentation, exhaustion, overflow and map/unmap/remap of a 64 KiB virtual window using `vm` PTEs. The `no_std` core does not touch MMIO; `polaris-linux` applies those tables and performs the copies, now validated by Q/R. General residency and the result of accessing invalid pages remain unimplemented.

### Remaining work before closing phase 5

- Verify real process/VMID isolation and add VMID 2–15.
- Add KCQ queues and `IOUserClient` for macOS. The acceptance criterion in [the plan](plan.md) remains open.

To repeat only the P control, run `sudo bash polaris-linux.sh --vmid1`. On macOS, review either result with `cd ~/Proyectos/PolarisPro && bash scripts/revisar-linux.sh`. Neither `--vmid1` nor `--fase5` can be combined with stress loads or `--shader-probe`.
