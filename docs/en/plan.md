# PolarisPro — technical plan

[Home](../../README.md) · [Execution roadmap](roadmap.md)

Rust Polaris (RX 580) driver for macOS — Metal 3 target, Metal 4 goal.

Machine: X79 / Xeon E5-2650 v2 (no AVX2) · Sapphire Nitro+ RX 580 8 GB `1002:67df` rev `e7` · macOS Tahoe 26.7.3 (25G342) with Monterey Polaris support via OCLP + AMFIPass + Lilu.

Sources: Linux `torvalds/linux` @ `693c2e0` (partial `drivers/gpu/drm/amd` checkout), Mesa `main` (`src/amd/vulkan/radv_physical_device.c`), Apple *Metal Feature Set Tables* (October 23, 2026), and tests on this machine ([`research/probes/`](../../research/probes/): `fam4`, `m4b`, `gsf.txt` disassembly). The source plan was recorded December 2, 2026 (revision 2: minimum Metal 3, ideally Metal 4); this date identifies the research, not a delivery deadline.

## 1. What determines “Metal 3” and “Metal 4” on macOS (measured here)

`supportsFamily:` does not query capabilities. Metal.framework assembles the family list in `getSupportedFamilies(MTLDeviceFeatureProfile)` from the single `featureProfile` number supplied by the driver. The function was disassembled on Tahoe 26.7.3 and each profile tested by forcing it with lldb (`fam4`):

| `featureProfile` | Exposed families | Used by |
|---|---|---|
| `0x2711` (10001) | Common1–3, Mac1–2 | Polaris Bronze, both Monterey **and** Tahoe |
| `0x2712` (10002) | Above + **Metal3** (5001) | Vega, Navi |
| `0x4e22` | Apple1–8, Common1–3, **Metal3 + Metal4** | Apple-like profile |
| `0x7534`–`0x7536` | Apple1–8/9, Common1–3, **Metal3 + Metal4** | Apple Silicon |

**No Mac-type profile (`0x271x`) includes Metal4.** Apple's tables confirm that the “Metal 4 programming model is available starting with Apple7.”

What **does** exist on Intel:
- The x86_64 Metal.framework contains the full Metal 4 API (`MTL4CommandQueue`, `MTL4CommandAllocator`, `MTL4ArgumentTable`, `MTL4Compiler`, tensors, counter heaps…). With Metal4 forced, the `_MTLDevice` base class returns `nil` for every constructor (`m4b`). **The driver plugin must implement the Metal 4 objects.**
- Native Tahoe AMD drivers (`AMDMTLBronzeDriver` 7.1.8 and `AMDRadeonX6000MTLDriver` in the cryptex) already contain `newMTL4CommandQueue`, `newCommandAllocator`, `newArgumentTableWithDescriptor:`, `newCompilerWithDescriptor:`, `newTensorWithDescriptor:`, and `newCounterHeapWithDescriptor:` although they never advertise the family. They provide a reference for mapping Metal 4 onto AMD hardware.

Consequences:
- **Metal 3:** report `0x2712` as Vega and Navi do, provided the required functionality is implemented.
- **Metal 4:** implement the plugin API **and** arrange for the framework to advertise family 5002. The preferred proposal is to report `0x2712` and add 5002 through an in-memory `getSupportedFamilies` hook in the plugin loaded into each Metal process, as in the tested Metal 3 shim, without altering the system disk. Alternative: report an Apple profile (`0x4e22`/`0x7534`), which exposes Metal4 without the hook but also advertises Apple1–8. That would require emulating Apple tile-based (TBDR) features—tile shaders, imageblocks, programmable blending, memoryless, raster order groups, ASTC/ETC/PVRTC textures—and could make apps take Apple Silicon paths.

## 2. Requirements and coverage on Polaris (GFX8)

Polaris has no hardware ray tracing or mesh shaders. RADV capabilities below come from current Mesa source.

