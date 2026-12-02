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

1. Definir y verificar un target/ABI de kernel: `no_std`, `panic=abort`, sin red zone ni uso efectivo de FP/SIMD; inspeccionar instrucciones y relocaciones del objeto final. No basta con un `cargo build` exitoso.
2. Compilar y enlazar una clase `IOService` mínima en C++ con un símbolo Rust (sin allocator todavía). Confirmar que su kext coincide con el SDK/KDK de Tahoe 25G342 y que no reclama la RX 580.
3. Preparar respaldo, rollback y una prueba de carga/descarga supervisada. **No instalar ni cargar el kext en la única GPU** hasta tener una ruta de recuperación comprobada.

Criterio de cierre original: cargar y descargar el kext de laboratorio sin panic. **Pendiente**.
