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

La sonda privada no crea un dispositivo Vulkan ni toca la GPU.

## Aplicación Vulkan de relleno

`build-mesa.sh` también compila `fill-app`, que carga este ICD directamente y
usa sus entry points Vulkan, sin llamar a la sonda privada. El dispositivo
CPU experimental solo se enumera con la variable explícita y el nombre de
aplicación `PolarisPro fill test`. No es un ICD conforme ni se instala en el
loader del sistema. Sin el modo SDMA1 (abajo), solo cubre la transferencia de prueba, sin PM4 ni GPU.

```sh
b="${POLARIS_MESA_WORK:-$HOME/Proyectos/mesa-src}/build-radv"
sudo env POLARIS_VK_FILL_TEST=1 "$b/fill-app" "$b/src/amd/vulkan/libvulkan_radeon.dylib"
```

La app ejecuta 16 iteraciones con dos command buffers y un semáforo binario.
Verifica el buffer completo antes de enviar, después del productor y después
del consumidor. Cambia un centinela tras el reset para detectar si se ejecuta
la grabación anterior. Cada envío se comprueba con un `VkFence` que se vuelve
a usar tras resetearlo. El backend sigue siendo síncrono: solo acepta una
espera binaria ya señalada y no implementa timelines ni objetos exportables.
La app también ejecuta `vkCmdCopyBuffer` con dos regiones entre BO distintos y
comprueba que no se escriba al grabar, que el origen se preserve y que los
centinelas del destino queden intactos. La copia usa mapeos IOKit y `memcpy`
por CPU en espacio de usuario, sin cambiar el ABI 2.
Cada iteración sube cuatro texeles a una imagen `R8G8B8A8_UINT` lineal de
3×2 con dos barreras de layout y los vuelve a leer con otro
`bufferRowLength`. La app comprueba todos los texeles, incluido el padding
de fila informado por `vkGetImageSubresourceLayout`, y cada palabra del
buffer de lectura. Solo se aceptan imágenes 2D lineales de un mip y una capa
con layouts de transferencia o `GENERAL`; tiling óptimo, muestreo y
render siguen fuera de alcance.
La sonda sin sudo verifica el orden, el consumo del semáforo y que una
espera insatisfecha o un fallo no señalen el fence.

### Modo SDMA1 en la RX 580

Con `PolarisProOwn` 0.4.0 cargado y el arranque de pruebas descrito en
[fase 6](../docs/es/fase-6.md), el argumento `sdma1` y
`POLARIS_VK_SDMA1_TEST=1` envían un único `vkCmdFillBuffer` de 4 bytes a
SDMA1. El kext rellena una ventana de VRAM, verifica la palabra y los
centinelas, y `polaris-drm` copia ese valor al búfer compartido. Si falla,
devuelve error; nunca rellena por CPU. Pasó en la RX 580 el 2026-12-08.

```sh
sudo bash kext/hw-own/install.sh preflight &&
sudo env POLARIS_VK_FILL_TEST=1 POLARIS_VK_SDMA1_TEST=1 \
  "$b/fill-app" "$b/src/amd/vulkan/libvulkan_radeon.dylib" sdma1
```

Requisitos: `brew install glslang`; el script crea su venv con meson,
ninja y mako. Directorio de trabajo: `$POLARIS_MESA_WORK`
(por defecto `~/Proyectos/mesa-src`).
