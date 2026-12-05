// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 4: `SMU74_Discrete_DpmTable` completa, como `polaris10_init_smc_table`
//! (Linux v6.12), y las tablas que amdgpu sube junto con ella: `MCArbDramTimingTable`,
//! `PmFuses`, `AVFS_meanNsigma`, `AVFS_Sclk_Offset` y la del ventilador.
//!
//! Todo se calcula desde la VBIOS más lo que solo sabe el sistema ([`System`]): los
//! fusibles del chip (EVV y velocidad de silicio), el enlace PCIe, qué memoria está
//! montada y tres registros del ventilador. El resultado son los bytes big-endian que
//! amdgpu copia al SMC.
//!
//! Elecciones de amdgpu con la máscara de funciones por defecto (`0xfff7bfff`) en una
//! RX 580 sin pantallas conectadas al driver:
//! - deep sleep de sclk en los niveles 0 y 1, sin stutter de memoria (depende de las
//!   pantallas);
//! - PowerContainment, CAC, ULV, clock stretcher y AVFS activos si la VBIOS los trae;
//! - el ventilador por tabla (no "fuzzy": `PP_OD_FUZZY_FAN_CONTROL_MASK` está apagado).

use crate::atom::{Card, ExecError, Interpreter};
use crate::powerplay::PowerPlay;
use crate::smu74::acpi::{acpi_level, boot_clocks, memory_acpi_level, AcpiLevel};
use crate::smu74::arb::{arb_entry, ArbEntry, ArbError, MCLK_LEVELS, SCLK_LEVELS, TABLE_SIZE};
use crate::smu74::evv::{evv_voltages, EvvError, Fuses, Leakage};
use crate::smu74::fan::{fan_table, FanHardware, SmcFanTable};
use crate::smu74::levels::{
    graphics_level, memory_level, GraphicsState, MemoryState, Profile, GRAPHICS_LEVEL_SIZE,
    MEMORY_LEVEL_SIZE,
};
use crate::smu74::link::{link_levels, ulv, PcieCaps, PcieDpm, PhaseShed, LINK_LEVEL_SIZE};
use crate::smu74::voltage::{
    Control, DepTable, VoltError, VoltageSetup, PHASES_SHIFT, VDDCI_SHIFT, VDDC_VDDCI_DELTA,
    VOLTAGE_SCALE, VOLTAGE_TYPE_VDDC, VOLTAGE_TYPE_VDDCI,
};
use crate::smu74::{dfs_divider, dpm_table as off, sclk_ranges, sclk_setting, SclkError};
use crate::{AtomBios, DataTable, Error};

/// Índices de tablas de comandos.
const READ_EFUSE_VALUE: u8 = 69;

/// `SMU74_Discrete_DpmTable`: offsets que no están en [`off`] (clang sobre `smu74_discrete.h`).
pub mod layout {
    pub const SYSTEM_FLAGS: usize = 0x6c;
    pub const VR_CONFIG: usize = 0x70;
    pub const SMIO_MASK1: usize = 0x74;
    pub const SMIO_TABLE1: usize = 0x7c;
    pub const BAPM_VDDC_VID_HI_SIDD: usize = 0xa0;
    pub const BAPM_VDDC_VID_LO_SIDD: usize = 0xb0;
    pub const BAPM_VDDC_VID_HI_SIDD2: usize = 0xc0;
    pub const UVD_LEVEL_COUNT: usize = 0xd4;
    pub const VCE_LEVEL_COUNT: usize = 0xd5;
    pub const SAMU_LEVEL_COUNT: usize = 0xd7;
    pub const THERM_OUT_GPIO: usize = 0xd8;
    pub const THERM_OUT_POLARITY: usize = 0xd9;
    pub const THERM_OUT_MODE: usize = 0xda;
    pub const VR_HOT_LEVEL: usize = 0xdc;
    pub const LDO_REF_SEL: usize = 0xdd;
    pub const FAN_START_TEMPERATURE: usize = 0xe0;
    pub const FAN_STOP_TEMPERATURE: usize = 0xe2;
    pub const MAX_VOLTAGE: usize = 0xe4;
    pub const UVD_LEVEL: usize = 0x3d4;
    pub const UVD_LEVEL_SIZE: usize = 16;
    pub const VCE_LEVEL: usize = 0x454;
    pub const SAMU_LEVEL: usize = 0x514;
    pub const EXT_CLK_LEVEL_SIZE: usize = 12;
    pub const SCLK_STEP_SIZE: usize = 0x5a4;
    pub const SMIO: usize = 0x5a8;
    pub const UVD_BOOT_LEVEL: usize = 0x628;
    pub const GRAPHICS_BOOT_LEVEL: usize = 0x62c;
    pub const GRAPHICS_VOLTAGE_CHANGE_ENABLE: usize = 0x62d;
    pub const GRAPHICS_THERM_THROTTLE_ENABLE: usize = 0x62e;
    pub const GRAPHICS_INTERVAL: usize = 0x62f;
    pub const VOLTAGE_INTERVAL: usize = 0x630;
    pub const THERMAL_INTERVAL: usize = 0x631;
    pub const TEMPERATURE_LIMIT_HIGH: usize = 0x632;
    pub const TEMPERATURE_LIMIT_LOW: usize = 0x634;
    pub const MEMORY_BOOT_LEVEL: usize = 0x636;
    pub const MEMORY_VOLTAGE_CHANGE_ENABLE: usize = 0x637;
    pub const BOOT_MVDD: usize = 0x638;
    pub const MEMORY_INTERVAL: usize = 0x63a;
    pub const MEMORY_THERM_THROTTLE_ENABLE: usize = 0x63b;
    pub const PCIE_GEN_INTERVAL: usize = 0x641;
    pub const VR_HOT_GPIO: usize = 0x645;
    pub const AC_DC_GPIO: usize = 0x646;
    pub const THERM_GPIO: usize = 0x647;
    pub const DEFAULT_TDP: usize = 0x64c;
    pub const TARGET_TDP: usize = 0x64e;
    pub const BAPMTI_R: usize = 0x654;
    pub const BAPMTI_RC: usize = 0x672;
    pub const TEMPERATURE_LIMIT_EDGE: usize = 0x690;
    pub const TEMPERATURE_LIMIT_HOTSPOT: usize = 0x692;
    pub const BOOT_VDDC: usize = 0x694;
    pub const BOOT_VDDCI: usize = 0x696;
    pub const FAN_GAIN_EDGE: usize = 0x698;
    pub const FAN_GAIN_HOTSPOT: usize = 0x69a;
    pub const SCLK_CKS_MASTER_EN0_7: usize = 0x6a5;
    pub const SCLK_VOLTAGE_OFFSET: usize = 0x6a8;
    pub const CURR_SCLK_PLL_RANGE: usize = 0x6e0;
    pub const BTCGB_VDROOP_TABLE: usize = 0x724;
    pub const AVFSGB_VDROOP_TABLE: usize = 0x744;
    /// amdgpu copia desde `SystemFlags` hasta el final (sin los tres PID).
    pub const UPLOAD_START: usize = SYSTEM_FLAGS;
}

