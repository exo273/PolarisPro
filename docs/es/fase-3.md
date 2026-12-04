# Fase 3: encender la GPU desde Rust

[Hoja de ruta](hoja-de-ruta.md) · [Plan técnico](plan.md)

Hay una sola RX 580, que también maneja la pantalla. Por eso la fase avanza por pasos, del
menos al más riesgoso. Todo corre en un Linux live (CachyOS desde el USB Ventoy), nunca
en macOS. Un error ahí cierra un proceso o, en el peor caso, obliga a reiniciar.

| Paso | Qué hace | amdgpu | Pantalla | Riesgo |
|---|---|---|---|---|
| 3.1 | Rust lee registros reales por el BAR de MMIO, solo lectura | cargado | sigue | casi nulo |
| 3.2 | Lecturas indirectas (SMC, PCIE), hechas por amdgpu | cargado | sigue | casi nulo |
| 3.3 | Pasar la GPU a VFIO y leer desde ahí | descargado | **se apaga** | bajo; el script sigue solo |
| 3.4 | Intérprete AtomBIOS y POST de la tarjeta | descargado | apagada | medio: puede colgar la GPU (se recupera reiniciando) |
| 3.5 | GMC 8.1, IH, firmware del SMU, CP GFX8, SDMA3 | descargado | apagada | medio |
| 3.6 | `WRITE_DATA` + fence por GFX y por SDMA, con interrupción | descargado | apagada | medio: criterio de la fase |

Desde el paso 3.3 la pantalla se apaga, porque amdgpu suelta la única GPU. Por eso las
pruebas corren como un servicio de systemd que sigue solo, guarda todo en el USB y
reinicia al terminar. No hace falta SSH.

## 3.1: lectura MMIO desde Rust

`crates/polaris-linux` compila en el Mac un binario estático para Linux,
`polaris-mmio`. Ese binario hace esto:

1. Busca las Polaris con los mismos IDs que `tools/polaris-linux.sh`.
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

### Resultado (CachyOS 7.3.5 live, 2026-12-03): hecho

Temperatura 29 °C por registro y por hwmon. Enlace PCIe 8 GT/s por registro y por sysfs.
La versión del SMC (0x171100) coincide con `amdgpu_firmware_info`. El registro tiene un
0x02 en el byte alto (0x02171100) que amdgpu no muestra.

En la misma tanda, `polaris-fwcheck` dio 10 de 10: el archivo, la versión y la "feature"
de cada motor coinciden con amdgpu (linux-firmware 20261019). La fase 2 (`linux-compare`)
sigue dando 0 fallos.

## 3.3: la tarjeta por VFIO, sin amdgpu

`polaris-linux::vfio` abre la tarjeta como pide `include/uapi/linux/vfio.h`: contenedor,
grupo y dispositivo. Usa el espacio de configuración y el BAR 5 mapeado, ahora con
escritura, porque los pares índice/dato del SMC y del PCIE ya son solo de Rust. Todavía
no hay DMA, así que sin IOMMU (VT-d apagado) basta el modo sin IOMMU de VFIO.

vfio-pci resetea la tarjeta al abrirla y al cerrarla, si el kernel sabe cómo. Un reset
borraría el POST, y la prueba compara contra la tarjeta ya iniciada. Por eso
`polaris-linux.sh` vacía `reset_method` en cada función antes de pasarla a vfio-pci. Al
reiniciar vuelve a `default`.

`polaris-vfio --expect esperados.txt` compara contra lo guardado con amdgpu cargado:

| Qué | Cómo | Criterio |
|---|---|---|
| vendor/device | región de configuración | igual que sysfs |
| 8 registros estables | BAR 5 | igual que con amdgpu |
| `SMU7_Firmware_Header.Version` | `SMC_IND_INDEX_11` desde Rust | igual que con amdgpu |
| temperatura | `CG_MULT_THERMAL_STATUS` desde Rust | entre 10 y 100 °C |
| enlace PCIe | `PCIE_INDEX` desde Rust | igual que `current_link_speed` |
| ROM | región ROM | informativo (firma 55 AA) |

### Todas las pruebas de Linux juntas

`scripts/build-linux.sh` compila `polaris-mmio`, `polaris-vfio`, `polaris-fwcheck` y
`polaris-smcdump` y los copia al USB con `tools/polaris-linux.sh`. En el live, en una
terminal, desde la carpeta `polaris` del USB:

```sh
sudo bash polaris-linux.sh                  # todo, y reinicia al terminar
sudo bash polaris-linux.sh --sin-reiniciar  # todo, sin reiniciar
sudo bash polaris-linux.sh --sin-vfio       # solo las pruebas con amdgpu
```

