# PyTorch MPS en PolarisPro

Probado en RX 580 (macOS Tahoe 26.7.3, Bronze de Monterey) con PyTorch 2.2.2, Python 3.12 y NumPy < 2. PyTorch 2.2.2 es la última wheel oficial para macOS x86_64. Esta prueba usa un entorno virtual separado (`.venv-torch`, ignorado por Git); no modifica Python del sistema.

## Instalación y ejecución

```sh
./scripts/build.sh
uv venv --python 3.12 .venv-torch
uv pip install --python .venv-torch/bin/python 'torch==2.2.2' 'numpy<2'

# Sin plugin
.venv-torch/bin/python tools/torch/check.py
.venv-torch/bin/python tools/torch/bench.py

# Con plugin, GEMM automático y convolución desactivada
./target/release/polaris-run .venv-torch/bin/python tools/torch/check.py
./target/release/polaris-run .venv-torch/bin/python tools/torch/bench.py

# Convolución experimental (opt-in)
POLARIS_MPS_CONV=1 ./target/release/polaris-run .venv-torch/bin/python tools/torch/bench.py CNN
```

Usar `DYLD_INSERT_LIBRARIES=$PWD/target/release/libpolaris_mps.dylib` es equivalente al lanzador en un Python sin hardened runtime. Nunca se cambian los archivos de PyTorch ni del sistema.

## Descubrimiento de la ruta MPSGraph

PyTorch MPS usa MPSGraph para las operaciones medidas. MPSGraph crea el objeto GEMM llamando `newMatrixMultiplicationWithTransposeLeft:...` con M=N=K=0 y consulta **solo** `encodeToCommandBuffer:encoder:...:predicationOffset:transA:transB:` (transposición por llamada). El plugin anterior implementaba únicamente el encode sin `transA:transB:`; MPSGraph usaba el kernel interno aunque hubiese creado el objeto. Ahora están implementados ambos: la ruta antigua de `MPSMatrixMultiplication` y la nueva de MPSGraph.

En PyTorch, `a @ b.t()` llega con frecuencia como GEMM NN tras materializar/reorganizar la transposición. `nn.Linear` sí llega con B transpuesta. No inferir qué kernel se ejecutó por la sintaxis Python: confirmar con `POLARIS_MPS_LOG=1` o `MPS_LOG_INFO=1`.

La política para MPSGraph se calibró aparte de la de `MPSMatrixMultiplication`. En GEMM NN por lotes de atención, el kernel interno de Apple llega a 0,1–0,3 TFLOPS en matrices chicas; PolarisPro gana hasta 8 veces. Con K=64, Apple gana y el plugin devuelve el caso. En GEMM NN sin lote están parejos salvo formas anchas y 4096³. `POLARIS_MPS_MIN_DIM=0` fuerza el plugin para diagnosticar, pero puede empeorar casos pequeños.

## Corrección

`tools/torch/check.py` compara las salidas MPS en fp32 contra una referencia CPU en fp64: GEMM NN/NT/TN en tamaños cuadrados e irregulares, `nn.Linear` con bias, `bmm`, atención Q·Kᵀ, gradientes de pesos y entrada de Linear, y `conv2d` 3×3 con C64/128/256. La referencia numérica se calcula **antes** de mover el módulo a MPS. Todos los casos OK en la ruta Apple, en la política por defecto de PolarisPro y forzando GEMM/Winograd. Error relativo máximo observado 2,9·10⁻⁶.

## Rendimiento de PyTorch (tiempo de pared)

Mediana de 3 ejecuciones alternadas de `tools/torch/bench.py`, con calentamiento y `torch.mps.synchronize()` después de cada lote de iteraciones. Los datos son de este equipo, no una predicción de otros modelos:

| Caso | Apple | PolarisPro | Aceleración |
|---|---:|---:|---:|
| MLP 1024-4096-4096-1024, batch 2048, entrenamiento | 394,6 ms | 126,4 ms | 3,1× |
| MLP 2048-8192-8192-2048, batch 1024, entrenamiento | 2823,8 ms | 252,1 ms | 11,2× |
| Transformer sintético de 4 bloques (d768, 12 cabezas, secuencia 512, batch 8), inferencia | 693,1 ms | 188,6 ms | 3,7× |
| Mismo Transformer, entrenamiento (SGD) | 1131,1 ms | 478,8 ms | 2,4× |
| CNN tipo VGG, 112², batch 8, inferencia | 40,9 ms | 41,8 ms | sin mejora |

El Transformer es una implementación de prueba local, **no** un checkpoint preentrenado ni un modelo Hugging Face. La CNN con `POLARIS_MPS_CONV=1` tampoco mejoró (~41,6 ms). La mayor ganancia en MLP/Transformer viene de `nn.Linear` y GEMM por lotes; no extrapolarla a convoluciones.

Para el caso `nn.Linear(4096,4096)` batch 4096, una ejecución dio 835 ms (Apple) frente a 68 ms (PolarisPro), pero no se usó ese dato aislado en la tabla; las pruebas repetidas del MLP confirman la dirección de la mejora sin depender de un solo resultado.

- **MLP pequeño:** `395,4 / 126,1 = 3,1×`; **MLP grande:** `2832,9 / 254,6 = 11,1×`.
- **Transformer inferencia:** `688,7 / 187,4 = 3,7×`; **entrenamiento:** `1129,3 / 479,3 = 2,4×`.

Las cifras en la tabla son medianas de una serie de corridas alternadas; otra repetición de comprobación dio los tiempos de arriba. La política de GEMM NN se afinó con las formas de `tools/torch/shapes.py` y `bshapes.py`; el resultado del modelo entero se volvió a medir después de ese ajuste.

## Límites

- PyTorch 2.2.2 es antiguo; la disponibilidad de MPS y la implementación de cada operación no representan PyTorch moderno en Apple Silicon.
- No se midieron modelos publicados, exactitud de entrenamiento a largo plazo, consumo de VRAM ni estabilidad durante horas.
- La convolución 2D usa el Winograd por defecto solo en las 3×3 con C y K ≥ 128; el resto sigue en Apple (`POLARIS_MPS_CONV=0` la apaga). Las medidas de esta página son anteriores a ese cambio.
- Los tiempos son de pared con sincronización; el tiempo de GPU puede diferir por sobrecarga de MPSGraph y Python.
