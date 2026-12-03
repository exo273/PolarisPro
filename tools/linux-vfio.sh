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
#   1. Con IOMMU (VT-d activo) usa VFIO normal. Sin IOMMU, activa el modo sin IOMMU
#      de VFIO, que basta para leer registros (todavía no hay DMA), pero solo existe
#      si el kernel trae CONFIG_VFIO_NOIOMMU=y. Si no, bind se detiene antes de
#      tocar la GPU y explica qué falta.
#   2. Para el entorno gráfico y suelta las consolas de texto de la tarjeta.
#   3. Desactiva el reset del kernel en cada función (`reset_method` vacío). vfio-pci
#      resetea la tarjeta al abrirla y al cerrarla, si puede; un reset borra el POST y
#      la prueba compara contra la tarjeta ya iniciada. `unbind` lo devuelve a "default".
#   4. Mueve la GPU y su audio HDMI (mismo slot) a vfio-pci.
#
# unbind: si amdgpu no vuelve a iniciar la tarjeta, reiniciar el live lo arregla todo.
set -uo pipefail

# sudo vacía SSH_CONNECTION del entorno, así que además de la variable se mira la
# cadena de procesos: si un sshd es ancestro, la sesión es remota.
en_ssh() {
  [ -n "${SSH_CONNECTION:-}" ] && return 0
  local p=$$
  while [ "$p" -gt 1 ]; do
    case "$(ps -o comm= -p "$p" 2>/dev/null)" in sshd*) return 0 ;; esac
    p="$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')"
    case "$p" in ''|*[!0-9]*) return 1 ;; esac
    [ "$p" -gt 1 ] || return 1
  done
  return 1
}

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

iommu_on() { [ -n "$(ls -A /sys/kernel/iommu_groups 2>/dev/null)" ]; }
vfio_param=/sys/module/vfio/parameters/enable_unsafe_noiommu_mode

# Deja VFIO listo o explica por qué no se puede. Se llama antes de tocar la GPU:
# si falla aquí, la pantalla y el driver siguen intactos.
vfio_ready() {
  if iommu_on; then
    echo "IOMMU activo"
    modprobe vfio || return 1
    modprobe vfio_iommu_type1 2>/dev/null || true
  else
    echo "Sin IOMMU en este arranque (no hay /sys/kernel/iommu_groups)"
    # El parámetro solo existe si el kernel trae CONFIG_VFIO_NOIOMMU=y.
    modprobe vfio enable_unsafe_noiommu_mode=1 2>/dev/null ||
      modprobe vfio 2>/dev/null || true
    if [ ! -e "$vfio_param" ]; then
      echo "ERROR: este kernel no trae VFIO sin IOMMU (CONFIG_VFIO_NOIOMMU no está activado)." >&2
      echo "  Activa VT-d/IOMMU en la BIOS y arranca con intel_iommu=on," >&2
      echo "  o usa un kernel con CONFIG_VFIO_NOIOMMU=y." >&2
      return 1
    fi
    if ! echo Y > "$vfio_param" 2>/dev/null; then
      echo "ERROR: no pude activar enable_unsafe_noiommu_mode." >&2
      return 1
    fi
    echo "Modo sin IOMMU de VFIO activo (solo para leer registros, sin DMA)"
  fi
  modprobe vfio-pci || { echo "no pude cargar vfio-pci" >&2; return 1; }
  return 0
}

status() {
  if iommu_on; then
    echo "IOMMU: activo"
  elif [ -e "$vfio_param" ]; then
    echo "IOMMU: apagado; VFIO sin IOMMU: $(cat "$vfio_param")"
  else
    echo "IOMMU: apagado; VFIO sin IOMMU: no disponible en este kernel"
  fi
  for g in "${gpus[@]}"; do
    for f in $(funcs_of "$g"); do
      p="/sys/bus/pci/devices/$f"
      grupo="-"
      [ -e "$p/iommu_group" ] && grupo="$(basename "$(readlink -f "$p/iommu_group")")"
      echo "$f $(cat "$p/vendor"):$(cat "$p/device") driver=$(driver_of "$f") reset_method=[$(cat "$p/reset_method" 2>/dev/null)] grupo=$grupo"
    done
  done
  ls /dev/vfio 2>/dev/null | sed 's/^/\/dev\/vfio\//'
}

case "$cmd" in
status) status ;;
bind)
  # Primero comprueba que VFIO puede funcionar; si no, no apaga nada.
  vfio_ready || exit 1
  if ! en_ssh && [ "${FORCE:-0}" != 1 ]; then
    echo "Esto apaga la pantalla. Córrelo por SSH (o FORCE=1 si sabes lo que haces)." >&2
    exit 1
  fi

  systemctl stop display-manager 2>/dev/null || true
  for v in /sys/class/vtconsole/vtcon*; do
    grep -q "frame buffer" "$v/name" 2>/dev/null && echo 0 > "$v/bind"
  done

  fallo=""
  for g in "${gpus[@]}"; do
    for f in $(funcs_of "$g"); do
      p="/sys/bus/pci/devices/$f"
      if [ "$(driver_of "$f")" = vfio-pci ]; then
        echo "$f -> vfio-pci (ya estaba)"
        continue
      fi
      [ -w "$p/reset_method" ] && echo > "$p/reset_method" 2>/dev/null || true
      [ -e "$p/driver" ] && echo "$f" > "$p/driver/unbind" 2>/dev/null || true
      echo vfio-pci > "$p/driver_override" 2>/dev/null || true
      echo "$f" > /sys/bus/pci/drivers_probe 2>/dev/null || true
      if [ "$(driver_of "$f")" != vfio-pci ]; then
        echo "ERROR: $f no quedó en vfio-pci (driver=$(driver_of "$f"))" >&2
        fallo=1
        break 2
      fi
      echo "$f -> vfio-pci"
    done
  done

  if [ -n "$fallo" ]; then
    echo "Devolviendo las funciones a sus drivers y restaurando la pantalla..." >&2
    for g in "${gpus[@]}"; do
      for f in $(funcs_of "$g"); do
        p="/sys/bus/pci/devices/$f"
        [ "$(driver_of "$f")" = vfio-pci ] &&
          echo "$f" > /sys/bus/pci/drivers/vfio-pci/unbind 2>/dev/null || true
        echo > "$p/driver_override" 2>/dev/null || true
        echo "$f" > /sys/bus/pci/drivers_probe 2>/dev/null || true
      done
    done
    for v in /sys/class/vtconsole/vtcon*; do
      grep -q "frame buffer" "$v/name" 2>/dev/null && echo 1 > "$v/bind"
    done
    systemctl start display-manager 2>/dev/null || true
    exit 1
  fi
  status
  ;;
unbind)
  for g in "${gpus[@]}"; do
    for f in $(funcs_of "$g"); do
      p="/sys/bus/pci/devices/$f"
      [ "$(driver_of "$f")" = vfio-pci ] &&
        echo "$f" > /sys/bus/pci/drivers/vfio-pci/unbind 2>/dev/null || true
      echo > "$p/driver_override" 2>/dev/null || true
      [ -w "$p/reset_method" ] && echo default > "$p/reset_method" 2>/dev/null || true
      echo "$f" > /sys/bus/pci/drivers_probe 2>/dev/null || true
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
