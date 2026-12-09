#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Captura de solo lectura. No llama a selectores ni cambia la GPU o el EFI.
set -euo pipefail
umask 077
root=$(cd "$(dirname "$0")/../.." && pwd)
base=${1:-"$root/target/hw-own/diagnosticos"}
mkdir -p "$base"
out=$(mktemp -d "$base/sdma1.XXXXXX")
manifest="$out/estado.tsv"
printf 'captura\tcodigo\n' > "$manifest"
failed=0
collect() {
    local name=$1 rc=0
    shift
    "$@" > "$out/$name.txt" 2>&1 || rc=$?
    printf '%s\t%s\n' "$name" "$rc" >> "$manifest"
    if [ "$rc" -ne 0 ]; then failed=1; fi
}
collect sistema sw_vers
collect arranque sysctl kern.bootargs kern.boottime
collect revision git -C "$root" rev-parse HEAD
collect kexts kmutil showloaded
collect pci ioreg -r -n display@0 -d 2 -w0
collect topologia ioreg -p IOService -r -c IOPCIDevice -d 1 -l -w0
collect energia ioreg -p IOPower -w0
collect energia-sistema pmset -g
collect sonda ioreg -r -c PolarisProHW -d 1 -l -w0
collect motor ioreg -r -c PolarisProOwn -d 1 -l -w0
collect framebuffer ioreg -r -c IOFramebuffer -d 1 -w0
collect kernel perl -e 'alarm shift; exec @ARGV or die $!' 30 /usr/bin/log show \
    --last 2h --style compact --predicate \
    'process == "kernel" AND (eventMessage CONTAINS "PolarisPro" OR eventMessage CONTAINS "Boot args:")'
sync
printf 'Captura: %s\n' "$out"
if [ "$failed" -ne 0 ]; then
    printf 'Captura parcial: revisa %s\n' "$manifest" >&2
    exit 1
fi
