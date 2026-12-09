# PolarisPro

[English](#english) · [Español](#español)

![Measured PyTorch MPS speedup for two synthetic MLP training workloads and a synthetic Transformer on one RX 580; 3.1x and 11.2x for the MLP cases, no CNN improvement](assets/benchmark-mlp.svg)

*Opt-in MPS plugin on the existing macOS driver, not a replacement-driver result. Synthetic model wall-time medians on one RX 580; [timings, methodology and limitations](docs/en/pytorch.md). / Plugin MPS opcional sobre el driver actual, no sobre un driver de reemplazo. [Mediciones y límites](docs/es/pytorch.md).*

## English

PolarisPro is a GPLv3 project building an open AMD Polaris (`gfx803`) driver stack for macOS. The target is usable Metal 3 first, then Metal 4, on machines whose GPUs remain capable but whose graphics support has aged out of current software. It combines a Rust low-level driver, shader/compiler work and GPU compute tools. **It is not a working replacement macOS GPU driver yet.**

### Current status

| Component | Evidence | Status |
|---|---|---|
| Rust kernel foundation | A laboratory kext ran a Rust ABI/self-test and unloaded without claiming the display GPU ([phase 0](docs/en/phase-0.md)). | Demonstrated in macOS; not the new driver |
| Hardware initialization | The RX 580 POSTed under Linux VFIO; Rust loaded MC/GFX/SDMA firmware and ran GFX, SDMA0/1 and KIQ commands with fences, MSI interrupts, doorbells, clear state and VMID0 GART ([phase 3](docs/en/phase-3.md)). | Demonstrated on one RX 580 |
| Power and compute | DPM switched sclk/mclk levels during a 600-second gfx803 shader workload on all 36 CUs: 29,183 batches, 87,549 host-checked results with none wrong, maximum 59 °C. Separately, a one-hour SDMA workload passed ([phase 4](docs/en/phase-4.md)). | Demonstrated on one RX 580, in Linux VFIO |
| Per-process GPU memory | VMID1 host-page writes, bidirectional 64 KiB userspace/VRAM copies, sparse remapping and VMID1/VMID2 address/data isolation passed on one RX 580 (`20261206-032538`; [phase 5](docs/en/phase-5.md)). The VMID 1–15 sweep, VMID2 TLB preservation, a userspace KCQ and two concurrent KCQs (VMID8 + VMID9) also passed (`20261207-051234`), and VM-fault recovery for non-resident pages (`20261207-160502`). | **Closed: per-process VM, concurrent user queues and fault recovery verified on hardware; IOUserClient (software backend) works on macOS** |
| Vulkan and the real GPU on macOS | RADV runs on macOS over a software backend. On the RX 580, a PolarisPro kext claimed the card from Apple's drivers; SDMA1 passed 65/65 verified 4 KiB fills and one experimental 4-byte `vkCmdFillBuffer` ([phase 6](docs/en/phase-6.md)). | **In progress:** current build only supports passive diagnostics; VT-d mapper assignment verified, DMA isolation and recovery unverified |
| Compute on the existing macOS driver | The opt-in [polaris-mps](docs/en/polaris-mps.md) GEMM work and an experimental 3×3 Winograd path run on the existing driver. A synthetic x86_64 PyTorch MPS MLP showed 3.1–11.2× speedups in the documented setup; CNN did not improve ([measurements](docs/en/pytorch.md)). | Experimental, not a replacement driver |

Test machine: Sapphire Nitro+ RX 580 8 GB (`1002:67df`, revision `e7`), Xeon E5-2650 v2/X79, macOS Tahoe 26.7.3 via OpenCore using legacy Polaris drivers. Hardware tests temporarily assign the only GPU to VFIO in a CachyOS live environment. This evidence is **one machine**, not a compatibility claim for every Mac or GPU.

### What comes next

- Phase 6: tie SDMA1 writeback to the PCI driver lifecycle before enabling writes; then validate recovery, VRAM-resident Vulkan transfers, and compute.
- Phases 7–8: [metal2vulkan translated and ran one compute shader on lavapipe](docs/en/plan.md#6-shader-translator-metal2vulkan), including MSL 4.0 mode. This does not validate Metal 4 or execution on Polaris.
- Build the macOS kernel, display and Metal paths. The Metal 4 API probes in this repository use a **fake CPU-backed backend**; they do not mean Metal 4 runs on Polaris today.
- Add native PCIe Resizable BAR (ReBAR) handling instead of depending on macOS to resize the aperture. This particular RX 580 reports BAR0 at 256 MB and advertises 256 MB through 8 GB in the [Linux PCI capability dump](docs/en/roadmap.md). The firmware/host bridge, address space and driver must all allow a safe resize; it has **not** been implemented or validated in PolarisPro. There is no demonstrated speedup.
- Build a SwiftUI desktop companion for setup, diagnostics and safe driver recovery. Explore local GPU-assisted video tools: basic noise reduction, adaptive noise reduction for studio workflows, eye-contact correction and related effects. These are **plans**, not shipped features or measured quality claims.

The broader goal is to remove graphics and compute barriers on older Macs so more of them can run current creative tools, AI development tools and coding agents. **This is a goal, not demonstrated compatibility across machines:** PolarisPro has no verified user or download count, and each application still has its own OS, CPU and service requirements.

Technical details: [English documentation](docs/en/README.md), [architecture and milestones](docs/en/plan.md), [execution roadmap](docs/en/roadmap.md), [GPU probes](research/probes/). For the experimental code, see [`crates/`](crates/), [`kext/`](kext/), [`plugin/`](plugin/) and [`tools/polaris-linux.sh`](tools/polaris-linux.sh). Real-GPU tests on macOS boot from a separate OpenCore USB and keep the internal EFI as recovery; see [phase 6](docs/en/phase-6.md).

### License and credits

Original PolarisPro code is **[GNU GPL version 3 only](LICENSE.md)** (`GPL-3.0-only`): use, study, modification and redistribution are allowed under its terms. Third-party AMD material retains its MIT/X11 notices; Apple SDKs, firmware and external dependencies retain their own terms. See [NOTICE.md](NOTICE.md). This is independent community work, not affiliated with AMD or Apple.

## Español

PolarisPro es un proyecto GPLv3 para construir un stack de drivers abierto de AMD Polaris (`gfx803`) en macOS. Primero busca un Metal 3 utilizable y, después, Metal 4 en equipos cuya GPU todavía puede trabajar pero cuyo soporte gráfico no alcanza a las aplicaciones modernas. Incluye un driver de bajo nivel en Rust, trabajo de shaders y herramientas de cómputo. **Todavía no reemplaza al driver de macOS.**

### Estado actual

| Componente | Evidencia | Estado |
|---|---|---|
| Base Rust en kernel | Un kext de laboratorio ejecutó una autoprueba ABI/Rust y se descargó sin reclamar la GPU de pantalla ([fase 0](docs/es/fase-0.md)). | Demostrado en macOS; no es el driver nuevo |
| Inicialización de hardware | POST de la RX 580 por Linux VFIO, firmware MC/GFX/SDMA y comandos GFX, SDMA0/1 y KIQ con fences, MSI, doorbells, clear state y GART de VMID0 ([fase 3](docs/es/fase-3.md)). | Demostrado en una RX 580 |
| Energía y cómputo | DPM recorrió los niveles de sclk/mclk durante 600 segundos de shaders gfx803 en los 36 CU: 29.183 lotes, 87.549 resultados cotejados por el host sin errores, máximo 59 °C. Por separado pasó una hora de carga SDMA ([fase 4](docs/es/fase-4.md)). | Demostrado en una RX 580 por Linux VFIO |
| Memoria GPU por proceso | En una RX 580 pasaron buffers reales, remapeo sparse y aislamiento de direcciones/datos VMID1/VMID2 (`20261206-032538`; [fase 5](docs/es/fase-5.md)). También pasaron el barrido VMID 1–15, la preservación de TLB de VMID2, una KCQ de usuario y dos KCQ concurrentes (VMID8 + VMID9) (`20261207-051234`), y la recuperación de fallos de páginas no residentes (`20261207-160502`). | **Cerrada: VM por proceso, colas de usuario concurrentes y recuperación de fallos validadas en hardware; IOUserClient (backend software) funciona en macOS** |
| Vulkan y GPU real en macOS | RADV corre en macOS sobre un backend software. En la RX 580, un kext de PolarisPro reclamó la tarjeta frente a los drivers de Apple; SDMA1 pasó 65/65 rellenos verificados de 4 KiB y un `vkCmdFillBuffer` experimental de 4 bytes ([fase 6](docs/es/fase-6.md)). | **En curso:** compilación actual limitada a diagnóstico pasivo; remapeador VT-d verificado, aislamiento y recuperación DMA pendientes |
| Cómputo con el driver actual de macOS | [polaris-mps](docs/es/polaris-mps.md) ofrece GEMM opt-in y Winograd 3×3 experimental. Un MLP sintético en PyTorch MPS x86_64 midió mejoras de 3,1–11,2× en el entorno documentado; la CNN no mejoró ([mediciones](docs/es/pytorch.md)). | Experimental; no reemplaza al driver |

Equipo de pruebas: Sapphire Nitro+ RX 580 8 GB (`1002:67df`, rev `e7`), Xeon E5-2650 v2/X79, macOS Tahoe 26.7.3 por OpenCore con drivers Polaris antiguos. Las pruebas de hardware ceden temporalmente la única GPU a VFIO en CachyOS live. La evidencia corresponde a **un equipo**: no demuestra compatibilidad con todos los Mac ni con todas las tarjetas.

### Lo que sigue

- Fase 6: vincular el *writeback* de SDMA1 al ciclo de vida del controlador PCI antes de habilitar escrituras; después, validar recuperación, transferencias Vulkan en VRAM y cómputo.
- Fases 7–8: [metal2vulkan tradujo y ejecutó un shader de cómputo en lavapipe](docs/es/plan.md#6-traductor-de-shaders-metal2vulkan), también en modo MSL 4.0. No valida Metal 4 ni la ejecución en Polaris.
- Construir el driver de kernel, pantalla y Metal para macOS. Las sondas de API Metal 4 del repositorio usan un **backend falso en CPU**; no prueban Metal 4 en Polaris.
- Agregar manejo nativo de PCIe Resizable BAR (ReBAR) sin depender de que macOS redimensione la apertura. Esta RX 580 muestra BAR0 de 256 MB y anuncia tamaños entre 256 MB y 8 GB en el [volcado PCI de Linux](docs/es/hoja-de-ruta.md). También deben permitirlo el firmware, el puente PCIe, el espacio de direcciones y el driver. PolarisPro **aún no lo implementa ni valida**; no hay mejoras de rendimiento medidas.
- Crear una aplicación complementaria SwiftUI para instalación, diagnóstico y recuperación segura del driver. Explorar herramientas locales de vídeo asistidas por GPU: supresión de ruido básica, reducción adaptativa para estudio, corrección de contacto visual y otros efectos. Son **planes**, no funciones publicadas ni resultados de calidad medidos.

El objetivo es quitar barreras gráficas y de cómputo en Mac antiguos para que más equipos puedan usar herramientas creativas, de desarrollo con IA y agentes de programación actuales. **Es una meta, no compatibilidad demostrada en otros equipos:** PolarisPro no tiene cifras verificadas de usuarios o descargas; cada aplicación conserva además sus propios requisitos de sistema operativo, CPU y servicios.

Detalles: [arquitectura y fases](docs/es/plan.md), [hoja de ruta](docs/es/hoja-de-ruta.md), [sondas GPU](research/probes/). Código experimental en [`crates/`](crates/), [`kext/`](kext/), [`plugin/`](plugin/) y el [script de Linux](tools/polaris-linux.sh). Las pruebas con la GPU real en macOS arrancan desde una USB OpenCore aparte y conservan el EFI interno como recuperación; ver [fase 6](docs/es/fase-6.md).

### Licencia y créditos

El código original de PolarisPro se publica bajo **[GNU GPL versión 3 únicamente](LICENSE.md)** (`GPL-3.0-only`): se permite usar, estudiar, modificar y redistribuir con sus condiciones. El material de AMD conserva sus avisos MIT/X11; SDK de Apple, firmware y dependencias externas mantienen sus propios términos. Ver [NOTICE.md](NOTICE.md). Es un proyecto comunitario independiente, no afiliado a AMD ni Apple.