| Feature | Family | RADV on GFX8 | Proposed implementation |
|---|---|---|---|
| Argument buffers tier 2, residency sets, heaps, IO command queue | Metal 3 | descriptor indexing, `descriptorBuffer`, `bufferDeviceAddress`: yes | Direct over Vulkan |
| **Mesh/object shaders** | Metal 3 | `meshShader` only GFX10.3+ | **Compute emulation:** object + mesh pass writes vertices/indices followed by `DrawIndirect`, as in Tahoe Bronze (`MeshShaderEmulationData`) |
| **Ray tracing** (acceleration structures, intersections in compute/render) | Metal 3 | `emulate_rt` builds/traverses BVH in software on GPUs without RT (used by RX 570 games) | `emulate_rt` plus translate MSL `intersector`/`acceleration_structure` to Vulkan ray query |
| Function pointers, visible functions, dynamic libraries | Metal 3 | No generic indirect calls | Pipeline-link-time known functions → ID `switch` in translator |
| Float32 atomics | Metal 3 | `shaderBufferFloat32AtomicAdd` only GFX11+ | CAS loop in translator |
| int64, int8, fp16 | Metal 3 | int64/int8 yes; fp16 disabled for GFX8 performance | Enable fp16 or promote to fp32 |
| Spatial/temporal MetalFX | Metal 3 | — | Apple shaders on Metal; already work with current Bronze 12.5 |
| Decoupled command allocators, queues/buffers, barriers | Metal 4 | `VkCommandPool`, `vkCmdPipelineBarrier2`, timeline semaphores | Near-direct mapping |
| Argument tables | Metal 4 | `descriptorBuffer` | Tables as descriptor buffers |
| `MTL4Compiler`, pipeline datasets, flexible render pipeline state | Metal 4 | Pipeline libraries | Background compilation and cache |
| Sparse placement buffers/textures | Metal 4 (Apple8) | `sparseResidency*` when kernel advertises `has_sparse` | New kext: GMC 8 VM, 64 KiB pages |
| Tensors + `MTL4MachineLearningCommandEncoder` | Metal 4 | `cooperativeMatrix` only GFX11+ | Encoder uses Apple MPSGraph (§2b), not the driver |
| Shader TensorOps (`matmul2d`, `conv2d` from MetalPerformancePrimitives) | Metal 4 | — | Translator implements `__tensorops_impl_*`, with Tensile gfx803 tiling (§2b) |
| Counter heaps | Metal 4 | Timestamps and pipeline statistics | Direct |

## 2b. ML: Metal 4 driver requirements and ROCm reuse

### Intel Metal 4 ML path (Tahoe 26.7.3 Metal.framework disassembly)

- `-[_MTL4Compiler newMachineLearningPipelineStateWithDescriptor:error:]` reads the library function, creates `MPSGraphDevice` with our `MTLDevice`, and compiles the network with **MPSGraph** (`_MTLNewMPSGraphCompilationDescriptor`, `executableWithDeviceSelection:`).
- `-[_MTL4MachineLearningCommandEncoder encodeToCommandQueue:]` runs the executable using `runAsyncWithMTLCommandQueue:inputsArray:resultsArray:executionDescriptor:` and synchronizes through `waitForEvent:value:` and `signalEvent:atExecutionEvent:value:`.
- **The driver never receives the network.** MPSGraph turns it into ordinary Metal compute kernels. The driver must provide fast compute, `MTLTensor` (`newTensorWithDescriptor:`, `mtlTensorFromGpuResourceID:`), shared events, and heaps.

### Measured performance (RX 580, Monterey Bronze, December 2, 2026; [`research/probes/`](../../research/probes/))

The first measurement (**1.48 TFLOPS, “24%”**) was **invalid**: it included `MPSGraph.run` CPU time and used `Shared` buffers, which on a discrete GPU reside in system RAM and cross PCIe. Repeated with VRAM buffers, wall time over multiple queued runs, and CPU-verified output:

