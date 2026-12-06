# polaris-mps — MPS plugin for Polaris

[Home](../../README.md) · [Technical plan](plan.md) · [PyTorch tests](pytorch.md)

`libpolaris_mps.dylib` accelerates `MPSMatrixMultiplication` and MPSGraph `matmul` on AMD Polaris cards (RX 470/480/570/580/590) using the existing Metal Bronze driver. It does not alter the system; it loads per process.

## How it works

MetalPerformanceShaders uses driver kernels when `MTLDevice` (1) responds to `newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:resultColumns:interiorColumns:alpha:beta:` and (2) has “AMD” (or “Intel”) in its name. Polaris Bronze lacks the method. The library installs it on `MTLIOAccelDevice` (the superclass of `BronzeMtlDevice`) at load time and acts only on `BronzeMtlDevice`. MPS creates `PolarisMPSGemm` and calls `encodeToCommandBuffer:encoder:options:batchSize:resultRows:resultColumns:interiorColumns:alpha:beta:A:aInfo:B:bInfo:C:cInfo:predicationBuffer:predicationOffset:`. Each `*Info` is `{offset, rowBytes, matrixBytes, dataType}`.

Returning zero tells MPS to use the plugin result (`MPS_LOG_INFO=1`: `Plugin Matrix Multiply`); a nonzero return makes MPS use its own `Internal Matrix Multiply` kernel. The plugin declines non-float32 types, predication, offsets not aligned to four bytes, and sizes where MPS wins (see policy below).

`crates/polaris-mps/src/gemm.metal` uses 128×128 threadgroup tiles, 256 threads with 8×8 outputs each, K blocks of 8 through LDS, four A/B-transpose variants, batching, offsets, padded `rowBytes`, `alpha`, and `beta`.

## Use

```sh
./scripts/build.sh
./target/release/polaris-run <program> [args...]
# or
DYLD_INSERT_LIBRARIES=$PWD/target/release/libpolaris_mps.dylib <program>
```

| Variable | Effect |
|---|---|
| `POLARIS_MPS_LOG=1` | Log each GEMM and whether PolarisPro or MPS handled it |
| `POLARIS_MPS_DISABLE=1` | Do not install the plugin |
| `POLARIS_MPS_MIN_DIM=<n>` | PolarisPro when min(M,N,K) ≥ n (0 forces it) |
| `POLARIS_MPS_CONV=0` | Turn off MPSGraph/NDArray 2D convolution. Default is enabled only for 3×3 stride-1 with C and K ≥ 128 (Winograd) where it ties or wins; Apple handles the rest |
| `POLARIS_MPS_CONV_ALL=1` | Also use implicit GEMM for other convolutions (loses to Apple; measurement only) |
| `POLARIS_MPS_CNN=1` | Enable experimental `MPSCNNConvolution` (ties on large 3×3, loses on small ones); sets `MPS_ALLOW_ALL_PLUGINS=1`. Apple handles it by default |
| `POLARIS_MPS_WINO_ALL=1` | Use Winograd even when C or K < 128, or K·C > 65536 |
| `POLARIS_MPS_WCACHE=0` | Disable transformed-weight cache |
| `MPS_LOG_INFO=1` | Apple log shows `Plugin` or `Internal Matrix Multiply` |

**Limit:** `DYLD_INSERT_LIBRARIES` does not work in hardened-runtime apps or Apple binaries; another loading mechanism is pending for those apps.

## Correctness

`target/mps-check` compares against a CPU double-precision reference GEMM: all four transpose combinations; batch sizes 1–3; nonmultiples of 128 (300×517×131, 777×1025×999); padded `rowBytes` and A offset; non-default `alpha`/`beta`; and unchanged C padding. **All cases pass**, maximum relative error 7·10⁻⁶, with both default policy and `POLARIS_MPS_MIN_DIM=0` (forcing the plugin).

## Measured GEMM performance

RX 580 8 GB, macOS Tahoe 26.7.3 with Monterey Bronze (OCLP); square fp32 matrices in VRAM, wall time over several queued runs (`target/mps-bench-t`). TFLOPS:

| N | NN Apple | NN PolarisPro | TN Apple | TN PolarisPro | NT Apple | NT PolarisPro | TT Apple | TT PolarisPro |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 512 | 0.88 | 1.33* | 1.77 | 1.81* | 0.22 | **0.49** | 1.01 | 0.87* |
| 1024 | 2.26 | 2.19* | 2.73 | 2.88* | 0.38 | **1.76** | 0.92 | **2.24** |
| 2048 | 3.11 | 3.08* | 3.00 | **3.20** | 0.38 | **1.60** | 0.94 | **2.13** |
| 4096 | 3.14 | **3.39** | 1.01 | **3.67** | 0.24 | **1.51** | 0.30 | **2.18** |
| 8192 | 2.08 | **3.65** | 0.39 | **3.14** | 0.07 | **2.47** | 0.17 | **1.39** |

