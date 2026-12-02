# Experimento: transformación de entrada con float4 (descartado)

Hipótesis: la etapa de entrada de Winograd (V = Bᵀ d B) era lenta por escrituras no coalescidas, y escribir 4 teselas por hilo con `float4` la aceleraría 2,5–3 veces.

Medición en RX 580, tiempo de GPU por etapa (20 despachos en un command buffer), C64→64, 224²:

| Etapa | Escalar | float4 | Solo escribir V (techo) |
|---|---|---|---|
| Entrada | 0,589 ms (109 GB/s) | 0,612 ms (105 GB/s) | 0,332 ms (155 GB/s) |

- Las escrituras ya eran coalescidas: V es `[e][c][t]` con `t` contiguo, y `gid.x` es `t`.
- `float4` no mejora nada.
- El 1,4 ms que se citaba era tiempo de pared por etapa (un command buffer por despacho), no tiempo de GPU.

Las 3 etapas están limitadas por memoria a ~160–195 GB/s. Con F(2×2) materializado, el tráfico total en C64 224² es de ~232 MB, con un mínimo de ~1,25 ms. El kernel de Apple completo tarda 0,79 ms, así que con V y M en VRAM no se le puede ganar en esa capa. Hace falta fusionar las etapas.
