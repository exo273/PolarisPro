# Fase 4: PowerPlay

[Hoja de ruta](hoja-de-ruta.md) · [Plan técnico](plan.md) · [Fase 3](fase-3.md)

amdgpu arma la tabla de estados del SMC (`SMU74_Discrete_DpmTable`, 0x75c bytes) a
partir de la VBIOS y la copia a la RAM del SMC. La fase 4 arma esa misma tabla en Rust.
Para comprobarla no hace falta VFIO: basta con leer la tabla que dejó amdgpu.

## Cómo se compara

1. En el live, con amdgpu cargado, `polaris-smcdump` lee la cabecera del firmware del SMC
   (0x20000) y copia la zona de tablas hasta `SMC_RAM_END` (0x40000). No copia el código
   del firmware. Va en la tanda `antes` de `tools/linux-run-all.sh`.
2. En el Mac, cada parte de la tabla hecha en Rust se compara con esos bytes.

El SMC es big-endian. `amdgpu_regs_smc` devuelve cada dword tal cual; para volver al orden
de la memoria del SMC se da vuelta cada dword (`smu74::smc_bytes_from_dump`).

## Hecho sin hardware

| Parte de la tabla | Viene de | Código |
|---|---|---|
| `SclkFcwRangeTable` | `SMU_Info` v2.1 de la VBIOS | `smu74::sclk_ranges` |
| `SclkSetting` de cada nivel de sclk | tabla de comandos ComputeMemoryEnginePLL (60) | `smu74::sclk_setting` |
| Quién controla VDDCI y MVDD, tabla de VDDCI | caps de PowerPlay, `VoltageObjectInfo` v3.1 | `smu74::voltage::VoltageSetup` |
| `MinVoltage` y `MinMvdd` de cada nivel | tablas de dependencia de PowerPlay | `smu74::voltage::min_voltage` |
| `GraphicsLevel` entero (0x38 bytes) | lo anterior + perfil por defecto | `smu74::levels::graphics_level` |
| `MemoryLevel` entero (0x18 bytes) | lo anterior + perfil según el bus | `smu74::levels::memory_level` |

En la Nitro+, VDDCI va por GPIO con 4 valores (800, 850, 900 y 950 mV). MVDD no tiene
control: el cap está apagado, así que cada nivel usa el MVDD de arranque, que es 0.

| mclk | VDDC | VDDCI |
|---|---|---|
| 300 MHz | 750 mV | 800 mV |
| 1000 MHz | 800 mV | 850 mV |
| 2000 MHz | 950 mV | 950 mV |

Los niveles de sclk 1 a 7 usan IDs de fuga (0xff02 a 0xff08). amdgpu los cambia por el
voltaje que mide en cada chip con sus fusibles (EVV). Sin hardware no se puede. El ejemplo
`pp-levels` los toma del volcado del SMC y los muestra. Calcularlos desde Rust queda para
cuando haya acceso a la tarjeta por VFIO.

Algunos campos dependen del estado del sistema y no de la VBIOS: qué niveles están
activos, el deep sleep, el stutter y la histéresis del perfil de energía. `pp-levels` los
compara aparte, como "estado".

```sh
cargo run -p polaris-atombios --example pp-levels -- target/vbios/polaris.rom \
  /Volumes/Ventoy/polaris/resultados/<fecha>/smc/0000-02-00.0
```

`VRAM_WIDTH=128` cambia la histéresis de memoria para las Polaris con bus de 128 bits.

ComputeMemoryEnginePLL solo calcula: con la ROM de la Nitro+ no lee ni escribe ningún
registro. `sclk_setting` da error si alguna ROM lo hiciera. Para 1411 MHz da
`fcw_int` 56 y `fcw_frac` 0x70a3: 56,44 × 100 MHz / 4 = 1411 MHz.

La ROM trae 4 rangos de los 8 posibles; amdgpu deja el resto en cero.

```sh
cargo run -p polaris-atombios --example sclk-pll                       # solo VBIOS
cargo run -p polaris-atombios --example sclk-pll -- target/vbios/polaris.rom \
  /Volumes/Ventoy/polaris/resultados/<fecha>/smc/0000-02-00.0          # contra el SMC
```

Los offsets de la tabla salen de compilar `smu74.h` y `smu74_discrete.h` (MIT) con clang.

## Pendiente

- Correr `polaris-smcdump` en el live y comparar.
- Voltajes de fuga (EVV) desde Rust: necesita la tarjeta (VFIO).
- Niveles de enlace PCIe, ACPI, ULV, tabla de ventilador y de temporización de memoria.
