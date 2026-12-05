// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Fase 4 en el hardware: subir las tablas de [`polaris_atombios::smu74::dpm`] al SMC,
//! encender el DPM como `smu7_enable_dpm_tasks` + `smu7_start_thermal_controller`
//! (Linux v6.12), forzar niveles y leer relojes, temperatura y ventilador.
//!
//! Diferencias con amdgpu, a propósito:
//! - sin DIDT (`smu7_enable_didt_config`): son ~130 registros de limitación de corriente
//!   que no cambian los niveles; se porta aparte;
//! - sin AVFS: amdgpu lo enciende tras un BTC que solo corre al cargar el firmware del
//!   SMC; sin él el SMC usa los voltajes de la tabla (los EVV), que son los de amdgpu;
//! - `NoDisplay`: por VFIO no hay pantallas, igual que amdgpu con `num_display == 0`.

use std::fmt::Write as _;

use polaris_atombios::atom::Card;
use polaris_atombios::smu74::dpm::{layout, soft_regs, DpmTables};
use polaris_regs::smu_7_1_3::{fields as f, ix};
use polaris_regs::{bif_5_0, gmc_8_1};

use crate::smu_load::{send_msg, smc_read, smc_write, wait_for, FW_HEADER};

/// Mensajes del SMC (`smu7_ppsmc.h`).
pub mod msg {
    pub const ENABLE_CAC: u16 = 0x53;
    pub const START_FAN_CONTROL: u16 = 0x5b;
    pub const STOP_FAN_CONTROL: u16 = 0x5c;
    pub const NO_DISPLAY: u16 = 0x5d;
    pub const HAS_DISPLAY: u16 = 0x5e;
    pub const ENABLE_ULV: u16 = 0x62;
    pub const VOLTAGE_CNTL_ENABLE: u16 = 0x109;
    pub const THERMAL_CNTL_ENABLE: u16 = 0x10a;
    pub const PCIE_DPM_DISABLE: u16 = 0x13d;
    pub const SCLK_SET_ENABLED_MASK: u16 = 0x145;
    pub const MCLK_SET_ENABLED_MASK: u16 = 0x146;
    pub const ENABLE_VRHOT_GPIO_INTERRUPT: u16 = 0x14a;
    pub const DPM_ENABLE: u16 = 0x14e;
    pub const MCLK_DPM_ENABLE: u16 = 0x150;
    pub const TDC_LIMIT_ENABLE: u16 = 0x169;
    pub const PKG_PWR_LIMIT_ENABLE: u16 = 0x185;
    pub const PKG_PWR_SET_LIMIT: u16 = 0x187;
    pub const OVERDRIVE_SET_TARGET_TDP: u16 = 0x188;
    pub const MASTER_DEEP_SLEEP_ON: u16 = 0x18f;
    pub const GET_SCLK_FREQUENCY: u16 = 0x200;
    pub const GET_MCLK_FREQUENCY: u16 = 0x201;
    pub const SET_FAN_SCLK_TARGET: u16 = 0x206;
    pub const SET_FAN_MIN_PWM: u16 = 0x209;
    pub const SET_FAN_TEMPERATURE_TARGET: u16 = 0x20a;
    pub const ENABLE_ZERO_RPM: u16 = 0x302;
    pub const DISABLE_EDC_CONTROLLER: u16 = 0x317;
}

/// Punteros de `SMU74_Firmware_Header` (offset en bytes desde 0x20000).
mod hdr {
    pub const SOFT_REGISTERS: u32 = 0x30;
    pub const DPM_TABLE: u32 = 0x34;
    pub const FAN_TABLE: u32 = 0x38;
    pub const MC_ARB_TABLE: u32 = 0x48;
    pub const PM_FUSE_TABLE: u32 = 0x4c;
    pub const AVFS_MEAN_NSIGMA: u32 = 0x68;
    pub const AVFS_SCLK_OFFSET: u32 = 0x6c;
}

/// `ixPWR_SVI2_PLANE1_LOAD` (no está en los headers de registros: smu7_hwmgr.c).
const PWR_SVI2_PLANE1_LOAD: u32 = 0xc020_0280;
const SVI2_PSI1: u32 = 1 << 5;
const SVI2_PSI0_EN: u32 = 1 << 6;
/// `SMU7_*_DFLT` de `smu7_dyn_defaults.h`.
const VOTING_RIGHTS: [u32; 8] = [
    0x3FFF_C102,
    0x0000_0400,
    0x00C0_0080,
    0x00C0_0200,
    0x00C0_1680,
    0x00C0_0033,
    0x00C0_0033,
    0x3FFF_C000,
];
const STATIC_SCREEN_THRESHOLD: u32 = 0xc8;
const CG_ULV_PARAMETER_DFLT: u32 = 0x0004_0035;
const VCE_SCLK_HANDSHAKE_DISABLE: u32 = 0x0002_0000;
/// `MC_CG_ARB_FREQ_F1`.
const ARB_F1: u32 = 0x0b;
/// `PCIE_INDEX`/`PCIE_DATA` e `ixSWRST_COMMAND_1`.
const SWRST_COMMAND_1_RESETLC: u32 = 1 << 6;
/// Lo que amdgpu manda a `DIG_THERM_INTH`: `usSoftwareShutdownTemp`.
pub const FAN_CONTROL_TABLE: u32 = 1;
const FDO_PWM_MODE_STATIC: u32 = 1;