| fp32 GEMM (verified output) | N=2048 | N=4096 | N=8192 |
|---|---:|---:|---:|
| `MPSMatrixMultiplication` | 2.95 | 2.87 | **1.98** TFLOPS |
| MPSGraph `matmul` | 2.70 | 2.96 | **2.19** TFLOPS |
| Custom Metal GEMM, 128×128 LDS tiles (`g8.m`) | 2.97 | 3.39 | **3.51** TFLOPS |

- Sustained **scalar FMA** (16 independent chains per thread): **5.8 TFLOPS** (`pk4.m`). Theoretical peak: 36 CU × 64 × 2 × 1411 MHz = **6.5 TFLOPS**.
- A `float4` test claimed “16 TFLOPS,” physically impossible: the compiler optimized away the loop. It is not valid data.
- Measured VRAM copy bandwidth: **185 GB/s** (`bw.m`; theoretical 256 GB/s).
- `ioreg` reports 1411 MHz core under load (the core counter always shows 1411; see PowerPlay note).

**MPS is not at 24%:** about 45% of theoretical peak (≈50% of measured ceiling) at medium sizes, dropping to 30% at N=8192. A simple LDS GEMM beats it by 15–75% depending on size.

### Potential of Tensile / tuned Polaris GEMM

No published rocBLAS SGEMM gfx803 benchmark with a number was found. On the noncomparable BC-250 (PS5 RDNA2 GPU, measured 4.74 TFLOPS ceiling), rocBLAS reaches 4.59 TFLOPS or 97% (`akandr/bc250-rocm`). CLBlast/rocBLAS on GCN Vega 64 and Fury are around 50–70%. An **estimate**, not a demonstrated RX 580 result, for Tensile gfx803 is **3.5–4.5 TFLOPS fp32 (55–70% of peak)**; **70–80% (4.3–4.9 TFLOPS)** may be possible but remains unproven on Polaris. Measure it before claiming it. Plausible gains over MPS are ~1.2–1.5× at medium sizes and ~2× for large matrices, **not** 3× based on the invalid 1.48 TFLOPS figure. Polaris fp16 has no packed throughput advantage (1:1 with fp32); it saves memory and bandwidth, not double arithmetic throughput.

### MPS plugin discovery (verified)

There is no registration or Info.plist: MPS queries methods on `MTLDevice`. An injected method on `BronzeMtlDevice` (`fakeplug.m`) confirmed:
- **GEMM:** `respondsToSelector:` for `newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:resultColumns:interiorColumns:alpha:beta:`; MPS invokes it and then calls `encodeToCommandBuffer:encoder:options:batchSize:resultRows:resultColumns:interiorColumns:alpha:beta:A:aInfo:B:bInfo:C:cInfo:predicationBuffer:predicationOffset:` (optionally with `transA:transB:`). MPS log changes from `Internal Matrix Multiply` to **`Plugin Matrix Multiply`**.
- **Convolution:** analogous `newCNNConvolutionWithDescriptor:convolutionData:` and `encode…ToCommandBuffer:…pluginOptions:…` selectors (from Navi driver).
- **Condition:** device `name` must contain **“AMD”** or **“Intel.”** With “Radeon RX 580,” “Polaris Rust,” “NVIDIA…,” or “Apple M1,” MPS does not query the plugin (three stable tests). The driver needs an “AMD …” name.
- `MPS_ALLOW_ALL_PLUGINS`, `MPS_ENABLE_GEMM_PLUGIN`, `MPS_DISABLE_ALL_PLUGINS`, and `MPS_LOG_INFO=1` exist in MPSCore; the last reveals the selected path.

Thus the MPS plugin **does not require the complete new driver**: it can run now over Bronze by injecting the method from a dylib. See [the implemented plugin](polaris-mps.md) and [PyTorch tests](pytorch.md).

### ROCm material

