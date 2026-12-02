// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
//! Acceso a una Polaris desde espacio de usuario en Linux (fase 3).
//!
//! - [`find_polaris`]: tarjetas en `/sys/bus/pci/devices` con IDs de Polaris10/11/12 y
//!   VegaM (los de `amdgpu_drv.c`, igual que `tools/linux-collect.sh`).
//! - [`MmioMap`]: el BAR de registros (`resource5`) mapeado **solo lectura**. Implementa
//!   [`polaris_pro_core::Mmio`]; una escritura es un error de programa y aborta.
//! - [`DebugfsRegs`]: los mismos registros leídos por amdgpu (`amdgpu_regs`), para comparar.

use std::fs::{self, File};
use std::io;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};

/// IDs de dispositivo de Polaris10/11/12 y VegaM (vendor 1002).
pub const POLARIS_IDS: &[u16] = &[
    0x67c0, 0x67c1, 0x67c2, 0x67c4, 0x67c7, 0x67c8, 0x67c9, 0x67ca, 0x67cc, 0x67cf, 0x67d0, 0x67d4,
    0x67df, 0x6fdf, // Polaris10/20/30
    0x67e0, 0x67e1, 0x67e3, 0x67e7, 0x67e8, 0x67e9, 0x67eb, 0x67ef, 0x67ff, // Polaris11/21
    0x6980, 0x6981, 0x6985, 0x6986, 0x6987, 0x698f, 0x6995, 0x6997, 0x699f, // Polaris12
    0x694c, 0x694e, 0x694f, // VegaM
];

/// BAR de registros en VI/Polaris (`adev->rmmio` usa el BAR 5).
pub const MMIO_BAR: u32 = 5;

#[derive(Clone, Debug)]
pub struct PciDevice {
    pub path: PathBuf,
    pub bdf: String,
    pub device: u16,
    pub driver: Option<String>,
}

fn read_hex(path: &Path) -> io::Result<u32> {
    let text = fs::read_to_string(path)?;
    u32::from_str_radix(text.trim().trim_start_matches("0x"), 16)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Polaris presentes en `root` (normalmente `/sys/bus/pci/devices`).
pub fn find_polaris(root: &Path) -> io::Result<Vec<PciDevice>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        if read_hex(&path.join("vendor")).ok() != Some(0x1002) {
            continue;
        }
        let Ok(device) = read_hex(&path.join("device")) else {
            continue;
        };
        let device = device as u16;
        if !POLARIS_IDS.contains(&device) {
            continue;
        }
        let driver = fs::read_link(path.join("driver"))
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()));
        let bdf = path.file_name().unwrap().to_string_lossy().into_owned();
        out.push(PciDevice {
            path,
            bdf,
            device,
            driver,
        });
    }
    out.sort_by(|a, b| a.bdf.cmp(&b.bdf));
    Ok(out)
}

const PROT_READ: i32 = 1;
const MAP_SHARED: i32 = 1;
const MAP_FAILED: *mut core::ffi::c_void = !0usize as *mut core::ffi::c_void;

extern "C" {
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

/// BAR de MMIO mapeado solo lectura.
pub struct MmioMap {
    base: *const u32,
    len: usize,
    _file: File,
}

impl MmioMap {
    pub fn open(dev: &PciDevice) -> io::Result<Self> {
        let file = File::open(dev.path.join(format!("resource{MMIO_BAR}")))?;
        let len = file.metadata()?.len() as usize;
        if len == 0 || !len.is_multiple_of(4) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "BAR de tamaño raro",
            ));
        }
        use std::os::fd::AsRawFd;
        // SAFETY: mapeo de un archivo de recurso PCI, solo lectura; se libera en Drop.
        let base = unsafe {
            mmap(
                core::ptr::null_mut(),
                len,
                PROT_READ,
                MAP_SHARED,
                file.as_raw_fd(),
                0,
            )
        };
        if base == MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            base: base as *const u32,
            len,
            _file: file,
        })
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl Drop for MmioMap {
    fn drop(&mut self) {
        // SAFETY: base y len vienen de un mmap exitoso.
        unsafe { munmap(self.base as *mut core::ffi::c_void, self.len) };
    }
}

impl polaris_pro_core::Mmio for MmioMap {
    fn read32(&self, byte_offset: u32) -> u32 {
        // RegisterWindow ya comprobó alineación y límite.
        // SAFETY: offset dentro del mapeo y alineado a 4; lectura volátil del BAR.
        unsafe { core::ptr::read_volatile(self.base.add(byte_offset as usize / 4)) }
    }

    fn write32(&self, byte_offset: u32, _value: u32) {
        panic!("MmioMap es solo lectura (escritura en {byte_offset:#x})");
    }
}

