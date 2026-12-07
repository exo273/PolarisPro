#!/bin/bash
# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
#
# Todas las pruebas de Linux en una sola orden, sin SSH. En el CachyOS live, en una
# terminal, desde la carpeta polaris del USB:
#
#     sudo bash polaris-linux.sh                 # corre todo y reinicia al terminar
#     sudo bash polaris-linux.sh --sin-reiniciar # igual, pero no reinicia
#     sudo bash polaris-linux.sh --sin-vfio      # solo las pruebas con amdgpu
#     sudo bash polaris-linux.sh --sin-post      # todo menos el POST real
#     sudo bash polaris-linux.sh --carga         # además, 60 min de carga con DPM (fase 4)
#     sudo bash polaris-linux.sh --carga=10      # igual, 10 minutos
#     sudo bash polaris-linux.sh --shader-probe  # escalera de shaders gfx803 N1-N5; sin estrés
#     sudo bash polaris-linux.sh --carga-gfx     # N y además 10 min de shaders GFX con DPM (O)
#     sudo bash polaris-linux.sh --vmid1         # etapa P: SDMA con VMID1 y tabla de páginas propia
#     sudo bash polaris-linux.sh --fase5          # P + Q: buffers reales + R: remapeo sparse
#     sudo bash polaris-linux.sh --aislamiento    # P/Q/R + S: aislar VMID1/VMID2 y remap selectivo
#     sudo bash polaris-linux.sh --vmid-sweep    # T: los quince VMID 1-15 con páginas host separadas
#     sudo bash polaris-linux.sh --kcq           # U: KCQ HWS VMID8, registrada por la KIQ de J
#     sudo bash polaris-linux.sh --kcq2          # W: dos colas KCQ concurrentes (VMID8 + VMID9), cada una fencea
#     sudo bash polaris-linux.sh --tlb            # V: preservación de la TLB de VMID2 (stale / invalidación por VMID)
#     sudo bash polaris-linux.sh --fallos         # X: fallo de página no residente y de protección, IV en el IH,
#                                                 # limpieza, residencia + invalidación y reenvío (VMID3)
#     sudo bash polaris-linux.sh --fase5-completa # P/Q/R/S/V + T + U + W + X en una sola corrida VFIO
#     sudo bash polaris-linux.sh --recuperar-cp   # Z: GFX0 WAIT_REG_MEM, soft reset CP; fallback bus
#     sudo bash polaris-linux.sh --recuperar-kcq  # ZK: KCQ HWS colgada, reset_queues por la KIQ y
#                                                 # reset del bus con las páginas host aún mapeadas
#     sudo bash polaris-linux.sh --recuperar      # Y: SDMA0 colgado a propósito; Y1 soft reset del SDMA,
#                                                 # Y2 reset del bus por VFIO + POST/MC/SMU otra vez
#     sudo bash polaris-linux.sh --kcq --diag-post-reset # al timeout captura el fault GMC pre-reset
#                                                        # y luego un estado post-reset (no el original)
#     sudo bash polaris-linux.sh --fase5-completa --diag-w # al timeout de W: fault GMC + CPC + slots
#                                                          # HQD MEC1/pipe0 antes del reset
#
# --carga-gfx (etapa O) es la prueba de cierre de la fase 4: shaders en todos los CU
# con resultados comprobados por el host. Pasó en 20261205-001519. No se combina con
# --carga.
# --carga usa los motores SDMA y la memoria. No carga shaders GFX, por lo que no
# satisface por sí sola el criterio final de una hora de trabajo del núcleo.
#
# Qué hace, en orden:
#
# | paso | qué                                                  | fase |
# |------|------------------------------------------------------|------|
# | 0    | instala lo que falte (pacman), anota el sistema      |      |
# | 1    | collect: VBIOS, PowerPlay, DPM, memoria, PCIe        | 2, 4 |
# | 2    | polaris-mmio: registros por Rust contra amdgpu       | 3.1, 3.2 |
# | 3    | polaris-fwcheck: firmware que elige Rust vs amdgpu   | 3.5  |
# | 4    | polaris-smcdump: tablas del SMC, fusibles y registros | 4    |
# | 5    | vfio: saca a amdgpu, lee la GPU por VFIO desde Rust  | 3.3  |
# | 5b   | polaris-dma: IOMMU, mapear/desmapear 64 KiB (sin GPU) | 3.6 previo |
# | 6    | polaris-post: ASIC_Init en ensayo (no escribe)       | 3.4  |
# | 7    | polaris-post --real: POST, firmware del MC, comprobar | 3.4, 3.5 |
# | 7b   | (mismo proceso) microcódigos por el SMU, anillos SDMA0/GFX/SDMA1, fences, IH, MSI; extras: doorbells, clear state, KIQ, GART | 3.6+ |
# | 7c   | (mismo proceso) L: DPM; M (--carga); N (--shader-probe); O (--carga-gfx); P (--vmid1); Q/R (--fase5); S (--aislamiento); V (--tlb): TLB VMID2; T (--vmid-sweep): VMID 1-15; U (--kcq): cola de usuario; W (--kcq2): 2 colas concurrentes; X (--fallos): fallos de VM y recuperación; Y (--recuperar): motor colgado, soft reset y reset del bus | 4, 5 |
# | 8    | guarda el resumen y reinicia                         |      |
#
# El paso 7 escribe en la GPU. Solo corre si la tarjeta quedó sin POST (vfio-pci la
# resetea al cerrarla) y el ensayo no tuvo errores de acceso. Después del POST carga el
# firmware del MC (el de linux-firmware del live), primero en ensayo y luego real. Si se cuelga, el PC se
# reinicia solo; al reiniciar, la BIOS del PC vuelve a hacer el POST.
#
# El paso 5 apaga la pantalla. Por eso el script se relanza como servicio de systemd:
# sigue corriendo aunque se cierre el escritorio, y no hace falta SSH. Si no hay IOMMU
# (VT-d + intel_iommu=on), el paso 5 se salta sin tocar la pantalla.
#
# Si algo se cuelga:
# - cada prueba tiene tiempo límite;
# - un reloj general reinicia la máquina pasados POLARIS_LIMITE segundos (900);
# - durante VFIO, un cuelgue del kernel hace panic y reinicio en 10 s.
# Cada paso se anota en el USB y se baja al disco antes de darlo.
#
# Los resultados quedan en resultados/<fecha>/ junto al script (resumen.txt, una
# línea por prueba). En el Mac: scripts/revisar-linux.sh.
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
self="$here/$(basename "$0")"
unit=polaris-linux
reiniciar=1
vfio=1
post_real=1
carga_min=0
carga_gfx_min=0
shader_probe=0
vmid1=0
fase5=0
aislamiento=0
sweep=0
kcq=0
kcq2=0
tlb=0
fallos=0
recuperar=0
recuperar_cp=0
recuperar_kcq=0
diag_post_reset=0
diag_w=0
completa=0
for a in "$@"; do
  case "$a" in
  --sin-reiniciar) reiniciar=0 ;;
  --sin-vfio) vfio=0 ;;
  --sin-post) post_real=0 ;;
  --carga) carga_min=60 ;;
  --carga=*) carga_min="${a#--carga=}" ;;
  --shader-probe) shader_probe=1 ;;
  --carga-gfx) carga_gfx_min=10; shader_probe=1 ;;
  --carga-gfx=*) carga_gfx_min="${a#--carga-gfx=}"; shader_probe=1 ;;
  --vmid1) vmid1=1 ;;
  --fase5) fase5=1 ;;
  --aislamiento) aislamiento=1; fase5=1 ;;
  --vmid-sweep) sweep=1 ;;
  --kcq) kcq=1 ;;
  --kcq2) kcq2=1 ;;
  --tlb) tlb=1 ;;
  --fallos) fallos=1 ;;
  --recuperar) recuperar=1 ;;
  --recuperar-cp) recuperar_cp=1 ;;
  --recuperar-kcq) recuperar_kcq=1 ;;
  --diag-post-reset) diag_post_reset=1 ;;
  --diag-w) diag_w=1 ;;
  --fase5-completa) completa=1; aislamiento=1; fase5=1; sweep=1; kcq=1; kcq2=1; tlb=1; fallos=1 ;;
  -h | --help) sed -n '4,55p' "$self" | sed 's/^# \{0,1\}//'; exit 0 ;;
  *) echo "opción desconocida: $a" >&2; exit 2 ;;
  esac
