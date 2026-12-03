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
- Resto de cada nivel de sclk: voltaje mínimo (tabla de dependencia y voltajes de fuga),
  histéresis, nivel PCIe, deep sleep.
- Niveles de memoria, enlace PCIe, ACPI, ULV, tabla de ventilador y de temporización.