\* In these cells the plugin yields to MPS; differences are run-to-run variation.

- **Unbatched NN:** broadly comparable; PolarisPro wins on wide shapes and 4096³. **Batched attention NN:** Apple's kernel drops to 0.1–0.3 TFLOPS for some shapes and the plugin wins by up to 8×; K=64 goes back to Apple.
- **PyTorch transposes:** the policy helps whole models although individual GEMMs can lose; refine by shape. `POLARIS_MPS_MIN_DIM=0` is diagnostic, not a recommended tuning setting.

These numbers are for **`MPSMatrixMultiplication`, not PyTorch/MPSGraph**. PyTorch `a @ b.t()` often arrives as NN after B is materialized/rearranged; its internal kernel and thresholds differ. `nn.Linear` does arrive with B transposed and accelerates the measured models. See [PyTorch](pytorch.md).

## Convolutions (experimental, opt-in paths)

MPSGraph (thus Core ML and PyTorch MPS) queries `-[MTLDevice newNDArrayConvolution2DWithDescriptor:]` for each NCHW convolution. The library implements an implicit-GEMM kernel: on-the-fly im2col, 64×64 tiles, 4×4 outputs/thread, next-block register prefetch (`crates/polaris-mps/src/conv.metal`).

Measured MPS interface:
- `MPSPluginNDArrayConvolutionDescriptor` provides `kernelSizes`, `strides`, `dilationRates` as `{u64 x,y,z}` (read with `objc_msgSend_stret` on x86_64); `groups`, `dataFormat` (u32, 0=NCHW), `weightsFormat` (u32, 1=OIHW).
- `encodeToCommandBuffer:encoder:options:pluginOptions:primaryBuffer:primaryInfo:secondaryBuffer:secondaryInfo:destinationBuffer:destinationInfo:padding:predicationBuffer:predicationOffset:` uses `*Info = {u64 offset; u32 dims[4] (W,H,C,N); u32 strides[4] in bytes; u32 dataType}` and `padding = {left,right,top,bottom}` in i64.
- By default, MPS offers only 3×3 with stride/dilation 1, symmetric padding and packed tensors. `MPS_ALLOW_ALL_PLUGINS=1` additionally offers 1×1 and small images. It never offers stride 2, 5×5 or asymmetric padding.

**Correctness:** `CHECK=1 target/conv-bench` compares against CPU convolution. 3×3/1×1, batches 1/2, odd sizes, SAME/VALID padding and C=3 all pass, error ≤ 3·10⁻⁷.

**Implicit-GEMM performance** (fp32 TFLOPS, wall time, MPSGraph):

| Layer | Apple | PolarisPro |
|---|---:|---:|
| 3×3 C64→64 224² | 1.22 | 1.26 |
| 3×3 C128→128 112² | 2.27 | 2.00 |
| 3×3 C256→256 56² | 2.46 | 1.86 |
| 3×3 C512→512 28² | 1.90 | 1.75 |
| 3×3 batch 8, C64 56² | 1.16 | 1.21 |
| 1×1 C256→64 56² | 0.20 | 0.24 |
| 1×1 C512→512 28² | 0.61 | 0.64 |

Isolated `target/conv-tune` reaches 1.4–2.4 TFLOPS (3×3) and 1.2–1.4 (large 1×1). Inside MPSGraph, 1×1 reaches only 0.2–0.6 for both implementations: MPSGraph overhead dominates.

### Fused Winograd F(2×2, 3×3)

`crates/polaris-mps/src/wino.metal` (`polaris_wino_fused`) handles stride-1 3×3 when C ≥ 128 and K ≥ 128, with two dispatches:
1. `polaris_wino_filter_t`: Uᵀ = G g Gᵀ, 16 C×K planes, contiguous k.
2. Fused kernel: 256 threads/group compute 32 output channels × 32 tiles of the 16 planes. For each block of eight input channels, copy U to LDS, read 4×4 windows, apply Bᵀ d B in LDS, accumulate per-thread 8×8 register blocks, then apply Aᵀ M A and write Y.

V and M never pass through VRAM. For C64 224², traffic falls from ~232 MB to ~26 MB. LDS uses exactly 32 KB, allowing two groups/CU.