Apple's Navi `AMDRadeonX6000MTLDriver` includes `GFX10_MPSPlugin`, `MPSExternalMatrixMultiplication`, `MPSExternalCNNConvolution`, `MPSExternalNDArrayConvolution2D`, `MPSExternalNDArrayBinary`, and embedded ROCm Tensile (`TensileMac`, `ContractionProblem`, `GEMM_F32F32`, `ampc/MachineLearning/TensileMac`). AMD has already used ROCm code in a macOS Metal driver. Polaris Bronze has `setupMPSFunctionTable:` but neither an MPS plugin nor Tensile, so Polaris MPS uses generic Apple kernels.

| ROCm component | Contribution | gfx803 status | Intended use |
|---|---|---|---|
| **Tensile** (GEMM generator) | GCN assembly kernels and shape-selection logic | `r9nano` gfx803 logic remains in `ROCm/rocm-libraries`: `rocblas/library/src/blas3/Tensile/Logic/asm_full/r9nano/` (SGEMM/DGEMM, four layouts) | Generate gfx803 kernels once on Linux, embed binaries in MPS plugin; implement `MPSExternalMatrixMultiplication` and MPSGraph `matmul` |
| **MIOpen** | Direct, GEMM/im2col, Winograd convolution, BN/pooling/activations | fp16-dot Winograd for gfx9+; gfx8 has direct OpenCL/HIP and older ASM solvers. **Schaka/rocm-gfx803** fork (ROCm 10.x, RX 470) patches Tensile/MIOpen/MIGraphX and reports 27/27 fp16 GEMM/conv sweeps | `MPSExternalCNNConvolution` / `NDArrayConvolution2D` kernels |
| **rocBLAS / hipBLASLt** | BLAS API over Tensile | Same as Tensile | Solution-selection reference only |
| **Composable Kernel** | Kernel templates | No gfx803 | Not useful |
| **ROCr/HSA, KFD, CLR** | Compute runtime | AMD removed gfx803 in ROCm 6; ROCm 7+ rejects it. ROCm gfx8 also **requires PCIe atomics**, probably absent on this Ivy Bridge-EP PCIe 3.0 X79 | **Do not port.** Metal driver provides the runtime |

These Tensile/MIOpen kernels are GCN assembly or HIP/OpenCL compiled by LLVM for `gfx803`. RADV/ACO shader translation does not produce them, but the new driver could **load precompiled gfx803 HSA code objects directly** if the kext/winsys can submit PM4 dispatches and descriptors.

### ML work sequence

1. **Functional Metal 4 base:** `MTLTensor`, events, heaps. The ML encoder/MPSGraph can use Apple's generic kernels (~2–3 TFLOPS GEMM measured here).
2. **Shader TensorOps:** translate MetalPerformancePrimitives `matmul2d`/`conv2d` (`__tensorops_impl_*`) to tiled LDS GEMM based on Tensile `r9nano` logic.
3. **Polaris MPS plugin**, initially on current Bronze via dylib and `newMatrixMultiplicationWithTransposeLeft:…`: (a) tuned MSL GEMM (`g8.m`: 3.5 TFLOPS at N=8192 vs MPS 2.0); (b) Tensile gfx803 assembly once the new driver can load GCN object code (Bronze cannot); (c) MIOpen gfx8 convolution solvers through `newCNNConvolutionWithDescriptor:convolutionData:`.
4. Measure rocBLAS SGEMM on this RX 580 in Linux live using Schaka's fork, **if PCIe atomics permit it**, to compare Tensile with (a) before investing in (b).
5. Profile a real app: which MPS operations it calls and how much frame time is GEMM/convolution (`MPS_LOG_INFO=1`) before promising gains.

**DaVinci Resolve is not installed or verified on this machine.** Resolve uses its own Metal kernels for temporal/spatial denoising, not MPS GEMM; an MPS plugin will not accelerate that path. AI features (Magic Mask, Super Scale, Depth Map) typically use Core ML on macOS and may reach MPS; only if GEMM/convolution dominate might the table's ~1.2–2× gains apply. Denoising depends on overall driver shader, memory and clock efficiency. Do **not** promise “stuttering to real-time”; install and measure frame time with/without plugin and inspect `MPS_LOG_INFO=1` first.

