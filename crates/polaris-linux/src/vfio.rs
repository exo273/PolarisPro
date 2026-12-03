// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
//! Acceso a la Polaris por VFIO (fase 3.3), sin amdgpu.
//!
//! Sigue `include/uapi/linux/vfio.h`: contenedor `/dev/vfio/vfio`, grupo IOMMU
//! `/dev/vfio/N` (o `noiommu-N` sin IOMMU), dispositivo por su BDF. Aquí solo se usan
//! las regiones: el espacio de configuración y el BAR 5 (registros) mapeado.
//!
//! Sin DMA todavía, así que el modo sin IOMMU basta para leer registros.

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
        assert_eq!(size_of::<RegionInfo>(), 32);
    }
}