done

case "$carga_min" in
'' | *[!0-9]*) echo "--carga=N: N son minutos (número entero)" >&2; exit 2 ;;
esac
case "$carga_gfx_min" in
'' | *[!0-9]*) echo "--carga-gfx=N: N son minutos (número entero)" >&2; exit 2 ;;
esac
carga_s=$((carga_min * 60))
carga_gfx_s=$((carga_gfx_min * 60))
if [ "$shader_probe" = 1 ] && [ "$carga_s" -gt 0 ]; then
  echo "--shader-probe/--carga-gfx y --carga van en corridas separadas" >&2
  exit 2
fi
if { [ "$vmid1" = 1 ] || [ "$fase5" = 1 ] || [ "$sweep" = 1 ] || [ "$kcq" = 1 ] || [ "$kcq2" = 1 ] || [ "$tlb" = 1 ] || [ "$fallos" = 1 ] || [ "$recuperar" = 1 ] || [ "$recuperar_cp" = 1 ] || [ "$recuperar_kcq" = 1 ]; } && { [ "$shader_probe" = 1 ] || [ "$carga_s" -gt 0 ]; }; then
  echo "--vmid1/--fase5/--aislamiento/--vmid-sweep/--kcq/--kcq2/--tlb/--fallos/--recuperar y las cargas/shaders van en corridas separadas" >&2
  exit 2