## 3. Architecture

```text
App / WindowServer / Core Image / MPS / MetalFX
   │ Metal.framework (Metal 3 + Metal 4 APIs)
   ▼
PolarisMTL.bundle (/Library/GPUBundles)           ← Rust (objc2) + thin ObjC layer
   • Metal 3 and MTL4 objects (queue, allocator, argument tables, compiler…)
   • getSupportedFamilies hook: 0x2712 + 5002
   • emulation: mesh via compute, function pointers via switch, float atomics via CAS
   │ shaders: AIR (LLVM bitcode) → SPIR-V → NIR → ACO → GCN3 ISA (gfx803)
   ▼
Mesa RADV (reused C) + XNU winsys                 ← shim over IOUserClient
   │ IOUserClient (amdgpu-like ABI: GEM, CS, VM, CTX, INFO)
   ▼
Rust kexts (+ IOKit C++ shim):
   PolarisGPU   — PCI, AtomBIOS, GMC 8.1, IH, SMU7/PowerPlay, CP GFX8, SDMA3, VM, sparse
   PolarisFB    — IOFramebuffer on DCE 11.2 (EDID, modes, vblank, cursor)
   PolarisAccel — IOAccelerator/IOSurface for WindowServer
   ▼
RX 580 (linux-firmware/amdgpu firmware)
```

Rust covers the Polaris10-focused amdgpu rewrite, most Metal 3/4 plugin work, and winsys. Reused components: RADV + ACO (C/C++, MIT) and an AIR→SPIR-V translator (§6). Target Ivy Bridge (`-C target-cpu=ivybridge`, `-march=ivybridge`); Tahoe's native Bronze cannot run here because of ~2950 AVX2/FMA instructions. Related projects: **NullMoth** (NVIDIA Turing+, Metal 3 RT/mesh with plugin → AIR→SPIR-V → Mesa NVK → kexts), **ArcMTL** (Intel Xe-LPG / ANV, `anv_xnu_drm_shim.c` as winsys model), **drm/asahi** (production Linux Rust GPU driver).

### Licensing

- amdgpu, PowerPlay, DC, TTM: MIT/X11 (checked in `vi.c`, `gfx_v8_0.c`, `smu7_hwmgr.c`); Mesa: MIT.
- Original PolarisPro code is **GPL-3.0-only**; modification/redistribution follows [LICENSE.md](../../LICENSE.md). Retain AMD/Mesa/ROCm MIT/X11 notices in derived files.
- metal2vulkan offers `GPL-2.0-or-later OR LGPL-3.0-or-later`. The smoke test uses an external tool; review dependency licenses and distribution obligations before integrating its runtime.
- NullMoth: PolyForm Noncommercial, **study only; do not copy code**.

## 4. Linux hardware map (kernel side)

| Block | Version | amdgpu source |
|---|---|---|
| ASIC | `CHIP_POLARIS10` (VI); rev `e7` ⇒ `ASICID_IS_P20` (kicker) | `vi.c`, `amdgpu_drv.c:2082`, `amdgpu.h:550` |
| GFX | 8.0 (gfx803), 36 CU, CP ME/PFP/CE/MEC/MEC2/RLC | `gfx_v8_0.c` |
| Memory | GMC 8.1 (VRAM, GART, 16 VM contexts) | `gmc_v8_0.c` |
| Interrupts | OSS 3.0 | `tonga_ih.c` |
| DMA | SDMA 3.0 ×2 | `sdma_v3_0.c` |
| Power | SMU 7.1.3 | `pm/powerplay/hwmgr/smu7_*`, `smumgr/polaris10_smumgr.c` |
| Display | DCE 11.2 | `display/dc/dce112`, `dce110`, `dce`, `core`, `link`, `bios` |
| Video | UVD 6.3, VCE 3.4 | `uvd_v6_0.c`, `vce_v3_0.c` |

