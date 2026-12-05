// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Niveles de enlace PCIe (`SMU74_Discrete_LinkLevel`) y estado ULV (`SMU74_Discrete_Ulv`).
//!
//! - [`PcieCaps`]: lo que soportan la GPU y el puerto donde está conectada
//!   (`amdgpu_device_get_pcie_info`). No sale de la VBIOS: depende de la placa.
//! - [`PcieDpm::new`]: la tabla de velocidades que arma `smu7_setup_default_pcie_table`
//!   desde la tabla PCIe de PowerPlay. La entrada 0 de esa tabla es la de ULV y no es un
//!   nivel; después de los niveles va uno más, el de arranque.
//! - [`link_levels`]: `polaris10_populate_smc_link_level` más el `BifSclkDfs` que pone
//!   `polaris10_init_smc_table`.
//! - [`ulv()`], como `polaris10_populate_ulv_level`.

use super::voltage::{voltage_object, VOLTAGE_OBJ_SVID2, VOLTAGE_TYPE_VDDC};
use crate::powerplay::PowerPlay;
use crate::{AtomBios, Error};

/// `PP_PCIEGen1..3`.
pub const PCIE_GEN1: u8 = 0;
pub const PCIE_GEN2: u8 = 1;
pub const PCIE_GEN3: u8 = 2;
/// `PP_Max_PCIELane`.
pub const MAX_PCIE_LANES: u8 = 16;
/// `SMU74_MAX_LEVELS_LINK`.
pub const MAX_LINK_LEVELS: usize = 8;

// amd_pcie.h: la mitad baja es lo que soporta la GPU, la alta lo que soporta el puerto.
const ASIC_GEN_MASK: u32 = 0x0000_ffff;
const ASIC_GEN1: u32 = 0x1;
const ASIC_GEN2: u32 = 0x2;
const ASIC_GEN3: u32 = 0x4;
const SYS_GEN2: u32 = 0x2_0000;
const SYS_GEN3: u32 = 0x4_0000;
/// Anchos en el orden de los bits de `CAIL_*_LINK_WIDTH_SUPPORT_X*`.
const LANES: [u8; 7] = [1, 2, 4, 8, 12, 16, 32];

/// `adev->pm.pcie_gen_mask` y `pcie_mlw_mask`, y si amdgpu deja activo el PCIe DPM.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PcieCaps {
    pub gen_mask: u32,
    pub lane_mask: u32,
    /// `PP_PCIE_DPM_MASK`. amdgpu lo apaga cuando el host no soporta bien el cambio
    /// dinámico de velocidad (`amdgpu_device_pcie_dynamic_switching_supported`): toda
    /// CPU Intel y Ryzen 2000 (familia 0x17, modelo 8). Con eso apagado, el nivel de
    /// arranque usa la velocidad y el ancho máximos.
    pub dpm: bool,
}

/// Máscara de velocidades hasta `gen` (1..=5). 0 = desconocido.
fn gen_bits(gen: u8, unknown: u32) -> u32 {
    match gen {
        0 => unknown,
        g => (1u32 << g.min(5)) - 1,
    }
}

/// Máscara de anchos hasta `width` carriles. 0 = desconocido.
fn width_bits(width: u8, unknown: u32) -> u32 {
    if width == 0 {
        return unknown;
    }
    LANES
        .iter()
        .enumerate()
        .filter(|&(_, &l)| (l <= width && l != 32) || l == width)
        .fold(0, |m, (i, _)| m | (1 << i))
}

impl PcieCaps {
    /// `amdgpu_device_get_pcie_info` para una GPU dedicada. `gpu_*` es lo que anuncia la
    /// tarjeta (LnkCap) y `port_*` el puerto de arriba; generación 1..=5, 0 si no se sabe.
    pub fn new(gpu_gen: u8, gpu_width: u8, port_gen: u8, port_width: u8) -> Self {
        // Por defecto: GPU Gen1..3; puerto Gen1..2. Anchos x1, x2, x4, x8 y x16.
        const DEFAULT_WIDTHS: u32 = 0b10_1111;
        let gen_mask = gen_bits(gpu_gen, 0b111) | (gen_bits(port_gen, 0b11) << 16);
        let lane_mask =
            width_bits(gpu_width, DEFAULT_WIDTHS) | (width_bits(port_width, DEFAULT_WIDTHS) << 16);
        Self {
            gen_mask,
            lane_mask,
            dpm: true,
        }
    }

