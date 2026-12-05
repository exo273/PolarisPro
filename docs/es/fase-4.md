# Fase 4: PowerPlay

[Hoja de ruta](hoja-de-ruta.md) · [Plan técnico](plan.md) · [Fase 3](fase-3.md)

amdgpu arma la tabla de estados del SMC (`SMU74_Discrete_DpmTable`, 0x75c bytes) a
partir de la VBIOS y la copia a la RAM del SMC. La fase 4 arma esa misma tabla en Rust.
Para comprobarla no hace falta VFIO: basta con leer la tabla que dejó amdgpu.

## Cómo se compara

1. En el live, con amdgpu cargado, `polaris-smcdump` lee la cabecera del firmware del SMC
   (0x20000) y copia la zona de tablas hasta `SMC_RAM_END` (0x40000). No copia el código
   del firmware. Va en `tools/polaris-linux.sh`.
2. En el Mac, cada parte de la tabla hecha en Rust se compara con esos bytes.

El SMC es big-endian. `amdgpu_regs_smc` devuelve cada dword tal cual; para volver al orden
de la memoria del SMC se da vuelta cada dword (`smu74::smc_bytes_from_dump`).

## Lectura de la VBIOS y comparación con hardware

Las tablas PowerPlay se calculan desde la VBIOS. Los campos que dependen de la tarjeta
(voltage EVV, registros del ventilador, tipo de memoria) se obtienen del volcado Linux.
En la RX 580 Nitro+, `scripts/revisar-linux.sh` comparó `sclk-pll`, `pp-levels`,
`pp-link` y `pp-tables` contra amdgpu sin diferencias en los campos calculados.
Los campos de estado que Linux cambia en ejecución se anotan por separado.

| Parte de la tabla | Viene de | Código |
|---|---|---|
| `SclkFcwRangeTable` | `SMU_Info` v2.1 de la VBIOS | `smu74::sclk_ranges` |
| `SclkSetting` de cada nivel de sclk | tabla de comandos ComputeMemoryEnginePLL (60) | `smu74::sclk_setting` |
| Quién controla VDDCI y MVDD, tabla de VDDCI | caps de PowerPlay, `VoltageObjectInfo` v3.1 | `smu74::voltage::VoltageSetup` |
| `MinVoltage` y `MinMvdd` de cada nivel | tablas de dependencia de PowerPlay | `smu74::voltage::min_voltage` |
| `GraphicsLevel` entero (0x38 bytes) | lo anterior + perfil por defecto | `smu74::levels::graphics_level` |
| `MemoryLevel` entero (0x18 bytes) | lo anterior + perfil según el bus | `smu74::levels::memory_level` |
| `LinkLevel` (0x10 bytes cada uno) y `LinkLevelCount` | tabla PCIe de PowerPlay + capacidades PCIe | `smu74::link::link_levels` |
| `Ulv` (0x10 bytes) | `usUlvVoltageOffset` + regulador SVI2 de VDDC | `smu74::link::ulv` |
| `ACPILevel` (0x30 bytes) | sclk de arranque de FirmwareInfo | `smu74::acpi::acpi_level` |
| `MemoryACPILevel` (0x18 bytes) | mclk de arranque de FirmwareInfo | `smu74::acpi::memory_acpi_level` |
| `MCArbDramTimingTable` (8 × 4 entradas) | tabla de comandos DynamicMemorySettings (63) | `smu74::arb::arb_entry` |
| `FanTable` (36 bytes) | tabla de ventilador de PowerPlay + 3 registros | `smu74::fan::fan_table` |
| voltajes de fuga (EVV) | tabla de comandos GetVoltageInfo (80) + fusibles | `smu74::evv::evv_voltages` |

En la Nitro+, VDDCI va por GPIO con 4 valores (800, 850, 900 y 950 mV). MVDD no tiene
control: el cap está apagado, así que cada nivel usa el MVDD de arranque, que es 0.

| mclk | VDDC | VDDCI |
|---|---|---|
| 300 MHz | 750 mV | 800 mV |
| 1000 MHz | 800 mV | 850 mV |
| 2000 MHz | 950 mV | 950 mV |