Redistributable `linux-firmware/amdgpu`: `polaris10_k_smc.bin`, `polaris10_{ce,pfp,me,mec,mec2,rlc}.bin`, `polaris10_sdma{,1}.bin`, `polaris10_uvd.bin`, `polaris10_vce.bin`.

Measured Linux `.c`/`.h` source size:

| Part | Files | Lines | Approach |
|---|---:|---:|---|
| amdgpu core (device, BO, VM, GART, ring, IH, fence, CS, ucode, AtomBIOS) | 21 | ~32,500 | Narrow to one ASIC |
| VI/Polaris IP | 7 | ~15,600 | Yes (UVD/VCE last) |
| PowerPlay smu7 + polaris10 | 11 | ~15,600 | Yes |
| Display DC | 157 | ~94,500 | DCE 11.2 only, perhaps 25% |
| Register headers | 18 | ~104,800 | **Generate** |
| TTM + scheduler | 22 | ~10,800 | Replace with simpler manager |

Single-ASIC Rust kernel scope estimate: **25–40k lines** (code-size estimate, not a schedule).

## 5. Single-GPU development

With the RX 580 as the only card, a panic loses display output; the new kext cannot share the device with Apple's kexts.
1. **Portable core:** `no_std` hardware crate with platform traits (MMIO, DMA, IRQ, clock, logs), tested first in **Linux userspace VFIO** from live USB and compared register-by-register with amdgpu, then moved into the kext. VFIO isolation reduces process-level risk but does not guarantee the whole machine survives a PCIe fault.
2. **Second test Polaris** (recommended): used RX 560/570/580, with the main RX 580 on Apple's driver and test card hidden from AMD kexts using `DeviceProperties`.

## 6. Shader translator: metal2vulkan

