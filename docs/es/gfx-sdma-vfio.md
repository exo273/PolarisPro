# Próximo hito GFX/SDMA por VFIO

Estado antes de esta etapa: la corrida `20261203-181949` verificó POST de la RX 580,
firmware MC, ocho registros estables y una prueba acotada de VRAM. No se ejecutó
ningún paquete GFX o SDMA por un anillo Rust.

## Orden y dependencias

1. **Memoria DMA:** fijar páginas de usuario, consultar páginas y rangos IOVA
   admitidos por VFIO y mapearlas con `VFIO_IOMMU_MAP_DMA`. Después hay que darles una
   dirección GPU válida a través de GART/VM. El BAR5 mapeado hoy solo permite MMIO;
   no expone RAM del host a la GPU. Primer ensayo: ida y vuelta del mapeo y
   comprobaciones de límites, sin habilitar motores.
2. **Firmware GFX8 y SDMA v3:** seleccionar y validar PFP/ME/CE/RLC/MEC y SDMA0/1.
   En Polaris10 amdgpu usa `AMDGPU_FW_LOAD_SMU`; leer los archivos no los carga.
   Preparar el búfer de firmware y TOC en memoria direccionable, hacer que el SMU
   cargue los microcódigos y comprobar `UcodeLoadStatus`. Parar si falta alguno.
3. **Anillos GFX y SDMA:** reservar anillo y writeback DMA para cada motor, configurar
   RPTR/WPTR, dirección base y VMID. Reproducir el orden de inicialización de Linux
   y registrar los valores antes y después. No usar direcciones virtuales del proceso
   como si fueran direcciones GPU. Probar primero el anillo SDMA0 con `WRITE_LINEAR`
   y sondeo de un dword writeback, luego el anillo GFX con la prueba de registro
   `SCRATCH_REG0` de amdgpu. Aún no contar eso como fence o interrupción.
4. **Criterio 3.6:** ejecutar escritura y fence con interrupción por ambos motores,
   con writeback e IH/IRQ entregada a VFIO. Un valor visto por sondeo no satisface
   este criterio.

## Implementado

- `polaris_linux::gfx_sdma_firmware::prepare`: selección y validación offline de las
  ocho imágenes GFX/SDMA.
- `polaris_linux::dma_layout::DmaLayout`: rangos IOVA alineados y sin solaparse.
- `VfioDevice::iommu_info` y `vfio::choose_window`: leen `VFIO_IOMMU_GET_INFO`
  (páginas y rangos IOVA) y eligen una ventana entre 1 GiB y 2^40. El parseo tiene
  pruebas con respuestas truncadas, cíclicas y sin capacidad de rangos.
- `VfioDevice::map_dma` / `DmaBuffer`: memoria anónima mapeada con lectura y
  escritura del dispositivo; `Drop` desmapea y solo libera la memoria si el
  desmapeo se confirmó. Se rechaza en modo sin IOMMU.
- `polaris-dma` (paso 5b del live, tras `polaris-vfio`): mapea 64 KiB, escribe y
  relee un patrón desde la CPU, desmapea y vuelve a mapear la misma IOVA. **No toca
  registros ni motores de la GPU.** Prueba la ruta host/IOMMU, no que la GPU lea esa
  memoria; eso queda para la GART.

**Probado en la RX 580 (corrida `20261203-201903`):** la IOMMU informa páginas
`0x40201000` (4 KiB, 2 MiB, 1 GiB) y dos rangos IOVA, `0x0..=0xfedfffff` y
`0xfef00000..=0xffffffffffff` (el hueco es la ventana MSI). `polaris-dma` eligió
`0x40000000`, mapeó 64 KiB, releyó 16384 dwords sin diferencias, desmapeó y volvió a
mapear la misma IOVA. En la misma corrida, el POST real y el firmware MC volvieron a
pasar sus 12 comprobaciones. La GPU todavía no leyó ni escribió esa memoria.

## Siguiente paso: carga por el SMU con búferes en VRAM

