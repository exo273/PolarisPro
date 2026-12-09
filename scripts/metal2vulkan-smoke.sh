#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
upstream=$(cd "${1:?Usage: metal2vulkan-smoke.sh PATH_TO_UPSTREAM_CHECKOUT [--msl4]}" && pwd)
metal_flags=()
if [[ $# == 2 && $2 == --msl4 ]]; then
    metal_flags+=(-std=metal4.0)
elif [[ $# != 1 ]]; then
    echo 'Usage: metal2vulkan-smoke.sh PATH_TO_UPSTREAM_CHECKOUT [--msl4]' >&2
    exit 2
fi
cd "$(dirname "$0")/.."
revision=d7c5030cf2ebe4794d7955c94d211b5971faf8f4
[[ $(git -C "$upstream" rev-parse HEAD) == "$revision" ]] || { echo "Expected metal2vulkan $revision" >&2; exit 1; }
cli="$upstream/target/debug/metal2vulkan"
profile="$upstream/crates/metal2vulkan-validation/profiles/gate-lavapipe-x86_64.json"
[[ -x "$cli" ]] || { echo 'Build with cargo +nightly build -p metal2vulkan --features cli in the upstream checkout' >&2; exit 1; }
mkdir -p target/metal2vulkan-smoke
out=$(mktemp -d "$PWD/target/metal2vulkan-smoke/run.XXXXXX")
xcrun -sdk macosx metal ${metal_flags[@]+"${metal_flags[@]}"} -c research/shaders/increment.metal -o "$out/increment.air"
xcrun -sdk macosx metallib "$out/increment.air" -o "$out/increment.metallib"
for format in air metallib; do
    "$cli" "$out/increment.$format" "$out/$format.spv" --profile "$profile" --function increment --emit-meta "$out/$format.json"
    spirv-val --target-env vulkan1.3 "$out/$format.spv"
    spirv-dis "$out/$format.spv" -o "$out/$format.spvasm"
    grep -q 'OpEntryPoint GLCompute' "$out/$format.spvasm"
done
cmp "$out/air.spv" "$out/metallib.spv"
printf 'OK: AIR and metallib produced identical validated compute SPIR-V\nArtifacts: %s\n' "$out"
