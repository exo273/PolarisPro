# PolarisPro

**ES** · [EN](#english)

Driver abierto para AMD Polaris (RX 470/480/570/580/590, `gfx803`) en macOS. El objetivo es Metal 3 como mínimo y Metal 4 como meta. El kernel se escribe en Rust a partir de `amdgpu` de Linux, el compilador de shaders reutiliza Mesa (RADV/ACO) y los kernels de machine learning salen de ROCm (Tensile, MIOpen).

> **Estado:** [polaris-mps](docs/es/polaris-mps.md) acelera GEMM fp32 y ofrece Winograd 3×3 experimental sobre el driver Metal actual. En [PyTorch MPS x86_64](docs/es/pytorch.md), un MLP sintético acelera entre 3,1× y 11,2×; una CNN no mejora. En Linux, Rust ya ejecutó el POST de la RX 580 por VFIO, cargó sus microcódigos por el SMU y ejecutó comandos en GFX, SDMA0, SDMA1 y la KIQ de cómputo, con fences, interrupción MSI, doorbells, clear state y GART de VMID 0. La fase 3 quedó cerrada en la corrida `20261204-022420`. Ver [hoja de ruta](docs/es/hoja-de-ruta.md).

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

1. **Plugin MPS para Polaris** sobre el driver actual: GEMM (✅ [polaris-mps](docs/es/polaris-mps.md), [PyTorch MPS](docs/es/pytorch.md)) y convoluciones Winograd 3×3 (experimentales, opt-in).
2. **Base portable en Rust** ([fase 0](docs/es/fase-0.md), probada en un kext de laboratorio sin reclamar la GPU). La [fase 2](docs/es/fase-2.md) lee VBIOS y registros; la [fase 3](docs/es/fase-3.md) cerró en la RX 580: VFIO, POST, firmware, comandos GFX/SDMA/KIQ con fence e interrupción, doorbells, clear state y GART de VMID 0. La [fase 4](docs/es/fase-4.md) (PowerPlay) también cerró: el DPM cambia de nivel a voluntad durante 10 min de shaders gfx803 en los 36 CU, con resultados verificados. Sigue la memoria por proceso (fase 5) y luego el driver de macOS (PCI, memoria por proceso, pantalla DCE 11.2).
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

> **Status:** [polaris-mps](docs/es/polaris-mps.md) accelerates fp32 GEMM and offers experimental 3×3 Winograd on the current Metal driver. In [x86_64 PyTorch MPS](docs/es/pytorch.md), a synthetic training MLP runs 3.1–11.2× faster; a CNN does not improve. On Linux, Rust has POSTed the RX 580 via VFIO, loaded its firmware through the SMU and run commands on GFX, SDMA0/1 and the compute KIQ with fences, MSI interrupts, doorbells, clear state and a VMID 0 GART. Phase 3 is complete. See the [roadmap](docs/es/hoja-de-ruta.md).

**Test machine:** Sapphire Nitro+ RX 580 8 GB (`1002:67df` rev `e7`), Xeon E5-2650 v2 (no AVX2) on X79, macOS Tahoe 26.7.3 via OpenCore with OCLP's Monterey Polaris drivers.

**What I verified**
- The Metal family comes from a single driver value, `featureProfile`: Polaris reports `0x2711` (Metal 2), `0x2712` yields Metal 3, and only Apple-type profiles yield Metal 4. Metal.framework x86_64 ships the full Metal 4 API, but the driver must create its objects.
- The Metal 4 ML encoder runs on MPSGraph; the driver only provides compute, `MTLTensor`, events and heaps.
- MPS uses driver kernels when the `MTLDevice` responds to `newMatrixMultiplicationWithTransposeLeft:…` (or `newCNNConvolutionWithDescriptor:convolutionData:`) and its name contains "AMD" or "Intel". Apple's Navi driver does this with ROCm Tensile embedded; the Polaris driver has no plugin.
- fp32 GEMM on the RX 580 today: MPS 2.0–3.0 TFLOPS; a simple LDS-tiled Metal GEMM reaches 3.5 TFLOPS at N=8192. Measured FMA ceiling 5.8 TFLOPS (6.5 theoretical).

**Route:** (1) MPS plugin for Polaris on the current driver ([GEMM and PyTorch MPS](docs/es/pytorch.md) working, 3×3 Winograd experimental/opt-in); (2) [portable Rust base](docs/es/fase-0.md) tested in a lab kext without claiming the GPU, followed by [Linux VFIO tests](docs/es/fase-3.md): POST, firmware loading, GFX/SDMA/KIQ commands with fences, MSI, doorbells, clear state and VMID 0 GART work on the RX 580 (phase 3 complete); [phase 4](docs/es/fase-4.md) (PowerPlay) is complete too: DPM switches levels on demand during 10 min of verified gfx803 shaders on all 36 CUs; (3) macOS kernel driver (PCI, memory, PowerPlay, DCE 11.2), then RADV + ACO; (4) Metal plugin, targeting Metal 3 before Metal 4.

The detailed plan is currently in Spanish: [docs/es/plan.md](docs/es/plan.md). Probes are in [`research/probes/`](research/probes/).

**License:** [PolyForm Strict 1.0.0](LICENSE.md) — you may read, build and use it for noncommercial purposes, but **redistribution, modification and derivative works are not permitted** without written permission. See [NOTICE.md](NOTICE.md). Third-party parts keep their own licenses (credits above).
