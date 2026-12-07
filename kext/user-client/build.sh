#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Compila, firma ad-hoc e inspecciona el kext PolarisProUC (IOUserClient, backend
# software). NO instala ni carga: eso lo hace el usuario con install.sh y sudo.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$PATH"
sdk="$(xcrun --sdk macosx --show-sdk-path)"
headers="$sdk/System/Library/Frameworks/Kernel.framework/Headers"
output="${POLARIS_UC_OUT:-$PWD/target/user-client}"
bundle="$output/PolarisProUC.kext"
rm -rf "$bundle"
mkdir -p "$bundle/Contents/MacOS" "$output/objects"

# Rust: core compilado para el kernel (sin SSE/MMX, sin red zone, code model
# kernel). El core precompilado de x86_64-apple-darwin usa SSE: no sirve.
rust=kext/user-client/rust
(cd "$rust" && cargo +nightly build -q --release -Zjson-target-spec \
  -Zbuild-std=core,compiler_builtins -Zbuild-std-features=compiler-builtins-mem \
  --target "$PWD/x86_64-apple-xnu.json" --target-dir "$output/rust")
lib="$output/rust/x86_64-apple-xnu/release/libpolaris_kext.a"

cxx=(xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -mkernel -std=c++17
  -fno-exceptions -fno-rtti -fno-builtin -fno-omit-frame-pointer -fapple-kext
  -DKERNEL -DKERNEL_PRIVATE -DDRIVER_PRIVATE -DAPPLE -DNeXT -I "$headers")
"${cxx[@]}" -c kext/user-client/PolarisProUC.cpp -o "$output/objects/uc.o"
"${cxx[@]}" -c kext/user-client/Module.cpp -o "$output/objects/module.o"

xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -Xlinker -kext -nostdlib \
  -Xlinker -dead_strip \
  "$output/objects/uc.o" "$output/objects/module.o" "$lib" \
  -lkmodc++ -lkmod -lcc_kext \
  -o "$bundle/Contents/MacOS/PolarisProUC"
cp kext/user-client/Info.plist "$bundle/Contents/Info.plist"

python3 kext/user-client/verify.py "$bundle/Contents/MacOS/PolarisProUC" "$bundle/Contents/Info.plist"
plutil -lint "$bundle/Contents/Info.plist"
codesign --force --sign - "$bundle"
codesign --verify --verbose "$bundle"

# Herramienta de usuario que ejercita el ABI.
xcrun --sdk macosx clang -arch x86_64 -O2 -Wall -Werror -framework IOKit \
  kext/user-client/polaris-uc-test.c -o "$output/polaris-uc-test"
echo "Bundle: $bundle"
echo "Prueba: $output/polaris-uc-test"