/// Direcciones de las tablas en la SRAM del SMC.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Header {
    pub soft_regs: u32,
    pub dpm_table: u32,
    pub fan_table: u32,
    pub arb_table: u32,
    pub pm_fuse: u32,
    pub avfs_mean: u32,
    pub avfs_sclk_offset: u32,
}

impl Header {
    /// `polaris10_process_firmware_header`.
    pub fn read(c: &mut dyn Card) -> Self {
        let r = |c: &mut dyn Card, o| smc_read(c, FW_HEADER + o);
        Self {
            soft_regs: r(c, hdr::SOFT_REGISTERS),
            dpm_table: r(c, hdr::DPM_TABLE),
            fan_table: r(c, hdr::FAN_TABLE),
            arb_table: r(c, hdr::MC_ARB_TABLE),
            pm_fuse: r(c, hdr::PM_FUSE_TABLE),
            avfs_mean: r(c, hdr::AVFS_MEAN_NSIGMA),
            avfs_sclk_offset: r(c, hdr::AVFS_SCLK_OFFSET),
        }
    }

    fn valid(&self) -> bool {
        let ok = |a: u32| (0x2_0000..0x4_0000).contains(&a) && a.is_multiple_of(4);
        ok(self.soft_regs) && ok(self.dpm_table) && ok(self.fan_table) && ok(self.arb_table)
    }
}

/// `smu7_copy_bytes_to_smc`: bytes en orden de la memoria del SMC (big-endian por
/// dword). El último dword incompleto conserva los bytes que ya tenía.
pub fn copy_to_smc(c: &mut dyn Card, addr: u32, bytes: &[u8]) {
    let (words, rest) = bytes.as_chunks::<4>();
    let mut a = addr;
    for w in words {
        smc_write(c, a, u32::from_be_bytes(*w));
        a += 4;
    }
    if !rest.is_empty() {
        let mut w = smc_read(c, a).to_be_bytes();
        w[..rest.len()].copy_from_slice(rest);
        smc_write(c, a, u32::from_be_bytes(w));
    }
}

pub fn read_from_smc(c: &mut dyn Card, addr: u32, len: usize) -> Vec<u8> {
    (0..len.div_ceil(4) as u32)
        .flat_map(|i| smc_read(c, addr + 4 * i).to_be_bytes())
        .take(len)
        .collect()
}

fn smc_rmw(c: &mut dyn Card, addr: u32, field: polaris_regs::Field, v: u32) {
    let old = smc_read(c, addr);
    smc_write(c, addr, field.set(old, v));
}

fn mmio_rmw(c: &mut dyn Card, reg: u32, field: polaris_regs::Field, v: u32) {
    let old = c.reg_read(reg);
    c.reg_write(reg, field.set(old, v));
}

