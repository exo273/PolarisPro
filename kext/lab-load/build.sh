#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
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

# kmutil exige que el bundle sea root:wheel (0:0). Copiamos a una ruta de staging
# NUEVA en cada build (con marca de tiempo) para no chocar con una copia que el
# usuario ya volvio root:wheel en un intento anterior. El chown a root y la carga
# los hace el usuario con sudo, porque esta herramienta no corre como root.
staging="${POLARIS_LAB_STAGING:-$PWD/target/lab-load-staging}"
stamp="$(date +%Y%m%d-%H%M%S)"
staged_dir="$staging/$stamp"
mkdir -p "$staged_dir"
cp -R "$bundle" "$staged_dir/"
staged="$staged_dir/PolarisProLabLoad.kext"
# Enlace estable al ultimo staging, para comandos reproducibles.
ln -sfn "$staged_dir" "$staging/latest" 2>/dev/null || true

echo "Bundle listo: $bundle"
echo "Copia para cargar (ajustar dueno y cargar; lo ejecuta el usuario con sudo):"
echo "  sudo chown -R root:wheel \"$staged\""
echo "  sudo kmutil load -p \"$staged\""
echo "  log show --last 2m --predicate 'eventMessage CONTAINS \"PolarisProLabLoad\"'"
echo "  sudo kmutil unload -b cl.polarispro.lab.load"
