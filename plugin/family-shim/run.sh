#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Compila el shim y la app de prueba, y corre la app sin y con el shim.
# Solo afecta a esa app: nada se instala en el sistema.
set -euo pipefail
cd "$(dirname "$0")/../.."
out="${POLARIS_SHIM_OUT:-$PWD/target/family-shim}"
mkdir -p "$out"
flags=(-arch x86_64 -fobjc-arc -O2 -Wall -Werror -framework Foundation -framework Metal)
xcrun clang "${flags[@]}" -dynamiclib plugin/family-shim/family-shim.m -o "$out/libPolarisFamilyShim.dylib"
xcrun clang "${flags[@]}" plugin/family-shim/check.m -o "$out/check"

echo "== sin shim"
"$out/check" || true
echo "== con shim"
DYLD_INSERT_LIBRARIES="$out/libPolarisFamilyShim.dylib" "$out/check"
