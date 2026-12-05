// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Voltajes de fuga (EVV) de cada chip, como `smu7_get_evv_voltages` en Polaris.
//!
//! La tabla de búsqueda de VDDC trae IDs `0xff01..0xff08` en vez de mV. amdgpu ejecuta la
//! tabla de comandos GetVoltageInfo (80) en modo `ATOM_GET_VOLTAGE_EVV_VOLTAGE` con el
//! sclk del nivel que usa cada ID, y la VBIOS calcula el voltaje con fusibles del chip.
//! En la Nitro+ esa tabla solo lee fusibles del SMU (`SMU_EFUSE_*`) por el par
//! `SMC_IND_INDEX_1`/`DATA_1`; nada más. Los fusibles no cambian, así que basta leerlos
//! una vez en Linux (`polaris-smcdump` los guarda) para calcular todo en cualquier lado.

use crate::atom::{Card, ExecError, Interpreter};
use crate::powerplay::PowerPlay;
use crate::smu74::voltage::{LEAKAGE_ID_FIRST, LEAKAGE_ID_LAST, VOLTAGE_TYPE_VDDC};
use crate::Error;

/// Índice de GetVoltageInfo en la lista maestra de tablas de comandos.
pub const GET_VOLTAGE_INFO: u8 = 80;
const ATOM_GET_VOLTAGE_EVV_VOLTAGE: u32 = 9;
/// `SMC_IND_INDEX_1` / `SMC_IND_DATA_1`, en dwords.
pub const SMC_IND_INDEX_1: u32 = 0x82;
pub const SMC_IND_DATA_1: u32 = 0x83;
/// Primer y último fusible del SMU que se guardan (`SMU_EFUSE_0`..).
pub const EFUSE_FIRST: u32 = 0xc010_0000;
pub const EFUSE_LAST: u32 = 0xc010_01fc;
/// amdgpu activa el clock stretcher por defecto (`PP_CLOCK_STRETCH_MASK` en
/// `amdgpu_pp_feature_mask`) si la tabla PowerTune trae `usClockStretchAmount`.
const CKS_SCLK_BUMP: u32 = 5000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvvError {
    Rom(Error),
    Exec(ExecError),
    /// La tabla leyó un registro SMC que no está en el volcado de fusibles.
    MissingFuse(u32),
    /// La tabla tocó un registro MMIO que no es el par índice/dato del SMC.
    UnexpectedRegister(u32),
    /// amdgpu rechaza voltajes de 0 o de 2 V o más (y aborta todo el cálculo).
    Invalid(u16, u32),
}

impl From<Error> for EvvError {
    fn from(e: Error) -> Self {
        EvvError::Rom(e)
    }
}

/// Fusibles leídos del SMC: dirección → valor.
pub trait Fuses {
    fn fuse(&self, addr: u32) -> Option<u32>;
}

impl<F: Fn(u32) -> Option<u32>> Fuses for F {
    fn fuse(&self, addr: u32) -> Option<u32> {
        self(addr)
    }
}

struct FuseCard<'f> {
    fuses: &'f dyn Fuses,
    index: u32,
    error: Option<EvvError>,
}

impl Card for FuseCard<'_> {
    fn reg_read(&mut self, reg: u32) -> u32 {
        if reg == SMC_IND_DATA_1 {
            match self.fuses.fuse(self.index) {
                Some(v) => return v,
                None => {
                    self.error.get_or_insert(EvvError::MissingFuse(self.index));
                }
            }
        } else if reg == SMC_IND_INDEX_1 {
            return self.index;
        } else {
            self.error.get_or_insert(EvvError::UnexpectedRegister(reg));
        }
        0
    }
    fn reg_write(&mut self, reg: u32, value: u32) {
        if reg == SMC_IND_INDEX_1 {
            self.index = value;
        } else {
            self.error.get_or_insert(EvvError::UnexpectedRegister(reg));
        }
    }
    fn delay_us(&mut self, _us: u32) {}
}