/// `SMU74_Discrete_PmFuses`: amdgpu sube los primeros 84 bytes.
pub mod pm_fuses {
    pub const SIZE: usize = 176;
    pub const UPLOAD: usize = SIZE - 92;
    pub const SVI_LOAD_LINE_EN: usize = 24;
    pub const TDC_VDDC_PKG_LIMIT: usize = 28;
    pub const TDC_WATERFALL_CTL: usize = 32;
    pub const LPML_TEMPERATURE_MIN: usize = 33;
    pub const LPML_TEMPERATURE_MAX: usize = 34;
    pub const RESERVED: usize = 35;
    pub const FUZZY_FAN_PWM_SET_DELTA: usize = 56;
    pub const BAPM_VDDC_BASE_LEAKAGE_HI_SIDD: usize = 80;
}

/// `SMU74_SoftRegisters`: offsets de los campos que usa el arranque del DPM.
pub mod soft_regs {
    pub const VOLTAGE_CHANGE_TIMEOUT: u32 = 0x2c;
    pub const HANDSHAKE_DISABLES: u32 = 0x30;
    pub const AVERAGE_GRAPHICS_ACTIVITY: u32 = 0x3c;
    pub const AVERAGE_MEMORY_ACTIVITY: u32 = 0x40;
}

/// `polaris10_power_tune_data_set_array[0]` (la única fila de Polaris10).
const BAPMTI_R: [u16; 15] = [
    0x79, 0x253, 0x25D, 0xAE, 0x72, 0x80, 0x83, 0x86, 0x6F, 0xC8, 0xC9, 0xC9, 0x2F, 0x4D, 0x61,
];
const BAPMTI_RC: [u16; 15] = [
    0x17C, 0x172, 0x180, 0x1BC, 0x1B3, 0x1BD, 0x206, 0x200, 0x203, 0x25D, 0x25A, 0x255, 0x2C3,
    0x2C5, 0x2B4,
];
const PT_SVI_LOAD_LINE_EN: u8 = 1;
const PT_SVI_LOAD_LINE_VDDC: u8 = 0xF;
const PT_TDC_THROTTLE_RELEASE: u8 = 0xFD;
const PT_TDC_MAWT: u8 = 0x19;
const PT_TDC_WATERFALL_CTL: u8 = 5;

/// `ATOM_GPIO_PIN_LUT` ids.
pub const PP_AC_DC_SWITCH_GPIO_PINID: u8 = 60;
pub const VDDC_VRHOT_GPIO_PINID: u8 = 61;
pub const THERMAL_INT_OUTPUT_GPIO_PINID: u8 = 65;
const UNUSED_GPIO_PIN: u8 = 0x7f;

/// `PPSMC_SYSTEMFLAG_*`.
const SYSTEMFLAG_GPIO_DC: u32 = 0x01;
const SYSTEMFLAG_GDDR5: u32 = 0x04;
/// `VR_*` de `smu74.h`.
const VR_MERGED_WITH_VDDC: u32 = 0;
const VR_SVI2_PLANE_1: u32 = 1;
const VR_SVI2_PLANE_2: u32 = 2;
const VR_SMIO_PATTERN_1: u32 = 3;
const VR_SMIO_PATTERN_2: u32 = 4;
const VR_STATIC_VOLTAGE: u32 = 5;

/// `atomctrl_get_pp_assign_pin`: el bit del GPIO con ese id, o `None`.
pub fn gpio_pin_shift(bios: &AtomBios<'_>, id: u8) -> Result<Option<u8>, Error> {
    let rom = bios.rom();
    let base = bios.data_table(DataTable::GpioPinLut)?;
    let size = usize::from(rom.u16(base)?);
    let mut o = 4;
    while o + 4 <= size {
        if rom.u8(base + o + 3)? == id {
            return Ok(Some(rom.u8(base + o + 2)?));
        }
        o += 4;
    }
    Ok(None)
}

