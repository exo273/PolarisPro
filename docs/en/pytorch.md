# PyTorch MPS on PolarisPro

Tested on an RX 580 (macOS Tahoe 26.7.3, Monterey Bronze driver) with PyTorch 2.2.2, Python 3.12, and NumPy < 2. PyTorch 2.2.2 is the last official macOS x86_64 wheel. These tests use a separate virtual environment (`.venv-torch`, ignored by Git) and do not modify system Python.

## Install and run

```sh
./scripts/build.sh
uv venv --python 3.12 .venv-torch
uv pip install --python .venv-torch/bin/python 'torch==2.2.2' 'numpy<2'

# Without the plugin
.venv-torch/bin/python tools/torch/check.py
.venv-torch/bin/python tools/torch/bench.py

# With the plugin: automatic GEMM; convolution disabled
./target/release/polaris-run .venv-torch/bin/python tools/torch/check.py
./target/release/polaris-run .venv-torch/bin/python tools/torch/bench.py

# Experimental convolution (opt-in for this benchmark)
POLARIS_MPS_CONV=1 ./target/release/polaris-run .venv-torch/bin/python tools/torch/bench.py CNN
```

`DYLD_INSERT_LIBRARIES=$PWD/target/release/libpolaris_mps.dylib` is equivalent to the launcher for a Python binary without hardened runtime. Neither PyTorch files nor system files are changed.

## Discovering the MPSGraph path

PyTorch MPS uses MPSGraph for the measured operations. MPSGraph creates the GEMM object by calling `newMatrixMultiplicationWithTransposeLeft:...` with M=N=K=0 and queries **only** `encodeToCommandBuffer:encoder:...:predicationOffset:transA:transB:` (per-call transpose). The earlier plugin implemented only the encode without `transA:transB:`; MPSGraph used its internal kernel even though it had created the object. Both the older `MPSMatrixMultiplication` path and the MPSGraph path are now implemented.

In PyTorch, `a @ b.t()` often reaches the plugin as NN GEMM after B is materialized/rearranged; `nn.Linear` does reach it with B transposed. Do not infer the executed kernel from Python syntax: check `POLARIS_MPS_LOG=1` or `MPS_LOG_INFO=1`.

The MPSGraph policy was calibrated separately from the `MPSMatrixMultiplication` policy. For batched attention NN GEMM, Apple's internal kernel reaches only 0.1–0.3 TFLOPS on some small shapes; PolarisPro wins by up to 8×. Apple wins at K=64, so the plugin yields those cases. Without batching, NN performance is similar except for wide shapes and 4096³. `POLARIS_MPS_MIN_DIM=0` forces the plugin for diagnosis but can worsen small cases.

## Correctness

`tools/torch/check.py` compares fp32 MPS outputs against a CPU fp64 reference: square and irregular NN/NT/TN GEMM, biased `nn.Linear`, `bmm`, Q·Kᵀ attention, Linear weight and input gradients, and 3×3 `conv2d` with C64/128/256. It computes the numerical reference **before** moving the module to MPS. All cases passed using Apple's path, the default PolarisPro policy, and forced GEMM/Winograd. Maximum observed relative error: 2.9·10⁻⁶.

## PyTorch performance (wall time)

Median of three alternating runs of `tools/torch/bench.py`, with warm-up and `torch.mps.synchronize()` after each batch of iterations. These are measurements on this machine, not predictions for other models:

| Case | Apple | PolarisPro | Speedup |
|---|---:|---:|---:|
| MLP 1024-4096-4096-1024, batch 2048, training | 394.6 ms | 126.4 ms | 3.1× |
| MLP 2048-8192-8192-2048, batch 1024, training | 2823.8 ms | 252.1 ms | 11.2× |
| Synthetic 4-block Transformer (d768, 12 heads, sequence 512, batch 8), inference | 693.1 ms | 188.6 ms | 3.7× |
| Same Transformer, training (SGD) | 1131.1 ms | 478.8 ms | 2.4× |
| VGG-like CNN, 112², batch 8, inference | 40.9 ms | 41.8 ms | no improvement |

The Transformer is a local test implementation, **not** a pretrained checkpoint or a Hugging Face model. The CNN did not improve with `POLARIS_MPS_CONV=1` either (~41.6 ms). Most MLP/Transformer gains come from `nn.Linear` and batched GEMM; do not extrapolate them to convolutions.

A single `nn.Linear(4096,4096)` run at batch 4096 measured 835 ms (Apple) versus 68 ms (PolarisPro), but this isolated result is not in the table; repeated MLP tests confirm the improvement without relying on one result.

- **Smaller MLP, independent check:** `395.4 / 126.1 = 3.1×`; **larger MLP:** `2832.9 / 254.6 = 11.1×`.
- **Transformer inference, independent check:** `688.7 / 187.4 = 3.7×`; **training:** `1129.3 / 479.3 = 2.4×`.

The table contains medians from one set of alternating runs; another validation run produced the figures immediately above. The NN GEMM policy was tuned using shapes from `tools/torch/shapes.py` and `bshapes.py`, then whole-model performance was remeasured.

## Limits

- PyTorch 2.2.2 is old; its MPS availability and operation implementations do not represent modern PyTorch on Apple Silicon.
- Published models, long-term training accuracy, VRAM consumption, and stability over hours were not measured.
- By default, Winograd is used only for 3×3 convolutions with C and K ≥ 128; Apple handles the rest (`POLARIS_MPS_CONV=0` disables the plugin's convolution). The measurements on this page predate that default-policy change.
- These are synchronized wall times; GPU time can differ because of MPSGraph and Python overhead.

See [the MPS plugin](polaris-mps.md) and the [technical plan](plan.md).
