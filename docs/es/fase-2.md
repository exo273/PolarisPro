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
- **Módulo de VRAM montado.** No sale de la ROM. La VBIOS deja su índice en
  `BIOS_SCRATCH_4[23:16]` al hacer el POST (`polaris10_get_memory_modile_index` en Linux).
  `VramInfo::installed` lo usa; el valor del registro se lee en Linux (abajo).
- **Canales de VRAM.** `ucChannelNum` y `ucChannelWidth` valen 3 y 5. Eso cuadra con
  log2(8 canales) y log2(32 bits), un bus de 256 bits. `atombios.h` no documenta esa
  codificación, así que se guardan como valores crudos.
- **Voltajes `0xff01..`.** Son IDs de fuga (EVV). Los resuelve el SMU en tiempo de
  ejecución, no la ROM.

Las pruebas con la ROM real (`tests/rx580_nitro.rs`) se saltan si no está el volcado o si
es de otra tarjeta.

## Pruebas en Linux (para cualquier Polaris)

La misma ROM sirve a tarjetas con distinta memoria, y cada modelo (RX 460–590, WX, 540/550)
trae su propia ROM. Por eso las pruebas en Linux **no traen valores fijos**: cada chequeo
compara la ROM de esa tarjeta con lo que amdgpu dice de esa misma tarjeta.

1. Arrancar un Linux live (por ejemplo desde el USB Ventoy) con `amdgpu` cargado.
2. Recoger, como root: `sudo bash polaris-linux.sh` (ver [fase 3](fase-3.md)). En `collect/` crea un directorio por cada
   Polaris que encuentre (IDs de Polaris10/11/12 y VegaM de `amdgpu_drv.c`). Solo lee; lo
   único que escribe es el interruptor sysfs `rom`.
3. En el Mac: `cargo run -p polaris-atombios --example linux-compare -- <dir-tarjeta> [rom-del-mac]`.

| Chequeo | ROM | Linux |
|---|---|---|
| Subsistema | cabecera ATOM | PCI |
| ROM | volcado de IOKit (opcional) | sysfs `rom` |
| PowerPlay | bytes de la tabla | `pp_table` |
| Niveles de núcleo y memoria | dependencias SCLK/MCLK | `pp_dpm_sclk`, `pp_dpm_mclk` |
| Módulo de VRAM | módulo `BIOS_SCRATCH_4[23:16]` | registro leído por debugfs |
| Tipo de memoria | `ucMemoryType` del módulo | `MC_SEQ_MISC0[31:28]` |
| Tamaño de VRAM | `usMemorySize` del módulo | `mem_info_vram_total` |
| Fabricante | `ucMemoryVenderID` | `mem_info_vram_vendor`, si existe |
| Conectores | `Object_Header` | `/sys/class/drm/cardN-*` |

### Resultado en la Nitro+ RX 580 (CachyOS live, kernel 7.3.5, 2026-12-02)

Los 9 chequeos pasan (el de fabricante se salta: amdgpu no lo expone en Polaris).
`BIOS_SCRATCH_4 = 0x00020000` → módulo 2: **Hynix `H5GQ8H24MJR`**, GDDR5, igual que
`MC_SEQ_MISC0 = 0x506076b2`. La ROM de Linux (118 784 bytes) coincide con la de IOKit en
sus primeros 65 536 bytes.

Falta probar otras Polaris (otro modelo u otra memoria). El comparador no cambia.

Cosas que pueden cambiar entre Polaris y que el lector rechaza con
`Error::UnsupportedRevision` en vez de adivinar: otra revisión de `VRAM_Info` o de sus
módulos (2.2/V8 aquí), de PowerPlay (7.x) o de `Object_Header` (1.3).