/// Lo que usa amdgpu de `ATOM_ASIC_PROFILING_INFO_V3_6` (`atomctrl_get_avfs_information`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Avfs {
    pub mean_nsigma_a: [u32; 3],
    pub dc_tol_sigma: u16,
    pub platform_mean: u16,
    pub platform_sigma: u16,
    pub cks_off_a0: u32,
    pub cks_off_a1: u32,
    pub cks_off_a2: u32,
    pub cks_on_a0: u32,
    pub cks_on_a1: u32,
    pub cks_on_a2: u32,
    pub fuse_off_m1: u32,
    pub fuse_off_m2: u16,
    pub fuse_off_b: u32,
    pub fuse_on_m1: u32,
    pub fuse_on_m2: u16,
    pub fuse_on_b: u32,
    pub max_voltage: u16,
    pub enable_vdroop_off: u8,
    pub enable_vdroop_on: u8,
    pub enable_fuse_off: u8,
    pub enable_fuse_on: u8,
    pub psm_age_factor: u16,
    pub apply_cks_off_voltage: u8,
}

pub fn avfs(bios: &AtomBios<'_>) -> Result<Avfs, Error> {
    let rom = bios.rom();
    let b = bios.data_table(DataTable::AsicProfilingInfo)?;
    let h = bios.table_header(DataTable::AsicProfilingInfo)?;
    if (h.format_rev, h.content_rev) != (3, 6) {
        return Err(Error::UnsupportedRevision(
            DataTable::AsicProfilingInfo,
            h.format_rev,
            h.content_rev,
        ));
    }
    Ok(Avfs {
        mean_nsigma_a: [rom.u32(b + 196)?, rom.u32(b + 200)?, rom.u32(b + 204)?],
        dc_tol_sigma: rom.u16(b + 208)?,
        platform_mean: rom.u16(b + 210)?,
        platform_sigma: rom.u16(b + 212)?,
        cks_off_a0: rom.u32(b + 214)?,
        cks_off_a1: rom.u32(b + 218)?,
        cks_off_a2: rom.u32(b + 222)?,
        cks_on_a0: rom.u32(b + 226)?,
        cks_on_a1: rom.u32(b + 230)?,
        cks_on_a2: rom.u32(b + 234)?,
        fuse_off_m1: rom.u32(b + 238)?,
        fuse_off_m2: rom.u16(b + 242)?,
        fuse_off_b: rom.u32(b + 244)?,
        fuse_on_m1: rom.u32(b + 248)?,
        fuse_on_m2: rom.u16(b + 252)?,
        fuse_on_b: rom.u32(b + 254)?,
        max_voltage: rom.u16(b + 258)?,
        enable_vdroop_off: rom.u8(b + 260)?,
        enable_vdroop_on: rom.u8(b + 261)?,
        enable_fuse_off: rom.u8(b + 262)?,
        enable_fuse_on: rom.u8(b + 263)?,
        psm_age_factor: rom.u16(b + 264)?,
        apply_cks_off_voltage: rom.u8(b + 266)?,
    })
}

impl Avfs {
    /// Arreglos de `polaris10_populate_avfs_parameters` para las P20 (RX 580 rev e7…).
    pub fn patch_p20(&mut self) {
        self.apply_cks_off_voltage = 1;
        self.cks_off_a0 = 0xF843_B66B;
        self.cks_off_a1 = 0x59CB5;
        self.cks_off_a2 = 0xFFFF_287F;
        self.fuse_off_m1 = 0;
        self.fuse_off_m2 = 0xFF23;
        self.fuse_off_b = 0x58;
    }

    /// `avfs_vdroop_override_setting` (argumento de `SetGBDroopSettings`).
    pub fn vdroop_override(&self) -> u32 {
        u32::from(self.enable_vdroop_on)
            | u32::from(self.enable_vdroop_off) << 1
            | u32::from(self.enable_fuse_on) << 2
            | u32::from(self.enable_fuse_off) << 3
    }
}

/// `ASICID_IS_P20`.
pub fn is_p20(device: u16, revision: u8) -> bool {
    (device == 0x67df && matches!(revision, 0xe3 | 0xe4 | 0xe5 | 0xe7 | 0xef))
        || (device == 0x6fdf && matches!(revision, 0xe7 | 0xef | 0xff))
}

/// `ASICID_IS_P30`.
pub fn is_p30(device: u16, revision: u8) -> bool {
    device == 0x67df && matches!(revision, 0xe1 | 0xf7)
}

/// Tarjeta para ReadEfuseValue: solo puede leer fusibles por `SMC_IND_*_1`.
struct EfuseCard<'f> {
    fuses: &'f dyn Fuses,
    index: u32,
    error: Option<u32>,
}

impl Card for EfuseCard<'_> {
    fn reg_read(&mut self, reg: u32) -> u32 {
        match reg {
            crate::smu74::evv::SMC_IND_DATA_1 => self.fuses.fuse(self.index).unwrap_or_else(|| {
                self.error.get_or_insert(self.index);
                0
            }),
            crate::smu74::evv::SMC_IND_INDEX_1 => self.index,
            r => {
                self.error.get_or_insert(r);
                0
            }
        }
    }
    fn reg_write(&mut self, reg: u32, value: u32) {
        if reg == crate::smu74::evv::SMC_IND_INDEX_1 {
            self.index = value;
        } else {
            self.error.get_or_insert(reg);
        }
    }
    fn delay_us(&mut self, _us: u32) {}
}

