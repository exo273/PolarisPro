#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
runner="$(dirname "$0")/metal2vulkan-run.sh"
output=$(bash "$runner" "$@")
printf '%s\n' "$output"
for input in air metallib; do
    grep -Fq "OK $input: 64 increments (including wrap), guards intact" <<< "$output"
    grep -Fq "OK $input: skipped dispatch rejected by readback" <<< "$output"
done
