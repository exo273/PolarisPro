#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
#
# Instala, prueba y desinstala PolarisProUC (IOUserClient, backend software; no
# toca la GPU). En este Tahoe x86_64 (OCLP) las kexts de terceros no cargan en
# caliente: entran en la colección auxiliar y se activan al reiniciar (fase-0.md).
#
#   sudo kext/user-client/install.sh install    # copia, encola y rehace la aux; luego reiniciar
#   sudo kext/user-client/install.sh check      # tras reiniciar: log, servicio y prueba del ABI
#   sudo kext/user-client/install.sh uninstall  # quita la kext; reiniciar
#
# Si el arranque fallara con la kext: arrancar en modo seguro (boot-arg -x desde
# el selector de OpenCore), que no carga la colección auxiliar, y desinstalar.
set -uo pipefail
cd "$(dirname "$0")/../.."

if [ "$(id -u)" -ne 0 ]; then
  echo "Hay que correrlo como root: sudo $0 [install|check|uninstall]" >&2
  exit 1
fi

mode="${1:-install}"
src="${2:-$PWD/target/user-client/PolarisProUC.kext}"
tool="$PWD/target/user-client/polaris-uc-test"
id="cl.polarispro.userclient"
dest="/Library/Extensions/PolarisProUC.kext"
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
  [ -d "$src" ] || { echo "No existe $src: corre antes bash kext/user-client/build.sh" >&2; exit 1; }
  # Antes de tocar nada: todos los símbolos deben resolverse contra el kernel.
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
    echo ">> Listo. REINICIA y luego: sudo $0 check"
  else
    echo ">> kmutil create falló; la kext no quedó en la aux (respaldo intacto)" >&2
    exit 1
  fi
  ;;
check)
  echo "== cargada =="
  if ! kmutil showloaded 2>/dev/null | grep "$id"; then
    # Como el kext de laboratorio (fase-0.md): si está en la aux pero no arrancó,
    # se pide por identificador; la personalidad IOResources matchea al cargar.
    echo "(no cargada; kmutil load -b $id)"
    kmutil load -b "$id" || true
    sleep 2
    kmutil showloaded 2>/dev/null | grep "$id" || { echo "(sigue sin cargar)"; exit 1; }
  fi
  echo "== servicio =="
  ioreg -r -c PolarisProUC -d 1 | head -6
  echo "== prueba del ABI =="
  "$tool"
  rc=$?
  # `log show` recorre todo el log del sistema y puede tardar minutos: va al
  # final y con límite de 30 s (macOS no trae timeout; perl alarm sí).
  echo "== log del kernel (últimos 15 min, máx. 30 s) =="
  perl -e 'alarm shift; exec @ARGV' 30 log show --last 15m --style compact \
    --predicate 'process == "kernel" AND (eventMessage CONTAINS "PolarisProUC" OR eventMessage CONTAINS "IOUC PolarisPro")' 2>/dev/null |
    grep -E "PolarisProUC|IOUC" || echo "(sin líneas o tardó demasiado)"
  exit "$rc"
  ;;
uninstall)
  kmutil unload -b "$id" 2>/dev/null || true
  rm -rf "$dest"
  rebuild_aux && echo ">> Quitada; reinicia para que salga de la aux."
  ;;
*)
  echo "Uso: $0 install | check | uninstall" >&2
  exit 1
  ;;
esac
