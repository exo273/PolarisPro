# Fase 5: memoria por proceso y sparse

**Estado:** en desarrollo. La corrida de hardware `20261206-011555` pasó A–L, DMA y **P** en una RX 580: el IB SDMA de VMID1 escribió en la página host fijada, con guarda intacta, fences de control y cero fallos VM. La corrida anterior `20261206-004743` falló porque P se ejecutó sin PCI Bus Master; la corrección se validó en la corrida nueva. Esto demuestra una página y un IB, **no** el criterio completo de memoria por proceso/sparse. Las etapas Q/R ya integran buffers reales y remapeo en el banco VFIO, pero solo pasan en simulación: falta validarlas en la RX 580. Aislamiento con VMID 2–15, colas KCQ e `IOUserClient` siguen pendientes.

## Etapa P — VMID1: una página de host desde un IB SDMA

El crate portable `polaris-pro-core::vm` (`no_std`) genera un directorio de 256 KiB y tablas de 8 KiB para el espacio de 128 GiB visto en el `dmesg` de esta RX 580 (`vm size is 128 GB, 2 levels, block size is 10-bit`). Cada tabla cubre 4 MiB de direcciones virtuales; el directorio y las PTE tienen direcciones físicas de 40 bits. El código comprueba alineación, rango, solapamiento y capacidad antes de modificar las salidas. Hay pruebas de aislamiento entre dos VMID, permisos, mapeo/desmapeo y ventanas de 64 KiB.

En Linux VFIO, `--vmid1` ejecuta la etapa P **después de K** y en el mismo `polaris-post --real` para evitar el reset de VFIO. Reserva en VRAM el directorio, una tabla, página dummy e IB, sin invadir las zonas de las etapas anteriores. Programa `VM_CONTEXT1_CNTL` con profundidad 1 y tamaño de bloque 10 bits, instala la base del directorio para VMID1, deja la apertura de identidad sin rango efectivo e invalida su TLB, igual que `gmc_v8_0_gart_enable`. El anillo de SDMA0 (VMID0) envía `INDIRECT` con VMID1; el IB hace `WRITE_LINEAR` a VA `0x1_0000_0000`, que la PTE traduce a una página de usuario fijada por VFIO en IOVA `0x4010_0000`. El fence del anillo se dirige por GART/VMID0 a otra palabra de esa misma página host, de modo que el sondeo posterior no necesita leer VRAM si VMID1 falla. Exige firma `0xDEADBEEF`, guarda intacta, fence `0x51` y anillo drenado, sin estado de fallo VM1. En éxito y fallo detiene SDMA, apaga el contexto VM1 e invalida la TLB. Si falla la ejecución, retiene la página host hasta cerrar VFIO para evitar que un unmap pendiente de DMA deje la corrida sin resumen; aún falta confirmar en hardware la recuperación segura. El resultado será `gfx-P: OK|FALLA|SALTADO` en `gfx-resumen.txt`; `EMPEZADA` se sincroniza antes de tocar la GPU.

**Resultado real (CachyOS VFIO, `20261206-011555`):** `gfx-P: OK`. El host registró firma `0xdeadbeef`, guarda `0xcafedead`, fence anterior `0x50` y posterior `0x51`; RPTR=WPTR=`0x80`, fallo VMID1 `0x0`, dirección/cliente `0x0`. `post-real: OK`, `fin: reinicio` y `revisar-linux.sh` reportó 0 diferencias. Evidencia: `resultados/20261206-011555/post-real/0000-02-00.0/gfx.txt`, `gfx-resumen.txt`, `post-real-pasos.txt` y `resumen.txt` en el USB Ventoy. La PTE tradujo hacia IOVA `0x4010_0000`; la VA de destino fue `0x1_0000_0000`.

**Advertencia:** `AMDGPU_PTE_PRT` (bit 51) figura reservado en GMC8/VI según `gmc_v8_0.c`. No afirmar que una página no residente devuelve ceros. Por ahora el mapeo sparse equivale a PTE inválida: mapear/desmapear en caliente requiere invalidar TLB y definir cómo responderá el driver a accesos no residentes, con pruebas en hardware.

## Etapas Q/R — buffers reales y remapeo sparse (pendientes de hardware)

`--fase5` ejecuta P como control y luego Q/R con Bus Master encendido durante las tres. **Todavía no hay una corrida de hardware de Q/R.**

- **Q:** reserva dos buffers de 64 KiB con `BufferPool`. Un IB SDMA de VMID1 copia 64 KiB desde memoria de usuario fijada a la primera reserva de VRAM y los copia de vuelta a otra ventana de usuario. Se comparan los 16 384 dwords de ida y vuelta y el origen, no solo el fence.
- **R:** pone a cero las 16 PTE de la primera ventana, vacía HDP y escribe el bit de VMID1 en `VM_INVALIDATE_REQUEST`, como `gmc_v8_0_flush_gpu_tlb`. Después mapea la misma VA a la segunda reserva, invalida otra vez y lee su patrón distinto mediante SDMA. Exige que el primer buffer y una guarda de VRAM permanezcan intactos y que no haya fallo VM.

El banco simulado ejecuta todos los paquetes del IB y conserva traducciones en TLB hasta la invalidación. Hay un control negativo que demuestra que R falla si se ignora la invalidación. No se accede deliberadamente a una PTE inválida: la recuperación de ese fallo todavía no está implementada.

En el CachyOS live: `sudo bash polaris-linux.sh --fase5`. Deben quedar `gfx-P: OK`, `gfx-Q: OK` y `gfx-R: OK`; `scripts/revisar-linux.sh` exige las tres. `--fase5` no se combina con cargas ni shaders.

## Gestor portátil de buffers (preparación offline)

`polaris-pro-core::buffer::BufferPool` no usa `alloc`: reserva ventanas de VRAM en bloques de 64 KiB con first-fit, handles con generación para rechazar referencias caducadas y contador de operaciones en vuelo. No recicla un rango mientras una operación lo retenga. Las pruebas verifican huecos, fragmentación, saturación, desbordamientos y una secuencia de mapear/desmapear/remapear una ventana virtual de 64 KiB con las PTE de `vm`. Esa secuencia **solo traduce en CPU**: el gestor todavía no programa hardware, no implementa residencia ni garantiza qué devuelve un acceso a páginas inválidas.

### Pendiente antes de cerrar la fase

- Validar Q/R en la RX 580 y revisar fences, patrones, guardas y estado VM.
- Verificar aislamiento entre procesos/VMID y añadir VMID 2-15.
- Colas KCQ y `IOUserClient` para macOS. El criterio de `plan.md` sigue abierto.

Para repetir solo el control P: `sudo bash polaris-linux.sh --vmid1`. Para leer cualquier resultado en macOS: `cd ~/Proyectos/PolarisPro && bash scripts/revisar-linux.sh`. Ni `--vmid1` ni `--fase5` se mezclan con cargas ni `--shader-probe`.
