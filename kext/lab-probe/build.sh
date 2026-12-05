#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Solo compilación e inspección: no firma, instala ni carga el kext.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$PATH"
sdk="$(xcrun --sdk macosx --show-sdk-path)"
headers="$sdk/System/Library/Frameworks/Kernel.framework/Headers"
output="${POLARIS_LAB_OUT:-$PWD/target/lab-probe}"
bundle="$output/PolarisProLabProbe.kext"
mkdir -p "$bundle/Contents/MacOS" "$output/objects"

# Solo la función ABI exportada viaja a este objeto; no se enlaza std ni alloc.
rustc +nightly --crate-name polaris_pro_core --crate-type lib --edition 2021 \
  -C opt-level=2 -C panic=abort -C no-redzone=yes -C target-cpu=ivybridge \
  -C code-model=kernel -C relocation-model=static --emit=obj \
  crates/polaris-pro-core/src/lib.rs -o "$output/objects/core.o"

xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -mkernel -std=c++17 \
  -fno-exceptions -fno-rtti -fno-builtin -fno-omit-frame-pointer \
  -DKERNEL -DDRIVER_PRIVATE -I "$headers" \
  -c kext/lab-probe/PolarisProLabProbe.cpp -o "$output/objects/lab.o"

xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -mkernel -std=c++17 \
  -fno-exceptions -fno-rtti -fno-builtin -fno-omit-frame-pointer \
  -DKERNEL -DDRIVER_PRIVATE -I "$headers" \
  -c kext/lab-probe/Module.cpp -o "$output/objects/module.o"

xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -Xlinker -kext -nostdlib \
  "$output/objects/lab.o" "$output/objects/module.o" "$output/objects/core.o" \
  -lkmodc++ -lkmod -lcc_kext \
  -o "$bundle/Contents/MacOS/PolarisProLabProbe"
cp kext/lab-probe/Info.plist "$bundle/Contents/Info.plist"
python3 kext/lab-probe/verify.py "$bundle/Contents/MacOS/PolarisProLabProbe" "$bundle/Contents/Info.plist"
plutil -lint "$bundle/Contents/Info.plist"
file "$bundle/Contents/MacOS/PolarisProLabProbe"