    /// Con PCIe DPM apagado (CPU Intel, Ryzen 2000). `amdgpu_device_partner_bandwidth`
    /// toma entonces el enlace actual como límite del puerto: `port_*` debe ser LnkSta
    /// de la GPU, no LnkCap del puerto.
    pub fn without_dpm(self) -> Self {
        Self { dpm: false, ..self }
    }

    /// `smu7_override_pcie_speed`: la mayor generación que soportan GPU y puerto.
    pub fn override_speed(&self) -> u8 {
        let both = self.gen_mask & (self.gen_mask >> 16);
        match both {
            b if b & 0x8 != 0 => 3,
            b if b & ASIC_GEN3 != 0 => PCIE_GEN3,
            b if b & ASIC_GEN2 != 0 => PCIE_GEN2,
            _ => PCIE_GEN1,
        }
    }

    /// `smu7_override_pcie_width`: el mayor ancho que soporta el puerto (hasta x16).
    pub fn override_width(&self) -> u8 {
        (0..6)
            .rev()
            .find(|&i| self.lane_mask & (0x1_0000 << i) != 0)
            .map_or(0, |i| LANES[i])
    }

    /// `pcie_spc_cap`: 20 si el puerto llega a Gen3, si no 16.
    pub fn spc(&self) -> u8 {
        if self.gen_mask & SYS_GEN3 != 0 {
            20
        } else {
            16
        }
    }

    /// `get_pcie_gen_support` (amd_pcie_helpers.h).
    pub fn gen_support(&self, wanted: u8) -> u8 {
        let sys = self.gen_mask & !ASIC_GEN_MASK;
        match self.gen_mask & ASIC_GEN_MASK {
            ASIC_GEN1 => PCIE_GEN1,
            ASIC_GEN2 => PCIE_GEN2,
            ASIC_GEN3 => PCIE_GEN3,
            _ if sys & SYS_GEN3 != 0 && wanted == PCIE_GEN3 => PCIE_GEN3,
            _ if sys & SYS_GEN2 != 0 && (wanted == PCIE_GEN3 || wanted == PCIE_GEN2) => PCIE_GEN2,
            _ => PCIE_GEN1,
        }
    }

    /// `get_pcie_lane_support` (amd_pcie_helpers.h): si el puerto no tiene el ancho
    /// pedido, el mayor que tenga por debajo; si no hay, el menor por encima.
    pub fn lane_support(&self, wanted: u8) -> u8 {
        let m = self.lane_mask;
        // Máscara con un solo ancho del puerto (y nada de la GPU): ese ancho.
        if let Some(i) = (0..LANES.len()).find(|&i| m == 0x1_0000 << i) {
            return LANES[i];
        }
        let Some(i) = LANES.iter().position(|&l| l == wanted) else {
            return wanted;
        };
        let has = |j: usize| m & (0x1_0000 << j) != 0;
        if has(i) {
            return wanted;
        }
        if let Some(j) = (0..i).rev().find(|&j| has(j)) {
            return LANES[j];
        }
        (i + 1..LANES.len())
            .find(|&j| has(j))
            .map_or(wanted, |j| LANES[j])
    }
}

/// `encode_pcie_lane_width` (pppcielanes.c).
pub fn encode_lane_width(lanes: u8) -> u8 {
    match lanes {
        1 => 1,
        2 => 2,
        4 => 3,
        8 => 4,
        12 => 5,
        16 => 6,
        _ => 0,
    }
}

/// Un nivel de `pcie_speed_table`: generación (`PP_PCIEGen`) y carriles.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PcieSpeed {
    pub gen: u8,
    pub lanes: u8,
}

