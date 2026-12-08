#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Compila, verifica y firma ad-hoc PolarisProOwn. NO instala: eso es install.sh con sudo.
set -euo pipefail
cd "$(dirname "$0")/../.."
sdk="$(xcrun --sdk macosx --show-sdk-path)"
headers="$sdk/System/Library/Frameworks/Kernel.framework/Headers"
output="${POLARIS_OWN_OUT:-$PWD/target/hw-own}"
bundle="$output/PolarisProOwn.kext"
rm -rf "$bundle"
mkdir -p "$bundle/Contents/MacOS" "$output/objects"
cxx=(xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -mkernel -std=c++17
  -fno-exceptions -fno-rtti -fno-builtin -fno-omit-frame-pointer -fapple-kext -Wall -Werror
  -Wno-deprecated-declarations -Wno-inconsistent-missing-override
  -DKERNEL -DKERNEL_PRIVATE -DDRIVER_PRIVATE -DAPPLE -DNeXT -I "$headers")
"${cxx[@]}" -c kext/hw-own/PolarisProOwn.cpp -o "$output/objects/own.o"
"${cxx[@]}" -c kext/hw-own/Module.cpp -o "$output/objects/module.o"
xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -Xlinker -kext -nostdlib \
  -Xlinker -dead_strip "$output/objects/own.o" "$output/objects/module.o" \
  -lkmodc++ -lkmod -lcc_kext -o "$bundle/Contents/MacOS/PolarisProOwn"
cp kext/hw-own/Info.plist "$bundle/Contents/Info.plist"
python3 kext/hw-own/verify.py "$bundle/Contents/MacOS/PolarisProOwn" "$bundle/Contents/Info.plist"
plutil -lint "$bundle/Contents/Info.plist"
codesign --force --sign - "$bundle"
codesign --verify --verbose "$bundle"
echo "Bundle: $bundle"
