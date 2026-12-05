#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
#
# En este Tahoe x86_64 (OCLP) las kexts de terceros NO cargan en caliente:
# `kmutil load` las mete en la coleccion auxiliar y se activan AL REINICIAR
# ("Loading extension(s): ... requires a reboot"). Por eso el flujo es en dos
# pasos, con un reinicio en medio:
#
#   sudo kext/lab-load/install-test.sh install   # instala y encola; luego reinicia
#   (reiniciar la maquina)
#   sudo kext/lab-load/install-test.sh check      # lee el log de arranque y desinstala
#
# El kext es solo-C sin IOKit (ver fase-0.md): si hiciera panic al arrancar, el
# arranque caeria. Esta solo-C justamente para que el start en kernel sea minimo.
set -uo pipefail
cd "$(dirname "$0")/../.."

if [ "$(id -u)" -ne 0 ]; then
  echo "Hay que correrlo como root: sudo $0 [install|check|uninstall]" >&2
  exit 1
fi

mode="${1:-install}"
src_bundle="${2:-$PWD/target/lab-load/PolarisProLabLoad.kext}"
bundle_id="cl.polarispro.lab.load"
dest="/Library/Extensions/PolarisProLabLoad.kext"

uninstall() {
  kmutil unload -b "$bundle_id" 2>/dev/null || true
  rm -rf "$dest"
  echo "Desinstalado de /Library/Extensions."
}

case "$mode" in
  install)
    [ -d "$src_bundle" ] || { echo "No existe el bundle: $src_bundle" >&2; exit 1; }
    echo "== Instalando en $dest =="
    rm -rf "$dest"
    cp -R "$src_bundle" "$dest"
    chown -R root:wheel "$dest"
    echo "== Encolando en la coleccion auxiliar (kmutil load -z) =="
    # -z salta la aprobacion de syspolicy; SIP ya tiene Kext Signing: disabled.
    kmutil load -z -p "$dest" || true

    echo "== Reconstruyendo la coleccion auxiliar (kmutil create -z) =="
    # kmutil load -z NO regenera la aux .kc, y `kmutil rebuild` pide aprobacion
    # biometrica (falla en un Mac Pro sin Touch ID: "Biometry is not available").
    # `kmutil create -n aux -z` reconstruye la aux saltando esa aprobacion
    # (-z = --no-authorization), desde /Library/Extensions (zfs, highpoint y la
    # nuestra). Respaldo la aux antes por si algo sale mal.
    aux="/Library/KernelCollections/AuxiliaryKernelExtensions.kc"
    bootkc="/System/Library/KernelCollections/BootKernelExtensions.kc"
    syskc="/System/Library/KernelCollections/SystemKernelExtensions.kc"
    kernel="/System/Library/Kernels/kernel"   # x86_64 real (OCLP)
    cp "$aux" "$aux.bak.$(date +%s)" 2>/dev/null || true
    # Para resolver los KPI del kernel (com.apple.kpi.iokit, etc.) hay que darle
    # la boot y la system collection con -B/-S; si no, falla al linkear deps.
    # Los repos son los mismos que usa el arranque para la aux.
    if kmutil create -z -a x86_64 -n aux \
         -k "$kernel" \
         -B "$bootkc" -S "$syskc" -A "$aux" \
         -r /Library/Extensions \
         -r /Library/Apple/System/Library/Extensions \
         --allow-missing-kdk; then
      echo "   aux reconstruida"
    else
      echo "   create fallo; revisar salida de arriba (la aux .bak quedo de respaldo)"
    fi

    echo "== Verifico que quede en la coleccion auxiliar de /Library =="
    # La aux .kc del sistema esta protegida por SIP; miramos la fecha para ver si
    # se regenero recien (incluye nuestra kext) y confirmamos la instalacion.
    ls -la /Library/KernelCollections/AuxiliaryKernelExtensions.kc 2>/dev/null \
      || echo "   (no pude leer la aux .kc)"
    echo "   Instalada en: $dest"
    ls -ld "$dest" 2>/dev/null
    echo
    echo ">> La kext quedo ENCOLADA. REINICIA la maquina ahora."
    echo ">> Tras reiniciar, corre:  sudo kext/lab-load/install-test.sh check"
    ;;

  check)
    echo "== Buscando el log de arranque del kext =="
    # Desde el ultimo arranque: el start del kext corre al cargar la aux en boot.
    boot_ts="$(sysctl -n kern.boottime 2>/dev/null | sed -n 's/.*sec *= *\([0-9][0-9]*\).*/\1/p' | head -1)"
    if [ -n "$boot_ts" ]; then
      start_arg="$(date -r "$boot_ts" '+%Y-%m-%d %H:%M:%S')"
    else
      start_arg="$(date -v-30M '+%Y-%m-%d %H:%M:%S')"
    fi
    echo "   desde: $start_arg"
    log show --start "$start_arg" --predicate 'eventMessage CONTAINS "PolarisProLabLoad"' 2>/dev/null \
      | grep -iE "PolarisProLabLoad" || echo "(sin lineas; revisar si cargo en el arranque)"

    echo "== Estado cargado =="
    kmutil showloaded 2>/dev/null | grep -i "$bundle_id" || echo "(no figura cargado)"
    echo
    echo ">> check NO desinstala (para conservar evidencia)."
    echo ">> Cuando quieras sacarla:  sudo kext/lab-load/install-test.sh uninstall  (y reiniciar)"
    ;;

  uninstall)
    uninstall
    ;;

  *)
    echo "Modo desconocido: $mode. Uso: install | check | uninstall" >&2
    exit 1
    ;;
esac
