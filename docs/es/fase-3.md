# Fase 3: encender la GPU desde Rust

[Hoja de ruta](hoja-de-ruta.md) · [Plan técnico](plan.md)

Hay una sola RX 580, que también maneja la pantalla. Por eso la fase avanza por pasos, del
menos al más riesgoso. Todo corre en un Linux live (CachyOS desde el USB Ventoy), nunca
en macOS. Un error ahí cierra un proceso o, en el peor caso, obliga a reiniciar.

| Paso | Qué hace | amdgpu | Pantalla | Riesgo |
|---|---|---|---|---|
| 3.1 | Rust lee registros reales por el BAR de MMIO, solo lectura | cargado | sigue | casi nulo |
| 3.2 | Lecturas indirectas (SMC, PCIE), hechas por amdgpu | cargado | sigue | casi nulo |
| 3.3 | Pasar la GPU a VFIO y leer desde ahí | descargado | **se apaga** | bajo; hace falta SSH |
| 3.4 | Intérprete AtomBIOS y POST de la tarjeta | descargado | apagada | medio: puede colgar la GPU (se recupera reiniciando) |
| 3.5 | GMC 8.1, IH, firmware del SMU, CP GFX8, SDMA3 | descargado | apagada | medio |
| 3.6 | `WRITE_DATA` + fence por GFX y por SDMA, con interrupción | descargado | apagada | medio: criterio de la fase |

Desde el paso 3.3 la pantalla se apaga, porque amdgpu suelta la única GPU. Para seguir
hace falta entrar por SSH desde otro equipo o desde el teléfono.

## 3.1: lectura MMIO desde Rust

`crates/polaris-linux` compila en el Mac un binario estático para Linux,
`polaris-mmio`. Ese binario hace esto:

1. Busca las Polaris con los mismos IDs que `tools/linux-collect.sh`.
2. Mapea `resource5`, el BAR de registros (256 KiB), **solo lectura**.
3. Lee una lista fija de registros de estado con el `RegisterWindow` de
   `polaris-pro-core` y los offsets de `polaris-regs`.
4. Lee los mismos registros por `debugfs/dri/N/amdgpu_regs`, es decir, por amdgpu, y
   compara.

Son registros de estado, sin efectos al leerlos: GRBM, SRBM, CP, RLC, SDMA, GMC y BIF.

Criterio: los registros estables (memoria, straps, configuración) dan **igual** por
Rust y por amdgpu. Los de estado pueden cambiar entre dos lecturas.

### Resultado (CachyOS live, RX 580 Nitro+, 2026-12-02): hecho

`0 problema(s)`. Los 8 registros estables dan igual por Rust y por amdgpu:

| Registro | Valor |
|---|---|
| `MC_SEQ_MISC0` | `0x506076b2` (GDDR5) |
| `MC_ARB_RAMCFG` | `0x000060a2` |
| `MC_SHARED_CHMAP` | `0x00433210` |
| `MC_VM_FB_LOCATION` | `0xf5fff400` |
| `CONFIG_MEMSIZE` | `0x00002000` (8192 MB) |
| `BIOS_SCRATCH_4` | `0x00020000` (módulo 2, Hynix) |
| `GB_ADDR_CONFIG` | `0x22011003` |
| `CC_DRM_ID_STRAPS` | `0x17e67df1` |

De los 8 de estado, 7 dieron igual. `SRBM_STATUS` cambió entre las dos lecturas
(`0x20000a40` contra `0x20000040`), cosa normal mientras amdgpu trabaja.

Con esto, Rust lee registros reales de la GPU con los offsets generados de Linux.

## 3.2: registros indirectos (SMC y PCIE)

Los registros del SMC y del puerto PCIe se leen de forma indirecta: se escribe la
dirección en un registro índice y se lee el dato. amdgpu usa los mismos pares
(`SMC_IND_INDEX_11`/`DATA_11`, `PCIE_INDEX`/`PCIE_DATA`) y los protege con un bloqueo.

Si Rust escribiera el índice con amdgpu cargado, los dos se pisarían sin coordinarse. Por
eso, en este paso:

- `polaris-pro-core` trae el acceso indirecto (`Indirect`), probado con un MMIO de
  prueba. Se usa en el hardware en la fase 3.3, cuando amdgpu ya no esté.
- `polaris-mmio` lee los registros por `amdgpu_regs_smc` y `amdgpu_regs_pcie`: amdgpu
  hace el acceso con su bloqueo. Rust los decodifica con `polaris-regs` y los compara con
  otras vías del kernel.

| Registro | Se compara con | Criterio |
|---|---|---|
| `CG_MULT_THERMAL_STATUS.CTF_TEMP` | `hwmon/temp1_input` | ±3 °C (cambia) |
| `PCIE_LC_SPEED_CNTL.LC_CURRENT_DATA_RATE` | `current_link_speed` | igual |
| SMC 0x20014 (`SMU7_Firmware_Header.Version`) | `amdgpu_firmware_info` | informativo |
| `SMC_PC_C` | — | informativo (cambia) |

`PCIE_LC_LINK_WIDTH_CNTL` (0x100100a2) no se puede leer por debugfs: amdgpu exige
direcciones múltiplo de 4.

**Estado:** código hecho, prueba en el hardware pendiente. Las pruebas en Linux se juntan
y se corren todas juntas cuando haga falta el hardware (paso 3.3 en adelante).

## 3.4 (parte sin hardware): intérprete AtomBIOS

`polaris-atombios::atom` traduce `atom.c` de Linux instrucción por instrucción,
incluidas sus rarezas (por ejemplo, el índice distinto para leer y escribir por E/S
indirecta). Es `no_std` y no usa `alloc`, así que sirve en espacio de usuario y en un
kext. El hardware lo pone quien llama, con el trait `Card`.

Comprobado sin GPU, con la ROM de la Nitro+:

| Prueba | Resultado |
|---|---|
| Decodificar las 61 tablas de comandos sin ejecutarlas | todas terminan justo en su final; todos los saltos caen al comienzo de una instrucción |
| Opcodes no implementados en atom.c (REPEAT, SAVEREG, RESTOREREG) | ninguno aparece |
| ASIC_Init contra una tarjeta simulada | ~667 000 instrucciones sin avisos; se queda esperando un bit del SMC en la tabla 71 |

La espera del final es lo esperado: sin GPU, ningún bit de estado cambia. Correr
ASIC_Init en la tarjeta real es la parte con hardware de este paso, y necesita amdgpu
descargado (3.3).

```sh
cargo run -p polaris-atombios --example atom-walk
cargo run --release -p polaris-atombios --example atom-dryrun
```
