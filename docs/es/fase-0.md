# Fase 0: base portable del driver

El crate `crates/polaris-pro-core` se llama **`polaris-pro-core`**. Compila como `rlib`, no usa `std` ni `alloc` y no accede al hardware por sí solo. El plugin MPS sigue en `polaris-mps`, separado.

## Lo que ya se puede ejecutar

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p polaris-pro-core
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
RUSTFLAGS='-C target-cpu=ivybridge' cargo build -p polaris-pro-core --release
```

Los contratos `Mmio`, `Dma`, `Clock`, `Interrupts` y `Logger` quedan a cargo de un adaptador de plataforma, todavía inexistente. `RegisterWindow` comprueba alineación y límites antes de cada acceso. Las pruebas usan un MMIO en memoria del proceso: validan comportamiento, **no** el ordenamiento de MMIO real, DMA ni interrupciones.

Rust nightly con `rust-src` quedó instalado para los experimentos de target. Un intento con `-C target-feature=-sse2` sobre el target estándar x86_64-apple-darwin compiló con advertencia: Rust indica que SSE2 es necesario para el ABI y que esto será error en una versión futura. **No se considera configuración de kernel validada.** No se ha generado un binario de kext ni cargado nada en Tahoe.

## Lo que falta para cerrar la fase 0

1. **Objeto y enlace preliminares (hecho):** `kext/lab-probe/build.sh` genera un objeto Rust `no_std` sin red zone, con `panic=abort`, `target-cpu=ivybridge`, modelo de código kernel y relocación estática; enlaza una clase C++ `IOService` con `polaris_pro_probe_abi`. El binario resultante es `KEXTBUNDLE x86_64` y tiene `_kmod_info`. `otool` no muestra instrucciones FP/SIMD ni accesos bajo `%rsp` en este binario pequeño. Eso **no valida** todos los futuros caminos del core: el ABI x86_64 estándar aún requiere SSE2. `kmutil libraries` encontró las dependencias `com.apple.kpi.iokit` y `com.apple.kpi.libkern` en el BootKC actual (25.6.0). No hay personalidad IOKit ni coincidencia PCI, por lo que `start` no se invocaría al cargarlo; el enlace prueba presencia del símbolo Rust, no su ejecución en kernel.
2. **Pendiente:** ampliar la verificación de target/ABI a código real (MMIO, copia, DMA), inspeccionar las instrucciones y relocaciones del objeto completo y fijar una estrategia para código libre de FP/SIMD compatible con el ABI. Añadir una prueba que ejecute el símbolo Rust en kernel sin reclamar hardware.
3. **Pendiente:** firma y compatibilidad de carga con Tahoe, respaldo, rollback y prueba supervisada. El build genera un bundle sin firmar; una copia local firmada ad hoc pasó `codesign --verify`, pero eso **no** prueba autorización de carga. No se instaló ni se ejecutó `kmutil load`. No asumir que un binario enlazado pueda cargarse.

El build usa los headers del SDK de Xcode 26.5 y comprueba símbolos con el KDK instalado para Tahoe 25G342; el BootKC reporta 25.6.0. No es una validación de carga en kernel.

Criterio de cierre original: cargar y descargar el kext de laboratorio sin panic.

## Kext de laboratorio CARGABLE (`kext/lab-load`)

El probe anterior enlaza el símbolo Rust pero **no tiene personalidad**, así que `start()`
nunca corre. Para cerrar la fase se añadió `kext/lab-load`, que **sí ejecuta Rust en el
kernel sin tocar la GPU**:

- Personalidad matcheada a **`IOResources`** (no a `pci1002,67df`): `start()` se invoca al
  cargar, sin reclamar la RX 580. `verify.py` **rechaza** cualquier personalidad que
  referencie `pci`, `1002` o `67df`.
- En `start()` el kext llama a dos símbolos Rust: `polaris_pro_probe_abi` (contrato de
  enlace) y `polaris_pro_lab_selftest`, una secuencia MMIO no trivial contra un mock en
  memoria de pila (`CellMmio`, sin `alloc` ni FP/SIMD) que valida escritura, lectura, RMW,
  alineación, límites y un barrido completo del banco. Devuelve 0 si pasa; si no, el kext
  no publica el servicio.
- El binario cargable **no contiene instrucciones SIMD** (`xmm/ymm/zmm`: 0) ni accesos bajo
  `%rsp`; `codesign` ad-hoc pasa `--verify` y `satisfies its Designated Requirement`.

Estado de los pasos del bloque A (ver [hoja-de-ruta.md](hoja-de-ruta.md)):

- **A1/A2 — hecho hasta el enlace y la firma.** El kext compila, firma ad-hoc, ejecuta la
  autoprueba Rust en su propio proceso de host (`cargo test`, 8/8) y pasa la inspección
  estática. SIMD-free confirmado en el binario cargable.
- **A1 — prueba de carga: pendiente de ejecución supervisada.** Requiere `sudo`, lo corre
  Raimundo:
  ```sh
  sudo kmutil load -p target/lab-load/PolarisProLabLoad.kext
  log show --last 2m --predicate 'eventMessage CONTAINS "PolarisProLabLoad"'
  # esperado: "start en kernel; Rust abi=0x42661948 selftest=0"
  sudo kmutil unload -b cl.polarispro.lab.load
  ```
- **A3 — firma/respaldo/rollback:** la firma ad-hoc ya está en el build; el rollback es que
  el kext no es persistente (`kmutil load` no lo instala en `/Library/Extensions`), así que
  un reinicio lo descarga solo. Queda anotar la prueba de reinicio tras la carga real.

### Glue de arranque C++ en x86_64 (descubierto en la primera carga)

El primer `kmutil load` falló al construir la colección:
`Failed to bind '__realmain' ... could not find a kext which exports this symbol`.

Causa: `libkmod.a` (`c_start.o`) define `__start`, pero **importa** `__realmain`; en
x86_64 ese símbolo lo debía aportar `libkmodc++.a`, cuyo slice x86_64 en el SDK de
Xcode 26.5 está **vacío** (`cplus_start.o` sin símbolos). Apple solo mantiene el glue
C++ de kext para arm64. Desensamblado de `c_start.o`:

```
__start: rax = *(void**)__realmain ; jmp *((kmod_info_t*)rax)->start
```

`__realmain`/`__antimain` son variables con un puntero al `kmod_info` del módulo. Se
definen en `Module.cpp`:

```c
kmod_info_t *_realmain = &kmod_info;
kmod_info_t *_antimain = &kmod_info;
```

Tras esto el binario no deja `__realmain`/`__antimain` sin resolver y sigue sin SIMD.
El `chown root:wheel` también es obligatorio: `kmutil` rechaza un bundle `501:20`.

### Panic al cargar la clase IOKit (NX fault) → kext solo-C

El primer `kmutil load` con una clase `IOService` **colgó la máquina**. El `.panic`
mostró un **Kernel NX fault** dentro de `OSKext::load`, antes de `start()`: un salto a
una página no ejecutable (`0x…980`, dentro de `__DATA`). Causa: enlazar a mano una clase
C++ IOKit con `ld -kext` deja la **vtable de `IOService`/`OSMetaClass` sin ligar bien**;
el kernel de Tahoe la construye con `kmutil create` y un parcheo de vtables que el enlace
manual no hace. La llamada virtual a `registerService()` (`callq *0x5b0(%rax)`) saltaba a
basura.

Decisión: para la Fase 0 **no hace falta IOKit**. El kext de laboratorio pasó a ser
**solo-C**: sin `OSMetaClass`, sin `IOService`, sin personalidad. `kmod_info.start` apunta
directo a una función C que llama a Rust y a `IOLog`; `stop` limpia. El binario ahora solo
importa `_IOLog` (cero vtables), lo que elimina toda esa clase de fallo.

Prueba de carga segura: `sudo kext/lab-load/load-test.sh` carga, lee el log y descarga en
un solo paso, con `timeout` para no colgar la terminal. Si un kext llegara a hacer panic al
cargar, ningún script alcanza a descargarlo; por eso se evita IOKit y se corre `verify.py`
antes.

### Carga de kexts en este Tahoe x86_64 (OCLP): diferida a reinicio

En esta máquina las kexts de terceros **no cargan en caliente**. La secuencia real
observada:

1. Firma ad-hoc sin Team ID → syspolicy nunca recuerda la aprobación por ruta y
   `kmutil load` pide permiso en cada intento, con cualquier ruta.
2. Con SIP `Kext Signing: disabled`, el flag **`kmutil load -z`** (`--no-authorization`)
   salta ese chequeo.
3. Entonces `kmutil load -z` responde **`Loading extension(s): … requires a reboot`**:
   la kext queda **encolada en la colección auxiliar** y solo se activa **al reiniciar**.

Flujo de prueba (`install-test.sh`, dos pasos con reinicio en medio):

```sh
sudo kext/lab-load/install-test.sh install   # instala en /Library/Extensions y encola
# reiniciar
sudo kext/lab-load/install-test.sh check      # lee el log de arranque y desinstala
```

El warning `failed to create bundle … 20261202-145513` es una ruta muerta que
`kmutil` recuerda; es **no fatal** (la kext igual entra en `newAuxiliaryContents`).

### La AKC manual no cargó; se pasa a inyección por OpenCore (USB)

Reconstruir la AKC a mano con `kmutil create -z` sí la regeneró, pero el arranque
**no la honró**: la kext de laboratorio no corrió y además HighPoint dejó de cargar
(la AKC manual quedó incompleta para el boot de OCLP). `kmutil rebuild`, que sería
la vía correcta, pide aprobación biométrica y falla en este Mac Pro sin Touch ID.

Decisión (idea de Raimundo): **inyectar la kext por OpenCore**, como Lilu/AMFIPass.
OpenCore la mete en el prelinked antes del kernel, sin AKC, sin aprobación de
syspolicy y sin biometría. Se hace en el **USB OpenCore** (`/Volumes/OPENCORE`,
disk7, removable), no en el EFI interno: si falla, se quita el USB y se arranca
normal, recuperación inmediata.

Pasos hechos:
- Copiada `PolarisProLabLoad.kext` a `EFI/OC/Kexts/` del USB.
- Añadida a `Kernel>Add` del `config.plist` del USB (`Enabled=True`, arch x86_64),
  con respaldo `config.plist.bak-*`.

Pendiente de limpieza del experimento previo: sacar la kext de `/Library/Extensions`
y reconstruir la AKC para recuperar HighPoint (`kmutil rebuild` interactivo).

### Resultado: Rust corrió en el kernel (2026-12-02 16:38)

La inyección por OpenCore se descartó y se revirtió en el USB: una kext sin
personalidad no arranca sola, ni desde la AKC ni desde OpenCore. Hay que pedirla
por nombre. Lo que funcionó:

1. La kext ya estaba en la AKC (de `kmutil create -z`), sin cargar.
2. Se devolvió a `/Library/Extensions` el **mismo binario** (UUID
   `4C75B994-FB9D-379F-86F0-DB6DC3E77312`), para no forzar otro `rebuild`.
3. `sudo kmutil load -b cl.polarispro.lab.load` → en el log del kernel:

```
kernel: (PolarisProLabLoad) PolarisProLabLoad: start en kernel; Rust abi=0x42661948 selftest=0
```

4. `sudo kmutil unload -b cl.polarispro.lab.load` → sin error; `kmutil showloaded`
   ya no la lista. Sin panic.

Causa real del primer panic: `_realmain` apuntaba a `&kmod_info` (datos, NX);
`c_start.o` hace `jmp *_realmain`, así que debe guardar la función de arranque.
Corregido en `Module.cpp`. La clase IOKit probablemente no era culpable.

**Fase 0: cerrada.** Rust `no_std` compilado para kernel carga, corre su autoprueba
MMIO y se descarga en Tahoe 25G342.

Para iterar: cada cambio del binario cambia su UUID y exige `kmutil create -z` +
reinicio para meterlo en la AKC (`rebuild` pide biometría en este equipo).