fi
if { [ "$vmid1" = 1 ] || [ "$fase5" = 1 ] || [ "$sweep" = 1 ] || [ "$kcq" = 1 ] || [ "$kcq2" = 1 ] || [ "$tlb" = 1 ] || [ "$fallos" = 1 ] || [ "$recuperar" = 1 ] || [ "$recuperar_cp" = 1 ] || [ "$recuperar_kcq" = 1 ]; } && { [ "$post_real" = 0 ] || [ "$vfio" = 0 ]; }; then
  echo "--vmid1/--fase5/--aislamiento/--vmid-sweep/--kcq/--kcq2/--tlb/--fallos/--recuperar requiere POST real y VFIO" >&2
  exit 2
fi
if [ "$recuperar_cp" = 1 ] && { [ "$recuperar" = 1 ] || [ "$kcq" = 1 ] || [ "$kcq2" = 1 ] || [ "$fase5" = 1 ] || [ "$fallos" = 1 ]; }; then
  echo "--recuperar-cp debe correr solo (sin Y ni colas de usuario)" >&2
  exit 2
fi
if [ "$recuperar_kcq" = 1 ] && { [ "$recuperar" = 1 ] || [ "$recuperar_cp" = 1 ] || [ "$kcq" = 1 ] || [ "$kcq2" = 1 ] || [ "$fase5" = 1 ] || [ "$fallos" = 1 ] || [ "$tlb" = 1 ] || [ "$sweep" = 1 ] || [ "$vmid1" = 1 ]; }; then
  echo "--recuperar-kcq debe correr solo (sin Y, Z ni otras colas de usuario)" >&2
  exit 2
fi
if [ "$diag_post_reset" = 1 ] && [ "$kcq" != 1 ]; then
  echo "--diag-post-reset requiere --kcq o --fase5-completa" >&2
  exit 2
fi
if [ "$diag_w" = 1 ] && [ "$kcq2" != 1 ]; then
  echo "--diag-w requiere --kcq2 o --fase5-completa" >&2
  exit 2
fi
# Captura pre-reset al timeout (U y W): con --diag-post-reset o con --diag-w.
pre_fault=0
{ [ "$diag_post_reset" = 1 ] || [ "$diag_w" = 1 ]; } && pre_fault=1
# Tiempo extra de las cargas largas para los límites (servicio, post-real, reloj).
extra_s=$((carga_s + carga_gfx_s))
export POLARIS_CARGA_S="$carga_s"
export POLARIS_CARGA_GFX_S="$carga_gfx_s"
export POLARIS_SHADER_PROBE="$shader_probe"
export POLARIS_VMID1="$vmid1"
export POLARIS_FASE5="$fase5"
export POLARIS_AISLAMIENTO="$aislamiento"
export POLARIS_VMID_SWEEP="$sweep"
export POLARIS_KCQ="$kcq"
export POLARIS_KCQ2="$kcq2"
export POLARIS_TLB="$tlb"
export POLARIS_FALLOS="$fallos"
export POLARIS_RECUPERAR="$recuperar"
export POLARIS_RECUPERAR_CP="$recuperar_cp"
export POLARIS_RECUPERAR_KCQ="$recuperar_kcq"
# --diag-post-reset / --diag-w habilitan la captura pre-reset al timeout.
export POLARIS_PRE_FAULT="$pre_fault"

[ "$(id -u)" -eq 0 ] || { echo "Hay que correrlo como root: sudo bash $self" >&2; exit 1; }

POLARIS_IDS=" 67c0 67c1 67c2 67c4 67c7 67c8 67c9 67ca 67cc 67cf 67d0 67d4 67df 6fdf \
67e0 67e1 67e3 67e7 67e8 67e9 67eb 67ef 67ff \
6980 6981 6985 6986 6987 698f 6995 6997 699f 694c 694e 694f "