**Isolated kernel** (`FUSED=1 target/wino-tune`, fused-kernel GPU time; error ≤ 2.8·10⁻⁶):

| Layer | Separate (4 stages) | Fused |
|---|---:|---:|
| C64→64 224² | 1.57 ms | 0.95 ms |
| C128→128 112² | 0.97 ms | 0.87 ms |
| C256→256 56² | 0.89 ms | 0.92 ms |
| C512→512 28² | 1.42 ms | 1.22 ms |
| batch 8, C64 56² | 0.85 ms | 0.49 ms |

Precomputing window offset/16-bit mask once rather than bounds per channel gained 10–15%; next-block register prefetch ~8%; transposed U with contiguous k ~15% versus contiguous c. Reading U as `float4` was 5–10% worse; `simd_shuffle_down` sharing window columns was 30% worse.

**Within MPSGraph** (median of three alternating runs; per-iteration GPU time includes filter transform):

| Layer | Apple GPU | PolarisPro GPU | Apple wall | PolarisPro wall |
|---|---:|---:|---:|---:|
| C64→64 224² | 0.82 ms | (MPS) | 3.59 ms | 3.77 ms |
| C128→128 112² | 1.10 ms | **0.96 ms** | 2.19 ms | **1.94 ms** |
| C256→256 56² | 1.25 ms | 1.24 ms | 2.38 ms | **1.87 ms** |
| C512→512 28² | 2.01 ms | 1.98 ms | 2.85 ms | **2.60 ms** |
| batch 8, C64 56² | 0.49 ms | (MPS) | 1.93 ms | 1.75 ms |

At C ≥ 128 it ties or wins by up to 15% on GPU and 9–21% wall time. At C=64 Apple's 3×3 still wins (0.82 vs 0.95 ms), so those cases yield to MPS; `POLARIS_MPS_WINO_ALL=1` forces Winograd.

### Transformed-weight cache (U)

Each convolution node keeps U and a bitwise copy (Snap) of weights per command queue. `polaris_wino_snap_check` compares W with Snap contiguously, updates changed regions and writes indirect-dispatch arguments. `polaris_wino_filter_t` uses `dispatchThreadgroupsWithIndirectBuffer`; unchanged weights dispatch zero groups. The cache checks **content**, not buffer identity: MPSGraph reuses the same `MTLBuffer` even for placeholders whose content can change (training). Cache is freed in node `-dealloc`; disable with `POLARIS_MPS_WCACHE=0`.

`CHECK=1 target/conv-bench` repeats after changing weights in the same buffer. `target/wcache-tune` checks cold, unchanged and single-weight-change cases; all pass.

**Isolated filter** (`target/wcache-tune`, GPU time):

| C = K | Always recompute | Cache, unchanged weights |
|---|---:|---:|
| 128 | 0.021 ms | 0.020 ms |
| 256 | 0.110 ms | 0.057 ms |
| 512 | 0.682 ms | 0.094 ms |

**Within MPSGraph** (five alternating runs, median GPU time in ms):

| Layer | Apple | Recompute | Cached |
|---|---:|---:|---:|
| C128→128 112² | 0.871 | 0.912 | 0.907 |
| C256→256 56² | 1.089 | 1.040 | **0.986** |
| batch 4, C256 56² | 3.371 | 3.540 | 3.393 |

Savings are small (up to 0.15 ms) where Winograd is used because filter transforms were already cheap. C512 could save ~0.6 ms, but **C512 28² is never offered to the plugin by MPS**. C512 56² is offered, but the fused kernel takes 6.3 ms vs Apple's 3.4 ms: U occupies 16 MB and exceeds 2 MB L2. The plugin therefore yields when K·C > 65536; `POLARIS_MPS_WINO_ALL=1` overrides. Earlier “C512 28²” plugin measurements were actually Apple's path because MPS did not offer that layer.

**Default policy (as of December 2, 2026):** convolution enabled only for winning 3×3 stride-1 layers with C and K ≥ 128; otherwise MPS handles them. `GPUTIME=1 target/conv-bench` (MPSGraph GPU time per iteration):

| 3×3 layer | Apple | PolarisPro |
|---|---:|---:|
| C=128 112² | 1.103 ms | 1.075 ms |
| C=256 56² | 1.383 ms | **1.149 ms** |
| C=128 56² | 0.500 ms | **0.332 ms** |
| C=128 28² | 0.431 ms | 0.432 ms |
| C=128 28², batch 4 | 0.460 ms | 0.468 ms |
| C=256 28² | 0.600 ms | 0.565 ms |
| C=256 14² | 0.608 ms | **0.520 ms** |
| C=256 14², batch 8 | 0.767 ms | 0.765 ms |

