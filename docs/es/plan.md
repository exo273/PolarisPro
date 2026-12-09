# PolarisPro — plan técnico (ES)

[English summary](../../README.md#english) · [Inicio](../../README.md)

Driver Polaris (RX 580) en Rust para macOS — objetivo Metal 3, meta Metal 4

Máquina: X79 / Xeon E5-2650 v2 (sin AVX2) · Sapphire Nitro+ RX 580 8 GB `1002:67df` rev `e7` · macOS Tahoe 26.7.3 (25G342) con Polaris de Monterey vía OCLP + AMFIPass + Lilu.
Fecha: 2026-12-02 (rev. 2: mínimo Metal 3, ideal Metal 4).
Fuentes: Linux `torvalds/linux` @ `693c2e0` (checkout parcial de `drivers/gpu/drm/amd`), Mesa `main` (`src/amd/vulkan/radv_physical_device.c`), Apple *Metal Feature Set Tables* (23-oct-2026) y pruebas en esta máquina ([`research/probes/`](../../research/probes/): `fam4`, `m4b`, desensamblado `gsf.txt`).

---

## 1. Qué decide "Metal 3" y "Metal 4" en macOS (medido aquí)

`supportsFamily:` no consulta capacidades. Metal.framework arma la lista de familias en `getSupportedFamilies(MTLDeviceFeatureProfile)` a partir de un solo número que entrega el driver: el `featureProfile`. Desensamblé esa función en Tahoe 26.7.3 y la probé forzando cada perfil con lldb (`fam4`):

| `featureProfile` | Familias que expone | Quién lo usa |
|---|---|---|
| `0x2711` (10001) | Common1-3, Mac1-2 | Polaris hoy (Bronze de Monterey **y** de Tahoe) |
| `0x2712` (10002) | lo anterior + **Metal3** (5001) | Vega, Navi |
| `0x4e22` | Apple1-8, Common1-3, **Metal3 + Metal4** | perfil tipo Apple |
| `0x7534`-`0x7536` | Apple1-8/9, Common1-3, **Metal3 + Metal4** | Apple Silicon |

**Ningún perfil de tipo Mac (0x271x) incluye Metal4.** Las tablas de Apple lo confirman: "el modelo de programación Metal 4 está disponible desde Apple7".

Lo que **sí** existe en Intel:
- El Metal.framework x86_64 trae toda la API de Metal 4 (`MTL4CommandQueue`, `MTL4CommandAllocator`, `MTL4ArgumentTable`, `MTL4Compiler`, tensores, counter heaps…). Con la familia forzada a Metal4, la clase base `_MTLDevice` devuelve `nil` en todos los constructores (prueba `m4b`). **Los objetos de Metal 4 los tiene que implementar el plugin del driver.**
- Los drivers AMD nativos de Tahoe (`AMDMTLBronzeDriver` 7.1.8 y `AMDRadeonX6000MTLDriver`, en el cryptex) **ya contienen** los métodos `newMTL4CommandQueue`, `newCommandAllocator`, `newArgumentTableWithDescriptor:`, `newCompilerWithDescriptor:`, `newTensorWithDescriptor:` y `newCounterHeapWithDescriptor:`, aunque nunca anuncian la familia. Sirven de referencia de cómo se mapea Metal 4 a hardware AMD.

Consecuencias para el plan:
- **Metal 3:** el driver reporta `0x2712`, como Vega y Navi. Es honesto si implementamos lo que exige la familia.
- **Metal 4:** hay que (a) implementar la API de Metal 4 en el plugin y (b) hacer que el framework anuncie la familia 5002:
  1. **Recomendado:** reportar `0x2712` y añadir 5002 a la lista con un hook en memoria de `getSupportedFamilies` desde nuestro propio plugin, que ya está cargado en cada proceso que usa Metal. Es la técnica del shim que ya probamos para forzar Metal 3, y no toca el disco del sistema.
  2. Plan B: reportar un perfil Apple (`0x4e22`/`0x7534`). Da Metal4 sin hook, pero también anuncia Apple1-8. Eso obliga a emular funciones exclusivas de las GPU de Apple, que renderizan por mosaicos (TBDR): tile shaders, imageblocks, programmable blending, memoryless, raster order groups y texturas ASTC/ETC/PVRTC. Además, las apps tomarían caminos de Apple Silicon.

## 2. Qué exige cada nivel y cómo se cubre en Polaris (GFX8)

Polaris no tiene hardware de ray tracing ni de mesh shaders. Las columnas de RADV salen del código actual de Mesa:

| Función | Familia | RADV en GFX8 | Cómo lo cubrimos |
|---|---|---|---|
| Argument buffers tier 2, residency sets, heaps, IO command queue | Metal 3 | descriptor indexing, `descriptorBuffer`, `bufferDeviceAddress`: sí | Directo sobre Vulkan |
| **Mesh / object shaders** | Metal 3 | `meshShader` solo GFX10.3+ | **Emulación por compute**: un pase ejecuta object + mesh, escribe vértices e índices y luego hace `DrawIndirect`. Es lo que hace el Bronze de Tahoe (`MeshShaderEmulationData`) |
| **Ray tracing** (acceleration structures, intersección en compute y render) | Metal 3 | `emulate_rt`: RADV construye el BVH y lo recorre por software en GPUs sin RT (ya lo usan juegos en RX 570) | `emulate_rt` + traducir `intersector`/`acceleration_structure` de MSL a ray query de Vulkan |
| Function pointers, visible functions, dynamic libraries | Metal 3 | no hay llamadas indirectas genéricas | En el traductor: las funciones se conocen al enlazar el pipeline → `switch` por ID |
| Atomics de float32 | Metal 3 | `shaderBufferFloat32AtomicAdd` solo GFX11+ | Bucle CAS en el traductor |
| int64, int8, fp16 | Metal 3 | int64 e int8: sí; fp16 apagado por rendimiento en GFX8 | Activar fp16 o promover a fp32 |
| MetalFX espacial/temporal | Metal 3 | — | Son shaders de Apple sobre Metal; ya funcionan con el Bronze 12.5 actual |
| Command allocators, colas y command buffers desacoplados, barriers | Metal 4 | `VkCommandPool`, `vkCmdPipelineBarrier2`, semáforos timeline: sí | Mapeo casi 1:1 |
| Argument tables | Metal 4 | `descriptorBuffer`: sí | Tablas = descriptor buffers |
| `MTL4Compiler`, pipeline datasets, flexible render pipeline state | Metal 4 | pipeline libraries: sí | Compilación en hilos propios + caché |
| Placement sparse buffers/textures | Metal 4 (Apple8) | `sparseResidency*` si el kernel declara `has_sparse` | Lo aporta nuestro kext (VM de GMC 8, páginas de 64 KiB) |
| Tensores + `MTL4MachineLearningCommandEncoder` | Metal 4 | `cooperativeMatrix` solo GFX11+ | Resuelto en §2b: el encoder corre sobre MPSGraph (Apple), no sobre el driver |
| TensorOps en shaders (`matmul2d`, `conv2d` de MetalPerformancePrimitives) | Metal 4 | — | El traductor implementa los intrínsecos `__tensorops_impl_*`; tiling tomado de Tensile gfx803 (§2b) |
| Counter heaps | Metal 4 | timestamps y pipeline statistics: sí | Directo |

## 2b. Machine learning: qué pide Metal 4 al driver y qué se toma de ROCm

### Cómo funciona el ML de Metal 4 en Intel (desensamblado de Metal.framework, Tahoe 26.7.3)
- `-[_MTL4Compiler newMachineLearningPipelineStateWithDescriptor:error:]` lee la función de la librería, crea un `MPSGraphDevice` con nuestro `MTLDevice` y compila la red con **MPSGraph** (`_MTLNewMPSGraphCompilationDescriptor`, `executableWithDeviceSelection:`).
- `-[_MTL4MachineLearningCommandEncoder encodeToCommandQueue:]` ejecuta el ejecutable con `runAsyncWithMTLCommandQueue:inputsArray:resultsArray:executionDescriptor:` y lo sincroniza con eventos (`waitForEvent:value:`, `signalEvent:atExecutionEvent:value:`).
- **El driver no recibe la red.** MPSGraph la convierte en kernels Metal normales (compute) y los manda por nuestra cola. Lo que tenemos que dar es: compute rápido, `MTLTensor` (`newTensorWithDescriptor:`, `mtlTensorFromGpuResourceID:`), eventos compartidos y heaps.
### Rendimiento medido hoy (RX 580, Bronze de Monterey, 2026-12-02; pruebas en [`research/probes/`](../../research/probes/))

Mi primera medición (**1,48 TFLOPS, "24 %"**) **estaba mal hecha**: incluía el tiempo de CPU de `MPSGraph.run` y usaba buffers `Shared`, que en una GPU dedicada viven en la RAM del sistema y se leen por PCIe. Repetido bien (buffers en VRAM, tiempo de pared con varias ejecuciones en cola, resultado comparado con un cálculo en CPU):

| GEMM fp32 (resultado verificado) | N=2048 | N=4096 | N=8192 |
|---|---|---|---|
| `MPSMatrixMultiplication` | 2,95 | 2,87 | **1,98** TFLOPS |
| MPSGraph `matmul` | 2,70 | 2,96 | **2,19** TFLOPS |
| GEMM propio en Metal, tiles 128×128 con LDS (`g8.m`, escrito en 10 min) | 2,97 | 3,39 | **3,51** TFLOPS |

Techos de la tarjeta:
- **FMA escalar** (16 cadenas independientes por hilo): **5,8 TFLOPS** de forma sostenida (`pk4.m`). El pico teórico es 36 CU × 64 × 2 × 1411 MHz = **6,5 TFLOPS**.
- Una prueba con `float4` dio "16 TFLOPS", que es físicamente imposible: el compilador simplificó el bucle. No vale como dato.
- Ancho de banda de copia en VRAM: **185 GB/s** (`bw.m`; teórico 256 GB/s).
- `ioreg` muestra la GPU a 1411 MHz de núcleo durante la carga (el contador de núcleo siempre marca 1411, ver la nota de PowerPlay).

Conclusión: **MPS no está al 24 %, está al 45 % del pico teórico (≈50 % del techo medido) en tamaños medianos, y cae al 30 % en N=8192.** Un GEMM sencillo con LDS ya le gana un 15-75 % según el tamaño.

### Cuánto puede rendir Tensile / un GEMM afinado en Polaris
- No encontré un benchmark publicado de rocBLAS SGEMM en gfx803 con número.
- Dato comparable: en una BC-250 (GPU de PS5, RDNA2, 4,74 TFLOPS de techo medido), rocBLAS llega a 4,59 TFLOPS = 97 % del techo (`akandr/bc250-rocm`). En GCN (Vega 64, Fury), CLBlast y rocBLAS rondan el 50-70 %.
- Estimación honesta para la RX 580 con kernels Tensile gfx803: **3,5-4,5 TFLOPS en fp32 (55-70 % del pico)**. El **70-80 % (4,3-4,9 TFLOPS)** es posible pero no está demostrado en Polaris. Se mide en el paso 4.
- **La mejora real frente a MPS es ~1,2-1,5× en tamaños medianos y ~2× en matrices grandes.** No es el 3× que salía al compararla con los 1,48 TFLOPS equivocados.
- fp16: Polaris no tiene fp16 empaquetado (rate 1:1 con fp32), así que fp16 no duplica la velocidad; solo ahorra memoria y ancho de banda.

### Cómo descubre MPS el plugin del driver (verificado)
- No hay registro ni Info.plist. MPS llama directamente a métodos del `MTLDevice`. Lo comprobé inyectando un método falso en el `BronzeMtlDevice` (`fakeplug.m`):
  - **GEMM:** MPS pregunta `respondsToSelector:` por `newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:resultColumns:interiorColumns:alpha:beta:`. Si existe, lo llama y luego le pide al objeto devuelto `encodeToCommandBuffer:encoder:options:batchSize:resultRows:resultColumns:interiorColumns:alpha:beta:A:aInfo:B:bInfo:C:cInfo:predicationBuffer:predicationOffset:` (opcionalmente con `transA:transB:`). El log de MPS cambia de `Internal Matrix Multiply` a **`Plugin Matrix Multiply`**.
  - **Convoluciones:** mismo esquema con `newCNNConvolutionWithDescriptor:convolutionData:` y la familia `encode…ToCommandBuffer:…pluginOptions:…` (los nombres salen del driver de Navi).
- **Condición:** el `name` del dispositivo debe contener **"AMD"** o **"Intel"**. Con "Radeon RX 580", "Polaris Rust", "NVIDIA…" o "Apple M1", MPS no consulta el plugin. Probado 3 veces con resultados estables. Nuestro driver tiene que llamarse "AMD …".
- Las variables `MPS_ALLOW_ALL_PLUGINS`, `MPS_ENABLE_GEMM_PLUGIN`, `MPS_DISABLE_ALL_PLUGINS` y `MPS_LOG_INFO=1` existen en MPSCore. Con `MPS_LOG_INFO=1` se ve qué camino se usó.
- **Consecuencia:** el plugin MPS **no necesita el driver nuevo completo.** Se puede probar ya sobre el Bronze actual, inyectando el método en el dispositivo desde un dylib. Es un proyecto aparte, más chico y útil desde el primer día.

### Dónde entra el driver en el rendimiento de ML: el plugin MPS
Los drivers AMD de Apple traen un **plugin MPS** que reemplaza los kernels genéricos de MPS por kernels propios de AMD:
- `AMDRadeonX6000MTLDriver` (Navi): clases `GFX10_MPSPlugin`, `MPSExternalMatrixMultiplication`, `MPSExternalCNNConvolution`, `MPSExternalNDArrayConvolution2D`, `MPSExternalNDArrayBinary`… y **Tensile de ROCm embebido** (`TensileMac`, `ContractionProblem`, `GEMM_F32F32`, rutas `ampc/MachineLearning/TensileMac`). AMD ya usó código de ROCm dentro de un driver Metal de macOS.
- El Bronze de Polaris solo tiene `setupMPSFunctionTable:`; no trae plugin MPS ni Tensile. Por eso MPS en Polaris usa los kernels genéricos de Apple.

Entonces nuestro driver puede hacer lo mismo para Polaris: **un plugin MPS con kernels de ROCm para gfx803**. Ahí está la ganancia real de ML.

### Qué se puede tomar de ROCm (todo licencia MIT, verificado en la documentación de AMD)

| Componente ROCm | Qué aporta | Estado para gfx803 | Uso en el driver |
|---|---|---|---|
| **Tensile** (generador de GEMM) | Kernels GEMM en ensamblador GCN + tablas de selección por tamaño | Lógica `r9nano` (gfx803) **sigue en `ROCm/rocm-libraries` hoy**: `rocblas/library/src/blas3/Tensile/Logic/asm_full/r9nano/` (SGEMM y DGEMM, 4 layouts) | Generar los kernels gfx803 una vez, en Linux, y meterlos como binarios en el plugin MPS. Implementar `MPSExternalMatrixMultiplication` y los `matmul` de MPSGraph |
| **MIOpen** (convoluciones, BN, pooling, activaciones) | Solvers directos, GEMM e im2col, Winograd en ensamblador GCN | Los Winograd fp16-dot son para gfx9+; para gfx8 quedan los solvers directos en OpenCL/HIP y los ASM antiguos. El fork **Schaka/rocm-gfx803** (ROCm 10.x, RX 470) tiene parches para gfx803 en Tensile, MIOpen y MIGraphX, y pasa 27/27 en barridos de GEMM/conv fp16 | Kernels de convolución para `MPSExternalCNNConvolution` / `NDArrayConvolution2D` |
| **rocBLAS / hipBLASLt** | API BLAS sobre Tensile | Igual que Tensile | Solo como referencia de cómo se elige la solución |
| **Composable Kernel** | Plantillas de kernels | Sin gfx803 | No sirve |
| **ROCr/HSA, KFD, CLR** | Runtime de cómputo | AMD cortó gfx803 en ROCm 6; ROCm 7+ lo rechaza. Además gfx8 en ROCm **exige atomics PCIe**, y este X79 (PCIe 3.0 de Ivy Bridge-EP) probablemente no los tiene | **No se porta.** Nuestro runtime es el driver Metal; no necesitamos HSA |

Los kernels de Tensile y MIOpen están en ensamblador GCN o en HIP/OpenCL compilados por LLVM para `gfx803`. Nuestro camino de shaders (RADV/ACO) no los genera, pero el driver puede **cargar código objeto gfx803 directamente** (formato HSA code object de LLVM): basta con que el kext/winsys permita enviar un dispatch PM4 con un binario precompilado y sus descriptores. Es más simple que traducirlos.

### Cómo queda el ML en el plan
1. **Base (Metal 4 funcional):** `MTLTensor`, eventos y heaps en el plugin. El encoder de ML y MPSGraph funcionan con kernels genéricos de Apple, como hoy (~2-3 TFLOPS en GEMM).
2. **TensorOps en shaders** (`matmul2d`/`conv2d` de MetalPerformancePrimitives, que se compilan a llamadas `__tensorops_impl_*`): el traductor los implementa con un GEMM por tiles en LDS. Los tamaños de tile salen de la lógica de Tensile `r9nano`.
3. **Plugin MPS para Polaris** (lo que AMD hizo para Navi), probado primero **sobre el Bronze actual** con un dylib que añade `newMatrixMultiplicationWithTransposeLeft:…` al dispositivo:
   - 3a. GEMM en MSL (como `g8.m`, afinado). Ya da 3,5 TFLOPS en N=8192 contra 2,0 de MPS.
   - 3b. Kernels Tensile gfx803 en ensamblador. Con el Bronze actual no se pueden cargar binarios GCN, así que esto llega con nuestro driver, que sí podrá enviar código objeto gfx803.
   - 3c. Convoluciones (`newCNNConvolutionWithDescriptor:convolutionData:`) con los solvers de MIOpen para gfx8.
4. Medir en un Linux live con el fork de Schaka cuánto rinde rocBLAS SGEMM en esta RX 580 (si los atomics PCIe lo permiten). Así se sabe cuánto más da Tensile frente al GEMM en MSL de 3a, antes de invertir en 3b.
5. Medir con una app real antes de prometer nada: qué operaciones de MPS usa y cuánto tiempo del fotograma son GEMM y convolución (`MPS_LOG_INFO=1`).

### Sobre DaVinci Resolve (sin verificar en esta máquina: Resolve no está instalado)
- Resolve usa sus propios kernels Metal para la reducción de ruido temporal y espacial; no pasa por MPS ni por GEMM. Un plugin MPS no lo acelera.
- Las funciones con IA (Magic Mask, Super Scale, Depth Map) usan redes neuronales. En macOS normalmente corren con Core ML, que puede usar MPS. Si su tiempo se va en GEMM y convoluciones, la mejora máxima es la de la tabla de arriba: ~1,2-2×.
- La aceleración de la reducción de ruido depende de la eficiencia general del driver (compilador de shaders, memoria, relojes), no del plugin MPS.
- **No es correcto prometer "de tirones a tiempo real".** Antes de decir algo hay que instalar Resolve y medir: tiempo por fotograma con y sin el plugin, y con `MPS_LOG_INFO=1` ver si usa MPS.

## 3. Arquitectura

```
App / WindowServer / Core Image / MPS / MetalFX
   │ Metal.framework (API Metal 3 + Metal 4)
   ▼
PolarisMTL.bundle (/Library/GPUBundles)            ← Rust (objc2) + capa ObjC fina
   • objetos Metal 3 y MTL4 (queue, allocator, argument tables, compiler…)
   • hook de getSupportedFamilies: 0x2712 + 5002
   • emulación: mesh por compute, function pointers por switch, atomics float por CAS
   │ shaders: AIR (bitcode LLVM) → SPIR-V → NIR → ACO → ISA GCN3 (gfx803)
   ▼
RADV de Mesa (C, reutilizado) + winsys XNU         ← shim sobre IOUserClient
   │ IOUserClient (ABI calcado de amdgpu: GEM, CS, VM, CTX, INFO)
   ▼
kexts en Rust (+ shim C++ de IOKit):
   PolarisGPU   — PCI, AtomBIOS, GMC 8.1, IH, SMU7/PowerPlay, CP GFX8, SDMA3, VM, sparse
   PolarisFB    — IOFramebuffer sobre DCE 11.2 (EDID, modos, vblank, cursor)
   PolarisAccel — IOAccelerator/IOSurface para WindowServer
   ▼
RX 580 (firmware de linux-firmware/amdgpu)
```

- **En Rust:** los kexts (reescritura de amdgpu para Polaris10), el plugin Metal (el grueso del trabajo de Metal 3/4) y el winsys.
- **Reutilizado:** RADV + ACO (C/C++, MIT) y un traductor AIR→SPIR-V (ver §6).
- **Ventaja propia:** todo se compila para Ivy Bridge (`-C target-cpu=ivybridge`, `-march=ivybridge`). El Bronze nativo de Tahoe no corre aquí por sus ~2950 instrucciones AVX2/FMA; el nuestro sí.

Referentes (2026): **NullMoth** (NVIDIA Turing+, Metal 3 con RT y mesh; plugin → AIR→SPIR-V → NVK de Mesa → kexts), **ArcMTL** (Intel Xe-LPG, misma arquitectura con ANV; su shim `anv_xnu_drm_shim.c` es el modelo para nuestro winsys) y **drm/asahi** (driver de GPU en Rust en producción, en Linux).

### Licencias
- amdgpu, PowerPlay, DC y TTM: MIT/X11 (verificado en las cabeceras de `vi.c`, `gfx_v8_0.c`, `smu7_hwmgr.c`). Mesa: MIT.
- El código original de PolarisPro se publica bajo **GPL-3.0-only**. Se permite modificar y redistribuir conforme a [LICENSE.md](../../LICENSE.md); los avisos MIT/X11 de AMD, Mesa o ROCm incluidos en archivos derivados deben conservarse.
metal2vulkan ofrece `GPL-2.0-or-later OR LGPL-3.0-or-later`. La sonda usa una herramienta externa; revisar licencias de dependencias y obligaciones de distribución antes de integrar su runtime.
- NullMoth: PolyForm Noncommercial → **solo para estudiar**, no copiar código.

## 4. El hardware según Linux (lado kernel)

| Bloque | Versión | Archivo amdgpu |
|---|---|---|
| ASIC | `CHIP_POLARIS10` (familia VI); rev `e7` ⇒ `ASICID_IS_P20` (kicker) | `vi.c`, `amdgpu_drv.c:2082`, `amdgpu.h:550` |
| GFX | 8.0 (gfx803), 36 CU, CP con ME/PFP/CE/MEC/MEC2/RLC | `gfx_v8_0.c` |
| Memoria | GMC 8.1 (VRAM, GART, 16 contextos VM) | `gmc_v8_0.c` |
| Interrupciones | OSS 3.0 | `tonga_ih.c` |
| DMA | SDMA 3.0 ×2 | `sdma_v3_0.c` |
| Energía | SMU 7.1.3 | `pm/powerplay/hwmgr/smu7_*`, `smumgr/polaris10_smumgr.c` |
| Pantalla | DCE 11.2 | `display/dc/dce112`, `dce110`, `dce`, `core`, `link`, `bios` |
| Vídeo | UVD 6.3, VCE 3.4 | `uvd_v6_0.c`, `vce_v3_0.c` |

Firmware (`linux-firmware/amdgpu`, redistribuible): `polaris10_k_smc.bin`, `polaris10_{ce,pfp,me,mec,mec2,rlc}.bin`, `polaris10_sdma{,1}.bin`, `polaris10_uvd.bin`, `polaris10_vce.bin`.

Tamaño medido del código de Linux (líneas .c/.h):

| Parte | Archivos | Líneas | Uso |
|---|---|---|---|
| Núcleo amdgpu (device, BO, VM, GART, ring, IH, fence, CS, ucode, AtomBIOS) | 21 | ~32 500 | Recortado a una ASIC |
| IP de VI/Polaris | 7 | ~15 600 | Sí (UVD/VCE al final) |
| PowerPlay smu7 + polaris10 | 11 | ~15 600 | Sí |
| Display DC | 157 | ~94 500 | Solo DCE 11.2, quizá el 25 % |
| Cabeceras de registros | 18 | ~104 800 | **Se generan** |
| TTM + scheduler | 22 | ~10 800 | Se reemplazan por un gestor más simple |

Kernel en Rust para una sola ASIC: **25-40 k líneas**.

## 5. Desarrollo con una sola GPU

Con la RX 580 como única tarjeta, cada panic deja la máquina sin pantalla, y nuestro kext no puede compartir el dispositivo con los de Apple.
1. **Núcleo portable:** el código de hardware va en un crate `no_std` con un trait de plataforma (MMIO, DMA, IRQ, reloj, logs). Primero se prueba en **Linux VFIO en espacio de usuario** (USB live), donde un error cierra un proceso en vez de colgar la máquina y se compara registro a registro con amdgpu. Después pasa al kext.
2. **Segunda Polaris de pruebas** (recomendado): una RX 560/570/580 usada. La RX 580 principal sigue con el driver de Apple y la de pruebas se oculta a los kexts AMD por `DeviceProperties`.

## 6. Traductor de shaders: metal2vulkan

Se eligió [metal2vulkan de steelbrain](https://github.com/steelbrain/metal2vulkan) para AIR/metallib → SPIR‑V. El primer paso es validar la traducción offline, sin conectar todavía el runtime al driver. La revisión actual es Rust y requiere un perfil Vulkan con `bufferDeviceAddress` y `shaderInt64`; un perfil de referencia no acredita esas capacidades en PolarisPro.

**Sonda offline en macOS x86_64:** metal2vulkan `d7c5030` tradujo el kernel `increment` desde AIR y metallib a SPIR-V idéntico con un perfil de referencia Lavapipe. `spirv-val` pasó y [lavapipe comprobó 64/64 incrementos por entrada](../../research/shaders/run-increment.md), también [compilando en modo MSL 4.0](../../research/lifecycle-validation/README.md). No se usaron RADV ni la RX 580. Repetir con `bash scripts/metal2vulkan-smoke.sh /ruta/al/checkout` después de compilar el CLI upstream.

## 7. Fases

Cada fase termina con un criterio medible. La fase 1 (plugin) corre en paralelo con las fases 2-6 (kernel), y las dos mitades se juntan en la fase 7.

### Fase 0 — Herramientas (criterio de carga cumplido)
- **Hecho:** `crates/polaris-pro-core` (`no_std`, sin `alloc`): contratos para MMIO, DMA, reloj, interrupciones y logs; ventana de registros alineada y acotada, probada con adaptador en memoria. El workspace conserva `polaris-mps` como crate separado. Las pruebas del crate pasan en el host; esto por sí solo no prueba acceso a la GPU.
- **Hecho:** Rust nightly con `rust-src` instalado para ensayar `-Z build-std=core` cuando exista un target de kernel comprobado. El compilador x86_64 de Apple advierte que desactivar SSE2 con `-C target-feature=-sse2` rompe el ABI: no tratar ese flag como solución ni enlazar código de kernel hasta resolverlo con un target/ABI validado y desensamblado.
- **Hecho, enlace preliminar:** `kext/lab-probe/build.sh` enlaza un símbolo Rust con una clase `IOService` sin personalidad IOKit y genera un `KEXTBUNDLE x86_64` con `_kmod_info`. `kmutil libraries` localiza iokit/libkern en el BootKC de Tahoe. Esta sonda de enlace no reclama ni prueba la GPU.
- **Hecho, kext de laboratorio:** `PolarisProLabLoad` ejecutó la autoprueba ABI/Rust en el kernel y se descargó sin reclamar la GPU de pantalla ([fase 0](fase-0.md)). La revisión ABI para los caminos futuros y el procedimiento de recuperación siguen abiertos.
- **Siguiente:** verificar la ruta ABI y las instrucciones en código Rust no trivial, además de cerrar la recuperación antes de reclamar la GPU.
- Crates existentes: `polaris-vfio` se desarrolla dentro de `polaris-linux`; `regs-gen` genera módulos de registros. `polaris-kext` y `polaris-mtl` son objetivos futuros, no dar una falsa impresión de avance con crates vacíos.
- **Criterio de carga cumplido:** el kext de laboratorio ejecutó Rust y se descargó sin panic en Tahoe. Esto no valida un driver de GPU ni cierra la revisión de ABI y rollback.

### Fase 1 — Plugin Metal 3/4 con backend falso
- Implementar y probar en macOS el plugin de Metal 3/4 más allá de los experimentos en proceso; los objetos MTL4 con backend falso pasaron las pruebas de [fase 1](fase-1.md), no hay implementación Metal 4 sobre la GPU.
- **Hecho:** pruebas de objetos MTL4 sobre memoria de CPU y descubrimiento de plugin MPS ([fase 1](fase-1.md)); no prueban ejecución de Metal 4 en la RX 580.
- **Criterio de laboratorio cumplido:** la app de prueba ve `supportsFamily(.metal3)` y `(.metal4)` y crea con clases falsas la cola, el allocator, el command buffer, la argument table y el compiler. Queda pendiente sustituir el backend falso por uno real.

### Fase 2 — Registros y VBIOS
- **Hecho:** módulos Rust de registros generados desde `asic_reg/{gca/gfx_8_0,gmc/gmc_8_1,smu/smu_7_1_3,dce/dce_11_2,oss/oss_3_0}` y parser AtomBIOS contrastado con la ROM real ([fase 2](fase-2.md)).
- **Criterio cumplido:** el parser lee las mismas tablas PowerPlay, VRAM y conectores que Linux.

### Fase 3 — Encendido de la GPU (primero en VFIO)
- **Hecho en Linux VFIO:** Reset → AtomBIOS → GMC 8.1 → IH → SMU (`polaris10_k_smc.bin`) → CP GFX8 → SDMA3 ([fase 3](fase-3.md)).
- **Criterio de hardware cumplido:** `WRITE_DATA` + fence por GFX y por SDMA, con interrupción. Falta portar el camino al kext de macOS; el cierre de fase corresponde a la prueba VFIO, no a un driver macOS funcional.

### Fase 4 — PowerPlay
- **Alcance:** DPM de sclk/mclk desde la tabla del VBIOS, ventilador y temperatura.
- **Criterio cumplido en VFIO:** cambiar de estado a voluntad, sin cuelgues tras una carga sostenida de shaders GFX de 10 min con todos los niveles de DPM.
- **Cerrada** en `20261205-001519` (ver [fase 4](fase-4.md)); todavía no se ejecuta este control desde un kext macOS.

### Fase 5 — Memoria, VM por proceso y sparse
- **Alcance:** gestor de buffers, VM por proceso y mapeo sparse de 64 KiB. `IOUserClient` con ABI tipo amdgpu.
- **Cerrada** el 2026-12-07 ([fase 5](fase-5.md)): en la RX 580 pasaron buffers reales, remapeo sparse y aislamiento de direcciones/datos entre VMID1/VMID2 (`20261206-032538`). S verificó 131.072 dwords, cuatro pares de fences, 16 PTE del buffer VMID2 intactas y `fault=0`. T (VMID 1–15), U (KCQ de usuario), V (TLB de VMID2) y W (dos KCQ concurrentes) **pasaron en hardware**; tanda completa en verde en `20261207-051234`. X (fallos de VM y recuperación de páginas no residentes) pasó en `20261207-160502`. El `IOUserClient` (ABI estilo amdgpu, backend software) pasó su prueba en macOS; la conexión con la GPU real continúa en la [fase 6](fase-6.md).
- **Criterio:** un buffer se rellena por SDMA y se lee desde espacio de usuario; se mapean y desmapean páginas sparse en caliente.
- **Previsto para el driver macOS:** soporte nativo de PCIe Resizable BAR. La RX 580 de pruebas anuncia 256 MB a 8 GB para BAR0 (capacidad PCIe 0x200 en el volcado de Linux), pero se mantiene en 256 MB. Todavía no hay código de redimensionamiento ni prueba del puente PCIe de esta máquina; debe haber fallback a la apertura original y recuperación segura.
- **Herramientas previstas:** aplicación SwiftUI de instalación, diagnóstico y recuperación; supresión de ruido básica, reducción adaptativa de ruido para estudio y corrección de contacto visual con GPU local. Son propuestas, no funciones implementadas ni medidas.

### Fase 6 — RADV en macOS

- **Base validada:** RADV compila y carga en Darwin x86_64. El ABI 2 y `fill-app` pasaron en vivo con relleno por CPU, lectura exacta y `VkFence`. El dispositivo de prueba se identifica como CPU y requiere activación explícita.
- **Hito software: transferencias y sincronización.** Varios rellenos y command buffers, reset y reutilización, semáforo binario y fence. La sonda local verifica orden, consumo y rechazo de dependencias insatisfechas. El cierre requiere una corrida de [`fill-app`](../../mesa/README.md#aplicación-vulkan-de-relleno) con el kext cargado: 16 iteraciones con lectura exacta y centinelas intactos.
- **RX 580 real (en curso, [fase 6](fase-6.md)):** cada escritura histórica se ejecutó desde una USB de pruebas con el EFI interno como recuperación. `PolarisProOwn` reclama la tarjeta, SDMA1 pasó 65/65 rellenos verificados de 4 KiB y un `vkCmdFillBuffer` experimental de 4 bytes llegó a VRAM por SDMA1. Es una ruta de laboratorio de un solo uso, con copia intermedia: no es un búfer residente en VRAM ni aceleración.
- **Siguiente:** varios envíos con búferes residentes en VRAM y recuperación confirmada del motor; luego GFX/compute, tiling óptimo y dEQP-VK antes de anunciar capacidades. Loader del sistema, semáforos timeline y render siguen fuera de alcance.

### Fase 7 — Plugin real hasta Metal 3
1. Render, compute, blit, IOSurface y traductor.
2. Argument buffers tier 2, residency sets, heaps, IO command queue.
3. Ray tracing sobre ray query emulado.
4. Mesh/object shaders por compute.
5. Function pointers y dynamic libraries.
6. Atomics float por CAS.
- **Criterio Metal 3:** las sondas de mesh, RT, function pointers, argument buffers, MetalFX e IO queue pasan **con resultados correctos** (no solo con la etiqueta) y `MTLCompilerService` no se cae.

### Fase 8 — Metal 4
- **Alcance:** cola, allocator y command buffer MTL4 sobre command pools y semáforos timeline; barriers explícitos; argument tables sobre descriptor buffers; `MTL4Compiler` asíncrono con pipeline datasets; counter heaps; placement sparse; `MTLTensor` y eventos para el encoder de ML (que corre sobre MPSGraph); TensorOps y MSL 4 en el traductor.
- Plugin MPS para Polaris con GEMM de Tensile gfx803 y convoluciones de MIOpen como código objeto gfx803 (§2b).
- **Criterio Metal 4:** los samples de Metal 4 de Apple (WWDC25 "Discover Metal 4") corren con salida correcta.

### Fase 9 — Pantalla y escritorio
- **Alcance:** `PolarisFB` (DCE 11.2) + `PolarisAccel`; excluir `IONDRVSupport` como hace NullMoth.
- **Criterio:** WindowServer compone por GPU a 1920×1080 a 60 Hz en la LE22H160.

### Fase 10 — Sleep/wake, UVD/VCE → VideoToolbox, multi-monitor.

## 8. Expectativas

- **Metal 3 completo:** alcanzable, con mesh y RT emulados (lentos pero correctos).
- **Metal 4:** la API es mayormente modelo de programación (allocators, tablas, barreras, compilador) y Vulkan ya la expresa. El ML no depende del driver (Apple lo ejecuta con MPSGraph); su velocidad sí, vía un plugin MPS con kernels de ROCm. La familia 5002 depende de un hook, porque Apple no la ofrece a perfiles Mac.
- **Rendimiento:** por debajo del driver de Apple durante mucho tiempo; RT y mesh emulados, mucho más lentos que en hardware nativo.
- **Alcance:** equivale a NullMoth (kernel + plugin + traductor) **más** la reescritura del kernel en Rust. Para una persona son años. Hay entregables útiles intermedios: PowerPlay (fase 4) y Vulkan nativo (fase 6).

## 9. Riesgos

| Riesgo | Mitigación |
|---|---|
| Única GPU: un panic deja sin pantalla | Segunda Polaris, SSH, `keepsyms=1 debug=0x100`, núcleo probado antes en VFIO |
| Metal.framework cambia `getSupportedFamilies` entre versiones | Hook por símbolo, no por offset; repetir `fam4` en cada build de macOS |
| WindowServer debe aceptar la firma del plugin | AMFIPass ya activo (`-amfipassbeta`); NullMoth añade `amfi=0x80` |
| IOKit (C++) cambia entre versiones | Shim C++ mínimo y toda la lógica en Rust detrás de `extern "C"` |
| FP/SIMD prohibidos en el kernel | Target sin SSE; las cuentas de PowerPlay de Linux ya usan punto fijo |
| Apps que asumen Apple Silicon al ver Metal4 | Mantener el perfil Mac (0x2712) sin anunciar familias Apple |

## 10. Decisiones pendientes

1. Segunda Polaris para pruebas: ¿sí o no?
2. Prioridad: ¿Metal 3 completo antes de Metal 4, o API de Metal 4 temprano (fase 1) y funciones Metal 3 emuladas después?
