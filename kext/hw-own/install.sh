#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
#
# Instala, comprueba y desinstala PolarisProOwn (reclama la RX 580 frente a los drivers
# AMD de Apple). Entra en la colección auxiliar y solo actúa en un arranque con
# `polarispro_own=1`: sin ese boot-arg su probe falla y Apple toma la tarjeta como
# siempre, así que basta arrancar desde el EFI interno para volver a la normalidad.
#
#   sudo kext/hw-own/install.sh install    # copia, encola y rehace la aux
#   sudo kext/hw-own/install.sh check      # tras reiniciar con polarispro_own=1
#   sudo kext/hw-own/install.sh uninstall  # quita la kext; reiniciar
#   sudo kext/hw-own/install.sh sdma1      # prueba de relleno SDMA1 (una vez por arranque)
set -uo pipefail
cd "$(dirname "$0")/../.."

if [ "$(id -u)" -ne 0 ]; then
  echo "Hay que correrlo como root: sudo $0 [install|check|sdma1|uninstall]" >&2
  exit 1
fi

mode="${1:-install}"
src="$PWD/target/hw-own/PolarisProOwn.kext"
id="cl.polarispro.hwown"
dest="/Library/Extensions/PolarisProOwn.kext"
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
  [ -d "$src" ] || { echo "No existe $src: corre antes bash kext/hw-own/build.sh" >&2; exit 1; }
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
    echo ">> Listo. Sin polarispro_own=1 no hace nada; con la USB de laboratorio: sudo $0 check"
  else
    echo ">> kmutil create falló; la kext no quedó en la aux (respaldo intacto)" >&2
    exit 1
  fi
  ;;
check)
  echo "== boot-args =="
  sysctl -n kern.bootargs
  echo "== kexts cargadas (PolarisPro y AMD) =="
  kmutil showloaded 2>/dev/null | grep -Ei "$id|polarispro|AMD" || echo "(ninguna)"
  echo "== servicios sobre la RX 580 =="
  ioreg -r -n display@0 -d 2 -w0 | grep -E '^\s*\| \+-o|^\s*\+-o' | sed -E 's/<class ([A-Za-z0-9_]+).*/\1/'
  echo "== categorías de PolarisProOwn =="
  ioreg -r -c PolarisProOwn -d 1 -w0 -l | grep -E '"IOMatchCategory"' || echo "(sin servicio)"
  echo "== framebuffers y pantallas =="
  ioreg -r -c IOFramebuffer -d 1 -w0 | grep -E '<class' || echo "(ningún IOFramebuffer)"
  system_profiler SPDisplaysDataType 2>/dev/null | sed -n '1,30p'
  echo "== log del kernel (últimos 15 min, máx. 30 s) =="
  perl -e 'alarm shift; exec @ARGV' 30 log show --last 15m --style compact \
    --predicate 'process == "kernel" AND (eventMessage CONTAINS "PolarisPro" OR eventMessage CONTAINS[c] "AMD")' 2>/dev/null |
    grep -vE 'PolarisProHW: [A-Z0-9_]+ \(' | tail -40 || echo "(sin líneas o tardó demasiado)"
  ;;
batch)
  kmutil showloaded 2>/dev/null | grep -E "cl\.polarispro\.hwown \(0\.3\.0\)" > /dev/null || {
    echo "Se requiere PolarisProOwn 0.3.0 cargado: no se ejecuta el lote" >&2; exit 1;
  }
  args=" $(sysctl -n kern.bootargs) "
  for flag in polarispro_own=1 polarispro_sdma1_write=1 polarispro_hw=1; do
    [[ "$args" == *" $flag "* ]] || { echo "Falta $flag: no se ejecuta el lote" >&2; exit 1; }
  done
  base="$PWD/target/hw-own/diagnosticos"
  mkdir -p "$base" || exit 1
  umask 077
  out=$(mktemp -d "$base/lote.XXXXXX") || exit 1
  echo "Resultados: $out"
  run_stage() {
    local name=$1 rc=0
    shift
    printf 'EMPEZADA %s\n' "$name" >> "$out/etapas.txt"
    sync
    "$@" 2>&1 | tee "$out/$name.txt" || rc=$?
    printf '%s %s (%s)\n' "$([ "$rc" -eq 0 ] && echo OK || echo FALLA)" "$name" "$rc" >> "$out/etapas.txt"
    sync
    return "$rc"
  }
  run_stage captura bash kext/hw-own/collect.sh "$out" || exit 1
  run_stage preflight "$PWD/target/hw-own/own-sdma1" preflight || exit 1
  run_stage sdma1 "$PWD/target/hw-own/own-sdma1" || exit 1
  printf 'FIN\n' >> "$out/etapas.txt"
  sync
  ;;
preflight)
  exec "$PWD/target/hw-own/own-sdma1" preflight
  ;;
sdma1)
  sync
  "$PWD/target/hw-own/own-sdma1"
  rc=$?
  sync
  echo "== log del kernel =="
  perl -e 'alarm shift; exec @ARGV' 30 log show --last 2m --style compact \
    --predicate 'process == "kernel" AND eventMessage CONTAINS "PolarisProOwn: "' 2>/dev/null |
    grep -E 'SDMA1|ventana' || true
  exit "$rc"
  ;;
uninstall)
  rm -rf "$dest"
  rebuild_aux && echo ">> Quitada; reinicia para que salga de la aux."
  ;;
*)
  echo "Uso: $0 install | check | preflight | batch | sdma1 | uninstall" >&2
  exit 1
  ;;
esac
