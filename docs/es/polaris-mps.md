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
| `POLARIS_MPS_CONV=0` | Apaga la convolución 2D de MPSGraph/NDArray. Por defecto está activa y solo toma las 3×3 stride 1 con C y K ≥ 128 (Winograd), donde empata o gana; el resto lo hace Apple |
| `POLARIS_MPS_CONV_ALL=1` | Usa también el GEMM implícito en las demás convoluciones (pierde con Apple; para medir) |
| `POLARIS_MPS_CNN=1` | Activa la convolución de `MPSCNNConvolution` (experimental: empata en 3×3 grandes y pierde en las chicas, ver abajo). Pone `MPS_ALLOW_ALL_PLUGINS=1`. Por defecto la hace Apple |
| `POLARIS_MPS_WINO_ALL=1` | Usa Winograd también con C o K < 128, o con K·C > 65536 |
| `POLARIS_MPS_WCACHE=0` | Desactiva la caché de pesos transformados |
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

- **NN sin lote:** parejo en general; PolarisPro gana en las formas anchas y 4096³. **NN por lotes de atención:** Apple cae a 0,1–0,3 TFLOPS en ciertas formas, y el plugin gana hasta 8×; con K=64 se deja a Apple.
- **Con transposición en PyTorch:** la política anterior ayuda en modelos completos, aunque algunos GEMM aislados pierden; hay que refinarla por forma. `POLARIS_MPS_MIN_DIM=0` fuerza el plugin para diagnóstico, no como ajuste recomendado.

Estas cifras corresponden a **MPSMatrixMultiplication**, no a PyTorch/MPSGraph. En PyTorch, `a @ b.t()` suele llegar al plugin como NN tras materializar/reorganizar B; el kernel interno y los umbrales son distintos. `nn.Linear` sí llega con B transpuesta y acelera los modelos medidos. Ver [pruebas en PyTorch](pytorch.md).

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

**Winograd F(2×2, 3×3) fusionado** (`crates/polaris-mps/src/wino.metal`, `polaris_wino_fused`). Se usa para los 3×3 con stride 1 cuando C ≥ 128 y K ≥ 128. Funciona en dos despachos:

1. **Filtro:** `polaris_wino_filter_t` calcula Uᵀ = G g Gᵀ (16 planos C×K, con k contiguo).
2. **Kernel fusionado:** cada threadgroup de 256 hilos calcula 32 canales de salida × 32 teselas de los 16 planos. Por cada bloque de 8 canales de entrada, copia U a LDS, lee las ventanas 4×4, aplica Bᵀ d B en LDS y cada hilo acumula un bloque 8×8 de su plano en registros. Al final aplica Aᵀ M A y escribe Y.

V y M nunca pasan por VRAM. En C64 224², el tráfico baja de ~232 MB a ~26 MB. LDS: 32 KB exactos, con 2 threadgroups por CU.

**Kernel aislado** (`FUSED=1 target/wino-tune`, tiempo de GPU del kernel fusionado, error ≤ 2,8·10⁻⁶):

| Capa | Separado (4 etapas) | Fusionado |
|---|---|---|
| C64→64 224² | 1,57 ms | 0,95 ms |
| C128→128 112² | 0,97 ms | 0,87 ms |
| C256→256 56² | 0,89 ms | 0,92 ms |
| C512→512 28² | 1,42 ms | 1,22 ms |
| lote 8, C64 56² | 0,85 ms | 0,49 ms |

Lo que resolvió el tiempo en el kernel fusionado:
- **Ventana de entrada:** se precalculan el desplazamiento y una máscara de 16 bits una sola vez, en lugar de recalcular los límites en cada canal. Ganancia de 10–15 %.
- **Precarga del bloque siguiente en registros:** ganancia de ~8 %.
- **Leer U transpuesto (k contiguo):** ~15 % mejor que con c contiguo.

No ayudaron: leer U con `float4` (+5–10 %, peor) y compartir columnas de la ventana entre hilos con `simd_shuffle_down` (+30 %, peor).

**Dentro de MPSGraph** (mediana de 3 corridas alternadas, tiempo de GPU por iteración, que incluye la transformación del filtro):

| Capa | GPU Apple | GPU PolarisPro | Pared Apple | Pared PolarisPro |
|---|---|---|---|---|
| C64→64 224² | 0,82 ms | (MPS) | 3,59 ms | 3,77 ms |
| C128→128 112² | 1,10 ms | **0,96 ms** | 2,19 ms | **1,94 ms** |
| C256→256 56² | 1,25 ms | 1,24 ms | 2,38 ms | **1,87 ms** |
| C512→512 28² | 2,01 ms | 1,98 ms | 2,85 ms | **2,60 ms** |
| lote 8, C64 56² | 0,49 ms | (MPS) | 1,93 ms | 1,75 ms |

