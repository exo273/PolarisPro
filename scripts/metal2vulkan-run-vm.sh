#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
[[ $# == 5 ]] || {
    echo 'Usage: metal2vulkan-run-vm.sh VFKit KERNEL ALPINE_MINIROOTFS_TGZ APK_DIR SMOKE_ARTIFACT_DIR' >&2
    exit 1
}
[[ $(uname -s) == Darwin ]] || { echo 'vfkit requires macOS' >&2; exit 1; }
root=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "$root/target/metal2vulkan-run"
out=$(mktemp -d "$root/target/metal2vulkan-run/run.XXXXXX")
tmp=$(mktemp -d "${TMPDIR:-${HOME}/.cache}/metal2vulkan-vm.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/root"
printf 'VM evidence: %s\n' "$out"
tar -xf "$3" -C "$tmp/root"
mkdir -p "$tmp/root"/{apks,polaris/scripts,polaris/research/shaders,polaris/artifacts}
cp "$4"/*.apk "$tmp/root/apks/"
cp "$5"/{air,metallib}.{spv,json} "$tmp/root/polaris/artifacts/"
cp "$root"/scripts/metal2vulkan-run{,-test}.sh "$tmp/root/polaris/scripts/"
cp "$root/research/shaders/run-increment.c" "$tmp/root/polaris/research/shaders/"
cp "$root/research/shaders/run-increment-init.sh" "$tmp/root/init"
chmod +x "$tmp/root/init"
shasum -a 256 "$1" "$2" "$3" "$4"/*.apk "$5"/{air,metallib}.{spv,json} > "$out/sha256.txt"
(cd "$tmp/root"; find . -print | cpio -o -H newc | gzip -1) > "$tmp/initramfs.gz"
python3 - "$1" "$2" "$tmp/initramfs.gz" "$out" <<'PY'
from pathlib import Path
import subprocess
import sys

vfkit, kernel, initramfs, out = [Path(x).resolve(strict=True) for x in sys.argv[1:]]
serial = out / 'serial.log'
with (out / 'vfkit.log').open('w') as log:
    subprocess.run([
        str(vfkit), '--kernel', str(kernel), '--initrd', str(initramfs),
        '--kernel-cmdline', 'console=hvc0 quiet rdinit=/init panic=1',
        '--device', f'virtio-serial,logFilePath={serial}', '--cpus', '2', '--memory', '2304',
    ], stdout=log, stderr=subprocess.STDOUT, check=True, timeout=180)
text = serial.read_text(errors='replace')
print(text, end='')
if 'POLARIS_TEST_EXIT=0' not in text.splitlines():
    sys.exit(f'Guest did not pass; see {serial}')
PY
