# Fase 5: memoria por proceso y sparse

**Estado:** en desarrollo. En una RX 580 ya pasaron **P, Q, R y S en hardware**: una página host bajo VMID1 (`20261206-011555`), copias bidireccionales de 64 KiB y remapeo sparse (`20261206-023337`), y aislamiento de direcciones/datos entre VMID1 y VMID2 con remap selectivo (`20261206-032538`). S verificó 131 072 dwords, cuatro pares de fences, las 16 PTE del buffer de VMID2 y ausencia de fallo VM. **T (VMID 1–15) y U (KCQ de usuario) ya están implementadas y pasan en simulación, pero aún no en hardware.** La preservación de la TLB de VMID2, la ruta de fallo y la recuperación de páginas no residentes tampoco están demostradas. El `IOUserClient` de macOS sigue bloqueado y la fase no se cierra.

## Etapa P — VMID1: una página de host desde un IB SDMA

El crate portable `polaris-pro-core::vm` (`no_std`) genera un directorio de 256 KiB y tablas de 8 KiB para el espacio de 128 GiB visto en el `dmesg` de esta RX 580 (`vm size is 128 GB, 2 levels, block size is 10-bit`). Cada tabla cubre 4 MiB de direcciones virtuales; el directorio y las PTE tienen direcciones físicas de 40 bits. El código comprueba alineación, rango, solapamiento y capacidad antes de modificar las salidas. Hay pruebas de aislamiento entre dos VMID, permisos, mapeo/desmapeo y ventanas de 64 KiB.

En Linux VFIO, `--vmid1` ejecuta la etapa P **después de K** y en el mismo `polaris-post --real` para evitar el reset de VFIO. Reserva en VRAM el directorio, una tabla, página dummy e IB, sin invadir las zonas de las etapas anteriores. Programa `VM_CONTEXT1_CNTL` con profundidad 1 y tamaño de bloque 10 bits, instala la base del directorio para VMID1, deja la apertura de identidad sin rango efectivo e invalida su TLB, igual que `gmc_v8_0_gart_enable`. El anillo de SDMA0 (VMID0) envía `INDIRECT` con VMID1; el IB hace `WRITE_LINEAR` a VA `0x1_0000_0000`, que la PTE traduce a una página de usuario fijada por VFIO en IOVA `0x4010_0000`. El fence del anillo se dirige por GART/VMID0 a otra palabra de esa misma página host, de modo que el sondeo posterior no necesita leer VRAM si VMID1 falla. Exige firma `0xDEADBEEF`, guarda intacta, fence `0x51` y anillo drenado, sin estado de fallo VM1. En éxito y fallo detiene SDMA, apaga el contexto VM1 e invalida la TLB. Si falla la ejecución, retiene la página host hasta cerrar VFIO para evitar que un unmap pendiente de DMA deje la corrida sin resumen; aún falta confirmar en hardware la recuperación segura. El resultado será `gfx-P: OK|FALLA|SALTADO` en `gfx-resumen.txt`; `EMPEZADA` se sincroniza antes de tocar la GPU.

**Resultado real (CachyOS VFIO, `20261206-011555`):** `gfx-P: OK`. El host registró firma `0xdeadbeef`, guarda `0xcafedead`, fence anterior `0x50` y posterior `0x51`; RPTR=WPTR=`0x80`, fallo VMID1 `0x0`, dirección/cliente `0x0`. `post-real: OK`, `fin: reinicio` y `revisar-linux.sh` reportó 0 diferencias. Evidencia: `resultados/20261206-011555/post-real/0000-02-00.0/gfx.txt`, `gfx-resumen.txt`, `post-real-pasos.txt` y `resumen.txt` en el USB Ventoy. La PTE tradujo hacia IOVA `0x4010_0000`; la VA de destino fue `0x1_0000_0000`.

**Advertencia:** `AMDGPU_PTE_PRT` (bit 51) figura reservado en GMC8/VI según `gmc_v8_0.c`. No afirmar que una página no residente devuelve ceros. Por ahora el mapeo sparse equivale a PTE inválida: mapear/desmapear en caliente requiere invalidar TLB y definir cómo responderá el driver a accesos no residentes, con pruebas en hardware.

## Etapas Q/R — buffers reales y remapeo sparse (validadas en hardware)

`--fase5` ejecuta P como control y luego Q/R con Bus Master encendido durante las tres.