# Polaris presentes (BDF), con o sin driver.
polaris_gpus() {
  local dev id
  for dev in /sys/bus/pci/devices/*; do
    [ "$(cat "$dev/vendor")" = 0x1002 ] || continue
    id="$(sed 's/^0x//' "$dev/device")"
    case "$POLARIS_IDS" in *" $id "*) basename "$dev" ;; esac
  done
}
driver_of() { basename "$(readlink -f "/sys/bus/pci/devices/$1/driver" 2>/dev/null)" 2>/dev/null || echo ninguno; }
# Funciones del mismo slot (GPU .0 y audio HDMI .1).
funcs_of() { local f; for f in /sys/bus/pci/devices/"${1%.*}".*; do basename "$f"; done; }
iommu_on() { [ -n "$(ls -A /sys/kernel/iommu_groups 2>/dev/null)" ]; }

# ---------------------------------------------------------------------------
# Lanzador: comprueba lo básico con el usuario delante y se relanza como servicio.
# ---------------------------------------------------------------------------
if [ "${POLARIS_INTERNO:-0}" != 1 ]; then
  [ -n "$(polaris_gpus)" ] || { echo "No encontré ninguna Polaris" >&2; exit 1; }
  grep -q '^amdgpu ' /proc/modules || { echo "amdgpu no está cargado: arranca el live normal" >&2; exit 1; }
  systemctl is-active --quiet "$unit" && { echo "Ya está corriendo ($unit)" >&2; exit 1; }
  systemctl reset-failed "$unit" 2>/dev/null || true
  # Un bind del USB que no depende de la sesión gráfica: si al cerrar el escritorio se
  # desmonta /run/media/..., los resultados se siguen escribiendo.
  usb=/mnt/polaris-usb
  if [ "$here" != "$usb" ]; then
    mkdir -p "$usb"
    mountpoint -q "$usb" && umount "$usb"
    mount --bind "$here" "$usb" || { echo "no pude montar $here en $usb" >&2; exit 1; }
  fi
  systemd-run --unit="$unit" --collect --quiet \
    --setenv=POLARIS_INTERNO=1 --setenv=POLARIS_ORIGEN="$here" \
    --setenv=POLARIS_LIMITE="${POLARIS_LIMITE:-$((900 + extra_s))}" \
    --setenv=POLARIS_CARGA_S="$carga_s" \
    --setenv=POLARIS_CARGA_GFX_S="$carga_gfx_s" \
    --setenv=POLARIS_SHADER_PROBE="$shader_probe" \
    --setenv=POLARIS_VMID1="$vmid1" \
    --setenv=POLARIS_FASE5="$fase5" \
    --setenv=POLARIS_AISLAMIENTO="$aislamiento" \
    --setenv=POLARIS_VMID_SWEEP="$sweep" \
    --setenv=POLARIS_KCQ="$kcq" \
    --setenv=POLARIS_KCQ2="$kcq2" \
    --setenv=POLARIS_TLB="$tlb" \
    --setenv=POLARIS_FALLOS="$fallos" \
    --setenv=POLARIS_RECUPERAR="$recuperar" \
    --setenv=POLARIS_RECUPERAR_CP="$recuperar_cp" \
    --setenv=POLARIS_RECUPERAR_KCQ="$recuperar_kcq" \
    --setenv=POLARIS_PRE_FAULT="$pre_fault" \
    bash "$usb/$(basename "$0")" "$@" || { echo "systemd-run falló" >&2; exit 1; }
  echo "Corriendo como servicio $unit. Ya puedes dejar el PC solo."
  [ "$vfio" = 1 ] && echo "La pantalla se apagará en el paso de VFIO."
  [ "$carga_s" -gt 0 ] && echo "Con carga: unos $carga_min min más (gfx-M)."
  [ "$carga_gfx_s" -gt 0 ] && echo "Con carga GFX: unos $carga_gfx_min min más (gfx-O)."
  [ "$reiniciar" = 1 ] && echo "Al terminar, reinicia solo."
  echo "Ctrl+C solo deja de mostrar el avance; las pruebas siguen."
  echo
  exec journalctl -fu "$unit" -o cat
fi

# ---------------------------------------------------------------------------
# Servicio.
# ---------------------------------------------------------------------------
export LC_ALL=C.UTF-8
limite="${POLARIS_LIMITE:-$((900 + extra_s))}"
mkdir -p "$here/resultados"
out="$here/resultados/$(date +%Y%m%d-%H%M%S)"
mkdir -p "$out"
# exFAT no tiene symlinks: la última carpeta va por nombre, relativa al USB.
echo "resultados/$(basename "$out")" > "$here/resultados/ultimo.txt"
exec > >(tee -a "$out/registro.txt") 2>&1
resumen="$out/resumen.txt"

nota() { echo "$*" | tee -a "$resumen"; sync; }

# Reinicio con rescate: si systemctl no logra reiniciar en 60 s (un proceso colgado en
# el driver), SysRq: sync, remontar solo lectura, reinicio inmediato.
reiniciar_ya() {
  sync
  echo 1 > /proc/sys/kernel/sysrq 2>/dev/null || true
  systemctl reboot --no-block 2>/dev/null || true
  sleep 60
  echo s > /proc/sysrq-trigger; sleep 2
  echo u > /proc/sysrq-trigger; sleep 2
  echo b > /proc/sysrq-trigger
}

# Reloj general: pase lo que pase, a los $limite segundos se reinicia (o se avisa).
(
  sleep "$limite"
  echo "LÍMITE TOTAL: pasaron $limite s y el script no terminó" >> "$resumen"
  sync
  [ "$reiniciar" = 1 ] && reiniciar_ya
) &
reloj=$!

# run <nombre> <segundos> <orden...>: guarda la salida y anota OK/FALLA. Anota el
# inicio antes de correr, así una prueba colgada deja rastro. La orden puede ser una
# función de este script: corre en un bash aparte (export -f) para que `timeout` la
# pueda cortar.
run() {
  local name="$1" secs="$2"; shift 2
  local file="$out/$name.txt"
  echo "===== $name"
  echo "$name: empieza $(date +%H:%M:%S)" >> "$resumen"
  sync
  timeout -k 5 "$secs" bash -c '"$@"' _ "$@" 2>&1 | tee "$file"
  local rc="${PIPESTATUS[0]}"
  local verdict=OK
  [ "$rc" -eq 0 ] || verdict="FALLA (código $rc)"
  if [ "$rc" -eq 124 ] || [ "$rc" -eq 137 ]; then verdict="FALLA (pasó el límite de $secs s)"; fi
  nota "$name: $verdict"
  return "$rc"
}

# ---- 0. Sistema y dependencias -------------------------------------------------
echo "== Polaris: pruebas de Linux -> $out"
{
  uname -a
  date
  echo "cmdline: $(cat /proc/cmdline)"
  grep -m1 'model name' /proc/cpuinfo
  if iommu_on; then echo "IOMMU: activo"; else echo "IOMMU: apagado"; fi
  echo "origen: ${POLARIS_ORIGEN:-$here}"
  echo "vmid1: $vmid1"
  echo "fase5: $fase5"
  echo "aislamiento: $aislamiento"
  echo "sweep: $sweep"
  echo "kcq: $kcq"
  echo "kcq2: $kcq2"
  echo "tlb: $tlb"
  echo "fallos: $fallos"
  echo "recuperar: $recuperar"
  echo "recuperar_cp: $recuperar_cp"
  echo "recuperar_kcq: $recuperar_kcq"
  echo "diag_post_reset: $diag_post_reset"
  echo "diag_w: $diag_w"
  echo "completa: $completa"
} > "$out/sistema.txt"
cat "$out/sistema.txt"

# Orden -> paquete de Arch/CachyOS.
faltan=()
for par in lspci:pciutils zstd:zstd xz:xz timeout:coreutils sha256sum:coreutils; do
  command -v "${par%%:*}" >/dev/null || faltan+=("${par#*:}")
done
if [ "${#faltan[@]}" -gt 0 ]; then
  echo "Instalo: ${faltan[*]}"
  if pacman -Sy --needed --noconfirm "${faltan[@]}" > "$out/pacman.txt" 2>&1; then
    nota "dependencias: instaladas (${faltan[*]})"
  else
    nota "dependencias: FALLA al instalar ${faltan[*]} (¿sin red?); sigo con lo que hay"
  fi
fi
pacman -Q linux-firmware-amdgpu linux-firmware 2>/dev/null > "$out/linux-firmware.txt"

# exFAT no guarda el bit de ejecución: los binarios van a /tmp.
bin=/tmp/polaris-bin
mkdir -p "$bin"
for b in polaris-mmio polaris-vfio polaris-fwcheck polaris-smcdump polaris-post polaris-dma polaris-kcq-diag; do
  src="$here/$b"
  # Desde el repo (tools/), los binarios están en target/.
  [ -f "$src" ] || src="${POLARIS_ORIGEN:-$here}/../target/x86_64-unknown-linux-musl/release/$b"
  if [ -f "$src" ]; then
    cp "$src" "$bin/$b" && chmod +x "$bin/$b"
  else
    nota "falta $b: no se puede correr su prueba"
  fi
done
mountpoint -q /sys/kernel/debug || mount -t debugfs none /sys/kernel/debug

# ---- 1. collect ----------------------------------------------------------------
# Lo que amdgpu ve de cada Polaris. Solo lee; lo único que escribe es el interruptor
# sysfs `rom` (1 para leer la ROM, 0 al terminar), como pide el kernel.
# Registros: offset en dwords (polaris-regs) y nombre.
REGS="a80:MC_SEQ_MISC0 5cd:BIOS_SCRATCH_4 2004:GRBM_STATUS"

# "Speed 8GT/s, Width x16" -> "3,16" (generación, carriles).
lnk() {
  sed -n "s/.*$1:.*Speed \([0-9.]*\)GT\/s.*Width x\([0-9]*\).*/\1 \2/p" | head -n1 |
    while read -r s w; do
      case "$s" in 2.5) g=1 ;; 5) g=2 ;; 8) g=3 ;; 16) g=4 ;; 32) g=5 ;; *) g=0 ;; esac
      echo "$g,$w"
    done
}