/// Un mensaje anotado en el informe. Devuelve la respuesta (1 = bien).
fn send(c: &mut dyn Card, log: &mut String, name: &str, m: u16, arg: Option<u32>) -> u32 {
    let r = send_msg(c, m, arg);
    match (&r, arg) {
        (Ok(v), Some(a)) => {
            let _ = writeln!(log, "  {name} ({m:#x}, {a:#x}) -> {v:#x}");
        }
        (Ok(v), None) => {
            let _ = writeln!(log, "  {name} ({m:#x}) -> {v:#x}");
        }
        (Err(e), _) => {
            let _ = writeln!(log, "  {name} ({m:#x}): {e}");
        }
    }
    r.unwrap_or(0)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Enabled {
    pub header: Header,
    pub sclk_dpm: u32,
    pub mclk_dpm: u32,
    pub feature_status: u32,
}

/// `smu7_enable_dpm_tasks` + `smu7_start_thermal_controller` con las tablas ya
/// calculadas. `step` marca cada paso (para saber dónde se colgó).
pub fn enable(
    c: &mut dyn Card,
    t: &DpmTables,
    log: &mut String,
    step: &mut dyn FnMut(&str),
) -> Result<Enabled, String> {
    use f::{GENERAL_PWRMGT as gp, SCLK_PWRMGT_CNTL as spc};
    step("DPM: cabecera del firmware del SMC");
    let h = Header::read(c);
    let _ = writeln!(log, "SMC: {h:x?}");
    if !h.valid() {
        return Err(format!("cabecera del SMC inválida: {h:x?}"));
    }
    if smc_read(c, ix::FEATURE_STATUS) & 0x3 != 0 {
        return Err("el DPM ya estaba encendido".into());
    }

    step("DPM: smu7_setup_asic_task (STATIC_PM_EN)");
    smc_rmw(c, ix::GENERAL_PWRMGT, gp::STATIC_PM_EN, 1);
    step("DPM: control de voltaje, spread spectrum y protección térmica");
    smc_rmw(c, ix::GENERAL_PWRMGT, gp::VOLT_PWRMGT_EN, 1);
    smc_rmw(c, ix::GENERAL_PWRMGT, gp::DYN_SPREAD_SPECTRUM_EN, 1);
    smc_rmw(c, ix::GENERAL_PWRMGT, gp::THERMAL_PROTECTION_DIS, 0);
    smc_rmw(
        c,
        ix::CG_STATIC_SCREEN_PARAMETER,
        f::CG_STATIC_SCREEN_PARAMETER::STATIC_SCREEN_THRESHOLD_UNIT,
        0,
    );
    smc_rmw(
        c,
        ix::CG_STATIC_SCREEN_PARAMETER,
        f::CG_STATIC_SCREEN_PARAMETER::STATIC_SCREEN_THRESHOLD,
        STATIC_SCREEN_THRESHOLD,
    );
    // smu7_enable_display_gap: DISPLAY_GAP_IGNORE, cambio de mclk en VBLANK.
    let gap = smc_read(c, ix::CG_DISPLAY_GAP_CNTL);
    let gap = f::CG_DISPLAY_GAP_CNTL::DISP_GAP.set(gap, 3);
    smc_write(
        c,
        ix::CG_DISPLAY_GAP_CNTL,
        f::CG_DISPLAY_GAP_CNTL::DISP_GAP_MCHG.set(gap, 1),
    );
    step("DPM: clientes de votación");
    smc_rmw(c, ix::SCLK_PWRMGT_CNTL, spc::RESET_SCLK_CNT, 0);
    smc_rmw(c, ix::SCLK_PWRMGT_CNTL, spc::RESET_BUSY_CNT, 0);
    for (i, v) in VOTING_RIGHTS.iter().enumerate() {
        smc_write(c, ix::CG_FREQ_TRAN_VOTING_0 + 4 * i as u32, *v);
    }

    step("DPM: árbitro de memoria F0 -> F1");
    {
        use gmc_8_1::{fields as g, mm};
        let t1 = c.reg_read(mm::MC_ARB_DRAM_TIMING);
        let t2 = c.reg_read(mm::MC_ARB_DRAM_TIMING2);
        let burst = g::MC_ARB_BURST_TIME::STATE0.get(c.reg_read(mm::MC_ARB_BURST_TIME));
        c.reg_write(mm::MC_ARB_DRAM_TIMING_1, t1);
        c.reg_write(mm::MC_ARB_DRAM_TIMING2_1, t2);
        mmio_rmw(
            c,
            mm::MC_ARB_BURST_TIME,
            g::MC_ARB_BURST_TIME::STATE1,
            burst,
        );
        let cg = c.reg_read(mm::MC_CG_CONFIG);
        c.reg_write(mm::MC_CG_CONFIG, cg | 0xf);
        mmio_rmw(c, mm::MC_ARB_CG, g::MC_ARB_CG::CG_ARB_REQ, ARB_F1);
    }

    step("DPM: subir tablas al SMC");
    if t.ulv {
        smc_write(c, ix::CG_ULV_PARAMETER, CG_ULV_PARAMETER_DFLT);
    }
    copy_to_smc(
        c,
        h.dpm_table + layout::UPLOAD_START as u32,
        &t.dpm[layout::UPLOAD_START..],
    );
    copy_to_smc(c, h.arb_table, &t.arb);
    if t.avfs.is_some() && h.avfs_mean != 0 && h.avfs_sclk_offset != 0 {
        copy_to_smc(c, h.avfs_mean, &t.mean_nsigma);
        copy_to_smc(c, h.avfs_sclk_offset, &t.sclk_offset);
    }
    if h.pm_fuse != 0 {
        let dw8 = smc_read(c, h.pm_fuse + 32);
        copy_to_smc(c, h.pm_fuse, &t.pm_fuses_with(dw8));
    }
    // polaris10_populate_clock_stretcher_data_table: apaga PWR_CKS_CNTL.CKS_ENABLE.
    if t.dpm[layout::SCLK_CKS_MASTER_EN0_7] != 0 {
        let v = smc_read(c, ix::PWR_CKS_CNTL);
        smc_write(c, ix::PWR_CKS_CNTL, v & !1);
    }
    // Verificación: lo que quedó en el SMC.
    let back = read_from_smc(c, h.dpm_table, t.dpm.len());
    let diff = back[layout::UPLOAD_START..]
        .iter()
        .zip(&t.dpm[layout::UPLOAD_START..])
        .filter(|(a, b)| a != b)
        .count();
    let _ = writeln!(log, "DpmTable releída: {diff} bytes distintos");
    if diff != 0 {
        return Err(format!("la DpmTable no quedó en el SMC ({diff} bytes)"));
    }

    step("DPM: VRHot, pantalla y EDC");
    if t.vrhot {
        send(
            c,
            log,
            "EnableVRHotGPIOInterrupt",
            msg::ENABLE_VRHOT_GPIO_INTERRUPT,
            None,
        );
    }
    send(c, log, "HasDisplay", msg::HAS_DISPLAY, None);
    send(
        c,
        log,
        "DisableEDCController",
        msg::DISABLE_EDC_CONTROLLER,
        None,
    );
    smc_rmw(c, ix::SCLK_PWRMGT_CNTL, spc::SCLK_PWRMGT_OFF, 0);
    step("DPM: controlador de voltaje del SMC");
    let svi2 = smc_read(c, PWR_SVI2_PLANE1_LOAD);
    smc_write(c, PWR_SVI2_PLANE1_LOAD, svi2 & !(SVI2_PSI1 | SVI2_PSI0_EN));
    send(
        c,
        log,
        "Voltage_Cntl_Enable",
        msg::VOLTAGE_CNTL_ENABLE,
        None,
    );
    if t.ulv {
        send(c, log, "EnableULV", msg::ENABLE_ULV, None);
    }
    send(
        c,
        log,
        "MASTER_DeepSleep_ON",
        msg::MASTER_DEEP_SLEEP_ON,
        None,
    );

    step("DPM: smu7_start_dpm");
    smc_rmw(c, ix::GENERAL_PWRMGT, gp::GLOBAL_PWRMGT_EN, 1);
    smc_rmw(c, ix::SCLK_PWRMGT_CNTL, spc::DYNAMIC_PM_EN, 1);
    smc_write(c, h.soft_regs + soft_regs::VOLTAGE_CHANGE_TIMEOUT, 0x1000);
    {
        let idx = bif_5_0::mm::PCIE_INDEX;
        let data = bif_5_0::mm::PCIE_DATA;
        c.reg_write(idx, bif_5_0::ix::SWRST_COMMAND_1);
        let v = c.reg_read(data);
        if v & SWRST_COMMAND_1_RESETLC != 0 {
            c.reg_write(idx, bif_5_0::ix::SWRST_COMMAND_1);
            c.reg_write(data, v & !SWRST_COMMAND_1_RESETLC);
        }
    }
    let hd = h.soft_regs + soft_regs::HANDSHAKE_DISABLES;
    let v = smc_read(c, hd);
    smc_write(c, hd, v | VCE_SCLK_HANDSHAKE_DISABLE);
    step("DPM: DPM_Enable (sclk)");
    let sclk_dpm = send(c, log, "DPM_Enable", msg::DPM_ENABLE, None);
    step("DPM: MCLKDPM_Enable");
    let mclk_dpm = send(c, log, "MCLKDPM_Enable", msg::MCLK_DPM_ENABLE, None);
    mmio_rmw(
        c,
        gmc_8_1::mm::MC_SEQ_CNTL_3,
        gmc_8_1::fields::MC_SEQ_CNTL_3::CAC_EN,
        1,
    );
    smc_write(c, ix::LCAC_MC0_CNTL, 0x5);
    smc_write(c, ix::LCAC_MC1_CNTL, 0x5);
    smc_write(c, ix::LCAC_CPL_CNTL, 0x10_0005);
    c.delay_us(10);
    smc_write(c, ix::LCAC_MC0_CNTL, 0x40_0005);
    smc_write(c, ix::LCAC_MC1_CNTL, 0x40_0005);
    smc_write(c, ix::LCAC_CPL_CNTL, 0x50_0005);
    // CPU Intel: amdgpu apaga el PCIe DPM.
    send(c, log, "PCIeDPM_Disable", msg::PCIE_DPM_DISABLE, None);

    step("DPM: CAC, límites de potencia y throttling térmico");
    send(c, log, "EnableCac", msg::ENABLE_CAC, None);
    send(c, log, "TDCLimitEnable", msg::TDC_LIMIT_ENABLE, None);
    if send(c, log, "PkgPwrLimitEnable", msg::PKG_PWR_LIMIT_ENABLE, None) == 1 {
        send(
            c,
            log,
            "PkgPwrSetLimit",
            msg::PKG_PWR_SET_LIMIT,
            Some(u32::from(t.power_limit) << 8),
        );
    }
    send(
        c,
        log,
        "OverDriveSetTargetTdp",
        msg::OVERDRIVE_SET_TARGET_TDP,
        Some(u32::from(t.tdp) * 256),
    );
    smc_rmw(c, ix::CG_THERMAL_CTRL, f::CG_THERMAL_CTRL::DPM_EVENT_SRC, 2);
    smc_rmw(c, ix::GENERAL_PWRMGT, gp::THERMAL_PROTECTION_DIS, 0);

    step("DPM: controlador térmico y ventilador");
    thermal(c, t, &h, log);

    step("DPM: sin pantallas (NoDisplay) y todos los niveles");
    send(c, log, "NoDisplay", msg::NO_DISPLAY, None);
    send(
        c,
        log,
        "SCLKDPM_SetEnabledMask",
        msg::SCLK_SET_ENABLED_MASK,
        Some((1 << t.sclk_levels) - 1),
    );
    send(
        c,
        log,
        "MCLKDPM_SetEnabledMask",
        msg::MCLK_SET_ENABLED_MASK,
        Some((1 << t.mclk_levels) - 1),
    );
    let feature_status = smc_read(c, ix::FEATURE_STATUS);
    let _ = writeln!(log, "FEATURE_STATUS {feature_status:#010x}");
    if sclk_dpm != 1 || mclk_dpm != 1 {
        return Err(format!(
            "el SMC rechazó el DPM: sclk {sclk_dpm:#x}, mclk {mclk_dpm:#x}"
        ));
    }
    Ok(Enabled {
        header: h,
        sclk_dpm,
        mclk_dpm,
        feature_status,
    })
}

/// `smu7_start_thermal_controller` (sin AVFS).
fn thermal(c: &mut dyn Card, t: &DpmTables, h: &Header, log: &mut String) {
    use f::{CG_FDO_CTRL2 as fdo2, CG_TACH_CTRL as tach, CG_THERMAL_INT as ti};
    // ucTachometerPulsesPerRevolution - 1 (la Nitro+ trae 2).
    smc_rmw(c, ix::CG_TACH_CTRL, tach::EDGE_PER_REV, 1);
    smc_rmw(c, ix::CG_FDO_CTRL2, fdo2::TACH_PWM_RESP_RATE, 0x28);
    // Rango: 0 .. usSoftwareShutdownTemp (en el DPM table no está: se pasa en t).
    smc_rmw(
        c,
        ix::CG_THERMAL_INT,
        ti::DIG_THERM_INTH,
        u32::from(t.shutdown_temp),
    );
    smc_rmw(c, ix::CG_THERMAL_INT, ti::DIG_THERM_INTL, 0);
    smc_rmw(
        c,
        ix::CG_THERMAL_CTRL,
        f::CG_THERMAL_CTRL::DIG_THERM_DPM,
        u32::from(t.shutdown_temp),
    );
    let mask = ti::THERM_INT_MASK.get(smc_read(c, ix::CG_THERMAL_INT));
    smc_rmw(c, ix::CG_THERMAL_INT, ti::THERM_INT_MASK, mask & !3);
    send(
        c,
        log,
        "Thermal_Cntl_Enable",
        msg::THERMAL_CNTL_ENABLE,
        None,
    );
    let Some(fan) = t.fan else {
        let _ = writeln!(
            log,
            "  sin tabla de ventilador: queda en manos del hardware"
        );
        return;
    };
    copy_to_smc(c, h.fan_table, &fan.to_smc());
    if t.fan_min_pwm != 0 {
        send(
            c,
            log,
            "SetFanMinPwm",
            msg::SET_FAN_MIN_PWM,
            Some(t.fan_min_pwm.into()),
        );
    }
    if t.fan_sclk_acoustic_limit != 0 {
        send(
            c,
            log,
            "SetFanSclkTarget",
            msg::SET_FAN_SCLK_TARGET,
            Some(t.fan_sclk_acoustic_limit),
        );
    }
    fan_auto(c, t, log);
}

/// `smu7_fan_ctrl_start_smc_fan_control` + `set_static_mode(STATIC)`.
pub fn fan_auto(c: &mut dyn Card, t: &DpmTables, log: &mut String) {
    send(
        c,
        log,
        "StartFanControl",
        msg::START_FAN_CONTROL,
        Some(FAN_CONTROL_TABLE),
    );
    if t.fan_target_temperature != 0 {
        send(
            c,
            log,
            "SetFanTemperatureTarget",
            msg::SET_FAN_TEMPERATURE_TARGET,
            Some(t.fan_target_temperature.into()),
        );
    }
    if t.zero_rpm {
        send(c, log, "EnableZeroRpm", msg::ENABLE_ZERO_RPM, None);
    }
    smc_rmw(c, ix::CG_FDO_CTRL2, f::CG_FDO_CTRL2::TMIN, 0);
    smc_rmw(
        c,
        ix::CG_FDO_CTRL2,
        f::CG_FDO_CTRL2::FDO_PWM_MODE,
        FDO_PWM_MODE_STATIC,
    );
}

/// `smu7_fan_ctrl_set_fan_speed_pwm`: para el control del SMC y fija el PWM (0..=255).
pub fn fan_pwm(c: &mut dyn Card, pwm: u8, log: &mut String) -> Result<(), String> {
    send(c, log, "StopFanControl", msg::STOP_FAN_CONTROL, None);
    let duty100 = f::CG_FDO_CTRL1::FMAX_DUTY100.get(smc_read(c, ix::CG_FDO_CTRL1));
    if duty100 == 0 {
        return Err("FMAX_DUTY100 = 0".into());
    }
    let duty = u32::from(pwm) * duty100 / 255;
    smc_rmw(c, ix::CG_FDO_CTRL0, f::CG_FDO_CTRL0::FDO_STATIC_DUTY, duty);
    smc_rmw(c, ix::CG_FDO_CTRL2, f::CG_FDO_CTRL2::TMIN, 0);
    smc_rmw(
        c,
        ix::CG_FDO_CTRL2,
        f::CG_FDO_CTRL2::FDO_PWM_MODE,
        FDO_PWM_MODE_STATIC,
    );
    Ok(())
}

/// Lo que se lee del estado actual.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Status {
    /// 10 kHz, de `API_GetSclkFrequency` / `API_GetMclkFrequency`.
    pub sclk: u32,
    pub mclk: u32,
    pub sclk_index: u32,
    pub mclk_index: u32,
    pub temp_c: i32,
    /// 0..=255.
    pub fan_pwm: u32,
    pub fan_rpm: u32,
    pub gfx_activity: u32,
}

