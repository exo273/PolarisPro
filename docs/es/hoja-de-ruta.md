# PolarisPro — hoja de ruta de ejecución

[Plan técnico](plan.md) · [Fase 0](fase-0.md) · [Inicio](../../README.md)

Este documento registra el orden de ejecución y lo comprobado en la RX 580. El plan técnico
dice *qué* y *por qué*; aquí queda el estado de cada paso.

Máquina de trabajo: X79 / Xeon E5-2650 v2 (sin AVX2) · RX 580 8 GB única · macOS Tahoe
25G342 · SIP con **Kext Signing: disabled** (permite cargar kexts sin firma de Apple) ·
toolchain: `cargo 1.100.1`, `rustc nightly 1.102`, Xcode 26.5, KDK 26.7.3, `gh` por MacPorts.

## Regla de seguridad (una sola GPU)

En macOS, la única RX 580 maneja la pantalla. El kext de laboratorio es solo C con
Rust enlazado, sin personalidad que reclame la GPU. Los accesos que sí la reclaman se
prueban antes en CachyOS live con VFIO, VT-d activo y `vfio-pci disable_idle_d3=1`.
La pantalla se apaga durante la prueba. `tools/polaris-linux.sh` sigue como servicio
y guarda el resultado en Ventoy antes de reiniciar. El POST y el firmware MC ya se
validaron en hardware, pero eso no autoriza a reclamar la GPU desde el kext de macOS.
Un fallo de PCIe puede colgar el equipo completo: VFIO no garantiza que solo muera
el proceso.

## Estado actual (resumen)

- **Fase 0: criterio de carga cumplido.** El kext `PolarisProLabLoad` ejecutó la
  autoprueba Rust en el kernel (`abi=0x42661948 selftest=0`) y se descargó sin reclamar
  la GPU. La estrategia de ABI para todos los caminos futuros sigue requiriendo revisión.
- **Fase 1:** plugin MPS opt-in sobre el driver existente, con GEMM y Winograd 3×3
  experimental; los objetos MTL4 se probaron con backend falso, no con la GPU.
- **Fase 2:** registros generados y VBIOS/VRAM/conectores cotejados con amdgpu.
- **Fase 3:** 3.1-3.3 (MMIO, indirectos y VFIO), 3.4 (POST por Rust) y la carga MC de
  3.5 están probados en la RX 580. La corrida `20261203-181949` terminó con MC entrenado,
  los ocho registros cotejados y la prueba acotada de VRAM correcta. En la corrida
  `20261203-231226` se cumplió 3.6 en su forma mínima: microcódigos por el SMU, comandos
  en GFX, SDMA0 y SDMA1, fences y entradas TRAP/EOP en el IH entregadas como MSI.
  **Cerrada** en la corrida `20261204-022420`, con las 11 etapas A-K OK: además de lo
  anterior, doorbells por BAR2, clear state GFX8, la KIQ de cómputo (MEC1) y GART de
  VMID 0 con una página del host. Quedan para la fase 5: KCQ por `MAP_QUEUES`, VMID
  1-15 y GART completa.
- **Fase 4:** rangos y niveles de PowerPlay, PCIe/ULV/ACPI, tiempos de memoria,
  ventilador y voltajes EVV cotejados con el volcado del SMC. En la RX 580: DPM de sclk y
  mclk a voluntad, ventilador manual y automático, 1 h de carga SDMA con DPM
  (`20261204-200512`) y el primer shader gfx803 ejecutado por el anillo GFX, con el
  golden de GFX aplicado (`20261204-233315`). **Cerrada** en `20261205-001519`: 10 min
  de shaders en los 36 CU con resultados verificados, el DPM recorriendo todos los
  niveles, máx 59 °C y sin cuelgues. Pendientes que no bloquean: DIDT y AVFS.
- **Fase 5:** en la RX 580 pasaron escrituras VMID1 a host, copias bidireccionales
  de 64 KiB, remapeo sparse y aislamiento de direcciones/datos entre VMID1/VMID2
  (`20261206-032538`; [detalle](fase-5.md)). S verificó 131.072 dwords, cuatro pares
  de fences, 16 PTE del buffer VMID2 intactas y `fault=0`. **Cerrada** el 2026-12-07:
  T (VMID 1-15), U (KCQ), V (TLB de VMID2) y W (dos KCQ concurrentes) pasaron en hardware
  (tanda completa en `20261207-051234`), y X (fallos de VM y recuperación) en `20261207-160502`;
  el `IOUserClient` (backend software) pasó 18/18 en macOS.
- **Fase 6: en curso** ([detalle](fase-6.md)). RADV corre sobre el backend software. En la RX 580 desde macOS: `PolarisProOwn` reclamó la tarjeta, SDMA1 pasó 65/65 rellenos verificados de 4 KiB y un `vkCmdFillBuffer` de 4 bytes recorrió Vulkan → `polaris-drm` → SDMA1 → VRAM y la aplicación lo leyó.
- **Fases 7–8:** traducción y cómputo de referencia con metal2vulkan y lavapipe, incluido modo MSL 4.0. No valida RADV, la GPU ni Metal 4. **Fases 9–10:** sin validación nueva (ver [plan técnico](plan.md)).
- **Ecosistema previsto:** aplicación SwiftUI para instalación, diagnóstico y
  recuperación; más adelante, herramientas locales de vídeo asistidas por GPU:
  supresión de ruido básica, reducción adaptativa para estudio y corrección de
  contacto visual. Todavía no son funciones publicadas ni medidas.
