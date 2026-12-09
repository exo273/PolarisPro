#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
cd "$(dirname "$0")"
out=${1:?Pass a fresh absolute output directory}
[[ $out == /* ]]
mkdir -p "$out"
kext="$out/PolarisProMapProbe.kext"
mkdir "$kext"
mkdir -p "$kext/Contents/MacOS"
sdk=$(xcrun --sdk macosx --show-sdk-path)
xcrun clang++ -std=c++17 -Wall -Wextra -Werror -fsanitize=address,undefined test-segment.cpp -o "$out/test-segment"
"$out/test-segment"
xcrun clang++ -std=c++17 -Wall -Wextra -Werror -fsanitize=address,undefined test-admission.cpp -o "$out/test-admission"
"$out/test-admission"
xcrun clang++ -std=c++17 -Wall -Wextra -Werror -fsanitize=address,undefined test-lifetime.cpp -o "$out/test-lifetime"
"$out/test-lifetime"
bin="$kext/Contents/MacOS/PolarisProMapProbe"
xcrun --sdk macosx clang++ -arch x86_64 -mmacosx-version-min=26.5 -mkernel -std=c++17 \
  -fapple-kext -fno-exceptions -fno-rtti -Wall -Werror -Wno-deprecated-declarations \
  -Wno-inconsistent-missing-override -DKERNEL -DKERNEL_PRIVATE -DDRIVER_PRIVATE -DAPPLE -DNeXT \
  -DIOKIT_ENABLE_SHARED_PTR -DIOKIT_ENABLE_EXPERIMENTAL_SHARED_PTR_IN_API \
  -I "$sdk/System/Library/Frameworks/Kernel.framework/Headers" -nostdlib -Wl,-kext \
  Probe.cpp -lkmodc++ -lkmod -lcc_kext -o "$bin"
# The inherited IOService vtable references mapDeviceMemoryWithIndex even without a call site.
nm -u "$bin" > "$out/imports.txt"
otool -tV "$bin" > "$out/disassembly.txt"
if grep -v '__ZN9IOService24mapDeviceMemoryWithIndexEjj$' "$out/imports.txt" | grep -Ei 'config(Write|Read)|setBusMaster|mapDeviceMemory|ioWrite|reset' ||
   grep -Ei 'mapDeviceMemory|config(Write|Read)|setBusMaster|ioWrite' Probe.cpp ||
   grep -E 'call.*mapDeviceMemory' "$out/disassembly.txt"; then
    echo 'Unexpected PCI/GPU operation' >&2; exit 1
fi
cp Info.plist "$kext/Contents/Info.plist"
plutil -lint "$kext/Contents/Info.plist"
codesign --force --sign - "$kext"
codesign --verify --strict "$kext"
kmutil libraries -p "$kext" > "$out/libraries.txt" 2>&1 || { awk '{print}' "$out/libraries.txt" >&2; exit 1; }
xcrun clang -Wall -Wextra -Werror -framework IOKit -framework CoreFoundation request.c -o "$out/request"
dwarfdump --uuid "$bin"
printf 'Bundle: %s\nRequest: %s\n' "$kext" "$out/request"
