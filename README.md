# PolarisPro

**ES** · [EN](#english)

Driver abierto para AMD Polaris (RX 470/480/570/580/590, `gfx803`) en macOS. El objetivo es Metal 3 como mínimo y Metal 4 como meta. El kernel se escribe en Rust a partir de `amdgpu` de Linux, el compilador de shaders reutiliza Mesa (RADV/ACO) y los kernels de machine learning salen de ROCm (Tensile, MIOpen).

> **Estado:** primer componente funcionando: **[polaris-mps](docs/es/polaris-mps.md)**, un plugin MPS que acelera la multiplicación de matrices fp32 con el driver Metal actual. Es hasta 1,75× más rápido en NN, 7-9× en TN/TT grandes y 4-35× en NT, y verificado contra una referencia en CPU. El driver completo sigue en planificación.

## Máquina de pruebas

| | |
|---|---|
| GPU | Sapphire Nitro+ RX 580 8 GB (`1002:67df` rev `e7`, Polaris10 "kicker") |
| CPU | Xeon E5-2650 v2 (Ivy Bridge-EP, sin AVX2) en placa X79 |
| macOS | Tahoe 26.7.3 (25G342) vía OpenCore, con los drivers Polaris de Monterey (OCLP) |

## Lo que ya comprobé

- **Metal 3/4 lo decide un solo número** que entrega el driver (`featureProfile`). Polaris reporta `0x2711` (Metal 2); `0x2712` da Metal 3. Ningún perfil de tipo Mac da Metal 4, solo los perfiles Apple. Metal.framework x86_64 trae toda la API de Metal 4, pero sus objetos los tiene que crear el driver.
- **El encoder de ML de Metal 4 corre sobre MPSGraph**, no sobre el driver: el driver solo aporta cómputo, `MTLTensor`, eventos y heaps.
- **Plugin MPS:** MPS usa kernels del driver si el `MTLDevice` responde a `newMatrixMultiplicationWithTransposeLeft:…` (o `newCNNConvolutionWithDescriptor:convolutionData:`) y su nombre contiene "AMD" o "Intel". El driver de Apple para Navi lo hace con Tensile de ROCm embebido. El de Polaris no trae plugin.
- **GEMM fp32 en la RX 580 hoy:** MPS 2,0-3,0 TFLOPS; un GEMM sencillo con LDS en Metal llega a 3,5 TFLOPS en N=8192. El techo de FMA medido es 5,8 TFLOPS (6,5 teóricos).

Detalle y fuentes: [plan técnico](docs/es/plan.md).

## Ruta

1. **Plugin MPS para Polaris** sobre el driver actual: GEMM (✅ [polaris-mps](docs/es/polaris-mps.md)) y convoluciones (pendiente).
2. Kernel en Rust (PCI, memoria, anillos, PowerPlay, pantalla DCE 11.2), probado primero desde Linux con VFIO.
3. RADV + ACO en macOS (Vulkan nativo).
4. Plugin Metal: Metal 3 (mesh y ray tracing emulados), luego Metal 4.

## Sondas

[`research/probes/`](research/probes/) contiene los programas usados para las mediciones. Se compilan con `clang -O2 -fobjc-arc -framework Metal -framework MetalPerformanceShaders -framework Foundation <archivo>.m` o `swiftc -O <archivo>.swift`.

| Archivo | Qué mide |
|---|---|
| `fam4.m` | Familias Metal que reporta el dispositivo (con lldb se puede forzar `featureProfile`) |
| `m4b.m` | Quién implementa los constructores de Metal 4 |
| `fakeplug.m` | Si MPS llama a un plugin GEMM inyectado en el dispositivo |
| `benchv.m`, `g8.m` | GEMM fp32: MPS frente a GEMM propio con LDS, con resultado verificado |
| `mpsg4.swift` | GEMM con MPSGraph |
| `pk4.m`, `bw.m` | Techo de FMA y ancho de banda de VRAM |

## Licencia y créditos

**[PolyForm Strict 1.0.0](LICENSE.md)**: se puede leer, compilar y usar sin fines comerciales, pero **no se permite redistribuir, modificar ni crear obras derivadas** sin permiso escrito. Detalle en [NOTICE.md](NOTICE.md).

Basado en documentación y código abierto de terceros, que conserva su propia licencia:
- Linux `drivers/gpu/drm/amd` (amdgpu, PowerPlay, DC): licencia MIT/X11 de AMD.
- [Mesa](https://gitlab.freedesktop.org/mesa/mesa) (RADV, ACO): MIT.
- [ROCm](https://github.com/ROCm/rocm-libraries) (Tensile, MIOpen): MIT. Referencia para gfx803: [Schaka/rocm-gfx803](https://github.com/Schaka/rocm-gfx803).
- Referencias de arquitectura (no se copia código): [NullMoth](https://github.com/nullmoth/nvidia-macos-driver) (PolyForm Noncommercial), [ArcMTL](https://github.com/longurara/ArcMTL).

---

## English

Open driver for AMD Polaris (RX 470/480/570/580/590, `gfx803`) on macOS, aiming for Metal 3 at minimum and Metal 4 as the goal. The kernel side is written in Rust from Linux `amdgpu`, shader compilation reuses Mesa (RADV/ACO), and machine-learning kernels come from ROCm (Tensile, MIOpen).

> **Status:** first working component: **[polaris-mps](docs/es/polaris-mps.md)**, an MPS plugin that speeds up fp32 matrix multiplication on the current Metal driver. It is up to 1.75× faster for NN, 7–9× for large TN/TT and 4–35× for NT, and verified against a CPU reference. The full driver is still in planning.

**Test machine:** Sapphire Nitro+ RX 580 8 GB (`1002:67df` rev `e7`), Xeon E5-2650 v2 (no AVX2) on X79, macOS Tahoe 26.7.3 via OpenCore with OCLP's Monterey Polaris drivers.

**What I verified**
- The Metal family comes from a single driver value, `featureProfile`: Polaris reports `0x2711` (Metal 2), `0x2712` yields Metal 3, and only Apple-type profiles yield Metal 4. Metal.framework x86_64 ships the full Metal 4 API, but the driver must create its objects.
- The Metal 4 ML encoder runs on MPSGraph; the driver only provides compute, `MTLTensor`, events and heaps.
- MPS uses driver kernels when the `MTLDevice` responds to `newMatrixMultiplicationWithTransposeLeft:…` (or `newCNNConvolutionWithDescriptor:convolutionData:`) and its name contains "AMD" or "Intel". Apple's Navi driver does this with ROCm Tensile embedded; the Polaris driver has no plugin.
- fp32 GEMM on the RX 580 today: MPS 2.0–3.0 TFLOPS; a simple LDS-tiled Metal GEMM reaches 3.5 TFLOPS at N=8192. Measured FMA ceiling 5.8 TFLOPS (6.5 theoretical).

**Route:** (1) MPS plugin for Polaris on top of the current driver (GEMM done, convolutions pending); (2) Rust kernel driver (PCI, memory, rings, PowerPlay, DCE 11.2 display), first exercised from Linux via VFIO; (3) RADV + ACO on macOS; (4) Metal plugin — Metal 3 with emulated mesh/ray tracing, then Metal 4.

The detailed plan is currently in Spanish: [docs/es/plan.md](docs/es/plan.md). Probes are in [`research/probes/`](research/probes/).

**License:** [PolyForm Strict 1.0.0](LICENSE.md) — you may read, build and use it for noncommercial purposes, but **redistribution, modification and derivative works are not permitted** without written permission. See [NOTICE.md](NOTICE.md). Third-party parts keep their own licenses (credits above).
