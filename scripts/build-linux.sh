#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Compila en el Mac las herramientas de la fase 3 como binarios estáticos de Linux
# (musl, sin dependencias) y las copia al USB Ventoy si está montado, junto con el
# script que las corre (tools/polaris-linux.sh).
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
rustup target add x86_64-unknown-linux-musl >/dev/null
cargo build --release -p polaris-linux --target x86_64-unknown-linux-musl \
  --config 'target.x86_64-unknown-linux-musl.linker="rust-lld"'
rel=target/x86_64-unknown-linux-musl/release
bins=("$rel/polaris-mmio" "$rel/polaris-vfio" "$rel/polaris-fwcheck" "$rel/polaris-smcdump" \
  "$rel/polaris-post" "$rel/polaris-dma" "$rel/polaris-kcq-diag")
file "${bins[@]}"
if [ -d /Volumes/Ventoy ]; then
  mkdir -p /Volumes/Ventoy/polaris
  cp "${bins[@]}" tools/polaris-linux.sh /Volumes/Ventoy/polaris/
  # Los scripts anteriores quedaron en polaris-linux.sh.
  rm -f /Volumes/Ventoy/polaris/linux-{collect,run-all,ssh,vfio}.sh
  echo "copiado a /Volumes/Ventoy/polaris/"
fi