| Paso | Prueba | Fase |
|---|---|---|
| 0 | instala lo que falte con pacman; anota sistema, IOMMU y línea del kernel | |
| 1 | collect: VBIOS, PowerPlay, DPM, memoria, PCIe de la GPU y del puerto | 2, 4 |
| 2 | `polaris-mmio`: registros por Rust contra amdgpu, guarda `esperados.txt` | 3.1, 3.2 |
| 3 | `polaris-fwcheck`: firmware que elige Rust contra el que cargó amdgpu | 3.5 |
| 4 | `polaris-smcdump`: tablas que amdgpu dejó en la RAM del SMC | 4 |
| 5 | VFIO: saca a amdgpu (la pantalla se apaga) y corre `polaris-vfio` | 3.3 |
| 6 | resumen y reinicio | |

El script se relanza como servicio (`systemd-run`, unidad `polaris-linux`). Así sigue
aunque se cierre el escritorio, y la terminal solo muestra el avance. Escribe en el USB
por un montaje propio (`/mnt/polaris-usb`), que no depende de la sesión gráfica.

Si VFIO no está disponible (sin IOMMU y sin `CONFIG_VFIO_NOIOMMU`), el paso 5 se salta
sin tocar la pantalla. El menú de Ventoy ya arranca con `intel_iommu=on`; falta VT-d en
la BIOS.

Contra cuelgues:

| Qué | Cómo |
|---|---|
| Una prueba que no termina | tiempo límite por prueba (60 a 120 s) |
| El script entero | reloj general de 15 min (`POLARIS_LIMITE`), luego reinicia |
| El kernel durante VFIO | `softlockup_panic` y `hung_task_panic`: panic y reinicio a los 10 s |
| `systemctl reboot` que no responde | a los 60 s, SysRq: sync, solo lectura, reinicio |

Cada paso se anota en `resumen.txt` y se baja al disco antes de darlo; `polaris-vfio`
anota sus propios pasos en `vfio-pasos.txt`. Tras un cuelgue, la última línea dice dónde.

En el Mac, de vuelta:

```sh
bash scripts/revisar-linux.sh
```

Toma la última corrida del USB y compara cada tarjeta contra su propia VBIOS:
`linux-compare` (fase 2) y, si hay volcado del SMC, `sclk-pll`, `pp-levels` y `pp-link`
(fase 4). Para `pp-link` usa el PCIe medido en el live y si la revisión es "kicker".

`polaris-fwcheck` elige el firmware de cada motor como amdgpu (con `polaris_firmware::plan`)
entre los archivos de `/lib/firmware/amdgpu` del live, y compara la versión y la "feature"
de cada cabecera con `amdgpu_firmware_info`.

Los resultados quedan en `polaris/resultados/<fecha>/` del USB, con un `resumen.txt` de
una línea por prueba.

### Primer intento (2026-12-03): bloqueado

El live no tiene IOMMU activo (VT-d apagado en la BIOS), y su kernel no trae
`CONFIG_VFIO_NOIOMMU`, así que vfio-pci no puede tomar la tarjeta. El script ahora
lo comprueba antes de apagar la pantalla, y la GPU sigue en amdgpu. Para seguir hace falta
VT-d en la BIOS más `intel_iommu=on`, u otra vía sin VFIO.

### Segundo intento (2026-12-03, VT-d activo): se cuelga al abrir

Con VT-d en la BIOS e `intel_iommu=on`, `polaris-linux.sh` llegó hasta VFIO: IOMMU activo,
GPU y audio HDMI en vfio-pci (grupo 24). `polaris-vfio` anotó "abrir por VFIO" y no
volvió: el resumen no tiene su línea final, así que se colgó la máquina entera (el reloj
general tampoco pudo reiniciar). macOS arranca bien con VT-d activo.

Lo más probable es que fuera la energía. vfio-pci pone en D3 las tarjetas sin uso; al
abrirla la vuelve a D0 y la habilita. Una Polaris que pasó por D3hot pierde lo que hizo el
POST, y leerla puede colgar el bus. Cambios para el próximo intento:

| Cambio | Para qué |
|---|---|
| `vfio-pci disable_idle_d3=1` | que la tarjeta no pase por D3 |
| estado de energía de cada función tras el bind (`power_state`, runtime PM) | ver si llegó a D3 |
| pasos dentro de la apertura de VFIO (contenedor, grupo, IOMMU, `GET_DEVICE_FD`) | saber en qué llamada se cuelga |
| mensajes del kernel al USB línea a línea durante VFIO | lo último que dijo el kernel |
| `hardlockup_panic` y NMI watchdog | reiniciar solo si una CPU queda trabada |

