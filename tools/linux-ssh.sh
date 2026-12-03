#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
#
# Deja entrar por SSH al Linux live (CachyOS), para seguir cuando la pantalla se apague
# en la fase 3.3. Se corre en la consola del live, con el usuario normal:
#
#     bash linux-ssh.sh
#
# Hace tres cosas: pone una contraseña al usuario (liveuser no tiene), arranca sshd y
# muestra la orden para entrar desde el Mac o el teléfono. Todo se pierde al reiniciar.
set -euo pipefail

user="$(id -un)"
[ "$user" != root ] || { echo "Córrelo con tu usuario (liveuser), no con sudo" >&2; exit 1; }

if ! command -v sshd >/dev/null; then
  echo "Instalo openssh (hace falta red)..."
  sudo pacman -Sy --noconfirm openssh
fi

echo "Contraseña nueva para $user (la pide ssh):"
sudo passwd "$user"

sudo systemctl start sshd
systemctl is-active --quiet sshd || { echo "sshd no arrancó" >&2; exit 1; }

here="$(cd "$(dirname "$0")" && pwd)"
echo
echo "Listo. Desde el Mac (misma red):"
ip -4 -o addr show scope global | while read -r _ dev _ addr _; do
  echo "    ssh $user@${addr%/*}      # interfaz $dev"
done
echo
echo "Y dentro:"
echo "    cd '$here' && sudo bash linux-run-all.sh vfio"
