# Recuperación de macOS por SSH, sin segunda GPU

La RX 580 es la única GPU. SSH desde el teléfono sirve para distinguir una pantalla negra de una máquina que dejó de responder; no restablece el PCIe, no contiene el DMA y no funciona si se cuelga el kernel. `PolarisProUC` sigue en backend software (`IOResources`). Las pruebas que reclaman la RX 580 (`PolarisProOwn`) arrancan solo desde la USB de pruebas y se revierten arrancando desde el EFI interno; ver [fase 6](fase-6.md).

## Ensayo sin tocar la GPU

1. En **Configuración del Sistema → General → Compartir → Sesión remota**, permite solo tu usuario. Usa la red local; no abras el puerto 22 en el router. Si vas a repetir el ensayo, usa una clave Ed25519 del cliente SSH del teléfono y guarda solo su clave pública en el Mac.
2. Desde el teléfono, conectado al mismo Wi-Fi, abre una sesión SSH a la IP LAN del Mac, puerto 22. Antes de aceptar la clave del servidor, compara su huella con `ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub` ejecutado en el Mac.
3. Apaga solo el monitor (no suspendas el Mac). Desde el teléfono, ejecuta `whoami; uptime; sw_vers` y abre una segunda sesión. Con la pantalla disponible para recuperar el equipo, ensaya también un reinicio normal y vuelve a conectar. En equipos Intel no cuentes con SSH antes de desbloquear FileVault si está activo.

## Si hay pantalla negra

- **SSH responde:** guarda `uptime`, el estado del kext con `kmutil showloaded` y el estado del servicio con `ioreg -r -c PolarisProUC`. Si ya confirmaste que el sistema responde, puedes iniciar un reinicio normal. No intentes reiniciar el bus ni descargar el driver gráfico desde SSH.
- **SSH no responde:** comprueba primero la red y la IP. Si el Mac tampoco responde localmente, SSH no es una vía de recuperación. El último recurso es el botón físico de encendido, con riesgo de perder datos no guardados. Conserva una vía de arranque local funcional en OpenCore y el USB de rescate; no pruebes cambios de EFI o de GPU en el mismo ensayo.
