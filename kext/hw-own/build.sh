#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Compila, verifica y firma ad-hoc PolarisProOwn. NO instala: eso es install.sh con sudo.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$PATH"
sdk="$(xcrun --sdk macosx --show-sdk-path)"
headers="$sdk/System/Library/Frameworks/Kernel.framework/Headers"
output="${POLARIS_OWN_OUT:-$PWD/target/hw-own}"
bundle="$output/PolarisProOwn.kext"
rm -rf "$bundle"
mkdir -p "$bundle/Contents/MacOS" "$output/objects"

# Rust: núcleo SDMA1 con core propio de kernel (sin SSE/MMX ni red zone).
rust=kext/hw-own/rust
(cd "$rust" && cargo +nightly build -q --release -Zjson-target-spec \
  -Zbuild-std=core,compiler_builtins -Zbuild-std-features=compiler-builtins-mem \
  --target "$PWD/x86_64-apple-xnu.json" --target-dir "$output/rust")
lib="$output/rust/x86_64-apple-xnu/release/libpolaris_own_kext.a"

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
  echo "AVISO: sin $fw; la prueba SDMA1 queda desactivada" >&2
fi

cxx=(xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -mkernel -std=c++17
  -fno-exceptions -fno-rtti -fno-builtin -fno-omit-frame-pointer -fapple-kext -Wall -Werror
  -Wno-deprecated-declarations -Wno-inconsistent-missing-override
  -DKERNEL -DKERNEL_PRIVATE -DDRIVER_PRIVATE -DAPPLE -DNeXT -I "$headers" -I "$output/objects")
"${cxx[@]}" -c kext/hw-own/PolarisProOwn.cpp -o "$output/objects/own.o"
"${cxx[@]}" -c kext/hw-own/Module.cpp -o "$output/objects/module.o"
xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -Xlinker -kext -nostdlib \
  -Xlinker -dead_strip "$output/objects/own.o" "$output/objects/module.o" "$lib" \
  -lkmodc++ -lkmod -lcc_kext -o "$bundle/Contents/MacOS/PolarisProOwn"
cp kext/hw-own/Info.plist "$bundle/Contents/Info.plist"
python3 kext/hw-own/verify.py "$bundle/Contents/MacOS/PolarisProOwn" "$bundle/Contents/Info.plist"
plutil -lint "$bundle/Contents/Info.plist"
codesign --force --sign - "$bundle"
codesign --verify --verbose "$bundle"
xcrun --sdk macosx clang -arch x86_64 -O2 -Wall -Werror -framework IOKit -framework CoreFoundation \
  kext/hw-own/own-sdma1.c -o "$output/own-sdma1"
echo "Bundle: $bundle"
echo "Prueba: $output/own-sdma1"
