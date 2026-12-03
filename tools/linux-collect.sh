#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
#
# Recoge, en un Linux live con amdgpu cargado, lo que el driver de Linux ve de
# cada Polaris: VBIOS, tabla PowerPlay, niveles DPM, memoria, conectores y dos
# registros (MC_SEQ_MISC0 y BIOS_SCRATCH_4). Luego se compara en el Mac con:
#     cargo run -p polaris-atombios --example linux-compare -- <dir-de-la-tarjeta>
#
# Uso (como root):  sudo bash tools/linux-collect.sh [dir-salida]
# Sin argumento guarda en resultados/collect-<fecha>/ junto a este script.
#
# Solo lee. Lo único que escribe en el sistema es el interruptor sysfs `rom`
# (1 para poder leer la ROM, 0 al terminar), como pide el kernel.
set -uo pipefail

[ "$(id -u)" -eq 0 ] || { echo "Hay que correrlo como root" >&2; exit 1; }
# /proc/modules en vez de `lsmod | grep -q`: con pipefail, grep -q puede
# hacer que lsmod reciba SIGPIPE y la tubería devuelva 141 aunque amdgpu esté.
grep -q '^amdgpu ' /proc/modules || { echo "amdgpu no está cargado" >&2; exit 1; }
mountpoint -q /sys/kernel/debug || mount -t debugfs none /sys/kernel/debug

here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-$here/resultados/collect-$(date +%Y%m%d-%H%M%S)}"
mkdir -p "$out"

# IDs de Polaris10/11/12 y VegaM, tomados de amdgpu_drv.c (linux 0810bd27d7bb).
POLARIS_IDS=" 67c0 67c1 67c2 67c4 67c7 67c8 67c9 67ca 67cc 67cf 67d0 67d4 67df 6fdf \
67e0 67e1 67e3 67e7 67e8 67e9 67eb 67ef 67ff \
6980 6981 6985 6986 6987 698f 6995 6997 699f 694c 694e 694f "

# Registros: offset en dwords (polaris-regs) y nombre.
REGS="a80:MC_SEQ_MISC0 5cd:BIOS_SCRATCH_4 2004:GRBM_STATUS"

found=0
for dev in /sys/bus/pci/devices/*; do
  [ "$(cat "$dev/vendor")" = "0x1002" ] || continue
  id="$(sed 's/^0x//' "$dev/device")"
  case "$POLARIS_IDS" in *" $id "*) ;; *) continue ;; esac
  bdf="$(basename "$dev")"
  [ "$(basename "$(readlink -f "$dev/driver")")" = "amdgpu" ] || { echo "$bdf: no usa amdgpu; salto"; continue; }
  found=$((found + 1))
  sub="$(sed 's/^0x//' "$dev/subsystem_vendor"):$(sed 's/^0x//' "$dev/subsystem_device")"
  d="$out/${bdf//:/-}_${id}_${sub/:/-}"
  mkdir -p "$d"
  echo "== $bdf (1002:$id, subsistema $sub) -> $d"
  facts="$d/facts.txt"
  {
    echo "bdf=$bdf"
    echo "device=$id"
    echo "subsystem=$sub"
    echo "revision=$(sed 's/^0x//' "$dev/revision")"
    echo "kernel=$(uname -r)"
  } > "$facts"

  echo 1 > "$dev/rom" && cat "$dev/rom" > "$d/vbios.rom"; echo 0 > "$dev/rom"

  for f in pp_table pp_dpm_sclk pp_dpm_mclk pp_dpm_pcie mem_info_vram_total mem_info_vram_vendor; do
    [ -r "$dev/$f" ] && cat "$dev/$f" > "$d/$f" 2>/dev/null
  done

  # La carpeta debugfs de esta tarjeta es la que nombra su BDF.
  dri=""
  for n in /sys/kernel/debug/dri/*/name; do
    grep -q "$bdf" "$n" 2>/dev/null && { dri="$(dirname "$n")"; break; }
  done
  if [ -n "$dri" ] && [ -r "$dri/amdgpu_regs" ]; then
    for r in $REGS; do
      dword="${r%%:*}"; name="${r#*:}"
      val="$(dd if="$dri/amdgpu_regs" bs=4 skip=$((16#$dword)) count=1 2>/dev/null | od -An -tx4 | tr -d ' ')"
      echo "reg.$name=0x$val" >> "$facts"
    done
  else
    echo "  (sin debugfs amdgpu_regs; no leo registros)"
  fi

  for c in "$dev"/drm/card*/card*-*; do
    [ -e "$c" ] || continue
    name="$(basename "$c")"
    echo "connector=${name#card*-} status=$(cat "$c/status")" >> "$facts"
  done

  dmesg | grep -iE "amdgpu.*($bdf|VRAM|vram|GDDR)" > "$d/dmesg.txt" || true
  lspci -nn -vvv -s "$bdf" > "$d/lspci.txt" 2>/dev/null || true
  (cd "$d" && rm -f SHA256SUMS && sha256sum -- * > SHA256SUMS.tmp && mv SHA256SUMS.tmp SHA256SUMS)
  cat "$facts"
done

[ "$found" -gt 0 ] || { echo "No encontré ninguna Polaris con amdgpu" >&2; exit 1; }
echo "Listo: $found tarjeta(s) en $out"
