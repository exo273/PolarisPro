# polaris-mps — plugin MPS para Polaris

[Inicio](../../README.md) · [Plan técnico](plan.md)

`libpolaris_mps.dylib` acelera `MPSMatrixMultiplication` y los `matmul` de MPSGraph en tarjetas AMD Polaris (RX 470/480/570/580/590) con el driver Metal actual (Bronze). No toca el sistema: se carga por proceso.

## Cómo funciona

MetalPerformanceShaders usa kernels del driver cuando el `MTLDevice`:
1. responde a `newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:resultColumns:interiorColumns:alpha:beta:`, y
2. tiene un nombre que contiene "AMD" (o "Intel").

El driver Bronze de Polaris no trae ese método. La librería lo agrega a `MTLIOAccelDevice` (la superclase de `BronzeMtlDevice`) al cargarse y solo actúa cuando el dispositivo es `BronzeMtlDevice`. MPS crea un objeto `PolarisMPSGemm` y llama a su método `encodeToCommandBuffer:encoder:options:batchSize:resultRows:resultColumns:interiorColumns:alpha:beta:A:aInfo:B:bInfo:C:cInfo:predicationBuffer:predicationOffset:`. Cada `*Info` es `{offset, rowBytes, matrixBytes, dataType}`.

- Si el plugin devuelve 0, MPS usa el resultado del plugin (`MPS_LOG_INFO=1` muestra `Plugin Matrix Multiply`).
- Si devuelve otro valor, MPS usa su propio kernel (`Internal Matrix Multiply`).

El plugin devuelve "no" en estos casos:
- tipos distintos de float32;
- con predicación;
- con desplazamientos no alineados a 4 bytes;
- en tamaños donde MPS es más rápido (tabla de abajo).

El kernel (`crates/polaris-mps/src/gemm.metal`) usa estos parámetros:
- tile de 128×128 por threadgroup, con 256 hilos y 8×8 resultados por hilo;
- K en bloques de 8 a través de LDS;
- cuatro variantes según la transposición de A y B;
- lotes, offsets, `rowBytes` con relleno, `alpha` y `beta`.

## Uso

```sh
./scripts/build.sh
./target/release/polaris-run <programa> [args...]
# o bien
DYLD_INSERT_LIBRARIES=$PWD/target/release/libpolaris_mps.dylib <programa>
```

| Variable | Efecto |
|---|---|
| `POLARIS_MPS_LOG=1` | Muestra cada GEMM y si lo hizo PolarisPro o MPS |
| `POLARIS_MPS_DISABLE=1` | No instala el plugin |
| `POLARIS_MPS_MIN_DIM=<n>` | Umbral único: PolarisPro si min(M,N,K) ≥ n (0 = siempre) |
| `MPS_LOG_INFO=1` | Log de Apple: `Plugin` o `Internal Matrix Multiply` |

Límite: `DYLD_INSERT_LIBRARIES` no funciona en apps con hardened runtime ni en binarios de Apple. Para esas apps hará falta otro mecanismo de carga (pendiente).

## Corrección

`target/mps-check` compara contra un GEMM de referencia en CPU (double). Cubre:
- las 4 transposiciones;
- lotes de 1 a 3;
- tamaños no múltiplos de 128 (300×517×131, 777×1025×999);
- `rowBytes` con relleno y offset en A;
- `alpha`/`beta` distintos de 1/0.

También comprueba que el relleno de C quede intacto. Resultado: **todos los casos OK**, error relativo máximo 7·10⁻⁶. Pasa tanto con la política por defecto como con `POLARIS_MPS_MIN_DIM=0`, que fuerza el plugin en todos los casos.

## Rendimiento medido

RX 580 8 GB, macOS Tahoe 26.7.3 con el Bronze de Monterey (OCLP). Matrices cuadradas fp32 en VRAM, tiempo de pared con varias ejecuciones en cola (`target/mps-bench-t`). TFLOPS:

| N | NN Apple | NN PolarisPro | TN Apple | TN PolarisPro | NT Apple | NT PolarisPro | TT Apple | TT PolarisPro |
|---|---|---|---|---|---|---|---|---|
| 512 | 0,88 | 1,33* | 1,77 | 1,81* | 0,22 | **0,49** | 1,01 | 0,87* |
| 1024 | 2,26 | 2,19* | 2,73 | 2,88* | 0,38 | **1,76** | 0,92 | **2,24** |
| 2048 | 3,11 | 3,08* | 3,00 | **3,20** | 0,38 | **1,60** | 0,94 | **2,13** |
| 4096 | 3,14 | **3,39** | 1,01 | **3,67** | 0,24 | **1,51** | 0,30 | **2,18** |
| 8192 | 2,08 | **3,65** | 0,39 | **3,14** | 0,07 | **2,47** | 0,17 | **1,39** |

\* En esa celda el plugin le deja el trabajo a MPS, así que la diferencia es variación entre ejecuciones.

- **NT** (B transpuesta, el caso típico de una capa lineal `x·Wᵀ`): de 4 a 35 veces más rápido.
- **TN/TT grandes:** de 7 a 9 veces más rápido. Ahí MPS de Apple se cae.
- **NN grande:** hasta 1,75 veces más rápido.
- MPSGraph `matmul` en N=8192 también pasa por el plugin (`Plugin Matrix Multiply` en el log), pero su tiempo total cambia poco, porque MPSGraph reparte el trabajo de otra forma. Está pendiente analizarlo.

## Pendiente

- Afinar NT/TT, que todavía están lejos del techo (FMA 5,8 TFLOPS).
- Convoluciones: `newCNNConvolutionWithDescriptor:convolutionData:`.
- Probar con apps reales (Core ML, PyTorch MPS) y medir el efecto completo.
- Cargar el plugin en apps con hardened runtime.
