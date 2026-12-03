// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
//! Acceso a la Polaris por VFIO (fase 3.3), sin amdgpu.
//!
//! Sigue `include/uapi/linux/vfio.h`: contenedor `/dev/vfio/vfio`, grupo IOMMU
//! `/dev/vfio/N` (o `noiommu-N` sin IOMMU), dispositivo por su BDF. Se usan las
//! regiones (configuración y BAR 5 mapeado) y, con IOMMU real, mapeos DMA de
//! memoria del proceso hacia direcciones IOVA.
//!
//! Un mapeo DMA solo hace que la IOMMU traduzca la IOVA; la GPU todavía necesita
//! GART/VM programados para emitir esa dirección. Sin IOMMU no se permite DMA.

use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};

use crate::PciDevice;

// _IO(';', 100 + n): sin tamaño ni dirección.
const fn vfio_io(n: u64) -> u64 {
    (b';' as u64) << 8 | (100 + n)
}
const VFIO_GET_API_VERSION: u64 = vfio_io(0);
const VFIO_CHECK_EXTENSION: u64 = vfio_io(1);
const VFIO_SET_IOMMU: u64 = vfio_io(2);
const VFIO_GROUP_GET_STATUS: u64 = vfio_io(3);
const VFIO_GROUP_SET_CONTAINER: u64 = vfio_io(4);
const VFIO_GROUP_GET_DEVICE_FD: u64 = vfio_io(6);
const VFIO_DEVICE_GET_REGION_INFO: u64 = vfio_io(8);
const VFIO_IOMMU_GET_INFO: u64 = vfio_io(12);
const VFIO_IOMMU_MAP_DMA: u64 = vfio_io(13);
const VFIO_IOMMU_UNMAP_DMA: u64 = vfio_io(14);

const VFIO_IOMMU_INFO_PGSIZES: u32 = 1;
const VFIO_IOMMU_INFO_CAPS: u32 = 2;
const VFIO_IOMMU_TYPE1_INFO_CAP_IOVA_RANGE: u16 = 1;
const VFIO_DMA_MAP_FLAG_READ: u32 = 1;
const VFIO_DMA_MAP_FLAG_WRITE: u32 = 2;

const VFIO_API_VERSION: i32 = 0;
const VFIO_TYPE1_IOMMU: u64 = 1;
const VFIO_TYPE1V2_IOMMU: u64 = 3;
const VFIO_NOIOMMU_IOMMU: u64 = 8;
const VFIO_GROUP_FLAGS_VIABLE: u32 = 1;

/// Índices de región de `vfio-pci`.
pub const REGION_BAR5: u32 = 5;
pub const REGION_ROM: u32 = 6;
pub const REGION_CONFIG: u32 = 7;

pub const REGION_FLAG_READ: u32 = 1;
pub const REGION_FLAG_WRITE: u32 = 2;
pub const REGION_FLAG_MMAP: u32 = 4;

#[repr(C)]
#[derive(Default)]
struct GroupStatus {
    argsz: u32,
    flags: u32,
}

/// `struct vfio_region_info`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RegionInfo {
    argsz: u32,
    pub flags: u32,
    pub index: u32,
    cap_offset: u32,
    pub size: u64,
    pub offset: u64,
}

extern "C" {
    fn ioctl(fd: i32, req: core::ffi::c_ulong, ...) -> i32;
    fn mmap(
        addr: *mut core::ffi::c_void,
        len: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        off: i64,
    ) -> *mut core::ffi::c_void;
    fn munmap(addr: *mut core::ffi::c_void, len: usize) -> i32;
}

fn check(r: i32, what: &str) -> io::Result<i32> {
    if r < 0 {
        let e = io::Error::last_os_error();
        return Err(io::Error::new(e.kind(), format!("{what}: {e}")));
    }
    Ok(r)
}

/// Rango IOVA admitido por la IOMMU, con `end` inclusivo como en `vfio_iova_range`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IovaRange {
    pub start: u64,
    pub end: u64,
}

/// Lo que el contenedor informa con `VFIO_IOMMU_GET_INFO`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IommuInfo {
    /// Mapa de bits de tamaños de página admitidos.
    pub page_sizes: u64,
    /// Rangos utilizables. Sin la capacidad de rangos, todo el espacio de 64 bits.
    pub ranges: Vec<IovaRange>,
}

/// Ventana IOVA elegida para un plan de DMA; `end` es exclusivo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IovaWindow {
    pub start: u64,
    pub end: u64,
    pub page: u64,
}

