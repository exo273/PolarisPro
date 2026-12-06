# Phase 5: per-process memory and sparse mappings

**Status:** in development. Hardware run `20261206-011555` passed stages A–L, DMA and P on one RX 580. An SDMA indirect buffer running under VMID1 wrote to the pinned host page through its own page tables, with the guard intact, both control fences received and no VM fault. The previous run `20261206-004743` failed because P ran without PCI Bus Master; the next run validated that correction. This demonstrates one page and one IB, not the full per-process memory and sparse criterion. The portable VRAM buffer allocator has only passed CPU tests; real buffers, hot remapping and `IOUserClient` remain pending.

## Stage P: a host page from an SDMA indirect buffer

The portable `polaris-pro-core::vm` crate (`no_std`) generates a 256 KiB directory and 8 KiB tables for the 128 GiB address space reported by this RX 580 in `dmesg` (`vm size is 128 GB, 2 levels, block size is 10-bit`). Each table covers 4 MiB of virtual addresses. Directory and PTE physical addresses are 40 bits wide. The code checks alignment, range, overlap and capacity before changing output buffers. Tests cover isolation between two VMIDs, permissions, mapping/unmapping and 64 KiB windows.

In Linux VFIO, `--vmid1` runs stage P after K in the same `polaris-post --real` process to avoid a VFIO reset. It reserves the directory, a page table, a dummy page and an IB in VRAM, outside the areas used by earlier stages. It programs `VM_CONTEXT1_CNTL` with depth 1 and a 10-bit block size, installs the VMID1 directory base, leaves the identity aperture with no effective range and invalidates its TLB, following `gmc_v8_0_gart_enable`. The SDMA0 ring (VMID0) submits `INDIRECT` with VMID1. The IB executes `WRITE_LINEAR` to virtual address `0x1_0000_0000`, which the PTE translates to a userspace page pinned by VFIO at IOVA `0x4010_0000`. The ring fence goes through GART/VMID0 to another word in the same host page, so polling after a VMID1 failure does not require reading VRAM.

The probe requires signature `0xDEADBEEF`, an unchanged guard, fence `0x51`, a drained ring and no VM1 fault state. Both success and failure stop SDMA, disable VM1 and invalidate its TLB. On failure, the page is retained until VFIO closes so that an outstanding DMA mapping cannot be unmapped while the summary is being saved; safe recovery on that path has not been demonstrated in hardware. The result is `gfx-P: OK|FALLA|SALTADO` in `gfx-resumen.txt`; `EMPEZADA` is synchronized before accessing the GPU.

**Hardware result (CachyOS VFIO, `20261206-011555`):** `gfx-P: OK`. The host saw signature `0xdeadbeef`, guard `0xcafedead`, pre-fence `0x50` and post-fence `0x51`; RPTR=WPTR=`0x80`, VMID1 fault status, address and client all zero. `post-real: OK`, `fin: reinicio` and `revisar-linux.sh` reported zero differences. Evidence is on the Ventoy USB in `resultados/20261206-011555/post-real/0000-02-00.0/gfx.txt`, `gfx-resumen.txt`, `post-real-pasos.txt` and `resumen.txt`.

**Warning:** `AMDGPU_PTE_PRT` (bit 51) is reserved on GMC8/VI according to `gmc_v8_0.c`. Do not claim that a non-resident page returns zero. For now, sparse mapping means an invalid PTE: live mapping/unmapping requires TLB invalidation and a defined response to non-resident accesses, tested on hardware.

## Portable buffer allocator (offline preparation)

`polaris-pro-core::buffer::BufferPool` does not use `alloc`: it reserves VRAM ranges in 64 KiB blocks with first-fit allocation, generation-checked handles and an in-flight operation counter. A retained range cannot be recycled. Tests cover free holes, fragmentation, exhaustion, overflow and map/unmap/remap of a 64 KiB virtual window using `vm` PTEs. That sequence only exercises translation on the CPU: the allocator does not yet program hardware, implement residency or define the result of accessing invalid pages.

### Remaining work before closing phase 5

- Extend the one-page host probe to real buffers and verify isolation between processes and VMIDs.
- Integrate the allocator with real VRAM and verify bidirectional transfers from userspace.
- Test 64 KiB mapping/unmapping with TLB invalidation and actual GPU accesses, not just PTE calculations.
- Add VMID 2–15, KCQ queues and `IOUserClient` for macOS. The acceptance criterion in [the plan](plan.md) remains open.

From CachyOS live, run `sudo bash polaris-linux.sh --vmid1` once. On macOS, review results with `cd ~/Proyectos/PolarisPro && bash scripts/revisar-linux.sh`. Do not combine `--vmid1` with stress loads or `--shader-probe` yet.
