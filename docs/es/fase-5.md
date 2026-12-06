# Fase 5: memoria por proceso y sparse

**Estado:** en desarrollo. La corrida `20261206-004743` pasó A–L, K y DMA, pero **P falló en hardware**: el anillo SDMA0 avanzó hasta RPTR=WPTR=0x80 sin escribir en host ni el fence de control VMID0. En esa corrida F/G había restaurado PCI COMMAND sin Bus Master antes de P; la siguiente versión vuelve a habilitarlo durante P y restaura su valor al salir. Es una corrección pendiente de validar en la RX 580, no un pase de fase. Hay un gestor portátil de buffers VRAM probado solo en CPU; buffers reales, sparse e `IOUserClient` siguen pendientes.

## Etapa P — VMID1: una página de host desde un IB SDMA

El crate portable `polaris-pro-core::vm` (`no_std`) genera un directorio de 256 KiB y tablas de 8 KiB para el espacio de 128 GiB visto en el `dmesg` de esta RX 580 (`vm size is 128 GB, 2 levels, block size is 10-bit`). Cada tabla cubre 4 MiB de direcciones virtuales; el directorio y las PTE tienen direcciones físicas de 40 bits. El código comprueba alineación, rango, solapamiento y capacidad antes de modificar las salidas. Hay pruebas de aislamiento entre dos VMID, permisos, mapeo/desmapeo y ventanas de 64 KiB.

En Linux VFIO, `--vmid1` ejecuta la etapa P **después de K** y en el mismo `polaris-post --real` para evitar el reset de VFIO. Reserva en VRAM el directorio, una tabla, página dummy e IB, sin invadir las zonas de las etapas anteriores. Programa `VM_CONTEXT1_CNTL` con profundidad 1 y tamaño de bloque 10 bits, instala la base del directorio para VMID1, deja la apertura de identidad sin rango efectivo e invalida su TLB, igual que `gmc_v8_0_gart_enable`. El anillo de SDMA0 (VMID0) envía `INDIRECT` con VMID1; el IB hace `WRITE_LINEAR` a VA `0x1_0000_0000`, que la PTE traduce a una página de usuario fijada por VFIO en IOVA `0x4010_0000`. El fence del anillo se dirige por GART/VMID0 a otra palabra de esa misma página host, de modo que el sondeo posterior no necesita leer VRAM si VMID1 falla. Exige firma `0xDEADBEEF`, guarda intacta, fence `0x51` y anillo drenado, sin estado de fallo VM1. En éxito y fallo detiene SDMA, apaga el contexto VM1 e invalida la TLB. Si falla la ejecución, retiene la página host hasta cerrar VFIO para evitar que un unmap pendiente de DMA deje la corrida sin resumen; aún falta confirmar en hardware la recuperación segura. El resultado será `gfx-P: OK|FALLA|SALTADO` en `gfx-resumen.txt`; `EMPEZADA` se sincroniza antes de tocar la GPU.

**Advertencia:** `AMDGPU_PTE_PRT` (bit 51) figura reservado en GMC8/VI según `gmc_v8_0.c`. No afirmar que una página no residente devuelve ceros. Por ahora el mapeo sparse equivale a PTE inválida: mapear/desmapear en caliente requiere invalidar TLB y definir cómo responderá el driver a accesos no residentes, con pruebas en hardware.

## Gestor portátil de buffers (preparación offline)

`polaris-pro-core::buffer::BufferPool` no usa `alloc`: reserva ventanas de VRAM en bloques de 64 KiB con first-fit, handles con generación para rechazar referencias caducadas y contador de operaciones en vuelo. No recicla un rango mientras una operación lo retenga. Las pruebas verifican huecos, fragmentación, saturación, desbordamientos y una secuencia de mapear/desmapear/remapear una ventana virtual de 64 KiB con las PTE de `vm`. Esa secuencia **solo traduce en CPU**: el gestor todavía no programa hardware, no implementa residencia ni garantiza qué devuelve un acceso a páginas inválidas.

### Pendiente antes de cerrar la fase

- Ejecutar P en la RX 580; diagnosticar registros y fallos de VM si el IB no escribe.
- Integrar el gestor de buffers con VRAM real y transferencias bidireccionales verificadas desde espacio de usuario.
- Prueba de remapeo/desmapeo de 64 KiB con invalidez de TLB y acceso real (no solo cálculo de PTE).
- VMID 2-15, colas KCQ y `IOUserClient` para macOS. El criterio de `plan.md` sigue abierto.

En el CachyOS live (USB, una sola corrida): `sudo bash polaris-linux.sh --vmid1`. Para leer los resultados en macOS: `cd ~/Proyectos/PolarisPro && bash scripts/revisar-linux.sh`. `--vmid1` no se mezcla con cargas ni con `--shader-probe` hasta validar la traducción en hardware.