fn le32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        b.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

fn le64(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(
        b.get(at..at.checked_add(8)?)?.try_into().ok()?,
    ))
}

/// Interpreta los bytes de `struct vfio_iommu_type1_info` y sus capacidades.
pub fn parse_iommu_info(b: &[u8]) -> Result<IommuInfo, &'static str> {
    let argsz = le32(b, 0).ok_or("cabecera corta")? as usize;
    let b = b.get(..argsz).ok_or("argsz mayor que el búfer")?;
    let flags = le32(b, 4).ok_or("cabecera corta")?;
    let page_sizes = le64(b, 8).ok_or("cabecera corta")?;
    if flags & VFIO_IOMMU_INFO_PGSIZES == 0 || page_sizes == 0 {
        return Err("la IOMMU no informa tamaños de página");
    }
    let mut ranges = None;
    let mut at = if flags & VFIO_IOMMU_INFO_CAPS != 0 {
        le32(b, 16).ok_or("cabecera corta")? as usize
    } else {
        0
    };
    while at != 0 {
        if at < 24 || at % 4 != 0 {
            return Err("capacidad fuera de lugar");
        }
        let id = u16::from_le_bytes(
            b.get(at..at + 2)
                .ok_or("capacidad corta")?
                .try_into()
                .unwrap(),
        );
        let next = le32(b, at + 4).ok_or("capacidad corta")? as usize;
        if id == VFIO_IOMMU_TYPE1_INFO_CAP_IOVA_RANGE {
            let n = le32(b, at + 8).ok_or("capacidad corta")? as usize;
            let mut v = Vec::with_capacity(n.min(64));
            for i in 0..n {
                let p = at + 16 + i * 16;
                let (start, end) = (le64(b, p), le64(b, p + 8));
                let (Some(start), Some(end)) = (start, end) else {
                    return Err("rangos IOVA truncados");
                };
                if end < start {
                    return Err("rango IOVA invertido");
                }
                v.push(IovaRange { start, end });
            }
            ranges = Some(v);
        }
        // El kernel encadena hacia adelante; otra cosa sería un ciclo.
        if next != 0 && next <= at {
            return Err("cadena de capacidades cíclica");
        }
        at = next;
    }
    let ranges = ranges.unwrap_or_else(|| {
        vec![IovaRange {
            start: 0,
            end: u64::MAX,
        }]
    });
    Ok(IommuInfo { page_sizes, ranges })
}

/// Primera ventana de al menos `bytes` dentro de un rango admitido, entre 1 GiB y
/// 2^40. Se evita la memoria baja y se respeta el espacio de 40 bits de GMC 8.
pub fn choose_window(info: &IommuInfo, bytes: u64) -> Option<IovaWindow> {
    const LOW: u64 = 1 << 30;
    const HIGH: u64 = 1 << 40;
    if info.page_sizes == 0 {
        return None;
    }
    let page = 1u64 << info.page_sizes.trailing_zeros();
    if page < 4096 {
        return None;
    }
    info.ranges.iter().find_map(|r| {
        let start = r.start.max(LOW).checked_add(page - 1)? & !(page - 1);
        let end = r.end.saturating_add(1).min(HIGH) & !(page - 1);
        (end > start && end - start >= bytes).then_some(IovaWindow { start, end, page })
    })
}

/// Archivo de grupo en `/dev/vfio` para la tarjeta, y si es del modo sin IOMMU.
pub fn group_path(dev: &PciDevice) -> io::Result<(PathBuf, bool)> {
    let link = fs::read_link(dev.path.join("iommu_group"))
        .map_err(|e| io::Error::new(e.kind(), format!("sin iommu_group: {e}")))?;
    let n = link
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let normal = Path::new("/dev/vfio").join(&n);
    if normal.exists() {
        return Ok((normal, false));
    }
    let noiommu = Path::new("/dev/vfio").join(format!("noiommu-{n}"));
    if noiommu.exists() {
        return Ok((noiommu, true));
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!("no existe /dev/vfio/{n} ni noiommu-{n} (¿vfio-pci enlazado?)"),
    ))
}

/// Un dispositivo abierto por VFIO.
pub struct VfioDevice {
    _container: File,
    _group: File,
    device: File,
    pub noiommu: bool,
}

impl VfioDevice {
    pub fn open(dev: &PciDevice) -> io::Result<Self> {
        Self::open_traced(dev, &mut |_| {})
    }

