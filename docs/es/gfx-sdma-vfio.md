# Próximo hito GFX/SDMA por VFIO

Estado antes de esta etapa: la corrida `20261203-181949` verificó POST de la RX 580,
firmware MC, ocho registros estables y una prueba acotada de VRAM. No se ejecutó
ningún paquete GFX o SDMA por un anillo Rust.

## Orden y dependencias

1. **Memoria DMA:** fijar páginas de usuario, consultar páginas y rangos IOVA
   admitidos por VFIO y mapearlas con `VFIO_IOMMU_MAP_DMA`. Después hay que darles una
   dirección GPU válida a través de GART/VM. El BAR5 mapeado hoy solo permite MMIO;
   no expone RAM del host a la GPU. Primer ensayo: ida y vuelta del mapeo y
   comprobaciones de límites, sin habilitar motores.
2. **Firmware GFX8 y SDMA v3:** seleccionar y validar PFP/ME/CE/RLC/MEC y SDMA0/1.
   En Polaris10 amdgpu usa `AMDGPU_FW_LOAD_SMU`; leer los archivos no los carga.
   Preparar el búfer de firmware y TOC en memoria direccionable, hacer que el SMU
   cargue los microcódigos y comprobar `UcodeLoadStatus`. Parar si falta alguno.
3. **Anillos GFX y SDMA:** reservar anillo y writeback DMA para cada motor, configurar
   RPTR/WPTR, dirección base y VMID. Reproducir el orden de inicialización de Linux
   y registrar los valores antes y después. No usar direcciones virtuales del proceso
   como si fueran direcciones GPU. Probar primero el anillo SDMA0 con `WRITE_LINEAR`
   y sondeo de un dword writeback, luego el anillo GFX con la prueba de registro
   `SCRATCH_REG0` de amdgpu. Aún no contar eso como fence o interrupción.
4. **Criterio 3.6:** ejecutar escritura y fence con interrupción por ambos motores,
   con writeback e IH/IRQ entregada a VFIO. Un valor visto por sondeo no satisface
   este criterio.

`polaris_linux::gfx_sdma_firmware::prepare` implementa únicamente la selección y
validación offline. `polaris_linux::dma_layout::DmaLayout` calcula rangos alineados,
sin mapearlos todavía a VFIO ni configurar la GART. No hay cambio en el script del
live para GFX/SDMA hasta tener esas piezas y sus pruebas de simulación.

Fuentes consultadas: [vi.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/vi.c),
[gmc_v8_0.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/gmc_v8_0.c),
[amdgpu_ucode.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/amdgpu_ucode.c),
[smu7_smumgr.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/pm/powerplay/smumgr/smu7_smumgr.c),
[gfx_v8_0.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/gfx_v8_0.c),
[sdma_v3_0.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/sdma_v3_0.c)
y [amdgpu_ring.c](https://github.com/torvalds/linux/blob/v6.12/drivers/gpu/drm/amd/amdgpu/amdgpu_ring.c).
Antes de programar el hardware, contrastar el flujo con el kernel CachyOS live
(7.3.5-2-cachyos): esta referencia es Linux v6.12.
