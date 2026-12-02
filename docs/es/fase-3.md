# Fase 3: encender la GPU desde Rust

[Hoja de ruta](hoja-de-ruta.md) · [Plan técnico](plan.md)

Hay una sola RX 580, que también maneja la pantalla. Por eso la fase avanza por pasos, del
menos al más riesgoso. Todo corre en un Linux live (CachyOS desde el USB Ventoy), nunca
en macOS. Un error ahí cierra un proceso o, en el peor caso, obliga a reiniciar.

| Paso | Qué hace | amdgpu | Pantalla | Riesgo |
|---|---|---|---|---|
| 3.1 | Rust lee registros reales por el BAR de MMIO, solo lectura | cargado | sigue | casi nulo |
| 3.2 | Lecturas indirectas (SMC, PCIE) | cargado | sigue | bajo: escribe un registro índice que amdgpu también usa |
| 3.3 | Pasar la GPU a VFIO y leer desde ahí | descargado | **se apaga** | bajo; hace falta SSH |
| 3.4 | Intérprete AtomBIOS y POST de la tarjeta | descargado | apagada | medio: puede colgar la GPU (se recupera reiniciando) |
| 3.5 | GMC 8.1, IH, firmware del SMU, CP GFX8, SDMA3 | descargado | apagada | medio |
| 3.6 | `WRITE_DATA` + fence por GFX y por SDMA, con interrupción | descargado | apagada | medio: criterio de la fase |

Desde el paso 3.3 la pantalla se apaga, porque amdgpu suelta la única GPU. Para seguir
hace falta entrar por SSH desde otro equipo o desde el teléfono.

## 3.1: lectura MMIO desde Rust

`crates/polaris-linux` compila en el Mac un binario estático para Linux,
`polaris-mmio`. Ese binario hace esto:

1. Busca las Polaris con los mismos IDs que `tools/linux-collect.sh`.
2. Mapea `resource5`, el BAR de registros (256 KiB), **solo lectura**.
3. Lee una lista fija de registros de estado con el `RegisterWindow` de
   `polaris-pro-core` y los offsets de `polaris-regs`.
4. Lee los mismos registros por `debugfs/dri/N/amdgpu_regs`, es decir, por amdgpu, y
   compara.

Son registros de estado, sin efectos al leerlos: GRBM, SRBM, CP, RLC, SDMA, GMC y BIF.

Criterio: los registros estables (memoria, straps, configuración) dan **igual** por
Rust y por amdgpu. Los de estado pueden cambiar entre dos lecturas.
