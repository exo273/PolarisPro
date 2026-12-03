#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
#
# Todas las pruebas de la fase 3 en el Linux live, en dos tandas. Como root, desde la
# carpeta polaris del USB (ahí están los binarios y este script):
#
#     sudo bash linux-run-all.sh antes   # 1) en la consola, con pantalla y amdgpu
#     bash linux-ssh.sh                  # 2) en la consola: abre SSH
#     sudo bash linux-run-all.sh vfio    # 3) por SSH: la pantalla se apaga
#     sudo bash linux-run-all.sh volver  # 4) por SSH, opcional: vuelve a amdgpu
#
# | tanda  | prueba                                              | paso |
# |--------|-----------------------------------------------------|------|
# | antes  | linux-collect.sh (VBIOS, PowerPlay, memoria)        | 2    |
# | antes  | polaris-mmio: MMIO y SMC/PCIE por amdgpu, guarda    | 3.1, 3.2 |
# | antes  | polaris-fwcheck: plan de firmware contra amdgpu     | 3.5  |
# | antes  | polaris-smcdump: tablas de amdgpu en la RAM del SMC | 4    |
# | vfio   | polaris-vfio: config, MMIO, SMC y PCIE desde Rust   | 3.3  |
#
# La fase vfio necesita IOMMU (VT-d/AMD-Vi activo en la BIOS) o un kernel con
# CONFIG_VFIO_NOIOMMU=y. Si no hay ninguno, linux-vfio.sh bind se detiene antes
# de apagar la pantalla y deja el motivo en resultados.
#
# Los resultados quedan en resultados/<fecha>/ junto al script; resumen.txt tiene una
# línea por prueba. Traer esa carpeta al Mac.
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

[ "$(id -u)" -eq 0 ] || { echo "Hay que correrlo como root (sudo)" >&2; exit 1; }
here="$(cd "$(dirname "$0")" && pwd)"
cmd="${1:-}"

# exFAT no guarda el bit de ejecución: se copian los binarios a /tmp.
bin=/tmp/polaris-bin
mkdir -p "$bin"
for b in polaris-mmio polaris-vfio polaris-fwcheck polaris-smcdump; do
  src="$here/$b"
  [ -f "$src" ] || src="$here/../target/x86_64-unknown-linux-musl/release/$b"
  [ -f "$src" ] || { echo "falta $b" >&2; exit 1; }
  cp "$src" "$bin/$b" && chmod +x "$bin/$b"
done

# Carpeta de resultados: nueva en "antes", la última en las demás (exFAT: sin symlinks).
mkdir -p "$here/resultados"
if [ "$cmd" = antes ]; then
  out="$here/resultados/$(date +%Y%m%d-%H%M%S)"
  mkdir -p "$out"
  echo "$out" > "$here/resultados/ultimo.txt"
else
  out="$(cat "$here/resultados/ultimo.txt" 2>/dev/null)"
  [ -d "$out" ] || { echo "Primero: sudo bash $0 antes" >&2; exit 1; }
fi

# run <nombre> <orden...>: guarda la salida y anota OK/FALLA en el resumen.
# Si ya hay una salida con ese nombre, la nueva lleva la hora: nunca se pisa una
# salida vieja. El resumen anota la hora de inicio antes de correr, así una prueba
# que se cuelga deja rastro.
run() {
  local name="$1"; shift
  local file="$out/$name.txt"
  [ -e "$file" ] && file="$out/$name-$(date +%H%M%S).txt"
  echo "===== $name -> $(basename "$file")"
  echo "$name: empieza $(date +%H:%M:%S)" >> "$out/resumen.txt"
  sync
  "$@" 2>&1 | tee "$file"
  local rc="${PIPESTATUS[0]}"
  local verdict=OK
  [ "$rc" -eq 0 ] || verdict="FALLA (código $rc)"
  [ "$rc" -eq 124 ] && verdict="FALLA (pasó el tiempo límite)"
  echo "$name: $verdict" | tee -a "$out/resumen.txt"
  sync
  return "$rc"
}

case "$cmd" in
antes)
  # /proc/modules en vez de `lsmod | grep -q`: con pipefail, grep -q puede
  # hacer que lsmod reciba SIGPIPE y la tubería devuelva 141 aunque amdgpu esté.
  grep -q '^amdgpu ' /proc/modules || { echo "amdgpu no está cargado" >&2; exit 1; }
  mountpoint -q /sys/kernel/debug || mount -t debugfs none /sys/kernel/debug
  { uname -a; date; } > "$out/sistema.txt"
  run collect bash "$here/linux-collect.sh" "$out/collect"
  run mmio "$bin/polaris-mmio" --save "$out/esperados.txt"
  fw="/tmp/polaris-fw"
  rm -rf "$fw" && mkdir -p "$fw"
  for f in /lib/firmware/amdgpu/polaris* /lib/firmware/amdgpu/vegam*; do
    [ -e "$f" ] || continue
    n="$(basename "$f")"
    case "$n" in
    *.zst) zstd -qdc "$f" > "$fw/${n%.zst}" ;;
    *.xz) xz -dc "$f" > "$fw/${n%.xz}" ;;
    *) cp "$f" "$fw/$n" ;;
    esac
  done
  pacman -Q linux-firmware-amdgpu linux-firmware 2>/dev/null > "$out/linux-firmware.txt"
  run fwcheck "$bin/polaris-fwcheck" "$fw"
  run smcdump "$bin/polaris-smcdump" "$out/smc"
  echo
  echo "Siguiente: bash $here/linux-ssh.sh (sin sudo) y entrar por SSH."
  ;;
vfio)
  en_ssh || { echo "Córrelo por SSH: la pantalla se va a apagar" >&2; exit 1; }
  if run vfio-bind bash "$here/linux-vfio.sh" bind; then
    # Límite de 60 s: si la GPU no responde, el proceso se corta y queda el último paso.
    run vfio timeout -k 5 60 "$bin/polaris-vfio" --expect "$out/esperados.txt" \
      --pasos "$out/vfio-pasos.txt"
    echo
    echo "La tarjeta queda en vfio-pci. Para volver: sudo bash $0 volver (o reiniciar)."
  else
    echo "vfio: NO EJECUTADO (el bind falló; la GPU sigue en su driver)" |
      tee "$out/vfio.txt" | tee -a "$out/resumen.txt"
  fi
  dmesg | tail -n 80 > "$out/dmesg-vfio.txt"
  ;;
volver)
  run vfio-unbind bash "$here/linux-vfio.sh" unbind
  ;;
*)
  sed -n '4,20p' "$0" | sed 's/^# \{0,1\}//'
  exit 2
  ;;
esac
echo
echo "== resumen ($out)"
cat "$out/resumen.txt"
sync