    /// Como [`VfioDevice::open`], pero avisa antes de cada llamada al kernel. Si la
    /// máquina se cuelga al abrir, el último aviso dice en cuál.
    pub fn open_traced(dev: &PciDevice, step: &mut dyn FnMut(&str)) -> io::Result<Self> {
        let rw = |p: &Path| OpenOptions::new().read(true).write(true).open(p);
        step("abrir /dev/vfio/vfio");
        let container = rw(Path::new("/dev/vfio/vfio"))?;
        let c = container.as_raw_fd();
        // SAFETY: ioctls de VFIO sin argumentos o con un entero, sobre un fd propio.
        let api = check(
            unsafe { ioctl(c, VFIO_GET_API_VERSION as _) },
            "VFIO_GET_API_VERSION",
        )?;
        if api != VFIO_API_VERSION {
            return Err(io::Error::other(format!("API VFIO {api}, se esperaba 0")));
        }
        let (gpath, noiommu) = group_path(dev)?;
        step(&format!("abrir {}", gpath.display()));
        let group = rw(&gpath)?;
        let g = group.as_raw_fd();
        let mut st = GroupStatus {
            argsz: size_of::<GroupStatus>() as u32,
            ..Default::default()
        };
        // SAFETY: st vive durante la llamada y tiene la forma de vfio_group_status.
        check(
            unsafe { ioctl(g, VFIO_GROUP_GET_STATUS as _, &mut st as *mut GroupStatus) },
            "VFIO_GROUP_GET_STATUS",
        )?;
        if st.flags & VFIO_GROUP_FLAGS_VIABLE == 0 {
            return Err(io::Error::other(
                "grupo no viable: todos sus dispositivos deben estar en vfio-pci (también el audio HDMI)",
            ));
        }
        step("VFIO_GROUP_SET_CONTAINER");
        // SAFETY: se pasa un puntero al fd del contenedor, como pide la API.
        check(
            unsafe { ioctl(g, VFIO_GROUP_SET_CONTAINER as _, &c as *const i32) },
            "VFIO_GROUP_SET_CONTAINER",
        )?;
        let iommu = if noiommu {
            VFIO_NOIOMMU_IOMMU
        } else if unsafe { ioctl(c, VFIO_CHECK_EXTENSION as _, VFIO_TYPE1V2_IOMMU) } > 0 {
            VFIO_TYPE1V2_IOMMU
        } else {
            VFIO_TYPE1_IOMMU
        };
        step("VFIO_SET_IOMMU");
        // SAFETY: entero como argumento.
        check(
            unsafe { ioctl(c, VFIO_SET_IOMMU as _, iommu) },
            "VFIO_SET_IOMMU",
        )?;
        let bdf = CString::new(dev.bdf.as_str()).map_err(io::Error::other)?;
        // Aquí vfio-pci prende la tarjeta (sale de D3), la habilita e intenta resetearla.
        step("VFIO_GROUP_GET_DEVICE_FD (vfio-pci habilita la tarjeta)");
        // SAFETY: cadena terminada en cero que vive durante la llamada.
        let fd = check(
            unsafe { ioctl(g, VFIO_GROUP_GET_DEVICE_FD as _, bdf.as_ptr()) },
            "VFIO_GROUP_GET_DEVICE_FD",
        )?;
        // SAFETY: fd nuevo devuelto por el kernel; pasa a ser de este File.
        let device = unsafe { File::from_raw_fd(fd) };
        Ok(Self {
            _container: container,
            _group: group,
            device,
            noiommu,
        })
    }

    pub fn region(&self, index: u32) -> io::Result<RegionInfo> {
        let mut r = RegionInfo {
            argsz: size_of::<RegionInfo>() as u32,
            index,
            ..Default::default()
        };
        // SAFETY: r tiene la forma de vfio_region_info y vive durante la llamada.
        check(
            unsafe {
                ioctl(
                    self.device.as_raw_fd(),
                    VFIO_DEVICE_GET_REGION_INFO as _,
                    &mut r as *mut RegionInfo,
                )
            },
            "VFIO_DEVICE_GET_REGION_INFO",
        )?;
        Ok(r)
    }

    /// Lee un dword de una región con `pread` (sin mapear).
    pub fn read32(&self, region: &RegionInfo, offset: u64) -> io::Result<u32> {
        let mut b = [0u8; 4];
        self.device.read_exact_at(&mut b, region.offset + offset)?;
        Ok(u32::from_le_bytes(b))
    }

