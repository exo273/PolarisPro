#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Compila el backend MTL4 falso y la app de prueba, y la corre con este backend y
# con el shim de familias (C1). Solo afecta a esa app: nada se instala.
set -euo pipefail
cd "$(dirname "$0")/../.."
out="${POLARIS_SHIM_OUT:-$PWD/target/mtl4-fake}"
mkdir -p "$out"
flags=(-arch x86_64 -fobjc-arc -O2 -Wall -Werror -framework Foundation -framework Metal)
xcrun clang "${flags[@]}" -dynamiclib plugin/mtl4-fake/PolarisFake*.m -o "$out/libPolarisMTL4Fake.dylib"
xcrun clang "${flags[@]}" -dynamiclib plugin/family-shim/family-shim.m -o "$out/libPolarisFamilyShim.dylib"
xcrun clang "${flags[@]}" plugin/mtl4-fake/check.m -o "$out/check"

DYLD_INSERT_LIBRARIES="$out/libPolarisFamilyShim.dylib:$out/libPolarisMTL4Fake.dylib" "$out/check"
