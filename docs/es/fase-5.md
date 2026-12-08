# Fase 5: memoria por proceso y sparse

**Estado:** **cerrada** el 2026-12-07 (ver [cierre](#cierre)). En una RX 580 ya pasaron **P, Q, R, S y T en hardware**: una página host bajo VMID1 (`20261206-011555`), copias bidireccionales de 64 KiB y remapeo sparse (`20261206-023337`), aislamiento de direcciones/datos entre VMID1 y VMID2 (`20261206-032538`), y los quince contextos VMID 1–15 con 225 comprobaciones cruzadas (`20261206-155623`). S verificó 131 072 dwords, cuatro pares de fences, las 16 PTE del buffer de VMID2 y ausencia de fallo VM. **U (KCQ de usuario) pasó en hardware** (`20261206-212516`): la runlist KIQ Map COMPLETÓ, la KCQ EJECUTÓ `WRITE_DATA` (PROOF 0x4b435101) y el fence (`RELEASE_MEM`+`EOP_FLUSH`) llegó (RELEASE 0x4b435102), `fault=0`. El stall del fence anterior era un fault VMID8, READ, en `VA_EOP` (buffer EOP), cliente TC4/L2 (`20261206-205227`): la PTE del EOP estaba RW sin execute y el CP lo traía por instruction fetch; fix en PR #62 (PTE del EOP/WB con execute, igual que amdgpu). **V (TLB de VMID2) y W (dos KCQ concurrentes, VMID8 + VMID9) también pasaron en hardware**; la tanda completa P/Q/R/S/V/T/U/W quedó en verde en `20261207-051234` (ver [Etapa W](#etapa-w--dos-kcq-concurrentes-validada-en-hardware)). **X (fallos de VM y recuperación de páginas no residentes) pasó en hardware** con toda la tanda P/Q/R/S/V/T/U/W/X en `20261207-160502` (ver [Etapa X](#etapa-x--fallos-de-vm-y-páginas-no-residentes-validada-en-hardware)). El `IOUserClient` cargó en macOS y pasó su prueba completa (18/18) con backend software (ver [IOUserClient](#iouserclient-validado-en-macos)).

## Etapa P — VMID1: una página de host desde un IB SDMA

El crate portable `polaris-pro-core::vm` (`no_std`) genera un directorio de 256 KiB y tablas de 8 KiB para el espacio de 128 GiB visto en el `dmesg` de esta RX 580 (`vm size is 128 GB, 2 levels, block size is 10-bit`). Cada tabla cubre 4 MiB de direcciones virtuales; el directorio y las PTE tienen direcciones físicas de 40 bits. El código comprueba alineación, rango, solapamiento y capacidad antes de modificar las salidas. Hay pruebas de aislamiento entre dos VMID, permisos, mapeo/desmapeo y ventanas de 64 KiB.

En Linux VFIO, `--vmid1` ejecuta la etapa P **después de K** y en el mismo `polaris-post --real` para evitar el reset de VFIO. Reserva en VRAM el directorio, una tabla, página dummy e IB, sin invadir las zonas de las etapas anteriores. Programa `VM_CONTEXT1_CNTL` con profundidad 1 y tamaño de bloque 10 bits, instala la base del directorio para VMID1, deja la apertura de identidad sin rango efectivo e invalida su TLB, igual que `gmc_v8_0_gart_enable`. El anillo de SDMA0 (VMID0) envía `INDIRECT` con VMID1; el IB hace `WRITE_LINEAR` a VA `0x1_0000_0000`, que la PTE traduce a una página de usuario fijada por VFIO en IOVA `0x4010_0000`. El fence del anillo se dirige por GART/VMID0 a otra palabra de esa misma página host, de modo que el sondeo posterior no necesita leer VRAM si VMID1 falla. Exige firma `0xDEADBEEF`, guarda intacta, fence `0x51` y anillo drenado, sin estado de fallo VM1. En éxito y fallo detiene SDMA, apaga el contexto VM1 e invalida la TLB. Si falla la ejecución, retiene la página host hasta cerrar VFIO para evitar que un unmap pendiente de DMA deje la corrida sin resumen; aún falta confirmar en hardware la recuperación segura. El resultado será `gfx-P: OK|FALLA|SALTADO` en `gfx-resumen.txt`; `EMPEZADA` se sincroniza antes de tocar la GPU.

**Resultado real (CachyOS VFIO, `20261206-011555`):** `gfx-P: OK`. El host registró firma `0xdeadbeef`, guarda `0xcafedead`, fence anterior `0x50` y posterior `0x51`; RPTR=WPTR=`0x80`, fallo VMID1 `0x0`, dirección/cliente `0x0`. `post-real: OK`, `fin: reinicio` y `revisar-linux.sh` reportó 0 diferencias. Evidencia: `resultados/20261206-011555/post-real/0000-02-00.0/gfx.txt`, `gfx-resumen.txt`, `post-real-pasos.txt` y `resumen.txt` en el USB Ventoy. La PTE tradujo hacia IOVA `0x4010_0000`; la VA de destino fue `0x1_0000_0000`.

**Advertencia:** `AMDGPU_PTE_PRT` (bit 51) figura reservado en GMC8/VI según `gmc_v8_0.c`. No afirmar que una página no residente devuelve ceros. Por ahora el mapeo sparse equivale a PTE inválida: mapear/desmapear en caliente requiere invalidar TLB y definir cómo responderá el driver a accesos no residentes, con pruebas en hardware.

## Etapas Q/R — buffers reales y remapeo sparse (validadas en hardware)

`--fase5` ejecuta P como control y luego Q/R con Bus Master encendido durante las tres.

- **Q:** reserva dos buffers de 64 KiB con `BufferPool`. Un IB SDMA de VMID1 copia 64 KiB desde memoria de usuario fijada a la primera reserva de VRAM y los copia de vuelta a otra ventana de usuario. Se comparan los 16 384 dwords de ida y vuelta y el origen, no solo el fence.
- **R:** pone a cero las 16 PTE de la primera ventana, vacía HDP y escribe el bit de VMID1 en `VM_INVALIDATE_REQUEST`, como `gmc_v8_0_flush_gpu_tlb`. Después mapea la misma VA a la segunda reserva, invalida otra vez y lee su patrón distinto mediante SDMA. Exige que el primer buffer y una guarda de VRAM permanezcan intactos y que no haya fallo VM.

El banco simulado ejecuta todos los paquetes del IB y conserva traducciones en TLB hasta la invalidación. Hay un control negativo que demuestra que R falla si se ignora la invalidación. Q/R no acceden deliberadamente a una PTE inválida; eso lo hace la etapa X.

**Resultado real (CachyOS VFIO, `20261206-023337`):** `gfx-P: OK`, `gfx-Q: OK` y `gfx-R: OK`. Q verificó 32 768 dwords entre salida y origen; R verificó otros 16 384 dwords del nuevo respaldo: 49 152 en total. Los fences llegaron como `0x51/0x50` en Q y `0x62/0x61` en R. El remapeo fue de `0xf411200000` a `0xf411210000`, con el primer buffer y la guarda intactos y `fault=0`. `post-real: OK`, `fin: reinicio` y `revisar-linux.sh` reportó 0 diferencias. Evidencia: `resultados/20261206-023337/post-real/0000-02-00.0/gfx.txt`, `gfx-resumen.txt`, `post-real-pasos.txt` y `resumen.txt` en el USB Ventoy.

En el CachyOS live: `sudo bash polaris-linux.sh --fase5`. Deben quedar `gfx-P: OK`, `gfx-Q: OK` y `gfx-R: OK`; `scripts/revisar-linux.sh` exige las tres. `--fase5` no se combina con cargas ni shaders.

## Etapa S — aislamiento VMID1/VMID2 (validada en hardware)

`--aislamiento` activa también `--fase5`, ejecuta P/Q/R como controles y después S con Bus Master encendido. VMID1 y VMID2 reciben directorios, tablas y memoria de usuario separados, pero usan las mismas VA para sus IB y buffers de 64 KiB. S comprueba:

1. Copia bidireccional completa de VMID1 y luego de VMID2. Cada VA debe resolver a un respaldo VRAM distinto y devolver exactamente su patrón.
2. Remapeo solo de VMID1 hacia un tercer buffer, con invalidación selectiva de TLB. VMID1 debe leer el nuevo patrón y VMID2 conservar el suyo.
3. Las 16 PTE del buffer de VMID2 sin cambios, buffer anterior y guarda intactos, cuatro pares de fences correctos, 131 072 comparaciones de dwords y `VM_CONTEXT1_PROTECTION_FAULT_STATUS = 0`.

Antes de releer VMID2 se borra su salida anterior: un IB consumido con fences pero sin copia no puede pasar por datos viejos. Mientras no llegue el fence host no se consultan `RPTR/WPTR`; tras un timeout se retorna al cleanup write-only. Cada IB usa una sola PTE de 4 KiB y la guarda es una cuarta reserva del pool, con solapamientos validados antes de tocar el hardware.

`polaris-linux/src/isolation.rs` ejecuta los IB SDMA existentes sin crear una ruta de copia especial para el banco. Cuatro pruebas cubren el flujo completo y controles negativos: TLB que pierde el VMID, copia final omitida con fences, scratch sobre la guarda y PTE siguiente al IB. Otra prueba de `buffers` exige que un fence ausente no provoque lecturas de estado SDMA. La máscara de invalidación selecciona VMID1; **S no demuestra que la TLB de VMID2 permanezca intacta**, porque una relectura tras invalidarla daría el mismo resultado. La corrida real valida aislamiento de direcciones y datos, no esa propiedad interna de la TLB ni la ruta de fallo.

**Resultado real (CachyOS VFIO, `20261206-032538`):** `gfx-P/Q/R/S: OK` y `post-real: OK`. VMID1 usó `0xf411200000`, VMID2 `0xf411210000` y el nuevo respaldo de VMID1 `0xf411220000`. Llegaron los cuatro pares de fences `0x51/0x50`, `0x62/0x61`, `0x73/0x72` y `0x74/0x73`; se verificaron 131 072 dwords, las 16 PTE del buffer de VMID2, buffers originales y guarda, con `fault=0`. `fin: reinicio` y `revisar-linux.sh` reportó 0 diferencias. Evidencia: `resultados/20261206-032538/post-real/0000-02-00.0/gfx.txt`, `gfx-resumen.txt`, `post-real-pasos.txt` y `resumen.txt` en el USB Ventoy.

Para repetirla en el CachyOS live: `sudo bash polaris-linux.sh --aislamiento`. Deben quedar `gfx-P/Q/R/S: OK`; `scripts/revisar-linux.sh` exige S además de los controles. El resultado será `gfx-S: OK|FALLA|SALTADO`, con `EMPEZADA` sincronizada antes de acceder a la GPU. No se combina con cargas ni shaders.

## Gestor portátil de buffers

`polaris-pro-core::buffer::BufferPool` no usa `alloc`: reserva ventanas de VRAM en bloques de 64 KiB con first-fit, handles con generación para rechazar referencias caducadas y contador de operaciones en vuelo. No recicla un rango mientras una operación lo retenga. Las pruebas verifican huecos, fragmentación, saturación, desbordamientos y una secuencia de mapear/desmapear/remapear una ventana virtual de 64 KiB con las PTE de `vm`. El núcleo `no_std` no toca MMIO; `polaris-linux` aplica esas tablas y ejecuta las copias, ya validadas en Q/R. La residencia general y el resultado de accesos a páginas inválidas siguen sin implementarse.

## Etapa T — barrido VMID 1–15 (validada en hardware)

`vmid_sweep.rs` reutiliza la sonda SDMA de P para los quince contextos de GMC8. Cada VMID recibe PD/PT/scratch e IB propios y una página host distinta. `INDIRECT` lleva el VMID de la VM, no el valor fijo 1 que tenía la primera sonda. Después de cada iteración se comprueban las quince páginas: las anteriores conservan su firma, las pendientes su guarda. Son 225 comprobaciones cruzadas y la GART/contexto quedan deshabilitados al salir, también en fallo. El banco tiene pruebas de ejecución completa, páginas host duplicadas y motor detenido.

**Resultado real (CachyOS VFIO, `20261206-155623`):** `gfx-T: OK`, con `contexts: 15`, `checked: 225` y `fault: 0`. En la misma corrida también pasaron J y P/Q/R/S. Esto prueba aislamiento de páginas y traducción en los 15 bancos; no ejecuta quince procesos simultáneos ni prueba conmutación de TLB bajo carga. Evidencia: `resultados/20261206-155623/post-real/0000-02-00.0/gfx.txt` y `gfx-resumen.txt`.

## Etapa U — cola KCQ de usuario (validada en hardware)

`kcq.rs` prepara una KCQ de usuario con **VMID8**, porque GMC8 reserva VMID 1–7 para gráficos y 8–15 para KFD/HWS. La KIQ de J es un prerequisito obligatorio. El MQD sigue `init_mqd`/`__update_mqd` de `kfd_mqd_manager_vi.c`; ring, EOP y write-back son VA de la VM, y la PTE del anillo, del EOP y del WB es `READABLE|WRITEABLE|EXECUTABLE` (el CP trae el PM4 y el estado de end-of-pipe por instruction fetch; amdgpu/KFD los mapea en el mismo BO con execute), mientras que los datos quedan RW. Se reservan tres páginas host consecutivas: salida de VMID8, IB MES y MQD HWS. El IB se publica en GART `0xff00001000` y el MQD en `0xff00002000`, con PTE1/PTE2 e invalidación de VMID0; `CP_MQD_CONTROL.VMID=0` y `CP_MQD_BASE_ADDR` usa la misma dirección GART entregada a `MAP_QUEUES`. Solo el control directo de laboratorio conserva un MQD por MC/VRAM. `DOORBELL_OFFSET=4` es un índice en dwords y el acceso BAR2 correspondiente está en el byte 16.

La activación no reescribe directamente el HQD. En CPSCH el PASID viaja en `MAP_PROCESS`; no se copia el `allocate_vmid` del camino `nocpsch` para programar ATC/IH desde el host. Cuando PD/PT, anillo, MQD, EOP/WB y VMID8 ya están listos, una copia SDMA lee los 23 dwords del IB mediante su dirección GART y los compara con el respaldo host. Una PTE ausente, datos distintos o una copia omitida impiden el doorbell KIQ.

Después, `runlist.rs` envía `SET_RESOURCES` (HIQ, máscara solo VMID8, una cola y GWS `~0`), una frontera `QUERY_STATUS + RELEASE_MEM`, `RUN_LIST` y los fences finales. La frontera distingue un bloqueo en recursos de otro en la runlist; MAP publica WPTR=64, mientras J y UNMAP conservan 32. El IB contiene `MAP_PROCESS + MAP_QUEUES` y `RUN_LIST` recibe su dirección GART, no `FB_MC_BASE + offset`. Una auditoría campo a campo contra `kfd_packet_manager_vi.c` + `kfd_pm4_headers_vi.h` (Linux v6.12) encontró y corrigió dos bugs de layout que la verificación previa con Clang no vio: `MAP_PROCESS.num_queues` vive en los bits 22–31 de `bitfields10` (el código emitía el dword entero `1`, es decir `num_gws=1, num_queues=0`, así que el MEC veía un proceso sin colas y `MAP_QUEUES` no tenía slot), y `QUERY_STATUS` es un paquete de 7 dwords, por lo que `count = 7-2 = 5`, no 6 (`count=6` hacía que el CP leyera 8 dwords y desalineara el resto del anillo). Valores fijados: `SET_RESOURCES=0x20010100`, `MAP_PROCESS=0x14000001` con `bitfields10=0x00400000`, `QUERY_STATUS=0x80000000` count 5, `RUN_LIST.ordinal4=0x01800017` (`valid=bit 23`). `SET_RESOURCES` queda fuera del IB y no se añade un `INDIRECT_BUFFER` ajeno a KFD.

Los campos SH_MEM siguen `update_qpd_vi` para el QPD de CPSCH: `SH_MEM_BASES=0x60006000`, `SH_MEM_CONFIG=0x378` (GPUVM64, MTYPE UC, sin PRIVATE_ATC), `SH_MEM_APE1_BASE=1`, `SH_MEM_APE1_LIMIT=0`; no se toma el `0x5e` de `gfx_v8_0_init_compute_vmid`. Ambos valores quedan fijados al bit contra la fuente de amdgpu — la fórmula QPD de `kfd_device_queue_manager_vi.c`, el layout de campos de `gfx_8_0_sh_mask.h` (ADDRESS_MODE@0, PRIVATE_ATC@2, ALIGNMENT_MODE@3, DEFAULT_MTYPE@5, APE1_MTYPE@8) y los valores MTYPE de `gfx_8_0_enum.h` (NC=1, CC=2, UC=3) — y asegurados por el test de regresión `sh_mem_config`. El WPTR inicial del MQD HWS queda en cero y solo se publica después de confirmar el mapa. Tras una ejecución correcta, `UNMAP_QUEUES + QUERY_STATUS` debe completar antes del cleanup global y de liberar las páginas host. Como HWS elige la ranura, la ruta mapeada no escribe `CP_HQD_DEQUEUE_REQUEST`, RPTR o WPTR en una pipe/cola supuesta; solo el control directo conserva ese teardown. Si el unmap falla, U falla y no hay cleanup directo del HQD. Además `HIQ.MQD.queue_doorbell_id0` debe ser cero, porque el MEC puede abandonar una preemption y aun así completar el fence.

El paquete de usuario ejecuta `WRITE_DATA` y `RELEASE_MEM` a la página de salida. U exige ambos valores, guardas intactas, RPTR por write-back en 32 y ausencia de fallo VM. `HQD_ERROR=0` se exige solo en el control directo: HWS elige la ranura y no se atribuye pipe0/q0 a la KCQ; en el resumen HWS aparece `HQD_ERROR n/a (HWS)`, nunca un cero inventado. Si falta el fence, primero conserva los valores host y hace cleanup con escrituras usando estado guardado, sin ninguna lectura GPU. Persiste `kcq-timeout-plan.txt` sin leer la GPU durante el cleanup. Solo con `--diag-post-reset`, el launcher puede ejecutar `polaris-kcq-diag` después del cierre/reapertura de VFIO, bajo `timeout -k 2 20`. Esa captura se guarda como `kcq-post-reset.txt` y se declara **posible estado post-reset**, no estado original del timeout ni evidencia de recuperación. No afecta el veredicto y está desactivada por defecto. Un dequeue o unmap incompleto es fallo y conserva el mapeo host.

Las pruebas cubren el layout dword a dword, el QPD `0x378`, WPTR inicial cero, la frontera de recursos y la secuencia KIQ. El fake deriva el IB del propio `RUN_LIST`, lo resuelve por `VM_CONTEXT0` y comprueba su contenido mediante una copia SDMA. Sin PTE o con datos distintos, el readback falla antes de cualquier doorbell; otro control omite la copia pero conserva el fence y también debe fallar. El MQD HWS se lee mediante su PTE GART y publicar una PTE adicional exige una invalidación nueva. Siguen cubiertos «sin runlist no ejecuta», QUERY_STATUS sin RELEASE_MEM, preemption abandonada, dirección IB nula y rechazo MC sin escrituras. El revisor exige J/P y solo acepta `gfx-U: OK (KCQ VMID8 vía runlist MEC: ...)`; un OK del antiguo camino directo no certifica esta prueba. Esto no es un `IOUserClient` ni un API de múltiples colas.

**Resultado real y estado de las correcciones:** en `20261206-155623`, J y P/Q/R/S/T pasaron, pero U terminó con `RPTR=12`, justo después de `SET_RESOURCES + RUN_LIST`, sin `QUERY_STATUS` ni `RELEASE_MEM`. La revisión de la cadena KFD `kfd_device.c → amdgpu_amdkfd_alloc_gtt_mem → amdgpu_ttm_alloc_gart/amdgpu_bo_gpu_offset` mostró que el IB y el MQD se habían pasado por MC/VRAM, un dominio distinto del GART que usa KFD. En `20261206-180827` el nuevo binario sí publicó `IB 0xff00001000` y `MQD 0xff00002000`, pero repitió exactamente el mismo timeout: **GART solo no fue suficiente**. La implementación actual corrige el QPD `SH_MEM_CONFIG=0x378`, deja WPTR inicial en cero, usa GWS `~0`, relee el IB por SDMA/GART y añade la frontera de recursos, con controles rojos→verdes. En `20261206-192851` (binario `41cd003`) U siguió en timeout, pero el stall se movió a `RPTR=16` (pasado `SET_RESOURCES` + la frontera `QUERY_STATUS`, en el `RELEASE_MEM`) con el readback SDMA/GART correcto y sin ningún fence completado — consistente con que el CP desalinea el anillo, no con los valores de registro. La auditoría campo a campo anterior corrigió `MAP_PROCESS.num_queues` (bits 22–31) y el count de `QUERY_STATUS` (5). **Esas discrepancias se fixearon en hardware:** en `20261206-195547` (binario `0282d7f`, post-PR #60) la runlist KIQ Map **COMPLETÓ** (`Probe rptr=64`, fence `RUNLIST_DONE`=0x524C494E) y la KCQ de usuario **EJECUTÓ** su primer paquete (`WRITE_DATA` escribió `PROOF`=0x4b435101 en el host), pero el fence de la KCQ (`RELEASE_MEM`+`EOP_FLUSH`, que escribe `RELEASE` a VA_OUT+8) **no completó** (`release=0x0`). El encoding del fence coincide con amdgpu `gfx_v8_0_emit_fence`, así que el stall es de runtime, no de encoding. En `20261206-202511` el diagnóstico post-reset (`--diag-post-reset`) dio `VM_CONTEXT1_PROTECTION_FAULT_STATUS=0x0` y el CP/MEC a cero, pero **el reset de VFIO limpia ese estado, así que el 0 es ambiguo** (o no hubo fault, o el reset lo borró). Por eso se añadió una **captura pre-reset** del fault GMC al timeout (los 3 regs latched `STATUS/ADDR/MCCLIENT`, vía SRBM, detrás de `--diag-post-reset`): es el único registro que distingue un fault de la KCQ (VMID8, con el VMID en el campo del status) de un estancamiento en el EOP_FLUSH. **La captura pre-reset se confirmó en HW** (`20261206-205227`): `status=0x10048020 addr=0x100003 mcclient=0x54433400` = **fault VMID8, READ, PFN 0x100003 (que es `VA_EOP`), cliente TC4/L2, PROTECTIONS=0x20** — el CP trae el buffer EOP por instruction fetch y la PTE del EOP, que estaba RW sin execute, fallaba en protección. **Fix (PR #62):** la PTE del EOP y del WB pasa a `READABLE|WRITEABLE|EXECUTABLE`, igual que la del anillo (que ya funcionaba) y como hace amdgpu/KFD. Confirmado en `20261206-212516` y de nuevo en `20261207-051234`: el fence llega y `fault=0`.

## Etapa W — dos KCQ concurrentes (validada en hardware)

W registra dos colas de usuario a la vez, VMID8 y VMID9, cada una con su PD/PT, anillo, EOP, write-back, página de salida host y doorbell (4 y 5). Ambas van en **una sola runlist**, como `pm_send_runlist` de KFD: `SET_RESOURCES` (VMID8|VMID9, `queue_mask` sin la ranura de la KIQ) y un `RUN_LIST` con `process_cnt=2` sobre un IB de 46 dwords (`MAP_PROCESS` PASID 1 + cola 8, `MAP_PROCESS` PASID 2 + cola 9). El pase exige los cuatro valores (`WRITE_DATA` y `RELEASE_MEM` de cada cola) y `fault=0`.

Camino en hardware:

| Corrida | Cambio | Resultado |
|---|---|---|
| `20261206-235909`, `20261207-003720` | dos mapas; quantum apagado | cola 8 escribe sin fence, cola 9 nada |
| `20261207-032859` | dos `RUN_LIST` | la KIQ se cuelga en el segundo: KFD nunca envía `RUN_LIST` con una runlist activa |
| `20261207-040413` | runlist única (PR #71) | el mapa pasa; W igual que antes |
| `20261207-044145` | captura `--diag-w` (PR #72) | fault 0; cola 8 en la ranura MEC1/pipe0/q0 recién usada por U, trabada antes de `RELEASE_MEM`; cola 9 cargada sin turno |
| `20261207-045404` | W sola (`--kcq2`) | **OK**: la concurrencia funciona |
| `20261207-051234` | PR #73 | **OK con U antes**: ranuras ocupadas `0x1`, `queue_mask 0xfe` |

**Causa:** tras el `UNMAP_QUEUES` de U, el teardown de la KIQ detenía MEC1 (`MEC_ME1_HALT`) apenas llegaba el fence, antes de que el MEC bajara `CP_HQD_ACTIVE` de la ranura. Con el MEC detenido el bit quedaba en 1 (el "ACTIVE latched" de las corridas 221655–233231) y la siguiente cola que el HWS ponía ahí se trababa. amdgpu nunca detiene el MEC entre operaciones. **Corrección (PR #73):** tras el fence de `UNMAP` se espera, con el MEC corriendo, hasta 10 ms a que las ranuras HWS queden inactivas y se informan las que no; antes del mapa de W se leen las ranuras ocupadas y se excluyen de `queue_mask` (como `cp_queue_bitmap` de KFD). En `20261207-051234` la ranura de U siguió ocupada (`slots_active 1`) y la exclusión fue la que permitió el pase. Queda abierto por qué la ranura no baja en 10 ms; hoy no impide nada porque el HWS ya no la recibe.

## Etapa X — fallos de VM y páginas no residentes (validada en hardware)

GFX8 no tiene *retry faults*: no puede pausar un acceso y reintentarlo. Con los bits `*_PROTECTION_FAULT_ENABLE_DEFAULT` que deja `gmc_v8_0_gart_enable` (`vm_fault_stop=0`), un acceso a una página no residente o sin permiso se desvía a la página dummy y el motor sigue. El GMC guarda el primer fallo en `VM_CONTEXT1_PROTECTION_FAULT_{STATUS,ADDR,MCCLIENT}` y, con los siete bits `*_ENABLE_INTERRUPT` de `gmc_v8_0_vm_fault_interrupt_state`, deja una IV en el IH: `0x92` (`GFX_PAGE_INV_FAULT`) o `0x93` (`GFX_MEM_PROT_FAULT`). La política sigue a amdgpu/KFD: leer y decodificar como `gmc_v8_0_process_interrupt`, limpiar con `VM_CONTEXT1_CNTL2.CLEAR_PROTECTION_FAULT_STATUS_ADDR` y recuperar haciendo residente la página, invalidando la TLB del VMID y reenviando el trabajo (KFD además desaloja las colas del proceso, `cik_event_interrupt.c`).

X (`--fallos`, incluida en `--fase5-completa`, corre al final para no afectar a las otras etapas) usa VMID3 y un IB de SDMA (`crates/polaris-linux/src/faults.rs`):

| Paso | Exige | RX 580 (`20261207-160502`) |
|---|---|---|
| Escritura a página no residente | fence (el motor sigue), host intacto, fallo VMID3 en la página correcta, escritura, IV, STATUS 0 tras limpiar | STATUS `0x070b7014`, página `0x100002`, PROTECTIONS `0x14` (no presente + escritura), cliente `SDM0`, IV `0x92` |
| Recuperar | residencia + invalidación de TLB + reenvío; el dato llega al host | `0x58010001` |
| Escritura a página de solo lectura | página RO intacta, fallo de escritura, IV, STATUS 0 | STATUS `0x070b7010`, página `0x100001`, PROTECTIONS `0x10`, IV `0x93`; STATUS final `0x0` |

La escritura desviada se descarta: la página dummy siguió en 0. El simulador reproduce STATUS, PROTECTIONS e IV de esta corrida e incluye controles negativos: X falla sin invalidar la TLB, sin IV, si la limpieza no limpia o si el motor se cuelga tras el fallo (en ese caso no lee ningún registro).


## IOUserClient (validado en macOS)

El bloqueo anotado en la fase 0 ("las clases IOKit no ligan con `ld -kext`") no se sostiene: el panic de entonces lo causaba `_realmain` apuntando a `kmod_info` (corregido en `e110199`), y `OSKext::start` corre `OSRuntimeInitializeCPP` (los constructores de `OSMetaClass` de `__mod_init_func`) antes de `kmod_info.start` (xnu `OSKext.cpp`). Un kext con clases IOKit enlazado con `ld -kext` es lo normal; `kmutil libraries` resuelve los 339 símbolos de `PolarisProUC` contra `com.apple.kpi.{iokit,libkern,mach}` 25.6.

- **ABI en Rust** (`polaris_pro_core::uapi`, sin `alloc`, < 4 KiB de estado): `INFO`, `BO_CREATE`/`BO_FREE`, `VM_MAP`/`VM_UNMAP`/`VM_QUERY`, `FILL`, `FENCE_WAIT`. Los BO viven en una apertura GTT con el `BufferPool` de 64 KiB; cada mapeo pasa por el mismo `Vm::map` GMC8 validado en VFIO y `VM_QUERY` devuelve la PTE resultante. Los handles llevan generación y caben en el `type` de `clientMemoryForType`. 10 pruebas, incluida la interfaz C.
- **Kext** (`kext/user-client`): `PolarisProUC` matchea `IOResources`, **nunca la GPU**; `PolarisProUCClient` acepta solo escalares, solo root, y delega toda validación en Rust. Los BO son `IOBufferMemoryDescriptor` compartibles que el usuario mapea con `IOConnectMapMemory64`. El Rust del kext se compila con `core` propio para el kernel (`-Zbuild-std`, sin SSE/MMX, softfloat, sin red zone); `verify.py` rechaza SIMD, red zone, PCI y símbolos Rust sin resolver.
- **Backend software:** el relleno lo hace la CPU, no el SDMA. Conectarlo a la GPU exige reclamar la RX 580 desde macOS, que sigue prohibido hasta tener recuperación probada.
- **Prueba:** `polaris-uc-test` (root) crea un BO, lo mapea en la VM del cliente, lo rellena en el kernel, espera el fence y lee 32 768 dwords desde el usuario, además de los errores esperados. Carga en este Tahoe/OCLP: colección auxiliar + reinicio (`kext/user-client/install.sh`).

**Resultado en macOS 26.7.3 (25G342), 2026-12-07:** el kext arrancó desde la colección auxiliar (`PolarisProUC: start, backend software, estado Rust 2704 bytes`), `ioreg` lo muestra `registered, matched, active` sobre `IOResources`, y `polaris-uc-test` pasó 18 de 18: `INFO` (ABI 1, backend 0), BO de 192 KiB en `0xff00000000`, `VM_MAP` de 128 KiB con 32 PTE, `VM_QUERY` → `0xff00011234` con flags `0x67` (VALID, SYSTEM, SNOOPED, READ, WRITE), `FILL` + fence 1, lectura desde el usuario de 32 768 dwords `0xdeadbeef` con los primeros 64 KiB intactos, y los rechazos esperados (`Busy`, `BadArgument`, `NotFound`, `Unsupported`, BO liberado no mapeable). `kernelmanagerd` registra «invalid codeful kernel extension in the restricted lookup table» por la firma ad-hoc; no impide la carga.

## Etapa Y — recuperar un motor colgado (validada en hardware)

Es lo que falta antes de que macOS pueda usar la GPU: probar que un cuelgue se puede deshacer sin reiniciar la máquina. Sigue la escalera de amdgpu en Polaris (`vi_asic_reset_method`, `sdma_v3_0_soft_reset`) con lo que esta tarjeta ofrece:

| Método | Estado |
|---|---|
| FLR | no existe (`FLReset-` en `lspci`) |
| Reset del bus PCIe | vfio-pci ya lo hace al abrir y cerrar (8 veces por corrida, ~140 ms) y deja la tarjeta sin POST; nuestro POST la levantó en todas las corridas |
| Reset por configuración (amdgpu «legacy», `0x7c`) | descartado: cae en la capacidad PCIe que VFIO virtualiza |
| BACO | la ROM lo declara (`platform_caps 0x01028000`, bit `0x20000`); no implementado |
| Soft reset por motor (`SRBM_SOFT_RESET`) | Y1 |

`sudo bash polaris-linux.sh --recuperar` corre al final del mismo proceso VFIO, después de B y E:

- **Y1:** SDMA0 escribe una marca y se queda en un `POLL_REGMEM` (0xfff reintentos, como `pipeline_sync`) sobre una puerta en VRAM que nunca se abre. Desde el host: la marca previa está, la posterior y la fence no, y `SRBM_STATUS2` marca el SDMA ocupado o RPTR quedó antes de WPTR. Después: `sdma_v3_0_enable(false)` + `SRBM_SOFT_RESET` (SDMA|SDMA1, 50 µs), anillo rehecho y una fence nueva. La marca posterior debe seguir en 0: el trabajo colgado se descartó, no terminó.
- **Y2:** el mismo cuelgue y `VFIO_DEVICE_PCI_HOT_RESET` (reset del bus, con el fd del grupo). Se exige `BIOS_SCRATCH_7` sin POST y se rehace todo: ASIC_Init, firmware del MC con su comprobación, microcódigos por el SMU, B y una fence. La línea `gfx-Y` mide cada tramo.

Un registro que devuelve `0xffffffff` se informa como tarjeta caída. Si Y1 falla, Y2 escala igual al reset del bus. `gfx-Y: OK` exige Y1, un cuelgue real en Y2 y el arranque completo. Offline: el fake modela el `POLL_REGMEM`, que reprogramar el anillo no basta y que solo `SRBM_SOFT_RESET` lo libera, con controles negativos.

**Resultado en la RX 580 (`20261207-181657`, `gfx-Y: OK`):**

| Tramo | Medido |
|---|---|
| Cuelgue Y1 | marca previa `0x59010001` en 4 µs; posterior y fence en 0; `SRBM_STATUS2 0x20` (`SDMA_BUSY`); RPTR `0x18` / WPTR `0x80` |
| Soft reset Y1 | `SRBM_STATUS2 0x20 → 0x0`; fence nueva `0x59010004`; marca posterior sigue en 0; 11 ms en total |
| Cuelgue Y2 | idéntico (`0x59010001`, 3 µs) |
| Reset del bus | 139 ms; `BIOS_SCRATCH_7 0x0` (sin POST) |
| Arranque completo | ASIC_Init a los 243 ms, MC entrenado (11 comprobaciones OK, 37 °C) a los 251, SMU `0x5fe` a los 270, B + fence `0x1002` a los **286 ms** |

El SDMA que espera en `POLL_REGMEM` sí aparece como ocupado en `SRBM_STATUS2`. El soft reset descarta el trabajo colgado sin tocar el resto de la GPU, y el reset del bus devuelve la tarjeta entera a un estado utilizable en menos de 0,3 s sin reiniciar la máquina, en Linux con IOMMU. Queda pendiente: soft reset de GFX/CP, colas KCQ colgadas y BACO.

**Para macOS:** `ioreg` muestra `AppleVTD = 0` (sin IOMMU) y la RX 580 es la única GPU, manejada por `AMDRadeonX4000`. El plan de diagnóstico es [SSH desde el teléfono](recuperacion-macos.md), sin segunda GPU. SSH no sustituye el aislamiento DMA ni permite reclamar la RX 580.

## Etapa Z — recuperación del CP GFX0 (validada en hardware)

`sudo bash polaris-linux.sh --recuperar-cp` prueba por separado un cuelgue del anillo gráfico: `WRITE_DATA` deja una marca, `WAIT_REG_MEM` espera una puerta de VRAM que no cambia y la marca posterior y la fence deben permanecer en cero. RPTR/WPTR se registran como diagnóstico, no como criterio: en la corrida `20261207-204419` ambos llegaron a `0x100` sin que aparecieran la marca posterior ni la fence. El criterio anterior descartó el ensayo antes del soft reset; el reset del bus y el arranque terminaron en 279 ms. En `20261207-220958` el soft reset sí corrió, pero `DOORBELL_HIT` siguió en 1 (`0x80000080`) y la fence nueva publicada por MMIO no llegó (`0xcafedead`); ahora se publica por el doorbell de BAR2. El reset sigue los pulsos de `gfx_v8_0_soft_reset`: `GMCON_DEBUG` (stall/clear), `GRBM_SOFT_RESET` (RLC/GFX/CP/CPF/CPC/CPG) y `SRBM_SOFT_RESET` (GRBM/SEM), con pausas de 100 µs. Tras reprogramar el anillo, exige una fence nueva y que la marca posterior siga en cero. Si falla el soft reset, escala al reset del bus y repite POST, MC, SMU y una fence; el resumen sigue diciendo `gfx-Z: FALLA` porque el reset de motor no quedó demostrado.

**Validada en la RX 580 (`20261207-222055`, `gfx-Z: OK`):** marca previa `0x5a010001`; marca posterior y fence colgada en 0; tras el soft reset, fence nueva `0x5a010004` por el doorbell de BAR2 y el trabajo colgado no continuó. **28,5 ms**, sin reset del bus. Corre solo, sin `--fase5-completa`, Y ni KCQ. La KCQ colgada tiene su propia etapa, ZK.

## Etapa ZK — recuperación de una KCQ colgada (pendiente de hardware)

`sudo bash polaris-linux.sh --recuperar-kcq` usa la KCQ HWS de U (VMID8, PASID 1) con un `WAIT_REG_MEM` sobre una puerta en VRAM que vale 0, como `reset_queues_cpsch` de KFD:

1. **Cuelgue:** llega la marca previa y, en 10 ms, ni la marca posterior ni la fence.
2. **Descarte:** `UNMAP_QUEUES` con `action=reset_queues` y filtro por PASID por la KIQ, cerrado con `QUERY_STATUS`. Pasa con la fence y `queue_doorbell_id0 = 0` en el MQD de la KIQ (`check_preemption_failed`). Nunca se escribe un HQD elegido por HWS.
3. **No continúa:** con MEC1 corriendo, se abre la puerta y durante 20 ms no puede aparecer nada. Sin MEC1 corriendo la prueba sería vacía.
4. **Reset del bus:** las páginas host de la cola **no se desmapean** en ZK. Al final, `VFIO_DEVICE_PCI_HOT_RESET` y el arranque completo, como en Y2; recién ahí la GPU ya no puede hacer DMA.

**Primera corrida (`20261207-232610`, FALLA):** la cola se colgó bien (marca previa y nada después en 10 ms), `reset_queues` devolvió la fence en ~126 ms, pero al abrir la puerta la cola **siguió** (marca posterior `0x4b435103` y fence `0x4b435102`). El reset del bus recuperó la tarjeta en 284 ms. Causa: el check de desalojo leía `0x1b8` del MQD de la KIQ (`gds_cs_ctxsw_cnt2`); `queue_doorbell_id0` está en `0x3c0` (dword 240 de `vi_mqd`), así que nunca pudo ver que el MEC abandonó la orden. Corregido, y ZK ahora sigue a KFD en gfx8: si el MEC abandona `reset_queues`, la puerta queda cerrada, MEC1 en HALT, y la recuperación es el reset del bus (`kfd_hws_hang`).

**Segunda corrida (`20261207-235021`, FALLA):** con el offset corregido el MEC **aceptó** `reset_queues` por PASID (`queue_doorbell_id0 = 0`, fence en ~120 ms), pero la ranura siguió activa (`slots_active 1`) y la cola continuó al abrir la puerta. El bus volvió a recuperar la tarjeta (290 ms). La fence de la KIQ no prueba que la cola salió. ZK ahora identifica la ranura por `ACTIVE` + MQD + doorbell (como `detect_queue_hang`) y exige que se vacíe con MEC1 corriendo tras cada escalón: `reset_queues` por PASID, por doorbell (`gfx_v8_0_kcq_disable`) y `DEQUEUE_REQUEST = RESET_WAVES` en esa ranura (`kgd_hqd_destroy`). Si ninguno la vacía, puerta cerrada y reset del bus.

`gfx-ZK: OK` exige el descarte (o el abandono informado por el MEC) y el reset del bus. Un reset aceptado tras el cual la cola sigue es FALLA. Si el descarte falla, igual se escala al bus (como `kfd_hws_hang`), pero queda en FALLA. Corre solo. Simulación: controles para un reset que no descarta, una cola que ignora la puerta y un reset rechazado por el MEC.

## Cierre

El criterio de la fase («un buffer se rellena por SDMA y se lee desde espacio de usuario; se mapean y desmapean páginas sparse en caliente») se cumplió en la RX 580 por VFIO (Q/R, y luego S–X), y la interfaz de usuario de macOS existe y funciona: igual que las fases 3 y 4, el cierre corresponde a la prueba VFIO más, aquí, el `IOUserClient` validado en macOS. **Salvedad:** en macOS el backend es software (relleno por CPU); conectarlo a la GPU requiere reclamar la RX 580 desde macOS, que sigue prohibido hasta tener recuperación probada.

### Pendientes que no bloquean

- **U, V y W pasaron en hardware** (tanda completa en `20261207-051234`): KCQ de usuario con fence, preservación de la TLB de VMID2 y dos KCQ concurrentes. **X pasó en hardware** (`20261207-160502`): fallo de página no residente y de protección con IV, limpieza y recuperación. **Y pasó en hardware** (`20261207-181657`): soft reset del SDMA colgado en 11 ms y reset del bus con arranque completo en 286 ms.
- Backend GPU del `IOUserClient`: SDMA/KCQ reales detrás del mismo ABI, cuando macOS pueda reclamar la RX 580 con recuperación probada (etapa [Y](#etapa-y--recuperar-un-motor-colgado-validada-en-hardware), más una pantalla alternativa).
- Falta el desalojo de colas de usuario ante un fallo (KFD `kfd_evict_process_device`); X lo demuestra con SDMA.

En el CachyOS live, la tanda completa es `sudo bash polaris-linux.sh --fase5-completa`: activa P/Q/R/S como controles, luego V, T, U, W y X en la misma sesión VFIO. También existen `--tlb`, `--vmid-sweep`, `--kcq`, `--kcq2` y `--fallos` por separado, y `--recuperar` (Y) va siempre aparte porque resetea la tarjeta; `--diag-w` captura el CP y las ranuras HQD si W hace timeout. El revisor exige `gfx-P/Q/R/S/T/U: OK` cuando se pidió la tanda; ausencia del resumen, `SALTADO` o `EMPEZADA` son fallo. Para repetir solo el control P: `sudo bash polaris-linux.sh --vmid1`. Para leer cualquier resultado en macOS: `cd ~/Proyectos/PolarisPro && bash scripts/revisar-linux.sh`. Estas opciones no se mezclan con cargas ni `--shader-probe`.