[steelbrain’s metal2vulkan](https://github.com/steelbrain/metal2vulkan) is the chosen AIR/metallib → SPIR-V translator. The first milestone is offline translation, without wiring the runtime into the driver. The current revision is written in Rust and requires a Vulkan profile with `bufferDeviceAddress` and `shaderInt64`; a reference profile does not establish PolarisPro support.

**Offline smoke test on macOS x86_64:** metal2vulkan `d7c5030` translated the `increment` kernel from AIR and metallib into identical SPIR-V using a Lavapipe reference profile. `spirv-val` passed and lavapipe verified 64/64 increments for each input, including a run compiled in MSL 4.0 mode. Neither RADV nor the RX 580 was used. Reproduce with `bash scripts/metal2vulkan-smoke.sh /path/to/checkout` after building the upstream CLI.

## 7. Phases (dependency and acceptance criteria, **not schedules**)

Each phase has a measurable completion criterion. Plugin phase 1 can proceed alongside kernel phases 2–6; they converge in phase 7. Status below distinguishes tested slices from the full criterion; see [execution roadmap](roadmap.md) and the corresponding `phase-N.md` reports for current hardware evidence.

### Phase 0 — Tools (load criterion met; ABI/rollback still open)
- **Done:** `crates/polaris-pro-core` (`no_std`, no `alloc`): MMIO, DMA, clock, interrupt and logging contracts; bounded/aligned register window tested with in-memory adapter. `polaris-mps` remains a separate crate. Host `cargo test -p polaris-pro-core` alone does not test a kext or GPU access.
- Nightly Rust with `rust-src` for `-Z build-std=core` once a verified kernel target exists. Apple's x86_64 compiler warns that disabling SSE2 with `-C target-feature=-sse2` breaks the ABI; do not treat this flag as a solution or link kernel code until target/ABI and disassembly are validated.
- `kext/lab-probe/build.sh` links Rust to an `IOService` class without an IOKit personality and builds `KEXTBUNDLE x86_64` with `_kmod_info`; `kmutil libraries` finds iokit/libkern in Tahoe BootKC. The initial build-only status in the source plan has since advanced: `PolarisProLabLoad` loaded, ran `abi=0x42661948 selftest=0`, and unloaded without claiming GPU ([roadmap](roadmap.md)). That proves the load criterion, **not** a complete ABI strategy for future paths. Review nontrivial Rust ABI/instructions, signing and recovery before claiming hardware. Do not create empty `polaris-vfio`, `polaris-kext`, `polaris-mtl`, or `regs-gen` crates to imply progress.

### Phase 1 — Metal 3/4 plugin with fake backend
- Skeleton in `/Library/GPUBundles`, `featureProfile 0x2712`, hook adding 5002; CPU-memory MTL4 objects; lldb investigation of `MPSCore` discovery (`GFX10_MPSPlugin` on Navi).
- **Acceptance:** app reports `supportsFamily(.metal3)` and `(.metal4)`, instantiates MTL4 queue, allocator, command buffer, argument table, compiler with our classes. These tests do **not** prove real GPU implementation. See [phase 1](phase-1.md).

### Phase 2 — Registers and VBIOS
- Generate Rust modules from `asic_reg/{gca/gfx_8_0,gmc/gmc_8_1,smu/smu_7_1_3,dce/dce_11_2,oss/oss_3_0}`; Rust AtomBIOS parser.
- **Acceptance:** real-ROM PowerPlay, VRAM, and connector tables match Linux. See [phase 2](phase-2.md).

### Phase 3 — GPU bring-up (VFIO first)
- Reset → AtomBIOS → GMC 8.1 → IH → SMU (`polaris10_k_smc.bin`) → CP GFX8 → SDMA3.
- **Criterion:** GFX and SDMA `WRITE_DATA` + fence with interrupt, first in VFIO, then kext integration. The VFIO hardware phase was **closed** in `20261204-022420` with stages A–K; do not mistake that for macOS kext claiming/testing the GPU. See [phase 3](phase-3.md).

### Phase 4 — PowerPlay (closed on VFIO hardware)
- VBIOS sclk/mclk DPM levels, fan and temperature; change states under sustained shader load without hangs.
- **Observed:** one hour SDMA+DPM, then 10 minutes of shaders on all 36 CUs while visiting DPM levels; max 59 °C. Closed in `20261205-001519` ([phase 4](phase-4.md)). SDMA stress alone is not shader stress.

### Phase 5 — Memory, per-process VM and sparse (closed)
- Buffer manager, per-process VM, sparse 64 KiB page mapping, `IOUserClient` with amdgpu-like ABI.
- **Current hardware slice:** real buffers, sparse remapping and VMID1/VMID2 address/data isolation passed on the RX 580 (`20261206-032538`). S checked 131,072 dwords, four fence pairs, 16 preserved VMID2-buffer PTEs and `fault=0`. T (VMID 1–15), U (user KCQ), V (VMID2 TLB) and W (two concurrent KCQs) **passed on hardware**; the full batch was green in `20261207-051234`. X (VM faults and non-resident-page recovery) passed in `20261207-160502`. **Closed** on 2026-12-07: the `IOUserClient` (amdgpu-like ABI, software backend) passed its macOS test ([phase 5](phase-5.md)); real-GPU work continues in [phase 6](phase-6.md).
- **Criterion:** userspace reads a buffer filled by SDMA and sparse pages can be mapped/unmapped live.
- **Proposed macOS driver work:** native PCIe Resizable BAR. The test RX 580 advertises BAR0 sizes 256 MB–8 GB (Linux capability 0x200) but still uses 256 MB. There is no resizing code or bridge test; keep original aperture fallback and safe recovery.
- **Proposed tools:** SwiftUI installation/diagnostics/recovery app, basic denoising, adaptive studio denoising and local GPU eye-contact correction. These are neither implemented nor benchmarked.

### Phase 6 — RADV on macOS

- **Validated baseline:** RADV builds and loads on Darwin x86_64. ABI 2 and `fill-app` passed live with CPU fills, exact readback and `VkFence`. The opt-in test device identifies as a CPU.
- **Software milestone: transfers and synchronization.** Multiple fills and command buffers, reset and reuse, a binary semaphore and a fence. The local probe checks ordering, consumption and rejection of unsatisfied dependencies. Completion requires one [`fill-app`](../../mesa/README.md#aplicación-vulkan-de-relleno) run with the kext loaded: 16 iterations with exact readback and untouched sentinels.
- **Real RX 580 (in progress, [phase 6](phase-6.md)):** historical write tests ran from a test USB with the internal EFI as recovery. `PolarisProOwn` claims the card, SDMA1 passed 65/65 verified 4 KiB fills, and an experimental 4-byte `vkCmdFillBuffer` reached VRAM through SDMA1. It is a one-shot lab path with an intermediate copy, not a VRAM-resident buffer or acceleration.
- **Next:** several submissions with VRAM-resident buffers and confirmed engine recovery; then GFX/compute, optimal tiling and dEQP-VK before advertising capabilities. System loader, timeline semaphores and rendering remain out of scope.

### Phase 7 — Real plugin through Metal 3
1. Render, compute, blit, IOSurface, translator.
2. Argument buffers tier 2, residency sets, heaps, IO command queue.
3. Ray tracing over emulated ray query.
4. Compute-emulated mesh/object shaders.
5. Function pointers and dynamic libraries.
6. CAS-based float atomics.

**Metal 3 criterion:** mesh, RT, function-pointer, argument-buffer, MetalFX and IO-queue probes return **correct results** (not merely a family label), without `MTLCompilerService` crashing.

### Phase 8 — Metal 4
- MTL4 queue/allocator/command buffer over command pools and timeline semaphores; explicit barriers; descriptor-buffer argument tables; asynchronous `MTL4Compiler` with pipeline datasets; counter heaps; sparse placement; `MTLTensor` and events for the MPSGraph-backed ML encoder; TensorOps and MSL 4 translator support.
- Polaris MPS plugin with Tensile gfx803 GEMM and MIOpen convolutions as gfx803 object code (§2b).
- **Criterion:** Apple's Metal 4 samples (WWDC25 “Discover Metal 4”) produce correct output.

### Phase 9 — Display and desktop
- `PolarisFB` (DCE 11.2) + `PolarisAccel`; exclude `IONDRVSupport` as NullMoth does.
- **Criterion:** WindowServer GPU composition at 1920×1080, 60 Hz on LE22H160.

### Phase 10 — Sleep/wake, UVD/VCE → VideoToolbox, multiple monitors

## 8. Expectations

- **Complete Metal 3:** technically plausible with slow but correct mesh and RT emulation, not yet achieved.
- **Metal 4:** API is largely a programming model expressible through Vulkan; Apple runs the ML encoder through MPSGraph, but performance depends on compute and a ROCm-kernel MPS plugin. Family 5002 needs a hook for Mac profiles.
- **Performance:** likely below Apple's driver during development; software RT/mesh are much slower than native hardware.
- **Scope:** NullMoth-like kernel/plugin/translator **plus** a Rust kernel rewrite. Intermediate deliverables include PowerPlay (phase 4) and native Vulkan (phase 6); this is not a delivery forecast.

## 9. Risks

| Risk | Mitigation |
|---|---|
| Only GPU: panic loses display | Second Polaris, SSH, `keepsyms=1 debug=0x100`, VFIO tests before kext |
| Metal.framework changes `getSupportedFamilies` | Hook by symbol, not offset; rerun `fam4` per macOS build |
| WindowServer plugin signing | AMFIPass active (`-amfipassbeta`); NullMoth uses `amfi=0x80` |
| IOKit C++ version changes | Minimal C++ shim, Rust behind `extern "C"` |
| Kernel FP/SIMD restrictions | Validated no-SSE target/ABI, not an unsafe `-sse2` flag; Linux PowerPlay already uses fixed point |
| Apps assume Apple Silicon on seeing Metal4 | Retain Mac `0x2712` profile without advertising Apple families |

## 10. Open decisions

1. Acquire a second Polaris for testing?
2. Complete Metal 3 before Metal 4, or early Metal 4 API (phase 1) followed by emulated Metal 3 functions?