/// `smu7_read_sensor` para relojes, temperatura y ventilador. `xclk` en 10 kHz.
pub fn status(c: &mut dyn Card, h: &Header, xclk: u32) -> Status {
    let mut s = Status::default();
    if send_msg(c, msg::GET_SCLK_FREQUENCY, None) == Ok(1) {
        s.sclk = c.reg_read(polaris_regs::smu_7_1_3::mm::SMC_MSG_ARG_0);
    }
    if send_msg(c, msg::GET_MCLK_FREQUENCY, None) == Ok(1) {
        s.mclk = c.reg_read(polaris_regs::smu_7_1_3::mm::SMC_MSG_ARG_0);
    }
    let idx = smc_read(c, ix::TARGET_AND_CURRENT_PROFILE_INDEX);
    s.sclk_index = f::TARGET_AND_CURRENT_PROFILE_INDEX::CURR_SCLK_INDEX.get(idx);
    s.mclk_index = f::TARGET_AND_CURRENT_PROFILE_INDEX::CURR_MCLK_INDEX.get(idx);
    let t = f::CG_MULT_THERMAL_STATUS::CTF_TEMP.get(smc_read(c, ix::CG_MULT_THERMAL_STATUS));
    s.temp_c = if t & 0x200 != 0 {
        255
    } else {
        (t & 0x1ff) as i32
    };
    let duty100 = f::CG_FDO_CTRL1::FMAX_DUTY100.get(smc_read(c, ix::CG_FDO_CTRL1));
    let duty = f::CG_THERMAL_STATUS::FDO_PWM_DUTY.get(smc_read(c, ix::CG_THERMAL_STATUS));
    if let Some(p) = (duty * 255).checked_div(duty100) {
        s.fan_pwm = p.min(255);
    }
    let period = smc_read(c, ix::CG_TACH_STATUS);
    if period != 0 {
        s.fan_rpm = (60 * u64::from(xclk) * 10_000 / u64::from(period)) as u32;
    }
    s.gfx_activity = smc_read(c, h.soft_regs + soft_regs::AVERAGE_GRAPHICS_ACTIVITY);
    s
}