collect() {
  local dest="$1" found=0 dev id bdf sub d facts dri n r dword name val c port pa pdpm
  mkdir -p "$dest"
  for bdf in $(polaris_gpus); do
    dev="/sys/bus/pci/devices/$bdf"
    id="$(sed 's/^0x//' "$dev/device")"
    [ "$(driver_of "$bdf")" = amdgpu ] || { echo "$bdf: no usa amdgpu; salto"; continue; }
    found=$((found + 1))
    sub="$(sed 's/^0x//' "$dev/subsystem_vendor"):$(sed 's/^0x//' "$dev/subsystem_device")"
    d="$dest/${bdf//:/-}_${id}_${sub/:/-}"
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

    echo 1 > "$dev/rom" && cat "$dev/rom" > "$d/vbios.rom"
    echo 0 > "$dev/rom"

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
    # El puerto de arriba: amdgpu recorta generación y carriles a lo que este soporta.
    port="$(basename "$(dirname "$(readlink -f "$dev")")")"
    lspci -nn -vvv -s "$port" > "$d/lspci-puerto.txt" 2>/dev/null || true
    # amdgpu_device_partner_bandwidth: en CPU Intel (y Ryzen 2000, familia 0x17
    # modelo 8) no confía en el cambio dinámico de velocidad y toma el enlace actual
    # en vez de lo que soporta el puerto.
    # Además apaga ahí el PCIe DPM (PP_PCIE_DPM_MASK), que cambia el nivel de arranque.
    if grep -q GenuineIntel /proc/cpuinfo ||
      { grep -q AuthenticAMD /proc/cpuinfo &&
        grep -qx 'cpu family.*: 23' /proc/cpuinfo && grep -qx 'model.*: 8' /proc/cpuinfo; }; then
      pa="$(lnk LnkSta < "$d/lspci.txt")"
      pdpm=0
    else
      pa="$(lnk LnkCap < "$d/lspci-puerto.txt")"
      pdpm=1
    fi
    {
      echo "gpu_cap=$(lnk LnkCap < "$d/lspci.txt")"
      echo "gpu_sta=$(lnk LnkSta < "$d/lspci.txt")"
      echo "puerto=$port"
      echo "puerto_cap=$(lnk LnkCap < "$d/lspci-puerto.txt")"
      echo "puerto_amdgpu=$pa"
      echo "pcie_dpm=$pdpm"
    } > "$d/pcie.txt"
    cat "$d/pcie.txt" >> "$facts"
    (cd "$d" && rm -f SHA256SUMS && sha256sum -- * > SHA256SUMS.tmp && mv SHA256SUMS.tmp SHA256SUMS)
    cat "$facts"
  done
  [ "$found" -gt 0 ] || { echo "No encontré ninguna Polaris con amdgpu" >&2; return 1; }
  echo "Listo: $found tarjeta(s) en $dest"
}