### Tercer intento (2026-12-03): hecho

Con `vfio-pci disable_idle_d3=1` la tarjeta quedó en D0 todo el tiempo y `polaris-vfio`
terminó sin problemas. La corrida entera (collect, mmio, fwcheck, smcdump, VFIO) tardó
4 s y el live se reinició solo.

| Qué | Resultado |
|---|---|
| Abrir por VFIO (con IOMMU, grupo 24) | bien; cada llamada anotada |
| Espacio de configuración | 1002:67df, igual que sysfs |
| ROM por VFIO | 128 KiB, firma 55 AA |
| 8 registros estables por BAR 5 | iguales a los leídos con amdgpu |
| `SMU7_Firmware_Header.Version` desde Rust | 0x02171100, igual |
| Temperatura desde Rust | 34 °C |
| Enlace PCIe desde Rust | 8 GT/s, igual que sysfs |

El cuelgue del segundo intento venía de D3: con la tarjeta siempre en D0 no se repitió.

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

### Preparado para el live: ASIC_Init en ensayo

`polaris-post --ensayo` corre ASIC_Init de la VBIOS con el intérprete de Rust sobre la
tarjeta real, por VFIO. En ensayo el intérprete **lee** los registros de verdad, pero sus
escrituras no llegan a la tarjeta: quedan en una capa encima (`polaris_linux::atom_card`), y
las lecturas siguientes de esos registros devuelven lo escrito. Los pares índice/dato del
SMC que usa la VBIOS también se simulan; para leer la SRAM del SMC se usa el par 11, igual
que `polaris-vfio`.

La tarjeta ya viene con POST (lo hizo la BIOS del PC al arrancar), así que el ensayo dice
qué haría la VBIOS sobre ese estado:

| Archivo | Qué trae |
|---|---|
| `post-resumen.txt` | resultado, instrucciones, lecturas, escrituras, dónde se quedó esperando |
| `post-escrituras.txt` | cada registro que escribiría: valor actual, valor nuevo, igual o CAMBIA |
| `post-accesos.txt` | los primeros 4000 accesos |
| `vbios-vfio.rom` | la ROM leída por VFIO, que es la que usa el intérprete |

Va en `polaris-linux.sh` después de `polaris-vfio`, solo si este terminó bien. Probado en el
Mac sobre un BAR simulado: mismo resultado que `atom-dryrun` y ninguna escritura al BAR.
El POST real (con escrituras) queda para cuando el ensayo se vea bien.

### Ensayo en la tarjeta (2026-12-03)

`polaris-post --ensayo` corrió sobre la tarjeta real sin errores de acceso ni avisos del
intérprete: 5 millones de instrucciones en 0,2 s, 1 664 072 lecturas y 1 011 escrituras
(ensayadas), 241 registros MMIO y 17 direcciones del SMC. La ROM leída por VFIO es igual a
la del Mac.

Dos cosas que mostró:

1. **La tarjeta estaba sin POST.** `polaris-vfio` cierra la tarjeta al terminar, y
   vfio-pci entonces resetea el bus (`needs_reset` tras el primer cierre; el log dice
   "resetting" dos veces). `reset_method` vacío no lo evita, porque es un reset de bus,
   no de función. Por eso `BIOS_SCRATCH_7` estaba en 0.
2. **ASIC_Init se queda esperando a la memoria.** En la tabla 31 (`MC_SEQ_Control`) escribe
   `0xff07` en `MC_SEQ_MISC9` y espera a que el secuenciador de memoria lo cambie. En
   ensayo la escritura no llega a la tarjeta, así que nunca cambia: es lo esperado. Para
   pasar de ahí hace falta escribir de verdad.

### POST real

`polaris-post --real` hace el POST como `amdgpu_device_asic_init`: solo si la tarjeta está
sin POST, deja los scratch de la VBIOS como `amdgpu_atombios_scratch_regs_init` y corre
ASIC_Init escribiendo. Después comprueba:

| Qué | Criterio |
|---|---|
| `BIOS_SCRATCH_7.ASIC_INIT_COMPLETE` | puesto por la VBIOS |
| 8 registros estables | iguales a los leídos con amdgpu |
| VRAM | 64 dwords al final de la memoria: escribir, releer y restaurar por `MM_INDEX`/`MM_DATA` |
| SMC | cabecera igual a la de amdgpu y temperatura razonable |

