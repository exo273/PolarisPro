# Fase 8: admisión offline de un kernel compilado con MSL 4.0

La sonda de traducción existente es el control positivo. Este programa añade `-std=metal4.0` explícito y comprueba, con el CLI real de `steelbrain/metal2vulkan` (`d7c5030cf2ebe4794d7955c94d211b5971faf8f4`), que **cada** feature obligatoria se exige por separado. Usa `research/shaders/increment.metal`, la misma entrada de la sonda anterior.

```sh
cd ~/Proyectos/PolarisPro && python3 -B research/lifecycle-validation/msl4_profile_gate.py /ruta/al/checkout/metal2vulkan
```

Requisitos locales: Python 3, `xcrun metal` con soporte de `-std=metal4.0`, `xcrun metallib`, `spirv-val` en `PATH` y el CLI ya compilado en `target/debug/metal2vulkan` dentro del checkout indicado. El CLI se verificó con `cargo +nightly build --offline --locked -p metal2vulkan --features cli` en ese checkout. El programa usa un directorio temporal nuevo y lo elimina al salir; no guarda SPIR-V ni perfiles alterados en el repositorio.

| Perfil de entrada al traductor | AIR | metallib |
|---|---|---|
| Lavapipe x86_64 upstream sin cambios | SPIR-V válido para Vulkan 1.3 | Idéntico a AIR |
| Solo `bufferDeviceAddress=false` | Sale 2, `IdentityDomains`, sin SPIR-V | Igual |
| Solo `shaderInt64=false` | Sale 2, `IdentityDomains`, sin SPIR-V | Igual |

Resultado en macOS x86_64, Apple metal `32023.883`, SPIRV-Tools `2026.4`: ambos binarios SPIR-V dieron SHA-256 `c2159fb34e6b4ee0e8db6e050a0727febd2976dec4273529e04ac1b04ad73080`. Las pruebas de integración (`M2V_CHECKOUT=/ruta/al/checkout python3 -B research/lifecycle-validation/test_msl4_profile_gate.py -v`) verifican los resultados anteriores y el rechazo de una revisión no admitida.

**Ejecución adicional:** ejecutar `scripts/metal2vulkan-smoke.sh` con `--msl4` y pasar su directorio de artefactos al [arnés Vulkan de CPU](../shaders/run-increment.md). En lavapipe, AIR y metallib dieron 64/64 incrementos cada uno, desbordamiento a cero y ocho centinelas intactos. Los controles sin dispatch fallaron como se esperaba. Evidencia: `target/metal2vulkan-run/run.svArjf/serial.log`.

**Límite:** `increment` no usa funciones exclusivas de MSL 4. El ensayo prueba compilación en ese modo y ejecución por software, no `MTL4Compiler`, TensorOps, RADV ni RX 580. Fases 9 y 10 sin validar.