/// Un archivo de registros de amdgpu en `debugfs/dri/N/` (lecturas hechas por amdgpu,
/// con sus propios bloqueos): `amdgpu_regs` (MMIO), `amdgpu_regs_smc`, `amdgpu_regs_pcie`.
pub struct DebugfsRegs(File);

/// Carpeta `dri/N` de la tarjeta: la que nombra su BDF.
pub fn dri_dir(debugfs: &Path, dev: &PciDevice) -> io::Result<PathBuf> {
    for entry in fs::read_dir(debugfs.join("dri"))? {
        let dir = entry?.path();
        let name = fs::read_to_string(dir.join("name")).unwrap_or_default();
        if name.contains(&dev.bdf) {
            return Ok(dir);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "sin dri/N para esta tarjeta",
    ))
}

impl DebugfsRegs {
    /// `amdgpu_regs`: registros MMIO; el offset es en bytes.
    pub fn open(debugfs: &Path, dev: &PciDevice) -> io::Result<Self> {
        Self::open_named(debugfs, dev, "amdgpu_regs")
    }

    /// Otro espacio de registros. En `amdgpu_regs_smc` y `amdgpu_regs_pcie` el offset es
    /// la dirección del registro indirecto, y amdgpu exige que sea múltiplo de 4.
    pub fn open_named(debugfs: &Path, dev: &PciDevice, file: &str) -> io::Result<Self> {
        Ok(Self(File::open(dri_dir(debugfs, dev)?.join(file))?))
    }

    pub fn read32(&self, byte_offset: u32) -> io::Result<u32> {
        let mut b = [0u8; 4];
        self.0.read_exact_at(&mut b, byte_offset as u64)?;
        Ok(u32::from_le_bytes(b))
    }
}

/// Temperatura del núcleo en °C a partir de `CG_MULT_THERMAL_STATUS` (SMC), como
/// `smu7_thermal_get_temperature`. Linux también mira el bit 9 de `CTF_TEMP`, pero el
/// campo mide 9 bits (máscara `0x3fe00`), así que ese caso no ocurre.
pub fn ctf_temp_celsius(cg_mult_thermal_status: u32) -> Option<u32> {
    use polaris_regs::smu_7_1_3::fields::CG_MULT_THERMAL_STATUS::CTF_TEMP;
    let t = CTF_TEMP.get(cg_mult_thermal_status);
    (t & 0x200 == 0).then_some(t & 0x1ff)
}

/// Velocidad del enlace PCIe en GT/s a partir de `PCIE_LC_SPEED_CNTL.LC_CURRENT_DATA_RATE`.
pub fn pcie_rate_gts(pcie_lc_speed_cntl: u32) -> Option<f32> {
    use polaris_regs::bif_5_0::fields::PCIE_LC_SPEED_CNTL::LC_CURRENT_DATA_RATE;
    match LC_CURRENT_DATA_RATE.get(pcie_lc_speed_cntl) {
        0 => Some(2.5),
        1 => Some(5.0),
        2 => Some(8.0),
        _ => None,
    }
}

/// `current_link_speed` de sysfs ("8.0 GT/s PCIe") en GT/s.
pub fn parse_link_speed(text: &str) -> Option<f32> {
    text.split_whitespace().next()?.parse().ok()
}

/// Dirección en SRAM del SMC de `SMU7_Firmware_Header.Version` (smu7.h: cabecera en
/// 0x20000, `Version` tras `Digest[5]`).
pub const SMC_FW_HEADER_VERSION: u32 = 0x2_0000 + 5 * 4;

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_device(root: &Path, bdf: &str, vendor: &str, device: &str) {
        let d = root.join(bdf);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("vendor"), format!("{vendor}\n")).unwrap();
        fs::write(d.join("device"), format!("{device}\n")).unwrap();
    }

    #[test]
    fn decoders() {
        assert_eq!(ctf_temp_celsius(45 << 9), Some(45));
        assert_eq!(ctf_temp_celsius((45 << 9) | 0x1ff), Some(45)); // ASIC_MAX_TEMP no cuenta
        assert_eq!(pcie_rate_gts(2 << 13), Some(8.0));
        assert_eq!(pcie_rate_gts(3 << 13), None);
        assert_eq!(parse_link_speed("8.0 GT/s PCIe\n"), Some(8.0));
        assert_eq!(parse_link_speed("Unknown"), None);
    }

    #[test]
    fn finds_only_polaris() {
        let root = std::env::temp_dir().join(format!("polaris-pci-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fake_device(&root, "0000:02:00.0", "0x1002", "0x67df"); // RX 580
        fake_device(&root, "0000:03:00.0", "0x1002", "0x687f"); // Vega 10
        fake_device(&root, "0000:04:00.0", "0x10de", "0x67df"); // NVIDIA con el mismo id
        let found = find_polaris(&root).unwrap();
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].bdf.as_str(), found[0].device),
            ("0000:02:00.0", 0x67df)
        );
        assert_eq!(found[0].driver, None);
    }
}
