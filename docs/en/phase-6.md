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

The RX 580 is the machine's only GPU and there is no IOMMU (`AppleVTD = 0`). A bad MMIO or DMA access can hang the machine. Every write was tested from an OpenCore test USB, with the internal EFI as recovery and SSH from another computer.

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

## Running it

Boot from the test USB with `-amd_no_dgpu_accel polarispro_hw=1 polarispro_own=1 polarispro_sdma1_write=1`. If macOS stops responding, power off and boot from the internal EFI. Preflight is read-only.

Run **one** of these two write tests per boot, because both consume the engine's single write admission.

```sh
cd ~/Proyectos/PolarisPro
sudo bash kext/hw-own/install.sh install   # from the internal EFI
sudo bash kext/hw-own/install.sh batch     # engine batch

# or: preflight + Vulkan
b="$HOME/Proyectos/mesa-src/build-radv"
sudo bash kext/hw-own/install.sh preflight &&
sudo env POLARIS_VK_FILL_TEST=1 POLARIS_VK_SDMA1_TEST=1 \
  "$b/fill-app" "$b/src/amd/vulkan/libvulkan_radeon.dylib" sdma1
```

`batch` records the capture and each stage under `target/hw-own/diagnosticos/lote.*` (a root-only directory). From the internal EFI, `kext/hw-own/collect.sh` recovers logs from earlier boots.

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
