# PolarisPro — execution roadmap

[Technical plan](plan.md) · [Phase 0](phase-0.md) · [Home](../../README.md)

This document records execution order and what has been verified on the RX 580. The technical plan explains *what* and *why*; this page tracks the status of each step.

Test machine: X79 / Xeon E5-2650 v2 (no AVX2) · one RX 580 8 GB · macOS Tahoe 25G342 · SIP with **Kext Signing: disabled** (allows loading kexts without Apple signatures) · toolchain: `cargo 1.100.1`, `rustc nightly 1.102`, Xcode 26.5, KDK 26.7.3, `gh` via MacPorts.

## Safety rule (single GPU)

On macOS, the sole RX 580 drives the display. The lab kext is C-only with linked Rust and has no personality that claims the GPU. Tests that do claim it run first on CachyOS live with VFIO, VT-d enabled, and `vfio-pci disable_idle_d3=1`. The display turns off during testing. `tools/polaris-linux.sh` continues as a service and saves results to Ventoy before rebooting. POST and MC firmware have been validated on hardware, but that does not authorize claiming the GPU from a macOS kext. A PCIe fault can hang the entire machine: VFIO does not guarantee that only the process dies.

## Current status

- **Phase 0: load criterion met.** The `PolarisProLabLoad` kext ran a Rust self-test in the kernel (`abi=0x42661948 selftest=0`) and unloaded without claiming the GPU. The ABI strategy for all future paths still needs review.
- **Phase 1:** opt-in MPS plugin on the existing driver, with experimental GEMM and Winograd 3×3; MTL4 objects tested against a fake backend, not the GPU.
- **Phase 2:** generated registers and VBIOS/VRAM/connectors checked against amdgpu.
- **Phase 3:** 3.1–3.3 (MMIO, indirect registers, VFIO), 3.4 (Rust POST), and MC loading from 3.5 passed on the RX 580. Run `20261203-181949` finished with MC trained, eight registers checked, and a bounded VRAM test passed. Run `20261203-231226` met the minimal 3.6 criterion: microcode loaded through the SMU, commands on GFX, SDMA0 and SDMA1, fences, and IH TRAP/EOP entries delivered as MSI. **Closed** in run `20261204-022420`, with all 11 stages A–K passing: BAR2 doorbells, GFX8 clear state, compute KIQ (MEC1), and VMID 0 GART with one host page also passed. KCQ via `MAP_QUEUES`, VMID 1–15, and full GART remain for phase 5.
- **Phase 4:** PowerPlay ranges and levels, PCIe/ULV/ACPI, memory timings, fan, and EVV voltages compared with the SMC dump. On the RX 580: selectable sclk/mclk DPM, manual and automatic fan, one hour of SDMA load with DPM (`20261204-200512`), and the first gfx803 shader executed on the GFX ring with GFX golden registers applied (`20261204-233315`). **Closed** in `20261205-001519`: 10 minutes of shaders across all 36 CUs with verified results, DPM traversing every level, maximum 59 °C, and no hangs. DIDT and AVFS remain nonblocking work.
- **Phase 5:** VMID1 host-page writes, bidirectional 64 KiB userspace/VRAM copies, sparse remapping and VMID1/VMID2 address/data isolation passed on the RX 580 (`20261206-032538`; [details](phase-5.md)). S checked 131,072 dwords, four fence pairs, 16 preserved VMID2-buffer PTEs and `fault=0`. T (VMID 1–15), U (user KCQ), V (VMID2 TLB) and W (two concurrent KCQs) passed on hardware (full batch in `20261207-051234`), and X (VM faults and recovery) in `20261207-160502`. **Phase 5 closed** on 2026-12-07: the `IOUserClient` (software backend) passed 18/18 on macOS.
- **Phase 6: in progress** ([details](phase-6.md)). RADV runs over the software backend. On the RX 580 from macOS: `PolarisProOwn` claimed the card, SDMA1 passed 65/65 verified 4 KiB fills, and one 4-byte `vkCmdFillBuffer` went Vulkan → `polaris-drm` → SDMA1 → VRAM and was read back by the application.
- **Phases 7–8:** reference translation and compute with metal2vulkan and lavapipe, including MSL 4.0 mode. No RADV, GPU, or Metal 4 validation. **Phases 9–10:** no new validation (see the [technical plan](plan.md)).
- **Proposed ecosystem:** a SwiftUI app for installation, diagnostics, and recovery; later, local GPU-assisted video tools for basic denoising, adaptive studio denoising, and eye-contact correction. None is released or measured yet.
- **PCIe ReBAR:** `lspci.txt` from run `20261205-001519` (`collect/0000-02-00.0_67df_1da2-e366/`) reports:
  ```text
  Capabilities: [200 v1] Physical Resizable BAR
      BAR 0: current size: 256MB, supported: 256MB 512MB 1GB 2GB 4GB 8GB
  ```
  Native macOS handling is planned, but resizing has not been implemented or measured here. Bridge, firmware, and PCIe resources must be validated before changing BAR0.

