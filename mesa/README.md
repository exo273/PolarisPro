# Mesa (RADV) para macOS

`scripts/build-mesa.sh` baja Mesa y libdrm en commits fijos, aplica
`patches/` y compila `libvulkan_radeon.dylib` para Darwin x86_64.

- **Mesa** `dba445e0f6bb` + `patches/0001-*.patch` (16 líneas): addrlib con
  sus headers portables, libdrm externo en Darwin, `util/libsync.h` por ruta
  y `-undefined dynamic_lookup` (igual que KosmicKrisp).
- **libdrm** `92e145ce8f6a`: solo los headers. La compilación enlaza
  `polaris-drm` para detectar `PolarisProUC` por IOKit y un shim que rechaza
  operaciones del winsys Linux no implementadas.
- **Darwin**: RADV crea una instancia Vulkan y detecta el servicio sin abrir
  `/dev/dri`. Devuelve cero dispositivos Vulkan hasta disponer de un winsys
  funcional. La sonda se ejecuta al final de `scripts/build-mesa.sh` sin sudo.

Requisitos: `brew install glslang`; el script crea su venv con meson,
ninja y mako. Directorio de trabajo: `$POLARIS_MESA_WORK`
(por defecto `~/Proyectos/mesa-src`).
