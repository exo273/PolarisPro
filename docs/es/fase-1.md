# Fase 1: plugin Metal con backend falso

[Hoja de ruta](hoja-de-ruta.md) · [Plan técnico](plan.md)

## C1: familias Metal 3 y Metal 4 en un proceso de prueba (hecho)

`plugin/family-shim/` es una librería que se carga solo en una app de prueba, con
`DYLD_INSERT_LIBRARIES`. No se instala en `/Library/GPUBundles` ni toca WindowServer.

```sh
plugin/family-shim/run.sh
```

| Familia | Sin shim | Con shim |
|---|---|---|
| Common3, Mac2 | sí | sí |
| Metal3 (5001) | no | sí |
| Metal4 (5002) | no | sí |
| Apple7 | no | no |

Cómo funciona (Tahoe 26.7.3):

1. `-[_MTLDevice initGPUFamilySupport]` arma la lista de familias con `-[device featureProfile]`.
2. El driver Bronze de Polaris da `0x2711`. El shim lo cambia a `0x2712`, el perfil de
   Vega y Navi, que trae Metal3. Se engancha justo antes de armar la lista, porque la
   clase `BronzeMtlDevice` recién se carga al crear el dispositivo.
3. Ningún perfil Mac trae Metal4. El shim responde «sí» a `supportsFamily:` con 5002.
   Solo cambia esa pregunta: el arreglo interno de familias no lleva 5002. Si Metal lo
   consulta por otro lado, no lo verá.

**Es solo la etiqueta.** El driver actual no tiene mesh, ray tracing ni objetos MTL4.
Una app que confíe en la etiqueta y use esas funciones va a fallar. Sirve para
desarrollar el plugin (C2), no para usar Metal 3 o 4.

Si una versión de macOS cambia `_MTLDevice`, el shim no instala nada y lo dice en el log.

## Pendiente

- **C2:** objetos MTL4 (cola, allocator, command buffer, argument table, compiler) sobre
  memoria de CPU.
- **C3:** cómo descubre MPSCore el plugin MPS de un driver.