## Execution order

### Block A: Rust in the kernel (load criterion met)

| # | Step | Measurable criterion | Hardware risk |
|---|---|---|---|
| A1 | Lab kext runs Rust without claiming the GPU. | **Done:** `PolarisProLabLoad` (C-only, no personality) logged `abi=0x42661948 selftest=0` in the kernel and unloaded. | None |
| A2 | MMIO self-test against an in-memory mock and binary inspection. | **Done for the lab kext:** no SIMD instructions in the inspected binary; other Rust paths have not yet been validated for the kernel ABI. | None |
| A3 | Signing, backup, and rollback. | **Partial:** ad hoc signing and load/unload tested; rollback procedure must be completed before claiming the GPU. | None |

The phase 0 load criterion is met; A3 and ABI review remain open.

### Block B — Phase 2 before phase 1 (registers and VBIOS, no GPU access)

Phase 2 was brought forward because it is **entirely offline** (reading an existing ROM dump and comparing it with Linux) and underpins the remaining work.

| # | Step | Criterion |
|---|---|---|
| B1 | `regs-gen`: Rust generator reading `asic_reg/{gfx_8_0,gmc_8_1,smu_7_1_3,dce_11_2,oss_3_0}` from a Linux checkout and emitting register modules. | **Done.** `mm`/`ix` counts match the headers. |
| B2 | Rust AtomBIOS parser for the real ROM dump. | **Done.** 9/9 checks against Linux amdgpu; installed memory: Hynix. |

### Block C — Phase 1 (Metal plugin with fake backend, parallel, no GPU access)

Userspace work on the existing Bronze driver; does not require the new kernel driver.

| # | Step | Criterion |
|---|---|---|
| C1 | Test-process shim: `featureProfile 0x2712` + family 5002. Plugin in `/Library/GPUBundles` accompanies C2. | **Done** ([phase 1](phase-1.md)): test app sees Metal3 and Metal4. Label only. |
| C2 | MTL4 objects (queue, allocator, command buffer, argument table, compiler) backed by CPU memory. | **Done** ([phase 1](phase-1.md)): 15/15, fake backend. |
| C3 | Trace with lldb how MPSCore discovers the MPS plugin (see plan §2b). | **Done** ([phase 1](phase-1.md)): three plugin entry points identified and covered (MPSCNN opt-in, slower). |

### Block D: GFX and SDMA via VFIO (phase 3 closed)

**Offline first:** `polaris_linux::gfx_sdma_firmware::prepare` selects and validates the eight Polaris10 GFX/SDMA firmware images, with `_2` fallback where applicable. `polaris_linux::dma_layout::DmaLayout` reserves aligned IOVA ranges and `polaris-dma` maps them through the IOMMU (live step 5b, tested on the RX 580 without GPU access). Offline tests use real files from `target/firmware/` and boundary cases. That preparation alone neither enables an engine nor submits a packet. Subsequently, GFX/SDMA microcode was loaded through the SMU from VRAM on the RX 580, and SDMA0 and GFX each executed a ring packet ([details](gfx-sdma-vfio.md)). SDMA1 then wrote from its ring, fences from all three engines reached VRAM, and the IH ring in host memory received `SDMA_TRAP` and `CP_EOP`, delivering them as MSI to VFIO (run `20261203-231226`). This met the minimal 3.6 criterion.

Run `20261204-022420` also passed doorbells, clear state, KIQ, and VMID 0 GART (stages H–K), closing phase 3. User compute queues (KCQ), VMID 1–15, and full GART belong to phase 5. See [GFX/SDMA via VFIO](gfx-sdma-vfio.md) and [phase 3](phase-3.md). Hardware tests run under VFIO from the live environment, with results on Ventoy.

## Decisions for the macOS driver

1. **Recovery for the only GPU:** real-GPU macOS tests boot from a separate OpenCore USB, with the internal EFI and SSH as recovery ([phase 6](phase-6.md)); engine reset is still needed before reuse. A second Polaris would reduce risk but does not block current Linux tests.
2. **Shader translator:** metal2vulkan selected; validate offline without changing the phase 6 DMA path.
3. **Metal ordering:** complete Metal 3 before extending the Metal 4 API, or add early API support with emulated functions.