Los niveles de sclk 1 a 7 usan IDs de fuga (0xff02 a 0xff08). amdgpu los resuelve
con los fusibles de cada chip (EVV). Rust hace el mismo cálculo con los fusibles
recogidos por `polaris-smcdump`; la corrida `20261203-181949` coincidió en los siete
voltajes. `pp-levels` también lee esos voltajes de la tabla del SMC para comparar los
niveles de frecuencia y memoria.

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

## Enlace PCIe, ULV y ACPI

**PCIe.** La tabla PCIe de PowerPlay trae una entrada por nivel, y la primera es la de
ULV, no un nivel. Después de los niveles amdgpu agrega uno más, el de arranque (Gen1 con
el ancho máximo); ese no cuenta en `LinkLevelCount`. La generación y el ancho de cada
nivel se recortan a lo que soporten la GPU y el puerto donde está conectada. Eso no sale
de la VBIOS: el ejemplo lo recibe en `PCIE=gen_gpu,ancho_gpu,gen_puerto,ancho_puerto`
(lo que dice `LnkCap` en `lspci -vv`; ya va en `collect/.../lspci.txt`).

| Nitro+, Gen3 x16 en puerto Gen3 x16 | Generación | Carriles |
|---|---|---|
| Nivel 0 | Gen1 | x16 |
| Nivel 1 | Gen3 | x16 |
| Arranque, con PCIe DPM | Gen1 | x16 |
| Arranque, sin PCIe DPM (CPU Intel) | Gen3 | x16 |

amdgpu apaga el PCIe DPM cuando el host no cambia bien de velocidad en caliente
(`amdgpu_device_pcie_dynamic_switching_supported`): cualquier CPU Intel y los Ryzen
2000. Sin PCIe DPM, el nivel de arranque usa lo más rápido que soporten GPU y puerto
(`smu7_override_pcie_speed`/`_width`). El Xeon E5-2650 v2 de este equipo es Intel, así
que en el SMC el arranque está en Gen3 x16. `PcieCaps::without_dpm` y `PCIE_DPM=0` en
el ejemplo reproducen ese caso; `polaris-linux.sh` anota `pcie_dpm` según la CPU.

Coincide con `pp_dpm_pcie` del live. El "x8" que muestra ahí para Gen1 es un texto
fijo de amdgpu, no el ancho real.

Cada nivel lleva el divisor DFS del reloj del BIF (`BifSclkDfs`), que se calcula con la
misma tabla 60 de la VBIOS en otro modo (`smu74::dfs_divider`). Esta ROM no trae reloj
del BIF (todos en 0), así que el divisor es 127 en todos.

**ULV** (ultra bajo voltaje). La VBIOS pide 25 mV menos que el nivel 0, que son 4 pasos
de VID de 6,25 mV. `VddcPhase` depende del regulador: en las "kicker" (P20, P21, P30,
P31 y Polaris12) sale de `usLoadLine_PSI` del objeto SVI2 de VDDC. La RX 580 rev e7 es
P20 y su regulador da `VddcPhase` 3. En las RX 470/480 originales es 0 (`KICKER=0`).

**ACPI.** Usa los relojes de arranque de FirmwareInfo (300 MHz y 300 MHz), no los
niveles DPM. El sclk de arranque cae en el nivel 0, que no tiene ID de fuga, así que
sale todo de la VBIOS: VDDC 750 mV y VDDCI 800 mV. El nivel ACPI de memoria va sin
actividad ni throttle, con `DownHyst` 100 y la actividad de sclk (30), igual que amdgpu.

```sh
cargo run -p polaris-atombios --example pp-link -- target/vbios/polaris.rom \
  /Volumes/Ventoy/polaris/resultados/<fecha>/smc/0000-02-00.0
PCIE=3,16,2,8 KICKER=0 cargo run -p polaris-atombios --example pp-link   # otra placa
```

### Resultado contra amdgpu (CachyOS live, RX 580 Nitro+, 2026-12-03)