export POLARIS_IDS REGS
export -f polaris_gpus driver_of funcs_of iommu_on lnk collect

if grep -q '^amdgpu ' /proc/modules; then
  run collect 120 collect "$out/collect"
  run mmio 60 "$bin/polaris-mmio" --save "$out/esperados.txt"
  fw=/tmp/polaris-fw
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
  run fwcheck 60 "$bin/polaris-fwcheck" "$fw"
  run smcdump 120 "$bin/polaris-smcdump" "$out/smc"
else
  nota "amdgpu: NO CARGADO; salto collect, mmio, fwcheck y smcdump"
fi

# ---- 5. VFIO -------------------------------------------------------------------
# Deja VFIO listo o dice por qué no se puede. Va antes de tocar la GPU: si falla, la
# pantalla y amdgpu siguen intactos.
vfio_param=/sys/module/vfio/parameters/enable_unsafe_noiommu_mode
vfio_ready() {
  if iommu_on; then
    echo "IOMMU activo"
    modprobe vfio && modprobe vfio_iommu_type1 2>/dev/null
  else
    echo "Sin IOMMU (no hay /sys/kernel/iommu_groups)"
    modprobe vfio enable_unsafe_noiommu_mode=1 2>/dev/null || modprobe vfio 2>/dev/null || true
    if [ ! -e "$vfio_param" ] || ! echo Y > "$vfio_param" 2>/dev/null; then
      echo "Este kernel no trae VFIO sin IOMMU (CONFIG_VFIO_NOIOMMU)."
      echo "Hace falta VT-d en la BIOS y intel_iommu=on (ya está en el menú de Ventoy)."
      return 1
    fi
    echo "VFIO sin IOMMU (solo registros, sin DMA)"
  fi
  # vfio-pci pone en D3 (bajo consumo) las tarjetas que nadie usa, y al abrirlas las
  # vuelve a D0. Una Polaris que pasó por D3hot pierde lo que hizo el POST, y leerla
  # puede colgar el bus. disable_idle_d3 lo evita.
  modprobe vfio-pci disable_idle_d3=1 || return 1
  if [ -w /sys/module/vfio_pci/parameters/disable_idle_d3 ]; then
    echo Y > /sys/module/vfio_pci/parameters/disable_idle_d3
  fi
  echo "vfio-pci disable_idle_d3=$(cat /sys/module/vfio_pci/parameters/disable_idle_d3 2>/dev/null)"
}

