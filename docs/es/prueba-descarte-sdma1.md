# SDMA1: prueba de descarte y bloqueos para el arranque USB

[Fase 6](fase-6.md) · [English](../en/sdma1-discard-test.md)

**Estado: ensayo offline; no autorizado para ejecución física.** La EFI USB conserva el arranque de solo lectura. No hay selector de reset en el kext. `lab-preflight.sh` solo valida evidencia archivada; no ejecuta preflight ni prueba el descarte. No reinstalar ni reiniciar solo para repetirlo.

## Qué prueba el simulador

- En la subventana de VRAM se usan palabras distintas para una marca previa, una condición de espera, una marca posterior y un centinela. La fence tiene una ubicación separada en el área de writeback; no se usa memoria del host.
- La marca previa y RPTR muestran que el motor simulado llegó a la espera. La marca posterior y la fence aún no se escribieron. Sin reset, abrir la condición y reactivar el anillo sí las escribe. Con reset, no aparecen y el centinela queda intacto **antes** de reconstruir el anillo. Otra prueba verifica un envío nuevo con datos y fence distintos después de reconstruirlo.
- El modelo detiene el avance en `POLL_REGMEM` hasta que se cumple su condición. No modela los tiempos ni el agotamiento de reintentos del silicio. En hardware se debe demostrar que sigue bloqueado cuando se inicia la prueba de reset; un poll que venció por sí solo invalida el resultado.

## Espera sin BAR: validación offline

`sdma1_wait::wait_host_fence` comprueba una secuencia no nula en RAM de CPU con un plazo de reloj monotónico. Los controles cubren fence ausente, llegada a tiempo y rechazo al alcanzarse el plazo. No se conectó al kext: falta demostrar un mapeo DMA coherente y aislado para la RX 580 en macOS. La prueba existente sigue usando BAR0; tampoco se presume que una fence confirme el cese de DMA. No habilitar escrituras.

## Protocolo de aceptación para una futura corrida física

1. **Antes de arrancar:** revisar el binario específico del ensayo, verificar firma, UUID y dependencia del kext, y preparar SSH y el EFI interno como respaldo. El arranque debe ser desde la USB OPENCORE. El ensayo no debe ejecutar reset de bus ni usar paquetes o direcciones aportados por usuarios. No habilitar ningún permiso de escritura hasta terminar la revisión de contención.
2. **Antes del reset:** guardar captura y preflight; comprobar propietario PCI y estado de energía. Confirmar que la marca previa se escribió, que el anillo llegó a la espera, y que la marca posterior, la fence y los centinelas siguen como se sembraron. Si falta evidencia, abortar sin rearmar ni afirmar descarte.
3. **Después del reset local:** con el enlace operativo, verificar el estado de SDMA1 y que la operación no cambió el estado observado de SDMA0. Comprobar la marca posterior, fence y centinelas **antes** de sustituir el anillo. Tras una reinicialización controlada, exigir una fence nueva y datos correctos. Estos resultados prueban el descarte y la recuperación del ensayo, no la seguridad de un traspaso forzado por IOKit.
4. **Si el enlace no responde:** no escalar automáticamente a lecturas de confirmación ni a un reset de bus. No declarar que cesó el DMA ni reutilizar la ventana. El plazo actual solo rige si las transacciones a BAR0 retornan. SSH y el EFI de respaldo ayudan a recuperar el equipo, no aíslan el DMA.

La RX 580 no anuncia FLR y comparte puente con `HDAU@0,1`. Para habilitar el ensayo aún falta una ruta de fallo que no dependa de lecturas PCIe potencialmente bloqueadas, y una forma de preservar la reserva o confirmar cese/aislamiento antes de cualquier traspaso del dispositivo.
