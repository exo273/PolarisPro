# Fase 6 — RADV en macOS

[Plan técnico](plan.md) · [Hoja de ruta](hoja-de-ruta.md) · [English](../en/phase-6.md)

**Estado (2026-12-08): en curso.** RADV compila y carga en Darwin, y las transferencias Vulkan funcionan con backend software. En la RX 580 real, macOS ya ejecutó SDMA1 desde un kext propio, incluido un `vkCmdFillBuffer` experimental de 4 bytes. Todavía no hay un driver Vulkan utilizable, render ni aceleración gráfica.

## Backend software

| Hito | Evidencia |
|---|---|
| Compilación | `scripts/build-mesa.sh` construye RADV para Darwin x86_64 con un parche mínimo de Mesa y los headers fijados de libdrm. |
| Transporte | `polaris-drm` implementa la interfaz DRM/amdgpu que usa RADV sobre el `IOUserClient` ABI 2 de `PolarisProUC`. |
| Transferencias | `fill-app` pasó 16/16 iteraciones con rellenos, reset, semáforo binario, `VkFence`, `vkCmdCopyBuffer` y copias buffer ↔ imagen lineal. |

El dispositivo de prueba se identifica como CPU y solo aparece con `POLARIS_VK_FILL_TEST=1` y el nombre de aplicación `PolarisPro fill test`. No se instala en el loader del sistema ni se anuncia como RX 580.

## GPU real desde macOS

La RX 580 es la única GPU del equipo. AppleVTD no está activo en el arranque normal; en el arranque USB se verificó un remapeador por dispositivo para `1002:67df`, no el aislamiento DMA. Un error de MMIO o DMA puede colgar la máquina. Cada escritura se probó arrancando desde una USB OpenCore de pruebas, con el EFI interno como recuperación y SSH desde otro equipo.

| Paso | Kext | Resultado |
|---|---|---|
| Sonda de lectura | `PolarisProHW` (`polarispro_hw=1`) | Lee BAR5 junto a los drivers de Apple sin desplazarlos. |
| Escritura temporal | `PolarisProHW` (`polarispro_hw=2`) | SDMA1 escribió `0xDEADBEEF` en VRAM en 10 µs; la ventana se restauró. |
| Reclamo | `PolarisProOwn` (`polarispro_own=1`) | Ocupa las cinco categorías de Apple. No queda `IOFramebuffer`: WindowServer usa un framebuffer virtual y SSH sigue disponible. |
| Lote del motor | `PolarisProOwn` 0.3.0 | Pasaron el preflight, la escritura de control y 65/65 rellenos de 4 KiB, con los dos centinelas intactos y el anillo funcionando después de dar la vuelta. |
| Vulkan → SDMA1 | `PolarisProOwn` 0.4.0 + `polaris-drm` | `vkCmdFillBuffer` de 4 bytes: SDMA1 escribió `0xa51937c2` en VRAM; la aplicación verificó la fence Vulkan y las palabras vecinas. |

### Límites de esta ruta

- Solo hace un relleno de 4 bytes por arranque, en un modo de laboratorio. No hay fallback a CPU.
- El resultado se copia de VRAM al búfer compartido de la aplicación. Todavía no hay búferes Vulkan residentes en VRAM.
- El motor admite un solo uso por arranque y no se rearma después de `stop`, un timeout o un dato incorrecto.
- Sin `IOFramebuffer` no hay imagen en pantalla. El arranque de pruebas sirve para trabajar por SSH, no como escritorio.

## Diagnóstico pasivo

La compilación publicada rechaza preflight y escrituras antes de mapear los BAR: una lectura PCIe bloqueada bajo arbitraje puede impedir la gestión de energía y la terminación. Usa `bash kext/hw-own/collect.sh`; no habilites las sondas antiguas con argumentos de arranque.

El preflight del binario histórico 0.5.0 pasó en la RX 580 (`stage=0x5`, `error=0x0`), sin DMA ni reset. La copia VRAM → VRAM de 4 KiB y el descarte de trabajo siguen siendo pruebas offline.

La RX 580 no anuncia FLR. El reset de bus probado con VFIO volvió a dejarla sin POST y exigió reinicializarla; la prueba Linux de reset por motor fue sobre un atasco de SDMA0, no de SDMA1 en macOS ([fase 5](fase-5.md)). Antes de probar escrituras, falta verificar el alcance del reset sobre el puente y sus otros dispositivos, y confirmar el cese de DMA antes de liberar la ventana. Este lote no ejecuta resets. En el árbol `IOPower` del arranque de laboratorio, la RX 580 y `HDAU@0,1` (audio HDMI/DP) aparecen bajo `IOPP` en `NPE3@2`; por lo tanto, no se debe tratar un reset del bus de ese puente como exclusivo de la función gráfica. Una fence y el drenaje verifican el envío, no autorizan el traspaso: la FFI marca el DMA sin confirmar desde que se arranca el motor, incluso si se pidió detenerlo sin timeout.

## AppleVTD y la ruta del controlador

Con `DisableIoMapper=false`, macOS inició AppleVTD pero no asignó un mapper propio a la función gráfica. Al añadir solo `pci-dev-mapper=1002:67df`, `display@0` publicó `AppleVTDDeviceMapper` con `iommu-selection=0x03`. No se probó una transferencia a RAM ni aislamiento.

En los binarios cargados de macOS 25G342, `AMDRadeonX4000` crea un `IODMACommand` con el mapper de su proveedor. `AMD9500Controller` conserva el comando del búfer de interrupciones dentro de su gestor hasta su destrucción. Es la referencia para integrar el búfer de *writeback* al propietario del motor, no para inferir que una fence o una llamada de limpieza demuestra cese de DMA. La [sonda de mapeo aislada](../../kext/dma-map-probe/README.md) queda deshabilitada: aún falta coordinar la retirada o reubicación del dominio de VT-d. La [prueba de descarte](prueba-descarte-sdma1.md) sigue siendo offline.

## Criterio de cierre

La fase se cierra cuando, en macOS con la RX 580 real:

- Vulkan complete varios envíos de rellenos y copias sobre búferes residentes en VRAM, y SDMA1 vuelva a ejecutar trabajo correcto después de una recuperación comprobada.
- Un shader de cómputo enviado desde Vulkan por MEC/KCQ produzca la salida esperada.
- `vulkaninfo` identifique la RX 580 y pasen los casos seleccionados de dEQP-VK de copias y cómputo básico. Se documentarán los casos ejecutados y sus resultados; no equivale a conformidad Vulkan completa.

Ray query y descriptor buffers se posponen a la fase 7. El render y la salida de pantalla no son criterios de esta fase.

## Siguiente

1. Sesión SDMA1 con varios envíos Vulkan, regiones de VRAM propias y rangos mayores.
2. Gestión de memoria de VRAM para búferes de aplicación, sin copia intermedia.
3. Recuperación y reinicio del motor confirmados antes de permitir otro uso.
4. Después: GFX/compute, imágenes con tiling óptimo y dEQP-VK.
