#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
#
# Baja de linux-firmware el firmware amdgpu de una familia Polaris a target/firmware/.
# No se versiona: es de AMD (LICENSE.amdgpu, se copia junto a los archivos).
#
#     tools/get-firmware.sh [polaris10|polaris11|polaris12|vegam]
set -euo pipefail
cd "$(dirname "$0")/.."
chip="${1:-polaris10}"
out="target/firmware"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
git clone -q --depth 1 --filter=blob:none --sparse \
  https://gitlab.com/kernel-firmware/linux-firmware.git "$tmp/lfw"
git -C "$tmp/lfw" sparse-checkout set --no-cone "/amdgpu/${chip}_*" /LICENSES/LICENSE.amdgpu
mkdir -p "$out/amdgpu"
cp "$tmp/lfw/amdgpu/${chip}_"* "$out/amdgpu/"
cp "$tmp/lfw/LICENSES/LICENSE.amdgpu" "$out/"
git -C "$tmp/lfw" log -1 --format='linux-firmware %h %cs' > "$out/VERSION"
(cd "$out/amdgpu" && shasum -a 256 "${chip}_"*) > "$out/SHA256SUMS-$chip"
echo "$(ls "$out/amdgpu/${chip}_"* | wc -l | tr -d ' ') archivos en $out/amdgpu ($(cat "$out/VERSION"))"
