// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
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
