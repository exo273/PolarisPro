# Fase 2: registros y VBIOS

[Hoja de ruta](hoja-de-ruta.md) · [Plan técnico](plan.md)

Todo en esta fase es de solo lectura: no toca la GPU.

## Registros (`crates/polaris-regs`, generados por `crates/regs-gen`)

`regs-gen` lee los headers `asic_reg` de Linux y escribe un módulo Rust por bloque IP.
Cada archivo conserva el aviso MIT de AMD.

| Bloque | `mm` | `ix` | Campos | Notas |
|---|---|---|---|---|
| `gfx_8_0` | 2633 | 167 | 10394 | |
| `gmc_8_1` | 1156 | 524 | 7827 | |
| `smu_7_1_3` | 133 | 1091 | 3031 | 2 campos sin `__SHIFT` en Linux; se deriva de la máscara |
| `dce_11_2` | 9641 | 415 | 9333 | 1 `__SHIFT` sin `_MASK`; se omite |
| `oss_3_0` | 545 | 115 | 1815 | 2 `__SHIFT` sin `_MASK`; se omiten |

Las cuentas `mm` e `ix` son las mismas que las de los headers de Linux. `regs-gen`
falla si un `#define` tiene un formato que no conoce, o si los pares `_MASK`/`__SHIFT`
no cuadran. Fuente: linux `0810bd27d7bb`.

Para regenerar o comprobar:

```sh
git clone --depth 1 --filter=blob:none --sparse https://github.com/torvalds/linux.git <dir>
git -C <dir> sparse-checkout set drivers/gpu/drm/amd/include/asic_reg
cargo run -p regs-gen -- <dir> crates/polaris-regs/src           # escribe
cargo run -p regs-gen -- <dir> crates/polaris-regs/src --check   # sale con 2 si hay diferencias
```

## VBIOS (`crates/polaris-atombios`)

La ROM se vuelca desde IOKit (`ATY,bin_image`) con `python3 tools/dump-vbios.py`. Queda
en `target/vbios/polaris.rom` y no se versiona, porque es firmware de AMD y Sapphire.

Esta tarjeta: Sapphire Nitro+ RX 580 8 GB, `113-3E366DU-S4Y`, subsistema `1da2:e366`,
SHA-256 `cd3ed2e8…311ab86`.

```sh
cargo run -p polaris-atombios --example dump
```

| Tabla | Rev | Lo que se lee | Comprobado contra |
|---|---|---|---|
| PowerPlay | 7.1 | SCLK 300–1411 MHz (8 niveles, el 0 deshabilitado), MCLK 300/1000/2000 MHz, VDDC 16 entradas | `upp 0.2.4`, igual campo a campo |
| VRAM_Info | 2.2 | 3 módulos GDDR5 de 8192 MB: uno sin nombre, Samsung `K4G80325FB` y Hynix `H5GQ8H24MJR` | `VRAM,totalMB` = 8192 en IOKit |
| Object_Header | 1.3 | 2 DisplayPort, 2 HDMI, 1 DVI-D dual link | salidas físicas de la tarjeta |

Límites:

- **No hay Linux en esta máquina.** El criterio del plan era comparar con lo que muestra
  Linux. PowerPlay se comparó con `upp`, un lector independiente. VRAM y conectores se
  compararon con IOKit y con la tarjeta física. Falta cotejar con `amdgpu` en la fase 3.
- **Módulo de VRAM montado.** No sale de la ROM: el driver lo lee del strap `MC_SEQ_MISC0`.
  Se lee en la fase 3.
- **Canales de VRAM.** `ucChannelNum` y `ucChannelWidth` valen 3 y 5. Eso cuadra con
  log2(8 canales) y log2(32 bits), un bus de 256 bits. `atombios.h` no documenta esa
  codificación, así que se guardan como valores crudos.
- **Voltajes `0xff01..`.** Son IDs de fuga (EVV). Los resuelve el SMU en tiempo de
  ejecución, no la ROM.

Las pruebas con la ROM real (`tests/rx580_nitro.rs`) se saltan si no está el volcado o si
es de otra tarjeta.
