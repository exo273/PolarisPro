#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Revisa en el Mac los resultados de tools/polaris-linux.sh: corre las comparaciones
# contra la VBIOS de cada tarjeta y muestra un resumen.
#
#     bash scripts/revisar-linux.sh                 # la última corrida del USB
#     bash scripts/revisar-linux.sh <carpeta>       # una corrida concreta
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
export PATH="$HOME/.cargo/bin:$PATH"

usb=/Volumes/Ventoy/polaris
dir="${1:-}"
if [ -z "$dir" ]; then
  [ -f "$usb/resultados/ultimo.txt" ] || { echo "No encuentro $usb/resultados/ultimo.txt" >&2; exit 1; }
  # polaris-linux.sh guarda la ruta relativa al USB; los scripts viejos, la absoluta del live.
  dir="$usb/$(sed 's|.*/polaris/||' "$usb/resultados/ultimo.txt")"
fi
[ -d "$dir" ] || { echo "No existe $dir" >&2; exit 1; }
echo "== $dir"
echo
cat "$dir/resumen.txt" 2>/dev/null
echo

# Una corrida sin "fin:" no terminó: la máquina se colgó o se apagó a mitad.
fallas=0
if ! grep -q '^fin:' "$dir/resumen.txt" 2>/dev/null; then
  fallas=1
  echo "!! CORRIDA INCOMPLETA: último paso anotado: $(tail -n1 "$dir/resumen.txt" 2>/dev/null)"
  [ -f "$dir/vfio-bind-pasos.txt" ] && { echo "-- subpasos del bind"; cat "$dir/vfio-bind-pasos.txt"; }
  if [ -f "$dir/dmesg-vfio.txt" ]; then
    echo "-- últimas líneas de dmesg guardadas (sin audit)"
    grep -v ' audit' "$dir/dmesg-vfio.txt" | tail -n 8
  fi
  echo
fi

# Revisiones "kicker" (amdgpu.h, ASICID_IS_P2x/P3x) y Polaris12: cambian VddcPhase de ULV.
kicker() {
  case "$1:$2" in
  67df:e3 | 67df:e4 | 67df:e5 | 67df:e7 | 67df:ef | 6fdf:e7 | 6fdf:ef | 6fdf:ff) echo 1 ;;
  67df:e1 | 67df:f7 | 67ef:e0 | 67ef:e5 | 67ff:cf | 67ff:ef | 67ff:ff | 67ef:e2) echo 1 ;;
  6980:* | 6981:* | 6985:* | 6986:* | 6987:* | 698f:* | 6995:* | 6997:* | 699f:*) echo 1 ;;
  *) echo 0 ;;
  esac
}

paso() {
  local name="$1"; shift
  echo "---- $name"
  if "$@"; then
    echo "  => $name: OK"
  else
    echo "  => $name: DIFERENCIAS (código $?)"
    fallas=$((fallas + 1))
  fi
  echo
}

