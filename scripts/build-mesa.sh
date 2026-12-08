#!/usr/bin/env bash
# Fase 6: compila RADV (libvulkan_radeon.dylib) para Darwin x86_64.
#
# Mesa y libdrm se fijan por commit. De libdrm solo se usan los headers
# (libdrm no compila en Darwin); libdrm_amdgpu lo aportará polaris-drm.
# Mientras tanto se enlaza contra un stub vacío: el .dylib resultante compila
# y carga, pero no encuentra ninguna GPU.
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

# libdrm: headers + stub y .pc para que meson encuentre libdrm y libdrm_amdgpu.
drm="$work/drm-headers"
rm -rf "$drm"
mkdir -p "$drm/include/libdrm" "$drm/lib/pkgconfig"
cp "$work/libdrm"/xf86drm.h "$work/libdrm"/xf86drmMode.h "$drm/include/"
cp "$work/libdrm"/include/drm/*.h "$work/libdrm"/amdgpu/amdgpu.h "$drm/include/libdrm/"
echo 'void polaris_drm_stub(void) {}' > "$drm/stub.c"
for n in drm drm_amdgpu; do
  cc -dynamiclib -o "$drm/lib/lib$n.dylib" "$drm/stub.c" -install_name "$drm/lib/lib$n.dylib"
  cat > "$drm/lib/pkgconfig/lib$n.pc" <<EOF
prefix=$drm
Name: lib$n
Description: headers de libdrm $LIBDRM_COMMIT (stub para Darwin)
Version: $LIBDRM_VERSION
Libs: -L\${prefix}/lib -l$n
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
echo "símbolos de libdrm que aún no resuelve nadie:"
nm -u "$lib" | grep -E '^_(amdgpu_|drm[A-Z])' | sed 's/^_/  /' | sort -u