    /// Lee `len` bytes de una región.
    pub fn read(&self, region: &RegionInfo, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        self.device.read_exact_at(buf, region.offset + offset)
    }

    /// Mapea el BAR de registros para leer y escribir.
    pub fn map_bar5(&self) -> io::Result<VfioBar> {
        let r = self.region(REGION_BAR5)?;
        if r.flags & REGION_FLAG_MMAP == 0 || r.size == 0 {
            return Err(io::Error::other(format!(
                "BAR5 sin mmap (flags {:#x}, tamaño {})",
                r.flags, r.size
            )));
        }
        const PROT_RW: i32 = 1 | 2;
        const MAP_SHARED: i32 = 1;
        // SAFETY: mapeo de la región del BAR que da VFIO; se libera en Drop.
        let base = unsafe {
            mmap(
                core::ptr::null_mut(),
                r.size as usize,
                PROT_RW,
                MAP_SHARED,
                self.device.as_raw_fd(),
                r.offset as i64,
            )
        };
        if base as isize == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(VfioBar {
            base: base as *mut u32,
            len: r.size as usize,
        })
    }

    /// `VFIO_IOMMU_GET_INFO` del contenedor. Falla sin IOMMU real.
    pub fn iommu_info(&self) -> io::Result<IommuInfo> {
        if self.noiommu {
            return Err(io::Error::other("modo sin IOMMU: DMA no permitido"));
        }
        let c = self._container.as_raw_fd();
        // Primero la cabecera; el kernel corrige argsz si hay capacidades.
        let mut buf = vec![0u64; 3];
        let set_argsz = |buf: &mut [u64], len: usize| {
            buf[0] = (buf[0] & !0xffff_ffff) | len as u64;
        };
        set_argsz(&mut buf, 24);
        for _ in 0..2 {
            // SAFETY: buf es un búfer alineado a 8 de `argsz` bytes que vive en la llamada.
            check(
                unsafe { ioctl(c, VFIO_IOMMU_GET_INFO as _, buf.as_mut_ptr()) },
                "VFIO_IOMMU_GET_INFO",
            )?;
            let want = (buf[0] & 0xffff_ffff) as usize;
            if want <= buf.len() * 8 {
                break;
            }
            buf = vec![0u64; want.div_ceil(8)];
            set_argsz(&mut buf, want);
        }
        let bytes: Vec<u8> = buf.iter().flat_map(|w| w.to_le_bytes()).collect();
        parse_iommu_info(&bytes).map_err(io::Error::other)
    }

    /// Reserva memoria anónima de `len` bytes (múltiplo de página), la fija y la
    /// mapea en `iova` con lectura y escritura del dispositivo. Se desmapea al soltarla.
    pub fn map_dma(&self, iova: u64, len: usize) -> io::Result<DmaBuffer<'_>> {
        if self.noiommu {
            return Err(io::Error::other("modo sin IOMMU: DMA no permitido"));
        }
        if len == 0 || !len.is_multiple_of(4096) || !iova.is_multiple_of(4096) {
            return Err(io::Error::other(
                "DMA: iova y tamaño deben ir alineados a 4 KiB",
            ));
        }
        const PROT_RW: i32 = 1 | 2;
        #[cfg(target_os = "linux")]
        const MAP_PRIVATE_ANON: i32 = 0x02 | 0x20;
        #[cfg(not(target_os = "linux"))]
        const MAP_PRIVATE_ANON: i32 = 0x02 | 0x1000;
        // SAFETY: mapeo anónimo nuevo; se libera en Drop de DmaBuffer.
        let base = unsafe { mmap(core::ptr::null_mut(), len, PROT_RW, MAP_PRIVATE_ANON, -1, 0) };
        if base as isize == -1 {
            return Err(io::Error::last_os_error());
        }
        // Tocar cada página para que exista antes de fijarla.
        // SAFETY: base apunta a len bytes recién mapeados.
        unsafe { core::ptr::write_bytes(base as *mut u8, 0, len) };
        let mut map = DmaMap {
            argsz: size_of::<DmaMap>() as u32,
            flags: VFIO_DMA_MAP_FLAG_READ | VFIO_DMA_MAP_FLAG_WRITE,
            vaddr: base as u64,
            iova,
            size: len as u64,
        };
        // SAFETY: map tiene la forma de vfio_iommu_type1_dma_map y vive en la llamada.
        let r = unsafe {
            ioctl(
                self._container.as_raw_fd(),
                VFIO_IOMMU_MAP_DMA as _,
                &mut map,
            )
        };
        if let Err(e) = check(r, "VFIO_IOMMU_MAP_DMA") {
            // SAFETY: base/len vienen del mmap de arriba.
            unsafe { munmap(base, len) };
            return Err(e);
        }
        Ok(DmaBuffer {
            dev: self,
            base: base as *mut u8,
            len,
            iova,
        })
    }
}

