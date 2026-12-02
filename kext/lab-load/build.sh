#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
# Compila, firma ad-hoc e inspecciona el kext de laboratorio CARGABLE.
# NO carga nada: la carga es `sudo kmutil load -p <bundle>` que ejecuta el usuario.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$PATH"
sdk="$(xcrun --sdk macosx --show-sdk-path)"
headers="$sdk/System/Library/Frameworks/Kernel.framework/Headers"
output="${POLARIS_LAB_OUT:-$PWD/target/lab-load}"
bundle="$output/PolarisProLabLoad.kext"
mkdir -p "$bundle/Contents/MacOS" "$output/objects"

rustc +nightly --crate-name polaris_pro_core --crate-type lib --edition 2021 \
  -C opt-level=2 -C panic=abort -C no-redzone=yes -C target-cpu=ivybridge \
  -C code-model=kernel -C relocation-model=static --emit=obj \
  crates/polaris-pro-core/src/lib.rs -o "$output/objects/core.o"

xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -mkernel -std=c++17 \
  -fno-exceptions -fno-rtti -fno-builtin -fno-omit-frame-pointer \
  -DKERNEL -DDRIVER_PRIVATE -I "$headers" \
  -c kext/lab-load/PolarisProLabLoad.cpp -o "$output/objects/lab.o"

xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -mkernel -std=c++17 \
  -fno-exceptions -fno-rtti -fno-builtin -fno-omit-frame-pointer \
  -DKERNEL -DDRIVER_PRIVATE -I "$headers" \
  -c kext/lab-load/Module.cpp -o "$output/objects/module.o"

xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -Xlinker -kext -nostdlib \
  "$output/objects/lab.o" "$output/objects/module.o" "$output/objects/core.o" \
  -lkmodc++ -lkmod -lcc_kext \
  -o "$bundle/Contents/MacOS/PolarisProLabLoad"
cp kext/lab-load/Info.plist "$bundle/Contents/Info.plist"

python3 kext/lab-load/verify.py "$bundle/Contents/MacOS/PolarisProLabLoad" "$bundle/Contents/Info.plist"
plutil -lint "$bundle/Contents/Info.plist"

# Firma ad-hoc: kmutil la exige aunque Kext Signing esté desactivado en SIP.
codesign --force --sign - "$bundle"
codesign --verify --verbose "$bundle"
file "$bundle/Contents/MacOS/PolarisProLabLoad"
echo "Bundle listo: $bundle"
echo "Para cargar (requiere sudo; lo ejecuta el usuario):"
echo "  sudo kmutil load -p \"$bundle\""
echo "  log show --last 2m --predicate 'sender == \"cl.polarispro.lab.load\" OR eventMessage CONTAINS \"PolarisProLabLoad\"'"
echo "  sudo kmutil unload -b cl.polarispro.lab.load"