En `smu7_init`, amdgpu reserva en **VRAM** la cabecera (TOC) y el búfer de trabajo
del SMU (`AMDGPU_GEM_DOMAIN_VRAM`). El búfer de firmware va en GTT por defecto, pero
`amdgpu_ucode_create_bo` lo pone en VRAM con `debug_use_vram_fw_buf`. Si todo
queda en VRAM, la carga de microcódigos GFX/SDMA por el SMU no necesita GART: basta
la dirección MC de la VRAM (`MC_VM_FB_LOCATION` = `0xf5fff400`, base
`0xF400000000`). La VRAM ya se escribe y relee desde Rust por `MM_INDEX`/`MM_DATA`.
Plan: copiar imágenes y TOC a VRAM, enviar `SMU_DRAM_ADDR_*`, `DRV_DRAM_ADDR_*` y
`LoadUcodes`, y leer `UcodeLoadStatus`. GART y DMA desde la GPU quedan para los
anillos y el writeback.

El ensayo de `polaris-post` sigue terminando en `TooManyOps` al esperar al hardware,
igual que en las corridas anteriores: sin escrituras reales no avanza. El POST real
sí termina.

Fuentes consultadas: [vi.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/vi.c),
[gmc_v8_0.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/gmc_v8_0.c),
[amdgpu_ucode.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/amdgpu_ucode.c),
[smu7_smumgr.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/pm/powerplay/smumgr/smu7_smumgr.c),
[gfx_v8_0.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/gfx_v8_0.c),
[sdma_v3_0.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/sdma_v3_0.c)
y [amdgpu_ring.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/amdgpu_ring.c).
Antes de programar el hardware, contrastar el flujo con el kernel CachyOS live
(7.3.5-2-cachyos): esta referencia es Linux v6.12.

## Etapas de la próxima corrida (acumuladas)

Cambiar entre macOS y el live cuesta unos 10 minutos para un script de 30 segundos,
así que la próxima corrida lleva tres etapas encadenadas. Corren en el mismo proceso
que el POST real (`polaris-post --real --mc-fw --gfx`), porque al cerrar VFIO la
tarjeta se resetea. Cada etapa guarda sus registros en `gfx.txt` aunque falle, y una
línea en `gfx-resumen.txt`; la siguiente solo corre si la anterior salió bien.

| Etapa | Qué hace | Pasa si |
|---|---|---|
| A | Aperturas del MC como `gmc_v8_0_mc_program` (sin GART). Copia a VRAM las imágenes GFX/SDMA (con la JT del MEC) y la TOC; `SMU_DRAM_ADDR`, `DRV_DRAM_ADDR`, `LoadUcodes(0x47e)`. Si el SMC no corre, lo arranca con su firmware como `polaris10_start_smu`. | `UcodeLoadStatus` = `0x47e` |
| B | SDMA0 como `sdma_v3_0_gfx_resume` con anillo, RPTR y destino en VRAM, sin doorbell; `WRITE_LINEAR` de `0xDEADBEEF`. Deja SDMA en HALT al terminar. | se lee `0xDEADBEEF` en VRAM |
| C | RLC reiniciado y CP como `gfx_v8_0_cp_gfx_resume`, anillo en VRAM, sin clear state ni KIQ; `SET_UCONFIG_REG` a `SCRATCH_REG0`. Deja el CP detenido. | `SCRATCH_REG0` = `0xDEADBEEF` |

Todo usa direcciones MC dentro de la VRAM (`0xF4_0000_0000` + desplazamiento), así
que ninguna etapa hace DMA hacia el host ni necesita GART. Son pruebas por sondeo:
no cumplen todavía el criterio 3.6 (fence con interrupción).

Probado offline con una GPU simulada (`fake_gpu`): orden de mensajes, TOC que lee el
SMC desde VRAM, ubicación del ucode y de la JT del MEC, tamaño y base de los anillos,
motores detenidos al terminar y diagnóstico cuando nada responde.

## Resultado en la RX 580 (corrida `20261203-223139`)

Las tres etapas pasaron en la misma sesión VFIO, después del POST real y del MC:

- **A:** el SMC ya corría (modo protegido, clave dura). Con la TOC y las imágenes en
  VRAM respondió `0x1` a los cinco mensajes y dejó `UcodeLoadStatus` = `0x5fe`: los
  bits pedidos (`0x47e`) más `MEC_JT1` y `MEC_JT2` (`0x180`). 20,9 ms.
- **B:** SDMA0 ejecutó `WRITE_LINEAR` desde su anillo en VRAM: `0xDEADBEEF` en VRAM,
  RPTR = WPTR = `0x40` y RPTR también en el writeback. Sin fallos de VM.
- **C:** el CP ejecutó `SET_UCONFIG_REG`: `SCRATCH_REG0` = `0xDEADBEEF`,
  RPTR = WPTR = `0x100`. Sin fallos de VM.