- **C ≥ 128:** empata o gana hasta un 15 % en GPU, y gana entre un 9 y un 21 % en tiempo de pared.
- **C = 64:** el 3×3 de Apple sigue ganando (0,82 frente a 0,95 ms), así que esos casos se devuelven a MPS. `POLARIS_MPS_WINO_ALL=1` fuerza Winograd en todos los casos.
- **Transformación del filtro:** ahora usa caché (ver abajo).

**Caché de pesos transformados (U).** Cada nodo de convolución guarda, por cola de comandos, U y una copia bit a bit de los pesos (Snap). En cada llamada:

1. `polaris_wino_snap_check` compara W con Snap (lectura contigua). Donde difieren, actualiza Snap y escribe los argumentos de un despacho indirecto.
2. `polaris_wino_filter_t` se lanza con `dispatchThreadgroupsWithIndirectBuffer`. Si los pesos no cambiaron, se lanza con 0 threadgroups.

La caché se valida por contenido y no por identidad del buffer. MPSGraph entrega el mismo `MTLBuffer` de pesos en cada ejecución (lo comprobé con una sonda), tanto para pesos constantes como para placeholders, y el contenido puede cambiar (entrenamiento). La caché se libera en `-dealloc` del nodo. `POLARIS_MPS_WCACHE=0` la desactiva.

**Verificación:** `CHECK=1 target/conv-bench` ahora repite cada caso después de modificar pesos dentro del mismo buffer. `target/wcache-tune` comprueba los casos en frío, sin cambios y con un solo peso modificado. Todo da OK.

**Filtro aislado** (`target/wcache-tune`, tiempo de GPU):

| C = K | Recalcular siempre | Caché, pesos sin cambios |
|---|---|---|
| 128 | 0,021 ms | 0,020 ms |
| 256 | 0,110 ms | 0,057 ms |
| 512 | 0,682 ms | 0,094 ms |

**Dentro de MPSGraph** (mediana de 5 corridas alternadas, tiempo de GPU):

| Capa | Apple | Recalcular | Con caché |
|---|---|---|---|
| C128→128 112² | 0,871 | 0,912 | 0,907 |
| C256→256 56² | 1,089 | 1,040 | **0,986** |
| lote 4, C256 56² | 3,371 | 3,540 | 3,393 |

La ganancia es pequeña (hasta 0,15 ms), porque en las capas donde se usa Winograd la transformación del filtro ya era barata. En C512 ahorraría ~0,6 ms, pero esas capas no se usan, por dos razones:

- **C512 28²:** MPS no le pasa la capa al plugin.
- **C512 56²:** MPS sí se la pasa, pero el kernel fusionado tarda 6,3 ms frente a 3,4 ms de Apple. U ocupa 16 MB y no cabe en la L2 de 2 MB, así que el kernel queda limitado por memoria. Por eso el plugin devuelve a MPS las capas con K·C > 65536. `POLARIS_MPS_WINO_ALL=1` fuerza Winograd igual.

Hay una corrección respecto de mediciones anteriores: algunas cifras de "C512 28²" con el plugin activo eran en realidad de Apple, porque MPS no le pasaba esa capa al plugin.

**Por defecto (desde 2026-12-02):** la convolución está activa, pero solo en las capas
donde gana. Toma las 3×3 stride 1 con C y K ≥ 128 (Winograd); el resto vuelve a MPS.
Medido con `GPUTIME=1 target/conv-bench` (MPSGraph, tiempo de GPU por iteración):

| Capa 3×3 | Apple | PolarisPro |
|---|---|---|
| C=128 112² | 1,103 ms | 1,075 ms |
| C=256 56² | 1,383 ms | **1,149 ms** |
| C=128 56² | 0,500 ms | **0,332 ms** |
| C=128 28² | 0,431 ms | 0,432 ms |
| C=128 28², lote 4 | 0,460 ms | 0,468 ms |
| C=256 28² | 0,600 ms | 0,565 ms |
| C=256 14² | 0,608 ms | **0,520 ms** |
| C=256 14², lote 8 | 0,767 ms | 0,765 ms |

El GEMM implícito (1×1, stride 2, C < 128) pierde en todas las capas medidas, así que esas
capas las hace Apple. `POLARIS_MPS_CONV_ALL=1` lo fuerza. Falta probarlo con modelos
reales.

**Experimentos descartados:** `research/probes/wino-input4/` (transformación de entrada con `float4`: las escrituras ya eran contiguas y no mejoró).

## MPSCNNConvolution (experimental, opt-in)

Es la API clásica de MPS, sobre `MPSImage` (texturas). Se activa con `POLARIS_MPS_CNN=1`.

Lo que hace MPS, medido en Tahoe 26.7.3 con `research/probes/cnnplug.m`:

