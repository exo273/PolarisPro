# PolarisProUC — ABI 2

`INFO` devuelve `[2, 0, va_start, va_bytes, gtt_bytes, max_bo_bytes]`.
Los selectores 0–7 conservan su forma; el backend 0 sigue siendo software.
El servicio requiere administrador, se acopla a `IOResources` y no accede a PCIe ni a la GPU.

Los argumentos son escalares de 64 bits (`IOConnectCallScalarMethod`). Cada conexión admite hasta 32 contextos y 32 timelines; sus identificadores no se reciclan dentro de la conexión. Los contextos comparten la VM de la conexión.

| Selector | Entrada | Salida |
|---|---|---|
| 8 `CTX_CREATE` | — | `ctx` |
| 9 `CTX_DESTROY` | `ctx` | — |
| 10 `SYNC_CREATE` | `punto_inicial` | `sync` |
| 11 `SYNC_DESTROY` | `sync` | — |
| 12 `SYNC_QUERY` | `sync` | `punto_completado` |
| 13 `SYNC_SIGNAL` | `sync, punto` | — |
| 14 `SYNC_POLL` | `sync, punto` | — |
| 15 `SUBMIT_FILL` | `ctx, bo, offset, bytes, valor_u32, espera, punto_espera, señal, punto_señal` | `fence` |

`SYNC_POLL` devuelve `NotReady` si el punto aún no se completó. No bloquea. `SUBMIT_FILL` tampoco espera: devuelve `NotReady` sin escribir ni reservar trabajo si no se cumplió la dependencia. Los pares de espera y señal pueden omitirse con `(0, 0)`. La señal de un envío debe avanzar el timeline; `SYNC_SIGNAL` acepta repetir el punto actual, pero no retroceder.

Solo se admite un relleno pendiente por conexión, compartido con `FILL`. El kext escribe el patrón en el BO con la CPU y recién después completa el fence y el punto de señal. No hay IB/PM4, ejecución GPU, espera bloqueante ni compatibilidad completa con los syncobj DRM. `polaris-drm` todavía no está conectado.

Para validar el kext en macOS: compilar con `bash kext/user-client/build.sh`, instalar con `sudo bash kext/user-client/install.sh install`, reiniciar y ejecutar `sudo bash kext/user-client/install.sh check`.
