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

Criterio de cierre original: cargar y descargar el kext de laboratorio sin panic. **Pendiente**.
