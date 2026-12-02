#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
# Compila en el Mac las herramientas de la fase 3 como binarios estáticos de Linux
# (musl, sin dependencias) y las copia al USB Ventoy si está montado.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
rustup target add x86_64-unknown-linux-musl >/dev/null
cargo build --release -p polaris-linux --target x86_64-unknown-linux-musl \
  --config 'target.x86_64-unknown-linux-musl.linker="rust-lld"'
bin=target/x86_64-unknown-linux-musl/release/polaris-mmio
file "$bin"
if [ -d /Volumes/Ventoy ]; then
  mkdir -p /Volumes/Ventoy/polaris
  cp "$bin" /Volumes/Ventoy/polaris/
  echo "copiado a /Volumes/Ventoy/polaris/polaris-mmio"
fi
