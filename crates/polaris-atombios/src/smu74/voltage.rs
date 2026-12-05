// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Voltajes de cada nivel, como `polaris10_get_dependency_volt_by_clk`.
//!
//! Lo que amdgpu decide antes de armar los niveles:
//! - [`VoltageSetup::new`]: quién controla VDDCI y MVDD (`smu7_init_dpm_defaults`), con
//!   los "caps" de la tabla PowerPlay y los objetos de `VoltageObjectInfo` v3.1; la tabla
//!   de VDDCI (`smu7_construct_voltage_tables`) y los voltajes de arranque de FirmwareInfo.
//! - [`DepTable::sclk`] / [`DepTable::mclk`]: las tablas de dependencia reloj → voltaje
//!   con el voltaje real de la tabla de búsqueda
//!   (`smu7_patch_voltage_dependency_tables_with_lookup_table`).
//!
//! Los voltajes `0xff01..0xff08` de la tabla de búsqueda son IDs de fuga: amdgpu los
//! cambia por el voltaje que mide para este chip (EVV, con fusibles de la GPU). Sin
//! hardware no se puede, así que quien llama da esos voltajes.

use crate::powerplay::PowerPlay;
use crate::{AtomBios, DataTable, Error};

/// `VOLTAGE_SCALE`, `VDDC_SHIFT`, `VDDCI_SHIFT`, `PHASES_SHIFT` (hwmgr.h, smu74.h).
pub const VOLTAGE_SCALE: u32 = 4;
pub const VDDCI_SHIFT: u32 = 15;
pub const PHASES_SHIFT: u32 = 30;
/// `VDDC_VDDCI_DELTA` de polaris10_smumgr.c, en mV.
pub const VDDC_VDDCI_DELTA: u16 = 200;

pub const VOLTAGE_TYPE_VDDC: u8 = 1;
pub const VOLTAGE_TYPE_MVDDC: u8 = 2;
pub const VOLTAGE_TYPE_VDDCI: u8 = 4;
pub const VOLTAGE_OBJ_GPIO_LUT: u8 = 0;
pub const VOLTAGE_OBJ_SVID2: u8 = 7;

/// Bits de `usPlatformCaps` (pptable_v1_0.h).
pub const CAP_MVDD_CONTROL: u32 = 0x1000;
pub const CAP_VDDCI_CONTROL: u32 = 0x8000;

/// Primer ID de fuga (`ATOM_VIRTUAL_VOLTAGE_ID0`).
pub const LEAKAGE_ID_FIRST: u16 = 0xff01;
pub const LEAKAGE_ID_LAST: u16 = 0xff08;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Control {
    None,
    Gpio,
    Svid2,
}

/// Lista corta de voltajes en mV (`pp_atomctrl_voltage_table`, hasta 32 entradas).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VoltageTable {
    values: [u16; 32],
    count: usize,
}

impl VoltageTable {
    pub const fn empty() -> Self {
        Self {
            values: [0; 32],
            count: 0,
        }
    }

    pub fn values(&self) -> &[u16] {
        &self.values[..self.count]
    }

    fn push(&mut self, v: u16) {
        if self.count < self.values.len() {
            self.values[self.count] = v;
            self.count += 1;
        }
    }

    /// `phm_trim_voltage_table`: quita repetidos, deja el orden.
    fn trim(&mut self) {
        let mut out = Self::empty();
        for &v in self.values() {
            if !out.values().contains(&v) {
                out.push(v);
            }
        }
        *self = out;
    }

    /// `smu7_trim_voltage_table_to_fit_state_table`: si hay más de `max`, se queda con
    /// los últimos `max`.
    fn fit(&mut self, max: usize) {
        if self.count > max {
            let skip = self.count - max;
            self.values.copy_within(skip..self.count, 0);
            self.count = max;
        }
    }

    /// `phm_find_closest_vddci`: el primero `>= v`; si ninguno, el último.
    pub fn closest(&self, v: u16) -> u16 {
        self.values()
            .iter()
            .copied()
            .find(|&x| x >= v)
            .or_else(|| self.values().last().copied())
            .unwrap_or(0)
    }
}

