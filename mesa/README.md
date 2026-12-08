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

La sonda privada del winsys ejercita `buffer_create`, `buffer_destroy`,
`buffer_map` y `buffer_unmap`. Comprueba el rechazo de VRAM, la alineación y
reutilización de VA, y la escritura por CPU seguida de un relleno por el kext.
Verifica fence y timeline y vuelve a mapear el BO para comprobar los datos y
que las palabras vecinas quedaron intactas. El relleno usa un contexto creado
y destruido mediante los callbacks del winsys. El adaptador rechaza prioridades
no soportadas y rellenos fuera del tamaño lógico del BO o desalineados.
La sonda llama a `radv_CmdFillBuffer` y al runtime común de Mesa
(`QueueSubmit` → `QueueSubmit2` → `driver_submit`), con una cola y un command
buffer privados. Sin sudo comprueba argumentos y propagación de errores con
un backend de prueba; con sudo el callback realiza el relleno del ABI 2 y la
sonda verifica los datos. No es un dispositivo accesible a aplicaciones Vulkan,
no implementa semáforos Vulkan y no envía PM4.
Para ejecutar la ruta completa con `PolarisProUC` ya cargado:

```sh
b="${POLARIS_MESA_WORK:-$HOME/Proyectos/mesa-src}/build-radv"
sudo "$b/radv-probe" "$b/src/amd/vulkan/libvulkan_radeon.dylib" winsys
```

La sonda no crea un dispositivo Vulkan ni toca la GPU.

Requisitos: `brew install glslang`; el script crea su venv con meson,
ninja y mako. Directorio de trabajo: `$POLARIS_MESA_WORK`
(por defecto `~/Proyectos/mesa-src`).
