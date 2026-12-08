#!/usr/bin/env bash
# Fase 6: compila RADV (libvulkan_radeon.dylib) para Darwin x86_64.
#
# Mesa y los headers de libdrm se fijan por commit. RADV se enlaza con
# polaris-drm y un shim que rechaza las operaciones DRM no implementadas.
set -euo pipefail

MESA_COMMIT=dba445e0f6bb2e3c8b271dbe20f0bb782d1b920c
LIBDRM_COMMIT=92e145ce8f6aa0d22ed52e29e81845008d53c3d3
LIBDRM_VERSION=2.4.134

repo="$(cd "$(dirname "$0")/.." && pwd)"
work="${POLARIS_MESA_WORK:-$HOME/Proyectos/mesa-src}"
venv="$work/venv"
mkdir -p "$work"

fetch() { # url dir commit
  if [ ! -d "$2/.git" ]; then
    git init -q "$2"
    git -C "$2" remote add origin "$1"
  fi
  if ! git -C "$2" cat-file -e "$3^{commit}" 2>/dev/null; then
    git -C "$2" fetch -q --depth 1 origin "$3"
  fi
}

fetch https://gitlab.freedesktop.org/mesa/mesa.git "$work/mesa" "$MESA_COMMIT"
fetch https://gitlab.freedesktop.org/mesa/libdrm.git "$work/libdrm" "$LIBDRM_COMMIT"
git -C "$work/libdrm" checkout -q --detach "$LIBDRM_COMMIT"

# Mesa: commit fijo + parches de PolarisPro, en una rama propia.
git -C "$work/mesa" checkout -q -f -B polaris-darwin "$MESA_COMMIT"
for p in "$repo"/mesa/patches/*.patch; do
  git -C "$work/mesa" -c user.name=polaris -c user.email=polaris@localhost am -q "$p"
done

# Herramientas de compilación.
command -v glslangValidator >/dev/null || { echo "falta glslangValidator: brew install glslang" >&2; exit 1; }
[ -x "$venv/bin/meson" ] || { python3 -m venv "$venv" && "$venv/bin/pip" install -q meson ninja mako pyyaml packaging; }
export PATH="$venv/bin:$PATH"

# Headers y metadatos de libdrm para Mesa; las bibliotecas son locales.
drm="$work/drm-headers"
rm -rf "$drm"
mkdir -p "$drm/include/libdrm" "$drm/lib/pkgconfig"
cp "$work/libdrm"/xf86drm.h "$work/libdrm"/xf86drmMode.h "$drm/include/"
cp "$work/libdrm"/include/drm/*.h "$work/libdrm"/amdgpu/amdgpu.h "$drm/include/libdrm/"
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --manifest-path "$repo/Cargo.toml" --locked -p polaris-drm --release --target-dir "$work/rust"
cp "$work/rust/release/libpolaris_drm.dylib" "$drm/lib/"
install_name_tool -id "$drm/lib/libpolaris_drm.dylib" "$drm/lib/libpolaris_drm.dylib"
codesign --force --sign - "$drm/lib/libpolaris_drm.dylib"
cc -Wall -Werror -dynamiclib -I "$drm/include" -I "$drm/include/libdrm" \
  "$repo/mesa/drm-unavailable.c" -o "$drm/lib/libdrm.dylib" -install_name "$drm/lib/libdrm.dylib"
for n in drm drm_amdgpu; do
  cat > "$drm/lib/pkgconfig/lib$n.pc" <<EOF
prefix=$drm
Name: lib$n
Description: headers de libdrm $LIBDRM_COMMIT (stub para Darwin)
Version: $LIBDRM_VERSION
Libs: -L\${prefix}/lib -ldrm -lpolaris_drm
Cflags: -I\${prefix}/include -I\${prefix}/include/libdrm
EOF
done

build="$work/build-radv"
rm -rf "$build"
PKG_CONFIG_PATH="$drm/lib/pkgconfig" meson setup "$build" "$work/mesa" \
  -Dvulkan-drivers=amd -Dgallium-drivers= -Dplatforms= \
  -Dglx=disabled -Degl=disabled -Dgbm=disabled -Dllvm=disabled \
  -Dbuildtype=debugoptimized >"$work/meson-radv.log" 2>&1 \
  || { tail -20 "$work/meson-radv.log"; exit 1; }
ninja -C "$build" src/amd/vulkan/libvulkan_radeon.dylib >"$work/ninja-radv.log" 2>&1 \
  || { grep -E "error:|FAILED" "$work/ninja-radv.log" | head -20; exit 1; }

lib="$build/src/amd/vulkan/libvulkan_radeon.dylib"
echo "OK: $lib"
if nm -m -u "$lib" | awk '/dynamically looked up/ && !/weak external/ {print; failed=1} END {exit !failed}'; then
  echo 'RADV aún tiene símbolos obligatorios sin resolver' >&2
  exit 1
fi
cc -Wall -Werror -I "$work/mesa/include" "$repo/mesa/radv-probe.c" -o "$build/radv-probe"
RADV_DEBUG=startup "$build/radv-probe" "$lib"
cc -Wall -Werror -I "$work/mesa/include" "$repo/mesa/fill-app.c" -o "$build/fill-app"
if [ "$(id -u)" -ne 0 ] && ioreg -r -c PolarisProUC -d 1 | grep PolarisProUC >/dev/null; then
  "$build/radv-probe" "$lib" denied
  POLARIS_VK_FILL_TEST=1 "$build/fill-app" "$lib" denied
fi
