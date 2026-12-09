# Phase 6 — RADV on macOS

[Technical plan](plan.md) · [Roadmap](roadmap.md) · [Español](../es/fase-6.md)

**Status (2026-12-08): in progress.** RADV builds and loads on Darwin, and Vulkan transfers work with a software backend. On the real RX 580, macOS has run SDMA1 from a PolarisPro kext, including an experimental 4-byte `vkCmdFillBuffer`. There is not yet a usable Vulkan driver, rendering, or graphics acceleration.

## Software backend

| Milestone | Evidence |
|---|---|
| Build | `scripts/build-mesa.sh` builds RADV for Darwin x86_64 with a minimal Mesa patch and pinned libdrm headers. |
| Transport | `polaris-drm` implements the DRM/amdgpu interface RADV uses on top of the ABI 2 `IOUserClient` in `PolarisProUC`. |
| Transfers | `fill-app` passed 16/16 iterations with fills, reset, a binary semaphore, `VkFence`, `vkCmdCopyBuffer`, and buffer ↔ linear-image copies. |

The test device identifies as a CPU and only appears with `POLARIS_VK_FILL_TEST=1` and the application name `PolarisPro fill test`. It is not installed in the system loader or advertised as an RX 580.

## Real GPU from macOS

The RX 580 is the machine’s only GPU. AppleVTD is not active in the normal boot; a USB lab boot assigned a per-device mapper to `1002:67df`, but DMA isolation remains unverified. A bad MMIO or DMA access can hang the machine. Every write was tested from an OpenCore test USB, with the internal EFI as recovery and SSH from another computer.

| Step | Kext | Result |
|---|---|---|
| Read-only probe | `PolarisProHW` (`polarispro_hw=1`) | Reads BAR5 alongside Apple's drivers without displacing them. |
| Temporary write | `PolarisProHW` (`polarispro_hw=2`) | SDMA1 wrote `0xDEADBEEF` to VRAM in 10 µs; the window was restored. |
| Claim | `PolarisProOwn` (`polarispro_own=1`) | Takes all five Apple match categories. With no `IOFramebuffer`, WindowServer uses a virtual framebuffer and SSH remains available. |
| Engine batch | `PolarisProOwn` 0.3.0 | Preflight, a control write, and 65/65 4 KiB fills passed, with both sentinels intact and the ring still working after wrapping. |
| Vulkan → SDMA1 | `PolarisProOwn` 0.4.0 + `polaris-drm` | 4-byte `vkCmdFillBuffer`: SDMA1 wrote `0xa51937c2` to VRAM; the application verified the Vulkan fence and neighboring words. |

### Limits of this path

- One 4-byte fill per boot, in a lab mode. There is no CPU fallback.
- The result is copied from VRAM into the application's shared buffer. VRAM-resident Vulkan buffers are not implemented yet.
- The engine is admitted once per boot and is not restarted after `stop`, a timeout, or bad data.
- Without an `IOFramebuffer` there is no display output. The test boot is for SSH work, not desktop use.

## Passive diagnostics

The published build rejects preflight and write requests before mapping BARs: a stalled PCIe read under arbitration can block power management and teardown. Use `bash kext/hw-own/collect.sh`; do not enable the legacy probes with boot arguments.

The historical 0.5.0 binary passed read-only preflight on the RX 580 (`stage=0x5`, `error=0x0`), without DMA or reset. The 4 KiB VRAM-to-VRAM copy and discard tests remain offline.

The RX 580 does not advertise FLR. The bus reset tested with VFIO cleared POST and required reinitialization; the Linux engine-reset test stalled SDMA0, not SDMA1 on macOS ([phase 5](phase-5.md)). Before write tests, verify the reset scope across the bridge and its other devices and confirm DMA quiescence before releasing the window. This batch does not reset the device. The lab boot’s `IOPower` tree shows both the RX 580 and `HDAU@0,1` (HDMI/DP audio) under `IOPP` at `NPE3@2`, so a bus reset at that bridge must not be treated as graphics-function-only. A fence and ring drain verify the submission, not safe handoff: the FFI reports DMA as unconfirmed once the engine has started, even if a stop was requested without a timeout.

## AppleVTD and driver ownership

With `DisableIoMapper=false`, macOS brought up AppleVTD but did not assign a per-device mapper to the graphics function. Adding only `pci-dev-mapper=1002:67df` made `display@0` publish `AppleVTDDeviceMapper` with `iommu-selection=0x03`. No host-memory transaction or DMA isolation was tested.

In the loaded macOS 25G342 binaries, `AMDRadeonX4000` creates an `IODMACommand` with its provider’s mapper. `AMD9500Controller` keeps the interrupt buffer’s DMA command in the interrupt manager until teardown. That is a model for keeping writeback with the engine owner, not proof that a fence or a cleanup return establishes DMA quiescence. The [standalone mapping probe](../../kext/dma-map-probe/README.md) is disabled: VT-d domain removal or relocation still needs coordination. The [discard test](sdma1-discard-test.md) remains offline.

## Exit criteria

Phase 6 closes when all of the following pass on the physical RX 580 under macOS:

- Vulkan completes multiple fill and copy submissions on VRAM-resident buffers, and SDMA1 executes verified work again after a demonstrated recovery.
- A compute shader submitted from Vulkan through MEC/KCQ produces the expected output.
- `vulkaninfo` identifies the RX 580, and selected dEQP-VK copy and basic compute cases pass. Record the exact cases and results; this is not full Vulkan conformance.

Ray query and descriptor buffers move to phase 7. Rendering and display output are not phase 6 exit criteria.

## Next

1. An SDMA1 session with several Vulkan submissions, dedicated VRAM regions, and larger ranges.
2. VRAM management for application buffers, without the intermediate copy.
3. Confirmed engine recovery and reset before allowing another use.
4. Then GFX/compute, optimal-tiling images, and dEQP-VK.
