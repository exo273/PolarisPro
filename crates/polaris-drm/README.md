# polaris-drm

Transporte Rust de espacio de usuario para el [ABI 2 de PolarisProUC](../../kext/user-client/ABI.md). El transporte IOKit abre exclusivamente ese servicio y `Device` comprueba la versión y el backend software. El ejemplo comprueba una dependencia no lista, el contenido del BO antes y después del relleno por CPU, el fence y el punto final del timeline.

```sh
cargo test -p polaris-drm
cargo build -p polaris-drm --example uc-smoke
sudo ./target/debug/examples/uc-smoke
```

La última llamada requiere que PolarisProUC 0.2.0 esté cargado y que el usuario tenga permisos de administrador. No instala ni modifica la extensión. No ejecuta PM4 ni accede a la GPU.

## Primera interfaz C

`libpolaris_drm.dylib` detecta `PolarisProUC` con `polaris_drm_service_present`; `polaris_drm_open` abre y negocia el ABI. Exporta `amdgpu_query_info` (`MEMORY` y `ACCEL_WORKING`) y `amdgpu_device_deinitialize`. No crea un nodo DRM ni enumera desde RADV. Los límites de GTT provienen del kext; ABI 2 no informa uso actual de memoria.

`polaris_drm_bo_create` y `polaris_drm_bo_release` reservan y liberan un BO con una VA alineada dentro de la ventana software. El cliente C debe serializar las llamadas sobre cada conexión y liberar sus BO antes de cerrarla. La VA corresponde a la VM simulada del kext, no a un puntero de CPU ni a un mapeo activo en la GPU. La sonda verifica alineación, desmapeo y reutilización. Estos símbolos todavía no están conectados a los callbacks de RADV.

Para compilar la sonda con los headers de libdrm fijados por `scripts/build-mesa.sh`:

```sh
cargo build -p polaris-drm
libdrm="${POLARIS_MESA_WORK:-$HOME/Proyectos/mesa-src}/libdrm"
clang -Wall -Werror -I "$libdrm/amdgpu" -I "$libdrm/include/drm" \
  crates/polaris-drm/examples/drm-info.c -o target/debug/drm-info
sudo ./target/debug/drm-info "$PWD/target/debug/libpolaris_drm.dylib" info
```