- **Q:** reserva dos buffers de 64 KiB con `BufferPool`. Un IB SDMA de VMID1 copia 64 KiB desde memoria de usuario fijada a la primera reserva de VRAM y los copia de vuelta a otra ventana de usuario. Se comparan los 16 384 dwords de ida y vuelta y el origen, no solo el fence.
- **R:** pone a cero las 16 PTE de la primera ventana, vacía HDP y escribe el bit de VMID1 en `VM_INVALIDATE_REQUEST`, como `gmc_v8_0_flush_gpu_tlb`. Después mapea la misma VA a la segunda reserva, invalida otra vez y lee su patrón distinto mediante SDMA. Exige que el primer buffer y una guarda de VRAM permanezcan intactos y que no haya fallo VM.

El banco simulado ejecuta todos los paquetes del IB y conserva traducciones en TLB hasta la invalidación. Hay un control negativo que demuestra que R falla si se ignora la invalidación. No se accede deliberadamente a una PTE inválida: la recuperación de ese fallo todavía no está implementada.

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

## Etapa T — barrido VMID 1–15 (implementada; pendiente en hardware)

`vmid_sweep.rs` reutiliza la sonda SDMA de P para los quince contextos de GMC8. Cada VMID recibe PD/PT/scratch e IB propios y una página host distinta. `INDIRECT` lleva el VMID de la VM, no el valor fijo 1 que tenía la primera sonda. Después de cada iteración se comprueban las quince páginas: las anteriores conservan su firma, las pendientes su guarda. Son 225 comprobaciones cruzadas y la GART/contexto quedan deshabilitados al salir, también en fallo. El banco tiene pruebas de ejecución completa, páginas host duplicadas y motor detenido.

Esto prueba aislamiento de páginas y traducción en los 15 bancos; no ejecuta quince procesos simultáneos ni prueba conmutación de TLB bajo carga. Todavía no hay una corrida real de T.

## Etapa U — cola KCQ de usuario (implementada; pendiente en hardware)

`kcq.rs` crea una cola en **MEC1/pipe0/q0 con `CP_HQD_VMID = 1`**, distinta de la KIQ de J (pipe1/q0, VMID0 y scheduler KMD). El MQD se construye según `init_mqd`/`__update_mqd` de `kfd_mqd_manager_vi.c` y se carga en el orden de `kgd_hqd_load` de `amdgpu_amdkfd_gfx_v8.c` (Linux v6.12). Ring, EOP y write-back son VA de la VM; la PTE del anillo lleva `EXECUTABLE` para el fetch PM4, mientras EOP/WB/datos quedan solo RW. La salida es una página host mapeada por esa VM. Como el GTT que reserva KFD, el MQD queda en VRAM direccionada por MC/VMID0 (`CP_MQD_CONTROL.VMID=0`), no en una VA que solo existe en VMID1. El campo `DOORBELL_OFFSET` lleva el índice 4; el acceso BAR2 correspondiente está en el byte 16. No se escribe `RLC_CP_SCHEDULERS`.

El paquete de usuario ejecuta `WRITE_DATA` y `RELEASE_MEM` a esa página host. U exige ambos valores, guardas intactas, RPTR y reporte de RPTR en 32, `HQD_ERROR=0` y ausencia de fallo VM. Si no llega el fence, espera solo memoria host y hace teardown con estado previamente guardado, sin nuevas lecturas MMIO. Un dequeue que no completa es fallo y conserva el mapeo host. Ocho pruebas cubren ejecución, dominio del MQD, índice de doorbell, firmware ausente, cola ocupada, ejecución ausente, fence sin escritura y dequeue incompleto. El banco traduce ring, salida y fence mediante la página de la VM y enruta el doorbell por índice. Esto no es un `IOUserClient` ni un API de múltiples colas; aún no hay resultado en hardware.

### Pendiente antes de cerrar la fase

- Ejecutar `--fase5-completa` para validar P/Q/R/S, T y U en la RX 580. T no demuestra procesos simultáneos; U no demuestra aún varias colas concurrentes.
- Implementar `IOUserClient` para macOS y una política de recuperación ante páginas no residentes. El kext de laboratorio actual documenta que las clases IOKit no ligan con `ld -kext` en Tahoe; no se sustituye eso por una declaración de completitud.
- La preservación de TLB de VMID2 y la recuperación de fallos siguen sin demostrarse. El criterio de `plan.md` permanece abierto.

En el CachyOS live, la tanda completa es `sudo bash polaris-linux.sh --fase5-completa`: activa P/Q/R/S como controles, luego T y U en la misma sesión VFIO. También existen `--vmid-sweep` y `--kcq` por separado. El revisor exige `gfx-P/Q/R/S/T/U: OK` cuando se pidió la tanda; ausencia del resumen, `SALTADO` o `EMPEZADA` son fallo. Para repetir solo el control P: `sudo bash polaris-linux.sh --vmid1`. Para leer cualquier resultado en macOS: `cd ~/Proyectos/PolarisPro && bash scripts/revisar-linux.sh`. Estas opciones no se mezclan con cargas ni `--shader-probe`.
