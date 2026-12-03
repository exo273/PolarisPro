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
`linux-vfio.sh bind` vacía `reset_method` en cada función, y `unbind` lo vuelve a poner
en `default`.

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

`scripts/build-linux.sh` compila `polaris-mmio`, `polaris-vfio` y `polaris-fwcheck` y los
copia al USB con los scripts. En el live, desde la carpeta `polaris` del USB:

```sh
sudo bash linux-run-all.sh antes   # consola, con pantalla: 2, 3.1, 3.2, firmware
bash linux-ssh.sh                  # consola: contraseña, sshd, muestra la IP
sudo bash linux-run-all.sh vfio    # por SSH: la pantalla se apaga; 3.3
sudo bash linux-run-all.sh volver  # por SSH, opcional; si no vuelve, reiniciar
```

`polaris-fwcheck` elige el firmware de cada motor como amdgpu (con `polaris_firmware::plan`)
entre los archivos de `/lib/firmware/amdgpu` del live, y compara la versión y la "feature"
de cada cabecera con `amdgpu_firmware_info`.

Los resultados quedan en `polaris/resultados/<fecha>/` del USB, con un `resumen.txt` de
una línea por prueba.

### Primer intento (2026-12-03): bloqueado

El live no tiene IOMMU activo (VT-d apagado en la BIOS), y su kernel no trae
`CONFIG_VFIO_NOIOMMU`, así que vfio-pci no puede tomar la tarjeta. `linux-vfio.sh` ahora
lo comprueba antes de apagar la pantalla, y la GPU sigue en amdgpu. Para seguir hace falta
VT-d en la BIOS más `intel_iommu=on`, u otra vía sin VFIO.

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