# Anota un subpaso del bind en el USB y lo baja al disco antes de darlo. Si la máquina
# se cuelga (p. ej. al soltar amdgpu), la última línea dice dónde.
bind_paso() {
  echo "$(date +%H:%M:%S.%N | cut -c1-12) $*" >> "$out/vfio-bind-pasos.txt"
  sync "$out/vfio-bind-pasos.txt" 2>/dev/null || sync
}

vfio_bind() {
  local g f p
  bind_paso "detener display-manager"
  systemctl stop display-manager 2>/dev/null || true
  for v in /sys/class/vtconsole/vtcon*; do
    grep -q "frame buffer" "$v/name" 2>/dev/null && { bind_paso "soltar consola $v"; echo 0 > "$v/bind"; }
  done
  for g in $(polaris_gpus); do
    for f in $(funcs_of "$g"); do
      p="/sys/bus/pci/devices/$f"
      [ "$(driver_of "$f")" = vfio-pci ] && { echo "$f -> vfio-pci (ya estaba)"; continue; }
      # Sin reset: vfio-pci resetea al abrir y cerrar si puede, y eso borraría el POST
      # contra el que se compara.
      bind_paso "$f: reset_method vacío"
      [ -w "$p/reset_method" ] && echo > "$p/reset_method" 2>/dev/null
      bind_paso "$f: unbind de $(driver_of "$f") ($(cat "$p/power_state" 2>/dev/null), runtime $(cat "$p/power/runtime_status" 2>/dev/null))"
      [ -e "$p/driver" ] && echo "$f" > "$p/driver/unbind" 2>/dev/null
      bind_paso "$f: unbind hecho, enlazar vfio-pci"
      echo vfio-pci > "$p/driver_override" 2>/dev/null
      echo "$f" > /sys/bus/pci/drivers_probe 2>/dev/null
      bind_paso "$f: ahora en $(driver_of "$f")"
      [ "$(driver_of "$f")" = vfio-pci ] || { echo "ERROR: $f quedó en $(driver_of "$f")"; return 1; }
      echo "$f -> vfio-pci (grupo $(basename "$(readlink -f "$p/iommu_group" 2>/dev/null)"))"
    done
  done
  pci_estado
}

# Estado de energía y de runtime PM de cada función (D0 = encendida).
pci_estado() {
  local g f p
  for g in $(polaris_gpus); do
    for f in $(funcs_of "$g"); do
      p="/sys/bus/pci/devices/$f"
      echo "$f power_state=$(cat "$p/power_state" 2>/dev/null) runtime=$(cat "$p/power/runtime_status" 2>/dev/null) control=$(cat "$p/power/control" 2>/dev/null) driver=$(driver_of "$f")"
    done
  done
}

export vfio_param
export out
export -f vfio_ready vfio_bind bind_paso pci_estado

if [ "$vfio" = 0 ]; then
  nota "vfio: SALTADO (--sin-vfio)"
elif [ ! -s "$out/esperados.txt" ]; then
  nota "vfio: SALTADO (no hay esperados.txt de mmio para comparar)"
elif ! run vfio-preparar 60 vfio_ready; then
  nota "vfio: NO EJECUTADO (VFIO no disponible; la pantalla no se tocó)"
