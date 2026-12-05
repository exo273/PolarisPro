#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
#
# Carga el kext de laboratorio, captura su log y lo descarga, todo seguido.
# DEBE correr como root:  sudo kext/lab-load/load-test.sh
#
# Importante: si el kext provoca un panic al cargar, este script NO alcanza a
# descargarlo (el kernel cae en kmutil load). Por eso el kext es solo-C, sin
# IOKit ni vtables: el intento anterior con una clase IOService hizo NX fault
# dentro de OSKext::load. Antes de correr esto, revisa que `verify.py` pase.
set -uo pipefail
cd "$(dirname "$0")/../.."

if [ "$(id -u)" -ne 0 ]; then
  echo "Hay que correrlo como root: sudo $0" >&2
  exit 1
fi

src_bundle="${1:-$PWD/target/lab-load/PolarisProLabLoad.kext}"
bundle_id="cl.polarispro.lab.load"

if [ ! -d "$src_bundle" ]; then
  echo "No existe el bundle: $src_bundle" >&2
  exit 1
fi

# NUNCA hacemos chown del bundle que compila el build (quedaria root y el
# siguiente `cp` del build fallaria en silencio, dejando un Info.plist viejo).
# Copiamos a una ruta FIJA (no mktemp): con firma ad-hoc, macOS liga la
# aprobacion a la ruta, asi que una ruta estable evita volver a pedir permiso.
work="/private/tmp/polaris-lab-load"
bundle="$work/PolarisProLabLoad.kext"
rm -rf "$work"
mkdir -p "$work"
cp -R "$src_bundle" "$bundle"
chown -R root:wheel "$bundle"
echo "== Copia de trabajo: $bundle =="

echo "== Estado previo =="
kmutil showloaded 2>/dev/null | grep -i "$bundle_id" && {
  echo "Ya estaba cargado; lo descargo primero."
  kmutil unload -b "$bundle_id" || true
}

start_ts="$(date '+%Y-%m-%d %H:%M:%S')"
echo "== Cargando $bundle =="
# macOS no trae `timeout` de serie; usar gtimeout (MacPorts/coreutils) si esta.
timeout_bin=""
for cand in /opt/local/bin/gtimeout /usr/local/bin/gtimeout "$(command -v timeout 2>/dev/null)" "$(command -v gtimeout 2>/dev/null)"; do
  if [ -n "$cand" ] && [ -x "$cand" ]; then timeout_bin="$cand"; break; fi
done

# -z salta la aprobacion de syspolicy (SIP ya tiene Kext Signing: disabled; una
# firma ad-hoc nunca queda aprobada de forma estable por ruta).
if [ -n "$timeout_bin" ]; then
  "$timeout_bin" 60 kmutil load -z -p "$bundle" \
    || echo "kmutil load fallo o expiro. Reviso el log igualmente." >&2
else
  echo "(sin timeout disponible; kmutil directo)"
  kmutil load -z -p "$bundle" \
    || echo "kmutil load fallo. Reviso el log igualmente." >&2
fi

echo "== Esperando a que start() registre en el log =="
sleep 2

echo "== Log del kext (desde $start_ts) =="
log show --start "$start_ts" --predicate 'eventMessage CONTAINS "PolarisProLabLoad"' 2>/dev/null \
  | grep -iE "PolarisProLabLoad" || echo "(sin lineas; quizas no cargo)"

echo "== Estado cargado =="
kmutil showloaded 2>/dev/null | grep -i "$bundle_id" || echo "(no figura cargado)"

echo "== Descargando =="
kmutil unload -b "$bundle_id" || echo "unload fallo (quizas no estaba cargado)"

echo "== Estado final =="
kmutil showloaded 2>/dev/null | grep -i "$bundle_id" && echo "AUN CARGADO (revisar)" || echo "descargado, ok"
