# Fase 7: ejecución de `increment` en Vulkan por software

El arnés ejecuta los dos SPIR-V generados por `metal2vulkan-smoke.sh` (AIR y metallib). Comprueba que son idénticos, los valida con `spirv-val` y verifica el ABI descrito por los JSON antes de enviarlos a Vulkan. Acepta únicamente lavapipe o SwiftShader identificados por el cargador como dispositivo de CPU. También exige Vulkan 1.3, `shaderInt64` y `bufferDeviceAddress`.

La prueba usa Vulkan directamente, no `metal2vulkan-runtime`. Los push constants reproducen el ABI del shader `increment` para la revisión `d7c5030cf2ebe4794d7955c94d211b5971faf8f4`: grupos locales de un hilo, slot de buffer físico con sesgo de −2³¹, dirección de respaldo y límites. Tras `vkCmdDispatch(64, 1, 1)`, una barrera de cómputo a host y un fence preceden la lectura de los 64 `uint32_t`, ocho centinelas y la palabra de respaldo. Para cada entrada se repite con la misma validación y sin `vkCmdDispatch`: el fence llega, pero la primera palabra del rango no se incrementa y la prueba debe rechazarlo.

## Repetir

En macOS, generar los artefactos nuevos y guardar el directorio que imprime el script:

```bash
cd ~/Proyectos/PolarisPro
bash scripts/metal2vulkan-smoke.sh /ruta/al/checkout/metal2vulkan
```

En Linux, copiar el directorio de artefactos y ejecutar con Bash, Python 3, compilador C con libc de desarrollo, headers y loader Vulkan, `spirv-val` y Mesa lavapipe ya instalados (sin `sudo` para la prueba):

```bash
VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json \
  bash scripts/metal2vulkan-run-test.sh /ruta/al/directorio-de-artefactos
```

En macOS Intel, se puede usar una VM efímera sin red, disco, interfaz gráfica ni GPU. El lanzador recibe `vfkit` con el entitlement de virtualización, el kernel virtual Linux, el minirootfs de Alpine x86_64 y un directorio con los APK firmados de Alpine y sus dependencias transitivas. Para esta corrida se usaron Alpine 3.22.8, los repositorios `v3.22/main` y `v3.22/community`, y los paquetes `mesa-vulkan-swrast`, `vulkan-loader-dev`, `vulkan-headers`, `spirv-tools`, `gcc`, `musl-dev`, `bash` y `python3`. La VM instala los APK en RAM; el anfitrión no instala nada. Reúne esos insumos en un directorio local antes de ejecutar:

```bash
cd ~/Proyectos/PolarisPro
vm=/ruta/a/insumos-de-la-vm
bash scripts/metal2vulkan-run-vm.sh \
  "$vm/vfkit" "$vm/vmlinuz-virt" "$vm/root.tar.gz" "$vm/root/apks" \
  /ruta/al/directorio-de-artefactos
```

El lanzador guarda `serial.log`, `vfkit.log` y el inventario `sha256.txt` en `target/metal2vulkan-run/run.*`. Sale con error si no aparece `POLARIS_TEST_EXIT=0` en la consola del huésped, aunque `vfkit` cierre correctamente.

## Resultado observado

| Entorno | Ejecución | Control sin dispatch |
| --- | --- | --- |
| Alpine Linux x86_64, Mesa lavapipe 25.1.9 / LLVM 20.1.8, Vulkan 1.4.311 | AIR y metallib: 64/64 incrementos por entrada, desbordamiento a cero y centinelas intactos | Ambas entradas rechazadas por lectura incorrecta |
| SwiftShader del Android Emulator en macOS, Vulkan 1.3.0 | Rechazado antes del dispatch: no ofreció la combinación de `bufferDeviceAddress` y `shaderInt64` | No ejecutado |

Evidencia de la corrida final: `target/metal2vulkan-run/run.RnBbGs/serial.log` (`POLARIS_TEST_EXIT=0`). Esta prueba no valida el runtime de Metal2Vulkan, RADV ni ejecución en la RX 580.
