#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# PID 1 in the disposable Alpine guest, never on the host.
set -eu
export PATH=/bin:/sbin:/usr/bin:/usr/sbin
[ "$$" -eq 1 ] && [ "$(uname -s)" = Linux ] && [ -d /polaris/artifacts ] || exit 1
finish() {
    status=$?
    printf 'POLARIS_TEST_EXIT=%s\n' "$status"
    poweroff -f
}
trap finish EXIT
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev
mkdir -p /dev/shm
mount -t tmpfs tmpfs /dev/shm
uname -a
apk --no-network --no-progress --repositories-file /dev/null \
    add --force-non-repository /apks/*.apk
apk --no-network --repositories-file /dev/null list --installed mesa-vulkan-swrast vulkan-loader
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json
cd /polaris
bash scripts/metal2vulkan-run-test.sh artifacts