/// Busca un objeto de `VoltageObjectInfo` v3.1 (`atomctrl_lookup_voltage_type_v3`).
/// Devuelve su offset en la ROM.
pub fn voltage_object(bios: &AtomBios<'_>, vtype: u8, mode: u8) -> Result<Option<usize>, Error> {
    let rom = bios.rom();
    let base = bios.data_table(DataTable::VoltageObjectInfo)?;
    let h = bios.table_header(DataTable::VoltageObjectInfo)?;
    if h.format_rev != 3 {
        return Err(Error::UnsupportedRevision(
            DataTable::VoltageObjectInfo,
            h.format_rev,
            h.content_rev,
        ));
    }
    let size = usize::from(h.size);
    let mut off = 4;
    while off + 4 <= size {
        let o = base + off;
        let obj_size = usize::from(rom.u16(o + 2)?);
        if obj_size < 4 || off + obj_size > size {
            break;
        }
        if rom.u8(o)? == vtype && rom.u8(o + 1)? == mode {
            return Ok(Some(o));
        }
        off += obj_size;
    }
    Ok(None)
}

/// `atomctrl_get_voltage_table_v3` para un objeto GPIO_LUT (`ATOM_GPIO_VOLTAGE_OBJECT_V3`:
/// cabecera, id de GPIO, entradas, retardo, reservado, máscara, y filas de 6 bytes).
pub fn gpio_lut(bios: &AtomBios<'_>, vtype: u8) -> Result<Option<VoltageTable>, Error> {
    let Some(o) = voltage_object(bios, vtype, VOLTAGE_OBJ_GPIO_LUT)? else {
        return Ok(None);
    };
    let rom = bios.rom();
    let n = usize::from(rom.u8(o + 5)?);
    let mut t = VoltageTable::empty();
    for i in 0..n.min(32) {
        t.push(rom.u16(o + 12 + 6 * i + 4)?);
    }
    Ok(Some(t))
}

/// Voltajes de arranque de `ATOM_FIRMWARE_INFO_V2_2`, en mV.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BootVoltages {
    pub vddc: u16,
    pub vddci: u16,
    pub mvdd: u16,
}

pub fn boot_voltages(bios: &AtomBios<'_>) -> Result<BootVoltages, Error> {
    let rom = bios.rom();
    let base = bios.data_table(DataTable::FirmwareInfo)?;
    let h = bios.table_header(DataTable::FirmwareInfo)?;
    if (h.format_rev, h.content_rev) < (2, 2) || h.size < 0x5e {
        return Err(Error::UnsupportedRevision(
            DataTable::FirmwareInfo,
            h.format_rev,
            h.content_rev,
        ));
    }
    Ok(BootVoltages {
        vddc: rom.u16(base + 0x2e)?,
        vddci: rom.u16(base + 0x4e)?,
        mvdd: rom.u16(base + 0x5c)?,
    })
}

/// Lo que amdgpu fija antes de armar los niveles.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VoltageSetup {
    pub vddci_control: Control,
    pub mvdd_control: Control,
    pub vddci_table: VoltageTable,
    /// `mvdd_voltage_table`; vacía si MVDD no tiene control.
    pub mvdd_table: VoltageTable,
    pub boot: BootVoltages,
}

/// `SMU74_MAX_LEVELS_VDDCI` y `SMU74_MAX_LEVELS_MVDD`.
const MAX_LEVELS_VDDCI: usize = 8;
const MAX_LEVELS_MVDD: usize = 4;

impl VoltageSetup {
    pub fn new(bios: &AtomBios<'_>, pp: &PowerPlay<'_>) -> Result<Self, Error> {
        let caps = pp.platform_caps;
        // Para VDDCI y MVDD amdgpu prueba primero GPIO_LUT y después SVID2.
        let control = |vtype, cap: u32| -> Result<Control, Error> {
            if caps & cap == 0 {
                Ok(Control::None)
            } else if voltage_object(bios, vtype, VOLTAGE_OBJ_GPIO_LUT)?.is_some() {
                Ok(Control::Gpio)
            } else if voltage_object(bios, vtype, VOLTAGE_OBJ_SVID2)?.is_some() {
                Ok(Control::Svid2)
            } else {
                Ok(Control::None)
            }
        };
        let vddci_control = control(VOLTAGE_TYPE_VDDCI, CAP_VDDCI_CONTROL)?;
        let mvdd_control = control(VOLTAGE_TYPE_MVDDC, CAP_MVDD_CONTROL)?;
        let mut vddci_table = match vddci_control {
            Control::Gpio => gpio_lut(bios, VOLTAGE_TYPE_VDDCI)?.unwrap_or(VoltageTable::empty()),
            Control::Svid2 => {
                // phm_get_svi2_vddci_voltage_table: el VDDCI de cada nivel de memoria.
                let mut t = VoltageTable::empty();
                for l in pp.mclk_levels()?.iter() {
                    t.push(l?.vddci);
                }
                t.trim();
                t
            }
            Control::None => VoltageTable::empty(),
        };
        vddci_table.fit(MAX_LEVELS_VDDCI);
        let mut mvdd_table = match mvdd_control {
            Control::Gpio => gpio_lut(bios, VOLTAGE_TYPE_MVDDC)?.unwrap_or(VoltageTable::empty()),
            Control::Svid2 => {
                // phm_get_svi2_mvdd_voltage_table: el MVDD de cada nivel de memoria.
                let mut t = VoltageTable::empty();
                for l in pp.mclk_levels()?.iter() {
                    t.push(l?.mvdd);
                }
                t.trim();
                t
            }
            Control::None => VoltageTable::empty(),
        };
        mvdd_table.fit(MAX_LEVELS_MVDD);
        Ok(Self {
            vddci_control,
            mvdd_control,
            vddci_table,
            mvdd_table,
            boot: boot_voltages(bios)?,
        })
    }
}

