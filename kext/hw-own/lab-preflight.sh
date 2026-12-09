#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
set -f
umask 077
cd "$(dirname "$0")/../.."

# The demonstrated read-only build, not any kext claiming version 0.5.0.
expected=6E3D5D51-7F2A-3E11-83B7-D04098EA43B2
check_boot() {
    local args=$1 loaded=$2 arg own=0 probe=0
    for arg in $args; do
        case "$arg" in
            polarispro_sdma1_write|polarispro_sdma1_write=*) return 1 ;;
            polarispro_own=1) own=$((own+1)) ;;
            polarispro_hw=1) probe=$((probe+1)) ;;
            polarispro_own|polarispro_own=*|polarispro_hw|polarispro_hw=*) return 1 ;;
        esac
    done
    [[ $own == 1 && $probe == 1 ]] || return 1
    awk -v uuid="$expected" '
        { for(i=1;i<=NF;i++) if ($i=="cl.polarispro.hwown") {
            total++; if ($(i+1)=="(0.5.0)" && $(i+2)==uuid) matches++
        } }
        END { exit !(total==1 && matches==1) }
    ' <<< "$loaded"
}

if [[ ${1:-} == --check-evidence && $# == 3 ]]; then
    check_boot "$(tr '\n' ' ' < "$2")" "$(< "$3")"
    exit
fi
echo "Solo evidencia archivada: lab-preflight.sh --check-evidence ARRANQUE KEXTS" >&2
exit 2