/// `data->dpm_table.pcie_speed_table`: `count` niveles más el de arranque en `count`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PcieDpm {
    pub levels: [PcieSpeed; MAX_LINK_LEVELS + 1],
    pub count: usize,
    /// `bif_sclk_table`: reloj del BIF de cada entrada de PowerPlay (10 kHz); la 0 es ULV.
    pub bif_sclk: [u32; MAX_LINK_LEVELS],
}

impl PcieDpm {
    pub fn levels(&self) -> &[PcieSpeed] {
        &self.levels[..self.count]
    }

    /// `smu7_setup_default_pcie_table` (Polaris, PCIe DPM activo) y
    /// `polaris10_update_bif_smc_table`.
    pub fn new(pp: &PowerPlay<'_>, caps: &PcieCaps) -> Result<Self, Error> {
        let mut t = Self {
            levels: [PcieSpeed::default(); MAX_LINK_LEVELS + 1],
            count: 0,
            bif_sclk: [0; MAX_LINK_LEVELS],
        };
        let speed = |gen, lanes| PcieSpeed {
            gen: caps.gen_support(gen),
            lanes: caps.lane_support(lanes),
        };
        match pp.pcie_table()? {
            Some(table) => {
                // get_pcie_table: la entrada 0 es ULV, así que caben niveles de sclk + 1.
                let sclk_levels = pp.sclk_levels()?.len();
                let entries = table.len().min(sclk_levels + 1);
                let max_entry = entries.min(MAX_LINK_LEVELS);
                for i in 1..max_entry {
                    let e = table.get(i)?;
                    t.levels[i - 1] = speed(e.gen_speed, e.lane_width);
                }
                t.count = max_entry.saturating_sub(1);
                for (i, b) in t.bif_sclk.iter_mut().enumerate().take(max_entry) {
                    *b = table.get(i)?.pcie_sclk;
                }
            }
            None => {
                // Tabla fija: dos niveles Gen1 y cuatro Gen3, todos x16.
                for (i, gen) in [
                    PCIE_GEN1, PCIE_GEN1, PCIE_GEN3, PCIE_GEN3, PCIE_GEN3, PCIE_GEN3,
                ]
                .into_iter()
                .enumerate()
                {
                    t.levels[i] = speed(gen, MAX_PCIE_LANES);
                }
                t.count = 6;
            }
        }
        // Nivel de arranque (no cuenta): Gen1 con el ancho máximo; sin PCIe DPM, lo más
        // rápido que soporten GPU y puerto (solo cuando la ROM trae tabla PCIe).
        t.levels[t.count] = if caps.dpm || pp.pcie_table()?.is_none() {
            speed(PCIE_GEN1, MAX_PCIE_LANES)
        } else {
            PcieSpeed {
                gen: caps.override_speed(),
                lanes: caps.override_width(),
            }
        };
        Ok(t)
    }
}

/// `SMU74_Discrete_LinkLevel` (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LinkLevel {
    pub pcie_gen_speed: u8,
    pub pcie_lane_count: u8,
    pub enabled_for_activity: u8,
    pub spc: u8,
    pub down_threshold: u32,
    pub up_threshold: u32,
    pub bif_sclk_dfs: u16,
}

pub const LINK_LEVEL_SIZE: usize = 0x10;

impl LinkLevel {
    pub fn to_smc(&self) -> [u8; LINK_LEVEL_SIZE] {
        let mut b = [0u8; LINK_LEVEL_SIZE];
        b[0] = self.pcie_gen_speed;
        b[1] = self.pcie_lane_count;
        b[2] = self.enabled_for_activity;
        b[3] = self.spc;
        b[4..8].copy_from_slice(&self.down_threshold.to_be_bytes());
        b[8..12].copy_from_slice(&self.up_threshold.to_be_bytes());
        b[12..14].copy_from_slice(&self.bif_sclk_dfs.to_be_bytes());
        b
    }

    pub fn from_smc(b: &[u8; LINK_LEVEL_SIZE]) -> Self {
        Self {
            pcie_gen_speed: b[0],
            pcie_lane_count: b[1],
            enabled_for_activity: b[2],
            spc: b[3],
            down_threshold: u32::from_be_bytes([b[4], b[5], b[6], b[7]]),
            up_threshold: u32::from_be_bytes([b[8], b[9], b[10], b[11]]),
            bif_sclk_dfs: u16::from_be_bytes([b[12], b[13]]),
        }
    }
}

