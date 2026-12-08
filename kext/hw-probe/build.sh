#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Compila, verifica y firma ad-hoc PolarisProHW (sonda MMIO de solo lectura).
# NO instala ni carga: eso lo hace el usuario con install.sh y sudo.
set -euo pipefail
cd "$(dirname "$0")/../.."
sdk="$(xcrun --sdk macosx --show-sdk-path)"
headers="$sdk/System/Library/Frameworks/Kernel.framework/Headers"
output="${POLARIS_HW_OUT:-$PWD/target/hw-probe}"
bundle="$output/PolarisProHW.kext"
rm -rf "$bundle"
mkdir -p "$bundle/Contents/MacOS" "$output/objects"

cxx=(xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -mkernel -std=c++17
  -fno-exceptions -fno-rtti -fno-builtin -fno-omit-frame-pointer -fapple-kext -Wall -Werror -Wno-deprecated-declarations -Wno-inconsistent-missing-override
  -DKERNEL -DKERNEL_PRIVATE -DDRIVER_PRIVATE -DAPPLE -DNeXT -I "$headers")
"${cxx[@]}" -c kext/hw-probe/PolarisProHW.cpp -o "$output/objects/hw.o"
"${cxx[@]}" -c kext/hw-probe/Module.cpp -o "$output/objects/module.o"
xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -Xlinker -kext -nostdlib \
  -Xlinker -dead_strip "$output/objects/hw.o" "$output/objects/module.o" \
  -lkmodc++ -lkmod -lcc_kext -o "$bundle/Contents/MacOS/PolarisProHW"
cp kext/hw-probe/Info.plist "$bundle/Contents/Info.plist"

python3 kext/hw-probe/verify.py "$bundle/Contents/MacOS/PolarisProHW" "$bundle/Contents/Info.plist"
plutil -lint "$bundle/Contents/Info.plist"
codesign --force --sign - "$bundle"
codesign --verify --verbose "$bundle"
echo "Bundle: $bundle"
