#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
#
# Instala, comprueba y desinstala PolarisProHW (sonda MMIO de SOLO LECTURA de la
# RX 580). El kext entra en la colección auxiliar y se activa al reiniciar; solo
# lee registros si el arranque trae el boot-arg `polarispro_hw=1`.
#
#   sudo kext/hw-probe/install.sh install    # copia, encola y rehace la aux; reiniciar
#   sudo kext/hw-probe/install.sh check      # tras reiniciar: servicio, registros y log
#   sudo kext/hw-probe/install.sh uninstall  # quita la kext; reiniciar
#   sudo kext/hw-probe/install.sh sdma1 1|2  # paso 3 (requiere polarispro_hw=2)
#
# Recuperación: arrancar sin `polarispro_hw=1` (el probe falla y no mapea nada) o
# en modo seguro (-x), que no carga la colección auxiliar.
set -uo pipefail
cd "$(dirname "$0")/../.."

if [ "$(id -u)" -ne 0 ]; then
  echo "Hay que correrlo como root: sudo $0 [install|check|uninstall]" >&2
  exit 1
fi

mode="${1:-install}"
src="$PWD/target/hw-probe/PolarisProHW.kext"
id="cl.polarispro.hwprobe"
dest="/Library/Extensions/PolarisProHW.kext"
aux="/Library/KernelCollections/AuxiliaryKernelExtensions.kc"

rebuild_aux() {
  cp "$aux" "$aux.bak.$(date +%s)" 2>/dev/null || true
  kmutil create -z -a x86_64 -n aux \
    -k /System/Library/Kernels/kernel \
    -B /System/Library/KernelCollections/BootKernelExtensions.kc \
    -S /System/Library/KernelCollections/SystemKernelExtensions.kc \
    -A "$aux" \
    -r /Library/Extensions \
    -r /Library/Apple/System/Library/Extensions \
    --allow-missing-kdk
}

case "$mode" in
install)
  [ -d "$src" ] || { echo "No existe $src: corre antes bash kext/hw-probe/build.sh" >&2; exit 1; }
  if kmutil libraries -p "$src" 2>&1 | grep -qiE "unresolved|not found|could not"; then
    echo "kmutil libraries informa símbolos sin resolver; no instalo" >&2
    exit 1
  fi
  rm -rf "$dest"
  cp -R "$src" "$dest"
  chown -R root:wheel "$dest"
  echo "== encolar (kmutil load -z) =="
  kmutil load -z -p "$dest" || true
  echo "== rehacer la colección auxiliar (respaldo en $aux.bak.*) =="
  if rebuild_aux; then
    echo ">> Listo. Reinicia CON polarispro_hw=1 y luego: sudo $0 check"
  else
    echo ">> kmutil create falló; la kext no quedó en la aux (respaldo intacto)" >&2
    exit 1
  fi
  ;;
check)
  echo "== boot-args =="
  sysctl -n kern.bootargs
  echo "== cargada =="
  kmutil showloaded 2>/dev/null | grep "$id" || echo "(no cargada)"
  echo "== servicio y registros =="
  if ! ioreg -r -c PolarisProHW -d 1 -w0 | grep -E 'PolarisProHW|_STATUS|_CNTL|_STAT|FB_LOCATION|MEMSIZE|MMIOBytes'; then
    echo "(sin servicio: falta el boot-arg o la kext no matcheó)"
  fi
  echo "== drivers de Apple sobre la RX 580 =="
  ioreg -r -n display@0 -d 2 -w0 | grep -E '^\s*\| \+-o|^\s*\+-o' | sed -E 's/<class ([A-Za-z0-9_]+).*/\1/'
  echo "== log del kernel (últimos 15 min, máx. 30 s) =="
  perl -e 'alarm shift; exec @ARGV' 30 log show --last 15m --style compact \
    --predicate 'process == "kernel" AND eventMessage CONTAINS "PolarisProHW"' 2>/dev/null |
    grep PolarisProHW || echo "(sin líneas o tardó demasiado)"
  ;;
sdma1)
  sync
  "$PWD/target/hw-probe/sdma1-test" "${2:-1}"
  rc=$?
  sync
  echo "== estado tras la prueba =="
  ioreg -r -c PolarisProHW -d 1 -w0 | grep -E 'SDMA1_STATUS_REG|SDMA1_F32_CNTL'
  perl -e 'alarm shift; exec @ARGV' 30 log show --last 2m --style compact \
    --predicate 'process == "kernel" AND eventMessage CONTAINS "PolarisProHW: SDMA1"' 2>/dev/null |
    grep PolarisProHW || true
  exit "$rc"
  ;;
uninstall)
  rm -rf "$dest"
  rebuild_aux && echo ">> Quitada; reinicia para que salga de la aux."
  ;;
*)
  echo "Uso: $0 install | check | uninstall" >&2
  exit 1
  ;;
esac