Primer volcado real del SMC (`polaris-smcdump`), comparado con `scripts/revisar-linux.sh`:

| Comparación | Resultado |
|---|---|
| `SclkFcwRangeTable` y `SclkSetting` de los 8 niveles (`sclk-pll`) | iguales |
| `GraphicsLevel` y `MemoryLevel`, campos de VBIOS (`pp-levels`) | 0 diferencias |
| `LinkLevel`, `Ulv`, `ACPILevel`, `MemoryACPILevel` (`pp-link`) | 0 diferencias, con PCIe DPM apagado |

La primera pasada dio una diferencia: el nivel PCIe de arranque estaba en Gen3 en el SMC
y en Gen1 en Rust. Era el PCIe DPM apagado en CPU Intel; ya está corregido.

Los voltajes de fuga que puso amdgpu para este chip (EVV):

| ID | 0xff02 | 0xff03 | 0xff04 | 0xff05 | 0xff06 | 0xff07 | 0xff08 |
|---|---|---|---|---|---|---|---|
| mV | 775 | 975 | 1081 | 1175 | 1150 | 1150 | 1150 |

Los campos de estado que difieren son los esperados: amdgpu ya activó todos los niveles,
el deep sleep (divisores 3 y 4 en los niveles 0 y 1) y el stutter de memoria.

## Tiempos de memoria, ventilador y EVV

**Tiempos de memoria.** amdgpu no los calcula: corre la tabla 63 de la VBIOS para cada par
(nivel de sclk, nivel de mclk) y lee lo que dejó en `MC_ARB_DRAM_TIMING`,
`MC_ARB_DRAM_TIMING2` y `MC_ARB_BURST_TIME`. En la Nitro+ esa tabla solo toca esos tres
registros y lee `BIOS_SCRATCH_4`, así que corre contra una tarjeta simulada. Los tiempos
dependen de la memoria montada: con Samsung (módulo 1) salen otros que con Hynix
(módulo 2). La tabla del SMC reserva 4 columnas de mclk aunque haya 3 niveles.

| Contra el SMC del 2026-12-03 | Resultado |
|---|---|
| 24 entradas (8 sclk × 3 mclk), Hynix | iguales |

**Ventilador.** Sale de la tabla de ventilador de PowerPlay (revisión 9, la de Polaris) y de
tres valores del hardware: `FMAX_DUTY100` (135), el sensor y el reloj de referencia (25 MHz:
100 MHz con `XTALIN_DIVIDE`). Con esos valores la tabla es igual a la del SMC: 40/65/109 °C,
pendientes 17 y 22, PWM mínimo 27, período 156250. `polaris-smcdump` ahora guarda esos
registros en `smc-regs.txt`. La corrida `20261203-181949` los leyó del hardware y la
tabla calculada por Rust coincidió con el SMC.

**EVV.** Los IDs `0xff02..0xff08` se resuelven con la tabla 80 de la VBIOS, que en esta ROM
solo lee dos fusibles del SMU (`0xc0100038` y `0xc010010c`). Con fusibles en 0 da el valor por
defecto, 1150 mV. `polaris-smcdump` ahora guarda los 128 dwords de `SMU_EFUSE_*`; con ellos
`pp-tables` calcula los voltajes y los compara con los del SMC (775, 975, 1081, 1175, 1150,
1150 y 1150 mV). La corrida `20261203-181949` coincidió en los siete IDs.

```sh
cargo run -p polaris-atombios --example pp-tables -- <rom> <dir-smc> <facts.txt>
```

## DpmTable completa (`smu74::dpm`)

`smu74::dpm::build` arma toda la `SMU74_Discrete_DpmTable` igual que
`polaris10_init_smc_table`, y además las tablas que amdgpu sube con ella: los tiempos de
memoria, `PmFuses`, AVFS (`meanNsigma` y `SclkOffset`) y el ventilador. Usa la VBIOS más lo
que solo sabe el sistema (`System`): fusibles, enlace PCIe, `BIOS_SCRATCH_4`, tipo y ancho de
memoria, y tres registros del ventilador. Agrega a lo de arriba:

- UVD, VCE y SAMU, desde la tabla MM de PowerPlay (8 niveles);
- BAPM: TDP 180 W, límites de 87 °C (borde) y 105 °C (hotspot) y los coeficientes
  `BAPMTI_R`/`BAPMTI_RC` de Polaris10;
- clock stretcher: el offset de voltaje por nivel sale del fusible de velocidad del silicio
  (`ReadEfuseValue` de la VBIOS, bits 2168-2175), y `LdoRefSel` es 6;
- AVFS: los coeficientes de `ASIC_ProfilingInfo` v3.6, con los arreglos de amdgpu para P20;
- `VRConfig` 0x05030001 (VDDC por SVI2 plano 1, VDDCI por GPIO, MVDD fijo), los GPIO de
  VRHot (bit 5) y la tabla SMIO de VDDCI.

La prueba `crates/polaris-atombios/tests/dpm_vs_amdgpu.rs` compara byte a byte con el
volcado de la corrida `20261204-022420` (en `target/smc-fixture/`, no versionado):

| Contra el SMC de amdgpu | Resultado |
|---|---|
| `DpmTable` desde `SystemFlags` (1776 bytes) | igual, salvo 4 campos de estado |
| `MCArbDramTimingTable` | igual |
| `FanTable` (sin los 6 bytes que escribe el firmware) | igual |
| `PmFuses` (84 bytes subidos) | igual |
| AVFS `meanNsigma` y `SclkOffset` | iguales |

Los 4 campos que difieren no son de la VBIOS: `MasterDeepSleepControl` (lo pone el
firmware), `StutterEnable` del nivel 0 de memoria y `DisplayWatermark` (los dos dependen de
las pantallas que maneja amdgpu) y `CurrSclkPllRange` (lo escribe el firmware). La prueba
falla si cambia un solo byte de lo demás.

## Encendido en hardware (etapa `gfx-L` de `polaris-post`)

`polaris_linux::dpm::enable` sigue `smu7_enable_dpm_tasks` y
`smu7_start_thermal_controller`: protección térmica, clientes de votación, cambio del
árbitro de memoria a F1, subida de tablas (y relectura: si un byte no quedó, se detiene),
`Voltage_Cntl_Enable`, ULV, `DPM_Enable`, `MCLKDPM_Enable`, CAC, límites de potencia
(175 W), alertas térmicas hasta 91 °C y ventilador por tabla.

Diferencias con amdgpu, a propósito:

- no programa DIDT (unos 130 registros de limitación de di/dt), que no cambia los
  niveles;
- no enciende AVFS: amdgpu lo hace tras un BTC que corre al cargar el firmware del SMC. Sin
  AVFS, el SMC usa los voltajes EVV de la tabla;
- `NoDisplay`, porque por VFIO no hay pantallas.

En el live, `polaris-post` corre L después de K, en la misma sesión VFIO:

1. enciende el DPM;
2. fuerza cada nivel de sclk (0 a 7 y de vuelta) y luego cada nivel de mclk, y espera a
   que el SMC informe ese índice;
3. lee la frecuencia (`API_GetSclkFrequency`), la temperatura y el ventilador;
4. pone el ventilador manual al 50 % durante 3 s y lo devuelve al automático.

Pasa si llegó a todos los niveles, el ventilador obedeció y la temperatura es razonable.
Antes de encender queda la marca `gfx-L: EMPEZADA` en disco: si la máquina se cuelga ahí,
`revisar-linux.sh` lo cuenta como falla.

### Resultado en hardware (corrida `20261204-184116`)

`gfx-L: OK`, 11/11 etapas de 3.x más L, `0 comparación(es) con diferencias`.

- Tabla releída del SMC: 0 bytes distintos. Todos los mensajes respondieron 0x1, salvo
  `DisableEDCController` (0xfe, "comando desconocido" para este firmware; amdgpu ignora
  esa respuesta igual).
- `FEATURE_STATUS` 0xe003: DPM de sclk y mclk encendidos.
- 16 cambios de sclk (0→7→0) y 6 de mclk (0→2→0): el índice del SMC llegó al instante en
  todos. La memoria midió 300, 1000 y 2000 MHz, justo los niveles.
