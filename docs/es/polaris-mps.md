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
| `POLARIS_MPS_CONV=1` | Activa la convolución 2D (experimental: Winograd para 3×3, GEMM implícito para el resto) |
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

## Convoluciones (experimental, opt-in)

MPSGraph (y por lo tanto Core ML y PyTorch MPS) consulta `-[MTLDevice newNDArrayConvolution2DWithDescriptor:]` en cada convolución NCHW. La librería lo implementa con un kernel de GEMM implícito: im2col al vuelo, tile de 64×64, 4×4 resultados por hilo y precarga del bloque siguiente en registros (`crates/polaris-mps/src/conv.metal`).

Lo que entrega MPS (medido):
- **Descriptor** `MPSPluginNDArrayConvolutionDescriptor`. Trae `kernelSizes`, `strides` y `dilationRates` como struct `{u64 x,y,z}` (en x86_64 se lee con `objc_msgSend_stret`), además de `groups`, `dataFormat` (u32, 0 = NCHW) y `weightsFormat` (u32, 1 = OIHW).
- **Encode** `encodeToCommandBuffer:encoder:options:pluginOptions:primaryBuffer:primaryInfo:secondaryBuffer:secondaryInfo:destinationBuffer:destinationInfo:padding:predicationBuffer:predicationOffset:`. Cada `*Info` es `{u64 offset; u32 dims[4] (W,H,C,N); u32 strides[4] en bytes; u32 dataType}`, y `padding` es `{izq, der, arriba, abajo}` en i64.

MPS decide qué formas manda al plugin:
- **Por defecto:** solo 3×3 con stride y dilatación 1, relleno simétrico y tensores empaquetados.
- **Con `MPS_ALLOW_ALL_PLUGINS=1`:** también 1×1 e imágenes chicas.
- **Nunca:** stride 2, 5×5 ni relleno asimétrico.

**Corrección:** `CHECK=1 target/conv-bench` compara contra una convolución en CPU. Probé 3×3 y 1×1, lotes de 1 y 2, tamaños impares, relleno SAME y VALID, y C=3. Todos los casos dan OK, con error ≤ 3·10⁻⁷.

**Rendimiento** (TFLOPS fp32, tiempo de pared, MPSGraph):

| Capa | Apple | PolarisPro |
|---|---|---|
| 3×3 C64→64 224² | 1,22 | 1,26 |
| 3×3 C128→128 112² | 2,27 | 2,00 |
| 3×3 C256→256 56² | 2,46 | 1,86 |
| 3×3 C512→512 28² | 1,90 | 1,75 |
| 3×3 lote 8, C64 56² | 1,16 | 1,21 |
| 1×1 C256→64 56² | 0,20 | 0,24 |
| 1×1 C512→512 28² | 0,61 | 0,64 |

El kernel aislado (`target/conv-tune`) llega a 1,4–2,4 TFLOPS en 3×3 y a 1,2–1,4 en 1×1 grande. Dentro de MPSGraph los 1×1 rinden mucho menos (0,2–0,6) tanto con Apple como con PolarisPro, porque el costo lo domina el propio MPSGraph y no el kernel.

**Winograd F(2×2, 3×3)** (`crates/polaris-mps/src/wino.metal`). Para los 3×3 con stride 1, que son justo los que MPS manda al plugin, se usa Winograd en cuatro etapas dentro del encoder de MPS:

1. **Filtro:** U = G g Gᵀ, 16 planos K×C.
2. **Entrada:** V = Bᵀ d B, 16 planos C×T, donde T son las teselas 2×2 de todo el lote.
3. **GEMM:** 16 GEMM por lotes M = U·V, con tile de 64×128 y precarga.
4. **Salida:** Y = Aᵀ M A.

Los buffers intermedios se reutilizan por cola de comandos. Crearlos en cada llamada costaba hasta 1 ms.

**Kernel aislado** (`target/wino-tune`, las 4 etapas, error ≤ 2,8·10⁻⁶):

| Capa | ms | TFLOPS efectivos |
|---|---|---|
| C64→64 224² | 1,58 | 2,34 |
| C128→128 112² | 0,98 | 3,77 |
| C256→256 56² | 1,05 | 3,53 |
| C512→512 28² | 1,25 | 2,97 |
| lote 8, C64 56² | 0,86 | 2,14 |

Probé dos alternativas que resultaron peores:
- **El GEMM de 128×128 de `gemm.metal` para las 16 matrices:** 1,1–2,9 TFLOPS. Con K = 64 o T chico, medio tile queda vacío.
- **Una versión que fusiona la transformación de entrada con la carga del GEMM:** 1,9–2,9 TFLOPS.

**Dentro de MPSGraph** (mediana de 3 corridas alternadas; tiempo de GPU por iteración medido con `GPUStartTime`/`GPUEndTime`):

| Capa | GPU Apple | GPU PolarisPro | Pared Apple | Pared PolarisPro |
|---|---|---|---|---|
| C64→64 224² | 0,79 ms | 1,75 ms | 3,30 ms | 3,29 ms |
| C128→128 112² | 1,14 ms | 1,42 ms | 2,27 ms | 2,38 ms |
| C256→256 56² | 1,27 ms | **1,05 ms** | 2,29 ms | **1,58 ms** |
| C512→512 28² | 1,58 ms | 1,95 ms | 2,44 ms | 2,89 ms |
| lote 8, C64 56² | 0,47 ms | 0,88 ms | 1,57 ms | 1,60 ms |

**Conclusión:** el kernel de Apple para 3×3 ya rinde 3–4,7 TFLOPS efectivos en tiempo de GPU, por encima de lo que se le atribuía. Nuestro Winograd F(2×2) solo le gana en C256 56². Además, el tiempo de pared lo domina la codificación en CPU de MPSGraph, de 0,6 a 2,4 ms por iteración. Por eso la convolución sigue siendo **opt-in** (`POLARIS_MPS_CONV=1`).

Próximos pasos posibles:
- La transformación de entrada en 224² tarda 1,4 ms por el ancho de banda: escribe 51 MB repartidos en 16 planos.
- F(4×4, 3×3) reduce 4 veces las multiplicaciones en lugar de 2,25.

## Pendiente

- Afinar NT/TT, que todavía están lejos del techo (FMA 5,8 TFLOPS).
- Convoluciones: transformación de entrada más eficiente, F(4×4,3×3) y `newCNNConvolutionWithDescriptor:` (API MPSCNN clásica).
- Probar con apps reales (Core ML, PyTorch MPS) y medir el efecto completo.
- Cargar el plugin en apps con hardened runtime.
