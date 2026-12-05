#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Compila el plugin y las herramientas en target/.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

RUSTFLAGS="-C target-cpu=ivybridge" cargo build --release
FW="-framework Metal -framework MetalPerformanceShaders -framework Foundation"
clang -O2 -fobjc-arc $FW tools/mps-check.m -o target/mps-check
clang -O2 -fobjc-arc $FW tools/mps-bench-t.m -o target/mps-bench-t
clang -O2 -fobjc-arc $FW -framework MetalPerformanceShadersGraph tools/mps-bench.m -o target/mps-bench
clang -O2 -fobjc-arc -framework Metal -framework Foundation tools/gemm-tune.m -o target/gemm-tune
clang -O2 -fobjc-arc $FW -framework MetalPerformanceShadersGraph tools/conv-bench.m -o target/conv-bench
clang -O2 -fobjc-arc $FW tools/cnn-check.m -o target/cnn-check
clang -O2 -fobjc-arc -framework Metal -framework Foundation tools/conv-tune.m -o target/conv-tune
clang -O2 -fobjc-arc -framework Metal -framework Foundation tools/wino-tune.m -o target/wino-tune
clang -O2 -fobjc-arc -framework Metal -framework Foundation tools/wcache-tune.m -o target/wcache-tune
clang -O2 tools/polaris-run.c -o target/release/polaris-run
echo "listo: target/release/libpolaris_mps.dylib, target/release/polaris-run, target/mps-*"