- El ventilador obedeció: manual al 50 % dio PWM 126 y 2134 RPM; al volver a
  automático, PWM 51 y 1413 RPM. Temperatura 32-33 °C.

### Corrida `20261204-185444`: el sclk sigue a cada nivel

Esta vez `gfx-L` espera a que el reloj medido llegue a ±3 % del nivel forzado. Llegó en
los 22 cambios:

| Nivel sclk | Pedido | Medido | Tiempo hasta el valor |
|---|---|---|---|
| 0 | 300 MHz | 306 | 280 ms |
| 1 | 751 | 730 | 260 ms |
| 2 | 1048 | 1018 | 200 ms |
| 3 | 1158 | 1124 | 120 ms |
| 4 | 1240 | 1205 | 100 ms |
| 5 | 1309 | 1277 | 100 ms |
| 6 | 1364 | 1331 | 80 ms |
| 7 | 1411 | 1372 | 60 ms |

`API_GetSclkFrequency` es un promedio: el índice cambia al instante y el valor medido
tarda 60-340 ms en asentarse (queda un 2-3 % abajo al subir y arriba al bajar). En la
corrida anterior se leía apenas forzado, por eso parecía que no cambiaba. La memoria dio
300/1000/2000 MHz exactos. La temperatura subió de 33 a 37 °C en sclk 7 y bajó a 34 °C al
volver; el ventilador automático bajó de 1311 a 1023 RPM y el manual al 50 % dio 2123 RPM.

Con esto queda probado en hardware: cambiar de estado a voluntad (sclk y mclk), leer
temperatura y controlar el ventilador, sin cuelgues. Falta la prueba de 1 h con carga.

**`DOORBELL_HIT`.** El control MMIO al final de H falló igual en las dos corridas:
`CP_RB_DOORBELL_CONTROL` queda en 0x80000080 y el WPTR por registro se relee 0. Escribir
`DOORBELL_HIT` en 0 no lo limpió, y el rmw que lo deja en 1 tampoco. Conclusión: después
de usar el doorbell GFX, el anillo GFX ya no acepta WPTR por registro en esta sesión. Por
eso I corre antes de H, que es lo que arregló I en la fase 3. El fake lo modela así, y
el control ya no se presenta como falla. La corrida `20261204-194205` confirmó que
escribir 1 tampoco limpia `DOORBELL_HIT`: se leyó `0x80000080` antes y después.

## Carga prolongada (etapa `gfx-M`)

El modo opcional `--carga` extiende la misma sesión VFIO después de `gfx-L` durante
60 minutos (`--carga=10` permite una prueba corta). No cambia el flujo habitual sin la
opción. El servicio systemd sobrevive a la pantalla apagada; el timeout de `post-real` y
el reloj general se amplían por la duración solicitada y el live reinicia al terminar.
El informe escribe `gfx-M: EMPEZADA` al USB antes de la carga y sincroniza cada línea;
`revisar-linux.sh` cuenta FALLA o EMPEZADA como problema. La corrida corta
`20261204-194205` completó los 600 s y terminó con `post-real: OK` y `fin:`.

M usa **SDMA0 y SDMA1**, no un shader GFX: cada motor copia ocho bloques de 1 MiB en
VRAM, repitiendo lotes de `COPY_LINEAR` y `FENCE` con contador. Se comprueba el avance
de ambos fences (timeout de 2 s), se verifica una muestra del destino, y se anota cada
10 s la temperatura, el ventilador, las frecuencias y los GiB copiados. Alterna el DPM
entre automático y cada nivel forzado cada 30 s. Se detiene al superar 80 °C, ante
un motor sin progreso; los cambios de nivel rechazados quedan contados como falla
final. Siempre intenta detener los SDMA
y restablecer las máscaras de niveles antes de cerrar VFIO. Un resultado OK exige la
duración íntegra, copias en ambos motores, muestra sin corrupción y ningún cambio fallido.

