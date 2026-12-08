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
# Microcódigo de SDMA1 (AMD, redistribuible, no versionado): tools/get-firmware.sh.
fw=target/firmware/amdgpu/polaris10_sdma1.bin
if [ -f "$fw" ]; then
  (cd target/firmware && grep ' polaris10_sdma1.bin$' SHA256SUMS-polaris10 | sed 's#  #  amdgpu/#' | shasum -a 256 -c --quiet)
  { echo "// Generado por build.sh desde $(cat target/firmware/VERSION). No editar."
    echo "static const uint8_t kPolarisSdma1Fw[] = {"
    xxd -i < "$fw"
    echo "};"; } > "$output/objects/sdma1_fw.h"
else
  rm -f "$output/objects/sdma1_fw.h"
  echo "AVISO: sin $fw; el paso 3 (SDMA1) queda desactivado" >&2
fi
"${cxx[@]}" -I "$output/objects" -c kext/hw-probe/PolarisProHW.cpp -o "$output/objects/hw.o"
"${cxx[@]}" -c kext/hw-probe/Module.cpp -o "$output/objects/module.o"
xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -Xlinker -kext -nostdlib \
  -Xlinker -dead_strip "$output/objects/hw.o" "$output/objects/module.o" \
  -lkmodc++ -lkmod -lcc_kext -o "$bundle/Contents/MacOS/PolarisProHW"
cp kext/hw-probe/Info.plist "$bundle/Contents/Info.plist"

python3 kext/hw-probe/verify.py "$bundle/Contents/MacOS/PolarisProHW" "$bundle/Contents/Info.plist"
plutil -lint "$bundle/Contents/Info.plist"
codesign --force --sign - "$bundle"
codesign --verify --verbose "$bundle"
xcrun --sdk macosx clang -arch x86_64 -O2 -Wall -Werror -framework IOKit -framework CoreFoundation \
  kext/hw-probe/sdma1-test.c -o "$output/sdma1-test"
echo "Bundle: $bundle"
echo "Prueba: $output/sdma1-test"
