// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Valores comprobados a mano contra los headers asic_reg de Linux.
use polaris_regs::*;

#[test]
fn gfx_8_0() {
    assert_eq!(gfx_8_0::mm::GRBM_STATUS, 0x2004);
    assert_eq!(
        gfx_8_0::fields::GRBM_STATUS::GUI_ACTIVE,
        Field::new(0x8000_0000, 31)
    );
}

#[test]
fn gmc_8_1() {
    assert_eq!(gmc_8_1::mm::MC_VM_FB_LOCATION, 0x809);
}

#[test]
fn smu_7_1_3() {
    assert_eq!(smu_7_1_3::mm::SMC_IND_INDEX_0, 0x80);
    assert_eq!(smu_7_1_3::ix::SMC_PC_C, 0x8000_0370);
    assert_eq!(
        smu_7_1_3::fields::CURRENT_PG_STATUS::UVD_PG_STATUS,
        Field::new(0x4, 2)
    );
}

#[test]
fn dce_11_2() {
    assert_eq!(dce_11_2::mm::CRTC_CONTROL, 0x1b9c);
    assert_eq!(
        dce_11_2::fields::CRTC_CONTROL::CRTC_MASTER_EN,
        Field::new(0x1, 0)
    );
}

#[test]
fn oss_3_0() {
    assert_eq!(oss_3_0::mm::SRBM_STATUS, 0x394);
}

#[test]
fn bif_5_0() {
    assert_eq!(bif_5_0::mm::BIOS_SCRATCH_4, 0x5cd);
}