/// `atomctrl_read_efuse`: bits `start..=end` de los fusibles, con la tabla de la VBIOS.
pub fn read_efuse(
    it: &mut Interpreter<'_>,
    fuses: &dyn Fuses,
    start: u16,
    end: u16,
) -> Result<u32, DpmError> {
    let len = end - start + 1;
    let mask = if len == 32 {
        u32::MAX
    } else {
        (1u32 << len) - 1
    };
    let mut ps = [0u32; 16];
    // EFUSE_INPUT_PARAMETER: usEfuseIndex (bytes), ucBitShift, ucBitLength.
    ps[0] = u32::from((start / 32) * 4) | u32::from(start % 32) << 16 | u32::from(len) << 24;
    let mut card = EfuseCard {
        fuses,
        index: 0,
        error: None,
    };
    it.execute_table(&mut card, READ_EFUSE_VALUE, &mut ps)
        .map_err(DpmError::Exec)?;
    if let Some(e) = card.error {
        return Err(DpmError::Fuse(e));
    }
    Ok(ps[0] & mask)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DpmError {
    Rom(Error),
    Volt(VoltError),
    Sclk(SclkError),
    Arb(ArbError),
    Evv(EvvError),
    Exec(ExecError),
    /// ReadEfuseValue pidió un fusible que no está en el volcado (o tocó otro registro).
    Fuse(u32),
    /// Falta algo que amdgpu exige (tabla PowerTune o de sclk vacía).
    Missing(&'static str),
}

impl From<Error> for DpmError {
    fn from(e: Error) -> Self {
        DpmError::Rom(e)
    }
}
impl From<VoltError> for DpmError {
    fn from(e: VoltError) -> Self {
        DpmError::Volt(e)
    }
}
impl From<SclkError> for DpmError {
    fn from(e: SclkError) -> Self {
        DpmError::Sclk(e)
    }
}
impl From<ArbError> for DpmError {
    fn from(e: ArbError) -> Self {
        DpmError::Arb(e)
    }
}
impl From<EvvError> for DpmError {
    fn from(e: EvvError) -> Self {
        DpmError::Evv(e)
    }
}

/// Lo que no está en la VBIOS.
pub struct System<'f> {
    pub device: u16,
    pub revision: u8,
    /// Fusibles `SMU_EFUSE_*` (dirección SMC → valor).
    pub fuses: &'f dyn Fuses,
    pub pcie: PcieCaps,
    /// `BIOS_SCRATCH_4`: el módulo de memoria montado.
    pub bios_scratch_4: u32,
    /// `MC_SEQ_MISC0[31:28] == 5`.
    pub gddr5: bool,
    /// Ancho del bus de memoria en bits (RX 470/480/570/580: 256).
    pub vram_width: u32,
    pub fan: FanHardware,
}

/// Todo lo que amdgpu sube al SMC antes de encender el DPM, más los valores que usan
/// los mensajes de arranque.
pub struct DpmTables {
    /// `SMU74_Discrete_DpmTable` completa, big-endian (los tres PID en cero).
    pub dpm: [u8; off::SIZE],
    pub arb: [u8; TABLE_SIZE],
    /// Primeros [`pm_fuses::UPLOAD`] bytes de `PmFuses`. Los bytes 33..36 van con lo que
    /// ya tiene el SMC (`polaris10_populate_dw8`): ver [`DpmTables::pm_fuses_with`].
    pub pm_fuses: [u8; pm_fuses::UPLOAD],
    pub mean_nsigma: [u8; 28],
    pub sclk_offset: [u8; 16],
    pub fan: Option<SmcFanTable>,
    /// Máscaras de niveles activos tras arrancar (amdgpu deja solo el 0 hasta que
    /// aplica el estado de rendimiento; aquí se activan todos).
    pub sclk_levels: u8,
    pub mclk_levels: u8,
    /// Relojes de cada nivel (10 kHz).
    pub sclk_clocks: [u32; 8],
    pub mclk_clocks: [u32; 4],
    pub ulv: bool,
    pub avfs: Option<Avfs>,
    pub leakage: [Leakage; 8],
    pub leakage_count: usize,
    /// `usMaximumPowerDeliveryLimit` y `usTDP` (W).
    pub power_limit: u16,
    pub tdp: u16,
    pub fan_target_temperature: u8,
    pub fan_min_pwm: u8,
    /// MHz.
    pub fan_sclk_acoustic_limit: u32,
    pub zero_rpm: bool,
    pub vrhot: bool,
    /// `usSoftwareShutdownTemp` (°C): techo de las alertas térmicas.
    pub shutdown_temp: u16,
}

impl DpmTables {
    /// `PmFuses` con el dword 8 tal como quedaría tras leer lo que tiene el SMC.
    pub fn pm_fuses_with(&self, smc_dw8: u32) -> [u8; pm_fuses::UPLOAD] {
        let mut b = self.pm_fuses;
        b[pm_fuses::LPML_TEMPERATURE_MIN] = (smc_dw8 >> 16) as u8;
        b[pm_fuses::LPML_TEMPERATURE_MAX] = (smc_dw8 >> 8) as u8;
        b[pm_fuses::RESERVED] = smc_dw8 as u8;
        b
    }
}

fn put16(b: &mut [u8], o: usize, v: u16) {
    b[o..o + 2].copy_from_slice(&v.to_be_bytes());
}
fn put32(b: &mut [u8], o: usize, v: u32) {
    b[o..o + 4].copy_from_slice(&v.to_be_bytes());
}

/// `convert_to_vid`.
fn vid(mv: u16) -> u8 {
    ((6200u32.wrapping_sub(u32::from(mv) * VOLTAGE_SCALE)) / 25) as u8
}

/// `polaris10_init_smc_table` más las tablas que sube junto con ella.
pub fn build(
    bios: &AtomBios<'_>,
    it: &mut Interpreter<'_>,
    sys: &System<'_>,
) -> Result<DpmTables, DpmError> {
    let pp = PowerPlay::new(bios)?;
    let setup = VoltageSetup::new(bios, &pp)?;
    let pt = pp.power_tune()?.ok_or(DpmError::Missing("PowerTune"))?;
    let profile = Profile::polaris(sys.vram_width);
    let kicker = is_p20(sys.device, sys.revision) || is_p30(sys.device, sys.revision);

    // Voltajes de fuga.
    let mut leakage = [Leakage::default(); 8];
    let leakage_count = evv_voltages(&pp, it, sys.fuses, &mut leakage)?;
    let leak = |id: u16| {
        leakage[..leakage_count]
            .iter()
            .find(|l| l.id == id)
            .map(|l| l.mv)
    };
    let dep_sclk = DepTable::sclk(&pp, &leak)?;
    let dep_mclk = DepTable::mclk(&pp, &leak)?;
    let sclk: heapless_vec::Vec8 = dep_sclk.dpm_clocks().collect();
    let mclk: heapless_vec::Vec8 = dep_mclk.dpm_clocks().collect();
    if sclk.is_empty() || mclk.is_empty() {
        return Err(DpmError::Missing("niveles de sclk o mclk"));
    }
    let sclk_mask = (1u32 << sclk.len()) - 1;
    let mclk_mask = (1u32 << mclk.len()) - 1;

    let mut t = [0u8; off::SIZE];
    // Voltajes: VDDC por SVI2 (solo tabla CAC), VDDCI por GPIO (SmioTable1).
    let lookup = pp.vddc_lookup()?;
    let vddc_svi2 = crate::smu74::voltage::voltage_object(
        bios,
        VOLTAGE_TYPE_VDDC,
        crate::smu74::voltage::VOLTAGE_OBJ_SVID2,
    )?
    .is_some();
    if vddc_svi2 {
        // polaris10_populate_cac_table: vddc_voltage_table = tabla de búsqueda.
        for i in 0..lookup.len().min(16) {
            let e = lookup.get(i)?;
            t[layout::BAPM_VDDC_VID_LO_SIDD + i] = vid(e.cac_low);
            t[layout::BAPM_VDDC_VID_HI_SIDD + i] = vid(e.cac_mid);
            t[layout::BAPM_VDDC_VID_HI_SIDD2 + i] = vid(e.cac_high);
        }
    }
    let mut smio = [0u32; 32];
    if setup.vddci_control == Control::Gpio {
        let o = crate::smu74::voltage::voltage_object(
            bios,
            VOLTAGE_TYPE_VDDCI,
            crate::smu74::voltage::VOLTAGE_OBJ_GPIO_LUT,
        )?
        .ok_or(DpmError::Missing("GPIO de VDDCI"))?;
        let rom = bios.rom();
        let mask = rom.u32(o + 8)?;
        for (lvl, &v) in setup.vddci_table.values().iter().take(4).enumerate() {
            let at = layout::SMIO_TABLE1 + 4 * lvl;
            put16(&mut t, at, (u32::from(v) * VOLTAGE_SCALE) as u16);
            t[at + 2] = lvl as u8;
            smio[lvl] |= rom.u32(o + 12 + 6 * lvl)?;
        }
        put32(&mut t, layout::SMIO_MASK1, mask);
    }

    let mut flags = 0;
    // AutomaticDCTransition se quita si no hay pin de AC/DC (abajo).
    let ac_dc = gpio_pin_shift(bios, PP_AC_DC_SWITCH_GPIO_PINID)?;
    if ac_dc.is_some() {
        flags |= SYSTEMFLAG_GPIO_DC;
    }
    if sys.gddr5 {
        flags |= SYSTEMFLAG_GDDR5;
    }
    put32(&mut t, layout::SYSTEM_FLAGS, flags);

    // ULV.
    let mut dfs = [0u8; 9];
    let speeds = PcieDpm::new(&pp, &sys.pcie)?;
    for (i, d) in dfs.iter_mut().enumerate().take(speeds.count + 1) {
        *d = dfs_divider(it, speeds.bif_sclk[i])?.0;
    }
    let phase = PhaseShed::from_bios(bios, kicker)?;
    let ulv_state = ulv(&pp, phase, &dfs[..=speeds.count]);
    if let Some(u) = ulv_state {
        t[off::ULV..off::ULV + 16].copy_from_slice(&u.to_smc());
    } else {
        put16(&mut t, off::ULV + 12, u16::from(dfs[0]));
    }

    // Enlace PCIe.
    let links = link_levels(&speeds, &sys.pcie, &dfs[..=speeds.count]);
    for (i, l) in links.iter().enumerate() {
        let at = off::LINK_LEVEL + i * LINK_LEVEL_SIZE;
        t[at..at + LINK_LEVEL_SIZE].copy_from_slice(&l.to_smc());
    }
    t[off::LINK_LEVEL_COUNT] = speeds.count as u8;

    // Niveles de núcleo.
    let ranges = sclk_ranges(bios)?;
    if kicker {
        t[off::SHARED_RAILS] = ranges.share_power_source;
    }
    for (i, r) in ranges.ranges.iter().enumerate() {
        let at = off::SCLK_FCW_RANGE_TABLE + 8 * i;
        t[at..at + 8].copy_from_slice(&r.to_smc());
    }
    let gstate = GraphicsState {
        enabled_mask: sclk_mask,
        pcie_levels: speeds.count as u8,
        // PP_SCLK_DEEP_SLEEP_MASK está en la máscara por defecto; sin pantallas,
        // min_core_set_clock_in_sr = 0.
        deep_sleep_clock_in_sr: Some(0),
    };
    for (i, &clk) in sclk.iter().enumerate() {
        let s = sclk_setting(it, clk)?;
        let g = graphics_level(&setup, &dep_sclk, s, &profile, i, &gstate)?;
        let at = off::GRAPHICS_LEVEL + i * GRAPHICS_LEVEL_SIZE;
        t[at..at + GRAPHICS_LEVEL_SIZE].copy_from_slice(&g.to_smc());
    }
    t[off::GRAPHICS_DPM_LEVEL_COUNT] = sclk.len() as u8;

    // Niveles de memoria.
    let mstate = MemoryState {
        enabled_mask: mclk_mask,
        stutter_allowed: false,
    };
    for (i, &clk) in mclk.iter().enumerate() {
        let m = memory_level(&setup, &dep_mclk, clk, &profile, i, mclk.len(), &mstate)?;
        let at = off::MEMORY_LEVEL + i * MEMORY_LEVEL_SIZE;
        t[at..at + MEMORY_LEVEL_SIZE].copy_from_slice(&m.to_smc());
    }
    t[off::MEMORY_DPM_LEVEL_COUNT] = mclk.len() as u8;

    // ACPI.
    let boot = boot_clocks(bios)?;
    let acpi: AcpiLevel = acpi_level(&setup, &dep_sclk, sclk_setting(it, boot.sclk)?)?;
    t[off::ACPI_LEVEL..off::ACPI_LEVEL + 0x30].copy_from_slice(&acpi.to_smc());
    let macpi = memory_acpi_level(&setup, &dep_mclk, boot.mclk, &profile)?;
    t[off::MEMORY_ACPI_LEVEL..off::MEMORY_ACPI_LEVEL + MEMORY_LEVEL_SIZE]
        .copy_from_slice(&macpi.to_smc());

    // UVD, VCE y SAMU desde la tabla MM.
    if let Some(mm) = pp.mm_levels()? {
        let n = mm.len().min(8);
        t[layout::UVD_LEVEL_COUNT] = n as u8;
        t[layout::VCE_LEVEL_COUNT] = n as u8;
        t[layout::SAMU_LEVEL_COUNT] = n as u8;
        for i in 0..n {
            let e = mm.get(i)?;
            let vddc = lookup.get(usize::from(e.vddc_index))?.vdd;
            let vddci = match setup.vddci_control {
                Control::Gpio => setup
                    .vddci_table
                    .closest(vddc.wrapping_sub(VDDC_VDDCI_DELTA)),
                Control::Svid2 => vddc.wrapping_sub(VDDC_VDDCI_DELTA),
                // amdgpu aplica la escala y el desplazamiento dos veces en este caso.
                Control::None => {
                    ((u32::from(setup.boot.vddci) * VOLTAGE_SCALE) << VDDCI_SHIFT) as u16
                }
            };
            let min_v = (u32::from(vddc) * VOLTAGE_SCALE)
                | (u32::from(vddci) * VOLTAGE_SCALE) << VDDCI_SHIFT
                | 1 << PHASES_SHIFT;
            let u = layout::UVD_LEVEL + i * layout::UVD_LEVEL_SIZE;
            put32(&mut t, u, e.vclk);
            put32(&mut t, u + 4, e.dclk);
            put32(&mut t, u + 8, min_v);
            t[u + 12] = dfs_divider(it, e.vclk)?.0;
            t[u + 13] = dfs_divider(it, e.dclk)?.0;
            for (base, clk) in [(layout::VCE_LEVEL, e.eclk), (layout::SAMU_LEVEL, e.samclk)] {
                let x = base + i * layout::EXT_CLK_LEVEL_SIZE;
                put32(&mut t, x, clk);
                put32(&mut t, x + 4, min_v);
                t[x + 8] = dfs_divider(it, clk)?.0;
            }
        }
        // polaris10_update_uvd_smc_table (al encender el DPM): el último nivel.
        t[layout::UVD_BOOT_LEVEL] = n.saturating_sub(1) as u8;
    }

    // Tiempos de memoria.
    let mut arb = [0u8; TABLE_SIZE];
    for (i, &s) in sclk.iter().enumerate().take(SCLK_LEVELS) {
        for (j, &m) in mclk.iter().enumerate().take(MCLK_LEVELS) {
            let e: ArbEntry = arb_entry(it, sys.bios_scratch_4, s, m)?;
            let o = ArbEntry::offset(i, j);
            arb[o..o + 12].copy_from_slice(&e.to_smc());
        }
    }

    // Arranque.
    let first_ge = |list: &[u32], v: u32| list.iter().position(|&c| c >= v).unwrap_or(0) as u8;
    t[layout::GRAPHICS_BOOT_LEVEL] = first_ge(&sclk[..], boot.sclk);
    t[layout::MEMORY_BOOT_LEVEL] = first_ge(&mclk[..], boot.mclk);
    put16(
        &mut t,
        layout::BOOT_VDDC,
        (u32::from(setup.boot.vddc) * VOLTAGE_SCALE) as u16,
    );
    put16(
        &mut t,
        layout::BOOT_VDDCI,
        (u32::from(setup.boot.vddci) * VOLTAGE_SCALE) as u16,
    );
    put16(
        &mut t,
        layout::BOOT_MVDD,
        (u32::from(setup.boot.mvdd) * VOLTAGE_SCALE) as u16,
    );

    // BAPM.
    put16(&mut t, layout::DEFAULT_TDP, pt.tdp.wrapping_mul(128));
    put16(&mut t, layout::TARGET_TDP, pt.tdp.wrapping_mul(128));
    put16(
        &mut t,
        layout::TEMPERATURE_LIMIT_EDGE,
        pt.tj_max.wrapping_mul(256),
    );
    put16(
        &mut t,
        layout::TEMPERATURE_LIMIT_HOTSPOT,
        pt.temperature_limit_hotspot.wrapping_mul(256),
    );
    let extra = pp.fan_extra()?;
    let gain = |g: u16| (u32::from(g) * 4096 / 100) as u16;
    if let Some(f) = extra {
        put16(&mut t, layout::FAN_GAIN_EDGE, gain(f.gain_edge));
        put16(&mut t, layout::FAN_GAIN_HOTSPOT, gain(f.gain_hotspot));
        if f.zero_rpm != 0 {
            put16(
                &mut t,
                layout::FAN_START_TEMPERATURE,
                u16::from(f.start_temperature) << 8,
            );
            put16(
                &mut t,
                layout::FAN_STOP_TEMPERATURE,
                u16::from(f.stop_temperature) << 8,
            );
        }
    }
    for i in 0..15 {
        put16(&mut t, layout::BAPMTI_R + 2 * i, BAPMTI_R[i]);
        put16(&mut t, layout::BAPMTI_RC + 2 * i, BAPMTI_RC[i]);
    }

    // Clock stretcher (si la tabla PowerTune lo pide).
    if pt.clock_stretch_amount != 0 {
        let efuse = read_efuse(it, sys.fuses, 2168, 2175)?;
        let (ro_min, ro_max) = if kicker {
            (1200u32, 2500u32)
        } else {
            (1100, 2100)
        };
        let ro = efuse * (ro_max - ro_min) / 255 + ro_min;
        let mut en = 0u8;
        let levels = pp.sclk_levels()?;
        for i in 0..levels.len().min(8) {
            let l = levels.get(i)?;
            en |= u8::from(l.enabled) << i;
            let c = l.sclk / 100;
            let without = 2_753_594_000u32
                .wrapping_add(c * 136_418)
                .wrapping_sub((ro.wrapping_sub(70)).wrapping_mul(1_000_000))
                / (2_424_180 - c * 1_132_925 / 1000);
            let with = 2_797_202_000u32
                .wrapping_add(c * 3232)
                .wrapping_sub((ro.wrapping_sub(65)).wrapping_mul(1_000_000))
                / (2_522_480 - c * 115_764 / 100);
            // amdgpu deja el valor anterior si `without < with` (variable fuera del bucle).
            if without >= with {
                let v = ((without - with + u32::from(l.cks_voffset)) * 100).div_ceil(625);
                t[layout::SCLK_VOLTAGE_OFFSET + i] = v as u8;
            } else if i > 0 {
                t[layout::SCLK_VOLTAGE_OFFSET + i] = t[layout::SCLK_VOLTAGE_OFFSET + i - 1];
            }
        }
        t[layout::SCLK_CKS_MASTER_EN0_7] = en;
        t[layout::LDO_REF_SEL] = if pt.cks_ldo_refsel != 0 {
            pt.cks_ldo_refsel
        } else {
            5
        };
    }

    // AVFS: solo con VDDC por SVI2 (la RX 580 lo tiene).
    let mut avfs_out = None;
    let mut mean_nsigma = [0u8; 28];
    let mut sclk_offset = [0u8; 16];
    if vddc_svi2 {
        let mut a = avfs(bios)?;
        if is_p20(sys.device, sys.revision) {
            a.patch_p20();
        }
        let b = layout::BTCGB_VDROOP_TABLE;
        for (k, v) in [a.cks_on_a0, a.cks_on_a1, a.cks_on_a2]
            .into_iter()
            .enumerate()
        {
            put32(&mut t, b + 4 * k, v);
        }
        for (k, v) in [a.cks_off_a0, a.cks_off_a1, a.cks_off_a2]
            .into_iter()
            .enumerate()
        {
            put32(&mut t, b + 16 + 4 * k, v);
        }
        let g = layout::AVFSGB_VDROOP_TABLE;
        for (k, (m1, m2, bb)) in [
            (a.fuse_on_m1, a.fuse_on_m2, a.fuse_on_b),
            (a.fuse_off_m1, a.fuse_off_m2, a.fuse_off_b),
        ]
        .into_iter()
        .enumerate()
        {
            let x = g + 12 * k;
            put32(&mut t, x, m1);
            put32(&mut t, x + 4, bb);
            put16(&mut t, x + 8, m2);
            t[x + 10] = 24;
            t[x + 11] = 12;
        }
        put16(&mut t, layout::MAX_VOLTAGE, a.max_voltage);
        for (k, v) in a.mean_nsigma_a.into_iter().enumerate() {
            put32(&mut mean_nsigma, 4 * k, v);
        }
        put16(&mut mean_nsigma, 12, a.dc_tol_sigma);
        put16(&mut mean_nsigma, 14, a.platform_mean);
        put16(&mut mean_nsigma, 16, a.platform_sigma);
        put16(&mut mean_nsigma, 18, a.psm_age_factor);
        let levels = pp.sclk_levels()?;
        for i in 0..levels.len().min(8) {
            let l = levels.get(i)?;
            mean_nsigma[20 + i] = (u32::from(l.cks_voffset) * 100 / 625) as u8;
            put16(
                &mut sclk_offset,
                2 * i,
                (l.sclk_offset.unwrap_or(0) / 100) as u16,
            );
        }
        avfs_out = Some(a);
    }

    // Constantes de polaris10_init_smc_table.
    put32(&mut t, layout::CURR_SCLK_PLL_RANGE, 0xff);
    t[layout::GRAPHICS_VOLTAGE_CHANGE_ENABLE] = 1;
    t[layout::GRAPHICS_THERM_THROTTLE_ENABLE] = 1;
    t[layout::GRAPHICS_INTERVAL] = 1;
    t[layout::VOLTAGE_INTERVAL] = 1;
    t[layout::THERMAL_INTERVAL] = 1;
    put16(
        &mut t,
        layout::TEMPERATURE_LIMIT_HIGH,
        pt.tj_max.wrapping_mul(256),
    );
    put16(
        &mut t,
        layout::TEMPERATURE_LIMIT_LOW,
        pt.tj_max.wrapping_sub(1).wrapping_mul(256),
    );
    t[layout::MEMORY_VOLTAGE_CHANGE_ENABLE] = 1;
    t[layout::MEMORY_INTERVAL] = 1;
    t[layout::MEMORY_THERM_THROTTLE_ENABLE] = 1;
    t[off::PCIE_BOOT_LINK_LEVEL] = speeds.count as u8;
    t[layout::PCIE_GEN_INTERVAL] = 1;

    // VRConfig (polaris10_populate_vr_config).
    let mut vr = VR_MERGED_WITH_VDDC << 8;
    vr |= if vddc_svi2 {
        VR_SVI2_PLANE_1
    } else {
        VR_SMIO_PATTERN_1
    };
    let vddci_cfg = match setup.vddci_control {
        Control::Svid2 => VR_SVI2_PLANE_2,
        Control::Gpio => VR_SMIO_PATTERN_1,
        Control::None => VR_STATIC_VOLTAGE,
    };
    vr |= vddci_cfg << 16;
    let mvdd_cfg = match setup.mvdd_control {
        Control::Svid2 if vddci_cfg != VR_SVI2_PLANE_2 => VR_SVI2_PLANE_2,
        Control::Gpio => VR_SMIO_PATTERN_2,
        _ => VR_STATIC_VOLTAGE,
    };
    vr |= mvdd_cfg << 24;
    put32(&mut t, layout::VR_CONFIG, vr);

    t[layout::THERM_GPIO] = 17;
    put32(&mut t, layout::SCLK_STEP_SIZE, 0x4000);
    let vrhot = gpio_pin_shift(bios, VDDC_VRHOT_GPIO_PINID)?;
    match vrhot {
        Some(bit) => {
            t[layout::VR_HOT_GPIO] = bit;
            if let Some(l) = pp.vrhot_sclk_level()? {
                t[layout::VR_HOT_LEVEL] = l;
            }
        }
        None => t[layout::VR_HOT_GPIO] = UNUSED_GPIO_PIN,
    }
    t[layout::AC_DC_GPIO] = ac_dc.unwrap_or(UNUSED_GPIO_PIN);
    match gpio_pin_shift(bios, THERMAL_INT_OUTPUT_GPIO_PINID)? {
        // La polaridad sale de GPIOPAD_A: no se porta (la Nitro+ no tiene este pin).
        Some(_) => return Err(DpmError::Missing("GPIO de salida térmica (no portado)")),
        None => {
            t[layout::THERM_OUT_GPIO] = 17;
            t[layout::THERM_OUT_POLARITY] = 1;
            t[layout::THERM_OUT_MODE] = 0;
        }
    }
    for (i, v) in smio.iter().enumerate() {
        put32(&mut t, layout::SMIO + 4 * i, *v);
    }

    // PmFuses (con PowerContainment).
    let mut fuses = [0u8; pm_fuses::UPLOAD];
    fuses[pm_fuses::SVI_LOAD_LINE_EN] = PT_SVI_LOAD_LINE_EN;
    fuses[pm_fuses::SVI_LOAD_LINE_EN + 1] = PT_SVI_LOAD_LINE_VDDC;
    fuses[pm_fuses::SVI_LOAD_LINE_EN + 2] = 3;
    put16(
        &mut fuses,
        pm_fuses::TDC_VDDC_PKG_LIMIT,
        pt.tdc.wrapping_mul(128),
    );
    fuses[pm_fuses::TDC_VDDC_PKG_LIMIT + 2] = PT_TDC_THROTTLE_RELEASE;
    fuses[pm_fuses::TDC_VDDC_PKG_LIMIT + 3] = PT_TDC_MAWT;
    fuses[pm_fuses::TDC_WATERFALL_CTL] = PT_TDC_WATERFALL_CTL;
    let sensitivity = match extra.map(|f| f.output_sensitivity) {
        Some(s) if s != 0 && s & 0x8000 == 0 => s,
        _ => 4836,
    };
    put16(&mut fuses, pm_fuses::FUZZY_FAN_PWM_SET_DELTA, sensitivity);
    put16(
        &mut fuses,
        pm_fuses::BAPM_VDDC_BASE_LEAKAGE_HI_SIDD,
        pt.high_cac_leakage / 100 * 256,
    );
    put16(
        &mut fuses,
        pm_fuses::BAPM_VDDC_BASE_LEAKAGE_HI_SIDD + 2,
        pt.low_cac_leakage / 100 * 256,
    );

    let ft = pp.fan_table()?;
    Ok(DpmTables {
        dpm: t,
        arb,
        pm_fuses: fuses,
        mean_nsigma,
        sclk_offset,
        fan: fan_table(&pp, &sys.fan)?,
        sclk_levels: sclk.len() as u8,
        mclk_levels: mclk.len() as u8,
        sclk_clocks: core::array::from_fn(|i| sclk.get(i).copied().unwrap_or(0)),
        mclk_clocks: core::array::from_fn(|i| mclk.get(i).copied().unwrap_or(0)),
        ulv: ulv_state.is_some(),
        avfs: avfs_out,
        leakage,
        leakage_count,
        power_limit: pt.maximum_power_delivery_limit,
        tdp: pt.tdp,
        fan_target_temperature: ft.map_or(0, |f| f.target_temperature),
        fan_min_pwm: ft.map_or(0, |f| f.minimum_pwm_limit),
        fan_sclk_acoustic_limit: ft.map_or(0, |f| f.min_fan_sclk_acoustic_limit / 100),
        zero_rpm: extra.is_some_and(|f| f.zero_rpm != 0),
        vrhot: vrhot.is_some(),
        shutdown_temp: pt.software_shutdown_temp,
    })
}

/// Lista de hasta 8 relojes sin `alloc`.
mod heapless_vec {
    #[derive(Default)]
    pub struct Vec8 {
        v: [u32; 8],
        n: usize,
    }
    impl core::iter::FromIterator<u32> for Vec8 {
        fn from_iter<I: IntoIterator<Item = u32>>(it: I) -> Self {
            let mut s = Self::default();
            for x in it.into_iter().take(8) {
                s.v[s.n] = x;
                s.n += 1;
            }
            s
        }
    }
    impl core::ops::Deref for Vec8 {
        type Target = [u32];
        fn deref(&self) -> &[u32] {
            &self.v[..self.n]
        }
    }
}
