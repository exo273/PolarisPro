# Fase 6: referencia de cómputo gfx803, sin GPU

`verify_probe.py` coteja el ensamblador y la ISA cruda de las tres sondas de
firma contra los SHA-256 fijados del árbol histórico de la etapa N. Sirve
para verificar el binario del repositorio o comparar un `.bin` candidato
(por ejemplo, el `.text` extraído al volver a ensamblar la sonda). No requiere
LLVM, Vulkan, ROCm ni acceso al dispositivo; solo Python 3. La sonda es ISA
GCN cruda, **no** un objeto HSA, SPIR-V ni un shader compilado por RADV.

```sh
cd ~/Proyectos/PolarisPro && python3 -B research/phase6-compute/verify_probe.py flat
```

Otras variantes: `mubuf`, `smem`. Para verificar otro fichero de ISA, añade
`--binary /ruta/sonda.bin`; para cotejar un fichero de ensamblador distinto
al del árbol de trabajo, añade `--source /ruta/sonda.s`. Se exige igualdad
de bytes (también en la fuente, incluidos comentarios y finales de línea),
no solamente una firma embebida o el tamaño. Código de salida `0`: emite
JSON con la identidad y referencia histórica; `1`: archivo ausente,
ilegible o distinto, sin JSON; `2`: argumentos inválidos.

## Qué respalda la referencia

| Variante | Etapa Linux | Firma esperada | Fence esperada | ISA |
| --- | --- | --- | --- | --- |
| FLAT | N2 | `0x4b495100` | `0x52` | 32 B |
| MUBUF | N3 | `0x4b495101` | `0x53` | 36 B |
| SMEM | N4 | `0x4b495102` | `0x54` | 32 B |

- Binarios y fuentes: árbol Git `dae7a50bf2e5c988092a8ba45f8f1b03eadf8dcf`,
  `crates/polaris-linux/src/shaders/`.
- Evidencia: [fase 4, corrida `20261204-233315`](../../docs/es/fase-4.md#corrida-20261204-233315-primer-shader-ejecutado-en-la-rx-580),
  registrada en `497ad99e74f1fd1f130de66317e11f1833e4e22a`. Es el resumen histórico
  del repositorio, no una nueva lectura ni una verificación del log original.
- En aquella RX 580, por **Linux VFIO**, las sondas N2–N4 escribieron por el
  anillo **GFX**, VMID 0, tras aplicar el golden de GFX. El criterio del
  código exige firma, guarda `0xcafedead` intacta, fence y RPTR igual al WPTR
  publicado. El control N1, sin golden, alcanzó la fence pero no escribió la
  firma. El bucle N5 se excluye del verificador.
- Una coincidencia offline **no** demuestra ejecución en macOS, MEC/KCQ,
  Vulkan, ni autoriza enviar paquetes o habilitar DMA. La fase 6 conserva
  su [criterio de salida](../../docs/es/fase-6.md).

## Pruebas offline

```sh
cd ~/Proyectos/PolarisPro && python3 -B -m unittest discover -s research/phase6-compute -v
```

Las pruebas requieren el objeto Git histórico: leen los blobs reales con
`git show` y comprueban sus SHA-256 de forma independiente. También rechazan
un bit cambiado, bytes truncados o añadidos, una variante del mismo tamaño,
una fuente cambiada, un fichero ausente y la variante de bucle. El
verificador por sí solo no necesita historial Git ni escribe archivos.
