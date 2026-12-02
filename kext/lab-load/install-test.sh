#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
#
# Instala el kext de laboratorio en /Library/Extensions, reconstruye la coleccion
# auxiliar (descartando rutas muertas de intentos previos), lo carga, captura el
# log, lo descarga y lo DESINSTALA. DEBE correr como root:
#     sudo kext/lab-load/install-test.sh
#
# Por que instalar en vez de `kmutil load -p /tmp/...`:
#  - Con firma ad-hoc sin Team ID, syspolicy no recuerda la aprobacion por ruta,
#    y una ruta de /tmp distinta cada vez vuelve a pedir permiso.
#  - `kmutil load` de una ruta suelta ademas arrastra rutas muertas que quedaron
#    registradas (error "failed to create bundle from path, unable to include").
#  - Instalar en /Library/Extensions da una ruta estable y fuerza reconstruir la
#    aux limpia. La aprobacion en Ajustes queda ligada a esa ruta fija.
#
# Si el kext hiciera panic al cargar, ningun script alcanza a descargarlo; por
# eso el kext es solo-C sin IOKit (ver fase-0.md). Revisa que verify.py pase.
set -uo pipefail
cd "$(dirname "$0")/../.."

if [ "$(id -u)" -ne 0 ]; then
  echo "Hay que correrlo como root: sudo $0" >&2
  exit 1
fi

src_bundle="${1:-$PWD/target/lab-load/PolarisProLabLoad.kext}"
bundle_id="cl.polarispro.lab.load"
dest="/Library/Extensions/PolarisProLabLoad.kext"

if [ ! -d "$src_bundle" ]; then
  echo "No existe el bundle: $src_bundle" >&2
  exit 1
fi

cleanup() {
  echo "== Desinstalando =="
  kmutil unload -b "$bundle_id" 2>/dev/null || true
  rm -rf "$dest"
  echo "   quitado de /Library/Extensions"
}
trap cleanup EXIT

echo "== Instalando en $dest =="
rm -rf "$dest"
cp -R "$src_bundle" "$dest"
chown -R root:wheel "$dest"

start_ts="$(date '+%Y-%m-%d %H:%M:%S')"

echo "== Cargando (kmutil load -z, salta aprobacion) =="
# -z/--no-authorization salta la verificacion de aprobacion de syspolicy. Es
# coherente aqui porque SIP tiene Kext Signing: disabled; una firma ad-hoc nunca
# va a quedar "aprobada" de forma estable por ruta. No se puede aprobar en Ajustes
# una ad-hoc sin Team ID de forma persistente, asi que saltamos ese chequeo.
if ! kmutil load -z -p "$dest"; then
  echo "kmutil load fallo pese a -z." >&2
fi

echo "== Esperando a que start() registre en el log =="
sleep 2

echo "== Log del kext (desde $start_ts) =="
log show --start "$start_ts" --predicate 'eventMessage CONTAINS "PolarisProLabLoad"' 2>/dev/null \
  | grep -iE "PolarisProLabLoad" || echo "(sin lineas; quizas no cargo)"

echo "== Estado cargado =="
kmutil showloaded 2>/dev/null | grep -i "$bundle_id" || echo "(no figura cargado)"