else
  # Si el kernel se cuelga leyendo la GPU: panic y reinicio a los 10 s. hardlockup
  # (NMI) cubre una CPU trabada con las interrupciones apagadas, que es lo que deja
  # una lectura PCIe sin respuesta; ahí el reloj general tampoco puede correr.
  sysctl -q -w kernel.panic=10 kernel.softlockup_panic=1 kernel.hung_task_panic=1 \
    kernel.hung_task_timeout_secs=120 kernel.nmi_watchdog=1 kernel.hardlockup_panic=1 \
    kernel.unknown_nmi_panic=1 kernel.panic_on_io_nmi=1 2>/dev/null || true
  sysctl kernel.nmi_watchdog kernel.hardlockup_panic kernel.softlockup_panic \
    kernel.panic > "$out/vfio-watchdog.txt" 2>&1
  (
    dmesg -w --time-format iso 2>/dev/null | while IFS= read -r l; do
      printf '%s\n' "$l" >> "$out/dmesg-vfio.txt"
      sync "$out/dmesg-vfio.txt" 2>/dev/null
    done
  ) &
  kmsg=$!
  nota "vfio: la pantalla se apaga ahora ($(date +%H:%M:%S))"
  if run vfio-bind 60 vfio_bind; then
    if run vfio 60 "$bin/polaris-vfio" --expect "$out/esperados.txt" --pasos "$out/vfio-pasos.txt"; then
      # Solo IOMMU y memoria del host: ningún registro ni motor de la GPU.
      run dma 60 "$bin/polaris-dma" --pasos "$out/dma-pasos.txt"
      # Solo si VFIO leyó bien: el intérprete lee la tarjeta real y no le escribe nada.
      run post 120 "$bin/polaris-post" --ensayo "$out/post" --pasos "$out/post-pasos.txt"
      ens="$(cat "$out"/post/*/post-resumen.txt 2>/dev/null)"
      if [ "$post_real" = 0 ]; then
        nota "post-real: SALTADO (--sin-post)"
      elif ! grep -q "errores de acceso: 0" <<< "$ens"; then
        nota "post-real: SALTADO (el ensayo tuvo errores de acceso o no terminó)"
      elif ! grep -q "sin POST" <<< "$ens"; then
        nota "post-real: SALTADO (la tarjeta ya tiene POST)"
      else
        nota "post-real: escribe en la GPU ahora ($(date +%H:%M:%S))"
        mc_fw=()
        # Con el firmware del live: MC (3.5) y, en la misma sesión VFIO, microcódigos
        # GFX/SDMA por el SMU y pruebas de anillo SDMA0/GFX (3.6, etapas A-C).
        [ -d /tmp/polaris-fw ] && mc_fw=(--mc-fw /tmp/polaris-fw --gfx /tmp/polaris-fw)
        # Con --carga o --carga-gfx, la etapa M u O dura eso más.
        export POLARIS_DIAG_OUT="$out/post-real/0000-02-00.0"
        run post-real $((120 + extra_s)) "$bin/polaris-post" --real "$out/post-real" \
          --expect "$out/esperados.txt" "${mc_fw[@]}" --pasos "$out/post-real-pasos.txt"
      fi
    else
      nota "post: SALTADO (polaris-vfio no terminó bien)"
    fi
  else
    nota "vfio: NO EJECUTADO (el bind falló)"
  fi
  pci_estado > "$out/vfio-estado-final.txt" 2>&1
  sleep 1
  kill "$kmsg" 2>/dev/null
  pkill -f "dmesg -w --time-format iso" 2>/dev/null
fi

# Captura OPCIONAL posterior al cierre/reapertura de VFIO. Puede ser post-reset;
# nunca se presenta como estado original del timeout ni afecta el veredicto.
if [ "$diag_post_reset" = 1 ]; then
  for plan in "$out"/post-real/*/kcq-timeout-plan.txt; do
    [ -s "$plan" ] || continue
    card_dir="$(dirname "$plan")"
    grep -q '^gfx-U: FALLA (Timeout:' "$card_dir/gfx-resumen.txt" 2>/dev/null || continue
    timeout -k 2 20 "$bin/polaris-kcq-diag" "$plan" "$card_dir/kcq-post-reset.txt" \
      > "$card_dir/kcq-post-reset.log" 2>&1 || true
    sync
  done
fi

# ---- 6. Fin ----------------------------------------------------------------------
kill "$reloj" 2>/dev/null
echo
echo "== resumen ($out)"
cat "$resumen"
sync
if [ "$reiniciar" = 1 ]; then
  nota "fin: reinicio $(date +%H:%M:%S)"
  sleep 5
  reiniciar_ya
else
  nota "fin: sin reiniciar $(date +%H:%M:%S)"
fi