`polaris-linux.sh` lo corre después del ensayo, solo si el ensayo terminó sin errores de
acceso y la tarjeta está sin POST. `--sin-post` lo salta.

### POST real (2026-12-03): hecho

Con la tarjeta sin POST tras el reset de vfio-pci, `polaris-post --real` corrió ASIC_Init
escribiendo: terminó en 0,1 s (50 498 instrucciones, 16 734 lecturas, 1 233 escrituras,
2,5 ms de esperas), sin errores de acceso ni avisos del intérprete.

| Comprobación | Resultado |
|---|---|
| `BIOS_SCRATCH_7.ASIC_INIT_COMPLETE` | puesto (0x200) |
| 8 registros estables | 7 iguales; `MC_SEQ_MISC0` difiere solo en el bit 0x40 |
| VRAM, 64 dwords al final de los 8 GB | escribe y relee bien |
| Cabecera del SMC | 0x02171100, igual |
| Temperatura | 35 °C |

El bit 0x40 de `MC_SEQ_MISC0` lo deja la VBIOS y lo borra amdgpu al cargar el firmware
del MC (`gmc_v8_0_polaris_mc_load_microcode`). Lo esperado se tomó con amdgpu cargado, así
que la diferencia es lo correcto para un POST hecho solo por la VBIOS. La comprobación
ahora ignora ese bit y lo anota. Ese firmware es el paso siguiente (3.5).

## 3.5: firmware del controlador de memoria

`polaris_linux::mc_fw::load` hace lo mismo que `gmc_v8_0_polaris_mc_load_microcode`:

1. borra el bit 0x40 de `MC_SEQ_MISC0`;
2. escribe los 24 pares `io_debug` del firmware en `MC_SEQ_IO_DEBUG_INDEX`/`DATA`;
3. `MC_SEQ_SUP_CNTL` = 8, 0x10 (escritura), las 8071 palabras del microcódigo en
   `MC_SEQ_SUP_PGM`, y 8, 4, 1 para arrancarlo;
4. espera hasta 100 ms el bit 0x80 de `MC_SEQ_MISC0` (entrenamiento terminado).

`polaris-post --real --mc-fw <dir>` lo hace después del POST. El archivo lo elige
`polaris_firmware::plan` como amdgpu (`polaris10_mc.bin` para la RX 580 rev e7, el mismo que
cargó amdgpu según `polaris-fwcheck`). Primero lo ensaya y exige que solo toque esos cinco
registros del MC; después lo carga de verdad. Con el firmware cargado, la comprobación ya
no ignora el bit 0x40: `MC_SEQ_MISC0` tiene que quedar igual que con amdgpu.

Probado en el Mac sobre un BAR simulado: el orden de escrituras es el de amdgpu, la espera
termina con el bit 0x80 y, sin él, a los 100 ms. `polaris-linux.sh` le pasa el firmware del
live (`/tmp/polaris-fw`, el mismo que revisa `polaris-fwcheck`).

### Resultado en la tarjeta (CachyOS live, 2026-12-03): carga MC hecha

En `resultados/20261203-181949`, `post-real` terminó OK. `mc-firmware.txt` confirma
`polaris10_mc.bin` versión `0x03b4dc40`: ensayo de 24 pares `io_debug`, 8071 dwords y
8125 escrituras; carga real de 8125 escrituras en 0,8 ms. El entrenamiento señaló
terminado tras 1 µs; `MC_SEQ_MISC0` pasó de `0x506076f2` a `0x506076b2`, idéntico a
amdgpu, incluido el bit 0x40. El POST quedó marcado, los ocho registros estables
coincidieron, la prueba de 64 dwords de VRAM pasó, y la cabecera del SMC y la
temperatura (36 °C) fueron correctas. Son comprobaciones de inicialización, no una
prueba de estabilidad o rendimiento de toda la VRAM bajo carga.

## 3.5 y 3.6 (parte sin hardware): firmware y paquetes de comandos

### Firmware (`polaris-firmware`)

`plan(device, revision)` devuelve los archivos que pide amdgpu para cada Polaris, en el
orden en que los carga. Sigue `amdgpu_drv.c`, `gfx_v8_0.c`, `sdma_v3_0.c` y
`gmc_v8_0.c`, incluidas las revisiones "kicker". `Firmware::parse` lee las cabeceras de
`amdgpu_ucode.h` y hace la misma validación que amdgpu (`size_bytes` igual al tamaño del
archivo). Además comprueba que el ucode, la tabla de saltos y las listas del RLC caben
en el archivo. El contenido del firmware no se mira: la licencia prohíbe desensamblarlo.