#[repr(C)]
struct DmaMap {
    argsz: u32,
    flags: u32,
    vaddr: u64,
    iova: u64,
    size: u64,
}

#[repr(C)]
struct DmaUnmap {
    argsz: u32,
    flags: u32,
    iova: u64,
    size: u64,
}

/// Memoria del proceso visible para el dispositivo en `iova` a través de la IOMMU.
/// No está en la GART de la GPU hasta que algo la programe ahí.
pub struct DmaBuffer<'a> {
    dev: &'a VfioDevice,
    base: *mut u8,
    len: usize,
    pub iova: u64,
}

impl DmaBuffer<'_> {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Lectura volátil de un dword: el dispositivo puede escribir en cualquier momento.
    pub fn read32(&self, byte_offset: usize) -> u32 {
        assert!(byte_offset.is_multiple_of(4) && byte_offset < self.len);
        // SAFETY: alineado y dentro del mapeo.
        unsafe { core::ptr::read_volatile(self.base.add(byte_offset) as *const u32) }
    }

    pub fn write32(&self, byte_offset: usize, value: u32) {
        assert!(byte_offset.is_multiple_of(4) && byte_offset < self.len);
        // SAFETY: como en read32.
        unsafe { core::ptr::write_volatile(self.base.add(byte_offset) as *mut u32, value) }
    }
}

impl Drop for DmaBuffer<'_> {
    fn drop(&mut self) {
        let mut u = DmaUnmap {
            argsz: size_of::<DmaUnmap>() as u32,
            flags: 0,
            iova: self.iova,
            size: self.len as u64,
        };
        // SAFETY: desmapea exactamente lo que se mapeó; luego se suelta la memoria.
        let r = unsafe {
            ioctl(
                self.dev._container.as_raw_fd(),
                VFIO_IOMMU_UNMAP_DMA as _,
                &mut u,
            )
        };
        if r < 0 || u.size != self.len as u64 {
            // Si la IOMMU sigue apuntando aquí, liberar la memoria permitiría que la GPU
            // escriba en páginas reutilizadas. Mejor perderla.
            eprintln!(
                "DMA: no se pudo desmapear {:#x}; la memoria no se libera",
                self.iova
            );
            return;
        }
        // SAFETY: base/len vienen de mmap en map_dma.
        unsafe { munmap(self.base as *mut core::ffi::c_void, self.len) };
    }
}

/// BAR 5 mapeado por VFIO, con escritura (hace falta para los índices SMC y PCIE).
pub struct VfioBar {
    base: *mut u32,
    len: usize,
}

impl VfioBar {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl Drop for VfioBar {
    fn drop(&mut self) {
        // SAFETY: base y len vienen de un mmap exitoso.
        unsafe { munmap(self.base as *mut core::ffi::c_void, self.len) };
    }
}

impl polaris_pro_core::Mmio for VfioBar {
    fn read32(&self, byte_offset: u32) -> u32 {
        // SAFETY: RegisterWindow comprobó alineación y límite.
        unsafe { core::ptr::read_volatile(self.base.add(byte_offset as usize / 4)) }
    }

    fn write32(&self, byte_offset: u32, value: u32) {
        // SAFETY: como en read32.
        unsafe { core::ptr::write_volatile(self.base.add(byte_offset as usize / 4), value) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ioctl_numbers() {
        // Valores de _IO(';', 100 + n) en vfio.h.
        assert_eq!(VFIO_GET_API_VERSION, 0x3b64);
        assert_eq!(VFIO_GROUP_GET_DEVICE_FD, 0x3b6a);
        assert_eq!(VFIO_DEVICE_GET_REGION_INFO, 0x3b6c);
        assert_eq!(VFIO_IOMMU_GET_INFO, 0x3b70);
        assert_eq!(VFIO_IOMMU_MAP_DMA, 0x3b71);
        assert_eq!(VFIO_IOMMU_UNMAP_DMA, 0x3b72);
        assert_eq!(size_of::<DmaMap>(), 32);
        assert_eq!(size_of::<DmaUnmap>(), 24);
        assert_eq!(size_of::<RegionInfo>(), 32);
    }
}