/// `polaris10_populate_smc_link_level`: niveles `0..=count` (el último es el de
/// arranque). `bif_dfs[i]` es el divisor DFS del reloj del BIF de la entrada `i` de
/// PowerPlay ([`super::dfs_divider`]); la entrada 0 va a ULV, la `i` al nivel `i - 1`,
/// así que el nivel de arranque queda con 0.
pub fn link_levels(dpm: &PcieDpm, caps: &PcieCaps, bif_dfs: &[u8]) -> [LinkLevel; MAX_LINK_LEVELS] {
    let mut out = [LinkLevel::default(); MAX_LINK_LEVELS];
    for (i, l) in out.iter_mut().enumerate().take(dpm.count + 1) {
        let s = dpm.levels[i];
        *l = LinkLevel {
            pcie_gen_speed: s.gen,
            pcie_lane_count: encode_lane_width(s.lanes),
            enabled_for_activity: 1,
            spc: caps.spc(),
            down_threshold: 5,
            up_threshold: 30,
            bif_sclk_dfs: if i < dpm.count {
                bif_dfs.get(i + 1).copied().map_or(0, u16::from)
            } else {
                0
            },
        };
    }
    out
}

/// `SMU74_Discrete_Ulv` (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ulv {
    pub cc_pwr_dyn_rm: u32,
    pub cc_pwr_dyn_rm1: u32,
    /// mV que se restan al VDDC del nivel 0.
    pub vddc_offset: u16,
    /// El mismo desplazamiento en pasos de VID (6,25 mV).
    pub vddc_offset_vid: u8,
    pub vddc_phase: u8,
    pub bif_sclk_dfs: u16,
}

pub const ULV_SIZE: usize = 0x10;

impl Ulv {
    pub fn to_smc(&self) -> [u8; ULV_SIZE] {
        let mut b = [0u8; ULV_SIZE];
        b[0..4].copy_from_slice(&self.cc_pwr_dyn_rm.to_be_bytes());
        b[4..8].copy_from_slice(&self.cc_pwr_dyn_rm1.to_be_bytes());
        b[8..10].copy_from_slice(&self.vddc_offset.to_be_bytes());
        b[10] = self.vddc_offset_vid;
        b[11] = self.vddc_phase;
        b[12..14].copy_from_slice(&self.bif_sclk_dfs.to_be_bytes());
        b
    }

    pub fn from_smc(b: &[u8; ULV_SIZE]) -> Self {
        Self {
            cc_pwr_dyn_rm: u32::from_be_bytes([b[0], b[1], b[2], b[3]]),
            cc_pwr_dyn_rm1: u32::from_be_bytes([b[4], b[5], b[6], b[7]]),
            vddc_offset: u16::from_be_bytes([b[8], b[9]]),
            vddc_offset_vid: b[10],
            vddc_phase: b[11],
            bif_sclk_dfs: u16::from_be_bytes([b[12], b[13]]),
        }
    }
}

/// `VOLTAGE_VID_OFFSET_SCALE1` / `SCALE2` (hwmgr.h).
const VID_OFFSET_SCALE1: u32 = 625;
const VID_OFFSET_SCALE2: u32 = 100;

/// Cómo se reparte la corriente entre fases del regulador de VDDC.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PhaseShed {
    /// Polaris10/11 originales: `vddc_phase_shed_control` = 1, `VddcPhase` = 0.
    Normal,
    /// Polaris12 y las \"kicker\" (P20, P21, P30, P31): `vddc_phase_shed_control` sale del
    /// `usLoadLine_PSI` del regulador SVI2 de VDDC, o 1 si VDDC no va por SVI2.
    Kicker { svi2_load_line: Option<u16> },
}