Implicit GEMM (1×1, stride 2, C < 128) loses in every measured layer, so Apple handles it; `POLARIS_MPS_CONV_ALL=1` forces it for measurement. Real models remain to be tested. A discarded experiment, `research/probes/wino-input4/`, used `float4` input transforms; writes were already contiguous and it did not help.

## MPSCNNConvolution (experimental, opt-in)

The classic MPS API uses `MPSImage` textures. Enable with `POLARIS_MPS_CNN=1`. Measured on Tahoe 26.7.3 with `research/probes/cnnplug.m`:

- MPS always queries `-[MTLDevice newCNNConvolutionWithDescriptor:convolutionData:]`, but **only uses the plugin when `MPS_ALLOW_ALL_PLUGINS=1`**. MPS reads that variable late, so the library sets it on load. Only selectors that this library implements are affected.
- The returned object must inherit nonpublic MPSNeuralNetwork class `MPSExternalCNNUnary`; MPS invokes `encodeBatchToCommandBuffer:…sourceTextures:…`.
- Weights arrive as `[K][kH][kW][C]` in float16, even with float32 source; bias is float32. One `texture2d_array` per image with four channels per layer.
- **A nonzero encode return does not fall back to MPS; output stays empty**, unlike GEMM. Unsupported cases are rejected at object creation: ≤4 channels (2D texture), groups, depthwise, transposed, fused batch norm, and non-ReLU neurons.
- Apple `edgeMode` clamp yields the same result as zero; this kernel matches that behavior.

**Correctness:** `target/cnn-check` compares 15 cases against Apple's kernel in the same app: stride 2, dilation 2, 1×1, 5×5, ReLU, batches, offset, edgeMode, float32 and ≤4 channels. All pass; error one float16 ulp (≤ 9.8·10⁻⁴ for values up to 1.7).

```sh
DYLD_INSERT_LIBRARIES=target/release/libpolaris_mps.dylib target/cnn-check
```

The plugin accepts only 3×3 stride-1 with C,K ≥ 128 and K·C ≤ 65,536; Apple handles everything else. `POLARIS_MPS_WINO_ALL=1` also accepts other 3×3 for measurement. A hybrid `polaris_wino_fused_buf2tex` version of Winograd F(2×2,3×3) copies texture input to NCHW float32 buffer, reads that buffer in the fused kernel and writes output texture directly with bias/ReLU, up to eight images per dispatch using texture arrays. U is computed once per queue because these weights are owned and unchanged. The direct `polaris_cnn_conv` remains a fallback for encode-time Winograd rejections.

**GPU time** (RX 580, three runs; ±10% noise):

| 3×3 layer | Apple | PolarisPro |
|---|---:|---:|
| C=128 112×112 | 1.07–1.12 ms | 1.05–1.34 ms |
| C=256 56×56 | 1.08–1.09 ms | 1.07–1.15 ms |
| C=128 28×28, 4 images | 0.31–0.33 ms | 0.49–0.50 ms |
| C=128→256 27×27, 2 images | 0.26–0.29 ms | 0.46–0.47 ms |

Large layers **tie** Apple. At 28×28 and below PolarisPro is **1.6–1.8× slower**: too few tiles leave GPU capacity idle. The choice is made at convolution creation before image size is known; after encoding starts it cannot yield back to MPS.

| Variant | C=128 112×112 | C=256 56×56 |
|---|---:|---:|
| Copy input and output to NCHW | 1.19 ms | 1.49 ms |
| Direct texture reads (`POLARIS_MPS_CNN_TEXIN=1`) | 1.31–1.44 ms | 1.88–2.20 ms |
| **Hybrid (default)** | 1.05–1.34 ms | 1.07–1.15 ms |

Direct texture reads are slower: each float16 texel brings four channels, costing more than a float32 buffer value; one-thread `float4` texel reads were 4–5× slower because of register pressure. Apple's classic MPSCNN is faster than its MPSGraph path (~1.1 ms for C128 112×112), while the buffer Winograd takes 0.87 ms. Small layers need smaller tiles to win.

## Remaining work

- Tune NT/TT, still far below the 5.8 TFLOPS FMA ceiling.
- Winograd for C=64 and large K·C (K blocks reusing U in L2); F(4×4,3×3); faster `MPSCNNConvolution` kernel (currently correct but slower than Apple for small layers).
- Test real Core ML/PyTorch MPS apps and measure whole-application impact.
- Load into hardened-runtime apps.