/// Fila de una tabla de dependencia, ya con el voltaje real.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DepEntry {
    /// 10 kHz.
    pub clk: u32,
    /// mV.
    pub vddc: u16,
    pub vddci: u16,
    pub mvdd: u16,
}

/// Tabla de dependencia de hasta 16 filas.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DepTable {
    entries: [DepEntry; 16],
    count: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VoltError {
    Rom(Error),
    /// Índice fuera de la tabla de búsqueda de VDDC.
    BadIndex(u8),
    /// ID de fuga que quien llama no resolvió.
    Leakage(u16),
    Empty,
}

impl From<Error> for VoltError {
    fn from(e: Error) -> Self {
        VoltError::Rom(e)
    }
}

impl DepTable {
    pub fn entries(&self) -> &[DepEntry] {
        &self.entries[..self.count]
    }

    fn push(&mut self, e: DepEntry) {
        if self.count < self.entries.len() {
            self.entries[self.count] = e;
            self.count += 1;
        }
    }

    fn vddc(
        pp: &PowerPlay<'_>,
        index: u8,
        leakage: &dyn Fn(u16) -> Option<u16>,
    ) -> Result<u16, VoltError> {
        let lookup = pp.vddc_lookup()?;
        let v = lookup
            .get(usize::from(index))
            .map_err(|_| VoltError::BadIndex(index))?
            .vdd;
        if (LEAKAGE_ID_FIRST..=LEAKAGE_ID_LAST).contains(&v) {
            leakage(v).ok_or(VoltError::Leakage(v))
        } else {
            Ok(v)
        }
    }

    /// `vdd_dep_on_sclk`. La tabla de sclk de Polaris no trae VDDCI ni MVDD (quedan en 0).
    pub fn sclk(
        pp: &PowerPlay<'_>,
        leakage: &dyn Fn(u16) -> Option<u16>,
    ) -> Result<Self, VoltError> {
        let mut t = Self {
            entries: [DepEntry::default(); 16],
            count: 0,
        };
        for l in pp.sclk_levels()?.iter() {
            let l = l?;
            t.push(DepEntry {
                clk: l.sclk,
                vddc: Self::vddc(pp, l.vddc_index, leakage)?,
                vddci: 0,
                mvdd: 0,
            });
        }
        Ok(t)
    }

    /// `vdd_dep_on_mclk`.
    pub fn mclk(
        pp: &PowerPlay<'_>,
        leakage: &dyn Fn(u16) -> Option<u16>,
    ) -> Result<Self, VoltError> {
        let mut t = Self {
            entries: [DepEntry::default(); 16],
            count: 0,
        };
        for l in pp.mclk_levels()?.iter() {
            let l = l?;
            t.push(DepEntry {
                clk: l.mclk,
                vddc: Self::vddc(pp, l.vddc_index, leakage)?,
                vddci: l.vddci,
                mvdd: l.mvdd,
            });
        }
        Ok(t)
    }

    /// Relojes de los niveles DPM, sin repetidos seguidos (`smu7_setup_dpm_tables_v1`).
    pub fn dpm_clocks(&self) -> impl Iterator<Item = u32> + '_ {
        self.entries()
            .iter()
            .enumerate()
            .filter(|&(i, e)| i == 0 || self.entries[i - 1].clk != e.clk)
            .map(|(_, e)| e.clk)
    }
}