impl PhaseShed {
    /// Lee el regulador de VDDC de la VBIOS. `kicker`: Polaris12 o revisión P20/P21/P30/P31
    /// (eso sale del ID PCI, no de la VBIOS).
    pub fn from_bios(bios: &AtomBios<'_>, kicker: bool) -> Result<Self, Error> {
        if !kicker {
            return Ok(PhaseShed::Normal);
        }
        // atomctrl_get_svi2_info: usLoadLine_PSI va después de la cabecera del objeto.
        let svi2_load_line = match voltage_object(bios, VOLTAGE_TYPE_VDDC, VOLTAGE_OBJ_SVID2)? {
            Some(o) => Some(bios.rom().u16(o + 4)?),
            None => None,
        };
        Ok(PhaseShed::Kicker { svi2_load_line })
    }

    /// `vddc_phase_shed_control` (`smu7_init_dpm_defaults`).
    fn control(self) -> u8 {
        match self {
            PhaseShed::Normal
            | PhaseShed::Kicker {
                svi2_load_line: None,
            } => 1,
            PhaseShed::Kicker {
                svi2_load_line: Some(ll),
            } => {
                let t = ((ll >> 5) & 0x3) as u8;
                ((t << 1) | (t >> 1)) & 0x3
            }
        }
    }
}