Las dos corridas anteriores (`211903`, `212846`) colgaron la máquina en C. Esta
versión agregó `GRBM_CNTL.READ_TIMEOUT` y la escritura difundida a `GRBM_GFX_INDEX`
antes de leer `RLC_SERDES_*`; una de las dos lo arregló, sin saber todavía cuál. El
writeback de RPTR del CP quedó en 0 (el registro sí avanzó): pendiente de revisar.

Esto prueba que los microcódigos cargados por el SMU corren y que ambos motores leen
su anillo en VRAM. Siguen pendientes: fence, interrupción (IH), SDMA1 y anillos o
destinos en memoria del host (GART).

## Etapas D-G (siguiente corrida)

Van detrás de A-C, en la misma sesión VFIO. Cada una guarda `gfx.txt` y marca
`EMPEZADA` en `gfx-resumen.txt` antes de empezar, por si cuelga la máquina.

| Etapa | Qué hace | Pasa si |
|---|---|---|
| D | SDMA1 con el mismo código que B (registros `+0x200`, `SDMA1_REGISTER_OFFSET`) | `0xDEADBEEF` en VRAM |
| E | Fence por sondeo: SDMA0 `FENCE` (`sdma_v3_0_ring_emit_fence`, sin TRAP habilitado) y GFX `EVENT_WRITE_EOP` doble (`gfx_v8_0_ring_emit_fence_gfx`) | la secuencia aparece en VRAM |
| F | IH como `tonga_ih_irq_init` con anillo de 64 KiB y WPTR writeback en VRAM, `ENABLE_INTR` apagado; fence de SDMA0 con `TRAP_ENABLE` y de GFX con `INT_SEL 2` y `TIME_STAMP_INT_ENABLE` | entradas `SDMA_TRAP` (0xe0) y `CP_EOP` (0xb5) en el anillo IH |
| G | Lo mismo con `ENABLE_INTR`, MSI por `VFIO_DEVICE_SET_IRQS` hacia un eventfd, bus master y una página del host mapeada por la IOMMU (lecturas ficticias del IH) | el eventfd cuenta al menos una MSI y F vuelve a pasar |

G es la primera etapa que deja a la GPU escribir fuera de la VRAM (el mensaje MSI);
la página del host está mapeada solo para eso. Al terminar apaga MSI, devuelve el
bus master a como estaba, apaga el IH y deja los motores detenidos. G corre si
pasaron las fences de E aunque F falle (puede que el IH solo escriba con
`ENABLE_INTR`).

Probado offline con la GPU simulada: registros y anillo propios de SDMA1, fences de
los dos motores, entradas IV decodificadas como `tonga_ih_decode_iv`, IH sin
respuesta reportado sin abortar, y que los rangos de VRAM no se solapan.

## Resultado D-G (corrida `20261203-225845`)

- **D, E:** pasan. SDMA1 escribe desde su anillo; las fences de SDMA0 (`0x1001`) y
  GFX (`0x2001`) aparecen en VRAM. El writeback de RPTR del CP sí llega (`0x100`); el
  0 de la corrida anterior era del primer arranque del CP, antes de esa escritura.
- **F, G:** las fences y el TRAP/EOP funcionan, pero ninguna entrada llegó a leerse
  del anillo IH. El registro `IH_RB_WPTR` sí avanzó (`0x30`, tres entradas) y la
  IOMMU registró `DMA Write ... fault addr 0xf408005000 / 0xf408002000, PTE Write
  access is not set`: el IH escribe **por el bus PCIe, no por el MC**, así que la
  dirección MC de la VRAM le llegó a la IOMMU como si fuera del host. amdgpu pone el
  anillo IH en memoria del host (`amdgpu_ih_ring_init(..., use_bus_addr = true)`).
- **G** igualmente recibió **3 MSI** en el eventfd: las interrupciones sí llegan a
  VFIO.

Corrección: el anillo IH, su WPTR y la página de lecturas ficticias van en 72 KiB
de memoria del host mapeada por la IOMMU (dirección de bus = IOVA), con bus master
encendido para F y G. La GPU simulada ahora escribe el IH en un espacio aparte del de
la VRAM, como el hardware.

## Resultado tras la corrección (corrida `20261203-231226`)

Las siete etapas pasaron, sin fallos de la IOMMU en `dmesg-vfio.txt`:

| Etapa | Resultado |
|---|---|
| A | Microcódigos cargados por el SMU. `UcodeLoadStatus` 0x5fe: los bits pedidos (0x47e) más 7 y 8, las tablas de saltos del MEC que van en la TOC |
| B, D | SDMA0 y SDMA1 escriben `0xDEADBEEF` en VRAM |
| C | GFX escribe `0xDEADBEEF` en `SCRATCH_REG0` |
| E | Fences por sondeo: SDMA0 `0x1001`, GFX `0x2001` |
| F | Con el anillo IH en memoria del host: `WPTR` writeback 0x30, entradas `0xe0` (SDMA_TRAP) y dos `0xb5` (CP_EOP, una por cada `EVENT_WRITE_EOP` del par de amdgpu) |
| G | Lo mismo con `ENABLE_INTR`: el eventfd contó 2 MSI (el contador junta las que llegan antes de leerlo) |

Con esto se cumple el criterio de la fase 3.6 en su forma mínima. No cubre:

- GART ni tablas de páginas: los anillos y búferes de los motores están en VRAM con
  VMID 0 y la apertura de sistema del MC. Solo el IH escribe en el host.
- Doorbells ni sondeo de WPTR en memoria: WPTR se publica por MMIO.
- Clear state, KIQ, colas de cómputo (MEC) ni VMID distintos de 0.
- La entrada de IH no trae `ring_id` ni `src_data` útiles (todo 0): basta para
  distinguir el motor, no para identificar la fence; amdgpu tampoco lo usa en VI.

## Etapas H-K (siguiente corrida): lo que falta de la fase 3 para el driver

3.6 ya pasó (A-G). Estas etapas cubren lo que la versión mínima no tocaba. Corren en
el mismo `polaris-post --real`, tras G, con bus master encendido; cada una marca
`EMPEZADA` antes y deja su línea en `gfx-resumen.txt`.

| Etapa | Qué hace | Pasa si | Origen |
|---|---|---|---|
| H | Mapea BAR2 por VFIO, `BIF_DOORBELL_APER_EN=1` y publica WPTR por doorbell: SDMA0 `0x1e0`, SDMA1 `0x1e1`, GFX `0x20` | los tres escriben `0xDEADBEEF` | `vi_enable_doorbell_aperture`, `sdma_v3_0_gfx_resume`, `gfx_v8_0_set_cpg_door_bell` |
| I | Clear state completo antes de la prueba GFX: CSB de 912 dwords (7 extents, 885 valores de `clearstate_vi.h`) + `SET_BASE` CE, en un anillo de 8 KiB | `SCRATCH_REG0` después del clear state | `gfx_v8_0_cp_gfx_start` |
| J | KIQ en MEC1/pipe1/queue0: MQD de 0x810 bytes, `RLC_CP_SCHEDULERS`, commit HQD en el orden de amdgpu, MEC1 sin HALT, WPTR por doorbell 0, `WRITE_DATA` a VRAM. KCQ solo se lee | la KIQ escribe el valor de prueba | `gfx_v8_0_kiq_init_queue`, `mqd_init`, `mqd_commit` |
| K | GART de VMID 0: tabla plana de 2 MiB en VRAM, una PTE `IOVA|0x77`, apertura en `0xFF_0000_0000`; SDMA0 escribe en la dirección GART | el valor aparece en la página del host | `gmc_v8_0_gart_enable`, `amdgpu_ttm_tt_pte_flags` |

Compuertas:

- J solo corre si pasó H, y si `UcodeLoadStatus` tiene MEC1 y JT1/JT2.
- No sobrescribe una cola activa ni un `RLC_CP_SCHEDULERS` ocupado.
- Pase o falle, deja la KIQ fuera (dequeue) y MEC1/MEC2 en HALT.
- I se salta si hay RB recortados: el caso harvested de `setup_rb` no está portado.
- K usa la dirección GART, nunca la IOVA desnuda.

Probado solo offline:

- GPU simulada con BAR2 separado de MMIO.
- GART que traduce por la PTE y no escribe sin PTE válida.
- Clear state comparado extent por extent con el header de Linux.
- KIQ con orden de commit, timeout acotado y teardown.

Fuera de esta tanda: colas KCQ mapeadas por `MAP_QUEUES`, VMID 1-15 y GART completa
de 256 MiB. Son trabajo de las fases 5 (memoria/VM) y del driver.