/// `SMU_VoltageLevel` y MVDD de un nivel (`polaris10_get_dependency_volt_by_clk`).
///
/// Diferencia con amdgpu: si `clock` pasa del último reloj de la tabla, amdgpu lee una
/// fila más allá del final para VDDCI y MVDD, y pone el VDDCI en el campo de VDDC. Eso
/// no pasa con los relojes de la propia tabla; aquí se usa la última fila.
pub fn min_voltage(s: &VoltageSetup, dep: &DepTable, clock: u32) -> Result<(u32, u32), VoltError> {
    let e = dep.entries();
    let row = e
        .iter()
        .find(|r| r.clk >= clock)
        .or(e.last())
        .ok_or(VoltError::Empty)?;
    let mut v = u32::from(row.vddc) * VOLTAGE_SCALE;
    let vddci = if s.vddci_control == Control::None {
        s.boot.vddci
    } else if row.vddci != 0 {
        row.vddci
    } else {
        s.vddci_table
            .closest(row.vddc.wrapping_sub(VDDC_VDDCI_DELTA))
    };
    v |= (u32::from(vddci) * VOLTAGE_SCALE) << VDDCI_SHIFT;
    v |= 1 << PHASES_SHIFT;
    let mvdd = if s.mvdd_control == Control::None {
        u32::from(s.boot.mvdd) * VOLTAGE_SCALE
    } else {
        u32::from(row.mvdd) * VOLTAGE_SCALE
    };
    Ok((v, mvdd))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(vddci: &[u16]) -> VoltageSetup {
        let mut t = VoltageTable::empty();
        for &v in vddci {
            t.push(v);
        }
        VoltageSetup {
            vddci_control: Control::Gpio,
            mvdd_control: Control::None,
            vddci_table: t,
            mvdd_table: VoltageTable::empty(),
            boot: BootVoltages {
                vddc: 1150,
                vddci: 1000,
                mvdd: 1500,
            },
        }
    }

    #[test]
    fn packs_like_amdgpu() {
        let s = setup(&[800, 850, 900, 950]);
        let mut dep = DepTable {
            entries: [DepEntry::default(); 16],
            count: 0,
        };
        dep.push(DepEntry {
            clk: 30000,
            vddc: 750,
            vddci: 800,
            mvdd: 1000,
        });
        dep.push(DepEntry {
            clk: 141_100,
            vddc: 1150,
            vddci: 0,
            mvdd: 0,
        });
        // Nivel con VDDCI propio: 750*4 | (800*4)<<15 | 1<<30; MVDD de arranque.
        assert_eq!(
            min_voltage(&s, &dep, 30000),
            Ok((3000 | (3200 << 15) | (1 << 30), 6000))
        );
        // Sin VDDCI: el primero >= 1150-200 = 950.
        assert_eq!(
            min_voltage(&s, &dep, 141_100).unwrap().0,
            4600 | (3800 << 15) | (1 << 30)
        );
        assert_eq!(s.vddci_table.closest(2000), 950);
    }

    #[test]
    fn trims_and_fits() {
        let mut t = VoltageTable::empty();
        for v in [800, 800, 850, 900, 900, 950] {
            t.push(v);
        }
        t.trim();
        assert_eq!(t.values(), &[800, 850, 900, 950]);
        t.fit(2);
        assert_eq!(t.values(), &[900, 950]);
    }

    #[test]
    fn real_rom_if_present() {
        extern crate std;
        let Ok(image) = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../target/vbios/polaris.rom"
        )) else {
            return;
        };
        let bios = AtomBios::new(&image).unwrap();
        let pp = PowerPlay::new(&bios).unwrap();
        let s = VoltageSetup::new(&bios, &pp).unwrap();
        // Nitro+: VDDCI por GPIO (800..950 mV); MVDD sin control (cap apagado).
        assert_eq!(s.vddci_control, Control::Gpio);
        assert_eq!(s.vddci_table.values(), &[800, 850, 900, 950]);
        assert_eq!(s.mvdd_control, Control::None);
        assert!(s.mvdd_table.values().is_empty());
        // La tabla de sclk tiene IDs de fuga: sin resolverlos, error.
        assert_eq!(
            DepTable::sclk(&pp, &|_| None).err(),
            Some(VoltError::Leakage(0xff02))
        );
        let m = DepTable::mclk(&pp, &|_| None).unwrap();
        let vddc: std::vec::Vec<u16> = m.entries().iter().map(|e| e.vddc).collect();
        assert_eq!(vddc, [750, 800, 950]);
    }
}
