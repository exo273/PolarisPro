#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Corre la carga de prueba con mps-trace y escribe la tabla de consultas de MPS.
#     plugin/mps-trace/run.sh [salida.tsv]
#     PLUGIN=1 plugin/mps-trace/run.sh   # con polaris-mps (./scripts/build.sh antes)
# Solo afecta a ese proceso: nada se instala.
set -euo pipefail
cd "$(dirname "$0")/../.."
out="${POLARIS_SHIM_OUT:-$PWD/target/mps-trace}"
mkdir -p "$out"
flags=(-arch x86_64 -fobjc-arc -O2 -Wall -Werror -framework Foundation -framework Metal)
xcrun clang "${flags[@]}" -dynamiclib plugin/mps-trace/mps-trace.m -o "$out/libPolarisMPSTrace.dylib"
xcrun clang "${flags[@]}" -framework MetalPerformanceShaders -framework MetalPerformanceShadersGraph \
  plugin/mps-trace/workload.m -o "$out/workload"

tsv="${1:-$out/mps-trace.tsv}"
libs="$out/libPolarisMPSTrace.dylib"
# Con PLUGIN=1 se carga también polaris-mps, para ver qué consultas pasan a "sí".
if [ "${PLUGIN:-0}" = 1 ]; then
  libs="$PWD/target/release/libpolaris_mps.dylib:$libs"
  export POLARIS_MPS_CONV=1
fi
POLARIS_MPS_TRACE="$tsv" DYLD_INSERT_LIBRARIES="$libs" "$out/workload"
echo "== consultas de MPS al dispositivo ($tsv)"
column -t -s $'\t' "$tsv"
