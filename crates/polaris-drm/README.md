# polaris-drm

Transporte Rust de espacio de usuario para el [ABI 2 de PolarisProUC](../../kext/user-client/ABI.md). El transporte IOKit abre exclusivamente ese servicio y `Device` comprueba la versión y el backend software. El ejemplo comprueba una dependencia no lista, el contenido del BO antes y después del relleno por CPU, el fence y el punto final del timeline.

```sh
cargo test -p polaris-drm
cargo build -p polaris-drm --example uc-smoke
sudo ./target/debug/examples/uc-smoke
```

La última llamada requiere que PolarisProUC 0.2.0 esté cargado y que el usuario tenga permisos de administrador. No instala ni modifica la extensión. Aún no exporta la ABI de libdrm ni integra RADV; no ejecuta PM4 ni accede a la GPU.
