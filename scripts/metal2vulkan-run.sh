#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
fail() { printf '%s\n' "$*" >&2; exit 1; }
[[ $# == 1 ]] || fail 'Usage: metal2vulkan-run.sh SMOKE_ARTIFACT_DIR'
[[ $(uname -s) == Linux ]] || fail 'Run inside Linux with a software Vulkan ICD (see research/shaders/run-increment.md)'
artifacts=$1
root=$(cd "$(dirname "$0")/.." && pwd)
icd=${VK_DRIVER_FILES:-/usr/share/vulkan/icd.d/lvp_icd.x86_64.json}
[[ -f "$icd" ]] || fail "Set VK_DRIVER_FILES to a single software ICD JSON; not found: $icd"
export VK_DRIVER_FILES="$icd" VK_ICD_FILENAMES="$icd"
unset VK_ADD_DRIVER_FILES VK_INSTANCE_LAYERS VK_LOADER_LAYERS_ENABLE

for input in air metallib; do
    spirv-val --target-env vulkan1.3 "$artifacts/$input.spv"
done
cmp "$artifacts/air.spv" "$artifacts/metallib.spv"
python3 - "$artifacts" <<'PY'
import json
from pathlib import Path
import sys

root = Path(sys.argv[1])
buffer0 = {'stage': 'Kernel', 'class': 'Buffer', 'index': 0}
for name in ('air', 'metallib'):
    meta = json.loads((root / f'{name}.json').read_bytes())
    interface = meta['interface']
    stage, = meta['stages']
    expected_fields = [
        ('DispatchRegion', 0, 32), ({'SlotGuestBase': buffer0}, 32, 8),
        ('ZeroAddress', 40, 8), ({'SlotBounds': buffer0}, 72, 8),
    ]
    fields = [(f['field'], f['loc']['Push']['offset'], f['size'])
              for f in interface['push'][0]['fields']]
    constants = [(c['id'], c['size'], c['default'])
                 for c in stage['specialization']['constants']]
    if (meta['kind'] != 'compute' or (stage['stage'], stage['entry_point']) != ('comp', 'main')
            or stage['required_subgroup_size'] is not None or stage['stage_flags'] != 0
            or constants != [(i, 4, d) for i, d in enumerate((1, 1, 1, 0, 0, 1, 1, 1))]
            or meta['layout']['sets'] != [{'set': 0, 'bindings': [], 'flags': 0}]
            or meta['layout']['push_constants'] != [{'stages': 32, 'offset': 0, 'size': 80}]
            or fields != expected_fields or interface['push'][0]['argument_table_size'] != 0):
        sys.exit(f'{name}.json: unexpected increment pipeline ABI')
PY

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
"${CC:-cc}" -std=c11 -Wall -Wextra -Werror -O2 "$root/research/shaders/run-increment.c" \
    -o "$work/increment" -lvulkan
for input in air metallib; do
    "$work/increment" "$artifacts/$input.spv"
    printf 'OK %s: 64 increments (including wrap), guards intact\n' "$input"
    rc=0
    "$work/increment" "$artifacts/$input.spv" --skip-dispatch >"$work/control.log" 2>&1 || rc=$?
    if [[ $rc != 2 ]] || ! grep -Fq 'Readback mismatch: word 4:' "$work/control.log"; then
        cat "$work/control.log" >&2
        fail "Unexpected skipped-dispatch control result for $input (exit $rc)"
    fi
    printf 'OK %s: skipped dispatch rejected by readback\n' "$input"
done