/// `atomctrl_get_voltage_evv_on_sclk_ai` + `phm_get_voltage_evv_on_sclk`: el voltaje en
/// mV para el ID `id` a `sclk` (10 kHz).
pub fn evv_voltage(
    it: &mut Interpreter<'_>,
    fuses: &dyn Fuses,
    id: u16,
    sclk: u32,
) -> Result<u16, EvvError> {
    // GET_VOLTAGE_INFO_INPUT_PARAMETER_V1_3: tipo, modo, ID; luego el sclk.
    let mut ps = [0u32; 16];
    ps[0] =
        u32::from(VOLTAGE_TYPE_VDDC) | (ATOM_GET_VOLTAGE_EVV_VOLTAGE << 8) | (u32::from(id) << 16);
    ps[1] = sclk;
    let mut card = FuseCard {
        fuses,
        index: 0,
        error: None,
    };
    it.execute_table(&mut card, GET_VOLTAGE_INFO, &mut ps)
        .map_err(EvvError::Exec)?;
    if let Some(e) = card.error {
        return Err(e);
    }
    // GET_EVV_VOLTAGE_INFO_OUTPUT_PARAMETER_V1_3.ulVoltageLevel, en 0,01 mV.
    Ok((ps[0] / 100) as u16)
}

/// Un ID de fuga resuelto.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Leakage {
    pub id: u16,
    pub sclk: u32,
    pub mv: u16,
}

/// `smu7_get_evv_voltages` (VDDC, sin VDDGFX): para cada ID `0xff01..0xff08` que use
/// algún nivel de sclk, su voltaje. Los IDs sin nivel se saltan, igual que amdgpu.
/// Devuelve cuántos se llenaron en `out`.
pub fn evv_voltages(
    pp: &PowerPlay<'_>,
    it: &mut Interpreter<'_>,
    fuses: &dyn Fuses,
    out: &mut [Leakage; 8],
) -> Result<usize, EvvError> {
    let lookup = pp.vddc_lookup()?;
    let levels = pp.sclk_levels()?;
    let stretcher = pp.clock_stretch_amount()? != 0;
    let mut n = 0;
    for id in LEAKAGE_ID_FIRST..=LEAKAGE_ID_LAST {
        // phm_get_sclk_for_voltage_evv: el primer nivel cuyo voltaje es este ID.
        let mut sclk = None;
        for l in levels.iter() {
            let l = l?;
            let v = lookup.get(usize::from(l.vddc_index))?.vdd;
            if v == id {
                sclk = Some(l.sclk);
                break;
            }
        }
        let Some(mut sclk) = sclk else { continue };
        if stretcher {
            // Con clock stretcher, si un nivel (salvo el 0) con ese reloj tiene CKS
            // apagado, amdgpu pide el voltaje a 50 MHz más.
            // `enabled` es el bit de CKS de la tabla (cks_enable en amdgpu).
            for l in levels.iter().skip(1) {
                let l = l?;
                if l.sclk == sclk && !l.enabled {
                    sclk += CKS_SCLK_BUMP;
                    break;
                }
            }
        }
        let mv = evv_voltage(it, fuses, id, sclk)?;
        if mv == 0 || mv >= 2000 {
            return Err(EvvError::Invalid(id, u32::from(mv)));
        }
        if mv != id && n < out.len() {
            out[n] = Leakage { id, sclk, mv };
            n += 1;
        }
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_rom_if_present() {
        extern crate std;
        use crate::AtomBios;
        let Ok(image) = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../target/vbios/polaris.rom"
        )) else {
            return;
        };
        let bios = AtomBios::new(&image).unwrap();
        if bios.subsystem() != Ok((0x1da2, 0xe366)) {
            return;
        }
        let pp = PowerPlay::new(&bios).unwrap();
        let mut scratch = std::vec![0u32; 5 * 1024];
        let mut it = Interpreter::new(&image, &mut scratch).unwrap();
        // Con todos los fusibles en 0 la VBIOS da su valor por defecto, 1150 mV.
        let zeros = |_| Some(0);
        let mut out = [Leakage::default(); 8];
        let n = evv_voltages(&pp, &mut it, &zeros, &mut out).unwrap();
        assert_eq!(n, 7);
        assert!(out[..n].iter().all(|l| l.mv == 1150));
        assert_eq!((out[0].id, out[0].sclk), (0xff02, 75100));
        // Solo lee estos dos fusibles: sin ellos, error y no un voltaje inventado.
        let none = |_| None;
        assert_eq!(
            evv_voltage(&mut it, &none, 0xff02, 75100),
            Err(EvvError::MissingFuse(0xc010_0038))
        );
    }
}
