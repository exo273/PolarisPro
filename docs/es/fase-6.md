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

La RX 580 es la única GPU del equipo, sin IOMMU (`AppleVTD = 0`). Un error de MMIO o DMA puede colgar la máquina. Cada escritura se probó arrancando desde una USB OpenCore de pruebas, con el EFI interno como recuperación y SSH desde otro equipo.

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

## Ejecución

Arranca desde la USB de pruebas con `-amd_no_dgpu_accel polarispro_hw=1 polarispro_own=1 polarispro_sdma1_write=1`. Si macOS deja de responder, apaga y vuelve a arrancar desde el EFI interno. El preflight es de solo lectura.

Usa **una** de estas dos pruebas de escritura por arranque, porque ambas consumen el único permiso de escritura del motor.

```sh
cd ~/Proyectos/PolarisPro
sudo bash kext/hw-own/install.sh install   # desde el EFI interno
sudo bash kext/hw-own/install.sh batch     # lote del motor

# o bien: preflight + Vulkan
b="$HOME/Proyectos/mesa-src/build-radv"
sudo bash kext/hw-own/install.sh preflight &&
sudo env POLARIS_VK_FILL_TEST=1 POLARIS_VK_SDMA1_TEST=1 \
  "$b/fill-app" "$b/src/amd/vulkan/libvulkan_radeon.dylib" sdma1
```

`batch` guarda la captura y cada etapa en `target/hw-own/diagnosticos/lote.*` (directorio privado de root). Desde el EFI interno, `kext/hw-own/collect.sh` recupera los logs de arranques anteriores.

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