- **PCIe ReBAR:** el volcado `lspci.txt` de la corrida `20261205-001519`
  (`collect/0000-02-00.0_67df_1da2-e366/`) contiene:
  ```text
  Capabilities: [200 v1] Physical Resizable BAR
      BAR 0: current size: 256MB, supported: 256MB 512MB 1GB 2GB 4GB 8GB
  ```
  El manejo nativo en macOS está planificado, pero no se ha redimensionado ni
  medido en este proyecto; hay que validar puente, firmware y recursos PCIe antes
  de modificar BAR0.

## Orden de ejecución

### Bloque A: base Rust en kernel (criterio de carga cumplido)

| # | Paso | Criterio medible | Riesgo HW |
|---|------|------------------|-----------|
| A1 | Kext de laboratorio que ejecuta Rust sin reclamar la GPU. | **Hecho:** `PolarisProLabLoad` (solo C, sin personalidad) registró `abi=0x42661948 selftest=0` en el kernel y se descargó. | Ninguno |
| A2 | Autoprueba MMIO contra un mock en memoria e inspección del binario. | **Hecho para el kext de laboratorio:** sin instrucciones SIMD en el binario inspeccionado; otros caminos de Rust aún no validados para ABI kernel. | Ninguno |
| A3 | Firma, respaldo y rollback. | **Parcial:** firma ad hoc y carga/descarga probadas; falta cerrar el procedimiento de rollback antes de reclamar la GPU. | Ninguno |

El criterio de carga de la fase 0 está cumplido; A3 y la revisión de ABI siguen abiertos.

### Bloque B — Fase 2 antes que la 1 (registros y VBIOS, sin tocar la GPU)

Se adelanta la Fase 2 porque es **100 % offline** (leer la ROM ya volcada y comparar con
Linux) y da cimiento a todo lo demás.

| # | Paso | Criterio |
|---|------|----------|
| B1 | `regs-gen`: generador Rust que lee `asic_reg/{gfx_8_0,gmc_8_1,smu_7_1_3,dce_11_2,oss_3_0}` del checkout de Linux y emite módulos de registros. | **Hecho.** Cuentas `mm`/`ix` iguales a los headers. |
| B2 | Parser AtomBIOS en Rust sobre un volcado de la ROM real. | **Hecho.** 9/9 chequeos contra amdgpu en Linux; memoria montada: Hynix. |

### Bloque C — Fase 1 (plugin Metal con backend falso, en paralelo, sin tocar la GPU)

Trabajo de espacio de usuario sobre el Bronze actual; no requiere el kernel nuevo.

| # | Paso | Criterio |
|---|------|----------|
| C1 | Shim en un proceso de prueba: `featureProfile 0x2712` + familia 5002. El plugin en `/Library/GPUBundles` va con C2. | **Hecho** ([fase-1.md](fase-1.md)): app de prueba ve Metal3 y Metal4. Solo etiqueta. |
| C2 | Objetos MTL4 (cola, allocator, command buffer, argument table, compiler) sobre memoria de CPU. | **Hecho** ([fase-1.md](fase-1.md)): 15/15, backend falso. |
| C3 | Volcar con lldb cómo MPSCore descubre el plugin MPS (ver plan §2b). | **Hecho** ([fase-1.md](fase-1.md)): 3 puntos de plugin; los 3 cubiertos (MPSCNN opt-in, más lento). |

### Bloque D: GFX y SDMA por VFIO (fase 3 cerrada)

**Primer paso offline:** `polaris_linux::gfx_sdma_firmware::prepare` selecciona y valida
las ocho imágenes GFX/SDMA de Polaris10, con fallback `_2` cuando corresponde.
`polaris_linux::dma_layout::DmaLayout` reserva rangos IOVA alineados y `polaris-dma`
los mapea por la IOMMU (paso 5b del live; probado en la RX 580 sin que la GPU acceda). Las pruebas offline
usan los archivos reales de `target/firmware/` y casos de límites. No se habilita
ningún motor ni se envía ningún paquete. En la RX 580 ya se cargaron los microcódigos GFX/SDMA por el SMU desde VRAM y
SDMA0 y GFX ejecutaron un paquete desde su anillo ([detalle](gfx-sdma-vfio.md)).
Después SDMA1 escribió desde su anillo, las fences de los tres motores llegaron a
VRAM y el IH, con su anillo en memoria del host, recibió `SDMA_TRAP` y `CP_EOP` y
las entregó como MSI a VFIO (corrida `20261203-231226`). Con eso se cumple el
criterio 3.6 en forma mínima.

En la corrida `20261204-022420` pasaron también doorbells, clear state, la KIQ y
la GART de VMID 0 (etapas H-K), y con eso se cierra la fase 3. Para el driver
quedan las colas de cómputo de usuario (KCQ), VMID 1-15 y la GART completa, que son
de la fase 5. El detalle está en [GFX/SDMA por VFIO](gfx-sdma-vfio.md) y la
[fase 3](fase-3.md). Cada prueba de hardware corre desde el live mediante VFIO,
con resultados en Ventoy.

## Decisiones para el driver de macOS

1. **Recuperación de la única GPU:** las pruebas con la GPU real en macOS arrancan
   desde una USB OpenCore aparte, con el EFI interno y SSH como recuperación
   ([fase 6](fase-6.md)); falta reiniciar el motor antes de reutilizarlo. Una
   segunda Polaris reduciría el riesgo, pero no bloquea las pruebas actuales en Linux.
2. **Traductor de shaders:** elegido metal2vulkan; primero se valida offline, sin alterar la ruta de DMA de fase 6.
3. **Orden de Metal:** completar Metal 3 antes de extender la API Metal 4, o añadir API
   temprana con funciones emuladas.