/// `polaris10_populate_ulv_level`. `None` si la VBIOS no pide ULV (desplazamiento 0):
/// amdgpu deja entonces la estructura sin tocar, salvo `BifSclkDfs`.
pub fn ulv(pp: &PowerPlay<'_>, phase: PhaseShed, bif_dfs: &[u8]) -> Option<Ulv> {
    let offset = pp.ulv_voltage_offset;
    if offset == 0 {
        return None;
    }
    let vddc_phase = match phase {
        PhaseShed::Normal => u8::from(phase.control() == 0),
        PhaseShed::Kicker { .. } => phase.control() ^ 0x3,
    };
    Some(Ulv {
        vddc_offset: offset,
        vddc_offset_vid: (u32::from(offset) * VID_OFFSET_SCALE2 / VID_OFFSET_SCALE1) as u8,
        vddc_phase,
        bif_sclk_dfs: bif_dfs.first().copied().map_or(0, u16::from),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_like_amdgpu() {
        // RX 580 Gen3 x16 en un puerto Gen3 x16.
        let c = PcieCaps::new(3, 16, 3, 16);
        assert_eq!(c.gen_mask, 0x0007_0007);
        // x16 trae también x12 (amdgpu_device_get_pcie_info).
        assert_eq!(c.lane_mask, 0x003f_003f);
        assert_eq!(c.spc(), 20);
        assert_eq!(c.gen_support(PCIE_GEN3), PCIE_GEN3);
        assert_eq!(c.gen_support(PCIE_GEN1), PCIE_GEN1);
        assert_eq!(c.lane_support(16), 16);
        assert_eq!((c.override_speed(), c.override_width()), (PCIE_GEN3, 16));
        // Puerto Gen2 x8: Gen3 baja a Gen2 y x16 a x8.
        let c = PcieCaps::new(3, 16, 2, 8);
        assert_eq!(c.spc(), 16);
        assert_eq!(c.gen_support(PCIE_GEN3), PCIE_GEN2);
        assert_eq!(c.lane_support(16), 8);
        assert_eq!((c.override_speed(), c.override_width()), (PCIE_GEN2, 8));
        // Sin datos del puerto: Gen1..2 y los anchos por defecto.
        let c = PcieCaps::new(0, 0, 0, 0);
        assert_eq!(c.gen_support(PCIE_GEN3), PCIE_GEN2);
        assert_eq!(c.lane_support(16), 16);
    }

    #[test]
    fn lanes_encode() {
        assert_eq!(encode_lane_width(16), 6);
        assert_eq!(encode_lane_width(8), 4);
        assert_eq!(encode_lane_width(3), 0);
        assert_eq!(encode_lane_width(32), 0);
    }

    #[test]
    fn phase_shed() {
        assert_eq!(PhaseShed::Normal.control(), 1);
        // usLoadLine_PSI = 14: bits 6:5 = 0, así que el control queda en 0 y la fase en 3.
        let k = PhaseShed::Kicker {
            svi2_load_line: Some(14),
        };
        assert_eq!(k.control(), 0);
        // Bits 6:5 = 01 -> se dan vuelta -> 10.
        let k = PhaseShed::Kicker {
            svi2_load_line: Some(0x20),
        };
        assert_eq!(k.control(), 2);
    }

    #[test]
    fn bytes_round_trip() {
        let l = LinkLevel {
            pcie_gen_speed: 2,
            pcie_lane_count: 6,
            enabled_for_activity: 1,
            spc: 20,
            down_threshold: 5,
            up_threshold: 30,
            bif_sclk_dfs: 0x7f,
        };
        let b = l.to_smc();
        assert_eq!(&b[..12], &[2, 6, 1, 20, 0, 0, 0, 5, 0, 0, 0, 30]);
        assert_eq!(LinkLevel::from_smc(&b), l);
        let u = Ulv {
            vddc_offset: 25,
            vddc_offset_vid: 4,
            vddc_phase: 3,
            bif_sclk_dfs: 0x7f,
            ..Default::default()
        };
        let b = u.to_smc();
        assert_eq!(&b[8..14], &[0, 25, 4, 3, 0, 0x7f]);
        assert_eq!(Ulv::from_smc(&b), u);
    }

    #[test]
    fn real_rom_if_present() {
        extern crate std;
        use crate::atom::Interpreter;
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
        // Como en el live: GPU y puerto Gen3 x16.
        let caps = PcieCaps::new(3, 16, 3, 16);
        let dpm = PcieDpm::new(&pp, &caps).unwrap();
        // Igual que pp_dpm_pcie en Linux: 2 niveles, Gen1 y Gen3, x16 (sysfs dice "x8"
        // para Gen1, pero es un texto fijo de amdgpu).
        assert_eq!(
            dpm.levels(),
            &[
                PcieSpeed { gen: 0, lanes: 16 },
                PcieSpeed { gen: 2, lanes: 16 }
            ]
        );
        assert_eq!(dpm.levels[2], PcieSpeed { gen: 0, lanes: 16 });
        // En el Xeon del live (Intel) amdgpu apaga el PCIe DPM: el arranque va en Gen3
        // x16, como en el volcado del SMC del 2026-12-03.
        let intel = PcieDpm::new(&pp, &caps.without_dpm()).unwrap();
        assert_eq!(intel.levels(), dpm.levels());
        assert_eq!(intel.levels[2], PcieSpeed { gen: 2, lanes: 16 });
        // La ROM no trae reloj del BIF: la tabla 60 con reloj 0 da el divisor 127.
        let mut scratch = std::vec![0u32; 5 * 1024];
        let mut it = Interpreter::new(&image, &mut scratch).unwrap();
        let dfs: std::vec::Vec<u8> = dpm.bif_sclk[..dpm.count + 1]
            .iter()
            .map(|&c| super::super::dfs_divider(&mut it, c).unwrap().0)
            .collect();
        assert_eq!(dfs, [127, 127, 127]);
        let l = link_levels(&dpm, &caps, &dfs);
        assert_eq!(
            (
                l[1].pcie_gen_speed,
                l[1].pcie_lane_count,
                l[1].spc,
                l[1].bif_sclk_dfs
            ),
            (2, 6, 20, 127)
        );
        assert_eq!(l[2].bif_sclk_dfs, 0);
        assert_eq!(l[3], LinkLevel::default());
        // RX 580 rev e7 es P20 (kicker). VDDC va por SVI2 con usLoadLine_PSI = 14.
        let phase = PhaseShed::from_bios(&bios, true).unwrap();
        assert_eq!(
            phase,
            PhaseShed::Kicker {
                svi2_load_line: Some(14)
            }
        );
        let u = ulv(&pp, phase, &dfs).unwrap();
        // 25 mV = 4 pasos de 6,25 mV.
        assert_eq!(
            (
                u.vddc_offset,
                u.vddc_offset_vid,
                u.vddc_phase,
                u.bif_sclk_dfs
            ),
            (25, 4, 3, 127)
        );
    }
}