## Resultado H-K (corrida `20261204-012537`)

Sin cuelgues ni fallos de IOMMU. A-G pasan otra vez.

| Etapa | Resultado | Lectura |
|---|---|---|
| H | **OK**: SDMA0 (`0x1e0`), SDMA1 (`0x1e1`) y GFX (`0x20`) ejecutan con WPTR por doorbell en BAR2 (2 MiB) | doorbells probados |
| I | FALLA: `SCRATCH_REG0` sigue en `0xcafedead`; `CP_RB0_WPTR` releído 0, RPTR 0 | el CP no vio trabajo: con `RB_BUFSZ` 10 (anillo de 8 KiB) el WPTR de 1024 dwords dio la vuelta a 0 |
| J | FALLA: `ACTIVE 1`, `RPTR 0x10`, `WRITE_DATA` no visible en VRAM | la KIQ quedó activa y **consumió los 16 dwords**: ejecuta, pero la escritura no apareció |
| K | **OK**: SDMA0 escribió `0xDEADBEEF` en una página del host por la GART (`0xFF_0000_0000` → IOVA `0x40100000`, PTE `0x40100077`) | GART de VMID 0 probada |

Cambios para la próxima corrida:

- **I:** anillo de 16 KiB; el informe anota el WPTR publicado y el releído.
- **J:** tres pruebas en la KIQ: `WRITE_DATA` a VRAM, `WRITE_DATA` a `SCRATCH_REG1` y `RELEASE_MEM` con vaciado (`gfx_v8_0_ring_emit_fence_compute`), con `CP_HQD_ERROR` y `CP_CPC_STATUS`.

## Resultado (corrida `20261204-014918`)

- **J: OK.** La KIQ (MEC1/pipe1/q0, WPTR por doorbell 0) ejecutó los tres comandos: `WRITE_DATA` a VRAM (`0x4b495121`), `RELEASE_MEM` (`0x4b495122`) y `SCRATCH_REG1` (`0x4b495123`); `RPTR` 0x20, `HQD_ERROR` 0. La primera lectura de la VRAM se hizo antes de que llegara la escritura; el resumen ahora toma el valor del diagnóstico final.
- **I: falla igual** con el anillo de 16 KiB: WPTR publicado 1024 por MMIO, releído 0, RPTR 0.
  - La explicación anterior (WPTR que da la vuelta) era **errónea**: según `gfx_v8_0_cp_gfx_resume` el anillo tiene `2 * 2^RB_BUFSZ` dwords, así que con 8 KiB ya cabía.
  - Lo común a las dos fallas es que I corrió justo después de H, que dejó configurado el doorbell de GFX (`CP_RB_DOORBELL_RANGE_*`).
  - Hipótesis: tras usar doorbells, el CP ignora el WPTR escrito por registro.

Próxima corrida:

- I pasa a correr antes de H.
- H repite la prueba C por MMIO justo después de los doorbells, como control.
- El volcado incluye `CP_RB_DOORBELL_CONTROL` y `CP_RB_DOORBELL_RANGE_*`; el camino por registro ahora pone el rango en 0 (el control de H prueba si basta).
- Si I pasa antes de H y el control falla, el problema es el estado de los doorbells, no el clear state.

## Resultado final (corrida `20261204-022420`): A-K OK

- **I: OK** al correr antes de H: el clear state (916 dwords) se ejecutó y luego `SCRATCH_REG0` = `0xDEADBEEF`, con WPTR 1024 releído 1024.
- **J: OK**: `WRITE_DATA` a VRAM `0x4b495121`, `RELEASE_MEM` `0x4b495122` y `SCRATCH_REG1` `0x4b495123`.
- **H y K: OK** de nuevo.
- **El control de H explicó las fallas anteriores de I.** Después de usar el doorbell de GFX, la misma prueba por registro falló: WPTR 256 releído 0.
  - Quedó `CP_RB_DOORBELL_CONTROL` en `0x80000080`: `DOORBELL_EN` apagado, pero `DOORBELL_HIT` (bit 31) quedó puesto.
  - Con el doorbell ya usado, el CP no acepta el WPTR escrito por registro.
  - El clear state nunca fue el problema.
  - Para el driver basta usar un solo modo por anillo; volver del doorbell al registro necesitaría limpiar `DOORBELL_HIT` o reiniciar el CP, y no se usa.