cargo build -q -p polaris-atombios --examples || exit 1
ex=target/debug/examples
for card in "$dir"/collect/*/; do
  [ -f "$card/facts.txt" ] || continue
  card="${card%/}"
  get() { sed -n "s/^$1=//p" "$card/facts.txt" | head -n1; }
  bdf="$(get bdf)"; dev="$(get device)"; rev="$(get revision)"
  echo "==== $bdf 1002:$dev rev $rev"
  rom="$card/vbios.rom"
  paso "VBIOS y memoria (linux-compare)" "$ex/linux-compare" "$card"
  smc="$dir/smc/${bdf//:/-}"
  if [ -f "$smc/smc-tables.bin" ]; then
    paso "SclkSetting y rangos (sclk-pll)" "$ex/sclk-pll" "$rom" "$smc"
    paso "niveles de sclk y memoria (pp-levels)" "$ex/pp-levels" "$rom" "$smc"
    # Capacidades PCIe medidas en el live; si faltan, las de pp-link por defecto.
    # puerto_amdgpu: lo que usa amdgpu como límite del puerto (en Intel, el enlace actual).
    gpu="$(get gpu_cap)"; port="$(get puerto_amdgpu)"; port="${port:-$(get puerto_cap)}"
    pcie="${gpu:-3,16},${port:-3,16}"
    # pcie_dpm: lo anota polaris-linux.sh; en corridas viejas, por la CPU del live.
    pdpm="$(get pcie_dpm)"
    if [ -z "$pdpm" ]; then
      pdpm=1
      grep -q "Intel" "$dir/sistema.txt" 2>/dev/null && pdpm=0
    fi
    paso "enlace PCIe, ULV y ACPI (pp-link, PCIE=$pcie PCIE_DPM=$pdpm)" \
      env PCIE="$pcie" PCIE_DPM="$pdpm" KICKER="$(kicker "$dev" "$rev")" "$ex/pp-link" "$rom" "$smc"
    paso "tiempos de memoria, ventilador y EVV (pp-tables)" \
      "$ex/pp-tables" "$rom" "$smc" "$card/facts.txt"
  else
    echo "  (sin volcado del SMC: no comparo la tabla DPM)"
    echo
  fi
done

# Fase 3.4: el ensayo y, si corrió, el POST real. Se recorre cada carpeta de tarjeta,
# no los resúmenes: si la máquina se colgó, post-resumen.txt no llega a existir.
resumenes_gfx=0
for t in "$dir"/post/*/ "$dir"/post-real/*/; do
  [ -d "$t" ] || continue
  t="${t%/}"
  f="$t/post-resumen.txt"
  echo "---- $(basename "$(dirname "$t")") ($(basename "$t"))"
  if [ -s "$f" ]; then
    cat "$f"
  else
    echo "!! sin post-resumen.txt: el proceso no terminó"
    fallas=$((fallas + 1))
    p="$dir/$(basename "$(dirname "$t")")-pasos.txt"
    [ -f "$p" ] && { echo "-- últimos pasos ($(basename "$p"))"; tail -n 12 "$p"; }
  fi
  m="$t/mc-firmware.txt"
  [ -s "$m" ] && { echo "-- firmware del MC"; cat "$m"; }
  c="$t/post-comprobacion.txt"
  if [ -s "$c" ]; then
    cat "$c"
    grep -q "^0 comprobación(es) fallaron" "$c" || fallas=$((fallas + 1))
  fi
  # Fase 3.6: A-G (microcódigos, anillos, fences, IH, MSI); H-K: doorbells, clear
  # state, KIQ y GART; L (fase 4): DPM/ventilador; M (--carga): 1 h de DMA con DPM;
  # N (--shader-probe): shaders gfx803 (golden de GFX y firma); O (--carga-gfx): carga GFX
  # con DPM y resultados comprobados; N5 es diagnóstico (DIAG, no cuenta).
  # P (--vmid1): directorio y tabla propios, IB SDMA VMID1 -> host; requiere K.
  # Q/R (--fase5): buffers de 64 KiB, copia bidireccional y remapeo con TLB invalidada.
  # S (--aislamiento): VMID1/VMID2, mismas VA y remap selectivo con datos distintos.
  # T (--vmid-sweep): los quince VMID 1-15, una página host por contexto y control cruzado.
  # U (--kcq): KCQ HWS con VMID8, runlist por la KIQ de J y fence en host.
  # Y (--recuperar): SDMA0 colgado; Y1 soft reset, Y2 reset del bus y arranque completo.
  # Cualquier FALLA o EMPEZADA (cuelgue) cuenta.
  g="$t/gfx.txt"
  if [ -s "$g" ]; then
    echo "-- GFX/SDMA (3.6)"
    cat "$g"
  fi
  r="$t/gfx-resumen.txt"
  if [ -s "$r" ]; then
    resumenes_gfx=$((resumenes_gfx + 1))
    cat "$r"
    grep -v ": DIAG " "$r" | grep -qE "FALLA|EMPEZADA" && fallas=$((fallas + 1))
    if grep -q '^vmid1: 1$' "$dir/sistema.txt" 2>/dev/null; then
      grep -q '^gfx-P: OK' "$r" || { echo '!! se pidió --vmid1 y P no pasó'; fallas=$((fallas + 1)); }
    fi
    if grep -q '^fase5: 1$' "$dir/sistema.txt" 2>/dev/null; then
      for etapa in P Q R; do
        grep -q "^gfx-$etapa: OK" "$r" || { echo "!! se pidió --fase5 y $etapa no pasó"; fallas=$((fallas + 1)); }
      done
    fi
    if grep -q '^aislamiento: 1$' "$dir/sistema.txt" 2>/dev/null; then
      grep -q '^gfx-S: OK' "$r" || { echo '!! se pidió --aislamiento y S no pasó'; fallas=$((fallas + 1)); }
    fi
    if grep -q '^sweep: 1$' "$dir/sistema.txt" 2>/dev/null; then
      grep -q '^gfx-T: OK' "$r" || { echo '!! se pidió --vmid-sweep y T no pasó'; fallas=$((fallas + 1)); }
    fi
    if grep -q '^kcq: 1$' "$dir/sistema.txt" 2>/dev/null; then
      grep -q '^gfx-J: OK' "$r" || { echo '!! se pidió --kcq y el control J (KIQ) no pasó'; fallas=$((fallas + 1)); }
      grep -q '^gfx-P: OK' "$r" || { echo '!! se pidió --kcq y el control P (VMID1) no pasó'; fallas=$((fallas + 1)); }
      grep -q '^gfx-U: OK (KCQ VMID8 vía runlist MEC:' "$r" || { echo '!! se pidió --kcq y U no pasó'; fallas=$((fallas + 1)); }
    fi
    if grep -q '^kcq2: 1$' "$dir/sistema.txt" 2>/dev/null; then
      grep -q '^gfx-W: OK' "$r" || { echo '!! se pidió --kcq2 y W no pasó'; fallas=$((fallas + 1)); }
    fi
    if grep -q '^tlb: 1$' "$dir/sistema.txt" 2>/dev/null; then
      grep -q '^gfx-V: OK' "$r" || { echo '!! se pidió --tlb y V no pasó'; fallas=$((fallas + 1)); }
    fi
    if grep -q '^fallos: 1$' "$dir/sistema.txt" 2>/dev/null; then
      grep -q '^gfx-X: OK' "$r" || { echo '!! se pidió --fallos y X no pasó'; fallas=$((fallas + 1)); }
    fi
    if grep -q '^recuperar: 1$' "$dir/sistema.txt" 2>/dev/null; then
      grep -q '^gfx-Y: OK' "$r" || { echo '!! se pidió --recuperar y Y no pasó'; fallas=$((fallas + 1)); }
    fi
    if grep -q '^recuperar_cp: 1$' "$dir/sistema.txt" 2>/dev/null; then
      grep -q '^gfx-Z: OK' "$r" || { echo '!! se pidió --recuperar-cp y Z no pasó'; fallas=$((fallas + 1)); }
    fi
    if grep -q '^recuperar_kcq: 1$' "$dir/sistema.txt" 2>/dev/null; then
      grep -q '^gfx-ZK: OK' "$r" || { echo '!! se pidió --recuperar-kcq y ZK no pasó'; fallas=$((fallas + 1)); }
    fi
  fi
  echo
done

# Pedir P/Q/R/S/T/U y no producir ningún informe GFX también es un fallo: una corrida
# con --sin-post, un POST omitido o un proceso muerto no puede terminar en 0.
if { grep -q '^vmid1: 1$' "$dir/sistema.txt" 2>/dev/null ||
  grep -q '^fase5: 1$' "$dir/sistema.txt" 2>/dev/null ||
  grep -q '^aislamiento: 1$' "$dir/sistema.txt" 2>/dev/null ||
  grep -q '^sweep: 1$' "$dir/sistema.txt" 2>/dev/null ||
  grep -q '^kcq: 1$' "$dir/sistema.txt" 2>/dev/null ||
  grep -q '^kcq2: 1$' "$dir/sistema.txt" 2>/dev/null ||
  grep -q '^tlb: 1$' "$dir/sistema.txt" 2>/dev/null ||
  grep -q '^fallos: 1$' "$dir/sistema.txt" 2>/dev/null ||
  grep -q '^recuperar: 1$' "$dir/sistema.txt" 2>/dev/null ||
  grep -q '^recuperar_cp: 1$' "$dir/sistema.txt" 2>/dev/null ||
  grep -q '^recuperar_kcq: 1$' "$dir/sistema.txt" 2>/dev/null; } &&
  [ "$resumenes_gfx" -eq 0 ]; then
  echo '!! se pidió VMID1/fase 5/aislamiento/sweep/KCQ pero post-real quedó sin gfx-resumen.txt'
  fallas=$((fallas + 1))
fi

# Paso previo a 3.6: mapeo DMA por la IOMMU, sin la GPU.
if [ -f "$dir/dma.txt" ]; then
  echo "---- DMA host/IOMMU (polaris-dma)"
  cat "$dir/dma.txt"
  grep -q "DMA host/IOMMU: OK" "$dir/dma.txt" || fallas=$((fallas + 1))
  echo
fi

echo "== $fallas comparación(es) con diferencias"
exit $((fallas > 0))
