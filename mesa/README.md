# Mesa (RADV) para macOS

`scripts/build-mesa.sh` baja Mesa y libdrm en commits fijos, aplica
`patches/` y compila `libvulkan_radeon.dylib` para Darwin x86_64.

- **Mesa** `dba445e0f6bb` + `patches/0001-*.patch` (16 líneas): addrlib con
  sus headers portables, libdrm externo en Darwin, `util/libsync.h` por ruta
  y `-undefined dynamic_lookup` (igual que KosmicKrisp).
- **libdrm** `92e145ce8f6a`: solo los headers. libdrm no compila en Darwin;
  `libdrm`/`libdrm_amdgpu` los aportará `polaris-drm` sobre el
  `IOUserClient`. Hasta entonces se enlaza contra un stub vacío y el
  `.dylib` no carga (falta `amdgpu_bo_alloc`).

Requisitos: `brew install glslang`; el script crea su venv con meson,
ninja y mako. Directorio de trabajo: `$POLARIS_MESA_WORK`
(por defecto `~/Proyectos/mesa-src`).