### Resultado de hardware: `20261204-194205` (10 minutos)

`gfx-M: OK`: 600 s, 289448 lotes por motor (4522,625 GiB sumados), 20 cambios DPM
sin fallos, 0 dwords distintos en la muestra, sin motor detenido. La temperatura máxima
fue 48 °C y el ventilador estuvo entre 974 y 1402 RPM. Durante la carga, los relojes
medidos llegaron a 300, 751, 1048, 1158, 1240, 1309, 1364 y 1411 MHz en sclk; mclk
registró 300/1000/2000 MHz. `post-real: OK`, `fin: reinicio` y
`0 comparación(es) con diferencias` en `revisar-linux.sh`.

Esto demuestra estabilidad **durante diez minutos de tráfico SDMA/memoria con cambios
DPM** en esta tarjeta. No demuestra estabilidad durante una hora ni bajo una carga de
shaders GFX. La cifra de GiB suma los bytes de los paquetes que terminaron; el programa
solo coteja tres dwords por bloque en el destino, no cada byte copiado.

La corrida larga `20261204-200512` completó los **3600 s**: `gfx-M: OK`, con
1 736 718 lotes por motor (27 136,21875 GiB sumados según los paquetes terminados),
120 cambios DPM sin fallos, cero diferencias en la muestra final y ningún motor
estancado. La temperatura máxima fue 48 °C; el ventilador se mantuvo entre 959 y
1400 RPM. Se registraron 360 muestras de progreso, aproximadamente una cada diez
segundos; `post-real: OK`, `fin: reinicio` y `0 comparación(es) con diferencias`.
Los relojes de sclk y mclk respondieron a los estados forzados durante la carga.

**Queda demostrado en esta RX 580:** una hora de tráfico SDMA/memoria sostenido con
transiciones DPM, sin cuelgues ni errores en las posiciones muestreadas. No es una
prueba de shaders GFX ni una verificación exhaustiva de todos los bytes de VRAM; la
fase 4 todavía requiere una hora de carga del núcleo gráfico.

## Etapa N: primer shader GFX

`--shader-probe` añade la etapa N a `polaris-post`: un hilo gfx803 desde VRAM que
recibe la dirección MC de salida en SGPR0/1 y escribe una firma. Los shaders están en
`crates/polaris-linux/src/shaders/` y se ensamblaron con LLVM 20
(`llvm-mc -triple=amdgcn-amd-amdhsa -mcpu=gfx803`).

Una variante solo cuenta como aprobada si coinciden la firma, una guarda contigua sin
cambios, el fence y `RPTR` igual al WPTR publicado. Un fence solo no basta.

### Corrida `20261204-220700`: el CP procesa, el shader no escribe

| Señal | Valor |
|---|---|
| fence | `0x51`: el CP llegó al final del anillo |
| RPTR / WPTR | 256 / 256 |
| firma y guarda | `0xcafedead` en ambas: no hubo escritura |
| `VM_CONTEXT0_PROTECTION_FAULT_STATUS` | 0: no hubo fallo de memoria |
| `CP_STAT`, `GRBM_STATUS` | `0x0`, `0x3028`: todo en reposo |
| resto (A-L) | OK, sin cambios |

El CP consumió `DISPATCH_DIRECT`, el `EVENT_WRITE` y el fence, pero no hay rastro de
la wave. Sin fallo de VM y con todo en reposo, falta algo en la configuración, no hay
un cuelgue.

**Hipótesis (sin confirmar):** amdgpu y Mesa siempre escriben
`COMPUTE_STATIC_THREAD_MGMT_SE0..3` (máscara de CU de cómputo) antes de despachar; si
tras el reset vale 0, ningún CU acepta la wave. Otras candidatas: cachés de shader
sin invalidar (`SURFACE_SYNC`), `SH_MEM_CONFIG` de VMID 0 (que
`gfx_v8_0_constants_init` programa y aquí no) o la ruta FLAT. La GPU simulada modela
solo la primera hipótesis, para que el test base reproduzca la falla.

### Corrida `20261204-224700`: ninguna de las cinco variantes escribió