- Consulta `-[MTLDevice newCNNConvolutionWithDescriptor:convolutionData:]` siempre, pero
  **solo usa el plugin con `MPS_ALLOW_ALL_PLUGINS=1`**. Lo lee tarde, así que la librería
  lo pone al cargarse. Solo afecta a los selectores que el dispositivo responde, que son
  los de esta librería.
- El objeto devuelto tiene que heredar de `MPSExternalCNNUnary`, una clase no pública de
  MPSNeuralNetwork. MPS llama a su `encodeBatchToCommandBuffer:…sourceTextures:…`.
- Los pesos llegan en `[K][kH][kW][C]` y en float16, aunque la fuente los dé en float32.
  El bias llega en float32. Hay una textura por imagen, `texture2d_array` con 4 canales
  por capa.
- **Si el encode devuelve ≠ 0, MPS no usa su kernel: la salida queda vacía.** Pasa al
  revés que en el GEMM. Por eso todo lo no soportado se rechaza al crear el objeto:
  4 canales o menos (textura 2D), grupos, depthwise, transpuesta, batch norm fusionado y
  neuronas distintas de ReLU.
- `edgeMode` clamp: el kernel de Apple da lo mismo que con zero, y este también.

**Corrección:** `target/cnn-check` compara 15 casos con el kernel de Apple en la misma
app: stride 2, dilatación 2, 1×1, 5×5, ReLU, lotes, offset, edgeMode, float32 y
4 canales o menos. Todos dan OK. El error es de 1 ulp de float16 (≤ 9,8·10⁻⁴ sobre
valores de hasta 1,7).

```sh
DYLD_INSERT_LIBRARIES=target/release/libpolaris_mps.dylib target/cnn-check
```

**Qué capas toma:** solo 3×3, stride 1, C y K ≥ 128 y K·C ≤ 65 536. Todo lo demás se
rechaza al crear y lo hace Apple. `POLARIS_MPS_WINO_ALL=1` toma también las demás 3×3
(para medir).

**Cómo:** Winograd F(2×2,3×3) fusionado de `wino.metal`, en versión híbrida
(`polaris_wino_fused_buf2tex`):

1. La entrada se copia de la textura a un buffer NCHW float32.
2. El kernel fusionado lee ese buffer y escribe la textura de salida directamente, con
   bias y ReLU. Toma hasta 8 imágenes por despacho, con arreglos de texturas.
3. U se calcula una vez por cola: los pesos son nuestros y no cambian.

El kernel directo (`polaris_cnn_conv`) solo queda de respaldo, para lo que el Winograd
rechace al codificar.

**Rendimiento (tiempo de GPU, RX 580; 3 corridas, ±10 % de ruido):**

| Capa 3×3 | Apple | PolarisPro |
|---|---|---|
| C=128 112×112 | 1,07–1,12 ms | 1,05–1,34 ms |
| C=256 56×56 | 1,08–1,09 ms | 1,07–1,15 ms |
| C=128 28×28, 4 imágenes | 0,31–0,33 ms | 0,49–0,50 ms |
| C=128→256 27×27, 2 imágenes | 0,26–0,29 ms | 0,46–0,47 ms |

- En capas grandes **empata** con Apple.
- En 28×28 y menores **pierde 1,6–1,8×**. Hay pocas teselas, así que la GPU queda
  medio vacía. La decisión se toma al crear la convolución, sin el tamaño de la imagen,
  y al codificar ya no se puede devolver a MPS.

Probé tres variantes:

| Variante | C=128 112×112 | C=256 56×56 |
|---|---|---|
| Copia de entrada y salida a NCHW | 1,19 ms | 1,49 ms |
| Leer la textura directo (`POLARIS_MPS_CNN_TEXIN=1`) | 1,31–1,44 ms | 1,88–2,20 ms |
| **Híbrida (por defecto)** | 1,05–1,34 ms | 1,07–1,15 ms |

Leer la textura directo es más lento: cada texel float16 trae 4 canales, y eso pesa más
que un float32 de un buffer. Leer los texeles como `float4` en un solo hilo fue 4–5×
más lento, por la presión de registros.

En la API MPSCNN, Apple es más rápido que en MPSGraph. En C=128 112×112 tarda ~1,1 ms,
y nuestro Winograd sobre buffers tarda 0,87 ms. Para ganar en capas chicas haría falta
un tile más chico cuando hay pocas teselas.

## Pendiente

- Afinar NT/TT, que todavía están lejos del techo (FMA 5,8 TFLOPS).
- Convoluciones: Winograd que gane con C = 64 y con K·C grande (bloques de K que reutilicen U en L2); F(4×4,3×3); kernel rápido para `MPSCNNConvolution` (hoy es correcto pero más lento que Apple).
- Probar con apps reales (Core ML, PyTorch MPS) y medir el efecto completo.
- Cargar el plugin en apps con hardened runtime.
