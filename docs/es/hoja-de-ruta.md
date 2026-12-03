# PolarisPro — hoja de ruta de ejecución

[Plan técnico](plan.md) · [Fase 0](fase-0.md) · [Inicio](../../README.md)

Este documento es el **orden de ejecución**. El plan técnico dice *qué* y *por qué*;
aquí va el *cuándo* y el estado real de cada paso. Última revisión: 2026-12-02.

Máquina de trabajo: X79 / Xeon E5-2650 v2 (sin AVX2) · RX 580 8 GB única · macOS Tahoe
25G342 · SIP con **Kext Signing: disabled** (permite cargar kexts sin firma de Apple) ·
toolchain: `cargo 1.100.1`, `rustc nightly 1.102`, Xcode 26.5, KDK 26.7.3, `gh` por MacPorts.

## Regla de seguridad (una sola GPU)

Ningún paso que **reclame la RX 580** se ejecuta en el kernel de esta máquina hasta tener
recuperación probada (SSH + arranque sin el kext) o una segunda Polaris. Todo lo que toque
el hardware de la GPU se prueba antes en **Linux VFIO en espacio de usuario** (un fallo mata
un proceso, no deja sin pantalla). Los kexts de laboratorio de las fases 0-1 se matchean a
`IOResources`, nunca a `pci1002,67df`.

## Estado actual (resumen)

- **Fase 0 — cerrada (2026-12-02).** Rust corrió en kernel: `abi=0x42661948 selftest=0`. Antes: `polaris-pro-core` (`no_std`) compila y pasa pruebas; el
  lab-probe enlaza el símbolo Rust en un `KEXTBUNDLE` pero **no tiene personalidad ni
  match**, así que `start()` nunca corre. Falta: un kext que **cargue, ejecute Rust en
  kernel y descargue** sin tocar la GPU. Ese es el criterio de cierre.
- **Fase 2 (bloque B) — hecha y cotejada con amdgpu en Linux** ([fase-2.md](fase-2.md)). Registros de los 5 bloques generados; PowerPlay, VRAM y conectores leídos de la ROM real.
- **Fase 1 (bloque C) — hecha**: familias Metal 3/4, objetos MTL4 falsos y traza de MPS, en un proceso de prueba.
- **Fase 3** ([fase-3.md](fase-3.md)): 3.1 hecho en hardware; 3.2 hecho en código; intérprete AtomBIOS (3.4) hecho sin hardware; plan y cabeceras de firmware y paquetes PM4/SDMA (3.5/3.6) hechos sin hardware. 3.3 (VFIO) y 3.4 (POST de la VBIOS desde Rust) hechos en hardware: todas las pruebas de Linux van juntas en `tools/polaris-linux.sh`, que corre solo y reinicia.
- **Fase 4** ([fase-4.md](fase-4.md)): empezada sin hardware. Rangos de sclk y `SclkSetting` salen de la VBIOS; se comparan con la tabla que amdgpu deja en el SMC (`polaris-smcdump`, sin VFIO).
- Fases 5-10: no empezadas (ver plan.md §7).

## Orden de ejecución

### Bloque A — cerrar Fase 0 (ahora)

| # | Paso | Criterio medible | Riesgo HW |
|---|------|------------------|-----------|
| A1 | Lab kext con personalidad `IOResources` que ejecute `start()`, llame a Rust, registre el resultado en el log del kernel y responda a `stop()`. | `kmutil load` lo carga; el log muestra la línea de Rust; `kmutil unload` lo descarga; sin panic. | Ninguno (no matchea la GPU). |
| A2 | Mover a Rust lógica no trivial (una secuencia MMIO contra un mock en memoria dentro del kext) y verificar en el binario cargado que no hay FP/SIMD ni ABI roto. | `otool`/`objdump` del binario cargado: sin SSE2 en el código Rust; `start()` sigue corriendo. | Ninguno. |
| A3 | Documentar firma ad-hoc, respaldo y rollback (arranque limpio sin el kext) como procedimiento repetible. | Doc + prueba: cargar, reiniciar, confirmar que el kext no persiste solo. | Ninguno. |

Cierre de Fase 0: A1+A2+A3 hechos y anotados en `fase-0.md`.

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

### Bloque D y siguientes — tocar la GPU (bloqueado por recuperación)

Fases 3-10 (encendido, PowerPlay, VM/sparse, RADV, plugin real, Metal 4, pantalla).
**No empiezan** hasta: (a) decisión sobre la segunda Polaris, y (b) VFIO en Linux live listo
con SSH de recuperación. Ver plan.md §7 fases 3-10.

## Decisiones que bloquean el bloque D

1. **Segunda Polaris de pruebas** (RX 560/570/580 usada): ¿se consigue? Sin ella, cada
   prueba que tome el hardware exige arrancar Linux live y preparar recuperación cada vez.
2. **Traductor de shaders:** propio en Rust (recomendado por licencia) vs metal2vulkan
   (más rápido pero LGPL). No bloquea A/B/C.
3. **Prioridad:** Metal 3 completo antes de Metal 4, o API Metal 4 temprana con funciones
   emuladas después.