| Variante | fence | firma |
|---|---|---|
| N1 flat | `0x51` | no |
| N2 flat + máscara de CU + `SURFACE_SYNC` | `0x52` | no |
| N3 + `SH_MEM` de VMID 0 | `0x53` | no |
| N4 MUBUF | `0x54` | no |
| N5 SMEM | `0x55` | no |

En todas: RPTR igual al WPTR publicado, sin fallo de VM, `GRBM_STATUS 0x3028`.

Descartado en hardware:

- **Máscara de CU.** `COMPUTE_STATIC_THREAD_MGMT_SE0..3` ya valía `0xffffffff` antes
  de la etapa N.
- **Ruta de escritura.** FLAT, MUBUF y SMEM fallan igual.
- **`SH_MEM` de VMID 0 y la caché de shader**, por sí solos.

Los 4 SE reportan 9 CU activos cada uno (`CU activos 0x01ff`, 36 en total, lo
esperado para la RX 580). El CP sí programa los registros: `COMPUTE_PGM_LO`
`0xf4090000` y `COMPUTE_USER_DATA_0` cambian con cada variante. Sin embargo,
`COMPUTE_PGM_RSRC2` quedó en `0x4` (el valor escrito) y `SQ_CONFIG`, el resto del golden de GFX
(`gfx_v8_0_init_golden_registers`) y `gfx_v8_0_constants_init` nunca se aplicaron:
`SH_STATIC_MEM_CONFIG` estaba en 0 antes de N.

**Hipótesis (sin confirmar):** sin el golden de GFX (`SQ_CONFIG`, `TA_CNTL_AUX`,
`TCP_ADDR_CONFIG`, `TCC_CTRL`, reservas de CU en el SPI, etc.) el SPI no lanza waves.
La GPU simulada modela esto: sin `SQ_CONFIG` del golden, ninguna variante escribe.

### Corrida `20261204-233315`: primer shader ejecutado en la RX 580

| Variante | Resultado |
|---|---|
| N1 flat, sin golden | fence `0x51`, sin firma (igual que antes: control) |
| N2 golden flat | **firma `0x4b495100`**, guarda intacta, fence `0x52`, RPTR 256 |
| N3 golden mubuf | **firma `0x4b495101`**, fence `0x53` |
| N4 golden smem | **firma `0x4b495102`**, fence `0x54` |
| N5 bucle | 2 waves vistas en SE0/CU1/SIMD2, PC en el código (`0xf409008000`/`…004`) |

**Queda demostrado en esta RX 580:** con el golden de GFX de Polaris10
(`golden_settings_polaris10_a11` + `polaris10_golden_common_all`, `CG_ACLK_CNTL` y
`constants_init` para VMID 0), un shader gfx803 lanzado por el anillo GFX escribe en VRAM
por las tres rutas: FLAT, MUBUF y SMEM. Sin el golden (N1) no escribe. Lo único que
cambió entre N1 y N2 fue el golden: lo que faltaba estaba ahí. Qué registro concreto lo
destraba (posiblemente `SQ_CONFIG` `0x01180000` -> `0x07180000` o las reservas de CU del
SPI) no se aisló; se aplica el golden completo, como amdgpu.

N5 mostró que la wave existe y corre (`STATUS.VALID`, PC dentro del bucle). Su
`HW_ID.VM_ID` vale 7, aunque el anillo usa VMID 0, y el `SQ_CMD` KILL de
`gfx_v8_0_ring_soft_recovery` (CHECK_VMID=1, VM_ID=0) no la mató: el CP quedó esperando
el `CS_PARTIAL_FLUSH` (`CP_STAT 0x80030000`) y no llegó el fence de N5. Ahora el kill va
sin filtro de VMID y se vuelven a buscar waves después; N5 se corre al final, como
diagnóstico (`gfx-N5: DIAG`), y no cuenta para el resultado.

## Etapa O: carga GFX sostenida

`--carga-gfx` (10 min; `--carga-gfx=N` para N minutos) añade la etapa O tras N. Corre
shaders en todos los CU mientras el DPM recorre cada nivel de sclk y mclk, como en M.