El firmware no va en el repositorio. `tools/get-firmware.sh` lo baja de linux-firmware a
`target/firmware/`, junto con LICENSE.amdgpu.

Para esta tarjeta (1002:67df rev e7, una P20):

| Motor | Archivo | Cabecera | ucode |
|---|---|---|---|
| PFP, ME, CE | `polaris10_{pfp,me,ce}_2.bin` | gfx v1.0 | 16 788, 16 788, 8 596 B |
| RLC | `polaris10_rlc.bin` | rlc v2.0 | 16 404 B |
| MEC, MEC2 | `polaris10_mec_2.bin`, `polaris10_mec2_2.bin` | gfx v1.0 | 262 568 B |
| SDMA0, SDMA1 | `polaris10_sdma.bin`, `polaris10_sdma1.bin` | sdma v1.1 | 12 436 B |
| SMC | `polaris10_k_smc.bin` (kicker) | smc v1.0 | 129 988 B |
| MC | `polaris10_mc.bin` (el MC kicker es solo para P30) | mc v1.0 | 32 284 B |

El campo `crc32` de la cabecera es la CRC-32 de todo lo que sigue a la cabecera común
(byte 32 hasta el final). Coincide en PFP, ME, CE, RLC, SDMA y MC, pero no en MEC, MEC2,
los SMC ni `k_mc.bin`. amdgpu no comprueba este campo, así que una CRC distinta no indica
un archivo dañado.

```sh
tools/get-firmware.sh polaris10
cargo test -p polaris-firmware --test real_files -- --nocapture
```

### Paquetes de comandos (`polaris-pm4`)

Arma en un búfer los mismos dwords que amdgpu escribe en los anillos. No toca hardware.

| Cola | Paquetes | Copia de |
|---|---|---|
| GFX / cómputo (PM4 tipo 3) | `SET_UCONFIG_REG`, `WRITE_DATA` (memoria y registro), fence con dos `EVENT_WRITE_EOP`, fence de cómputo con `RELEASE_MEM`, `WAIT_REG_MEM` | `gfx_v8_0.c` |
| SDMA v3 | `WRITE_LINEAR`, `FENCE` + `TRAP`, `SRBM_WRITE` | `sdma_v3_0.c` |

Las pruebas comparan contra codificaciones calculadas a mano desde `vid.h` y
`tonga_sdma_pkt_open.h`. La prueba de 3.6 en la tarjeta será la de amdgpu: escribir
`0xDEADBEEF` en `SCRATCH_REG0` por GFX y en memoria por SDMA, y luego una fence con
interrupción. Eso necesita los anillos y el firmware cargados, así que va después de 3.3.

El siguiente tramo concreto está desglosado en [GFX/SDMA por VFIO](gfx-sdma-vfio.md):
`gfx_sdma_firmware::prepare` valida imágenes, `dma_layout::DmaLayout` calcula IOVA y
`polaris-dma` mapea memoria por la IOMMU sin habilitar colas.

**3.6 en hardware (corrida `20261203-231226`):** GFX escribió `0xDEADBEEF` en
`SCRATCH_REG0` y SDMA0/SDMA1 en VRAM; las fences de SDMA0 y GFX llegaron por sondeo y
con interrupción, y el IH entregó `SDMA_TRAP` (0xe0) y `CP_EOP` (0xb5) como MSI a
VFIO. Es la versión mínima: VMID 0, anillos en VRAM, WPTR por MMIO, sin GART ni
doorbells. Detalle y límites en [GFX/SDMA por VFIO](gfx-sdma-vfio.md).

## Fase cerrada (corrida `20261204-022420`)

Las 11 etapas pasaron en un solo arranque del live, y `revisar-linux.sh` dio 0
diferencias:

| Etapas | Qué quedó probado |
|---|---|
| A | Microcódigos por el SMU |
| B-D | Anillos SDMA0, GFX y SDMA1 |
| E | Fences por sondeo |
| F-G | Entradas en el IH y MSI |
| H | WPTR por doorbell en BAR2 |
| I | Clear state GFX8 completo |
| J | KIQ en MEC1: `WRITE_DATA`, `RELEASE_MEM`, escritura de registro |
| K | GART de VMID 0 hacia una página del host |

Lo que no es de esta fase:

- Colas KCQ por `MAP_QUEUES` y VMID 1-15: memoria por proceso, fase 5.
- Volver del modo doorbell a WPTR por registro en el mismo anillo GFX: no hace
  falta; el driver usa doorbells.
- Detalle en [GFX/SDMA por VFIO](gfx-sdma-vfio.md).