/// Fuerza un nivel de núcleo o de memoria (`smu7_force_clock_level`) y espera hasta
/// `timeout_us` a que el SMC llegue. Devuelve los µs esperados.
pub fn force_level(
    c: &mut dyn Card,
    mclk: bool,
    level: u32,
    timeout_us: u32,
    log: &mut String,
) -> Option<u32> {
    let (m, name) = if mclk {
        (msg::MCLK_SET_ENABLED_MASK, "MCLKDPM_SetEnabledMask")
    } else {
        (msg::SCLK_SET_ENABLED_MASK, "SCLKDPM_SetEnabledMask")
    };
    if send(c, log, name, m, Some(1 << level)) != 1 {
        return None;
    }
    let field = if mclk {
        f::TARGET_AND_CURRENT_PROFILE_INDEX::CURR_MCLK_INDEX
    } else {
        f::TARGET_AND_CURRENT_PROFILE_INDEX::CURR_SCLK_INDEX
    };
    wait_for(c, timeout_us, |c| {
        field.get(smc_read(c, ix::TARGET_AND_CURRENT_PROFILE_INDEX)) == level
    })
}

/// Espera a que el reloj medido (`API_GetSclkFrequency` / `GetMclkFrequency`) quede a
/// menos de `tol_pct` % de `target` (10 kHz). Esos mensajes dan un promedio que tarda
/// cientos de ms en asentarse (corrida `20261204-184116`), así que se sondea cada 20 ms.
/// Devuelve el último estado y los ms esperados si llegó.
pub fn settle(
    c: &mut dyn Card,
    h: &Header,
    xclk: u32,
    mclk: bool,
    target: u32,
    tol_pct: u32,
    timeout_ms: u32,
) -> (Status, Option<u32>) {
    let mut waited = 0;
    loop {
        let s = status(c, h, xclk);
        let got = if mclk { s.mclk } else { s.sclk };
        if got.abs_diff(target) * 100 <= target * tol_pct {
            return (s, Some(waited));
        }
        if waited >= timeout_ms {
            return (s, None);
        }
        c.delay_us(20_000);
        waited += 20;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_gpu::FakeGpu;

    #[test]
    fn copy_keeps_smc_byte_order_and_tail() {
        let mut g = FakeGpu::new();
        g.smc.insert(0x3_0004, 0xaabb_ccdd);
        copy_to_smc(&mut g, 0x3_0000, &[1, 2, 3, 4, 5, 6]);
        assert_eq!(g.smc[&0x3_0000], 0x0102_0304);
        assert_eq!(g.smc[&0x3_0004], 0x0506_ccdd);
        assert_eq!(read_from_smc(&mut g, 0x3_0000, 6), [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn header_reads_pointers() {
        let mut g = FakeGpu::new();
        g.smc.insert(FW_HEADER + 0x34, 0x3_f294);
        g.smc.insert(FW_HEADER + 0x38, 0x3_fa00);
        g.smc.insert(FW_HEADER + 0x48, 0x3_f114);
        let h = Header::read(&mut g);
        assert_eq!(
            (h.dpm_table, h.fan_table, h.arb_table),
            (0x3_f294, 0x3_fa00, 0x3_f114)
        );
        assert!(h.valid());
    }

    #[test]
    fn force_waits_for_current_index() {
        let mut g = FakeGpu::new();
        let mut log = String::new();
        assert!(force_level(&mut g, false, 5, 1000, &mut log).is_some());
        assert_eq!(
            *g.messages.last().unwrap(),
            (msg::SCLK_SET_ENABLED_MASK, 1 << 5)
        );
        assert!(force_level(&mut g, true, 2, 1000, &mut log).is_some());
        let idx = g.smc[&ix::TARGET_AND_CURRENT_PROFILE_INDEX];
        assert_eq!(
            f::TARGET_AND_CURRENT_PROFILE_INDEX::CURR_MCLK_INDEX.get(idx),
            2
        );
    }

    #[test]
    fn settle_waits_for_measured_clock() {
        let mut g = FakeGpu::new();
        let h = Header::default();
        g.sclk_reply = 70_300;
        let (s, w) = settle(&mut g, &h, 2500, false, 141_100, 3, 100);
        assert_eq!((s.sclk, w), (70_300, None));
        g.sclk_reply = 140_000;
        assert_eq!(settle(&mut g, &h, 2500, false, 141_100, 3, 100).1, Some(0));
    }

    #[test]
    fn fan_pwm_scales_by_duty100() {
        let mut g = FakeGpu::new();
        g.smc.insert(ix::CG_FDO_CTRL1, 0x4009_2587);
        let mut log = String::new();
        fan_pwm(&mut g, 128, &mut log).unwrap();
        // duty100 = 0x87 = 135; 128 * 135 / 255 = 67.
        assert_eq!(g.smc[&ix::CG_FDO_CTRL0] & 0xff, 67);
        assert_eq!(
            f::CG_FDO_CTRL2::FDO_PWM_MODE.get(g.smc[&ix::CG_FDO_CTRL2]),
            1
        );
        assert_eq!(g.messages.last().unwrap().0, msg::STOP_FAN_CONTROL);
    }

    #[test]
    fn status_converts_like_amdgpu() {
        let mut g = FakeGpu::new();
        g.smc.insert(FW_HEADER + 0x30, 0x3_fa24);
        let h = Header::read(&mut g);
        g.smc.insert(ix::CG_MULT_THERMAL_STATUS, 33 << 9);
        g.smc.insert(ix::CG_FDO_CTRL1, 135);
        g.smc.insert(ix::CG_THERMAL_STATUS, 67 << 9);
        // 1500 RPM con xclk 25 MHz: 60 * 2500 * 10000 / 1500.
        g.smc.insert(ix::CG_TACH_STATUS, 1_000_000);
        g.sclk_reply = 141_100;
        let s = status(&mut g, &h, 2500);
        assert_eq!(
            (s.temp_c, s.fan_pwm, s.fan_rpm, s.sclk),
            (33, 126, 1500, 141_100)
        );
    }
}

/// `enable` completo con la ROM de la Nitro+ y los fusibles reales (se salta sin ellos).
#[cfg(test)]
mod rom_tests {
    use super::*;
    use crate::fake_gpu::FakeGpu;
    use polaris_atombios::atom::Interpreter;
    use polaris_atombios::smu74::dpm::{build, System};
    use polaris_atombios::smu74::fan::FanHardware;
    use polaris_atombios::smu74::link::PcieCaps;
    use polaris_atombios::AtomBios;
    use std::collections::BTreeMap;

    const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target");

    fn fuses() -> Option<BTreeMap<u32, u32>> {
        let t = std::fs::read_to_string(format!("{DIR}/smc-fixture/smc-regs.txt")).ok()?;
        let hex = |v: &str| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok();
        Some(
            t.lines()
                .filter_map(|l| {
                    let w: Vec<&str> = l.split_whitespace().collect();
                    (w.len() == 3 && w[0] == "efuse").then(|| Some((hex(w[1])?, hex(w[2])?)))?
                })
                .collect(),
        )
    }

    #[test]
    fn enable_uploads_tables_and_starts_dpm_in_amdgpu_order() {
        let (Ok(image), Some(fz)) = (std::fs::read(format!("{DIR}/vbios/polaris.rom")), fuses())
        else {
            eprintln!("sin ROM o fusibles; se salta");
            return;
        };
        let bios = AtomBios::new(&image).unwrap();
        let mut scratch = vec![0u32; 5 * 1024];
        let mut it = Interpreter::new(&image, &mut scratch).unwrap();
        let f = |a: u32| fz.get(&a).copied();
        let sys = System {
            device: 0x67df,
            revision: 0xe7,
            fuses: &f,
            pcie: PcieCaps::new(3, 16, 3, 16).without_dpm(),
            bios_scratch_4: 0x2_0000,
            gddr5: true,
            vram_width: 256,
            fan: FanHardware {
                duty100: 0x87,
                temp_sel: 0,
                xclk: 2500,
            },
        };
        let t = build(&bios, &mut it, &sys).unwrap();

        let mut g = FakeGpu::new();
        // Cabecera del firmware como la de la corrida 022420.
        for (o, v) in [
            (0x30, 0x3_fa24),
            (0x34, 0x3_f294),
            (0x38, 0x3_fa00),
            (0x48, 0x3_f114),
            (0x4c, 0x3_fa9c),
            (0x68, 0x3_fb88),
            (0x6c, 0x3_fb78),
        ] {
            g.smc.insert(FW_HEADER + o, v);
        }
        let mut log = String::new();
        let mut steps = Vec::new();
        let en = enable(&mut g, &t, &mut log, &mut |s| steps.push(s.to_string())).unwrap();
        assert_eq!((en.sclk_dpm, en.mclk_dpm), (1, 1));
        assert!(log.contains("DpmTable releída: 0 bytes distintos"), "{log}");
        let back = read_from_smc(&mut g, 0x3_f294, t.dpm.len());
        assert_eq!(&back[0x6c..], &t.dpm[0x6c..]);
        let order: Vec<u16> = g.messages.iter().map(|m| m.0).collect();
        let pos = |m: u16| {
            order
                .iter()
                .position(|&x| x == m)
                .unwrap_or_else(|| panic!("falta {m:#x}"))
        };
        // smu7_enable_dpm_tasks: voltaje -> DPM -> CAC -> potencia -> térmico -> ventilador.
        assert!(pos(msg::VOLTAGE_CNTL_ENABLE) < pos(msg::DPM_ENABLE));
        assert!(pos(msg::DPM_ENABLE) < pos(msg::MCLK_DPM_ENABLE));
        assert!(pos(msg::MCLK_DPM_ENABLE) < pos(msg::ENABLE_CAC));
        assert!(pos(msg::ENABLE_CAC) < pos(msg::PKG_PWR_LIMIT_ENABLE));
        assert!(pos(msg::THERMAL_CNTL_ENABLE) < pos(msg::START_FAN_CONTROL));
        assert_eq!(g.messages[pos(msg::PKG_PWR_SET_LIMIT)].1, 175 << 8);
        assert_eq!(g.messages[pos(msg::OVERDRIVE_SET_TARGET_TDP)].1, 180 * 256);
        assert_eq!(
            g.messages.last().unwrap(),
            &(msg::MCLK_SET_ENABLED_MASK, 0b111)
        );
        // DIG_THERM_INTH = usSoftwareShutdownTemp (91 °C) y alertas desenmascaradas.
        let ti = g.smc[&ix::CG_THERMAL_INT];
        assert_eq!(f::CG_THERMAL_INT::DIG_THERM_INTH.get(ti), 91);
        assert_eq!(f::CG_THERMAL_INT::THERM_INT_MASK.get(ti) & 3, 0);
        // Ventilador por tabla, en modo estático del FDO.
        assert_eq!(g.messages[pos(msg::START_FAN_CONTROL)].1, FAN_CONTROL_TABLE);
        assert_eq!(
            f::CG_FDO_CTRL2::FDO_PWM_MODE.get(g.smc[&ix::CG_FDO_CTRL2]),
            1
        );
        assert!(steps.iter().any(|s| s.contains("DPM_Enable")));
    }
}