- Shader `load-gfx803.s`: cada hilo itera un LCG de 32 bits (`x*1664525+1013904223`)
  `iters` veces (`v_mul_lo_u32` + `v_add_u32`) y escribe el resultado en `out[gid]`.
- Lote: 2304 grupos de 64 hilos (36 CU x 64 waves), 65536 vueltas por hilo; el lote
  cierra con un fence de GFX. Ocho lotes en el anillo, cada uno con su sal, y un solo
  lote en vuelo publicado por doorbell.
- Al ver cada fence, el host compara tres resultados con el cálculo en la CPU
  (`lcg^n` en O(log n)) antes de publicar el siguiente lote. Un fence sin el cómputo
  correcto corta la prueba. También la cortan una guarda tras la salida modificada,
  un fence que no llega en 2 s o una temperatura fuera de rango o por encima de 80 °C.
- La GPU simulada ejecuta el shader de carga y tiene un modo que da el fence sin
  guardar el resultado: la prueba lo detecta.

Orden en `polaris-post`: N1-N4, O y por último N5 (la wave en bucle).

### Corrida `20261205-001519`: 10 minutos de shaders con DPM

| Medida | Valor |
|---|---|
| duración | 600 s (pedidos 600) |
| lotes | 29 183, de 147 456 hilos cada uno (4 300 millones de hilos) |
| resultados comprobados | 87 549, **0 incorrectos**; guarda `0xcafedead` intacta |
| cambios de DPM | 20, **0 sin llegar**: sclk 0-7 dos veces, mclk 0-2, automático |
| temperatura | 29 °C al inicio, **máx 59 °C** |
| ventilador | 966-1 623 RPM (PWM 51-92 en automático) |
| cuelgues | ninguno; `post-real: OK`, `fin: reinicio` |

El trabajo por segundo sigue al reloj elegido, lo que confirma que el DPM cambia de
verdad la velocidad del núcleo bajo carga (lotes en cada tramo de 10 s del registro):

| sclk forzado | lotes en 10 s | ms por lote |
|---|---|---|
| 300 MHz (nivel 0) | 130-131 | 76,9 |
| 751 MHz (nivel 1) | 322-323 | 31,1 |
| 1048 MHz (nivel 2) | 439-440 | 22,8 |
| 1158 MHz (nivel 3) | 483 | 20,7 |
| 1240 MHz (nivel 4) | 537 | 18,6 |
| 1309 MHz (nivel 5) | 536-537 | 18,6 |
| 1364 MHz (nivel 6) | 603-604 | 16,6 |
| 1411 MHz (nivel 7) | 603-604 | 16,6 |

El tiempo por lote sale siempre en múltiplos de unos 2,07 ms (8, 9, 10, 11, 15 y 37
veces), que es el sondeo del host: espera 2 ms entre lecturas del fence y publica el
lote siguiente solo después de ver el anterior. Por eso los niveles 4 y 5, y los 6 y 7,
dan la misma cifra: la diferencia de cómputo cae dentro de un mismo intervalo. Es una
cota de la medida, no un límite de la GPU. En automático, el SMC llevó el sclk a 1411 MHz
con la actividad cerca del máximo (25 600 en `gfx_activity`) y, con mclk libre, bajó la
memoria a 300 MHz porque esta carga no la usa.

**Queda demostrado en esta RX 580:** 10 minutos de shaders gfx803 en los 36 CU con
resultados verificados por el host, mientras el DPM cambia a voluntad los ocho niveles de
sclk y los tres de mclk, con el ventilador en automático y sin cuelgues ni errores. Con
la hora de carga SDMA de M (`20261204-200512`), esto cierra la fase 4.

N5 también aclaró el kill: el `SQ_CMD` KILL sin filtro de VMID mató las 2 waves del
bucle (`waves tras matar: 0`), el fence llegó y el CP quedó en reposo (`CP_STAT 0`).

## Pendiente (no bloquea la fase 5)

- DIDT y AVFS (la ruta actual usa voltajes EVV sin AVFS).
