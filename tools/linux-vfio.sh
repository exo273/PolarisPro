#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
#
# Pasa las Polaris de amdgpu a vfio-pci y de vuelta (fase 3.3). Como root:
#
#     sudo bash linux-vfio.sh bind     # APAGA LA PANTALLA: correr por SSH
#     sudo bash linux-vfio.sh unbind   # intenta devolver la tarjeta a amdgpu
#     sudo bash linux-vfio.sh status
#
# bind:
#   1. Sin IOMMU (VT-d apagado), activa el modo sin IOMMU de VFIO. Basta para leer
#      registros: todavía no hay DMA.
#   2. Para el entorno gráfico y suelta las consolas de texto de la tarjeta.
#   3. Desactiva el reset del kernel en cada función (`reset_method` vacío). vfio-pci
#      resetea la tarjeta al abrirla y al cerrarla, si puede; un reset borra el POST y
#      la prueba compara contra la tarjeta ya iniciada. `unbind` lo devuelve a "default".
#   4. Mueve la GPU y su audio HDMI (mismo slot) a vfio-pci.
#
# unbind: si amdgpu no vuelve a iniciar la tarjeta, reiniciar el live lo arregla todo.
set -uo pipefail

[ "$(id -u)" -eq 0 ] || { echo "Hay que correrlo como root" >&2; exit 1; }
cmd="${1:-status}"

POLARIS_IDS=" 67c0 67c1 67c2 67c4 67c7 67c8 67c9 67ca 67cc 67cf 67d0 67d4 67df 6fdf \
67e0 67e1 67e3 67e7 67e8 67e9 67eb 67ef 67ff \
6980 6981 6985 6986 6987 698f 6995 6997 699f 694c 694e 694f "

gpus=()
for dev in /sys/bus/pci/devices/*; do
  [ "$(cat "$dev/vendor")" = "0x1002" ] || continue
  id="$(sed 's/^0x//' "$dev/device")"
  case "$POLARIS_IDS" in *" $id "*) gpus+=("$(basename "$dev")") ;; esac
done
[ "${#gpus[@]}" -gt 0 ] || { echo "No encontré ninguna Polaris" >&2; exit 1; }

driver_of() { basename "$(readlink -f "/sys/bus/pci/devices/$1/driver" 2>/dev/null)" 2>/dev/null || echo ninguno; }
# Funciones del mismo slot (GPU .0 y audio .1).
funcs_of() { for f in /sys/bus/pci/devices/"${1%.*}".*; do basename "$f"; done; }

status() {
  for g in "${gpus[@]}"; do
    for f in $(funcs_of "$g"); do
      p="/sys/bus/pci/devices/$f"
      echo "$f $(cat "$p/vendor"):$(cat "$p/device") driver=$(driver_of "$f") reset_method=[$(cat "$p/reset_method" 2>/dev/null)] grupo=$(basename "$(readlink -f "$p/iommu_group" 2>/dev/null)" 2>/dev/null)"
    done
  done
  ls /dev/vfio 2>/dev/null | sed 's/^/\/dev\/vfio\//'
}

case "$cmd" in
status) status ;;
bind)
  if [ -z "${SSH_CONNECTION:-}" ] && [ "${FORCE:-0}" != 1 ]; then
    echo "Esto apaga la pantalla. Córrelo por SSH (o FORCE=1 si sabes lo que haces)." >&2
    exit 1
  fi
  if [ -n "$(ls -A /sys/kernel/iommu_groups 2>/dev/null)" ]; then
    echo "IOMMU activo"
    modprobe vfio
  else
    echo "Sin IOMMU: modo sin IOMMU de VFIO (solo para leer registros)"
    modprobe vfio enable_unsafe_noiommu_mode=1
    echo Y > /sys/module/vfio/parameters/enable_unsafe_noiommu_mode
  fi
  modprobe vfio-pci || { echo "no pude cargar vfio-pci" >&2; exit 1; }

  systemctl stop display-manager 2>/dev/null || true
  for v in /sys/class/vtconsole/vtcon*; do
    grep -q "frame buffer" "$v/name" 2>/dev/null && echo 0 > "$v/bind"
  done

  for g in "${gpus[@]}"; do
    for f in $(funcs_of "$g"); do
      p="/sys/bus/pci/devices/$f"
      [ "$(driver_of "$f")" = vfio-pci ] && continue
      [ -w "$p/reset_method" ] && echo > "$p/reset_method"
      [ -e "$p/driver" ] && echo "$f" > "$p/driver/unbind"
      echo vfio-pci > "$p/driver_override"
      echo "$f" > /sys/bus/pci/drivers_probe
      echo "$f -> $(driver_of "$f")"
    done
  done
  status
  ;;
unbind)
  for g in "${gpus[@]}"; do
    for f in $(funcs_of "$g"); do
      p="/sys/bus/pci/devices/$f"
      [ "$(driver_of "$f")" = vfio-pci ] && echo "$f" > /sys/bus/pci/drivers/vfio-pci/unbind
      echo > "$p/driver_override"
      [ -w "$p/reset_method" ] && echo default > "$p/reset_method"
      echo "$f" > /sys/bus/pci/drivers_probe
      echo "$f -> $(driver_of "$f")"
    done
  done
  for v in /sys/class/vtconsole/vtcon*; do
    grep -q "frame buffer" "$v/name" 2>/dev/null && echo 1 > "$v/bind"
  done
  systemctl start display-manager 2>/dev/null || true
  echo "Si la pantalla no vuelve: reiniciar."
  ;;
*) echo "uso: $0 bind|unbind|status" >&2; exit 2 ;;
esac
