// @generated por regs-gen; no editar a mano.
// Fuente: linux 0810bd27d7bb, drivers/gpu/drm/amd/include/asic_reg/gmc/gmc_8_1_{d,sh_mask}.h
// Aviso de la fuente original (MIT), que debe acompañar a este archivo:
//
//
// GMC_8_1 Register documentation
//
// Copyright (C) 2014  Advanced Micro Devices, Inc.
//
// Permission is hereby granted, free of charge, to any person obtaining a
// copy of this software and associated documentation files (the "Software"),
// to deal in the Software without restriction, including without limitation
// the rights to use, copy, modify, merge, publish, distribute, sublicense,
// and/or sell copies of the Software, and to permit persons to whom the
// Software is furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included
// in all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
// OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
// THE COPYRIGHT HOLDER(S) BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN
// AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
// CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
//

//! Registros de `gmc_8_1`: offsets, índices y campos.
#![allow(non_upper_case_globals, non_snake_case, clippy::all)]

use crate::Field;

/// Offsets MMIO en dwords (`mm*` en Linux).
pub mod mm {
    pub const ATC_ATS_CNTL: u32 = 0xcc9;
    pub const ATC_ATS_DEBUG: u32 = 0xcca;
    pub const ATC_ATS_DEFAULT_PAGE_CNTL: u32 = 0xcd1;
    pub const ATC_ATS_DEFAULT_PAGE_LOW: u32 = 0xcd0;
    pub const ATC_ATS_FAULT_CNTL: u32 = 0xccd;
    pub const ATC_ATS_FAULT_DEBUG: u32 = 0xccb;
    pub const ATC_ATS_FAULT_STATUS_ADDR: u32 = 0xccf;
    pub const ATC_ATS_FAULT_STATUS_INFO: u32 = 0xcce;
    pub const ATC_ATS_FAULT_STATUS_INFO2: u32 = 0xcd2;
    pub const ATC_ATS_SMU_STATUS: u32 = 0xd08;
    pub const ATC_ATS_STATUS: u32 = 0xccc;
    pub const ATC_ATS_VMID_STATUS: u32 = 0xd07;
    pub const ATC_L1RD_DEBUG2_TLB: u32 = 0xce2;
    pub const ATC_L1RD_DEBUG_TLB: u32 = 0xcde;
    pub const ATC_L1RD_STATUS: u32 = 0xce0;
    pub const ATC_L1WR_DEBUG2_TLB: u32 = 0xce3;
    pub const ATC_L1WR_DEBUG_TLB: u32 = 0xcdf;
    pub const ATC_L1WR_STATUS: u32 = 0xce1;
    pub const ATC_L1_ADDRESS_OFFSET: u32 = 0xcdd;
    pub const ATC_L1_CNTL: u32 = 0xcdc;
    pub const ATC_L2_CACHE_DATA0: u32 = 0xcd9;
    pub const ATC_L2_CACHE_DATA1: u32 = 0xcda;
    pub const ATC_L2_CACHE_DATA2: u32 = 0xcdb;
    pub const ATC_L2_CNTL: u32 = 0xcd5;
    pub const ATC_L2_CNTL2: u32 = 0xcd6;
    pub const ATC_L2_CNTL3: u32 = 0xd09;
    pub const ATC_L2_DEBUG: u32 = 0xcd7;
    pub const ATC_L2_DEBUG2: u32 = 0xcd8;
    pub const ATC_L2_STATUS: u32 = 0xd0a;
    pub const ATC_L2_STATUS2: u32 = 0xd0b;
    pub const ATC_MISC_CG: u32 = 0xcd4;
    pub const ATC_PERFCOUNTER0_CFG: u32 = 0x7c8;
    pub const ATC_PERFCOUNTER1_CFG: u32 = 0x7c9;
    pub const ATC_PERFCOUNTER2_CFG: u32 = 0x7ca;
    pub const ATC_PERFCOUNTER3_CFG: u32 = 0x7cb;
    pub const ATC_PERFCOUNTER_HI: u32 = 0x7af;
    pub const ATC_PERFCOUNTER_LO: u32 = 0x7a7;
    pub const ATC_PERFCOUNTER_RSLT_CNTL: u32 = 0x7d5;
    pub const ATC_VMID0_PASID_MAPPING: u32 = 0xce7;
    pub const ATC_VMID10_PASID_MAPPING: u32 = 0xcf1;
    pub const ATC_VMID11_PASID_MAPPING: u32 = 0xcf2;
    pub const ATC_VMID12_PASID_MAPPING: u32 = 0xcf3;
    pub const ATC_VMID13_PASID_MAPPING: u32 = 0xcf4;
    pub const ATC_VMID14_PASID_MAPPING: u32 = 0xcf5;
    pub const ATC_VMID15_PASID_MAPPING: u32 = 0xcf6;
    pub const ATC_VMID1_PASID_MAPPING: u32 = 0xce8;
    pub const ATC_VMID2_PASID_MAPPING: u32 = 0xce9;
    pub const ATC_VMID3_PASID_MAPPING: u32 = 0xcea;
    pub const ATC_VMID4_PASID_MAPPING: u32 = 0xceb;
    pub const ATC_VMID5_PASID_MAPPING: u32 = 0xcec;
    pub const ATC_VMID6_PASID_MAPPING: u32 = 0xced;
    pub const ATC_VMID7_PASID_MAPPING: u32 = 0xcee;
    pub const ATC_VMID8_PASID_MAPPING: u32 = 0xcef;
    pub const ATC_VMID9_PASID_MAPPING: u32 = 0xcf0;
    pub const ATC_VMID_PASID_MAPPING_UPDATE_STATUS: u32 = 0xce6;
    pub const ATC_VM_APERTURE0_CNTL: u32 = 0xcc4;
    pub const ATC_VM_APERTURE0_CNTL2: u32 = 0xcc6;
    pub const ATC_VM_APERTURE0_HIGH_ADDR: u32 = 0xcc2;
    pub const ATC_VM_APERTURE0_LOW_ADDR: u32 = 0xcc0;
    pub const ATC_VM_APERTURE1_CNTL: u32 = 0xcc5;
    pub const ATC_VM_APERTURE1_CNTL2: u32 = 0xcc7;
    pub const ATC_VM_APERTURE1_HIGH_ADDR: u32 = 0xcc3;
    pub const ATC_VM_APERTURE1_LOW_ADDR: u32 = 0xcc1;
    pub const CC_MC_MAX_CHANNEL: u32 = 0x96e;
    pub const CHUB_ATC_PERFCOUNTER0_CFG: u32 = 0x7d8;
    pub const CHUB_ATC_PERFCOUNTER1_CFG: u32 = 0x7d9;
    pub const CHUB_ATC_PERFCOUNTER_HI: u32 = 0x7d7;
    pub const CHUB_ATC_PERFCOUNTER_LO: u32 = 0x7d6;
    pub const CHUB_ATC_PERFCOUNTER_RSLT_CNTL: u32 = 0x7da;
    pub const DLL_CNTL: u32 = 0xae9;
    pub const GMCON_DEBUG: u32 = 0xd5f;
    pub const GMCON_LPT_TARGET: u32 = 0xd53;
    pub const GMCON_MASK: u32 = 0xd52;
    pub const GMCON_MISC: u32 = 0xd43;
    pub const GMCON_MISC2: u32 = 0xd44;
    pub const GMCON_MISC3: u32 = 0xd51;
    pub const GMCON_PERF_MON_CNTL0: u32 = 0xd4a;
    pub const GMCON_PERF_MON_CNTL1: u32 = 0xd4b;
    pub const GMCON_PERF_MON_RSLT0: u32 = 0xd4c;
    pub const GMCON_PERF_MON_RSLT1: u32 = 0xd4d;
    pub const GMCON_PGFSM_CONFIG: u32 = 0xd4e;
    pub const GMCON_PGFSM_READ: u32 = 0xd50;
    pub const GMCON_PGFSM_WRITE: u32 = 0xd4f;
    pub const GMCON_RENG_EXECUTE: u32 = 0xd42;
    pub const GMCON_RENG_RAM_DATA: u32 = 0xd41;
    pub const GMCON_RENG_RAM_INDEX: u32 = 0xd40;
    pub const GMCON_STCTRL_REGISTER_SAVE_EXCL_SET0: u32 = 0xd48;
    pub const GMCON_STCTRL_REGISTER_SAVE_EXCL_SET1: u32 = 0xd49;
    pub const GMCON_STCTRL_REGISTER_SAVE_RANGE0: u32 = 0xd45;
    pub const GMCON_STCTRL_REGISTER_SAVE_RANGE1: u32 = 0xd46;
    pub const GMCON_STCTRL_REGISTER_SAVE_RANGE2: u32 = 0xd47;
    pub const MCIF_WB0_MCIF_WB_ARBITRATION_CONTROL: u32 = 0x5e84;
    pub const MCIF_WB0_MCIF_WB_BUFMGR_CUR_LINE_R: u32 = 0x5e79;
    pub const MCIF_WB0_MCIF_WB_BUFMGR_STATUS: u32 = 0x5e7a;
    pub const MCIF_WB0_MCIF_WB_BUFMGR_SW_CONTROL: u32 = 0x5e78;
    pub const MCIF_WB0_MCIF_WB_BUFMGR_VCE_CONTROL: u32 = 0x5e98;
    pub const MCIF_WB0_MCIF_WB_BUF_1_ADDR_C: u32 = 0x5e8a;
    pub const MCIF_WB0_MCIF_WB_BUF_1_ADDR_C_OFFSET: u32 = 0x5e8b;
    pub const MCIF_WB0_MCIF_WB_BUF_1_ADDR_Y: u32 = 0x5e88;
    pub const MCIF_WB0_MCIF_WB_BUF_1_ADDR_Y_OFFSET: u32 = 0x5e89;
    pub const MCIF_WB0_MCIF_WB_BUF_1_STATUS: u32 = 0x5e7c;
    pub const MCIF_WB0_MCIF_WB_BUF_1_STATUS2: u32 = 0x5e7d;
    pub const MCIF_WB0_MCIF_WB_BUF_2_ADDR_C: u32 = 0x5e8e;
    pub const MCIF_WB0_MCIF_WB_BUF_2_ADDR_C_OFFSET: u32 = 0x5e8f;
    pub const MCIF_WB0_MCIF_WB_BUF_2_ADDR_Y: u32 = 0x5e8c;
    pub const MCIF_WB0_MCIF_WB_BUF_2_ADDR_Y_OFFSET: u32 = 0x5e8d;
    pub const MCIF_WB0_MCIF_WB_BUF_2_STATUS: u32 = 0x5e7e;
    pub const MCIF_WB0_MCIF_WB_BUF_2_STATUS2: u32 = 0x5e7f;
    pub const MCIF_WB0_MCIF_WB_BUF_3_ADDR_C: u32 = 0x5e92;
    pub const MCIF_WB0_MCIF_WB_BUF_3_ADDR_C_OFFSET: u32 = 0x5e93;
    pub const MCIF_WB0_MCIF_WB_BUF_3_ADDR_Y: u32 = 0x5e90;
    pub const MCIF_WB0_MCIF_WB_BUF_3_ADDR_Y_OFFSET: u32 = 0x5e91;
    pub const MCIF_WB0_MCIF_WB_BUF_3_STATUS: u32 = 0x5e80;
    pub const MCIF_WB0_MCIF_WB_BUF_3_STATUS2: u32 = 0x5e81;
    pub const MCIF_WB0_MCIF_WB_BUF_4_ADDR_C: u32 = 0x5e96;
    pub const MCIF_WB0_MCIF_WB_BUF_4_ADDR_C_OFFSET: u32 = 0x5e97;
    pub const MCIF_WB0_MCIF_WB_BUF_4_ADDR_Y: u32 = 0x5e94;
    pub const MCIF_WB0_MCIF_WB_BUF_4_ADDR_Y_OFFSET: u32 = 0x5e95;
    pub const MCIF_WB0_MCIF_WB_BUF_4_STATUS: u32 = 0x5e82;
    pub const MCIF_WB0_MCIF_WB_BUF_4_STATUS2: u32 = 0x5e83;
    pub const MCIF_WB0_MCIF_WB_BUF_PITCH: u32 = 0x5e7b;
    pub const MCIF_WB0_MCIF_WB_HVVMID_CONTROL: u32 = 0x5e99;
    pub const MCIF_WB0_MCIF_WB_TEST_DEBUG_DATA: u32 = 0x5e87;
    pub const MCIF_WB0_MCIF_WB_TEST_DEBUG_INDEX: u32 = 0x5e86;
    pub const MCIF_WB0_MCIF_WB_URGENCY_WATERMARK: u32 = 0x5e85;
    pub const MCIF_WB1_MCIF_WB_ARBITRATION_CONTROL: u32 = 0x5ec4;
    pub const MCIF_WB1_MCIF_WB_BUFMGR_CUR_LINE_R: u32 = 0x5eb9;
    pub const MCIF_WB1_MCIF_WB_BUFMGR_STATUS: u32 = 0x5eba;
    pub const MCIF_WB1_MCIF_WB_BUFMGR_SW_CONTROL: u32 = 0x5eb8;
    pub const MCIF_WB1_MCIF_WB_BUFMGR_VCE_CONTROL: u32 = 0x5ed8;
    pub const MCIF_WB1_MCIF_WB_BUF_1_ADDR_C: u32 = 0x5eca;
    pub const MCIF_WB1_MCIF_WB_BUF_1_ADDR_C_OFFSET: u32 = 0x5ecb;
    pub const MCIF_WB1_MCIF_WB_BUF_1_ADDR_Y: u32 = 0x5ec8;
    pub const MCIF_WB1_MCIF_WB_BUF_1_ADDR_Y_OFFSET: u32 = 0x5ec9;
    pub const MCIF_WB1_MCIF_WB_BUF_1_STATUS: u32 = 0x5ebc;
    pub const MCIF_WB1_MCIF_WB_BUF_1_STATUS2: u32 = 0x5ebd;
    pub const MCIF_WB1_MCIF_WB_BUF_2_ADDR_C: u32 = 0x5ece;
    pub const MCIF_WB1_MCIF_WB_BUF_2_ADDR_C_OFFSET: u32 = 0x5ecf;
    pub const MCIF_WB1_MCIF_WB_BUF_2_ADDR_Y: u32 = 0x5ecc;
    pub const MCIF_WB1_MCIF_WB_BUF_2_ADDR_Y_OFFSET: u32 = 0x5ecd;
    pub const MCIF_WB1_MCIF_WB_BUF_2_STATUS: u32 = 0x5ebe;
    pub const MCIF_WB1_MCIF_WB_BUF_2_STATUS2: u32 = 0x5ebf;
    pub const MCIF_WB1_MCIF_WB_BUF_3_ADDR_C: u32 = 0x5ed2;
    pub const MCIF_WB1_MCIF_WB_BUF_3_ADDR_C_OFFSET: u32 = 0x5ed3;
    pub const MCIF_WB1_MCIF_WB_BUF_3_ADDR_Y: u32 = 0x5ed0;
    pub const MCIF_WB1_MCIF_WB_BUF_3_ADDR_Y_OFFSET: u32 = 0x5ed1;
    pub const MCIF_WB1_MCIF_WB_BUF_3_STATUS: u32 = 0x5ec0;
    pub const MCIF_WB1_MCIF_WB_BUF_3_STATUS2: u32 = 0x5ec1;
    pub const MCIF_WB1_MCIF_WB_BUF_4_ADDR_C: u32 = 0x5ed6;
    pub const MCIF_WB1_MCIF_WB_BUF_4_ADDR_C_OFFSET: u32 = 0x5ed7;
    pub const MCIF_WB1_MCIF_WB_BUF_4_ADDR_Y: u32 = 0x5ed4;
    pub const MCIF_WB1_MCIF_WB_BUF_4_ADDR_Y_OFFSET: u32 = 0x5ed5;
    pub const MCIF_WB1_MCIF_WB_BUF_4_STATUS: u32 = 0x5ec2;
    pub const MCIF_WB1_MCIF_WB_BUF_4_STATUS2: u32 = 0x5ec3;
    pub const MCIF_WB1_MCIF_WB_BUF_PITCH: u32 = 0x5ebb;
    pub const MCIF_WB1_MCIF_WB_HVVMID_CONTROL: u32 = 0x5ed9;
    pub const MCIF_WB1_MCIF_WB_TEST_DEBUG_DATA: u32 = 0x5ec7;
    pub const MCIF_WB1_MCIF_WB_TEST_DEBUG_INDEX: u32 = 0x5ec6;
    pub const MCIF_WB1_MCIF_WB_URGENCY_WATERMARK: u32 = 0x5ec5;
    pub const MCIF_WB2_MCIF_WB_ARBITRATION_CONTROL: u32 = 0x5f04;
    pub const MCIF_WB2_MCIF_WB_BUFMGR_CUR_LINE_R: u32 = 0x5ef9;
    pub const MCIF_WB2_MCIF_WB_BUFMGR_STATUS: u32 = 0x5efa;
    pub const MCIF_WB2_MCIF_WB_BUFMGR_SW_CONTROL: u32 = 0x5ef8;
    pub const MCIF_WB2_MCIF_WB_BUFMGR_VCE_CONTROL: u32 = 0x5f18;
    pub const MCIF_WB2_MCIF_WB_BUF_1_ADDR_C: u32 = 0x5f0a;
    pub const MCIF_WB2_MCIF_WB_BUF_1_ADDR_C_OFFSET: u32 = 0x5f0b;
    pub const MCIF_WB2_MCIF_WB_BUF_1_ADDR_Y: u32 = 0x5f08;
    pub const MCIF_WB2_MCIF_WB_BUF_1_ADDR_Y_OFFSET: u32 = 0x5f09;
    pub const MCIF_WB2_MCIF_WB_BUF_1_STATUS: u32 = 0x5efc;
    pub const MCIF_WB2_MCIF_WB_BUF_1_STATUS2: u32 = 0x5efd;
    pub const MCIF_WB2_MCIF_WB_BUF_2_ADDR_C: u32 = 0x5f0e;
    pub const MCIF_WB2_MCIF_WB_BUF_2_ADDR_C_OFFSET: u32 = 0x5f0f;
    pub const MCIF_WB2_MCIF_WB_BUF_2_ADDR_Y: u32 = 0x5f0c;
    pub const MCIF_WB2_MCIF_WB_BUF_2_ADDR_Y_OFFSET: u32 = 0x5f0d;
    pub const MCIF_WB2_MCIF_WB_BUF_2_STATUS: u32 = 0x5efe;
    pub const MCIF_WB2_MCIF_WB_BUF_2_STATUS2: u32 = 0x5eff;
    pub const MCIF_WB2_MCIF_WB_BUF_3_ADDR_C: u32 = 0x5f12;
    pub const MCIF_WB2_MCIF_WB_BUF_3_ADDR_C_OFFSET: u32 = 0x5f13;
    pub const MCIF_WB2_MCIF_WB_BUF_3_ADDR_Y: u32 = 0x5f10;
    pub const MCIF_WB2_MCIF_WB_BUF_3_ADDR_Y_OFFSET: u32 = 0x5f11;
    pub const MCIF_WB2_MCIF_WB_BUF_3_STATUS: u32 = 0x5f00;
    pub const MCIF_WB2_MCIF_WB_BUF_3_STATUS2: u32 = 0x5f01;
    pub const MCIF_WB2_MCIF_WB_BUF_4_ADDR_C: u32 = 0x5f16;
    pub const MCIF_WB2_MCIF_WB_BUF_4_ADDR_C_OFFSET: u32 = 0x5f17;
    pub const MCIF_WB2_MCIF_WB_BUF_4_ADDR_Y: u32 = 0x5f14;
    pub const MCIF_WB2_MCIF_WB_BUF_4_ADDR_Y_OFFSET: u32 = 0x5f15;
    pub const MCIF_WB2_MCIF_WB_BUF_4_STATUS: u32 = 0x5f02;
    pub const MCIF_WB2_MCIF_WB_BUF_4_STATUS2: u32 = 0x5f03;
    pub const MCIF_WB2_MCIF_WB_BUF_PITCH: u32 = 0x5efb;
    pub const MCIF_WB2_MCIF_WB_HVVMID_CONTROL: u32 = 0x5f19;
    pub const MCIF_WB2_MCIF_WB_TEST_DEBUG_DATA: u32 = 0x5f07;
    pub const MCIF_WB2_MCIF_WB_TEST_DEBUG_INDEX: u32 = 0x5f06;
    pub const MCIF_WB2_MCIF_WB_URGENCY_WATERMARK: u32 = 0x5f05;
    pub const MCIF_WB_ARBITRATION_CONTROL: u32 = 0x5e84;
    pub const MCIF_WB_BUFMGR_CUR_LINE_R: u32 = 0x5e79;
    pub const MCIF_WB_BUFMGR_STATUS: u32 = 0x5e7a;
    pub const MCIF_WB_BUFMGR_SW_CONTROL: u32 = 0x5e78;
    pub const MCIF_WB_BUFMGR_VCE_CONTROL: u32 = 0x5e98;
    pub const MCIF_WB_BUF_1_ADDR_C: u32 = 0x5e8a;
    pub const MCIF_WB_BUF_1_ADDR_C_OFFSET: u32 = 0x5e8b;
    pub const MCIF_WB_BUF_1_ADDR_Y: u32 = 0x5e88;
    pub const MCIF_WB_BUF_1_ADDR_Y_OFFSET: u32 = 0x5e89;
    pub const MCIF_WB_BUF_1_STATUS: u32 = 0x5e7c;
    pub const MCIF_WB_BUF_1_STATUS2: u32 = 0x5e7d;
    pub const MCIF_WB_BUF_2_ADDR_C: u32 = 0x5e8e;
    pub const MCIF_WB_BUF_2_ADDR_C_OFFSET: u32 = 0x5e8f;
    pub const MCIF_WB_BUF_2_ADDR_Y: u32 = 0x5e8c;
    pub const MCIF_WB_BUF_2_ADDR_Y_OFFSET: u32 = 0x5e8d;
    pub const MCIF_WB_BUF_2_STATUS: u32 = 0x5e7e;
    pub const MCIF_WB_BUF_2_STATUS2: u32 = 0x5e7f;
    pub const MCIF_WB_BUF_3_ADDR_C: u32 = 0x5e92;
    pub const MCIF_WB_BUF_3_ADDR_C_OFFSET: u32 = 0x5e93;
    pub const MCIF_WB_BUF_3_ADDR_Y: u32 = 0x5e90;
    pub const MCIF_WB_BUF_3_ADDR_Y_OFFSET: u32 = 0x5e91;
    pub const MCIF_WB_BUF_3_STATUS: u32 = 0x5e80;
    pub const MCIF_WB_BUF_3_STATUS2: u32 = 0x5e81;
    pub const MCIF_WB_BUF_4_ADDR_C: u32 = 0x5e96;
    pub const MCIF_WB_BUF_4_ADDR_C_OFFSET: u32 = 0x5e97;
    pub const MCIF_WB_BUF_4_ADDR_Y: u32 = 0x5e94;
    pub const MCIF_WB_BUF_4_ADDR_Y_OFFSET: u32 = 0x5e95;
    pub const MCIF_WB_BUF_4_STATUS: u32 = 0x5e82;
    pub const MCIF_WB_BUF_4_STATUS2: u32 = 0x5e83;
    pub const MCIF_WB_BUF_PITCH: u32 = 0x5e7b;
    pub const MCIF_WB_HVVMID_CONTROL: u32 = 0x5e99;
    pub const MCIF_WB_TEST_DEBUG_DATA: u32 = 0x5e87;
    pub const MCIF_WB_TEST_DEBUG_INDEX: u32 = 0x5e86;
    pub const MCIF_WB_URGENCY_WATERMARK: u32 = 0x5e85;
    pub const MCLK_PWRMGT_CNTL: u32 = 0xae8;
    pub const MC_ARB_ADDR_HASH: u32 = 0x9dc;
    pub const MC_ARB_ADDR_SWIZ0: u32 = 0x9cb;
    pub const MC_ARB_ADDR_SWIZ1: u32 = 0x9cc;
    pub const MC_ARB_AGE_CNTL: u32 = 0x9bf;
    pub const MC_ARB_AGE_RD: u32 = 0x9e9;
    pub const MC_ARB_AGE_WR: u32 = 0x9ea;
    pub const MC_ARB_ATOMIC: u32 = 0x9be;
    pub const MC_ARB_BANKMAP: u32 = 0x9d7;
    pub const MC_ARB_BURST_TIME: u32 = 0xa02;
    pub const MC_ARB_BUSY_STATUS: u32 = 0x9fd;
    pub const MC_ARB_CAC_CNTL: u32 = 0x9d4;
    pub const MC_ARB_CG: u32 = 0x9fa;
    pub const MC_ARB_DRAM_TIMING: u32 = 0x9dd;
    pub const MC_ARB_DRAM_TIMING2: u32 = 0x9de;
    pub const MC_ARB_DRAM_TIMING2_1: u32 = 0x9ff;
    pub const MC_ARB_DRAM_TIMING_1: u32 = 0x9fc;
    pub const MC_ARB_FED_CNTL: u32 = 0x9c1;
    pub const MC_ARB_GDEC_RD_CNTL: u32 = 0x9ee;
    pub const MC_ARB_GDEC_WR_CNTL: u32 = 0x9ef;
    pub const MC_ARB_GECC2: u32 = 0x9c9;
    pub const MC_ARB_GECC2_CLI: u32 = 0x9ca;
    pub const MC_ARB_GECC2_DEBUG: u32 = 0x9c4;
    pub const MC_ARB_GECC2_DEBUG2: u32 = 0x9c5;
    pub const MC_ARB_GECC2_MISC: u32 = 0x9c3;
    pub const MC_ARB_GECC2_STATUS: u32 = 0x9c2;
    pub const MC_ARB_GRUB: u32 = 0x9c8;
    pub const MC_ARB_GRUB2: u32 = 0xa01;
    pub const MC_ARB_GRUB_PRIORITY1_RD: u32 = 0xdd8;
    pub const MC_ARB_GRUB_PRIORITY1_WR: u32 = 0xdd9;
    pub const MC_ARB_GRUB_PRIORITY2_RD: u32 = 0xdda;
    pub const MC_ARB_GRUB_PRIORITY2_WR: u32 = 0xddb;
    pub const MC_ARB_GRUB_PROMOTE: u32 = 0x9ce;
    pub const MC_ARB_GRUB_REALTIME_RD: u32 = 0x9f9;
    pub const MC_ARB_GRUB_REALTIME_WR: u32 = 0x9fb;
    pub const MC_ARB_HARSH_BWCNT0_RD: u32 = 0xdce;
    pub const MC_ARB_HARSH_BWCNT0_WR: u32 = 0xdcf;
    pub const MC_ARB_HARSH_BWCNT1_RD: u32 = 0xdd0;
    pub const MC_ARB_HARSH_BWCNT1_WR: u32 = 0xdd1;
    pub const MC_ARB_HARSH_BWPERIOD0_RD: u32 = 0xdca;
    pub const MC_ARB_HARSH_BWPERIOD0_WR: u32 = 0xdcb;
    pub const MC_ARB_HARSH_BWPERIOD1_RD: u32 = 0xdcc;
    pub const MC_ARB_HARSH_BWPERIOD1_WR: u32 = 0xdcd;
    pub const MC_ARB_HARSH_CTL_RD: u32 = 0xdd6;
    pub const MC_ARB_HARSH_CTL_WR: u32 = 0xdd7;
    pub const MC_ARB_HARSH_EN_RD: u32 = 0xdc0;
    pub const MC_ARB_HARSH_EN_WR: u32 = 0xdc1;
    pub const MC_ARB_HARSH_SAT0_RD: u32 = 0xdd2;
    pub const MC_ARB_HARSH_SAT0_WR: u32 = 0xdd3;
    pub const MC_ARB_HARSH_SAT1_RD: u32 = 0xdd4;
    pub const MC_ARB_HARSH_SAT1_WR: u32 = 0xdd5;
    pub const MC_ARB_HARSH_TX_HI0_RD: u32 = 0xdc2;
    pub const MC_ARB_HARSH_TX_HI0_WR: u32 = 0xdc3;
    pub const MC_ARB_HARSH_TX_HI1_RD: u32 = 0xdc4;
    pub const MC_ARB_HARSH_TX_HI1_WR: u32 = 0xdc5;
    pub const MC_ARB_HARSH_TX_LO0_RD: u32 = 0xdc6;
    pub const MC_ARB_HARSH_TX_LO0_WR: u32 = 0xdc7;
    pub const MC_ARB_HARSH_TX_LO1_RD: u32 = 0xdc8;
    pub const MC_ARB_HARSH_TX_LO1_WR: u32 = 0xdc9;
    pub const MC_ARB_LAZY0_RD: u32 = 0x9e5;
    pub const MC_ARB_LAZY0_WR: u32 = 0x9e6;
    pub const MC_ARB_LAZY1_RD: u32 = 0x9e7;
    pub const MC_ARB_LAZY1_WR: u32 = 0x9e8;
    pub const MC_ARB_LM_RD: u32 = 0x9f0;
    pub const MC_ARB_LM_WR: u32 = 0x9f1;
    pub const MC_ARB_MAX_LAT_CID: u32 = 0x9f6;
    pub const MC_ARB_MAX_LAT_RSLT0: u32 = 0x9f7;
    pub const MC_ARB_MAX_LAT_RSLT1: u32 = 0x9f8;
    pub const MC_ARB_MINCLKS: u32 = 0x9da;
    pub const MC_ARB_MISC: u32 = 0x9d6;
    pub const MC_ARB_MISC2: u32 = 0x9d5;
    pub const MC_ARB_MISC3: u32 = 0x9cd;
    pub const MC_ARB_PERFCOUNTER0_CFG: u32 = 0x7bc;
    pub const MC_ARB_PERFCOUNTER1_CFG: u32 = 0x7bd;
    pub const MC_ARB_PERFCOUNTER2_CFG: u32 = 0x7be;
    pub const MC_ARB_PERFCOUNTER3_CFG: u32 = 0x7bf;
    pub const MC_ARB_PERFCOUNTER_HI: u32 = 0x7ae;
    pub const MC_ARB_PERFCOUNTER_LO: u32 = 0x7a6;
    pub const MC_ARB_PERFCOUNTER_RSLT_CNTL: u32 = 0x7d4;
    pub const MC_ARB_PERF_CID: u32 = 0x9c6;
    pub const MC_ARB_PM_CNTL: u32 = 0x9ed;
    pub const MC_ARB_POP: u32 = 0x9d9;
    pub const MC_ARB_RAMCFG: u32 = 0x9d8;
    pub const MC_ARB_REMREQ: u32 = 0x9f2;
    pub const MC_ARB_REPLAY: u32 = 0x9f3;
    pub const MC_ARB_RET_CREDITS2: u32 = 0x9c0;
    pub const MC_ARB_RET_CREDITS_RD: u32 = 0x9f4;
    pub const MC_ARB_RET_CREDITS_WR: u32 = 0x9f5;
    pub const MC_ARB_RFSH_CNTL: u32 = 0x9eb;
    pub const MC_ARB_RFSH_RATE: u32 = 0x9ec;
    pub const MC_ARB_RTT_CNTL0: u32 = 0x9d0;
    pub const MC_ARB_RTT_CNTL1: u32 = 0x9d1;
    pub const MC_ARB_RTT_CNTL2: u32 = 0x9d2;
    pub const MC_ARB_RTT_DATA: u32 = 0x9cf;
    pub const MC_ARB_RTT_DEBUG: u32 = 0x9d3;
    pub const MC_ARB_SNOOP: u32 = 0x9c7;
    pub const MC_ARB_SQM_CNTL: u32 = 0x9db;
    pub const MC_ARB_TM_CNTL_RD: u32 = 0x9e3;
    pub const MC_ARB_TM_CNTL_WR: u32 = 0x9e4;
    pub const MC_ARB_WTM_CNTL_RD: u32 = 0x9df;
    pub const MC_ARB_WTM_CNTL_WR: u32 = 0x9e0;
    pub const MC_ARB_WTM_GRPWT_RD: u32 = 0x9e1;
    pub const MC_ARB_WTM_GRPWT_WR: u32 = 0x9e2;
    pub const MC_BIST_AUTO_CNTL: u32 = 0xa06;
    pub const MC_BIST_CMD_CNTL: u32 = 0xa8e;
    pub const MC_BIST_CMP_CNTL: u32 = 0xa8d;
    pub const MC_BIST_CMP_CNTL_2: u32 = 0xab6;
    pub const MC_BIST_CNTL: u32 = 0xa05;
    pub const MC_BIST_DATA_MASK: u32 = 0xa12;
    pub const MC_BIST_DATA_WORD0: u32 = 0xa0a;
    pub const MC_BIST_DATA_WORD1: u32 = 0xa0b;
    pub const MC_BIST_DATA_WORD2: u32 = 0xa0c;
    pub const MC_BIST_DATA_WORD3: u32 = 0xa0d;
    pub const MC_BIST_DATA_WORD4: u32 = 0xa0e;
    pub const MC_BIST_DATA_WORD5: u32 = 0xa0f;
    pub const MC_BIST_DATA_WORD6: u32 = 0xa10;
    pub const MC_BIST_DATA_WORD7: u32 = 0xa11;
    pub const MC_BIST_DIR_CNTL: u32 = 0xa07;
    pub const MC_BIST_EADDR: u32 = 0xa09;
    pub const MC_BIST_MISMATCH_ADDR: u32 = 0xa13;
    pub const MC_BIST_RDATA_EDC: u32 = 0xa1d;
    pub const MC_BIST_RDATA_MASK: u32 = 0xa1c;
    pub const MC_BIST_RDATA_WORD0: u32 = 0xa14;
    pub const MC_BIST_RDATA_WORD1: u32 = 0xa15;
    pub const MC_BIST_RDATA_WORD2: u32 = 0xa16;
    pub const MC_BIST_RDATA_WORD3: u32 = 0xa17;
    pub const MC_BIST_RDATA_WORD4: u32 = 0xa18;
    pub const MC_BIST_RDATA_WORD5: u32 = 0xa19;
    pub const MC_BIST_RDATA_WORD6: u32 = 0xa1a;
    pub const MC_BIST_RDATA_WORD7: u32 = 0xa1b;
    pub const MC_BIST_SADDR: u32 = 0xa08;
    pub const MC_CG_CONFIG: u32 = 0x96f;
    pub const MC_CG_CONFIG_MCD: u32 = 0x829;
    pub const MC_CG_DATAPORT: u32 = 0xa21;
    pub const MC_CITF_CNTL: u32 = 0x970;
    pub const MC_CITF_CREDITS_ARB_RD: u32 = 0x972;
    pub const MC_CITF_CREDITS_ARB_RD2: u32 = 0x97e;
    pub const MC_CITF_CREDITS_ARB_WR: u32 = 0x973;
    pub const MC_CITF_CREDITS_VM: u32 = 0x971;
    pub const MC_CITF_CREDITS_XBAR: u32 = 0x989;
    pub const MC_CITF_DAGB_CNTL: u32 = 0x974;
    pub const MC_CITF_DAGB_DLY: u32 = 0x977;
    pub const MC_CITF_INT_CREDITS: u32 = 0x975;
    pub const MC_CITF_INT_CREDITS_WR: u32 = 0x97d;
    pub const MC_CITF_MISC_RD_CG: u32 = 0x992;
    pub const MC_CITF_MISC_VM_CG: u32 = 0x994;
    pub const MC_CITF_MISC_WR_CG: u32 = 0x993;
    pub const MC_CITF_PERFCOUNTER0_CFG: u32 = 0x7b0;
    pub const MC_CITF_PERFCOUNTER1_CFG: u32 = 0x7b1;
    pub const MC_CITF_PERFCOUNTER2_CFG: u32 = 0x7b2;
    pub const MC_CITF_PERFCOUNTER3_CFG: u32 = 0x7b3;
    pub const MC_CITF_PERFCOUNTER_HI: u32 = 0x7a8;
    pub const MC_CITF_PERFCOUNTER_LO: u32 = 0x7a0;
    pub const MC_CITF_PERFCOUNTER_RSLT_CNTL: u32 = 0x7ce;
    pub const MC_CITF_PERF_MON_CNTL2: u32 = 0x98e;
    pub const MC_CITF_PERF_MON_RSLT2: u32 = 0x991;
    pub const MC_CITF_REMREQ: u32 = 0x97a;
    pub const MC_CITF_RET_MODE: u32 = 0x976;
    pub const MC_CITF_WTM_RD_CNTL: u32 = 0x97f;
    pub const MC_CITF_WTM_WR_CNTL: u32 = 0x980;
    pub const MC_CITF_XTRA_ENABLE: u32 = 0x96d;
    pub const MC_CONFIG: u32 = 0x800;
    pub const MC_CONFIG_MCD: u32 = 0x828;
    pub const MC_DLB_CONFIG0: u32 = 0xd93;
    pub const MC_DLB_CONFIG1: u32 = 0xd94;
    pub const MC_DLB_MISCCTRL0: u32 = 0xd90;
    pub const MC_DLB_MISCCTRL1: u32 = 0xd91;
    pub const MC_DLB_MISCCTRL2: u32 = 0xd92;
    pub const MC_DLB_SETUP: u32 = 0xd95;
    pub const MC_DLB_SETUPFIFO: u32 = 0xd97;
    pub const MC_DLB_SETUPSWEEP: u32 = 0xd96;
    pub const MC_DLB_STATUS: u32 = 0xd99;
    pub const MC_DLB_STATUS_MISC0: u32 = 0xd9a;
    pub const MC_DLB_STATUS_MISC1: u32 = 0xd9b;
    pub const MC_DLB_STATUS_MISC2: u32 = 0xd9c;
    pub const MC_DLB_STATUS_MISC3: u32 = 0xd9d;
    pub const MC_DLB_STATUS_MISC4: u32 = 0xd9e;
    pub const MC_DLB_STATUS_MISC5: u32 = 0xd9f;
    pub const MC_DLB_STATUS_MISC6: u32 = 0xda0;
    pub const MC_DLB_STATUS_MISC7: u32 = 0xda1;
    pub const MC_DLB_WRITE_MASK: u32 = 0xd98;
    pub const MC_HUB_MISC_ATOMIC_IDLE_STATUS: u32 = 0x84f;
    pub const MC_HUB_MISC_FRAMING: u32 = 0x834;
    pub const MC_HUB_MISC_HUB_CG: u32 = 0x82e;
    pub const MC_HUB_MISC_IDLE_STATUS: u32 = 0x847;
    pub const MC_HUB_MISC_OVERRIDE: u32 = 0x833;
    pub const MC_HUB_MISC_POWER: u32 = 0x82d;
    pub const MC_HUB_MISC_SIP_CG: u32 = 0x830;
    pub const MC_HUB_MISC_STATUS: u32 = 0x832;
    pub const MC_HUB_MISC_VM_CG: u32 = 0x82f;
    pub const MC_HUB_PERFCOUNTER0_CFG: u32 = 0x7b4;
    pub const MC_HUB_PERFCOUNTER1_CFG: u32 = 0x7b5;
    pub const MC_HUB_PERFCOUNTER2_CFG: u32 = 0x7b6;
    pub const MC_HUB_PERFCOUNTER3_CFG: u32 = 0x7b7;
    pub const MC_HUB_PERFCOUNTER_HI: u32 = 0x7a9;
    pub const MC_HUB_PERFCOUNTER_LO: u32 = 0x7a1;
    pub const MC_HUB_PERFCOUNTER_RSLT_CNTL: u32 = 0x7cf;
    pub const MC_HUB_RDREQ_ACPG: u32 = 0x881;
    pub const MC_HUB_RDREQ_ACPG_LIMIT: u32 = 0x849;
    pub const MC_HUB_RDREQ_ACPO: u32 = 0x882;
    pub const MC_HUB_RDREQ_BYPASS_GBL0: u32 = 0x84c;
    pub const MC_HUB_RDREQ_CNTL: u32 = 0x83b;
    pub const MC_HUB_RDREQ_CREDITS: u32 = 0x844;
    pub const MC_HUB_RDREQ_CREDITS2: u32 = 0x845;
    pub const MC_HUB_RDREQ_DMIF: u32 = 0x862;
    pub const MC_HUB_RDREQ_DMIF_LIMIT: u32 = 0x848;
    pub const MC_HUB_RDREQ_GBL0: u32 = 0x856;
    pub const MC_HUB_RDREQ_GBL1: u32 = 0x857;
    pub const MC_HUB_RDREQ_HDP: u32 = 0x85a;
    pub const MC_HUB_RDREQ_ISP_CCPU: u32 = 0xde2;
    pub const MC_HUB_RDREQ_ISP_MPM: u32 = 0xde1;
    pub const MC_HUB_RDREQ_ISP_SPM: u32 = 0xde0;
    pub const MC_HUB_RDREQ_MCDS: u32 = 0xde7;
    pub const MC_HUB_RDREQ_MCDT: u32 = 0xde8;
    pub const MC_HUB_RDREQ_MCDU: u32 = 0xde9;
    pub const MC_HUB_RDREQ_MCDV: u32 = 0xdea;
    pub const MC_HUB_RDREQ_MCDW: u32 = 0x851;
    pub const MC_HUB_RDREQ_MCDX: u32 = 0x852;
    pub const MC_HUB_RDREQ_MCDY: u32 = 0x853;
    pub const MC_HUB_RDREQ_MCDZ: u32 = 0x854;
    pub const MC_HUB_RDREQ_MCIF: u32 = 0x863;
    pub const MC_HUB_RDREQ_RLC: u32 = 0x85c;
    pub const MC_HUB_RDREQ_SAMMSP: u32 = 0x883;
    pub const MC_HUB_RDREQ_SDMA0: u32 = 0x859;
    pub const MC_HUB_RDREQ_SDMA1: u32 = 0x85b;
    pub const MC_HUB_RDREQ_SEM: u32 = 0x85d;
    pub const MC_HUB_RDREQ_SIP: u32 = 0x855;
    pub const MC_HUB_RDREQ_SMU: u32 = 0x858;
    pub const MC_HUB_RDREQ_STATUS: u32 = 0x839;
    pub const MC_HUB_RDREQ_TLS: u32 = 0x861;
    pub const MC_HUB_RDREQ_UMC: u32 = 0x85f;
    pub const MC_HUB_RDREQ_UVD: u32 = 0x860;
    pub const MC_HUB_RDREQ_VCE0: u32 = 0x85e;
    pub const MC_HUB_RDREQ_VCE1: u32 = 0xdfc;
    pub const MC_HUB_RDREQ_VCEU0: u32 = 0x865;
    pub const MC_HUB_RDREQ_VCEU1: u32 = 0xdfd;
    pub const MC_HUB_RDREQ_VMC: u32 = 0x864;
    pub const MC_HUB_RDREQ_VP8: u32 = 0x884;
    pub const MC_HUB_RDREQ_VP8U: u32 = 0x885;
    pub const MC_HUB_RDREQ_WTM_CNTL: u32 = 0x83d;
    pub const MC_HUB_RDREQ_XDMAM: u32 = 0x880;
    pub const MC_HUB_SHARED_DAGB_DLY: u32 = 0x846;
    pub const MC_HUB_WDP_ACPG: u32 = 0x886;
    pub const MC_HUB_WDP_ACPO: u32 = 0x887;
    pub const MC_HUB_WDP_BP: u32 = 0x837;
    pub const MC_HUB_WDP_BP2: u32 = 0xdfb;
    pub const MC_HUB_WDP_BYPASS_GBL0: u32 = 0x84a;
    pub const MC_HUB_WDP_BYPASS_GBL1: u32 = 0x84b;
    pub const MC_HUB_WDP_CNTL: u32 = 0x835;
    pub const MC_HUB_WDP_CREDITS: u32 = 0x83f;
    pub const MC_HUB_WDP_CREDITS2: u32 = 0x840;
    pub const MC_HUB_WDP_CREDITS3: u32 = 0x843;
    pub const MC_HUB_WDP_CREDITS_MCDS: u32 = 0xdf7;
    pub const MC_HUB_WDP_CREDITS_MCDT: u32 = 0xdf8;
    pub const MC_HUB_WDP_CREDITS_MCDU: u32 = 0xdf9;
    pub const MC_HUB_WDP_CREDITS_MCDV: u32 = 0xdfa;
    pub const MC_HUB_WDP_CREDITS_MCDW: u32 = 0xdf3;
    pub const MC_HUB_WDP_CREDITS_MCDX: u32 = 0xdf4;
    pub const MC_HUB_WDP_CREDITS_MCDY: u32 = 0xdf5;
    pub const MC_HUB_WDP_CREDITS_MCDZ: u32 = 0xdf6;
    pub const MC_HUB_WDP_ERR: u32 = 0x836;
    pub const MC_HUB_WDP_GBL0: u32 = 0x841;
    pub const MC_HUB_WDP_GBL1: u32 = 0x842;
    pub const MC_HUB_WDP_HDP: u32 = 0x877;
    pub const MC_HUB_WDP_IH: u32 = 0x870;
    pub const MC_HUB_WDP_ISP_CCPU: u32 = 0xde6;
    pub const MC_HUB_WDP_ISP_MPM: u32 = 0xde5;
    pub const MC_HUB_WDP_ISP_MPS: u32 = 0xde4;
    pub const MC_HUB_WDP_ISP_SPM: u32 = 0xde3;
    pub const MC_HUB_WDP_MCDS: u32 = 0xdeb;
    pub const MC_HUB_WDP_MCDT: u32 = 0xdec;
    pub const MC_HUB_WDP_MCDU: u32 = 0xded;
    pub const MC_HUB_WDP_MCDV: u32 = 0xdee;
    pub const MC_HUB_WDP_MCDW: u32 = 0x866;
    pub const MC_HUB_WDP_MCDX: u32 = 0x867;
    pub const MC_HUB_WDP_MCDY: u32 = 0x868;
    pub const MC_HUB_WDP_MCDZ: u32 = 0x869;
    pub const MC_HUB_WDP_MCIF: u32 = 0x86d;
    pub const MC_HUB_WDP_RLC: u32 = 0x871;
    pub const MC_HUB_WDP_SAMMSP: u32 = 0x888;
    pub const MC_HUB_WDP_SDMA0: u32 = 0x878;
    pub const MC_HUB_WDP_SDMA1: u32 = 0x86b;
    pub const MC_HUB_WDP_SEM: u32 = 0x872;
    pub const MC_HUB_WDP_SH0: u32 = 0x86c;
    pub const MC_HUB_WDP_SH1: u32 = 0x874;
    pub const MC_HUB_WDP_SH2: u32 = 0x84d;
    pub const MC_HUB_WDP_SH3: u32 = 0x84e;
    pub const MC_HUB_WDP_SIP: u32 = 0x86a;
    pub const MC_HUB_WDP_SMU: u32 = 0x873;
    pub const MC_HUB_WDP_STATUS: u32 = 0x838;
    pub const MC_HUB_WDP_UMC: u32 = 0x875;
    pub const MC_HUB_WDP_UVD: u32 = 0x876;
    pub const MC_HUB_WDP_VCE0: u32 = 0x86e;
    pub const MC_HUB_WDP_VCE1: u32 = 0xdfe;
    pub const MC_HUB_WDP_VCEU0: u32 = 0x87d;
    pub const MC_HUB_WDP_VCEU1: u32 = 0xdff;
    pub const MC_HUB_WDP_VIN0: u32 = 0x850;
    pub const MC_HUB_WDP_VP8: u32 = 0x889;
    pub const MC_HUB_WDP_VP8U: u32 = 0x88a;
    pub const MC_HUB_WDP_WTM_CNTL: u32 = 0x83e;
    pub const MC_HUB_WDP_XDMA: u32 = 0x87f;
    pub const MC_HUB_WDP_XDMAM: u32 = 0x87e;
    pub const MC_HUB_WDP_XDP: u32 = 0x86f;
    pub const MC_HUB_WRRET_CNTL: u32 = 0x83c;
    pub const MC_HUB_WRRET_MCDS: u32 = 0xdef;
    pub const MC_HUB_WRRET_MCDT: u32 = 0xdf0;
    pub const MC_HUB_WRRET_MCDU: u32 = 0xdf1;
    pub const MC_HUB_WRRET_MCDV: u32 = 0xdf2;
    pub const MC_HUB_WRRET_MCDW: u32 = 0x879;
    pub const MC_HUB_WRRET_MCDX: u32 = 0x87a;
    pub const MC_HUB_WRRET_MCDY: u32 = 0x87b;
    pub const MC_HUB_WRRET_MCDZ: u32 = 0x87c;
    pub const MC_HUB_WRRET_STATUS: u32 = 0x83a;
    pub const MC_IMP_CNTL: u32 = 0xa36;
    pub const MC_IMP_DEBUG: u32 = 0xa37;
    pub const MC_IMP_DQ_STATUS: u32 = 0xabc;
    pub const MC_IMP_STATUS: u32 = 0xa38;
    pub const MC_IO_APHY_STR_CNTL_D0: u32 = 0xa97;
    pub const MC_IO_APHY_STR_CNTL_D1: u32 = 0xa98;
    pub const MC_IO_CDRCNTL1_D0: u32 = 0xadd;
    pub const MC_IO_CDRCNTL1_D1: u32 = 0xade;
    pub const MC_IO_CDRCNTL2_D0: u32 = 0xae4;
    pub const MC_IO_CDRCNTL2_D1: u32 = 0xae5;
    pub const MC_IO_CDRCNTL_D0: u32 = 0xa55;
    pub const MC_IO_CDRCNTL_D1: u32 = 0xa56;
    pub const MC_IO_DPHY_STR_CNTL_D0: u32 = 0xa4e;
    pub const MC_IO_DPHY_STR_CNTL_D1: u32 = 0xa54;
    pub const MC_IO_PAD_CNTL: u32 = 0xa73;
    pub const MC_IO_PAD_CNTL_D0: u32 = 0xa74;
    pub const MC_IO_PAD_CNTL_D1: u32 = 0xa75;
    pub const MC_IO_RXCNTL1_DPHY0_D0: u32 = 0xadf;
    pub const MC_IO_RXCNTL1_DPHY0_D1: u32 = 0xae1;
    pub const MC_IO_RXCNTL1_DPHY1_D0: u32 = 0xae0;
    pub const MC_IO_RXCNTL1_DPHY1_D1: u32 = 0xae2;
    pub const MC_IO_RXCNTL_DPHY0_D0: u32 = 0xa4c;
    pub const MC_IO_RXCNTL_DPHY0_D1: u32 = 0xa52;
    pub const MC_IO_RXCNTL_DPHY1_D0: u32 = 0xa4d;
    pub const MC_IO_RXCNTL_DPHY1_D1: u32 = 0xa53;
    pub const MC_IO_TXCNTL_APHY_D0: u32 = 0xa4b;
    pub const MC_IO_TXCNTL_APHY_D1: u32 = 0xa51;
    pub const MC_IO_TXCNTL_DPHY0_D0: u32 = 0xa49;
    pub const MC_IO_TXCNTL_DPHY0_D1: u32 = 0xa4f;
    pub const MC_IO_TXCNTL_DPHY1_D0: u32 = 0xa4a;
    pub const MC_IO_TXCNTL_DPHY1_D1: u32 = 0xa50;
    pub const MC_MCBVM_PERFCOUNTER0_CFG: u32 = 0x7c0;
    pub const MC_MCBVM_PERFCOUNTER1_CFG: u32 = 0x7c1;
    pub const MC_MCBVM_PERFCOUNTER2_CFG: u32 = 0x7c2;
    pub const MC_MCBVM_PERFCOUNTER3_CFG: u32 = 0x7c3;
    pub const MC_MCBVM_PERFCOUNTER_HI: u32 = 0x7aa;
    pub const MC_MCBVM_PERFCOUNTER_LO: u32 = 0x7a3;
    pub const MC_MCBVM_PERFCOUNTER_RSLT_CNTL: u32 = 0x7d1;
    pub const MC_MCDVM_PERFCOUNTER0_CFG: u32 = 0x7c4;
    pub const MC_MCDVM_PERFCOUNTER1_CFG: u32 = 0x7c5;
    pub const MC_MCDVM_PERFCOUNTER2_CFG: u32 = 0x7c6;
    pub const MC_MCDVM_PERFCOUNTER3_CFG: u32 = 0x7c7;
    pub const MC_MCDVM_PERFCOUNTER_HI: u32 = 0x7ab;
    pub const MC_MCDVM_PERFCOUNTER_LO: u32 = 0x7a4;
    pub const MC_MCDVM_PERFCOUNTER_RSLT_CNTL: u32 = 0x7d2;
    pub const MC_MEM_POWER_LS: u32 = 0x82a;
    pub const MC_NPL_STATUS: u32 = 0xa76;
    pub const MC_PHY_TIMING_2: u32 = 0xace;
    pub const MC_PHY_TIMING_D0: u32 = 0xacc;
    pub const MC_PHY_TIMING_D1: u32 = 0xacd;
    pub const MC_PMG_AUTO_CFG: u32 = 0xa35;
    pub const MC_PMG_AUTO_CMD: u32 = 0xa34;
    pub const MC_PMG_CFG: u32 = 0xa84;
    pub const MC_PMG_CMD_EMRS: u32 = 0xa83;
    pub const MC_PMG_CMD_MRS: u32 = 0xaab;
    pub const MC_PMG_CMD_MRS1: u32 = 0xad1;
    pub const MC_PMG_CMD_MRS2: u32 = 0xad7;
    pub const MC_RD_CB: u32 = 0x981;
    pub const MC_RD_DB: u32 = 0x982;
    pub const MC_RD_GRP_EXT: u32 = 0x978;
    pub const MC_RD_GRP_GFX: u32 = 0x803;
    pub const MC_RD_GRP_LCL: u32 = 0x98a;
    pub const MC_RD_GRP_OTH: u32 = 0x807;
    pub const MC_RD_GRP_SYS: u32 = 0x805;
    pub const MC_RD_HUB: u32 = 0x985;
    pub const MC_RD_TC0: u32 = 0x983;
    pub const MC_RD_TC1: u32 = 0x984;
    pub const MC_RPB_ARB_CNTL: u32 = 0x951;
    pub const MC_RPB_BIF_CNTL: u32 = 0x952;
    pub const MC_RPB_CID_QUEUE_EX: u32 = 0x95a;
    pub const MC_RPB_CID_QUEUE_EX_DATA: u32 = 0x95b;
    pub const MC_RPB_CID_QUEUE_RD: u32 = 0x957;
    pub const MC_RPB_CID_QUEUE_WR: u32 = 0x956;
    pub const MC_RPB_CONF: u32 = 0x94d;
    pub const MC_RPB_DBG1: u32 = 0x94f;
    pub const MC_RPB_EFF_CNTL: u32 = 0x950;
    pub const MC_RPB_IF_CONF: u32 = 0x94e;
    pub const MC_RPB_PERFCOUNTER0_CFG: u32 = 0x7b8;
    pub const MC_RPB_PERFCOUNTER1_CFG: u32 = 0x7b9;
    pub const MC_RPB_PERFCOUNTER2_CFG: u32 = 0x7ba;
    pub const MC_RPB_PERFCOUNTER3_CFG: u32 = 0x7bb;
    pub const MC_RPB_PERFCOUNTER_HI: u32 = 0x7ac;
    pub const MC_RPB_PERFCOUNTER_LO: u32 = 0x7a2;
    pub const MC_RPB_PERFCOUNTER_RSLT_CNTL: u32 = 0x7d0;
    pub const MC_RPB_PERF_COUNTER_CNTL: u32 = 0x958;
    pub const MC_RPB_PERF_COUNTER_STATUS: u32 = 0x959;
    pub const MC_RPB_RD_SWITCH_CNTL: u32 = 0x955;
    pub const MC_RPB_TCI_CNTL: u32 = 0x95c;
    pub const MC_RPB_TCI_CNTL2: u32 = 0x95d;
    pub const MC_RPB_WR_COMBINE_CNTL: u32 = 0x954;
    pub const MC_RPB_WR_SWITCH_CNTL: u32 = 0x953;
    pub const MC_SEQ_BIT_REMAP_B0_D0: u32 = 0xaa3;
    pub const MC_SEQ_BIT_REMAP_B0_D1: u32 = 0xaa7;
    pub const MC_SEQ_BIT_REMAP_B1_D0: u32 = 0xaa4;
    pub const MC_SEQ_BIT_REMAP_B1_D1: u32 = 0xaa8;
    pub const MC_SEQ_BIT_REMAP_B2_D0: u32 = 0xaa5;
    pub const MC_SEQ_BIT_REMAP_B2_D1: u32 = 0xaa9;
    pub const MC_SEQ_BIT_REMAP_B3_D0: u32 = 0xaa6;
    pub const MC_SEQ_BIT_REMAP_B3_D1: u32 = 0xaaa;
    pub const MC_SEQ_BYTE_REMAP_D0: u32 = 0xa93;
    pub const MC_SEQ_BYTE_REMAP_D1: u32 = 0xa94;
    pub const MC_SEQ_CAS_TIMING: u32 = 0xa29;
    pub const MC_SEQ_CAS_TIMING_LP: u32 = 0xa9c;
    pub const MC_SEQ_CG: u32 = 0xa9a;
    pub const MC_SEQ_CMD: u32 = 0xa31;
    pub const MC_SEQ_CNTL: u32 = 0xa25;
    pub const MC_SEQ_CNTL_2: u32 = 0xad4;
    pub const MC_SEQ_CNTL_3: u32 = 0xd80;
    pub const MC_SEQ_DLL_STBY: u32 = 0xd8e;
    pub const MC_SEQ_DLL_STBY_LP: u32 = 0xd8f;
    pub const MC_SEQ_DRAM: u32 = 0xa26;
    pub const MC_SEQ_DRAM_2: u32 = 0xa27;
    pub const MC_SEQ_DRAM_ERROR_INSERTION: u32 = 0xacb;
    pub const MC_SEQ_FIFO_CTL: u32 = 0xa57;
    pub const MC_SEQ_G5PDX_CMD0: u32 = 0xd83;
    pub const MC_SEQ_G5PDX_CMD0_LP: u32 = 0xd84;
    pub const MC_SEQ_G5PDX_CMD1: u32 = 0xd85;
    pub const MC_SEQ_G5PDX_CMD1_LP: u32 = 0xd86;
    pub const MC_SEQ_G5PDX_CTRL: u32 = 0xd81;
    pub const MC_SEQ_G5PDX_CTRL_LP: u32 = 0xd82;
    pub const MC_SEQ_IO_DEBUG_DATA: u32 = 0xa92;
    pub const MC_SEQ_IO_DEBUG_INDEX: u32 = 0xa91;
    pub const MC_SEQ_IO_RDBI: u32 = 0xab4;
    pub const MC_SEQ_IO_REDC: u32 = 0xab5;
    pub const MC_SEQ_IO_RESERVE_D0: u32 = 0xab7;
    pub const MC_SEQ_IO_RESERVE_D1: u32 = 0xab8;
    pub const MC_SEQ_IO_RWORD0: u32 = 0xaac;
    pub const MC_SEQ_IO_RWORD1: u32 = 0xaad;
    pub const MC_SEQ_IO_RWORD2: u32 = 0xaae;
    pub const MC_SEQ_IO_RWORD3: u32 = 0xaaf;
    pub const MC_SEQ_IO_RWORD4: u32 = 0xab0;
    pub const MC_SEQ_IO_RWORD5: u32 = 0xab1;
    pub const MC_SEQ_IO_RWORD6: u32 = 0xab2;
    pub const MC_SEQ_IO_RWORD7: u32 = 0xab3;
    pub const MC_SEQ_MISC0: u32 = 0xa80;
    pub const MC_SEQ_MISC1: u32 = 0xa81;
    pub const MC_SEQ_MISC3: u32 = 0xa8b;
    pub const MC_SEQ_MISC4: u32 = 0xa8c;
    pub const MC_SEQ_MISC5: u32 = 0xa95;
    pub const MC_SEQ_MISC6: u32 = 0xa96;
    pub const MC_SEQ_MISC7: u32 = 0xa99;
    pub const MC_SEQ_MISC8: u32 = 0xa5f;
    pub const MC_SEQ_MISC9: u32 = 0xae7;
    pub const MC_SEQ_MISC_TIMING: u32 = 0xa2a;
    pub const MC_SEQ_MISC_TIMING2: u32 = 0xa2b;
    pub const MC_SEQ_MISC_TIMING2_LP: u32 = 0xa9e;
    pub const MC_SEQ_MISC_TIMING_LP: u32 = 0xa9d;
    pub const MC_SEQ_MPLL_OVERRIDE: u32 = 0xa22;
    pub const MC_SEQ_PERF_CNTL: u32 = 0xa77;
    pub const MC_SEQ_PERF_CNTL_1: u32 = 0xafd;
    pub const MC_SEQ_PERF_SEQ_CNT_A_I0: u32 = 0xa79;
    pub const MC_SEQ_PERF_SEQ_CNT_A_I1: u32 = 0xa7a;
    pub const MC_SEQ_PERF_SEQ_CNT_B_I0: u32 = 0xa7b;
    pub const MC_SEQ_PERF_SEQ_CNT_B_I1: u32 = 0xa7c;
    pub const MC_SEQ_PERF_SEQ_CNT_C_I0: u32 = 0xad9;
    pub const MC_SEQ_PERF_SEQ_CNT_C_I1: u32 = 0xada;
    pub const MC_SEQ_PERF_SEQ_CNT_D_I0: u32 = 0xadb;
    pub const MC_SEQ_PERF_SEQ_CNT_D_I1: u32 = 0xadc;
    pub const MC_SEQ_PERF_SEQ_CTL: u32 = 0xa78;
    pub const MC_SEQ_PHYREG_BCAST: u32 = 0xd89;
    pub const MC_SEQ_PMG_CMD_EMRS_LP: u32 = 0xaa1;
    pub const MC_SEQ_PMG_CMD_MRS1_LP: u32 = 0xad2;
    pub const MC_SEQ_PMG_CMD_MRS2_LP: u32 = 0xad8;
    pub const MC_SEQ_PMG_CMD_MRS_LP: u32 = 0xaa2;
    pub const MC_SEQ_PMG_DVS_CMD: u32 = 0xd8c;
    pub const MC_SEQ_PMG_DVS_CMD_LP: u32 = 0xd8d;
    pub const MC_SEQ_PMG_DVS_CTL: u32 = 0xd8a;
    pub const MC_SEQ_PMG_DVS_CTL_LP: u32 = 0xd8b;
    pub const MC_SEQ_PMG_PG_HWCNTL: u32 = 0xab9;
    pub const MC_SEQ_PMG_PG_SWCNTL_0: u32 = 0xaba;
    pub const MC_SEQ_PMG_PG_SWCNTL_1: u32 = 0xabb;
    pub const MC_SEQ_PMG_TIMING: u32 = 0xa2c;
    pub const MC_SEQ_PMG_TIMING_LP: u32 = 0xad3;
    pub const MC_SEQ_RAS_TIMING: u32 = 0xa28;
    pub const MC_SEQ_RAS_TIMING_LP: u32 = 0xa9b;
    pub const MC_SEQ_RD_CTL_D0: u32 = 0xa2d;
    pub const MC_SEQ_RD_CTL_D0_LP: u32 = 0xac7;
    pub const MC_SEQ_RD_CTL_D1: u32 = 0xa2e;
    pub const MC_SEQ_RD_CTL_D1_LP: u32 = 0xac8;
    pub const MC_SEQ_RESERVE_0_S: u32 = 0xa1e;
    pub const MC_SEQ_RESERVE_1_S: u32 = 0xa1f;
    pub const MC_SEQ_RESERVE_M: u32 = 0xa82;
    pub const MC_SEQ_RXFRAMING_BYTE0_D0: u32 = 0xa67;
    pub const MC_SEQ_RXFRAMING_BYTE0_D1: u32 = 0xa6d;
    pub const MC_SEQ_RXFRAMING_BYTE1_D0: u32 = 0xa68;
    pub const MC_SEQ_RXFRAMING_BYTE1_D1: u32 = 0xa6e;
    pub const MC_SEQ_RXFRAMING_BYTE2_D0: u32 = 0xa69;
    pub const MC_SEQ_RXFRAMING_BYTE2_D1: u32 = 0xa6f;
    pub const MC_SEQ_RXFRAMING_BYTE3_D0: u32 = 0xa6a;
    pub const MC_SEQ_RXFRAMING_BYTE3_D1: u32 = 0xa70;
    pub const MC_SEQ_RXFRAMING_DBI_D0: u32 = 0xa6b;
    pub const MC_SEQ_RXFRAMING_DBI_D1: u32 = 0xa71;
    pub const MC_SEQ_RXFRAMING_EDC_D0: u32 = 0xa6c;
    pub const MC_SEQ_RXFRAMING_EDC_D1: u32 = 0xa72;
    pub const MC_SEQ_SREG_READ: u32 = 0xd87;
    pub const MC_SEQ_SREG_STATUS: u32 = 0xd88;
    pub const MC_SEQ_STATUS_M: u32 = 0xa7d;
    pub const MC_SEQ_STATUS_S: u32 = 0xa20;
    pub const MC_SEQ_SUP_CNTL: u32 = 0xa32;
    pub const MC_SEQ_SUP_DEC_STAT: u32 = 0xa88;
    pub const MC_SEQ_SUP_GP0_STAT: u32 = 0xa8f;
    pub const MC_SEQ_SUP_GP1_STAT: u32 = 0xa90;
    pub const MC_SEQ_SUP_GP2_STAT: u32 = 0xa85;
    pub const MC_SEQ_SUP_GP3_STAT: u32 = 0xa86;
    pub const MC_SEQ_SUP_IR_STAT: u32 = 0xa87;
    pub const MC_SEQ_SUP_PGM: u32 = 0xa33;
    pub const MC_SEQ_SUP_PGM_STAT: u32 = 0xa89;
    pub const MC_SEQ_SUP_R_PGM: u32 = 0xa8a;
    pub const MC_SEQ_TCG_CNTL: u32 = 0xabd;
    pub const MC_SEQ_TIMER_RD: u32 = 0xaca;
    pub const MC_SEQ_TIMER_WR: u32 = 0xac9;
    pub const MC_SEQ_TRAIN_CAPTURE: u32 = 0xa3e;
    pub const MC_SEQ_TRAIN_EDC_THRESHOLD: u32 = 0xa3b;
    pub const MC_SEQ_TRAIN_EDC_THRESHOLD2: u32 = 0xafe;
    pub const MC_SEQ_TRAIN_EDC_THRESHOLD3: u32 = 0xaff;
    pub const MC_SEQ_TRAIN_TIMING: u32 = 0xa40;
    pub const MC_SEQ_TRAIN_WAKEUP_CLEAR: u32 = 0xa3f;
    pub const MC_SEQ_TRAIN_WAKEUP_CNTL: u32 = 0xa3a;
    pub const MC_SEQ_TRAIN_WAKEUP_EDGE: u32 = 0xa3c;
    pub const MC_SEQ_TRAIN_WAKEUP_MASK: u32 = 0xa3d;
    pub const MC_SEQ_TSM_BCNT: u32 = 0xac2;
    pub const MC_SEQ_TSM_CTRL: u32 = 0xabe;
    pub const MC_SEQ_TSM_DBI: u32 = 0xac6;
    pub const MC_SEQ_TSM_DEBUG_DATA: u32 = 0xad0;
    pub const MC_SEQ_TSM_DEBUG_INDEX: u32 = 0xacf;
    pub const MC_SEQ_TSM_EDC: u32 = 0xac5;
    pub const MC_SEQ_TSM_FLAG: u32 = 0xac3;
    pub const MC_SEQ_TSM_GCNT: u32 = 0xabf;
    pub const MC_SEQ_TSM_MISC: u32 = 0xae6;
    pub const MC_SEQ_TSM_NCNT: u32 = 0xac1;
    pub const MC_SEQ_TSM_OCNT: u32 = 0xac0;
    pub const MC_SEQ_TSM_UPDATE: u32 = 0xac4;
    pub const MC_SEQ_TSM_WCDR: u32 = 0xae3;
    pub const MC_SEQ_TXFRAMING_BYTE0_D0: u32 = 0xa58;
    pub const MC_SEQ_TXFRAMING_BYTE0_D1: u32 = 0xa60;
    pub const MC_SEQ_TXFRAMING_BYTE1_D0: u32 = 0xa59;
    pub const MC_SEQ_TXFRAMING_BYTE1_D1: u32 = 0xa61;
    pub const MC_SEQ_TXFRAMING_BYTE2_D0: u32 = 0xa5a;
    pub const MC_SEQ_TXFRAMING_BYTE2_D1: u32 = 0xa62;
    pub const MC_SEQ_TXFRAMING_BYTE3_D0: u32 = 0xa5b;
    pub const MC_SEQ_TXFRAMING_BYTE3_D1: u32 = 0xa63;
    pub const MC_SEQ_TXFRAMING_DBI_D0: u32 = 0xa5c;
    pub const MC_SEQ_TXFRAMING_DBI_D1: u32 = 0xa64;
    pub const MC_SEQ_TXFRAMING_EDC_D0: u32 = 0xa5d;
    pub const MC_SEQ_TXFRAMING_EDC_D1: u32 = 0xa65;
    pub const MC_SEQ_TXFRAMING_FCK_D0: u32 = 0xa5e;
    pub const MC_SEQ_TXFRAMING_FCK_D1: u32 = 0xa66;
    pub const MC_SEQ_VENDOR_ID_I0: u32 = 0xa7e;
    pub const MC_SEQ_VENDOR_ID_I1: u32 = 0xa7f;
    pub const MC_SEQ_WCDR_CTRL: u32 = 0xa39;
    pub const MC_SEQ_WR_CTL_2: u32 = 0xad5;
    pub const MC_SEQ_WR_CTL_2_LP: u32 = 0xad6;
    pub const MC_SEQ_WR_CTL_D0: u32 = 0xa2f;
    pub const MC_SEQ_WR_CTL_D0_LP: u32 = 0xa9f;
    pub const MC_SEQ_WR_CTL_D1: u32 = 0xa30;
    pub const MC_SEQ_WR_CTL_D1_LP: u32 = 0xaa0;
    pub const MC_SHARED_ACTIVE_FCN_ID: u32 = 0x81f;
    pub const MC_SHARED_BLACKOUT_CNTL: u32 = 0x82b;
    pub const MC_SHARED_CHMAP: u32 = 0x801;
    pub const MC_SHARED_CHREMAP: u32 = 0x802;
    pub const MC_SHARED_CHREMAP2: u32 = 0x81c;
    pub const MC_SHARED_VF_ENABLE: u32 = 0x81d;
    pub const MC_SHARED_VIRT_RESET_REQ: u32 = 0x81e;
    pub const MC_TRAIN_EDCCDR_R_D0: u32 = 0xa41;
    pub const MC_TRAIN_EDCCDR_R_D1: u32 = 0xa42;
    pub const MC_TRAIN_EDC_STATUS_D0: u32 = 0xa45;
    pub const MC_TRAIN_EDC_STATUS_D1: u32 = 0xa48;
    pub const MC_TRAIN_PRBSERR_0_D0: u32 = 0xa43;
    pub const MC_TRAIN_PRBSERR_0_D1: u32 = 0xa46;
    pub const MC_TRAIN_PRBSERR_1_D0: u32 = 0xa44;
    pub const MC_TRAIN_PRBSERR_1_D1: u32 = 0xa47;
    pub const MC_TRAIN_PRBSERR_2_D0: u32 = 0xafb;
    pub const MC_TRAIN_PRBSERR_2_D1: u32 = 0xafc;
    pub const MC_VM_AGP_BASE: u32 = 0x80c;
    pub const MC_VM_AGP_BOT: u32 = 0x80b;
    pub const MC_VM_AGP_TOP: u32 = 0x80a;
    pub const MC_VM_DC_WRITE_CNTL: u32 = 0x810;
    pub const MC_VM_DC_WRITE_HIT_REGION_0_HIGH_ADDR: u32 = 0x815;
    pub const MC_VM_DC_WRITE_HIT_REGION_0_LOW_ADDR: u32 = 0x811;
    pub const MC_VM_DC_WRITE_HIT_REGION_1_HIGH_ADDR: u32 = 0x816;
    pub const MC_VM_DC_WRITE_HIT_REGION_1_LOW_ADDR: u32 = 0x812;
    pub const MC_VM_DC_WRITE_HIT_REGION_2_HIGH_ADDR: u32 = 0x817;
    pub const MC_VM_DC_WRITE_HIT_REGION_2_LOW_ADDR: u32 = 0x813;
    pub const MC_VM_DC_WRITE_HIT_REGION_3_HIGH_ADDR: u32 = 0x818;
    pub const MC_VM_DC_WRITE_HIT_REGION_3_LOW_ADDR: u32 = 0x814;
    pub const MC_VM_FB_LOCATION: u32 = 0x809;
    pub const MC_VM_FB_OFFSET: u32 = 0x81a;
    pub const MC_VM_FB_SIZE_OFFSET_VF0: u32 = 0xf980;
    pub const MC_VM_FB_SIZE_OFFSET_VF1: u32 = 0xf981;
    pub const MC_VM_FB_SIZE_OFFSET_VF10: u32 = 0xf98a;
    pub const MC_VM_FB_SIZE_OFFSET_VF11: u32 = 0xf98b;
    pub const MC_VM_FB_SIZE_OFFSET_VF12: u32 = 0xf98c;
    pub const MC_VM_FB_SIZE_OFFSET_VF13: u32 = 0xf98d;
    pub const MC_VM_FB_SIZE_OFFSET_VF14: u32 = 0xf98e;
    pub const MC_VM_FB_SIZE_OFFSET_VF15: u32 = 0xf98f;
    pub const MC_VM_FB_SIZE_OFFSET_VF2: u32 = 0xf982;
    pub const MC_VM_FB_SIZE_OFFSET_VF3: u32 = 0xf983;
    pub const MC_VM_FB_SIZE_OFFSET_VF4: u32 = 0xf984;
    pub const MC_VM_FB_SIZE_OFFSET_VF5: u32 = 0xf985;
    pub const MC_VM_FB_SIZE_OFFSET_VF6: u32 = 0xf986;
    pub const MC_VM_FB_SIZE_OFFSET_VF7: u32 = 0xf987;
    pub const MC_VM_FB_SIZE_OFFSET_VF8: u32 = 0xf988;
    pub const MC_VM_FB_SIZE_OFFSET_VF9: u32 = 0xf989;
    pub const MC_VM_L2_PERFCOUNTER0_CFG: u32 = 0x7cc;
    pub const MC_VM_L2_PERFCOUNTER1_CFG: u32 = 0x7cd;
    pub const MC_VM_L2_PERFCOUNTER_HI: u32 = 0x7ad;
    pub const MC_VM_L2_PERFCOUNTER_LO: u32 = 0x7a5;
    pub const MC_VM_L2_PERFCOUNTER_RSLT_CNTL: u32 = 0x7d3;
    pub const MC_VM_MARC_BASE_HI_0: u32 = 0xf999;
    pub const MC_VM_MARC_BASE_HI_1: u32 = 0xf99f;
    pub const MC_VM_MARC_BASE_HI_2: u32 = 0xf9a5;
    pub const MC_VM_MARC_BASE_HI_3: u32 = 0xf9ab;
    pub const MC_VM_MARC_BASE_LO_0: u32 = 0xf998;
    pub const MC_VM_MARC_BASE_LO_1: u32 = 0xf99e;
    pub const MC_VM_MARC_BASE_LO_2: u32 = 0xf9a4;
    pub const MC_VM_MARC_BASE_LO_3: u32 = 0xf9aa;
    pub const MC_VM_MARC_CNTL: u32 = 0xf9b0;
    pub const MC_VM_MARC_LEN_HI_0: u32 = 0xf99d;
    pub const MC_VM_MARC_LEN_HI_1: u32 = 0xf9a3;
    pub const MC_VM_MARC_LEN_HI_2: u32 = 0xf9a9;
    pub const MC_VM_MARC_LEN_HI_3: u32 = 0xf9af;
    pub const MC_VM_MARC_LEN_LO_0: u32 = 0xf99c;
    pub const MC_VM_MARC_LEN_LO_1: u32 = 0xf9a2;
    pub const MC_VM_MARC_LEN_LO_2: u32 = 0xf9a8;
    pub const MC_VM_MARC_LEN_LO_3: u32 = 0xf9ae;
    pub const MC_VM_MARC_RELOC_HI_0: u32 = 0xf99b;
    pub const MC_VM_MARC_RELOC_HI_1: u32 = 0xf9a1;
    pub const MC_VM_MARC_RELOC_HI_2: u32 = 0xf9a7;
    pub const MC_VM_MARC_RELOC_HI_3: u32 = 0xf9ad;
    pub const MC_VM_MARC_RELOC_LO_0: u32 = 0xf99a;
    pub const MC_VM_MARC_RELOC_LO_1: u32 = 0xf9a0;
    pub const MC_VM_MARC_RELOC_LO_2: u32 = 0xf9a6;
    pub const MC_VM_MARC_RELOC_LO_3: u32 = 0xf9ac;
    pub const MC_VM_MB_L1_TLB0_DEBUG: u32 = 0x891;
    pub const MC_VM_MB_L1_TLB0_STATUS: u32 = 0x895;
    pub const MC_VM_MB_L1_TLB1_DEBUG: u32 = 0x892;
    pub const MC_VM_MB_L1_TLB1_STATUS: u32 = 0x896;
    pub const MC_VM_MB_L1_TLB2_DEBUG: u32 = 0x893;
    pub const MC_VM_MB_L1_TLB2_STATUS: u32 = 0x897;
    pub const MC_VM_MB_L1_TLB3_DEBUG: u32 = 0x8a5;
    pub const MC_VM_MB_L1_TLB3_STATUS: u32 = 0x8a6;
    pub const MC_VM_MB_L1_TLS0_CNTL0: u32 = 0xf9b1;
    pub const MC_VM_MB_L1_TLS0_CNTL1: u32 = 0xf9b4;
    pub const MC_VM_MB_L1_TLS0_CNTL2: u32 = 0xf9b7;
    pub const MC_VM_MB_L1_TLS0_CNTL3: u32 = 0xf9ba;
    pub const MC_VM_MB_L1_TLS0_CNTL4: u32 = 0xf9bd;
    pub const MC_VM_MB_L1_TLS0_CNTL5: u32 = 0xf9c0;
    pub const MC_VM_MB_L1_TLS0_CNTL6: u32 = 0xf9c3;
    pub const MC_VM_MB_L1_TLS0_CNTL7: u32 = 0xf9c6;
    pub const MC_VM_MB_L1_TLS0_CNTL8: u32 = 0xf9c9;
    pub const MC_VM_MB_L1_TLS0_END_ADDR0: u32 = 0xf9b3;
    pub const MC_VM_MB_L1_TLS0_END_ADDR1: u32 = 0xf9b6;
    pub const MC_VM_MB_L1_TLS0_END_ADDR2: u32 = 0xf9b9;
    pub const MC_VM_MB_L1_TLS0_END_ADDR3: u32 = 0xf9bc;
    pub const MC_VM_MB_L1_TLS0_END_ADDR4: u32 = 0xf9bf;
    pub const MC_VM_MB_L1_TLS0_END_ADDR5: u32 = 0xf9c2;
    pub const MC_VM_MB_L1_TLS0_END_ADDR6: u32 = 0xf9c5;
    pub const MC_VM_MB_L1_TLS0_END_ADDR7: u32 = 0xf9c8;
    pub const MC_VM_MB_L1_TLS0_END_ADDR8: u32 = 0xf9cb;
    pub const MC_VM_MB_L1_TLS0_PROTECTION_FAULT_ADDR: u32 = 0xf9cd;
    pub const MC_VM_MB_L1_TLS0_PROTECTION_FAULT_STATUS: u32 = 0xf9cc;
    pub const MC_VM_MB_L1_TLS0_START_ADDR0: u32 = 0xf9b2;
    pub const MC_VM_MB_L1_TLS0_START_ADDR1: u32 = 0xf9b5;
    pub const MC_VM_MB_L1_TLS0_START_ADDR2: u32 = 0xf9b8;
    pub const MC_VM_MB_L1_TLS0_START_ADDR3: u32 = 0xf9bb;
    pub const MC_VM_MB_L1_TLS0_START_ADDR4: u32 = 0xf9be;
    pub const MC_VM_MB_L1_TLS0_START_ADDR5: u32 = 0xf9c1;
    pub const MC_VM_MB_L1_TLS0_START_ADDR6: u32 = 0xf9c4;
    pub const MC_VM_MB_L1_TLS0_START_ADDR7: u32 = 0xf9c7;
    pub const MC_VM_MB_L1_TLS0_START_ADDR8: u32 = 0xf9ca;
    pub const MC_VM_MB_L2ARBITER_L2_CREDITS: u32 = 0x8a1;
    pub const MC_VM_MD_L1_TLB0_DEBUG: u32 = 0x998;
    pub const MC_VM_MD_L1_TLB0_STATUS: u32 = 0x99b;
    pub const MC_VM_MD_L1_TLB1_DEBUG: u32 = 0x999;
    pub const MC_VM_MD_L1_TLB1_STATUS: u32 = 0x99c;
    pub const MC_VM_MD_L1_TLB2_DEBUG: u32 = 0x99a;
    pub const MC_VM_MD_L1_TLB2_STATUS: u32 = 0x99d;
    pub const MC_VM_MD_L1_TLB3_DEBUG: u32 = 0x9a7;
    pub const MC_VM_MD_L1_TLB3_STATUS: u32 = 0x9a8;
    pub const MC_VM_MD_L2ARBITER_L2_CREDITS: u32 = 0x9a4;
    pub const MC_VM_MX_L1_TLB_CNTL: u32 = 0x819;
    pub const MC_VM_NB_LOWER_TOP_OF_DRAM2: u32 = 0xf995;
    pub const MC_VM_NB_MMIOBASE: u32 = 0xf990;
    pub const MC_VM_NB_MMIOLIMIT: u32 = 0xf991;
    pub const MC_VM_NB_PCI_ARB: u32 = 0xf993;
    pub const MC_VM_NB_PCI_CTRL: u32 = 0xf992;
    pub const MC_VM_NB_TOP_OF_DRAM3: u32 = 0xf997;
    pub const MC_VM_NB_TOP_OF_DRAM_SLOT1: u32 = 0xf994;
    pub const MC_VM_NB_UPPER_TOP_OF_DRAM2: u32 = 0xf996;
    pub const MC_VM_STEERING: u32 = 0x81b;
    pub const MC_VM_SYSTEM_APERTURE_DEFAULT_ADDR: u32 = 0x80f;
    pub const MC_VM_SYSTEM_APERTURE_HIGH_ADDR: u32 = 0x80e;
    pub const MC_VM_SYSTEM_APERTURE_LOW_ADDR: u32 = 0x80d;
    pub const MC_WR_CB: u32 = 0x986;
    pub const MC_WR_DB: u32 = 0x987;
    pub const MC_WR_GRP_EXT: u32 = 0x979;
    pub const MC_WR_GRP_GFX: u32 = 0x804;
    pub const MC_WR_GRP_LCL: u32 = 0x98b;
    pub const MC_WR_GRP_OTH: u32 = 0x808;
    pub const MC_WR_GRP_SYS: u32 = 0x806;
    pub const MC_WR_HUB: u32 = 0x988;
    pub const MC_WR_TC0: u32 = 0x97b;
    pub const MC_WR_TC1: u32 = 0x97c;
    pub const MC_XBAR_ADDR_DEC: u32 = 0xc80;
    pub const MC_XBAR_ARB: u32 = 0xc8d;
    pub const MC_XBAR_ARB_MAX_BURST: u32 = 0xc8e;
    pub const MC_XBAR_CHTRIREMAP: u32 = 0xc8b;
    pub const MC_XBAR_FIFO_MON_CNTL0: u32 = 0xc8f;
    pub const MC_XBAR_FIFO_MON_CNTL1: u32 = 0xc90;
    pub const MC_XBAR_FIFO_MON_CNTL2: u32 = 0xc91;
    pub const MC_XBAR_FIFO_MON_MAX_THSH: u32 = 0xc96;
    pub const MC_XBAR_FIFO_MON_RSLT0: u32 = 0xc92;
    pub const MC_XBAR_FIFO_MON_RSLT1: u32 = 0xc93;
    pub const MC_XBAR_FIFO_MON_RSLT2: u32 = 0xc94;
    pub const MC_XBAR_FIFO_MON_RSLT3: u32 = 0xc95;
    pub const MC_XBAR_RDREQ_CREDIT: u32 = 0xc83;
    pub const MC_XBAR_RDREQ_PRI_CREDIT: u32 = 0xc84;
    pub const MC_XBAR_RDRET_CREDIT1: u32 = 0xc87;
    pub const MC_XBAR_RDRET_CREDIT2: u32 = 0xc88;
    pub const MC_XBAR_RDRET_PRI_CREDIT1: u32 = 0xc89;
    pub const MC_XBAR_RDRET_PRI_CREDIT2: u32 = 0xc8a;
    pub const MC_XBAR_REMOTE: u32 = 0xc81;
    pub const MC_XBAR_SPARE0: u32 = 0xc97;
    pub const MC_XBAR_SPARE1: u32 = 0xc98;
    pub const MC_XBAR_TWOCHAN: u32 = 0xc8c;
    pub const MC_XBAR_WRREQ_CREDIT: u32 = 0xc82;
    pub const MC_XBAR_WRRET_CREDIT1: u32 = 0xc85;
    pub const MC_XBAR_WRRET_CREDIT2: u32 = 0xc86;
    pub const MC_XPB_CLG_CFG0: u32 = 0x8e9;
    pub const MC_XPB_CLG_CFG1: u32 = 0x8ea;
    pub const MC_XPB_CLG_CFG10: u32 = 0x8f3;
    pub const MC_XPB_CLG_CFG11: u32 = 0x8f4;
    pub const MC_XPB_CLG_CFG12: u32 = 0x8f5;
    pub const MC_XPB_CLG_CFG13: u32 = 0x8f6;
    pub const MC_XPB_CLG_CFG14: u32 = 0x8f7;
    pub const MC_XPB_CLG_CFG15: u32 = 0x8f8;
    pub const MC_XPB_CLG_CFG16: u32 = 0x8f9;
    pub const MC_XPB_CLG_CFG17: u32 = 0x8fa;
    pub const MC_XPB_CLG_CFG18: u32 = 0x8fb;
    pub const MC_XPB_CLG_CFG19: u32 = 0x8fc;
    pub const MC_XPB_CLG_CFG2: u32 = 0x8eb;
    pub const MC_XPB_CLG_CFG20: u32 = 0x928;
    pub const MC_XPB_CLG_CFG21: u32 = 0x929;
    pub const MC_XPB_CLG_CFG22: u32 = 0x92a;
    pub const MC_XPB_CLG_CFG23: u32 = 0x92b;
    pub const MC_XPB_CLG_CFG24: u32 = 0x92c;
    pub const MC_XPB_CLG_CFG25: u32 = 0x92d;
    pub const MC_XPB_CLG_CFG26: u32 = 0x92e;
    pub const MC_XPB_CLG_CFG27: u32 = 0x92f;
    pub const MC_XPB_CLG_CFG28: u32 = 0x930;
    pub const MC_XPB_CLG_CFG29: u32 = 0x931;
    pub const MC_XPB_CLG_CFG3: u32 = 0x8ec;
    pub const MC_XPB_CLG_CFG30: u32 = 0x932;
    pub const MC_XPB_CLG_CFG31: u32 = 0x933;
    pub const MC_XPB_CLG_CFG32: u32 = 0x936;
    pub const MC_XPB_CLG_CFG33: u32 = 0x937;
    pub const MC_XPB_CLG_CFG34: u32 = 0x938;
    pub const MC_XPB_CLG_CFG35: u32 = 0x939;
    pub const MC_XPB_CLG_CFG36: u32 = 0x93a;
    pub const MC_XPB_CLG_CFG4: u32 = 0x8ed;
    pub const MC_XPB_CLG_CFG5: u32 = 0x8ee;
    pub const MC_XPB_CLG_CFG6: u32 = 0x8ef;
    pub const MC_XPB_CLG_CFG7: u32 = 0x8f0;
    pub const MC_XPB_CLG_CFG8: u32 = 0x8f1;
    pub const MC_XPB_CLG_CFG9: u32 = 0x8f2;
    pub const MC_XPB_CLG_EXTRA: u32 = 0x8fd;
    pub const MC_XPB_CLG_EXTRA_RD: u32 = 0x935;
    pub const MC_XPB_CLK_GAT: u32 = 0x91e;
    pub const MC_XPB_INTF_CFG: u32 = 0x91f;
    pub const MC_XPB_INTF_CFG2: u32 = 0x934;
    pub const MC_XPB_INTF_STS: u32 = 0x920;
    pub const MC_XPB_LB_ADDR: u32 = 0x8fe;
    pub const MC_XPB_MAP_INVERT_FLUSH_NUM_LSB: u32 = 0x923;
    pub const MC_XPB_MISC_CFG: u32 = 0x927;
    pub const MC_XPB_P2P_BAR0: u32 = 0x904;
    pub const MC_XPB_P2P_BAR1: u32 = 0x905;
    pub const MC_XPB_P2P_BAR2: u32 = 0x906;
    pub const MC_XPB_P2P_BAR3: u32 = 0x907;
    pub const MC_XPB_P2P_BAR4: u32 = 0x908;
    pub const MC_XPB_P2P_BAR5: u32 = 0x909;
    pub const MC_XPB_P2P_BAR6: u32 = 0x90a;
    pub const MC_XPB_P2P_BAR7: u32 = 0x90b;
    pub const MC_XPB_P2P_BAR_CFG: u32 = 0x903;
    pub const MC_XPB_P2P_BAR_DEBUG: u32 = 0x90d;
    pub const MC_XPB_P2P_BAR_DELTA_ABOVE: u32 = 0x90e;
    pub const MC_XPB_P2P_BAR_DELTA_BELOW: u32 = 0x90f;
    pub const MC_XPB_P2P_BAR_SETUP: u32 = 0x90c;
    pub const MC_XPB_PEER_SYS_BAR0: u32 = 0x910;
    pub const MC_XPB_PEER_SYS_BAR1: u32 = 0x911;
    pub const MC_XPB_PEER_SYS_BAR2: u32 = 0x912;
    pub const MC_XPB_PEER_SYS_BAR3: u32 = 0x913;
    pub const MC_XPB_PEER_SYS_BAR4: u32 = 0x914;
    pub const MC_XPB_PEER_SYS_BAR5: u32 = 0x915;
    pub const MC_XPB_PEER_SYS_BAR6: u32 = 0x916;
    pub const MC_XPB_PEER_SYS_BAR7: u32 = 0x917;
    pub const MC_XPB_PEER_SYS_BAR8: u32 = 0x918;
    pub const MC_XPB_PEER_SYS_BAR9: u32 = 0x919;
    pub const MC_XPB_PERF_KNOBS: u32 = 0x924;
    pub const MC_XPB_PIPE_STS: u32 = 0x921;
    pub const MC_XPB_RTR_DEST_MAP0: u32 = 0x8db;
    pub const MC_XPB_RTR_DEST_MAP1: u32 = 0x8dc;
    pub const MC_XPB_RTR_DEST_MAP2: u32 = 0x8dd;
    pub const MC_XPB_RTR_DEST_MAP3: u32 = 0x8de;
    pub const MC_XPB_RTR_DEST_MAP4: u32 = 0x8df;
    pub const MC_XPB_RTR_DEST_MAP5: u32 = 0x8e0;
    pub const MC_XPB_RTR_DEST_MAP6: u32 = 0x8e1;
    pub const MC_XPB_RTR_DEST_MAP7: u32 = 0x8e2;
    pub const MC_XPB_RTR_DEST_MAP8: u32 = 0x8e3;
    pub const MC_XPB_RTR_DEST_MAP9: u32 = 0x8e4;
    pub const MC_XPB_RTR_SRC_APRTR0: u32 = 0x8cd;
    pub const MC_XPB_RTR_SRC_APRTR1: u32 = 0x8ce;
    pub const MC_XPB_RTR_SRC_APRTR2: u32 = 0x8cf;
    pub const MC_XPB_RTR_SRC_APRTR3: u32 = 0x8d0;
    pub const MC_XPB_RTR_SRC_APRTR4: u32 = 0x8d1;
    pub const MC_XPB_RTR_SRC_APRTR5: u32 = 0x8d2;
    pub const MC_XPB_RTR_SRC_APRTR6: u32 = 0x8d3;
    pub const MC_XPB_RTR_SRC_APRTR7: u32 = 0x8d4;
    pub const MC_XPB_RTR_SRC_APRTR8: u32 = 0x8d5;
    pub const MC_XPB_RTR_SRC_APRTR9: u32 = 0x8d6;
    pub const MC_XPB_STICKY: u32 = 0x925;
    pub const MC_XPB_STICKY_W1C: u32 = 0x926;
    pub const MC_XPB_SUB_CTRL: u32 = 0x922;
    pub const MC_XPB_UNC_THRESH_HST: u32 = 0x8ff;
    pub const MC_XPB_UNC_THRESH_SID: u32 = 0x900;
    pub const MC_XPB_WCB_CFG: u32 = 0x902;
    pub const MC_XPB_WCB_STS: u32 = 0x901;
    pub const MC_XPB_XDMA_PEER_SYS_BAR0: u32 = 0x91a;
    pub const MC_XPB_XDMA_PEER_SYS_BAR1: u32 = 0x91b;
    pub const MC_XPB_XDMA_PEER_SYS_BAR2: u32 = 0x91c;
    pub const MC_XPB_XDMA_PEER_SYS_BAR3: u32 = 0x91d;
    pub const MC_XPB_XDMA_RTR_DEST_MAP0: u32 = 0x8e5;
    pub const MC_XPB_XDMA_RTR_DEST_MAP1: u32 = 0x8e6;
    pub const MC_XPB_XDMA_RTR_DEST_MAP2: u32 = 0x8e7;
    pub const MC_XPB_XDMA_RTR_DEST_MAP3: u32 = 0x8e8;
    pub const MC_XPB_XDMA_RTR_SRC_APRTR0: u32 = 0x8d7;
    pub const MC_XPB_XDMA_RTR_SRC_APRTR1: u32 = 0x8d8;
    pub const MC_XPB_XDMA_RTR_SRC_APRTR2: u32 = 0x8d9;
    pub const MC_XPB_XDMA_RTR_SRC_APRTR3: u32 = 0x8da;
    pub const MPLL_AD_FUNC_CNTL: u32 = 0xaf0;
    pub const MPLL_AD_STATUS: u32 = 0xaf6;
    pub const MPLL_CNTL_MODE: u32 = 0xaec;
    pub const MPLL_CONTROL: u32 = 0xaf5;
    pub const MPLL_DQ_0_0_STATUS: u32 = 0xaf7;
    pub const MPLL_DQ_0_1_STATUS: u32 = 0xaf8;
    pub const MPLL_DQ_1_0_STATUS: u32 = 0xaf9;
    pub const MPLL_DQ_1_1_STATUS: u32 = 0xafa;
    pub const MPLL_DQ_FUNC_CNTL: u32 = 0xaf1;
    pub const MPLL_FUNC_CNTL: u32 = 0xaed;
    pub const MPLL_FUNC_CNTL_1: u32 = 0xaee;
    pub const MPLL_FUNC_CNTL_2: u32 = 0xaef;
    pub const MPLL_SEQ_UCODE_1: u32 = 0xaea;
    pub const MPLL_SEQ_UCODE_2: u32 = 0xaeb;
    pub const MPLL_SS1: u32 = 0xaf3;
    pub const MPLL_SS2: u32 = 0xaf4;
    pub const MPLL_TIME: u32 = 0xaf2;
    pub const VM_CONTEXT0_CNTL: u32 = 0x504;
    pub const VM_CONTEXT0_CNTL2: u32 = 0x50c;
    pub const VM_CONTEXT0_PAGE_TABLE_BASE_ADDR: u32 = 0x54f;
    pub const VM_CONTEXT0_PAGE_TABLE_END_ADDR: u32 = 0x55f;
    pub const VM_CONTEXT0_PAGE_TABLE_START_ADDR: u32 = 0x557;
    pub const VM_CONTEXT0_PROTECTION_FAULT_ADDR: u32 = 0x53e;
    pub const VM_CONTEXT0_PROTECTION_FAULT_DEFAULT_ADDR: u32 = 0x546;
    pub const VM_CONTEXT0_PROTECTION_FAULT_MCCLIENT: u32 = 0x538;
    pub const VM_CONTEXT0_PROTECTION_FAULT_STATUS: u32 = 0x536;
    pub const VM_CONTEXT10_PAGE_TABLE_BASE_ADDR: u32 = 0x510;
    pub const VM_CONTEXT11_PAGE_TABLE_BASE_ADDR: u32 = 0x511;
    pub const VM_CONTEXT12_PAGE_TABLE_BASE_ADDR: u32 = 0x512;
    pub const VM_CONTEXT13_PAGE_TABLE_BASE_ADDR: u32 = 0x513;
    pub const VM_CONTEXT14_PAGE_TABLE_BASE_ADDR: u32 = 0x514;
    pub const VM_CONTEXT15_PAGE_TABLE_BASE_ADDR: u32 = 0x515;
    pub const VM_CONTEXT1_CNTL: u32 = 0x505;
    pub const VM_CONTEXT1_CNTL2: u32 = 0x50d;
    pub const VM_CONTEXT1_PAGE_TABLE_BASE_ADDR: u32 = 0x550;
    pub const VM_CONTEXT1_PAGE_TABLE_END_ADDR: u32 = 0x560;
    pub const VM_CONTEXT1_PAGE_TABLE_START_ADDR: u32 = 0x558;
    pub const VM_CONTEXT1_PROTECTION_FAULT_ADDR: u32 = 0x53f;
    pub const VM_CONTEXT1_PROTECTION_FAULT_DEFAULT_ADDR: u32 = 0x547;
    pub const VM_CONTEXT1_PROTECTION_FAULT_MCCLIENT: u32 = 0x539;
    pub const VM_CONTEXT1_PROTECTION_FAULT_STATUS: u32 = 0x537;
    pub const VM_CONTEXT2_PAGE_TABLE_BASE_ADDR: u32 = 0x551;
    pub const VM_CONTEXT3_PAGE_TABLE_BASE_ADDR: u32 = 0x552;
    pub const VM_CONTEXT4_PAGE_TABLE_BASE_ADDR: u32 = 0x553;
    pub const VM_CONTEXT5_PAGE_TABLE_BASE_ADDR: u32 = 0x554;
    pub const VM_CONTEXT6_PAGE_TABLE_BASE_ADDR: u32 = 0x555;
    pub const VM_CONTEXT7_PAGE_TABLE_BASE_ADDR: u32 = 0x556;
    pub const VM_CONTEXT8_PAGE_TABLE_BASE_ADDR: u32 = 0x50e;
    pub const VM_CONTEXT9_PAGE_TABLE_BASE_ADDR: u32 = 0x50f;
    pub const VM_CONTEXTS_DISABLE: u32 = 0x535;
    pub const VM_DEBUG: u32 = 0x56f;
    pub const VM_DUMMY_PAGE_FAULT_ADDR: u32 = 0x507;
    pub const VM_DUMMY_PAGE_FAULT_CNTL: u32 = 0x506;
    pub const VM_FAULT_CLIENT_ID: u32 = 0x54e;
    pub const VM_INVALIDATE_REQUEST: u32 = 0x51e;
    pub const VM_INVALIDATE_RESPONSE: u32 = 0x51f;
    pub const VM_L2_BANK_SELECT_MASKA: u32 = 0x572;
    pub const VM_L2_BANK_SELECT_MASKB: u32 = 0x573;
    pub const VM_L2_BANK_SELECT_RESERVED_CID: u32 = 0x579;
    pub const VM_L2_BANK_SELECT_RESERVED_CID2: u32 = 0x57a;
    pub const VM_L2_CG: u32 = 0x570;
    pub const VM_L2_CNTL: u32 = 0x500;
    pub const VM_L2_CNTL2: u32 = 0x501;
    pub const VM_L2_CNTL3: u32 = 0x502;
    pub const VM_L2_CNTL4: u32 = 0x578;
    pub const VM_L2_CONTEXT1_IDENTITY_APERTURE_HIGH_ADDR: u32 = 0x576;
    pub const VM_L2_CONTEXT1_IDENTITY_APERTURE_LOW_ADDR: u32 = 0x575;
    pub const VM_L2_CONTEXT_IDENTITY_PHYSICAL_OFFSET: u32 = 0x577;
    pub const VM_L2_STATUS: u32 = 0x503;
    pub const VM_PRT_APERTURE0_HIGH_ADDR: u32 = 0x530;
    pub const VM_PRT_APERTURE0_LOW_ADDR: u32 = 0x52c;
    pub const VM_PRT_APERTURE1_HIGH_ADDR: u32 = 0x531;
    pub const VM_PRT_APERTURE1_LOW_ADDR: u32 = 0x52d;
    pub const VM_PRT_APERTURE2_HIGH_ADDR: u32 = 0x532;
    pub const VM_PRT_APERTURE2_LOW_ADDR: u32 = 0x52e;
    pub const VM_PRT_APERTURE3_HIGH_ADDR: u32 = 0x533;
    pub const VM_PRT_APERTURE3_LOW_ADDR: u32 = 0x52f;
    pub const VM_PRT_CNTL: u32 = 0x534;
}

/// Índices de registros indirectos (`ix*` en Linux).
pub mod ix {
    pub const MC_IO_DEBUG_ACMD_CLKSEL_D0: u32 = 0xce;
    pub const MC_IO_DEBUG_ACMD_CLKSEL_D1: u32 = 0xde;
    pub const MC_IO_DEBUG_ACMD_MISC_D0: u32 = 0xae;
    pub const MC_IO_DEBUG_ACMD_MISC_D1: u32 = 0xbe;
    pub const MC_IO_DEBUG_ACMD_OFSCAL_D0: u32 = 0xee;
    pub const MC_IO_DEBUG_ACMD_OFSCAL_D1: u32 = 0xfe;
    pub const MC_IO_DEBUG_ACMD_RXPHASE_D0: u32 = 0x10e;
    pub const MC_IO_DEBUG_ACMD_RXPHASE_D1: u32 = 0x11e;
    pub const MC_IO_DEBUG_ACMD_TXBST_PD_D0: u32 = 0x18e;
    pub const MC_IO_DEBUG_ACMD_TXBST_PD_D1: u32 = 0x19e;
    pub const MC_IO_DEBUG_ACMD_TXBST_PU_D0: u32 = 0x1ae;
    pub const MC_IO_DEBUG_ACMD_TXBST_PU_D1: u32 = 0x1be;
    pub const MC_IO_DEBUG_ACMD_TXPHASE_D0: u32 = 0x12e;
    pub const MC_IO_DEBUG_ACMD_TXPHASE_D1: u32 = 0x13e;
    pub const MC_IO_DEBUG_ACMD_TXSLF_D0: u32 = 0x16e;
    pub const MC_IO_DEBUG_ACMD_TXSLF_D1: u32 = 0x17e;
    pub const MC_IO_DEBUG_ADDRH_CLKSEL_D0: u32 = 0xcd;
    pub const MC_IO_DEBUG_ADDRH_CLKSEL_D1: u32 = 0xdd;
    pub const MC_IO_DEBUG_ADDRH_MISC_D0: u32 = 0xad;
    pub const MC_IO_DEBUG_ADDRH_MISC_D1: u32 = 0xbd;
    pub const MC_IO_DEBUG_ADDRH_RXPHASE_D0: u32 = 0x10d;
    pub const MC_IO_DEBUG_ADDRH_RXPHASE_D1: u32 = 0x11d;
    pub const MC_IO_DEBUG_ADDRH_TXBST_PD_D0: u32 = 0x18d;
    pub const MC_IO_DEBUG_ADDRH_TXBST_PD_D1: u32 = 0x19d;
    pub const MC_IO_DEBUG_ADDRH_TXBST_PU_D0: u32 = 0x1ad;
    pub const MC_IO_DEBUG_ADDRH_TXBST_PU_D1: u32 = 0x1bd;
    pub const MC_IO_DEBUG_ADDRH_TXPHASE_D0: u32 = 0x12d;
    pub const MC_IO_DEBUG_ADDRH_TXPHASE_D1: u32 = 0x13d;
    pub const MC_IO_DEBUG_ADDRH_TXSLF_D0: u32 = 0x16d;
    pub const MC_IO_DEBUG_ADDRH_TXSLF_D1: u32 = 0x17d;
    pub const MC_IO_DEBUG_ADDRL_CLKSEL_D0: u32 = 0xcc;
    pub const MC_IO_DEBUG_ADDRL_CLKSEL_D1: u32 = 0xdc;
    pub const MC_IO_DEBUG_ADDRL_MISC_D0: u32 = 0xac;
    pub const MC_IO_DEBUG_ADDRL_MISC_D1: u32 = 0xbc;
    pub const MC_IO_DEBUG_ADDRL_RXPHASE_D0: u32 = 0x10c;
    pub const MC_IO_DEBUG_ADDRL_RXPHASE_D1: u32 = 0x11c;
    pub const MC_IO_DEBUG_ADDRL_TXBST_PD_D0: u32 = 0x18c;
    pub const MC_IO_DEBUG_ADDRL_TXBST_PD_D1: u32 = 0x19c;
    pub const MC_IO_DEBUG_ADDRL_TXBST_PU_D0: u32 = 0x1ac;
    pub const MC_IO_DEBUG_ADDRL_TXBST_PU_D1: u32 = 0x1bc;
    pub const MC_IO_DEBUG_ADDRL_TXPHASE_D0: u32 = 0x12c;
    pub const MC_IO_DEBUG_ADDRL_TXPHASE_D1: u32 = 0x13c;
    pub const MC_IO_DEBUG_ADDRL_TXSLF_D0: u32 = 0x16c;
    pub const MC_IO_DEBUG_ADDRL_TXSLF_D1: u32 = 0x17c;
    pub const MC_IO_DEBUG_CK_CLKSEL_D0: u32 = 0xcb;
    pub const MC_IO_DEBUG_CK_CLKSEL_D1: u32 = 0xdb;
    pub const MC_IO_DEBUG_CK_MISC_D0: u32 = 0xab;
    pub const MC_IO_DEBUG_CK_MISC_D1: u32 = 0xbb;
    pub const MC_IO_DEBUG_CK_RXPHASE_D0: u32 = 0x10b;
    pub const MC_IO_DEBUG_CK_RXPHASE_D1: u32 = 0x11b;
    pub const MC_IO_DEBUG_CK_TXBST_PD_D0: u32 = 0x18b;
    pub const MC_IO_DEBUG_CK_TXBST_PD_D1: u32 = 0x19b;
    pub const MC_IO_DEBUG_CK_TXBST_PU_D0: u32 = 0x1ab;
    pub const MC_IO_DEBUG_CK_TXBST_PU_D1: u32 = 0x1bb;
    pub const MC_IO_DEBUG_CK_TXPHASE_D0: u32 = 0x12b;
    pub const MC_IO_DEBUG_CK_TXPHASE_D1: u32 = 0x13b;
    pub const MC_IO_DEBUG_CK_TXSLF_D0: u32 = 0x16b;
    pub const MC_IO_DEBUG_CK_TXSLF_D1: u32 = 0x17b;
    pub const MC_IO_DEBUG_CMD_CLKSEL_D0: u32 = 0xcf;
    pub const MC_IO_DEBUG_CMD_CLKSEL_D1: u32 = 0xdf;
    pub const MC_IO_DEBUG_CMD_MISC_D0: u32 = 0xaf;
    pub const MC_IO_DEBUG_CMD_MISC_D1: u32 = 0xbf;
    pub const MC_IO_DEBUG_CMD_OFSCAL_D0: u32 = 0xef;
    pub const MC_IO_DEBUG_CMD_OFSCAL_D1: u32 = 0xff;
    pub const MC_IO_DEBUG_CMD_RXPHASE_D0: u32 = 0x10f;
    pub const MC_IO_DEBUG_CMD_RXPHASE_D1: u32 = 0x11f;
    pub const MC_IO_DEBUG_CMD_RX_EQ_D0: u32 = 0x1cf;
    pub const MC_IO_DEBUG_CMD_RX_EQ_D1: u32 = 0x1df;
    pub const MC_IO_DEBUG_CMD_TXBST_PD_D0: u32 = 0x18f;
    pub const MC_IO_DEBUG_CMD_TXBST_PD_D1: u32 = 0x19f;
    pub const MC_IO_DEBUG_CMD_TXBST_PU_D0: u32 = 0x1af;
    pub const MC_IO_DEBUG_CMD_TXBST_PU_D1: u32 = 0x1bf;
    pub const MC_IO_DEBUG_CMD_TXPHASE_D0: u32 = 0x12f;
    pub const MC_IO_DEBUG_CMD_TXPHASE_D1: u32 = 0x13f;
    pub const MC_IO_DEBUG_CMD_TXSLF_D0: u32 = 0x16f;
    pub const MC_IO_DEBUG_CMD_TXSLF_D1: u32 = 0x17f;
    pub const MC_IO_DEBUG_DBI_CDR_PHSIZE_D0: u32 = 0x14f;
    pub const MC_IO_DEBUG_DBI_CDR_PHSIZE_D1: u32 = 0x15f;
    pub const MC_IO_DEBUG_DBI_CLKSEL_D0: u32 = 0xc8;
    pub const MC_IO_DEBUG_DBI_CLKSEL_D1: u32 = 0xd8;
    pub const MC_IO_DEBUG_DBI_MISC_D0: u32 = 0xa8;
    pub const MC_IO_DEBUG_DBI_MISC_D1: u32 = 0xb8;
    pub const MC_IO_DEBUG_DBI_OFSCAL_D0: u32 = 0xe8;
    pub const MC_IO_DEBUG_DBI_OFSCAL_D1: u32 = 0xf8;
    pub const MC_IO_DEBUG_DBI_RXPHASE_D0: u32 = 0x108;
    pub const MC_IO_DEBUG_DBI_RXPHASE_D1: u32 = 0x118;
    pub const MC_IO_DEBUG_DBI_RX_EQ_D0: u32 = 0x1c8;
    pub const MC_IO_DEBUG_DBI_RX_EQ_D1: u32 = 0x1d8;
    pub const MC_IO_DEBUG_DBI_RX_VREF_CAL_D0: u32 = 0x148;
    pub const MC_IO_DEBUG_DBI_RX_VREF_CAL_D1: u32 = 0x158;
    pub const MC_IO_DEBUG_DBI_TXBST_PD_D0: u32 = 0x188;
    pub const MC_IO_DEBUG_DBI_TXBST_PD_D1: u32 = 0x198;
    pub const MC_IO_DEBUG_DBI_TXBST_PU_D0: u32 = 0x1a8;
    pub const MC_IO_DEBUG_DBI_TXBST_PU_D1: u32 = 0x1b8;
    pub const MC_IO_DEBUG_DBI_TXPHASE_D0: u32 = 0x128;
    pub const MC_IO_DEBUG_DBI_TXPHASE_D1: u32 = 0x138;
    pub const MC_IO_DEBUG_DBI_TXSLF_D0: u32 = 0x168;
    pub const MC_IO_DEBUG_DBI_TXSLF_D1: u32 = 0x178;
    pub const MC_IO_DEBUG_DQ0_RX_DYN_PM_D0: u32 = 0x1cd;
    pub const MC_IO_DEBUG_DQ0_RX_DYN_PM_D1: u32 = 0x1dd;
    pub const MC_IO_DEBUG_DQ0_RX_EQ_PM_D0: u32 = 0x1cb;
    pub const MC_IO_DEBUG_DQ0_RX_EQ_PM_D1: u32 = 0x1db;
    pub const MC_IO_DEBUG_DQ1_RX_DYN_PM_D0: u32 = 0x1ce;
    pub const MC_IO_DEBUG_DQ1_RX_DYN_PM_D1: u32 = 0x1de;
    pub const MC_IO_DEBUG_DQ1_RX_EQ_PM_D0: u32 = 0x1cc;
    pub const MC_IO_DEBUG_DQ1_RX_EQ_PM_D1: u32 = 0x1dc;
    pub const MC_IO_DEBUG_DQB0H_CLKSEL_D0: u32 = 0xc1;
    pub const MC_IO_DEBUG_DQB0H_CLKSEL_D1: u32 = 0xd1;
    pub const MC_IO_DEBUG_DQB0H_MISC_D0: u32 = 0xa1;
    pub const MC_IO_DEBUG_DQB0H_MISC_D1: u32 = 0xb1;
    pub const MC_IO_DEBUG_DQB0H_OFSCAL_D0: u32 = 0xe1;
    pub const MC_IO_DEBUG_DQB0H_OFSCAL_D1: u32 = 0xf1;
    pub const MC_IO_DEBUG_DQB0H_RXPHASE_D0: u32 = 0x101;
    pub const MC_IO_DEBUG_DQB0H_RXPHASE_D1: u32 = 0x111;
    pub const MC_IO_DEBUG_DQB0H_RX_EQ_D0: u32 = 0x1c1;
    pub const MC_IO_DEBUG_DQB0H_RX_EQ_D1: u32 = 0x1d1;
    pub const MC_IO_DEBUG_DQB0H_RX_VREF_CAL_D0: u32 = 0x141;
    pub const MC_IO_DEBUG_DQB0H_RX_VREF_CAL_D1: u32 = 0x151;
    pub const MC_IO_DEBUG_DQB0H_TXBST_PD_D0: u32 = 0x181;
    pub const MC_IO_DEBUG_DQB0H_TXBST_PD_D1: u32 = 0x191;
    pub const MC_IO_DEBUG_DQB0H_TXBST_PU_D0: u32 = 0x1a1;
    pub const MC_IO_DEBUG_DQB0H_TXBST_PU_D1: u32 = 0x1b1;
    pub const MC_IO_DEBUG_DQB0H_TXPHASE_D0: u32 = 0x121;
    pub const MC_IO_DEBUG_DQB0H_TXPHASE_D1: u32 = 0x131;
    pub const MC_IO_DEBUG_DQB0H_TXSLF_D0: u32 = 0x161;
    pub const MC_IO_DEBUG_DQB0H_TXSLF_D1: u32 = 0x171;
    pub const MC_IO_DEBUG_DQB0L_CLKSEL_D0: u32 = 0xc0;
    pub const MC_IO_DEBUG_DQB0L_CLKSEL_D1: u32 = 0xd0;
    pub const MC_IO_DEBUG_DQB0L_MISC_D0: u32 = 0xa0;
    pub const MC_IO_DEBUG_DQB0L_MISC_D1: u32 = 0xb0;
    pub const MC_IO_DEBUG_DQB0L_OFSCAL_D0: u32 = 0xe0;
    pub const MC_IO_DEBUG_DQB0L_OFSCAL_D1: u32 = 0xf0;
    pub const MC_IO_DEBUG_DQB0L_RXPHASE_D0: u32 = 0x100;
    pub const MC_IO_DEBUG_DQB0L_RXPHASE_D1: u32 = 0x110;
    pub const MC_IO_DEBUG_DQB0L_RX_EQ_D0: u32 = 0x1c0;
    pub const MC_IO_DEBUG_DQB0L_RX_EQ_D1: u32 = 0x1d0;
    pub const MC_IO_DEBUG_DQB0L_RX_VREF_CAL_D0: u32 = 0x140;
    pub const MC_IO_DEBUG_DQB0L_RX_VREF_CAL_D1: u32 = 0x150;
    pub const MC_IO_DEBUG_DQB0L_TXBST_PD_D0: u32 = 0x180;
    pub const MC_IO_DEBUG_DQB0L_TXBST_PD_D1: u32 = 0x190;
    pub const MC_IO_DEBUG_DQB0L_TXBST_PU_D0: u32 = 0x1a0;
    pub const MC_IO_DEBUG_DQB0L_TXBST_PU_D1: u32 = 0x1b0;
    pub const MC_IO_DEBUG_DQB0L_TXPHASE_D0: u32 = 0x120;
    pub const MC_IO_DEBUG_DQB0L_TXPHASE_D1: u32 = 0x130;
    pub const MC_IO_DEBUG_DQB0L_TXSLF_D0: u32 = 0x160;
    pub const MC_IO_DEBUG_DQB0L_TXSLF_D1: u32 = 0x170;
    pub const MC_IO_DEBUG_DQB0_CDR_PHSIZE_D0: u32 = 0x14b;
    pub const MC_IO_DEBUG_DQB0_CDR_PHSIZE_D1: u32 = 0x15b;
    pub const MC_IO_DEBUG_DQB1H_CLKSEL_D0: u32 = 0xc3;
    pub const MC_IO_DEBUG_DQB1H_CLKSEL_D1: u32 = 0xd3;
    pub const MC_IO_DEBUG_DQB1H_MISC_D0: u32 = 0xa3;
    pub const MC_IO_DEBUG_DQB1H_MISC_D1: u32 = 0xb3;
    pub const MC_IO_DEBUG_DQB1H_OFSCAL_D0: u32 = 0xe3;
    pub const MC_IO_DEBUG_DQB1H_OFSCAL_D1: u32 = 0xf3;
    pub const MC_IO_DEBUG_DQB1H_RXPHASE_D0: u32 = 0x103;
    pub const MC_IO_DEBUG_DQB1H_RXPHASE_D1: u32 = 0x113;
    pub const MC_IO_DEBUG_DQB1H_RX_EQ_D0: u32 = 0x1c3;
    pub const MC_IO_DEBUG_DQB1H_RX_EQ_D1: u32 = 0x1d3;
    pub const MC_IO_DEBUG_DQB1H_RX_VREF_CAL_D0: u32 = 0x143;
    pub const MC_IO_DEBUG_DQB1H_RX_VREF_CAL_D1: u32 = 0x153;
    pub const MC_IO_DEBUG_DQB1H_TXBST_PD_D0: u32 = 0x183;
    pub const MC_IO_DEBUG_DQB1H_TXBST_PD_D1: u32 = 0x193;
    pub const MC_IO_DEBUG_DQB1H_TXBST_PU_D0: u32 = 0x1a3;
    pub const MC_IO_DEBUG_DQB1H_TXBST_PU_D1: u32 = 0x1b3;
    pub const MC_IO_DEBUG_DQB1H_TXPHASE_D0: u32 = 0x123;
    pub const MC_IO_DEBUG_DQB1H_TXPHASE_D1: u32 = 0x133;
    pub const MC_IO_DEBUG_DQB1H_TXSLF_D0: u32 = 0x163;
    pub const MC_IO_DEBUG_DQB1H_TXSLF_D1: u32 = 0x173;
    pub const MC_IO_DEBUG_DQB1L_CLKSEL_D0: u32 = 0xc2;
    pub const MC_IO_DEBUG_DQB1L_CLKSEL_D1: u32 = 0xd2;
    pub const MC_IO_DEBUG_DQB1L_MISC_D0: u32 = 0xa2;
    pub const MC_IO_DEBUG_DQB1L_MISC_D1: u32 = 0xb2;
    pub const MC_IO_DEBUG_DQB1L_OFSCAL_D0: u32 = 0xe2;
    pub const MC_IO_DEBUG_DQB1L_OFSCAL_D1: u32 = 0xf2;
    pub const MC_IO_DEBUG_DQB1L_RXPHASE_D0: u32 = 0x102;
    pub const MC_IO_DEBUG_DQB1L_RXPHASE_D1: u32 = 0x112;
    pub const MC_IO_DEBUG_DQB1L_RX_EQ_D0: u32 = 0x1c2;
    pub const MC_IO_DEBUG_DQB1L_RX_EQ_D1: u32 = 0x1d2;
    pub const MC_IO_DEBUG_DQB1L_RX_VREF_CAL_D0: u32 = 0x142;
    pub const MC_IO_DEBUG_DQB1L_RX_VREF_CAL_D1: u32 = 0x152;
    pub const MC_IO_DEBUG_DQB1L_TXBST_PD_D0: u32 = 0x182;
    pub const MC_IO_DEBUG_DQB1L_TXBST_PD_D1: u32 = 0x192;
    pub const MC_IO_DEBUG_DQB1L_TXBST_PU_D0: u32 = 0x1a2;
    pub const MC_IO_DEBUG_DQB1L_TXBST_PU_D1: u32 = 0x1b2;
    pub const MC_IO_DEBUG_DQB1L_TXPHASE_D0: u32 = 0x122;
    pub const MC_IO_DEBUG_DQB1L_TXPHASE_D1: u32 = 0x132;
    pub const MC_IO_DEBUG_DQB1L_TXSLF_D0: u32 = 0x162;
    pub const MC_IO_DEBUG_DQB1L_TXSLF_D1: u32 = 0x172;
    pub const MC_IO_DEBUG_DQB1_CDR_PHSIZE_D0: u32 = 0x14c;
    pub const MC_IO_DEBUG_DQB1_CDR_PHSIZE_D1: u32 = 0x15c;
    pub const MC_IO_DEBUG_DQB2H_CLKSEL_D0: u32 = 0xc5;
    pub const MC_IO_DEBUG_DQB2H_CLKSEL_D1: u32 = 0xd5;
    pub const MC_IO_DEBUG_DQB2H_MISC_D0: u32 = 0xa5;
    pub const MC_IO_DEBUG_DQB2H_MISC_D1: u32 = 0xb5;
    pub const MC_IO_DEBUG_DQB2H_OFSCAL_D0: u32 = 0xe5;
    pub const MC_IO_DEBUG_DQB2H_OFSCAL_D1: u32 = 0xf5;
    pub const MC_IO_DEBUG_DQB2H_RXPHASE_D0: u32 = 0x105;
    pub const MC_IO_DEBUG_DQB2H_RXPHASE_D1: u32 = 0x115;
    pub const MC_IO_DEBUG_DQB2H_RX_EQ_D0: u32 = 0x1c5;
    pub const MC_IO_DEBUG_DQB2H_RX_EQ_D1: u32 = 0x1d5;
    pub const MC_IO_DEBUG_DQB2H_RX_VREF_CAL_D0: u32 = 0x145;
    pub const MC_IO_DEBUG_DQB2H_RX_VREF_CAL_D1: u32 = 0x155;
    pub const MC_IO_DEBUG_DQB2H_TXBST_PD_D0: u32 = 0x185;
    pub const MC_IO_DEBUG_DQB2H_TXBST_PD_D1: u32 = 0x195;
    pub const MC_IO_DEBUG_DQB2H_TXBST_PU_D0: u32 = 0x1a5;
    pub const MC_IO_DEBUG_DQB2H_TXBST_PU_D1: u32 = 0x1b5;
    pub const MC_IO_DEBUG_DQB2H_TXPHASE_D0: u32 = 0x125;
    pub const MC_IO_DEBUG_DQB2H_TXPHASE_D1: u32 = 0x135;
    pub const MC_IO_DEBUG_DQB2H_TXSLF_D0: u32 = 0x165;
    pub const MC_IO_DEBUG_DQB2H_TXSLF_D1: u32 = 0x175;
    pub const MC_IO_DEBUG_DQB2L_CLKSEL_D0: u32 = 0xc4;
    pub const MC_IO_DEBUG_DQB2L_CLKSEL_D1: u32 = 0xd4;
    pub const MC_IO_DEBUG_DQB2L_MISC_D0: u32 = 0xa4;
    pub const MC_IO_DEBUG_DQB2L_MISC_D1: u32 = 0xb4;
    pub const MC_IO_DEBUG_DQB2L_OFSCAL_D0: u32 = 0xe4;
    pub const MC_IO_DEBUG_DQB2L_OFSCAL_D1: u32 = 0xf4;
    pub const MC_IO_DEBUG_DQB2L_RXPHASE_D0: u32 = 0x104;
    pub const MC_IO_DEBUG_DQB2L_RXPHASE_D1: u32 = 0x114;
    pub const MC_IO_DEBUG_DQB2L_RX_EQ_D0: u32 = 0x1c4;
    pub const MC_IO_DEBUG_DQB2L_RX_EQ_D1: u32 = 0x1d4;
    pub const MC_IO_DEBUG_DQB2L_RX_VREF_CAL_D0: u32 = 0x144;
    pub const MC_IO_DEBUG_DQB2L_RX_VREF_CAL_D1: u32 = 0x154;
    pub const MC_IO_DEBUG_DQB2L_TXBST_PD_D0: u32 = 0x184;
    pub const MC_IO_DEBUG_DQB2L_TXBST_PD_D1: u32 = 0x194;
    pub const MC_IO_DEBUG_DQB2L_TXBST_PU_D0: u32 = 0x1a4;
    pub const MC_IO_DEBUG_DQB2L_TXBST_PU_D1: u32 = 0x1b4;
    pub const MC_IO_DEBUG_DQB2L_TXPHASE_D0: u32 = 0x124;
    pub const MC_IO_DEBUG_DQB2L_TXPHASE_D1: u32 = 0x134;
    pub const MC_IO_DEBUG_DQB2L_TXSLF_D0: u32 = 0x164;
    pub const MC_IO_DEBUG_DQB2L_TXSLF_D1: u32 = 0x174;
    pub const MC_IO_DEBUG_DQB2_CDR_PHSIZE_D0: u32 = 0x14d;
    pub const MC_IO_DEBUG_DQB2_CDR_PHSIZE_D1: u32 = 0x15d;
    pub const MC_IO_DEBUG_DQB3H_CLKSEL_D0: u32 = 0xc7;
    pub const MC_IO_DEBUG_DQB3H_CLKSEL_D1: u32 = 0xd7;
    pub const MC_IO_DEBUG_DQB3H_MISC_D0: u32 = 0xa7;
    pub const MC_IO_DEBUG_DQB3H_MISC_D1: u32 = 0xb7;
    pub const MC_IO_DEBUG_DQB3H_OFSCAL_D0: u32 = 0xe7;
    pub const MC_IO_DEBUG_DQB3H_OFSCAL_D1: u32 = 0xf7;
    pub const MC_IO_DEBUG_DQB3H_RXPHASE_D0: u32 = 0x107;
    pub const MC_IO_DEBUG_DQB3H_RXPHASE_D1: u32 = 0x117;
    pub const MC_IO_DEBUG_DQB3H_RX_EQ_D0: u32 = 0x1c7;
    pub const MC_IO_DEBUG_DQB3H_RX_EQ_D1: u32 = 0x1d7;
    pub const MC_IO_DEBUG_DQB3H_RX_VREF_CAL_D0: u32 = 0x147;
    pub const MC_IO_DEBUG_DQB3H_RX_VREF_CAL_D1: u32 = 0x157;
    pub const MC_IO_DEBUG_DQB3H_TXBST_PD_D0: u32 = 0x187;
    pub const MC_IO_DEBUG_DQB3H_TXBST_PD_D1: u32 = 0x197;
    pub const MC_IO_DEBUG_DQB3H_TXBST_PU_D0: u32 = 0x1a7;
    pub const MC_IO_DEBUG_DQB3H_TXBST_PU_D1: u32 = 0x1b7;
    pub const MC_IO_DEBUG_DQB3H_TXPHASE_D0: u32 = 0x127;
    pub const MC_IO_DEBUG_DQB3H_TXPHASE_D1: u32 = 0x137;
    pub const MC_IO_DEBUG_DQB3H_TXSLF_D0: u32 = 0x167;
    pub const MC_IO_DEBUG_DQB3H_TXSLF_D1: u32 = 0x177;
    pub const MC_IO_DEBUG_DQB3L_CLKSEL_D0: u32 = 0xc6;
    pub const MC_IO_DEBUG_DQB3L_CLKSEL_D1: u32 = 0xd6;
    pub const MC_IO_DEBUG_DQB3L_MISC_D0: u32 = 0xa6;
    pub const MC_IO_DEBUG_DQB3L_MISC_D1: u32 = 0xb6;
    pub const MC_IO_DEBUG_DQB3L_OFSCAL_D0: u32 = 0xe6;
    pub const MC_IO_DEBUG_DQB3L_OFSCAL_D1: u32 = 0xf6;
    pub const MC_IO_DEBUG_DQB3L_RXPHASE_D0: u32 = 0x106;
    pub const MC_IO_DEBUG_DQB3L_RXPHASE_D1: u32 = 0x116;
    pub const MC_IO_DEBUG_DQB3L_RX_EQ_D0: u32 = 0x1c6;
    pub const MC_IO_DEBUG_DQB3L_RX_EQ_D1: u32 = 0x1d6;
    pub const MC_IO_DEBUG_DQB3L_RX_VREF_CAL_D0: u32 = 0x146;
    pub const MC_IO_DEBUG_DQB3L_RX_VREF_CAL_D1: u32 = 0x156;
    pub const MC_IO_DEBUG_DQB3L_TXBST_PD_D0: u32 = 0x186;
    pub const MC_IO_DEBUG_DQB3L_TXBST_PD_D1: u32 = 0x196;
    pub const MC_IO_DEBUG_DQB3L_TXBST_PU_D0: u32 = 0x1a6;
    pub const MC_IO_DEBUG_DQB3L_TXBST_PU_D1: u32 = 0x1b6;
    pub const MC_IO_DEBUG_DQB3L_TXPHASE_D0: u32 = 0x126;
    pub const MC_IO_DEBUG_DQB3L_TXPHASE_D1: u32 = 0x136;
    pub const MC_IO_DEBUG_DQB3L_TXSLF_D0: u32 = 0x166;
    pub const MC_IO_DEBUG_DQB3L_TXSLF_D1: u32 = 0x176;
    pub const MC_IO_DEBUG_DQB3_CDR_PHSIZE_D0: u32 = 0x14e;
    pub const MC_IO_DEBUG_DQB3_CDR_PHSIZE_D1: u32 = 0x15e;
    pub const MC_IO_DEBUG_EDC_CDR_PHSIZE_D0: u32 = 0xed;
    pub const MC_IO_DEBUG_EDC_CDR_PHSIZE_D1: u32 = 0xfd;
    pub const MC_IO_DEBUG_EDC_CLKSEL_D0: u32 = 0xc9;
    pub const MC_IO_DEBUG_EDC_CLKSEL_D1: u32 = 0xd9;
    pub const MC_IO_DEBUG_EDC_MISC_D0: u32 = 0xa9;
    pub const MC_IO_DEBUG_EDC_MISC_D1: u32 = 0xb9;
    pub const MC_IO_DEBUG_EDC_OFSCAL_D0: u32 = 0xe9;
    pub const MC_IO_DEBUG_EDC_OFSCAL_D1: u32 = 0xf9;
    pub const MC_IO_DEBUG_EDC_RXPHASE_D0: u32 = 0x109;
    pub const MC_IO_DEBUG_EDC_RXPHASE_D1: u32 = 0x119;
    pub const MC_IO_DEBUG_EDC_RX_DYN_PM_D0: u32 = 0xec;
    pub const MC_IO_DEBUG_EDC_RX_DYN_PM_D1: u32 = 0xfc;
    pub const MC_IO_DEBUG_EDC_RX_EQ_D0: u32 = 0x1c9;
    pub const MC_IO_DEBUG_EDC_RX_EQ_D1: u32 = 0x1d9;
    pub const MC_IO_DEBUG_EDC_RX_EQ_PM_D0: u32 = 0xeb;
    pub const MC_IO_DEBUG_EDC_RX_EQ_PM_D1: u32 = 0xfb;
    pub const MC_IO_DEBUG_EDC_RX_VREF_CAL_D0: u32 = 0x149;
    pub const MC_IO_DEBUG_EDC_RX_VREF_CAL_D1: u32 = 0x159;
    pub const MC_IO_DEBUG_EDC_TXBST_PD_D0: u32 = 0x189;
    pub const MC_IO_DEBUG_EDC_TXBST_PD_D1: u32 = 0x199;
    pub const MC_IO_DEBUG_EDC_TXBST_PU_D0: u32 = 0x1a9;
    pub const MC_IO_DEBUG_EDC_TXBST_PU_D1: u32 = 0x1b9;
    pub const MC_IO_DEBUG_EDC_TXPHASE_D0: u32 = 0x129;
    pub const MC_IO_DEBUG_EDC_TXPHASE_D1: u32 = 0x139;
    pub const MC_IO_DEBUG_EDC_TXSLF_D0: u32 = 0x169;
    pub const MC_IO_DEBUG_EDC_TXSLF_D1: u32 = 0x179;
    pub const MC_IO_DEBUG_UP_0: u32 = 0x0;
    pub const MC_IO_DEBUG_UP_1: u32 = 0x1;
    pub const MC_IO_DEBUG_UP_10: u32 = 0xa;
    pub const MC_IO_DEBUG_UP_100: u32 = 0x64;
    pub const MC_IO_DEBUG_UP_101: u32 = 0x65;
    pub const MC_IO_DEBUG_UP_102: u32 = 0x66;
    pub const MC_IO_DEBUG_UP_103: u32 = 0x67;
    pub const MC_IO_DEBUG_UP_104: u32 = 0x68;
    pub const MC_IO_DEBUG_UP_105: u32 = 0x69;
    pub const MC_IO_DEBUG_UP_106: u32 = 0x6a;
    pub const MC_IO_DEBUG_UP_107: u32 = 0x6b;
    pub const MC_IO_DEBUG_UP_108: u32 = 0x6c;
    pub const MC_IO_DEBUG_UP_109: u32 = 0x6d;
    pub const MC_IO_DEBUG_UP_11: u32 = 0xb;
    pub const MC_IO_DEBUG_UP_110: u32 = 0x6e;
    pub const MC_IO_DEBUG_UP_111: u32 = 0x6f;
    pub const MC_IO_DEBUG_UP_112: u32 = 0x70;
    pub const MC_IO_DEBUG_UP_113: u32 = 0x71;
    pub const MC_IO_DEBUG_UP_114: u32 = 0x72;
    pub const MC_IO_DEBUG_UP_115: u32 = 0x73;
    pub const MC_IO_DEBUG_UP_116: u32 = 0x74;
    pub const MC_IO_DEBUG_UP_117: u32 = 0x75;
    pub const MC_IO_DEBUG_UP_118: u32 = 0x76;
    pub const MC_IO_DEBUG_UP_119: u32 = 0x77;
    pub const MC_IO_DEBUG_UP_12: u32 = 0xc;
    pub const MC_IO_DEBUG_UP_120: u32 = 0x78;
    pub const MC_IO_DEBUG_UP_121: u32 = 0x79;
    pub const MC_IO_DEBUG_UP_122: u32 = 0x7a;
    pub const MC_IO_DEBUG_UP_123: u32 = 0x7b;
    pub const MC_IO_DEBUG_UP_124: u32 = 0x7c;
    pub const MC_IO_DEBUG_UP_125: u32 = 0x7d;
    pub const MC_IO_DEBUG_UP_126: u32 = 0x7e;
    pub const MC_IO_DEBUG_UP_127: u32 = 0x7f;
    pub const MC_IO_DEBUG_UP_128: u32 = 0x80;
    pub const MC_IO_DEBUG_UP_129: u32 = 0x81;
    pub const MC_IO_DEBUG_UP_13: u32 = 0xd;
    pub const MC_IO_DEBUG_UP_130: u32 = 0x82;
    pub const MC_IO_DEBUG_UP_131: u32 = 0x83;
    pub const MC_IO_DEBUG_UP_132: u32 = 0x84;
    pub const MC_IO_DEBUG_UP_133: u32 = 0x85;
    pub const MC_IO_DEBUG_UP_134: u32 = 0x86;
    pub const MC_IO_DEBUG_UP_135: u32 = 0x87;
    pub const MC_IO_DEBUG_UP_136: u32 = 0x88;
    pub const MC_IO_DEBUG_UP_137: u32 = 0x89;
    pub const MC_IO_DEBUG_UP_138: u32 = 0x8a;
    pub const MC_IO_DEBUG_UP_139: u32 = 0x8b;
    pub const MC_IO_DEBUG_UP_14: u32 = 0xe;
    pub const MC_IO_DEBUG_UP_140: u32 = 0x8c;
    pub const MC_IO_DEBUG_UP_141: u32 = 0x8d;
    pub const MC_IO_DEBUG_UP_142: u32 = 0x8e;
    pub const MC_IO_DEBUG_UP_143: u32 = 0x8f;
    pub const MC_IO_DEBUG_UP_144: u32 = 0x90;
    pub const MC_IO_DEBUG_UP_145: u32 = 0x91;
    pub const MC_IO_DEBUG_UP_146: u32 = 0x92;
    pub const MC_IO_DEBUG_UP_147: u32 = 0x93;
    pub const MC_IO_DEBUG_UP_148: u32 = 0x94;
    pub const MC_IO_DEBUG_UP_149: u32 = 0x95;
    pub const MC_IO_DEBUG_UP_15: u32 = 0xf;
    pub const MC_IO_DEBUG_UP_150: u32 = 0x96;
    pub const MC_IO_DEBUG_UP_151: u32 = 0x97;
    pub const MC_IO_DEBUG_UP_152: u32 = 0x98;
    pub const MC_IO_DEBUG_UP_153: u32 = 0x99;
    pub const MC_IO_DEBUG_UP_154: u32 = 0x9a;
    pub const MC_IO_DEBUG_UP_155: u32 = 0x9b;
    pub const MC_IO_DEBUG_UP_156: u32 = 0x9c;
    pub const MC_IO_DEBUG_UP_157: u32 = 0x9d;
    pub const MC_IO_DEBUG_UP_158: u32 = 0x9e;
    pub const MC_IO_DEBUG_UP_159: u32 = 0x9f;
    pub const MC_IO_DEBUG_UP_16: u32 = 0x10;
    pub const MC_IO_DEBUG_UP_17: u32 = 0x11;
    pub const MC_IO_DEBUG_UP_18: u32 = 0x12;
    pub const MC_IO_DEBUG_UP_19: u32 = 0x13;
    pub const MC_IO_DEBUG_UP_2: u32 = 0x2;
    pub const MC_IO_DEBUG_UP_20: u32 = 0x14;
    pub const MC_IO_DEBUG_UP_21: u32 = 0x15;
    pub const MC_IO_DEBUG_UP_22: u32 = 0x16;
    pub const MC_IO_DEBUG_UP_23: u32 = 0x17;
    pub const MC_IO_DEBUG_UP_24: u32 = 0x18;
    pub const MC_IO_DEBUG_UP_25: u32 = 0x19;
    pub const MC_IO_DEBUG_UP_26: u32 = 0x1a;
    pub const MC_IO_DEBUG_UP_27: u32 = 0x1b;
    pub const MC_IO_DEBUG_UP_28: u32 = 0x1c;
    pub const MC_IO_DEBUG_UP_29: u32 = 0x1d;
    pub const MC_IO_DEBUG_UP_3: u32 = 0x3;
    pub const MC_IO_DEBUG_UP_30: u32 = 0x1e;
    pub const MC_IO_DEBUG_UP_31: u32 = 0x1f;
    pub const MC_IO_DEBUG_UP_32: u32 = 0x20;
    pub const MC_IO_DEBUG_UP_33: u32 = 0x21;
    pub const MC_IO_DEBUG_UP_34: u32 = 0x22;
    pub const MC_IO_DEBUG_UP_35: u32 = 0x23;
    pub const MC_IO_DEBUG_UP_36: u32 = 0x24;
    pub const MC_IO_DEBUG_UP_37: u32 = 0x25;
    pub const MC_IO_DEBUG_UP_38: u32 = 0x26;
    pub const MC_IO_DEBUG_UP_39: u32 = 0x27;
    pub const MC_IO_DEBUG_UP_4: u32 = 0x4;
    pub const MC_IO_DEBUG_UP_40: u32 = 0x28;
    pub const MC_IO_DEBUG_UP_41: u32 = 0x29;
    pub const MC_IO_DEBUG_UP_42: u32 = 0x2a;
    pub const MC_IO_DEBUG_UP_43: u32 = 0x2b;
    pub const MC_IO_DEBUG_UP_44: u32 = 0x2c;
    pub const MC_IO_DEBUG_UP_45: u32 = 0x2d;
    pub const MC_IO_DEBUG_UP_46: u32 = 0x2e;
    pub const MC_IO_DEBUG_UP_47: u32 = 0x2f;
    pub const MC_IO_DEBUG_UP_48: u32 = 0x30;
    pub const MC_IO_DEBUG_UP_49: u32 = 0x31;
    pub const MC_IO_DEBUG_UP_5: u32 = 0x5;
    pub const MC_IO_DEBUG_UP_50: u32 = 0x32;
    pub const MC_IO_DEBUG_UP_51: u32 = 0x33;
    pub const MC_IO_DEBUG_UP_52: u32 = 0x34;
    pub const MC_IO_DEBUG_UP_53: u32 = 0x35;
    pub const MC_IO_DEBUG_UP_54: u32 = 0x36;
    pub const MC_IO_DEBUG_UP_55: u32 = 0x37;
    pub const MC_IO_DEBUG_UP_56: u32 = 0x38;
    pub const MC_IO_DEBUG_UP_57: u32 = 0x39;
    pub const MC_IO_DEBUG_UP_58: u32 = 0x3a;
    pub const MC_IO_DEBUG_UP_59: u32 = 0x3b;
    pub const MC_IO_DEBUG_UP_6: u32 = 0x6;
    pub const MC_IO_DEBUG_UP_60: u32 = 0x3c;
    pub const MC_IO_DEBUG_UP_61: u32 = 0x3d;
    pub const MC_IO_DEBUG_UP_62: u32 = 0x3e;
    pub const MC_IO_DEBUG_UP_63: u32 = 0x3f;
    pub const MC_IO_DEBUG_UP_64: u32 = 0x40;
    pub const MC_IO_DEBUG_UP_65: u32 = 0x41;
    pub const MC_IO_DEBUG_UP_66: u32 = 0x42;
    pub const MC_IO_DEBUG_UP_67: u32 = 0x43;
    pub const MC_IO_DEBUG_UP_68: u32 = 0x44;
    pub const MC_IO_DEBUG_UP_69: u32 = 0x45;
    pub const MC_IO_DEBUG_UP_7: u32 = 0x7;
    pub const MC_IO_DEBUG_UP_70: u32 = 0x46;
    pub const MC_IO_DEBUG_UP_71: u32 = 0x47;
    pub const MC_IO_DEBUG_UP_72: u32 = 0x48;
    pub const MC_IO_DEBUG_UP_73: u32 = 0x49;
    pub const MC_IO_DEBUG_UP_74: u32 = 0x4a;
    pub const MC_IO_DEBUG_UP_75: u32 = 0x4b;
    pub const MC_IO_DEBUG_UP_76: u32 = 0x4c;
    pub const MC_IO_DEBUG_UP_77: u32 = 0x4d;
    pub const MC_IO_DEBUG_UP_78: u32 = 0x4e;
    pub const MC_IO_DEBUG_UP_79: u32 = 0x4f;
    pub const MC_IO_DEBUG_UP_8: u32 = 0x8;
    pub const MC_IO_DEBUG_UP_80: u32 = 0x50;
    pub const MC_IO_DEBUG_UP_81: u32 = 0x51;
    pub const MC_IO_DEBUG_UP_82: u32 = 0x52;
    pub const MC_IO_DEBUG_UP_83: u32 = 0x53;
    pub const MC_IO_DEBUG_UP_84: u32 = 0x54;
    pub const MC_IO_DEBUG_UP_85: u32 = 0x55;
    pub const MC_IO_DEBUG_UP_86: u32 = 0x56;
    pub const MC_IO_DEBUG_UP_87: u32 = 0x57;
    pub const MC_IO_DEBUG_UP_88: u32 = 0x58;
    pub const MC_IO_DEBUG_UP_89: u32 = 0x59;
    pub const MC_IO_DEBUG_UP_9: u32 = 0x9;
    pub const MC_IO_DEBUG_UP_90: u32 = 0x5a;
    pub const MC_IO_DEBUG_UP_91: u32 = 0x5b;
    pub const MC_IO_DEBUG_UP_92: u32 = 0x5c;
    pub const MC_IO_DEBUG_UP_93: u32 = 0x5d;
    pub const MC_IO_DEBUG_UP_94: u32 = 0x5e;
    pub const MC_IO_DEBUG_UP_95: u32 = 0x5f;
    pub const MC_IO_DEBUG_UP_96: u32 = 0x60;
    pub const MC_IO_DEBUG_UP_97: u32 = 0x61;
    pub const MC_IO_DEBUG_UP_98: u32 = 0x62;
    pub const MC_IO_DEBUG_UP_99: u32 = 0x63;
    pub const MC_IO_DEBUG_WCDR_CDR_PHSIZE_D0: u32 = 0x1ea;
    pub const MC_IO_DEBUG_WCDR_CDR_PHSIZE_D1: u32 = 0x1fa;
    pub const MC_IO_DEBUG_WCDR_CLKSEL_D0: u32 = 0x1e1;
    pub const MC_IO_DEBUG_WCDR_CLKSEL_D1: u32 = 0x1f1;
    pub const MC_IO_DEBUG_WCDR_MISC_D0: u32 = 0x1e0;
    pub const MC_IO_DEBUG_WCDR_MISC_D1: u32 = 0x1f0;
    pub const MC_IO_DEBUG_WCDR_OFSCAL_D0: u32 = 0x1e2;
    pub const MC_IO_DEBUG_WCDR_OFSCAL_D1: u32 = 0x1f2;
    pub const MC_IO_DEBUG_WCDR_RXPHASE_D0: u32 = 0x1e3;
    pub const MC_IO_DEBUG_WCDR_RXPHASE_D1: u32 = 0x1f3;
    pub const MC_IO_DEBUG_WCDR_RX_DYN_PM_D0: u32 = 0x1ec;
    pub const MC_IO_DEBUG_WCDR_RX_DYN_PM_D1: u32 = 0x1fc;
    pub const MC_IO_DEBUG_WCDR_RX_EQ_D0: u32 = 0x1e9;
    pub const MC_IO_DEBUG_WCDR_RX_EQ_D1: u32 = 0x1f9;
    pub const MC_IO_DEBUG_WCDR_RX_EQ_PM_D0: u32 = 0x1eb;
    pub const MC_IO_DEBUG_WCDR_RX_EQ_PM_D1: u32 = 0x1fb;
    pub const MC_IO_DEBUG_WCDR_RX_VREF_CAL_D0: u32 = 0x1e5;
    pub const MC_IO_DEBUG_WCDR_RX_VREF_CAL_D1: u32 = 0x1f5;
    pub const MC_IO_DEBUG_WCDR_TXBST_PD_D0: u32 = 0x1e7;
    pub const MC_IO_DEBUG_WCDR_TXBST_PD_D1: u32 = 0x1f7;
    pub const MC_IO_DEBUG_WCDR_TXBST_PU_D0: u32 = 0x1e8;
    pub const MC_IO_DEBUG_WCDR_TXBST_PU_D1: u32 = 0x1f8;
    pub const MC_IO_DEBUG_WCDR_TXPHASE_D0: u32 = 0x1e4;
    pub const MC_IO_DEBUG_WCDR_TXPHASE_D1: u32 = 0x1f4;
    pub const MC_IO_DEBUG_WCDR_TXSLF_D0: u32 = 0x1e6;
    pub const MC_IO_DEBUG_WCDR_TXSLF_D1: u32 = 0x1f6;
    pub const MC_IO_DEBUG_WCK_CLKSEL_D0: u32 = 0xca;
    pub const MC_IO_DEBUG_WCK_CLKSEL_D1: u32 = 0xda;
    pub const MC_IO_DEBUG_WCK_MISC_D0: u32 = 0xaa;
    pub const MC_IO_DEBUG_WCK_MISC_D1: u32 = 0xba;
    pub const MC_IO_DEBUG_WCK_OFSCAL_D0: u32 = 0xea;
    pub const MC_IO_DEBUG_WCK_OFSCAL_D1: u32 = 0xfa;
    pub const MC_IO_DEBUG_WCK_RXPHASE_D0: u32 = 0x10a;
    pub const MC_IO_DEBUG_WCK_RXPHASE_D1: u32 = 0x11a;
    pub const MC_IO_DEBUG_WCK_RX_EQ_D0: u32 = 0x1ca;
    pub const MC_IO_DEBUG_WCK_RX_EQ_D1: u32 = 0x1da;
    pub const MC_IO_DEBUG_WCK_RX_VREF_CAL_D0: u32 = 0x14a;
    pub const MC_IO_DEBUG_WCK_RX_VREF_CAL_D1: u32 = 0x15a;
    pub const MC_IO_DEBUG_WCK_TXBST_PD_D0: u32 = 0x18a;
    pub const MC_IO_DEBUG_WCK_TXBST_PD_D1: u32 = 0x19a;
    pub const MC_IO_DEBUG_WCK_TXBST_PU_D0: u32 = 0x1aa;
    pub const MC_IO_DEBUG_WCK_TXBST_PU_D1: u32 = 0x1ba;
    pub const MC_IO_DEBUG_WCK_TXPHASE_D0: u32 = 0x12a;
    pub const MC_IO_DEBUG_WCK_TXPHASE_D1: u32 = 0x13a;
    pub const MC_IO_DEBUG_WCK_TXSLF_D0: u32 = 0x16a;
    pub const MC_IO_DEBUG_WCK_TXSLF_D1: u32 = 0x17a;
    pub const MC_TSM_DEBUG_BCNT0: u32 = 0x3;
    pub const MC_TSM_DEBUG_BCNT1: u32 = 0x4;
    pub const MC_TSM_DEBUG_BCNT10: u32 = 0xd;
    pub const MC_TSM_DEBUG_BCNT2: u32 = 0x5;
    pub const MC_TSM_DEBUG_BCNT3: u32 = 0x6;
    pub const MC_TSM_DEBUG_BCNT4: u32 = 0x7;
    pub const MC_TSM_DEBUG_BCNT5: u32 = 0x8;
    pub const MC_TSM_DEBUG_BCNT6: u32 = 0x9;
    pub const MC_TSM_DEBUG_BCNT7: u32 = 0xa;
    pub const MC_TSM_DEBUG_BCNT8: u32 = 0xb;
    pub const MC_TSM_DEBUG_BCNT9: u32 = 0xc;
    pub const MC_TSM_DEBUG_BKPT: u32 = 0x13;
    pub const MC_TSM_DEBUG_FLAG: u32 = 0x1;
    pub const MC_TSM_DEBUG_GCNT: u32 = 0x0;
    pub const MC_TSM_DEBUG_MISC: u32 = 0x2;
    pub const MC_TSM_DEBUG_ST01: u32 = 0x10;
    pub const MC_TSM_DEBUG_ST23: u32 = 0x11;
    pub const MC_TSM_DEBUG_ST45: u32 = 0x12;
}

/// Campos por registro (`REG__CAMPO_MASK` / `__SHIFT` en Linux).
pub mod fields {
    use super::Field;
    pub mod ATC_ATS_CNTL {
        use super::Field;
        pub const CREDITS_ATS_RPB: Field = Field::new(0x3f00, 8);
        pub const DEBUG_ECO: Field = Field::new(0xf0000, 16);
        pub const DISABLE_ATC: Field = Field::new(0x1, 0);
        pub const DISABLE_PASID: Field = Field::new(0x4, 2);
        pub const DISABLE_PRI: Field = Field::new(0x2, 1);
    }
    pub mod ATC_ATS_DEBUG {
        use super::Field;
        pub const ADDRESS_TRANSLATION_REQUEST_WRITE_PERMS: Field = Field::new(0x4, 2);
        pub const DEBUG_BUS_SELECT: Field = Field::new(0x20000, 17);
        pub const DISABLE_INVALIDATE_PER_DOMAIN: Field = Field::new(0x40000, 18);
        pub const DISABLE_INVALIDATION_ON_WORLD_SWITCH: Field = Field::new(0x100000, 20);
        pub const DISABLE_VMID0_PASID_MAPPING: Field = Field::new(0x80000, 19);
        pub const DISALLOW_ERR_TO_DONE: Field = Field::new(0x4000, 14);
        pub const ENABLE_INVALIDATION_ON_VIRTUALIZATION_ENTRY_AND_EXIT: Field = Field::new(0x200000, 21);
        pub const EXE_BIT: Field = Field::new(0x80, 7);
        pub const IDENT_RETURN: Field = Field::new(0x2, 1);
        pub const IGNORE_FED: Field = Field::new(0x8000, 15);
        pub const INVALIDATE_ALL: Field = Field::new(0x1, 0);
        pub const INVALIDATION_REQUESTS_DISALLOWED_WHEN_ATC_IS_DISABLED: Field = Field::new(0x10000, 16);
        pub const NUM_REQUESTS_AT_ERR: Field = Field::new(0x3c00, 10);
        pub const PAGE_REQUESTS_USE_RELAXED_ORDERING: Field = Field::new(0x20, 5);
        pub const PAGE_REQUEST_PERMS: Field = Field::new(0x100, 8);
        pub const PRIV_BIT: Field = Field::new(0x40, 6);
        pub const UNTRANSLATED_ONLY_REQUESTS_CARRY_SIZE: Field = Field::new(0x200, 9);
    }
    pub mod ATC_ATS_DEFAULT_PAGE_CNTL {
        use super::Field;
        pub const SEND_DEFAULT_PAGE: Field = Field::new(0x1, 0);
    }
    pub mod ATC_ATS_DEFAULT_PAGE_LOW {
        use super::Field;
        pub const DEFAULT_PAGE: Field = Field::new(0xfffffff, 0);
    }
    pub mod ATC_ATS_FAULT_CNTL {
        use super::Field;
        pub const FAULT_CRASH_TABLE: Field = Field::new(0x1ff00000, 20);
        pub const FAULT_INTERRUPT_TABLE: Field = Field::new(0x7fc00, 10);
        pub const FAULT_REGISTER_LOG: Field = Field::new(0x1ff, 0);
    }
    pub mod ATC_ATS_FAULT_DEBUG {
        use super::Field;
        pub const ALLOW_SUBSEQUENT_FAULT_STATUS_ADDR_UPDATES: Field = Field::new(0x100, 8);
        pub const CLEAR_FAULT_STATUS_ADDR: Field = Field::new(0x10000, 16);
        pub const CREDITS_ATS_IH: Field = Field::new(0x1f, 0);
    }
    pub mod ATC_ATS_FAULT_STATUS_ADDR {
        use super::Field;
        pub const PAGE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod ATC_ATS_FAULT_STATUS_INFO {
        use super::Field;
        pub const EXTRA_INFO: Field = Field::new(0x8000, 15);
        pub const EXTRA_INFO2: Field = Field::new(0x10000, 16);
        pub const FAULT_TYPE: Field = Field::new(0x1ff, 0);
        pub const INVALIDATION: Field = Field::new(0x20000, 17);
        pub const PAGE_ADDR_HIGH: Field = Field::new(0xf000000, 24);
        pub const PAGE_REQUEST: Field = Field::new(0x40000, 18);
        pub const STATUS: Field = Field::new(0xf80000, 19);
        pub const VMID: Field = Field::new(0x7c00, 10);
    }
    pub mod ATC_ATS_FAULT_STATUS_INFO2 {
        use super::Field;
        pub const L1_ID: Field = Field::new(0x1fe00, 9);
        pub const VF: Field = Field::new(0x1, 0);
        pub const VFID: Field = Field::new(0x3e, 1);
    }
    pub mod ATC_ATS_SMU_STATUS {
        use super::Field;
        pub const VDDGFX_POWERED_DOWN: Field = Field::new(0x1, 0);
    }
    pub mod ATC_ATS_STATUS {
        use super::Field;
        pub const BUSY: Field = Field::new(0x1, 0);
        pub const CRASHED: Field = Field::new(0x2, 1);
        pub const DEADLOCK_DETECTION: Field = Field::new(0x4, 2);
    }
    pub mod ATC_ATS_VMID_STATUS {
        use super::Field;
        pub const VMID0_OUTSTANDING: Field = Field::new(0x1, 0);
        pub const VMID10_OUTSTANDING: Field = Field::new(0x400, 10);
        pub const VMID11_OUTSTANDING: Field = Field::new(0x800, 11);
        pub const VMID12_OUTSTANDING: Field = Field::new(0x1000, 12);
        pub const VMID13_OUTSTANDING: Field = Field::new(0x2000, 13);
        pub const VMID14_OUTSTANDING: Field = Field::new(0x4000, 14);
        pub const VMID15_OUTSTANDING: Field = Field::new(0x8000, 15);
        pub const VMID1_OUTSTANDING: Field = Field::new(0x2, 1);
        pub const VMID2_OUTSTANDING: Field = Field::new(0x4, 2);
        pub const VMID3_OUTSTANDING: Field = Field::new(0x8, 3);
        pub const VMID4_OUTSTANDING: Field = Field::new(0x10, 4);
        pub const VMID5_OUTSTANDING: Field = Field::new(0x20, 5);
        pub const VMID6_OUTSTANDING: Field = Field::new(0x40, 6);
        pub const VMID7_OUTSTANDING: Field = Field::new(0x80, 7);
        pub const VMID8_OUTSTANDING: Field = Field::new(0x100, 8);
        pub const VMID9_OUTSTANDING: Field = Field::new(0x200, 9);
    }
    pub mod ATC_L1RD_DEBUG2_TLB {
        use super::Field;
        pub const CAM_INDEX: Field = Field::new(0xf80000, 19);
        pub const CLEAR_CAM_PARITY_ERROR: Field = Field::new(0x40000, 18);
        pub const INJECT_HARD_PARITY_ERROR: Field = Field::new(0x20000, 17);
        pub const INJECT_SOFT_PARITY_ERROR: Field = Field::new(0x10000, 16);
        pub const XNACK_RETRY_MODE: Field = Field::new(0xc000, 14);
        pub const XNACK_RETRY_PERIOD: Field = Field::new(0xfff, 0);
    }
    pub mod ATC_L1RD_DEBUG_TLB {
        use super::Field;
        pub const CREDITS_L1_L2: Field = Field::new(0x3f000, 12);
        pub const CREDITS_L1_RPB: Field = Field::new(0xff00000, 20);
        pub const DEBUG_ECO: Field = Field::new(0x30000000, 28);
        pub const DISABLE_CACHING_FAULT_RETURNS: Field = Field::new(0x80000000, 31);
        pub const DISABLE_FRAGMENTS: Field = Field::new(0x1, 0);
        pub const DISABLE_INVALIDATE_BY_ADDRESS_RANGE: Field = Field::new(0x2, 1);
        pub const EFFECTIVE_CAM_SIZE: Field = Field::new(0xf0, 4);
        pub const EFFECTIVE_WORK_QUEUE_SIZE: Field = Field::new(0x700, 8);
        pub const INVALIDATE_ALL: Field = Field::new(0x40000000, 30);
    }
    pub mod ATC_L1RD_STATUS {
        use super::Field;
        pub const BAD_NEED_ATS: Field = Field::new(0x100, 8);
        pub const BUSY: Field = Field::new(0x1, 0);
        pub const CAM_INDEX: Field = Field::new(0x3e0000, 17);
        pub const CAM_PARITY_ERRORS: Field = Field::new(0x1f000, 12);
        pub const DEADLOCK_DETECTION: Field = Field::new(0x2, 1);
    }
    pub mod ATC_L1WR_DEBUG2_TLB {
        use super::Field;
        pub const CAM_INDEX: Field = Field::new(0xf80000, 19);
        pub const CLEAR_CAM_PARITY_ERROR: Field = Field::new(0x40000, 18);
        pub const INJECT_HARD_PARITY_ERROR: Field = Field::new(0x20000, 17);
        pub const INJECT_SOFT_PARITY_ERROR: Field = Field::new(0x10000, 16);
        pub const XNACK_RETRY_MODE: Field = Field::new(0xc000, 14);
        pub const XNACK_RETRY_PERIOD: Field = Field::new(0xfff, 0);
    }
    pub mod ATC_L1WR_DEBUG_TLB {
        use super::Field;
        pub const CREDITS_L1_L2: Field = Field::new(0x3f000, 12);
        pub const CREDITS_L1_RPB: Field = Field::new(0xff00000, 20);
        pub const DEBUG_ECO: Field = Field::new(0x30000000, 28);
        pub const DISABLE_CACHING_FAULT_RETURNS: Field = Field::new(0x80000000, 31);
        pub const DISABLE_FRAGMENTS: Field = Field::new(0x1, 0);
        pub const DISABLE_INVALIDATE_BY_ADDRESS_RANGE: Field = Field::new(0x2, 1);
        pub const EFFECTIVE_CAM_SIZE: Field = Field::new(0xf0, 4);
        pub const EFFECTIVE_WORK_QUEUE_SIZE: Field = Field::new(0x700, 8);
        pub const INVALIDATE_ALL: Field = Field::new(0x40000000, 30);
    }
    pub mod ATC_L1WR_STATUS {
        use super::Field;
        pub const BAD_NEED_ATS: Field = Field::new(0x100, 8);
        pub const BUSY: Field = Field::new(0x1, 0);
        pub const CAM_INDEX: Field = Field::new(0x3e0000, 17);
        pub const CAM_PARITY_ERRORS: Field = Field::new(0x1f000, 12);
        pub const DEADLOCK_DETECTION: Field = Field::new(0x2, 1);
    }
    pub mod ATC_L1_ADDRESS_OFFSET {
        use super::Field;
        pub const LOGICAL_ADDRESS: Field = Field::new(0xffffffff, 0);
    }
    pub mod ATC_L1_CNTL {
        use super::Field;
        pub const DONT_NEED_ATS_BEHAVIOR: Field = Field::new(0x3, 0);
        pub const NEED_ATS_BEHAVIOR: Field = Field::new(0x4, 2);
        pub const NEED_ATS_SNOOP_DEFAULT: Field = Field::new(0x10, 4);
    }
    pub mod ATC_L2_CACHE_DATA0 {
        use super::Field;
        pub const CACHED_ATTRIBUTES: Field = Field::new(0x1fffffc, 2);
        pub const CACHE_ENTRY_VALID: Field = Field::new(0x2, 1);
        pub const DATA_REGISTER_VALID: Field = Field::new(0x1, 0);
        pub const VIRTUAL_PAGE_ADDRESS_HIGH: Field = Field::new(0x1e000000, 25);
    }
    pub mod ATC_L2_CACHE_DATA1 {
        use super::Field;
        pub const VIRTUAL_PAGE_ADDRESS_LOW: Field = Field::new(0xffffffff, 0);
    }
    pub mod ATC_L2_CACHE_DATA2 {
        use super::Field;
        pub const PHYSICAL_PAGE_ADDRESS_LOW: Field = Field::new(0xfffffff, 0);
    }
    pub mod ATC_L2_CNTL {
        use super::Field;
        pub const NUMBER_OF_TRANSLATION_READS_DEPENDS_ON_ADDR_MOD: Field = Field::new(0x100, 8);
        pub const NUMBER_OF_TRANSLATION_READ_REQUESTS: Field = Field::new(0x3, 0);
        pub const NUMBER_OF_TRANSLATION_WRITES_DEPENDS_ON_ADDR_MOD: Field = Field::new(0x200, 9);
        pub const NUMBER_OF_TRANSLATION_WRITE_REQUESTS: Field = Field::new(0x30, 4);
    }
    pub mod ATC_L2_CNTL2 {
        use super::Field;
        pub const BANK_SELECT: Field = Field::new(0x3f, 0);
        pub const ENABLE_L2_CACHE_LRU_UPDATE_BY_WRITE: Field = Field::new(0x100, 8);
        pub const L2_CACHE_SWAP_TAG_INDEX_LSBS: Field = Field::new(0xe00, 9);
        pub const L2_CACHE_UPDATE_MODE: Field = Field::new(0xc0, 6);
        pub const L2_CACHE_UPDATE_WILDCARD_REFERENCE_VALUE: Field = Field::new(0x1f8000, 15);
        pub const L2_CACHE_VMID_MODE: Field = Field::new(0x7000, 12);
    }
    pub mod ATC_L2_CNTL3 {
        use super::Field;
        pub const DISABLE_CLEAR_CACHE_EVICTION_COUNTER_ON_INVALIDATION: Field = Field::new(0x2000, 13);
        pub const ENABLE_FREE_COUNTER: Field = Field::new(0x80, 7);
        pub const ENABLE_HW_L2_CACHE_ADDRESS_MODES_SWITCHING: Field = Field::new(0x7f, 0);
        pub const L2_CACHE_EVICTION_THRESHOLD: Field = Field::new(0x1f00, 8);
        pub const L2_DELAY_SEND_INVALIDATION_REQUEST: Field = Field::new(0x1c000, 14);
    }
    pub mod ATC_L2_DEBUG {
        use super::Field;
        pub const CACHE_BANK_SELECT: Field = Field::new(0x2000000, 25);
        pub const CACHE_INDEX: Field = Field::new(0xfff00, 8);
        pub const CACHE_INJECT_HARD_PARITY_ERROR: Field = Field::new(0x80000000, 31);
        pub const CACHE_INJECT_SOFT_PARITY_ERROR: Field = Field::new(0x40000000, 30);
        pub const CACHE_READ: Field = Field::new(0x20000000, 29);
        pub const CACHE_SELECT: Field = Field::new(0x1000000, 24);
        pub const CACHE_WAY_SELECT: Field = Field::new(0x8000000, 27);
        pub const CREDITS_L2_ATS: Field = Field::new(0x3f, 0);
        pub const L2_MEM_SELECT: Field = Field::new(0x80, 7);
    }
    pub mod ATC_L2_DEBUG2 {
        use super::Field;
        pub const CACHE_PARITY_ERROR_INTERRUPT_THRESHOLD: Field = Field::new(0x7f800000, 23);
        pub const CLEAR_PARITY_ERROR_INFO: Field = Field::new(0x80000000, 31);
        pub const DEBUG_BUS_SELECT: Field = Field::new(0x18000, 15);
        pub const DEBUG_ECO: Field = Field::new(0x60000, 17);
        pub const DISABLE_2M_CACHE: Field = Field::new(0x400, 10);
        pub const DISABLE_CACHING_FAULT_RETURNS: Field = Field::new(0x4000, 14);
        pub const DISABLE_CACHING_SPECULATIVE_RETURNS: Field = Field::new(0x800, 11);
        pub const EFFECTIVE_2M_CACHE_SIZE: Field = Field::new(0x780000, 19);
        pub const EFFECTIVE_CACHE_SIZE: Field = Field::new(0x1f, 0);
        pub const EFFECTIVE_WORK_QUEUE_SIZE: Field = Field::new(0xe0, 5);
        pub const FORCE_CACHE_MISS: Field = Field::new(0x100, 8);
        pub const INVALIDATE_ALL: Field = Field::new(0x200, 9);
    }
    pub mod ATC_L2_STATUS {
        use super::Field;
        pub const BUSY: Field = Field::new(0x1, 0);
        pub const PARITY_ERROR_INFO: Field = Field::new(0x3ffffffe, 1);
    }
    pub mod ATC_L2_STATUS2 {
        use super::Field;
        pub const CACHE_ADDRESS_MODE: Field = Field::new(0x7, 0);
        pub const PARITY_ERROR_INFO: Field = Field::new(0x7f8, 3);
    }
    pub mod ATC_MISC_CG {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x40000, 18);
        pub const MEM_LS_ENABLE: Field = Field::new(0x80000, 19);
        pub const OFFDLY: Field = Field::new(0xfc0, 6);
    }
    pub mod ATC_PERFCOUNTER0_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod ATC_PERFCOUNTER1_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod ATC_PERFCOUNTER2_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod ATC_PERFCOUNTER3_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod ATC_PERFCOUNTER_HI {
        use super::Field;
        pub const COMPARE_VALUE: Field = Field::new(0xffff0000, 16);
        pub const COUNTER_HI: Field = Field::new(0xffff, 0);
    }
    pub mod ATC_PERFCOUNTER_LO {
        use super::Field;
        pub const COUNTER_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod ATC_PERFCOUNTER_RSLT_CNTL {
        use super::Field;
        pub const CLEAR_ALL: Field = Field::new(0x2000000, 25);
        pub const ENABLE_ANY: Field = Field::new(0x1000000, 24);
        pub const PERF_COUNTER_SELECT: Field = Field::new(0xf, 0);
        pub const START_TRIGGER: Field = Field::new(0xff00, 8);
        pub const STOP_ALL_ON_SATURATE: Field = Field::new(0x4000000, 26);
        pub const STOP_TRIGGER: Field = Field::new(0xff0000, 16);
    }
    pub mod ATC_VMID0_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID10_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID11_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID12_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID13_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID14_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID15_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID1_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID2_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID3_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID4_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID5_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID6_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID7_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID8_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID9_PASID_MAPPING {
        use super::Field;
        pub const NO_INVALIDATION: Field = Field::new(0x40000000, 30);
        pub const PASID: Field = Field::new(0xffff, 0);
        pub const VALID: Field = Field::new(0x80000000, 31);
    }
    pub mod ATC_VMID_PASID_MAPPING_UPDATE_STATUS {
        use super::Field;
        pub const VMID0_REMAPPING_FINISHED: Field = Field::new(0x1, 0);
        pub const VMID10_REMAPPING_FINISHED: Field = Field::new(0x400, 10);
        pub const VMID11_REMAPPING_FINISHED: Field = Field::new(0x800, 11);
        pub const VMID12_REMAPPING_FINISHED: Field = Field::new(0x1000, 12);
        pub const VMID13_REMAPPING_FINISHED: Field = Field::new(0x2000, 13);
        pub const VMID14_REMAPPING_FINISHED: Field = Field::new(0x4000, 14);
        pub const VMID15_REMAPPING_FINISHED: Field = Field::new(0x8000, 15);
        pub const VMID1_REMAPPING_FINISHED: Field = Field::new(0x2, 1);
        pub const VMID2_REMAPPING_FINISHED: Field = Field::new(0x4, 2);
        pub const VMID3_REMAPPING_FINISHED: Field = Field::new(0x8, 3);
        pub const VMID4_REMAPPING_FINISHED: Field = Field::new(0x10, 4);
        pub const VMID5_REMAPPING_FINISHED: Field = Field::new(0x20, 5);
        pub const VMID6_REMAPPING_FINISHED: Field = Field::new(0x40, 6);
        pub const VMID7_REMAPPING_FINISHED: Field = Field::new(0x80, 7);
        pub const VMID8_REMAPPING_FINISHED: Field = Field::new(0x100, 8);
        pub const VMID9_REMAPPING_FINISHED: Field = Field::new(0x200, 9);
    }
    pub mod ATC_VM_APERTURE0_CNTL {
        use super::Field;
        pub const ATS_ACCESS_MODE: Field = Field::new(0x3, 0);
    }
    pub mod ATC_VM_APERTURE0_CNTL2 {
        use super::Field;
        pub const VMIDS_USING_RANGE: Field = Field::new(0xffff, 0);
    }
    pub mod ATC_VM_APERTURE0_HIGH_ADDR {
        use super::Field;
        pub const VIRTUAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod ATC_VM_APERTURE0_LOW_ADDR {
        use super::Field;
        pub const VIRTUAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod ATC_VM_APERTURE1_CNTL {
        use super::Field;
        pub const ATS_ACCESS_MODE: Field = Field::new(0x3, 0);
    }
    pub mod ATC_VM_APERTURE1_CNTL2 {
        use super::Field;
        pub const VMIDS_USING_RANGE: Field = Field::new(0xffff, 0);
    }
    pub mod ATC_VM_APERTURE1_HIGH_ADDR {
        use super::Field;
        pub const VIRTUAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod ATC_VM_APERTURE1_LOW_ADDR {
        use super::Field;
        pub const VIRTUAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod CC_MC_MAX_CHANNEL {
        use super::Field;
        pub const NOOFCHAN: Field = Field::new(0x1e, 1);
    }
    pub mod CHUB_ATC_PERFCOUNTER0_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod CHUB_ATC_PERFCOUNTER1_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod CHUB_ATC_PERFCOUNTER_HI {
        use super::Field;
        pub const COMPARE_VALUE: Field = Field::new(0xffff0000, 16);
        pub const COUNTER_HI: Field = Field::new(0xffff, 0);
    }
    pub mod CHUB_ATC_PERFCOUNTER_LO {
        use super::Field;
        pub const COUNTER_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod CHUB_ATC_PERFCOUNTER_RSLT_CNTL {
        use super::Field;
        pub const CLEAR_ALL: Field = Field::new(0x2000000, 25);
        pub const ENABLE_ANY: Field = Field::new(0x1000000, 24);
        pub const PERF_COUNTER_SELECT: Field = Field::new(0xf, 0);
        pub const START_TRIGGER: Field = Field::new(0xff00, 8);
        pub const STOP_ALL_ON_SATURATE: Field = Field::new(0x4000000, 26);
        pub const STOP_TRIGGER: Field = Field::new(0xff0000, 16);
    }
    pub mod DLL_CNTL {
        use super::Field;
        pub const DLL_LOCK_TIME: Field = Field::new(0x3ff000, 12);
        pub const DLL_RESET_TIME: Field = Field::new(0x3ff, 0);
        pub const MRDCK0_BYPASS: Field = Field::new(0x1000000, 24);
        pub const MRDCK1_BYPASS: Field = Field::new(0x2000000, 25);
        pub const PWR2_MODE: Field = Field::new(0x4000000, 26);
    }
    pub mod GMCON_DEBUG {
        use super::Field;
        pub const GFX_CLEAR: Field = Field::new(0x2, 1);
        pub const GFX_STALL: Field = Field::new(0x1, 0);
        pub const GMCON_DEBUG_RESERVED0: Field = Field::new(0x4, 2);
        pub const MISC_FLAGS: Field = Field::new(0xffffff00, 8);
        pub const SR_COMMIT_STATE: Field = Field::new(0x8, 3);
        pub const STCTRL_ST: Field = Field::new(0xf0, 4);
    }
    pub mod GMCON_LPT_TARGET {
        use super::Field;
        pub const STCTRL_LPT_TARGET: Field = Field::new(0xffffffff, 0);
    }
    pub mod GMCON_MASK {
        use super::Field;
        pub const STCTRL_BUSY_MASK_ACP_RD: Field = Field::new(0x1, 0);
        pub const STCTRL_BUSY_MASK_ACP_WR: Field = Field::new(0x2, 1);
        pub const STCTRL_BUSY_MASK_VCE_RD: Field = Field::new(0x4, 2);
        pub const STCTRL_BUSY_MASK_VCE_WR: Field = Field::new(0x8, 3);
        pub const STCTRL_SR_HANDSHAKE_MASK: Field = Field::new(0xff0, 4);
    }
    pub mod GMCON_MISC {
        use super::Field;
        pub const ALLOW_DEEP_SLEEP_MODE: Field = Field::new(0x70000000, 28);
        pub const CRITICAL_REGS_LOCK: Field = Field::new(0x8000000, 27);
        pub const RENG_EXECUTE_NOW_MODE: Field = Field::new(0x400, 10);
        pub const RENG_EXECUTE_ON_REG_UPDATE: Field = Field::new(0x800, 11);
        pub const RENG_SRBM_CREDITS_MCD: Field = Field::new(0xf000, 12);
        pub const STCTRL_DISABLE_ALLOW_SR: Field = Field::new(0x2000000, 25);
        pub const STCTRL_DISABLE_GMC_OFFLINE: Field = Field::new(0x4000000, 26);
        pub const STCTRL_FORCE_ALLOW_SR: Field = Field::new(0x80000000, 31);
        pub const STCTRL_GMC_IDLE_THRESHOLD: Field = Field::new(0x60000, 17);
        pub const STCTRL_IGNORE_ALLOW_STOP: Field = Field::new(0x400000, 22);
        pub const STCTRL_IGNORE_PRE_SR: Field = Field::new(0x200000, 21);
        pub const STCTRL_IGNORE_PROTECTION_FAULT: Field = Field::new(0x1000000, 24);
        pub const STCTRL_IGNORE_SR_COMMIT: Field = Field::new(0x800000, 23);
        pub const STCTRL_SRBM_IDLE_THRESHOLD: Field = Field::new(0x180000, 19);
        pub const STCTRL_STUTTER_EN: Field = Field::new(0x10000, 16);
    }
    pub mod GMCON_MISC2 {
        use super::Field;
        pub const GMCON_MISC2_RESERVED0: Field = Field::new(0x3f, 0);
        pub const GMCON_MISC2_RESERVED1: Field = Field::new(0x1ffe0000, 17);
        pub const RENG_SR_HOLD_THRESHOLD: Field = Field::new(0x1f800, 11);
        pub const STCTRL_EXTEND_GMC_OFFLINE: Field = Field::new(0x40000000, 30);
        pub const STCTRL_IGNORE_ARB_BUSY: Field = Field::new(0x20000000, 29);
        pub const STCTRL_NONDISP_IDLE_THRESHOLD: Field = Field::new(0x7c0, 6);
        pub const STCTRL_TIMER_PULSE_OVERRIDE: Field = Field::new(0x80000000, 31);
    }
    pub mod GMCON_MISC3 {
        use super::Field;
        pub const RENG_DISABLE_MCC: Field = Field::new(0xff, 0);
        pub const RENG_DISABLE_MCD: Field = Field::new(0xff00, 8);
        pub const RENG_MEM_LS_ENABLE: Field = Field::new(0x20000000, 29);
        pub const STCTRL_EXCLUDE_NONMEM_CLIENTS: Field = Field::new(0x40000000, 30);
        pub const STCTRL_FORCE_PGFSM_CMD_DONE: Field = Field::new(0xfff0000, 16);
        pub const STCTRL_IGNORE_ALLOW_STUTTER: Field = Field::new(0x10000000, 28);
    }
    pub mod GMCON_PERF_MON_CNTL0 {
        use super::Field;
        pub const ALLOW_WRAP: Field = Field::new(0x10000000, 28);
        pub const START_MODE: Field = Field::new(0x3000000, 24);
        pub const START_THRESH: Field = Field::new(0xfff, 0);
        pub const START_TRIG_ID_EXT: Field = Field::new(0x40000000, 30);
        pub const STOP_MODE: Field = Field::new(0xc000000, 26);
        pub const STOP_THRESH: Field = Field::new(0xfff000, 12);
        pub const STOP_TRIG_ID_EXT: Field = Field::new(0x80000000, 31);
        pub const THRESH_CNTR_ID_EXT: Field = Field::new(0x20000000, 29);
    }
    pub mod GMCON_PERF_MON_CNTL1 {
        use super::Field;
        pub const MON0_ID: Field = Field::new(0x1fc0000, 18);
        pub const MON1_ID: Field = Field::new(0xfe000000, 25);
        pub const START_TRIG_ID: Field = Field::new(0xfc0, 6);
        pub const STOP_TRIG_ID: Field = Field::new(0x3f000, 12);
        pub const THRESH_CNTR_ID: Field = Field::new(0x3f, 0);
    }
    pub mod GMCON_PERF_MON_RSLT0 {
        use super::Field;
        pub const COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod GMCON_PERF_MON_RSLT1 {
        use super::Field;
        pub const COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod GMCON_PGFSM_CONFIG {
        use super::Field;
        pub const FSM_ADDR: Field = Field::new(0xff, 0);
        pub const P1_SELECT: Field = Field::new(0x400, 10);
        pub const P2_SELECT: Field = Field::new(0x800, 11);
        pub const POWER_DOWN: Field = Field::new(0x100, 8);
        pub const POWER_UP: Field = Field::new(0x200, 9);
        pub const READ: Field = Field::new(0x2000, 13);
        pub const REG_ADDR: Field = Field::new(0xf0000000, 28);
        pub const RSRVD: Field = Field::new(0x7ffc000, 14);
        pub const SRBM_OVERRIDE: Field = Field::new(0x8000000, 27);
        pub const WRITE: Field = Field::new(0x1000, 12);
    }
    pub mod GMCON_PGFSM_READ {
        use super::Field;
        pub const PGFSM_SELECT: Field = Field::new(0xf000000, 24);
        pub const READ_VALUE: Field = Field::new(0xffffff, 0);
        pub const SERDES_MASTER_BUSY: Field = Field::new(0x10000000, 28);
    }
    pub mod GMCON_PGFSM_WRITE {
        use super::Field;
        pub const WRITE_VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod GMCON_RENG_EXECUTE {
        use super::Field;
        pub const RENG_EXECUTE_DSP_END_PTR: Field = Field::new(0x3ff000, 12);
        pub const RENG_EXECUTE_END_PTR: Field = Field::new(0xffc00000, 22);
        pub const RENG_EXECUTE_NOW: Field = Field::new(0x2, 1);
        pub const RENG_EXECUTE_NOW_START_PTR: Field = Field::new(0xffc, 2);
        pub const RENG_EXECUTE_ON_PWR_UP: Field = Field::new(0x1, 0);
    }
    pub mod GMCON_RENG_RAM_DATA {
        use super::Field;
        pub const RENG_RAM_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod GMCON_RENG_RAM_INDEX {
        use super::Field;
        pub const RENG_RAM_INDEX: Field = Field::new(0x3ff, 0);
    }
    pub mod GMCON_STCTRL_REGISTER_SAVE_EXCL_SET0 {
        use super::Field;
        pub const STCTRL_REGISTER_SAVE_EXCL0: Field = Field::new(0xffff, 0);
        pub const STCTRL_REGISTER_SAVE_EXCL1: Field = Field::new(0xffff0000, 16);
    }
    pub mod GMCON_STCTRL_REGISTER_SAVE_EXCL_SET1 {
        use super::Field;
        pub const STCTRL_REGISTER_SAVE_EXCL2: Field = Field::new(0xffff, 0);
        pub const STCTRL_REGISTER_SAVE_EXCL3: Field = Field::new(0xffff0000, 16);
    }
    pub mod GMCON_STCTRL_REGISTER_SAVE_RANGE0 {
        use super::Field;
        pub const STCTRL_REGISTER_SAVE_BASE0: Field = Field::new(0xffff, 0);
        pub const STCTRL_REGISTER_SAVE_LIMIT0: Field = Field::new(0xffff0000, 16);
    }
    pub mod GMCON_STCTRL_REGISTER_SAVE_RANGE1 {
        use super::Field;
        pub const STCTRL_REGISTER_SAVE_BASE1: Field = Field::new(0xffff, 0);
        pub const STCTRL_REGISTER_SAVE_LIMIT1: Field = Field::new(0xffff0000, 16);
    }
    pub mod GMCON_STCTRL_REGISTER_SAVE_RANGE2 {
        use super::Field;
        pub const STCTRL_REGISTER_SAVE_BASE2: Field = Field::new(0xffff, 0);
        pub const STCTRL_REGISTER_SAVE_LIMIT2: Field = Field::new(0xffff0000, 16);
    }
    pub mod MCIF_WB_ARBITRATION_CONTROL {
        use super::Field;
        pub const MCIF_WB_CLIENT_ARBITRATION_SLICE: Field = Field::new(0x3, 0);
        pub const MCIF_WB_TIME_PER_PIXEL: Field = Field::new(0xfc000000, 26);
    }
    pub mod MCIF_WB_BUFMGR_CUR_LINE_R {
        use super::Field;
        pub const MCIF_WB_BUFMGR_CUR_LINE_R: Field = Field::new(0x1fff, 0);
    }
    pub mod MCIF_WB_BUFMGR_STATUS {
        use super::Field;
        pub const MCIF_WB_BUFMGR_BUFTAG: Field = Field::new(0xf00, 8);
        pub const MCIF_WB_BUFMGR_CUR_BUF: Field = Field::new(0x70, 4);
        pub const MCIF_WB_BUFMGR_CUR_LINE_L: Field = Field::new(0x1fff000, 12);
        pub const MCIF_WB_BUFMGR_NEXT_BUF: Field = Field::new(0x70000000, 28);
        pub const MCIF_WB_BUFMGR_SW_INT_STATUS: Field = Field::new(0x2, 1);
        pub const MCIF_WB_BUFMGR_VCE_INT_STATUS: Field = Field::new(0x1, 0);
        pub const MCIF_WB_BUF_DUALSIZE_STATUS: Field = Field::new(0x80, 7);
    }
    pub mod MCIF_WB_BUFMGR_SW_CONTROL {
        use super::Field;
        pub const MCIF_WB_BUFMGR_ENABLE: Field = Field::new(0x1, 0);
        pub const MCIF_WB_BUFMGR_SW_INT_ACK: Field = Field::new(0x20, 5);
        pub const MCIF_WB_BUFMGR_SW_INT_EN: Field = Field::new(0x10, 4);
        pub const MCIF_WB_BUFMGR_SW_LOCK: Field = Field::new(0xf00, 8);
        pub const MCIF_WB_BUFMGR_SW_SLICE_INT_EN: Field = Field::new(0x40, 6);
        pub const MCIF_WB_BUF_DUALSIZE_REQ: Field = Field::new(0x2, 1);
        pub const MCIF_WB_P_VMID: Field = Field::new(0xf0000, 16);
    }
    pub mod MCIF_WB_BUFMGR_VCE_CONTROL {
        use super::Field;
        pub const MCIF_WB_BUFMGR_SLICE_SIZE: Field = Field::new(0x1fff0000, 16);
        pub const MCIF_WB_BUFMGR_VCE_INT_ACK: Field = Field::new(0x20, 5);
        pub const MCIF_WB_BUFMGR_VCE_INT_EN: Field = Field::new(0x10, 4);
        pub const MCIF_WB_BUFMGR_VCE_LOCK: Field = Field::new(0xf00, 8);
        pub const MCIF_WB_BUFMGR_VCE_LOCK_IGNORE: Field = Field::new(0x1, 0);
        pub const MCIF_WB_BUFMGR_VCE_SLICE_INT_EN: Field = Field::new(0x40, 6);
    }
    pub mod MCIF_WB_BUF_1_ADDR_C {
        use super::Field;
        pub const MCIF_WB_BUF_1_ADDR_C: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCIF_WB_BUF_1_ADDR_C_OFFSET {
        use super::Field;
        pub const MCIF_WB_BUF_1_ADDR_C_OFFSET: Field = Field::new(0x3ffff, 0);
    }
    pub mod MCIF_WB_BUF_1_ADDR_Y {
        use super::Field;
        pub const MCIF_WB_BUF_1_ADDR_Y: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCIF_WB_BUF_1_ADDR_Y_OFFSET {
        use super::Field;
        pub const MCIF_WB_BUF_1_ADDR_Y_OFFSET: Field = Field::new(0x3ffff, 0);
    }
    pub mod MCIF_WB_BUF_1_STATUS {
        use super::Field;
        pub const MCIF_WB_BUF_1_ACTIVE: Field = Field::new(0x1, 0);
        pub const MCIF_WB_BUF_1_BUFTAG: Field = Field::new(0xf00, 8);
        pub const MCIF_WB_BUF_1_CUR_LINE_L: Field = Field::new(0x1fff0000, 16);
        pub const MCIF_WB_BUF_1_DISABLE: Field = Field::new(0x10, 4);
        pub const MCIF_WB_BUF_1_FIELD: Field = Field::new(0x8000, 15);
        pub const MCIF_WB_BUF_1_FRAME_LENGTH_ERROR: Field = Field::new(0x80000000, 31);
        pub const MCIF_WB_BUF_1_LONG_LINE_ERROR: Field = Field::new(0x20000000, 29);
        pub const MCIF_WB_BUF_1_MODE: Field = Field::new(0xe0, 5);
        pub const MCIF_WB_BUF_1_NXT_BUF: Field = Field::new(0x7000, 12);
        pub const MCIF_WB_BUF_1_OVERFLOW: Field = Field::new(0x8, 3);
        pub const MCIF_WB_BUF_1_SHORT_LINE_ERROR: Field = Field::new(0x40000000, 30);
        pub const MCIF_WB_BUF_1_SW_LOCKED: Field = Field::new(0x2, 1);
        pub const MCIF_WB_BUF_1_VCE_LOCKED: Field = Field::new(0x4, 2);
    }
    pub mod MCIF_WB_BUF_1_STATUS2 {
        use super::Field;
        pub const MCIF_WB_BUF_1_COLOR_DEPTH: Field = Field::new(0x4000, 14);
        pub const MCIF_WB_BUF_1_CUR_LINE_R: Field = Field::new(0x1fff, 0);
        pub const MCIF_WB_BUF_1_NEW_CONTENT: Field = Field::new(0x2000, 13);
    }
    pub mod MCIF_WB_BUF_2_ADDR_C {
        use super::Field;
        pub const MCIF_WB_BUF_2_ADDR_C: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCIF_WB_BUF_2_ADDR_C_OFFSET {
        use super::Field;
        pub const MCIF_WB_BUF_2_ADDR_C_OFFSET: Field = Field::new(0x3ffff, 0);
    }
    pub mod MCIF_WB_BUF_2_ADDR_Y {
        use super::Field;
        pub const MCIF_WB_BUF_2_ADDR_Y: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCIF_WB_BUF_2_ADDR_Y_OFFSET {
        use super::Field;
        pub const MCIF_WB_BUF_2_ADDR_Y_OFFSET: Field = Field::new(0x3ffff, 0);
    }
    pub mod MCIF_WB_BUF_2_STATUS {
        use super::Field;
        pub const MCIF_WB_BUF_2_ACTIVE: Field = Field::new(0x1, 0);
        pub const MCIF_WB_BUF_2_BUFTAG: Field = Field::new(0xf00, 8);
        pub const MCIF_WB_BUF_2_CUR_LINE_L: Field = Field::new(0x1fff0000, 16);
        pub const MCIF_WB_BUF_2_DISABLE: Field = Field::new(0x10, 4);
        pub const MCIF_WB_BUF_2_FIELD: Field = Field::new(0x8000, 15);
        pub const MCIF_WB_BUF_2_FRAME_LENGTH_ERROR: Field = Field::new(0x80000000, 31);
        pub const MCIF_WB_BUF_2_LONG_LINE_ERROR: Field = Field::new(0x20000000, 29);
        pub const MCIF_WB_BUF_2_MODE: Field = Field::new(0xe0, 5);
        pub const MCIF_WB_BUF_2_NXT_BUF: Field = Field::new(0x7000, 12);
        pub const MCIF_WB_BUF_2_OVERFLOW: Field = Field::new(0x8, 3);
        pub const MCIF_WB_BUF_2_SHORT_LINE_ERROR: Field = Field::new(0x40000000, 30);
        pub const MCIF_WB_BUF_2_SW_LOCKED: Field = Field::new(0x2, 1);
        pub const MCIF_WB_BUF_2_VCE_LOCKED: Field = Field::new(0x4, 2);
    }
    pub mod MCIF_WB_BUF_2_STATUS2 {
        use super::Field;
        pub const MCIF_WB_BUF_2_COLOR_DEPTH: Field = Field::new(0x4000, 14);
        pub const MCIF_WB_BUF_2_CUR_LINE_R: Field = Field::new(0x1fff, 0);
        pub const MCIF_WB_BUF_2_NEW_CONTENT: Field = Field::new(0x2000, 13);
    }
    pub mod MCIF_WB_BUF_3_ADDR_C {
        use super::Field;
        pub const MCIF_WB_BUF_3_ADDR_C: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCIF_WB_BUF_3_ADDR_C_OFFSET {
        use super::Field;
        pub const MCIF_WB_BUF_3_ADDR_C_OFFSET: Field = Field::new(0x3ffff, 0);
    }
    pub mod MCIF_WB_BUF_3_ADDR_Y {
        use super::Field;
        pub const MCIF_WB_BUF_3_ADDR_Y: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCIF_WB_BUF_3_ADDR_Y_OFFSET {
        use super::Field;
        pub const MCIF_WB_BUF_3_ADDR_Y_OFFSET: Field = Field::new(0x3ffff, 0);
    }
    pub mod MCIF_WB_BUF_3_STATUS {
        use super::Field;
        pub const MCIF_WB_BUF_3_ACTIVE: Field = Field::new(0x1, 0);
        pub const MCIF_WB_BUF_3_BUFTAG: Field = Field::new(0xf00, 8);
        pub const MCIF_WB_BUF_3_CUR_LINE_L: Field = Field::new(0x1fff0000, 16);
        pub const MCIF_WB_BUF_3_DISABLE: Field = Field::new(0x10, 4);
        pub const MCIF_WB_BUF_3_FIELD: Field = Field::new(0x8000, 15);
        pub const MCIF_WB_BUF_3_FRAME_LENGTH_ERROR: Field = Field::new(0x80000000, 31);
        pub const MCIF_WB_BUF_3_LONG_LINE_ERROR: Field = Field::new(0x20000000, 29);
        pub const MCIF_WB_BUF_3_MODE: Field = Field::new(0xe0, 5);
        pub const MCIF_WB_BUF_3_NXT_BUF: Field = Field::new(0x7000, 12);
        pub const MCIF_WB_BUF_3_OVERFLOW: Field = Field::new(0x8, 3);
        pub const MCIF_WB_BUF_3_SHORT_LINE_ERROR: Field = Field::new(0x40000000, 30);
        pub const MCIF_WB_BUF_3_SW_LOCKED: Field = Field::new(0x2, 1);
        pub const MCIF_WB_BUF_3_VCE_LOCKED: Field = Field::new(0x4, 2);
    }
    pub mod MCIF_WB_BUF_3_STATUS2 {
        use super::Field;
        pub const MCIF_WB_BUF_3_COLOR_DEPTH: Field = Field::new(0x4000, 14);
        pub const MCIF_WB_BUF_3_CUR_LINE_R: Field = Field::new(0x1fff, 0);
        pub const MCIF_WB_BUF_3_NEW_CONTENT: Field = Field::new(0x2000, 13);
    }
    pub mod MCIF_WB_BUF_4_ADDR_C {
        use super::Field;
        pub const MCIF_WB_BUF_4_ADDR_C: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCIF_WB_BUF_4_ADDR_C_OFFSET {
        use super::Field;
        pub const MCIF_WB_BUF_4_ADDR_C_OFFSET: Field = Field::new(0x3ffff, 0);
    }
    pub mod MCIF_WB_BUF_4_ADDR_Y {
        use super::Field;
        pub const MCIF_WB_BUF_4_ADDR_Y: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCIF_WB_BUF_4_ADDR_Y_OFFSET {
        use super::Field;
        pub const MCIF_WB_BUF_4_ADDR_Y_OFFSET: Field = Field::new(0x3ffff, 0);
    }
    pub mod MCIF_WB_BUF_4_STATUS {
        use super::Field;
        pub const MCIF_WB_BUF_4_ACTIVE: Field = Field::new(0x1, 0);
        pub const MCIF_WB_BUF_4_BUFTAG: Field = Field::new(0xf00, 8);
        pub const MCIF_WB_BUF_4_CUR_LINE_L: Field = Field::new(0x1fff0000, 16);
        pub const MCIF_WB_BUF_4_DISABLE: Field = Field::new(0x10, 4);
        pub const MCIF_WB_BUF_4_FIELD: Field = Field::new(0x8000, 15);
        pub const MCIF_WB_BUF_4_FRAME_LENGTH_ERROR: Field = Field::new(0x80000000, 31);
        pub const MCIF_WB_BUF_4_LONG_LINE_ERROR: Field = Field::new(0x20000000, 29);
        pub const MCIF_WB_BUF_4_MODE: Field = Field::new(0xe0, 5);
        pub const MCIF_WB_BUF_4_NXT_BUF: Field = Field::new(0x7000, 12);
        pub const MCIF_WB_BUF_4_OVERFLOW: Field = Field::new(0x8, 3);
        pub const MCIF_WB_BUF_4_SHORT_LINE_ERROR: Field = Field::new(0x40000000, 30);
        pub const MCIF_WB_BUF_4_SW_LOCKED: Field = Field::new(0x2, 1);
        pub const MCIF_WB_BUF_4_VCE_LOCKED: Field = Field::new(0x4, 2);
    }
    pub mod MCIF_WB_BUF_4_STATUS2 {
        use super::Field;
        pub const MCIF_WB_BUF_4_COLOR_DEPTH: Field = Field::new(0x4000, 14);
        pub const MCIF_WB_BUF_4_CUR_LINE_R: Field = Field::new(0x1fff, 0);
        pub const MCIF_WB_BUF_4_NEW_CONTENT: Field = Field::new(0x2000, 13);
    }
    pub mod MCIF_WB_BUF_PITCH {
        use super::Field;
        pub const MCIF_WB_BUF_CHROMA_PITCH: Field = Field::new(0xff000000, 24);
        pub const MCIF_WB_BUF_LUMA_PITCH: Field = Field::new(0xff00, 8);
    }
    pub mod MCIF_WB_HVVMID_CONTROL {
        use super::Field;
        pub const MCIF_WB_ALLOWED_VMID_MASK: Field = Field::new(0xffff0000, 16);
        pub const MCIF_WB_DEFAULT_VMID: Field = Field::new(0xf00, 8);
    }
    pub mod MCIF_WB_TEST_DEBUG_DATA {
        use super::Field;
        pub const MCIF_WB_TEST_DEBUG_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCIF_WB_TEST_DEBUG_INDEX {
        use super::Field;
        pub const MCIF_WB_TEST_DEBUG_INDEX: Field = Field::new(0xff, 0);
        pub const MCIF_WB_TEST_DEBUG_WRITE_EN: Field = Field::new(0x100, 8);
    }
    pub mod MCIF_WB_URGENCY_WATERMARK {
        use super::Field;
        pub const MCIF_WB_CLIENT0_URGENCY_WATERMARK: Field = Field::new(0xffff, 0);
        pub const MCIF_WB_CLIENT1_URGENCY_WATERMARK: Field = Field::new(0xffff0000, 16);
    }
    pub mod MCLK_PWRMGT_CNTL {
        use super::Field;
        pub const DLL_READY: Field = Field::new(0x40, 6);
        pub const DLL_READY_READ: Field = Field::new(0x1000000, 24);
        pub const DLL_SPEED: Field = Field::new(0x1f, 0);
        pub const MC_INT_CNTL: Field = Field::new(0x80, 7);
        pub const MRDCK0_PDNB: Field = Field::new(0x100, 8);
        pub const MRDCK0_RESET: Field = Field::new(0x10000, 16);
        pub const MRDCK1_PDNB: Field = Field::new(0x200, 9);
        pub const MRDCK1_RESET: Field = Field::new(0x20000, 17);
    }
    pub mod MC_ARB_ADDR_HASH {
        use super::Field;
        pub const BANK_XOR_ENABLE: Field = Field::new(0xf, 0);
        pub const COL_XOR: Field = Field::new(0xff0, 4);
        pub const ROW_XOR: Field = Field::new(0xffff000, 12);
    }
    pub mod MC_ARB_ADDR_SWIZ0 {
        use super::Field;
        pub const A10: Field = Field::new(0xf00, 8);
        pub const A11: Field = Field::new(0xf000, 12);
        pub const A12: Field = Field::new(0xf0000, 16);
        pub const A13: Field = Field::new(0xf00000, 20);
        pub const A14: Field = Field::new(0xf000000, 24);
        pub const A15: Field = Field::new(0xf0000000, 28);
        pub const A8: Field = Field::new(0xf, 0);
        pub const A9: Field = Field::new(0xf0, 4);
    }
    pub mod MC_ARB_ADDR_SWIZ1 {
        use super::Field;
        pub const A16: Field = Field::new(0xf, 0);
        pub const A17: Field = Field::new(0xf0, 4);
        pub const A18: Field = Field::new(0xf00, 8);
        pub const A19: Field = Field::new(0xf000, 12);
    }
    pub mod MC_ARB_AGE_CNTL {
        use super::Field;
        pub const AGE_LOW_RATE_RD: Field = Field::new(0x70000, 16);
        pub const AGE_LOW_RATE_WR: Field = Field::new(0x380000, 19);
        pub const EXTEND_WEIGHT_RD: Field = Field::new(0x1000000, 24);
        pub const EXTEND_WEIGHT_WR: Field = Field::new(0x2000000, 25);
        pub const RESET_RD_GROUP0: Field = Field::new(0x1, 0);
        pub const RESET_RD_GROUP1: Field = Field::new(0x2, 1);
        pub const RESET_RD_GROUP2: Field = Field::new(0x4, 2);
        pub const RESET_RD_GROUP3: Field = Field::new(0x8, 3);
        pub const RESET_RD_GROUP4: Field = Field::new(0x10, 4);
        pub const RESET_RD_GROUP5: Field = Field::new(0x20, 5);
        pub const RESET_RD_GROUP6: Field = Field::new(0x40, 6);
        pub const RESET_RD_GROUP7: Field = Field::new(0x80, 7);
        pub const RESET_WR_GROUP0: Field = Field::new(0x100, 8);
        pub const RESET_WR_GROUP1: Field = Field::new(0x200, 9);
        pub const RESET_WR_GROUP2: Field = Field::new(0x400, 10);
        pub const RESET_WR_GROUP3: Field = Field::new(0x800, 11);
        pub const RESET_WR_GROUP4: Field = Field::new(0x1000, 12);
        pub const RESET_WR_GROUP5: Field = Field::new(0x2000, 13);
        pub const RESET_WR_GROUP6: Field = Field::new(0x4000, 14);
        pub const RESET_WR_GROUP7: Field = Field::new(0x8000, 15);
        pub const TIMER_STALL_RD: Field = Field::new(0x400000, 22);
        pub const TIMER_STALL_WR: Field = Field::new(0x800000, 23);
    }
    pub mod MC_ARB_AGE_RD {
        use super::Field;
        pub const DIVIDE_GROUP0: Field = Field::new(0x1000000, 24);
        pub const DIVIDE_GROUP1: Field = Field::new(0x2000000, 25);
        pub const DIVIDE_GROUP2: Field = Field::new(0x4000000, 26);
        pub const DIVIDE_GROUP3: Field = Field::new(0x8000000, 27);
        pub const DIVIDE_GROUP4: Field = Field::new(0x10000000, 28);
        pub const DIVIDE_GROUP5: Field = Field::new(0x20000000, 29);
        pub const DIVIDE_GROUP6: Field = Field::new(0x40000000, 30);
        pub const DIVIDE_GROUP7: Field = Field::new(0x80000000, 31);
        pub const ENABLE_GROUP0: Field = Field::new(0x10000, 16);
        pub const ENABLE_GROUP1: Field = Field::new(0x20000, 17);
        pub const ENABLE_GROUP2: Field = Field::new(0x40000, 18);
        pub const ENABLE_GROUP3: Field = Field::new(0x80000, 19);
        pub const ENABLE_GROUP4: Field = Field::new(0x100000, 20);
        pub const ENABLE_GROUP5: Field = Field::new(0x200000, 21);
        pub const ENABLE_GROUP6: Field = Field::new(0x400000, 22);
        pub const ENABLE_GROUP7: Field = Field::new(0x800000, 23);
        pub const RATE_GROUP0: Field = Field::new(0x3, 0);
        pub const RATE_GROUP1: Field = Field::new(0xc, 2);
        pub const RATE_GROUP2: Field = Field::new(0x30, 4);
        pub const RATE_GROUP3: Field = Field::new(0xc0, 6);
        pub const RATE_GROUP4: Field = Field::new(0x300, 8);
        pub const RATE_GROUP5: Field = Field::new(0xc00, 10);
        pub const RATE_GROUP6: Field = Field::new(0x3000, 12);
        pub const RATE_GROUP7: Field = Field::new(0xc000, 14);
    }
    pub mod MC_ARB_AGE_WR {
        use super::Field;
        pub const DIVIDE_GROUP0: Field = Field::new(0x1000000, 24);
        pub const DIVIDE_GROUP1: Field = Field::new(0x2000000, 25);
        pub const DIVIDE_GROUP2: Field = Field::new(0x4000000, 26);
        pub const DIVIDE_GROUP3: Field = Field::new(0x8000000, 27);
        pub const DIVIDE_GROUP4: Field = Field::new(0x10000000, 28);
        pub const DIVIDE_GROUP5: Field = Field::new(0x20000000, 29);
        pub const DIVIDE_GROUP6: Field = Field::new(0x40000000, 30);
        pub const DIVIDE_GROUP7: Field = Field::new(0x80000000, 31);
        pub const ENABLE_GROUP0: Field = Field::new(0x10000, 16);
        pub const ENABLE_GROUP1: Field = Field::new(0x20000, 17);
        pub const ENABLE_GROUP2: Field = Field::new(0x40000, 18);
        pub const ENABLE_GROUP3: Field = Field::new(0x80000, 19);
        pub const ENABLE_GROUP4: Field = Field::new(0x100000, 20);
        pub const ENABLE_GROUP5: Field = Field::new(0x200000, 21);
        pub const ENABLE_GROUP6: Field = Field::new(0x400000, 22);
        pub const ENABLE_GROUP7: Field = Field::new(0x800000, 23);
        pub const RATE_GROUP0: Field = Field::new(0x3, 0);
        pub const RATE_GROUP1: Field = Field::new(0xc, 2);
        pub const RATE_GROUP2: Field = Field::new(0x30, 4);
        pub const RATE_GROUP3: Field = Field::new(0xc0, 6);
        pub const RATE_GROUP4: Field = Field::new(0x300, 8);
        pub const RATE_GROUP5: Field = Field::new(0xc00, 10);
        pub const RATE_GROUP6: Field = Field::new(0x3000, 12);
        pub const RATE_GROUP7: Field = Field::new(0xc000, 14);
    }
    pub mod MC_ARB_ATOMIC {
        use super::Field;
        pub const ATOMIC_RTN_GRP: Field = Field::new(0xff0000, 16);
        pub const OUTSTANDING: Field = Field::new(0xff00, 8);
        pub const SDMA_GRP: Field = Field::new(0x70, 4);
        pub const SDMA_GRP_EN: Field = Field::new(0x80, 7);
        pub const TC_GRP: Field = Field::new(0x7, 0);
        pub const TC_GRP_EN: Field = Field::new(0x8, 3);
    }
    pub mod MC_ARB_BANKMAP {
        use super::Field;
        pub const BANK0: Field = Field::new(0xf, 0);
        pub const BANK1: Field = Field::new(0xf0, 4);
        pub const BANK2: Field = Field::new(0xf00, 8);
        pub const BANK3: Field = Field::new(0xf000, 12);
        pub const RANK: Field = Field::new(0xf0000, 16);
    }
    pub mod MC_ARB_BURST_TIME {
        use super::Field;
        pub const STATE0: Field = Field::new(0x1f, 0);
        pub const STATE1: Field = Field::new(0x3e0, 5);
        pub const TRRDL0: Field = Field::new(0x1f00000, 20);
        pub const TRRDL1: Field = Field::new(0x3e000000, 25);
        pub const TRRDS0: Field = Field::new(0x7c00, 10);
        pub const TRRDS1: Field = Field::new(0xf8000, 15);
    }
    pub mod MC_ARB_BUSY_STATUS {
        use super::Field;
        pub const GECC2_RD0: Field = Field::new(0x100000, 20);
        pub const GECC2_RD1: Field = Field::new(0x200000, 21);
        pub const GECC2_WR0: Field = Field::new(0x400000, 22);
        pub const GECC2_WR1: Field = Field::new(0x800000, 23);
        pub const HM_RD0: Field = Field::new(0x10, 4);
        pub const HM_RD1: Field = Field::new(0x20, 5);
        pub const HM_WR0: Field = Field::new(0x40, 6);
        pub const HM_WR1: Field = Field::new(0x80, 7);
        pub const LM_RD0: Field = Field::new(0x1, 0);
        pub const LM_RD1: Field = Field::new(0x2, 1);
        pub const LM_WR0: Field = Field::new(0x4, 2);
        pub const LM_WR1: Field = Field::new(0x8, 3);
        pub const POP0: Field = Field::new(0x1000, 12);
        pub const POP1: Field = Field::new(0x2000, 13);
        pub const RDRET0: Field = Field::new(0x40000, 18);
        pub const RDRET1: Field = Field::new(0x80000, 19);
        pub const REM_RD0: Field = Field::new(0x10000000, 28);
        pub const REM_RD1: Field = Field::new(0x20000000, 29);
        pub const REM_WR0: Field = Field::new(0x40000000, 30);
        pub const REM_WR1: Field = Field::new(0x80000000, 31);
        pub const REPLAY0: Field = Field::new(0x10000, 16);
        pub const REPLAY1: Field = Field::new(0x20000, 17);
        pub const RTT0: Field = Field::new(0x4000000, 26);
        pub const RTT1: Field = Field::new(0x8000000, 27);
        pub const TAGFIFO0: Field = Field::new(0x4000, 14);
        pub const TAGFIFO1: Field = Field::new(0x8000, 15);
        pub const WDE_RD0: Field = Field::new(0x100, 8);
        pub const WDE_RD1: Field = Field::new(0x200, 9);
        pub const WDE_WR0: Field = Field::new(0x400, 10);
        pub const WDE_WR1: Field = Field::new(0x800, 11);
        pub const WRRET0: Field = Field::new(0x1000000, 24);
        pub const WRRET1: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_ARB_CAC_CNTL {
        use super::Field;
        pub const ALLOW_OVERFLOW: Field = Field::new(0x2000, 13);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const READ_WEIGHT: Field = Field::new(0x7e, 1);
        pub const WRITE_WEIGHT: Field = Field::new(0x1f80, 7);
    }
    pub mod MC_ARB_CG {
        use super::Field;
        pub const CG_ARB_REQ: Field = Field::new(0xff, 0);
        pub const CG_ARB_RESP: Field = Field::new(0xff00, 8);
        pub const RSV_0: Field = Field::new(0xff0000, 16);
        pub const RSV_1: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_DRAM_TIMING {
        use super::Field;
        pub const ACTRD: Field = Field::new(0xff, 0);
        pub const ACTWR: Field = Field::new(0xff00, 8);
        pub const RASMACTRD: Field = Field::new(0xff0000, 16);
        pub const RASMACTWR: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_DRAM_TIMING2 {
        use super::Field;
        pub const BUS_TURN: Field = Field::new(0x1f000000, 24);
        pub const RAS2RAS: Field = Field::new(0xff, 0);
        pub const RP: Field = Field::new(0xff00, 8);
        pub const WRPLUSRP: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_ARB_DRAM_TIMING2_1 {
        use super::Field;
        pub const BUS_TURN: Field = Field::new(0x1f000000, 24);
        pub const RAS2RAS: Field = Field::new(0xff, 0);
        pub const RP: Field = Field::new(0xff00, 8);
        pub const WRPLUSRP: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_ARB_DRAM_TIMING_1 {
        use super::Field;
        pub const ACTRD: Field = Field::new(0xff, 0);
        pub const ACTWR: Field = Field::new(0xff00, 8);
        pub const RASMACTRD: Field = Field::new(0xff0000, 16);
        pub const RASMACTWR: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_FED_CNTL {
        use super::Field;
        pub const DEBUG_RSV: Field = Field::new(0xffffff80, 7);
        pub const KEEP_POISON_IN_PAGE: Field = Field::new(0x10, 4);
        pub const MODE: Field = Field::new(0x3, 0);
        pub const RDRET_PARITY_NACK: Field = Field::new(0x20, 5);
        pub const USE_LEGACY_NACK: Field = Field::new(0x40, 6);
        pub const WR_ERR: Field = Field::new(0xc, 2);
    }
    pub mod MC_ARB_GDEC_RD_CNTL {
        use super::Field;
        pub const PAGEBIT0: Field = Field::new(0xf, 0);
        pub const PAGEBIT1: Field = Field::new(0xf0, 4);
        pub const REM_DEFAULT_GRP: Field = Field::new(0x3c00, 10);
        pub const USE_RANK: Field = Field::new(0x100, 8);
        pub const USE_RSNO: Field = Field::new(0x200, 9);
    }
    pub mod MC_ARB_GDEC_WR_CNTL {
        use super::Field;
        pub const PAGEBIT0: Field = Field::new(0xf, 0);
        pub const PAGEBIT1: Field = Field::new(0xf0, 4);
        pub const REM_DEFAULT_GRP: Field = Field::new(0x3c00, 10);
        pub const USE_RANK: Field = Field::new(0x100, 8);
        pub const USE_RSNO: Field = Field::new(0x200, 9);
    }
    pub mod MC_ARB_GECC2 {
        use super::Field;
        pub const CLOSE_BANK_RMW: Field = Field::new(0x4000, 14);
        pub const COLFIFO_WATER: Field = Field::new(0x1f8000, 15);
        pub const ECC_MODE: Field = Field::new(0x6, 1);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const EXOR_BANK_SEL: Field = Field::new(0x60, 5);
        pub const NO_GECC_CLI: Field = Field::new(0x780, 7);
        pub const PAGE_BIT0: Field = Field::new(0x18, 3);
        pub const READ_ERR: Field = Field::new(0x3800, 11);
        pub const RMWRD_UNCOR_POISON: Field = Field::new(0x400000, 22);
        pub const WRADDR_CONV: Field = Field::new(0x200000, 21);
    }
    pub mod MC_ARB_GECC2_CLI {
        use super::Field;
        pub const NO_GECC_CLI0: Field = Field::new(0xff, 0);
        pub const NO_GECC_CLI1: Field = Field::new(0xff00, 8);
        pub const NO_GECC_CLI2: Field = Field::new(0xff0000, 16);
        pub const NO_GECC_CLI3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_GECC2_DEBUG {
        use super::Field;
        pub const DATA_FIELD: Field = Field::new(0x18, 3);
        pub const DIRECTION: Field = Field::new(0x4, 2);
        pub const NUM_ERR_BITS: Field = Field::new(0x3, 0);
        pub const SW_INJECTION: Field = Field::new(0x20, 5);
    }
    pub mod MC_ARB_GECC2_DEBUG2 {
        use super::Field;
        pub const ERR0_START: Field = Field::new(0xff00, 8);
        pub const ERR1_START: Field = Field::new(0xff0000, 16);
        pub const ERR2_START: Field = Field::new(0xff000000, 24);
        pub const PERIOD: Field = Field::new(0xff, 0);
    }
    pub mod MC_ARB_GECC2_MISC {
        use super::Field;
        pub const ALLOW_RMW_ERR_AFTER_REPLAY: Field = Field::new(0x1000, 12);
        pub const COL10_HACK: Field = Field::new(0x10, 4);
        pub const CWRD_IN_REPLAY: Field = Field::new(0x20, 5);
        pub const CWRD_REPLAY_AGAIN: Field = Field::new(0x400, 10);
        pub const DEBUG_RSV: Field = Field::new(0xffffe000, 13);
        pub const NO_EOB_ALL_WR_IN_REPLAY: Field = Field::new(0x40, 6);
        pub const RMW_LM_WR_STALL: Field = Field::new(0x80, 7);
        pub const RMW_STALL_RELEASE: Field = Field::new(0x100, 8);
        pub const STREAK_BREAK: Field = Field::new(0xf, 0);
        pub const WRRDWR_REPLAY_AGAIN: Field = Field::new(0x800, 11);
        pub const WR_EDC_MASK_REPLAY: Field = Field::new(0x200, 9);
    }
    pub mod MC_ARB_GECC2_STATUS {
        use super::Field;
        pub const CORR_CLEAR0: Field = Field::new(0x100, 8);
        pub const CORR_CLEAR1: Field = Field::new(0x1000, 12);
        pub const CORR_STS0: Field = Field::new(0x1, 0);
        pub const CORR_STS1: Field = Field::new(0x10, 4);
        pub const FED_CLEAR0: Field = Field::new(0x400, 10);
        pub const FED_CLEAR1: Field = Field::new(0x4000, 14);
        pub const FED_STS0: Field = Field::new(0x4, 2);
        pub const FED_STS1: Field = Field::new(0x40, 6);
        pub const RMWRD_CORR_CLEAR0: Field = Field::new(0x1000000, 24);
        pub const RMWRD_CORR_CLEAR1: Field = Field::new(0x10000000, 28);
        pub const RMWRD_CORR_STS0: Field = Field::new(0x10000, 16);
        pub const RMWRD_CORR_STS1: Field = Field::new(0x100000, 20);
        pub const RMWRD_UNCORR_CLEAR0: Field = Field::new(0x2000000, 25);
        pub const RMWRD_UNCORR_CLEAR1: Field = Field::new(0x20000000, 29);
        pub const RMWRD_UNCORR_STS0: Field = Field::new(0x20000, 17);
        pub const RMWRD_UNCORR_STS1: Field = Field::new(0x200000, 21);
        pub const RSVD0: Field = Field::new(0x8, 3);
        pub const RSVD1: Field = Field::new(0x80, 7);
        pub const RSVD2: Field = Field::new(0x800, 11);
        pub const RSVD3: Field = Field::new(0x8000, 15);
        pub const RSVD4: Field = Field::new(0xc0000, 18);
        pub const RSVD5: Field = Field::new(0xc00000, 22);
        pub const RSVD6: Field = Field::new(0xc000000, 26);
        pub const UNCORR_CLEAR0: Field = Field::new(0x200, 9);
        pub const UNCORR_CLEAR1: Field = Field::new(0x2000, 13);
        pub const UNCORR_STS0: Field = Field::new(0x2, 1);
        pub const UNCORR_STS1: Field = Field::new(0x20, 5);
    }
    pub mod MC_ARB_GRUB {
        use super::Field;
        pub const GRUB_WATERMARK: Field = Field::new(0xff, 0);
        pub const GRUB_WATERMARK_MED: Field = Field::new(0xff0000, 16);
        pub const GRUB_WATERMARK_PRI: Field = Field::new(0xff00, 8);
        pub const REG_RD_SEL: Field = Field::new(0x4000000, 26);
        pub const REG_WR_EN: Field = Field::new(0x3000000, 24);
    }
    pub mod MC_ARB_GRUB2 {
        use super::Field;
        pub const ACP_RD_STALL_EN: Field = Field::new(0x20000, 17);
        pub const DISP_RD_STALL_EN: Field = Field::new(0x10000, 16);
        pub const PRIORITY_PROMOTE_OUTSTANDING_ONLY_RD: Field = Field::new(0x4000000, 26);
        pub const PRIORITY_PROMOTE_OUTSTANDING_ONLY_WR: Field = Field::new(0x10000000, 28);
        pub const PRIORITY_URGENT_OUTSTANDING_ONLY_RD: Field = Field::new(0x2000000, 25);
        pub const PRIORITY_URGENT_OUTSTANDING_ONLY_WR: Field = Field::new(0x8000000, 27);
        pub const PROMOTE_BY_DMIF_URG: Field = Field::new(0x1000000, 24);
        pub const REALTIME_GRP_RD: Field = Field::new(0xff, 0);
        pub const REALTIME_GRP_WR: Field = Field::new(0xff00, 8);
        pub const REALTIME_RD_WTS: Field = Field::new(0x200000, 21);
        pub const REALTIME_WR_WTS: Field = Field::new(0x400000, 22);
        pub const URGENT_BY_DISP_STALL: Field = Field::new(0x800000, 23);
        pub const UVD_RD_STALL_EN: Field = Field::new(0x40000, 18);
        pub const VCE0_RD_STALL_EN: Field = Field::new(0x80000, 19);
        pub const VCE1_RD_STALL_EN: Field = Field::new(0x100000, 20);
    }
    pub mod MC_ARB_GRUB_PRIORITY1_RD {
        use super::Field;
        pub const ACPG: Field = Field::new(0xc000, 14);
        pub const ACPO: Field = Field::new(0x30000, 16);
        pub const CB0: Field = Field::new(0x3, 0);
        pub const CBCMASK0: Field = Field::new(0xc, 2);
        pub const CBFMASK0: Field = Field::new(0x30, 4);
        pub const DB0: Field = Field::new(0xc0, 6);
        pub const DBHTILE0: Field = Field::new(0x300, 8);
        pub const DBSTEN0: Field = Field::new(0xc00, 10);
        pub const DMIF: Field = Field::new(0xc0000, 18);
        pub const DMIF_EXT0: Field = Field::new(0x300000, 20);
        pub const DMIF_EXT1: Field = Field::new(0xc00000, 22);
        pub const DMIF_TW: Field = Field::new(0x3000000, 24);
        pub const MCIF: Field = Field::new(0xc000000, 26);
        pub const RLC: Field = Field::new(0x30000000, 28);
        pub const TC0: Field = Field::new(0x3000, 12);
        pub const VMC: Field = Field::new(0xc0000000, 30);
    }
    pub mod MC_ARB_GRUB_PRIORITY1_WR {
        use super::Field;
        pub const ACPG: Field = Field::new(0xc0000, 18);
        pub const ACPO: Field = Field::new(0x300000, 20);
        pub const CB0: Field = Field::new(0x3, 0);
        pub const CBCMASK0: Field = Field::new(0xc, 2);
        pub const CBFMASK0: Field = Field::new(0x30, 4);
        pub const CBIMMED0: Field = Field::new(0xc0, 6);
        pub const DB0: Field = Field::new(0x300, 8);
        pub const DBHTILE0: Field = Field::new(0xc00, 10);
        pub const DBSTEN0: Field = Field::new(0x3000, 12);
        pub const MCIF: Field = Field::new(0xc00000, 22);
        pub const RLC: Field = Field::new(0x3000000, 24);
        pub const SDMA1: Field = Field::new(0xc000000, 26);
        pub const SH: Field = Field::new(0x30000, 16);
        pub const SMU: Field = Field::new(0x30000000, 28);
        pub const TC0: Field = Field::new(0xc000, 14);
        pub const VCE0: Field = Field::new(0xc0000000, 30);
    }
    pub mod MC_ARB_GRUB_PRIORITY2_RD {
        use super::Field;
        pub const HDP: Field = Field::new(0x3000, 12);
        pub const ISP: Field = Field::new(0x30000000, 28);
        pub const RSV2: Field = Field::new(0xc0000000, 30);
        pub const SAMMSP: Field = Field::new(0x3000000, 24);
        pub const SDMA0: Field = Field::new(0xc00, 10);
        pub const SDMA1: Field = Field::new(0x3, 0);
        pub const SEM: Field = Field::new(0xc00000, 22);
        pub const SMU: Field = Field::new(0xc, 2);
        pub const UMC: Field = Field::new(0xc000, 14);
        pub const UVD: Field = Field::new(0x30000, 16);
        pub const UVD_EXT0: Field = Field::new(0xc0000, 18);
        pub const UVD_EXT1: Field = Field::new(0x300000, 20);
        pub const VCE0: Field = Field::new(0x30, 4);
        pub const VCE1: Field = Field::new(0xc0, 6);
        pub const VP8: Field = Field::new(0xc000000, 26);
        pub const XDMAM: Field = Field::new(0x300, 8);
    }
    pub mod MC_ARB_GRUB_PRIORITY2_WR {
        use super::Field;
        pub const HDP: Field = Field::new(0xc00, 10);
        pub const IH: Field = Field::new(0x3000000, 24);
        pub const ISP: Field = Field::new(0x30000000, 28);
        pub const SAMMSP: Field = Field::new(0xc, 2);
        pub const SDMA0: Field = Field::new(0x300, 8);
        pub const SEM: Field = Field::new(0xc00000, 22);
        pub const UMC: Field = Field::new(0x3000, 12);
        pub const UVD: Field = Field::new(0xc000, 14);
        pub const UVD_EXT0: Field = Field::new(0x30000, 16);
        pub const UVD_EXT1: Field = Field::new(0xc0000, 18);
        pub const VCE1: Field = Field::new(0x3, 0);
        pub const VIN0: Field = Field::new(0xc0000000, 30);
        pub const VP8: Field = Field::new(0xc000000, 26);
        pub const XDMA: Field = Field::new(0x30, 4);
        pub const XDMAM: Field = Field::new(0xc0, 6);
        pub const XDP: Field = Field::new(0x300000, 20);
    }
    pub mod MC_ARB_GRUB_PROMOTE {
        use super::Field;
        pub const PROMOTE_RD: Field = Field::new(0xff0000, 16);
        pub const PROMOTE_WR: Field = Field::new(0xff000000, 24);
        pub const URGENT_RD: Field = Field::new(0xff, 0);
        pub const URGENT_WR: Field = Field::new(0xff00, 8);
    }
    pub mod MC_ARB_GRUB_REALTIME_RD {
        use super::Field;
        pub const ACPG: Field = Field::new(0x100, 8);
        pub const ACPO: Field = Field::new(0x200, 9);
        pub const CB0: Field = Field::new(0x1, 0);
        pub const CBCMASK0: Field = Field::new(0x2, 1);
        pub const CBFMASK0: Field = Field::new(0x4, 2);
        pub const DB0: Field = Field::new(0x8, 3);
        pub const DBHTILE0: Field = Field::new(0x10, 4);
        pub const DBSTEN0: Field = Field::new(0x20, 5);
        pub const DMIF: Field = Field::new(0x400, 10);
        pub const DMIF_EXT0: Field = Field::new(0x800, 11);
        pub const DMIF_EXT1: Field = Field::new(0x1000, 12);
        pub const DMIF_TW: Field = Field::new(0x2000, 13);
        pub const HDP: Field = Field::new(0x800000, 23);
        pub const IA: Field = Field::new(0x80, 7);
        pub const ISP: Field = Field::new(0x80000000, 31);
        pub const MCIF: Field = Field::new(0x4000, 14);
        pub const RLC: Field = Field::new(0x8000, 15);
        pub const SAMMSP: Field = Field::new(0x20000000, 29);
        pub const SDMA0: Field = Field::new(0x400000, 22);
        pub const SDMA1: Field = Field::new(0x20000, 17);
        pub const SEM: Field = Field::new(0x10000000, 28);
        pub const SMU: Field = Field::new(0x40000, 18);
        pub const TC0: Field = Field::new(0x40, 6);
        pub const UMC: Field = Field::new(0x1000000, 24);
        pub const UVD: Field = Field::new(0x2000000, 25);
        pub const UVD_EXT0: Field = Field::new(0x4000000, 26);
        pub const UVD_EXT1: Field = Field::new(0x8000000, 27);
        pub const VCE0: Field = Field::new(0x80000, 19);
        pub const VCE1: Field = Field::new(0x100000, 20);
        pub const VMC: Field = Field::new(0x10000, 16);
        pub const VP8: Field = Field::new(0x40000000, 30);
        pub const XDMAM: Field = Field::new(0x200000, 21);
    }
    pub mod MC_ARB_GRUB_REALTIME_WR {
        use super::Field;
        pub const ACPG: Field = Field::new(0x200, 9);
        pub const ACPO: Field = Field::new(0x400, 10);
        pub const CB0: Field = Field::new(0x1, 0);
        pub const CBCMASK0: Field = Field::new(0x2, 1);
        pub const CBFMASK0: Field = Field::new(0x4, 2);
        pub const CBIMMED0: Field = Field::new(0x8, 3);
        pub const DB0: Field = Field::new(0x10, 4);
        pub const DBHTILE0: Field = Field::new(0x20, 5);
        pub const DBSTEN0: Field = Field::new(0x40, 6);
        pub const HDP: Field = Field::new(0x200000, 21);
        pub const IH: Field = Field::new(0x10000000, 28);
        pub const ISP: Field = Field::new(0x40000000, 30);
        pub const MCIF: Field = Field::new(0x800, 11);
        pub const RLC: Field = Field::new(0x1000, 12);
        pub const SAMMSP: Field = Field::new(0x20000, 17);
        pub const SDMA0: Field = Field::new(0x100000, 20);
        pub const SDMA1: Field = Field::new(0x2000, 13);
        pub const SEM: Field = Field::new(0x8000000, 27);
        pub const SH: Field = Field::new(0x100, 8);
        pub const SMU: Field = Field::new(0x4000, 14);
        pub const TC0: Field = Field::new(0x80, 7);
        pub const UMC: Field = Field::new(0x400000, 22);
        pub const UVD: Field = Field::new(0x800000, 23);
        pub const UVD_EXT0: Field = Field::new(0x1000000, 24);
        pub const UVD_EXT1: Field = Field::new(0x2000000, 25);
        pub const VCE0: Field = Field::new(0x8000, 15);
        pub const VCE1: Field = Field::new(0x10000, 16);
        pub const VIN0: Field = Field::new(0x80000000, 31);
        pub const VP8: Field = Field::new(0x20000000, 29);
        pub const XDMA: Field = Field::new(0x40000, 18);
        pub const XDMAM: Field = Field::new(0x80000, 19);
        pub const XDP: Field = Field::new(0x4000000, 26);
    }
    pub mod MC_ARB_HARSH_BWCNT0_RD {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_BWCNT0_WR {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_BWCNT1_RD {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_BWCNT1_WR {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_BWPERIOD0_RD {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_BWPERIOD0_WR {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_BWPERIOD1_RD {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_BWPERIOD1_WR {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_CTL_RD {
        use super::Field;
        pub const BANK_AGE_ONLY: Field = Field::new(0x200, 9);
        pub const BWCNT_CATCHUP: Field = Field::new(0x800, 11);
        pub const FORCE_HIGHEST: Field = Field::new(0xff, 0);
        pub const FORCE_STALL: Field = Field::new(0x3fc000, 14);
        pub const HARSH_RR: Field = Field::new(0x100, 8);
        pub const PERF_MON_SEL: Field = Field::new(0x1c00000, 22);
        pub const ST_MODE: Field = Field::new(0x3000, 12);
        pub const USE_LEGACY_HARSH: Field = Field::new(0x400, 10);
    }
    pub mod MC_ARB_HARSH_CTL_WR {
        use super::Field;
        pub const BANK_AGE_ONLY: Field = Field::new(0x200, 9);
        pub const BWCNT_CATCHUP: Field = Field::new(0x800, 11);
        pub const FORCE_HIGHEST: Field = Field::new(0xff, 0);
        pub const FORCE_STALL: Field = Field::new(0x3fc000, 14);
        pub const HARSH_RR: Field = Field::new(0x100, 8);
        pub const PERF_MON_SEL: Field = Field::new(0x1c00000, 22);
        pub const ST_MODE: Field = Field::new(0x3000, 12);
        pub const USE_LEGACY_HARSH: Field = Field::new(0x400, 10);
    }
    pub mod MC_ARB_HARSH_EN_RD {
        use super::Field;
        pub const BW_PRI: Field = Field::new(0xff00, 8);
        pub const FIX_PRI: Field = Field::new(0xff0000, 16);
        pub const ST_PRI: Field = Field::new(0xff000000, 24);
        pub const TX_PRI: Field = Field::new(0xff, 0);
    }
    pub mod MC_ARB_HARSH_EN_WR {
        use super::Field;
        pub const BW_PRI: Field = Field::new(0xff00, 8);
        pub const FIX_PRI: Field = Field::new(0xff0000, 16);
        pub const ST_PRI: Field = Field::new(0xff000000, 24);
        pub const TX_PRI: Field = Field::new(0xff, 0);
    }
    pub mod MC_ARB_HARSH_SAT0_RD {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_SAT0_WR {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_SAT1_RD {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_SAT1_WR {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_TX_HI0_RD {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_TX_HI0_WR {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_TX_HI1_RD {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_TX_HI1_WR {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_TX_LO0_RD {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_TX_LO0_WR {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_TX_LO1_RD {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_HARSH_TX_LO1_WR {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_LAZY0_RD {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_LAZY0_WR {
        use super::Field;
        pub const GROUP0: Field = Field::new(0xff, 0);
        pub const GROUP1: Field = Field::new(0xff00, 8);
        pub const GROUP2: Field = Field::new(0xff0000, 16);
        pub const GROUP3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_LAZY1_RD {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_LAZY1_WR {
        use super::Field;
        pub const GROUP4: Field = Field::new(0xff, 0);
        pub const GROUP5: Field = Field::new(0xff00, 8);
        pub const GROUP6: Field = Field::new(0xff0000, 16);
        pub const GROUP7: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_LM_RD {
        use super::Field;
        pub const BANKGROUP_CONFIG: Field = Field::new(0xe00000, 21);
        pub const ENABLE_TWO_LIST: Field = Field::new(0x40000, 18);
        pub const POPIDLE_RST_TWOLIST: Field = Field::new(0x80000, 19);
        pub const SKID1_RST_TWOLIST: Field = Field::new(0x100000, 20);
        pub const STREAK_BREAK: Field = Field::new(0x10000, 16);
        pub const STREAK_LIMIT: Field = Field::new(0xff, 0);
        pub const STREAK_LIMIT_UBER: Field = Field::new(0xff00, 8);
        pub const STREAK_UBER: Field = Field::new(0x20000, 17);
    }
    pub mod MC_ARB_LM_WR {
        use super::Field;
        pub const ATOMIC_LM_EOB: Field = Field::new(0x2000000, 25);
        pub const ATOMIC_RTN_LM_EOB: Field = Field::new(0x4000000, 26);
        pub const BANKGROUP_CONFIG: Field = Field::new(0xe00000, 21);
        pub const ENABLE_TWO_LIST: Field = Field::new(0x40000, 18);
        pub const MASKWR_LM_EOB: Field = Field::new(0x1000000, 24);
        pub const POPIDLE_RST_TWOLIST: Field = Field::new(0x80000, 19);
        pub const SKID1_RST_TWOLIST: Field = Field::new(0x100000, 20);
        pub const STREAK_BREAK: Field = Field::new(0x10000, 16);
        pub const STREAK_LIMIT: Field = Field::new(0xff, 0);
        pub const STREAK_LIMIT_UBER: Field = Field::new(0xff00, 8);
        pub const STREAK_UBER: Field = Field::new(0x20000, 17);
    }
    pub mod MC_ARB_MAX_LAT_CID {
        use super::Field;
        pub const CID_CH0: Field = Field::new(0xff, 0);
        pub const CID_CH1: Field = Field::new(0xff00, 8);
        pub const REALTIME_CH0: Field = Field::new(0x40000, 18);
        pub const REALTIME_CH1: Field = Field::new(0x80000, 19);
        pub const WRITE_CH0: Field = Field::new(0x10000, 16);
        pub const WRITE_CH1: Field = Field::new(0x20000, 17);
    }
    pub mod MC_ARB_MAX_LAT_RSLT0 {
        use super::Field;
        pub const MAX_LATENCY: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_ARB_MAX_LAT_RSLT1 {
        use super::Field;
        pub const MAX_LATENCY: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_ARB_MINCLKS {
        use super::Field;
        pub const ARB_RW_SWITCH: Field = Field::new(0x10000, 16);
        pub const READ_CLKS: Field = Field::new(0xff, 0);
        pub const RW_SWITCH_HARSH: Field = Field::new(0x60000, 17);
        pub const WRITE_CLKS: Field = Field::new(0xff00, 8);
    }
    pub mod MC_ARB_MISC {
        use super::Field;
        pub const ACPURG_STALL: Field = Field::new(0x80000000, 31);
        pub const CALI_ENABLE: Field = Field::new(0x100000, 20);
        pub const CALI_RATES: Field = Field::new(0x600000, 21);
        pub const CHAN_COUPLE: Field = Field::new(0x7f8, 3);
        pub const DISPURGVLD_NOWRT: Field = Field::new(0x800000, 23);
        pub const DISPURG_NOSW2WR: Field = Field::new(0x1000000, 24);
        pub const DISPURG_STALL: Field = Field::new(0x2000000, 25);
        pub const DISPURG_THROTTLE: Field = Field::new(0x3c000000, 26);
        pub const EXTEND_WEIGHT: Field = Field::new(0x40000000, 30);
        pub const HARSHNESS: Field = Field::new(0x7f800, 11);
        pub const IDLE_RFSH: Field = Field::new(0x2, 1);
        pub const SMART_RDWR_SW: Field = Field::new(0x80000, 19);
        pub const STICKY_RFSH: Field = Field::new(0x1, 0);
        pub const STUTTER_RFSH: Field = Field::new(0x4, 2);
    }
    pub mod MC_ARB_MISC2 {
        use super::Field;
        pub const ARB_DEBUG29: Field = Field::new(0x20000000, 29);
        pub const GECC: Field = Field::new(0x40000, 18);
        pub const GECC_RST: Field = Field::new(0x80000, 19);
        pub const GECC_STATUS: Field = Field::new(0x100000, 20);
        pub const POP_IDLE_REPLAY: Field = Field::new(0x800, 11);
        pub const RDRET_NO_BP: Field = Field::new(0x2000, 13);
        pub const RDRET_NO_REORDERING: Field = Field::new(0x1000, 12);
        pub const RDRET_SEQ_SKID: Field = Field::new(0x3c000, 14);
        pub const REPLAY_DEBUG: Field = Field::new(0x10000000, 28);
        pub const SEQ_RDY_POP_IDLE: Field = Field::new(0x40000000, 30);
        pub const TAGFIFO_THRESHOLD: Field = Field::new(0x1e00000, 21);
        pub const TCCDL4_BANKBIT3_XOR_COLBIT4: Field = Field::new(0x40, 6);
        pub const TCCDL4_BANKBIT3_XOR_COLBIT5: Field = Field::new(0x80, 7);
        pub const TCCDL4_BANKBIT3_XOR_COLBIT6: Field = Field::new(0x100, 8);
        pub const TCCDL4_BANKBIT3_XOR_COLBIT7: Field = Field::new(0x200, 9);
        pub const TCCDL4_BANKBIT3_XOR_COLBIT8: Field = Field::new(0x400, 10);
        pub const TCCDL4_BANKBIT3_XOR_ENABLE: Field = Field::new(0x20, 5);
        pub const TCCDL4_REPLAY_EOB: Field = Field::new(0x80000000, 31);
        pub const WCDR_REPLAY_MASKCNT: Field = Field::new(0xe000000, 25);
    }
    pub mod MC_ARB_MISC3 {
        use super::Field;
        pub const CHAN4_ARB_SEL: Field = Field::new(0x4, 2);
        pub const CHAN4_EN: Field = Field::new(0x2, 1);
        pub const NO_GECC_EXT_EOB: Field = Field::new(0x1, 0);
        pub const TBD_FIELD: Field = Field::new(0xffffffe0, 5);
        pub const UVD_DMIF_HARSH_WT_EN: Field = Field::new(0x10, 4);
        pub const UVD_URG_MODE: Field = Field::new(0x8, 3);
    }
    pub mod MC_ARB_PERFCOUNTER0_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_ARB_PERFCOUNTER1_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_ARB_PERFCOUNTER2_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_ARB_PERFCOUNTER3_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_ARB_PERFCOUNTER_HI {
        use super::Field;
        pub const COMPARE_VALUE: Field = Field::new(0xffff0000, 16);
        pub const COUNTER_HI: Field = Field::new(0xffff, 0);
    }
    pub mod MC_ARB_PERFCOUNTER_LO {
        use super::Field;
        pub const COUNTER_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_ARB_PERFCOUNTER_RSLT_CNTL {
        use super::Field;
        pub const CLEAR_ALL: Field = Field::new(0x2000000, 25);
        pub const ENABLE_ANY: Field = Field::new(0x1000000, 24);
        pub const PERF_COUNTER_SELECT: Field = Field::new(0xf, 0);
        pub const START_TRIGGER: Field = Field::new(0xff00, 8);
        pub const STOP_ALL_ON_SATURATE: Field = Field::new(0x4000000, 26);
        pub const STOP_TRIGGER: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_ARB_PERF_CID {
        use super::Field;
        pub const CH0: Field = Field::new(0xff, 0);
        pub const CH0_EN: Field = Field::new(0x10000, 16);
        pub const CH1: Field = Field::new(0xff00, 8);
        pub const CH1_EN: Field = Field::new(0x20000, 17);
    }
    pub mod MC_ARB_PM_CNTL {
        use super::Field;
        pub const BLKOUT_ON_D1: Field = Field::new(0x20, 5);
        pub const IDLE_CNT: Field = Field::new(0xf00000, 20);
        pub const IDLE_ON_D1: Field = Field::new(0x40, 6);
        pub const IDLE_ON_D2: Field = Field::new(0x40000, 18);
        pub const IDLE_ON_D3: Field = Field::new(0x80000, 19);
        pub const OVERRIDE_CGSTATE: Field = Field::new(0x3, 0);
        pub const OVRR_CGRFSH: Field = Field::new(0x4, 2);
        pub const OVRR_CGSQM: Field = Field::new(0x8, 3);
        pub const OVRR_PM: Field = Field::new(0x80, 7);
        pub const OVRR_PM_STATE: Field = Field::new(0x300, 8);
        pub const OVRR_RD: Field = Field::new(0x400, 10);
        pub const OVRR_RD0_BUSY: Field = Field::new(0x10000, 16);
        pub const OVRR_RD1_BUSY: Field = Field::new(0x20000, 17);
        pub const OVRR_RD_STATE: Field = Field::new(0x800, 11);
        pub const OVRR_RFSH: Field = Field::new(0x4000, 14);
        pub const OVRR_RFSH_STATE: Field = Field::new(0x8000, 15);
        pub const OVRR_WR: Field = Field::new(0x1000, 12);
        pub const OVRR_WR0_BUSY: Field = Field::new(0x1000000, 24);
        pub const OVRR_WR1_BUSY: Field = Field::new(0x2000000, 25);
        pub const OVRR_WR_STATE: Field = Field::new(0x2000, 13);
        pub const SRFSH_ON_D1: Field = Field::new(0x10, 4);
    }
    pub mod MC_ARB_POP {
        use super::Field;
        pub const ALLOW_EOB_BY_WRRET_STALL: Field = Field::new(0x80000, 19);
        pub const ENABLE_ARB: Field = Field::new(0x1, 0);
        pub const ENABLE_TWO_PAGE: Field = Field::new(0x40000, 18);
        pub const POP_DEPTH: Field = Field::new(0x3c, 2);
        pub const QUICK_STOP: Field = Field::new(0x20000, 17);
        pub const SKID_DEPTH: Field = Field::new(0x7000, 12);
        pub const SPEC_OPEN: Field = Field::new(0x2, 1);
        pub const WAIT_AFTER_RFSH: Field = Field::new(0x18000, 15);
        pub const WRDATAINDEX_DEPTH: Field = Field::new(0xfc0, 6);
    }
    pub mod MC_ARB_RAMCFG {
        use super::Field;
        pub const CHANSIZE: Field = Field::new(0x100, 8);
        pub const NOOFBANK: Field = Field::new(0x3, 0);
        pub const NOOFCOLS: Field = Field::new(0xc0, 6);
        pub const NOOFGROUPS: Field = Field::new(0x1000, 12);
        pub const NOOFRANKS: Field = Field::new(0x4, 2);
        pub const NOOFROWS: Field = Field::new(0x38, 3);
        pub const RSV_1: Field = Field::new(0x200, 9);
        pub const RSV_2: Field = Field::new(0x400, 10);
        pub const RSV_3: Field = Field::new(0x800, 11);
        pub const RSV_4: Field = Field::new(0x3e000, 13);
    }
    pub mod MC_ARB_REMREQ {
        use super::Field;
        pub const ENABLE_REMOTE_NACK_REQ: Field = Field::new(0x1000000, 24);
        pub const RD_WATER: Field = Field::new(0xff, 0);
        pub const WR_LAZY_TIMER: Field = Field::new(0xf00000, 20);
        pub const WR_MAXBURST_SIZE: Field = Field::new(0xf0000, 16);
        pub const WR_WATER: Field = Field::new(0xff00, 8);
    }
    pub mod MC_ARB_REPLAY {
        use super::Field;
        pub const BOS_ENABLE_WAIT_CYC: Field = Field::new(0x80, 7);
        pub const BOS_WAIT_CYC: Field = Field::new(0x7f00, 8);
        pub const BREAK_ON_STALL: Field = Field::new(0x40, 6);
        pub const ENABLE_RD: Field = Field::new(0x1, 0);
        pub const ENABLE_WR: Field = Field::new(0x2, 1);
        pub const IGNORE_WR_CDC: Field = Field::new(0x20, 5);
        pub const NO_PCH_AT_REPLAY_START: Field = Field::new(0x8000, 15);
        pub const RAW_ENABLE: Field = Field::new(0x10, 4);
        pub const WAW_ENABLE: Field = Field::new(0x8, 3);
        pub const WRACK_MODE: Field = Field::new(0x4, 2);
    }
    pub mod MC_ARB_RET_CREDITS2 {
        use super::Field;
        pub const ACP_RDRET_URG: Field = Field::new(0x400, 10);
        pub const ACP_WR: Field = Field::new(0xff, 0);
        pub const DISABLE_ACP_RDY_WR: Field = Field::new(0x8000, 15);
        pub const DISABLE_DISP_RDY_RD: Field = Field::new(0x4000, 14);
        pub const HDP_RDRET_URG: Field = Field::new(0x800, 11);
        pub const NECKDOWN_CNTR_EN_RD: Field = Field::new(0x100, 8);
        pub const NECKDOWN_CNTR_EN_WR: Field = Field::new(0x200, 9);
        pub const NECKDOWN_CNTR_MONITOR_RD: Field = Field::new(0x1000, 12);
        pub const NECKDOWN_CNTR_MONITOR_WR: Field = Field::new(0x2000, 13);
        pub const RDRET_CREDIT_MED: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_ARB_RET_CREDITS_RD {
        use super::Field;
        pub const DISP: Field = Field::new(0xff0000, 16);
        pub const HUB: Field = Field::new(0xff00, 8);
        pub const LCL: Field = Field::new(0xff, 0);
        pub const RETURN_CREDIT: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_ARB_RET_CREDITS_WR {
        use super::Field;
        pub const HUB: Field = Field::new(0xff00, 8);
        pub const LCL: Field = Field::new(0xff, 0);
        pub const RETURN_CREDIT: Field = Field::new(0xff0000, 16);
        pub const WRRET_BP: Field = Field::new(0x10000000, 28);
        pub const WRRET_SEQ_SKID: Field = Field::new(0xf000000, 24);
    }
    pub mod MC_ARB_RFSH_CNTL {
        use super::Field;
        pub const ACCUM: Field = Field::new(0x800, 11);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const PENDING_RATE_SEL: Field = Field::new(0x1c000, 14);
        pub const PUSH_SINGLE_BANK_REFRESH: Field = Field::new(0x2000, 13);
        pub const REFSB_PER_PAGE: Field = Field::new(0x20000, 17);
        pub const SINGLE_BANK: Field = Field::new(0x1000, 12);
        pub const URG0: Field = Field::new(0x3e, 1);
        pub const URG1: Field = Field::new(0x7c0, 6);
    }
    pub mod MC_ARB_RFSH_RATE {
        use super::Field;
        pub const POWERMODE0: Field = Field::new(0xff, 0);
    }
    pub mod MC_ARB_RTT_CNTL0 {
        use super::Field;
        pub const BREAK_ON_HARSH: Field = Field::new(0x100, 8);
        pub const BREAK_ON_URGENTRD: Field = Field::new(0x200, 9);
        pub const BREAK_ON_URGENTWR: Field = Field::new(0x400, 10);
        pub const DATA_CNTL: Field = Field::new(0x1000000, 24);
        pub const DEBUG_RSV_0: Field = Field::new(0x8000, 15);
        pub const DEBUG_RSV_1: Field = Field::new(0x10000, 16);
        pub const DEBUG_RSV_2: Field = Field::new(0x20000, 17);
        pub const DEBUG_RSV_3: Field = Field::new(0x40000, 18);
        pub const DEBUG_RSV_4: Field = Field::new(0x80000, 19);
        pub const DEBUG_RSV_5: Field = Field::new(0x100000, 20);
        pub const DEBUG_RSV_6: Field = Field::new(0x200000, 21);
        pub const DEBUG_RSV_7: Field = Field::new(0x400000, 22);
        pub const DEBUG_RSV_8: Field = Field::new(0x800000, 23);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const FLUSH_ON_ENTER: Field = Field::new(0x10, 4);
        pub const HARSH_START: Field = Field::new(0x20, 5);
        pub const NEIGHBOR_BIT: Field = Field::new(0x2000000, 25);
        pub const START_IDLE: Field = Field::new(0x2, 1);
        pub const START_R2W: Field = Field::new(0xc, 2);
        pub const START_R2W_RFSH: Field = Field::new(0x4000, 14);
        pub const TPS_HARSH_PRIORITY: Field = Field::new(0x40, 6);
        pub const TRAIN_PERIOD: Field = Field::new(0x3800, 11);
        pub const TWRT_HARSH_PRIORITY: Field = Field::new(0x80, 7);
    }
    pub mod MC_ARB_RTT_CNTL1 {
        use super::Field;
        pub const WINDOW_DEC_THRESHOLD: Field = Field::new(0xfe000, 13);
        pub const WINDOW_INC_THRESHOLD: Field = Field::new(0x1fc0, 6);
        pub const WINDOW_SIZE: Field = Field::new(0x1f, 0);
        pub const WINDOW_SIZE_MAX: Field = Field::new(0x1f00000, 20);
        pub const WINDOW_SIZE_MIN: Field = Field::new(0x3e000000, 25);
        pub const WINDOW_UPDATE: Field = Field::new(0x20, 5);
        pub const WINDOW_UPDATE_COUNT: Field = Field::new(0xc0000000, 30);
    }
    pub mod MC_ARB_RTT_CNTL2 {
        use super::Field;
        pub const FILTER_CNTL: Field = Field::new(0x2000, 13);
        pub const PHASE_ADJUST_SIZE: Field = Field::new(0x1000, 12);
        pub const PHASE_ADJUST_THRESHOLD: Field = Field::new(0xfc0, 6);
        pub const SAMPLE_CNT: Field = Field::new(0x3f, 0);
    }
    pub mod MC_ARB_RTT_DATA {
        use super::Field;
        pub const PATTERN: Field = Field::new(0xff, 0);
    }
    pub mod MC_ARB_RTT_DEBUG {
        use super::Field;
        pub const DEBUG_BYTE_CH0: Field = Field::new(0x3, 0);
        pub const DEBUG_BYTE_CH1: Field = Field::new(0xc, 2);
        pub const SHIFTED_PHASE_CH0: Field = Field::new(0xff0, 4);
        pub const SHIFTED_PHASE_CH1: Field = Field::new(0x1fe0000, 17);
        pub const WINDOW_SIZE_CH0: Field = Field::new(0x1f000, 12);
        pub const WINDOW_SIZE_CH1: Field = Field::new(0x3e000000, 25);
    }
    pub mod MC_ARB_SNOOP {
        use super::Field;
        pub const OUTSTANDING_RD: Field = Field::new(0xff0000, 16);
        pub const OUTSTANDING_WR: Field = Field::new(0xff000000, 24);
        pub const SDMA_GRP_RD: Field = Field::new(0x700, 8);
        pub const SDMA_GRP_RD_EN: Field = Field::new(0x800, 11);
        pub const SDMA_GRP_WR: Field = Field::new(0x7000, 12);
        pub const SDMA_GRP_WR_EN: Field = Field::new(0x8000, 15);
        pub const TC_GRP_RD: Field = Field::new(0x7, 0);
        pub const TC_GRP_RD_EN: Field = Field::new(0x8, 3);
        pub const TC_GRP_WR: Field = Field::new(0x70, 4);
        pub const TC_GRP_WR_EN: Field = Field::new(0x80, 7);
    }
    pub mod MC_ARB_SQM_CNTL {
        use super::Field;
        pub const DYN_SQM_ENABLE: Field = Field::new(0x100, 8);
        pub const MIN_PENAL: Field = Field::new(0xff, 0);
        pub const RATIO: Field = Field::new(0xff0000, 16);
        pub const RATIO_DEBUG: Field = Field::new(0xff000000, 24);
        pub const SQM_RDY16: Field = Field::new(0x200, 9);
        pub const SQM_RESERVE: Field = Field::new(0xfc00, 10);
    }
    pub mod MC_ARB_TM_CNTL_RD {
        use super::Field;
        pub const BANK_SELECT: Field = Field::new(0x6, 1);
        pub const GROUPBY_RANK: Field = Field::new(0x1, 0);
        pub const MATCH_BANK: Field = Field::new(0x10, 4);
        pub const MATCH_RANK: Field = Field::new(0x8, 3);
    }
    pub mod MC_ARB_TM_CNTL_WR {
        use super::Field;
        pub const BANK_SELECT: Field = Field::new(0x6, 1);
        pub const GROUPBY_RANK: Field = Field::new(0x1, 0);
        pub const MATCH_BANK: Field = Field::new(0x10, 4);
        pub const MATCH_RANK: Field = Field::new(0x8, 3);
    }
    pub mod MC_ARB_WTM_CNTL_RD {
        use super::Field;
        pub const ACP_HARSH_PRI: Field = Field::new(0x800, 11);
        pub const ACP_OVER_DISP: Field = Field::new(0x1000, 12);
        pub const ALLOW_STUTTER_GRP0: Field = Field::new(0x8, 3);
        pub const ALLOW_STUTTER_GRP1: Field = Field::new(0x10, 4);
        pub const ALLOW_STUTTER_GRP2: Field = Field::new(0x20, 5);
        pub const ALLOW_STUTTER_GRP3: Field = Field::new(0x40, 6);
        pub const ALLOW_STUTTER_GRP4: Field = Field::new(0x80, 7);
        pub const ALLOW_STUTTER_GRP5: Field = Field::new(0x100, 8);
        pub const ALLOW_STUTTER_GRP6: Field = Field::new(0x200, 9);
        pub const ALLOW_STUTTER_GRP7: Field = Field::new(0x400, 10);
        pub const FORCE_ACP_URG: Field = Field::new(0x2000, 13);
        pub const HARSH_PRI: Field = Field::new(0x4, 2);
        pub const WTMODE: Field = Field::new(0x3, 0);
    }
    pub mod MC_ARB_WTM_CNTL_WR {
        use super::Field;
        pub const ACP_HARSH_PRI: Field = Field::new(0x800, 11);
        pub const ACP_OVER_DISP: Field = Field::new(0x1000, 12);
        pub const ALLOW_STUTTER_GRP0: Field = Field::new(0x8, 3);
        pub const ALLOW_STUTTER_GRP1: Field = Field::new(0x10, 4);
        pub const ALLOW_STUTTER_GRP2: Field = Field::new(0x20, 5);
        pub const ALLOW_STUTTER_GRP3: Field = Field::new(0x40, 6);
        pub const ALLOW_STUTTER_GRP4: Field = Field::new(0x80, 7);
        pub const ALLOW_STUTTER_GRP5: Field = Field::new(0x100, 8);
        pub const ALLOW_STUTTER_GRP6: Field = Field::new(0x200, 9);
        pub const ALLOW_STUTTER_GRP7: Field = Field::new(0x400, 10);
        pub const FORCE_ACP_URG: Field = Field::new(0x2000, 13);
        pub const HARSH_PRI: Field = Field::new(0x4, 2);
        pub const WTMODE: Field = Field::new(0x3, 0);
    }
    pub mod MC_ARB_WTM_GRPWT_RD {
        use super::Field;
        pub const GRP0: Field = Field::new(0x3, 0);
        pub const GRP1: Field = Field::new(0xc, 2);
        pub const GRP2: Field = Field::new(0x30, 4);
        pub const GRP3: Field = Field::new(0xc0, 6);
        pub const GRP4: Field = Field::new(0x300, 8);
        pub const GRP5: Field = Field::new(0xc00, 10);
        pub const GRP6: Field = Field::new(0x3000, 12);
        pub const GRP7: Field = Field::new(0xc000, 14);
        pub const GRP_EXT: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_ARB_WTM_GRPWT_WR {
        use super::Field;
        pub const GRP0: Field = Field::new(0x3, 0);
        pub const GRP1: Field = Field::new(0xc, 2);
        pub const GRP2: Field = Field::new(0x30, 4);
        pub const GRP3: Field = Field::new(0xc0, 6);
        pub const GRP4: Field = Field::new(0x300, 8);
        pub const GRP5: Field = Field::new(0xc00, 10);
        pub const GRP6: Field = Field::new(0x3000, 12);
        pub const GRP7: Field = Field::new(0xc000, 14);
        pub const GRP_EXT: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_BIST_AUTO_CNTL {
        use super::Field;
        pub const ADR_GEN: Field = Field::new(0xf0, 4);
        pub const ADR_RESET: Field = Field::new(0x2000000, 25);
        pub const LFSR_KEY: Field = Field::new(0xffff00, 8);
        pub const LFSR_RESET: Field = Field::new(0x1000000, 24);
        pub const MOP: Field = Field::new(0x3, 0);
    }
    pub mod MC_BIST_CMD_CNTL {
        use super::Field;
        pub const CMD_ISSUE_LOOP: Field = Field::new(0x4, 2);
        pub const CMD_ISSUE_MODE: Field = Field::new(0x2, 1);
        pub const CMD_ISSUE_MODE_U: Field = Field::new(0x10000, 16);
        pub const CMD_ISSUE_RUN: Field = Field::new(0x20000, 17);
        pub const DONE: Field = Field::new(0x80000000, 31);
        pub const ENABLE_D0: Field = Field::new(0x10000000, 28);
        pub const ENABLE_D1: Field = Field::new(0x20000000, 29);
        pub const LOOP_CNT_MAX: Field = Field::new(0xfff0, 4);
        pub const LOOP_CNT_RD: Field = Field::new(0xffc0000, 18);
        pub const LOOP_END_CONDITION: Field = Field::new(0x8, 3);
        pub const RESET: Field = Field::new(0x1, 0);
        pub const STATUS_CH: Field = Field::new(0x40000000, 30);
    }
    pub mod MC_BIST_CMP_CNTL {
        use super::Field;
        pub const CMP: Field = Field::new(0x30000, 16);
        pub const CMP_MASK_BIT: Field = Field::new(0xff0, 4);
        pub const CMP_MASK_BYTE: Field = Field::new(0xf, 0);
        pub const DATA_STORE_MODE: Field = Field::new(0x300000, 20);
        pub const DATA_STORE_SEL: Field = Field::new(0x2000, 13);
        pub const DAT_MODE: Field = Field::new(0x40000, 18);
        pub const EDC_STORE_MODE: Field = Field::new(0x80000, 19);
        pub const EDC_STORE_SEL: Field = Field::new(0x4000, 14);
        pub const ENABLE_CMD_FIFO: Field = Field::new(0x8000, 15);
        pub const LOAD_RTEDC: Field = Field::new(0x1000, 12);
        pub const MISMATCH_CNT: Field = Field::new(0xffc00000, 22);
    }
    pub mod MC_BIST_CMP_CNTL_2 {
        use super::Field;
        pub const DATA_STORE_CNT: Field = Field::new(0x1f, 0);
        pub const DATA_STORE_CNT_RST: Field = Field::new(0x100, 8);
        pub const EDC_STORE_CNT: Field = Field::new(0x1f000, 12);
        pub const EDC_STORE_CNT_RST: Field = Field::new(0x100000, 20);
    }
    pub mod MC_BIST_CNTL {
        use super::Field;
        pub const ADR_MODE: Field = Field::new(0x20, 5);
        pub const DAT_MODE: Field = Field::new(0x40, 6);
        pub const DONE: Field = Field::new(0x40000000, 30);
        pub const ENABLE_D0: Field = Field::new(0x1000, 12);
        pub const ENABLE_D1: Field = Field::new(0x2000, 13);
        pub const LOAD_RTDATA: Field = Field::new(0x80000000, 31);
        pub const LOAD_RTDATA_CH: Field = Field::new(0x4000, 14);
        pub const LOOP: Field = Field::new(0xc00, 10);
        pub const LOOP_CNT: Field = Field::new(0xfff0000, 16);
        pub const MOP_MODE: Field = Field::new(0x10, 4);
        pub const PTR_RST_D0: Field = Field::new(0x4, 2);
        pub const PTR_RST_D1: Field = Field::new(0x8, 3);
        pub const RESET: Field = Field::new(0x1, 0);
        pub const RUN: Field = Field::new(0x2, 1);
    }
    pub mod MC_BIST_DATA_MASK {
        use super::Field;
        pub const MASK: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_DATA_WORD0 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_DATA_WORD1 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_DATA_WORD2 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_DATA_WORD3 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_DATA_WORD4 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_DATA_WORD5 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_DATA_WORD6 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_DATA_WORD7 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_DIR_CNTL {
        use super::Field;
        pub const CMD_RTR_D0: Field = Field::new(0x40, 6);
        pub const CMD_RTR_D1: Field = Field::new(0x100, 8);
        pub const DATA_LOAD: Field = Field::new(0x20, 5);
        pub const DAT_RTR_D0: Field = Field::new(0x80, 7);
        pub const DAT_RTR_D1: Field = Field::new(0x200, 9);
        pub const EOB: Field = Field::new(0x8, 3);
        pub const MOP: Field = Field::new(0x7, 0);
        pub const MOP3: Field = Field::new(0x400, 10);
        pub const MOP_LOAD: Field = Field::new(0x10, 4);
    }
    pub mod MC_BIST_EADDR {
        use super::Field;
        pub const BANK: Field = Field::new(0xf000000, 24);
        pub const COL: Field = Field::new(0x3ff, 0);
        pub const COLH: Field = Field::new(0x20000000, 29);
        pub const RANK: Field = Field::new(0x10000000, 28);
        pub const ROW: Field = Field::new(0xfffc00, 10);
        pub const ROWH: Field = Field::new(0xc0000000, 30);
    }
    pub mod MC_BIST_MISMATCH_ADDR {
        use super::Field;
        pub const BANK: Field = Field::new(0xf000000, 24);
        pub const COL: Field = Field::new(0x3ff, 0);
        pub const COLH: Field = Field::new(0x20000000, 29);
        pub const RANK: Field = Field::new(0x10000000, 28);
        pub const ROW: Field = Field::new(0xfffc00, 10);
        pub const ROWH: Field = Field::new(0xc0000000, 30);
    }
    pub mod MC_BIST_RDATA_EDC {
        use super::Field;
        pub const EDC: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_RDATA_MASK {
        use super::Field;
        pub const MASK: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_RDATA_WORD0 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_RDATA_WORD1 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_RDATA_WORD2 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_RDATA_WORD3 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_RDATA_WORD4 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_RDATA_WORD5 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_RDATA_WORD6 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_RDATA_WORD7 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_BIST_SADDR {
        use super::Field;
        pub const BANK: Field = Field::new(0xf000000, 24);
        pub const COL: Field = Field::new(0x3ff, 0);
        pub const COLH: Field = Field::new(0x20000000, 29);
        pub const RANK: Field = Field::new(0x10000000, 28);
        pub const ROW: Field = Field::new(0xfffc00, 10);
        pub const ROWH: Field = Field::new(0xc0000000, 30);
    }
    pub mod MC_CG_CONFIG {
        use super::Field;
        pub const INDEX: Field = Field::new(0x3fffc0, 6);
        pub const MCDW_WR_ENABLE: Field = Field::new(0x1, 0);
        pub const MCDX_WR_ENABLE: Field = Field::new(0x2, 1);
        pub const MCDY_WR_ENABLE: Field = Field::new(0x4, 2);
        pub const MCDZ_WR_ENABLE: Field = Field::new(0x8, 3);
        pub const MC_RD_ENABLE: Field = Field::new(0x30, 4);
    }
    pub mod MC_CG_CONFIG_MCD {
        use super::Field;
        pub const INDEX: Field = Field::new(0x1fffe000, 13);
        pub const MCD0_WR_ENABLE: Field = Field::new(0x1, 0);
        pub const MCD1_WR_ENABLE: Field = Field::new(0x2, 1);
        pub const MCD2_WR_ENABLE: Field = Field::new(0x4, 2);
        pub const MCD3_WR_ENABLE: Field = Field::new(0x8, 3);
        pub const MCD4_WR_ENABLE: Field = Field::new(0x10, 4);
        pub const MCD5_WR_ENABLE: Field = Field::new(0x20, 5);
        pub const MCD6_WR_ENABLE: Field = Field::new(0x40, 6);
        pub const MCD7_WR_ENABLE: Field = Field::new(0x80, 7);
        pub const MC_RD_ENABLE: Field = Field::new(0x700, 8);
        pub const MC_RD_ENABLE_SUB: Field = Field::new(0x800, 11);
    }
    pub mod MC_CG_DATAPORT {
        use super::Field;
        pub const DATA_FIELD: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_CITF_CNTL {
        use super::Field;
        pub const CNTR_CHMAP_MODE: Field = Field::new(0x180, 7);
        pub const EXEMPTPM: Field = Field::new(0x8, 3);
        pub const GFX_IDLE_OVERRIDE: Field = Field::new(0x30, 4);
        pub const IGNOREPM: Field = Field::new(0x4, 2);
        pub const MCD_SRBM_MASK_ENABLE: Field = Field::new(0x40, 6);
        pub const REMOTE_RB_CONNECT_ENABLE: Field = Field::new(0x200, 9);
    }
    pub mod MC_CITF_CREDITS_ARB_RD {
        use super::Field;
        pub const HUB_PRI: Field = Field::new(0x2000000, 25);
        pub const LCL_PRI: Field = Field::new(0x1000000, 24);
        pub const READ_HUB: Field = Field::new(0xff00, 8);
        pub const READ_LCL: Field = Field::new(0xff, 0);
        pub const READ_PRI: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_CITF_CREDITS_ARB_RD2 {
        use super::Field;
        pub const READ_MED: Field = Field::new(0xff, 0);
    }
    pub mod MC_CITF_CREDITS_ARB_WR {
        use super::Field;
        pub const HUB_PRI: Field = Field::new(0x1000000, 24);
        pub const LCL_PRI: Field = Field::new(0x2000000, 25);
        pub const WRITE_HUB: Field = Field::new(0xff00, 8);
        pub const WRITE_LCL: Field = Field::new(0xff, 0);
        pub const WRITE_PRI: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_CITF_CREDITS_VM {
        use super::Field;
        pub const READ_ALL: Field = Field::new(0x3f, 0);
        pub const WRITE_ALL: Field = Field::new(0xfc0, 6);
    }
    pub mod MC_CITF_CREDITS_XBAR {
        use super::Field;
        pub const READ_LCL: Field = Field::new(0xff, 0);
        pub const WRITE_LCL: Field = Field::new(0xff00, 8);
    }
    pub mod MC_CITF_DAGB_CNTL {
        use super::Field;
        pub const CENTER_RD_MAX_BURST: Field = Field::new(0x1e, 1);
        pub const CENTER_WR_MAX_BURST: Field = Field::new(0x3c0, 6);
        pub const DISABLE_SELF_INIT: Field = Field::new(0x20, 5);
        pub const JUMP_AHEAD: Field = Field::new(0x1, 0);
    }
    pub mod MC_CITF_DAGB_DLY {
        use super::Field;
        pub const CLI: Field = Field::new(0x3f0000, 16);
        pub const DLY: Field = Field::new(0x1f, 0);
        pub const POS: Field = Field::new(0x3f000000, 24);
    }
    pub mod MC_CITF_INT_CREDITS {
        use super::Field;
        pub const CNTR_RD_HUB_HP: Field = Field::new(0xfc0000, 18);
        pub const CNTR_RD_HUB_LP: Field = Field::new(0x3f000, 12);
        pub const CNTR_RD_LCL: Field = Field::new(0x3f000000, 24);
        pub const REMRDRET: Field = Field::new(0x3f, 0);
    }
    pub mod MC_CITF_INT_CREDITS_WR {
        use super::Field;
        pub const CNTR_WR_HUB: Field = Field::new(0x3f, 0);
        pub const CNTR_WR_LCL: Field = Field::new(0xfc0, 6);
    }
    pub mod MC_CITF_MISC_RD_CG {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x40000, 18);
        pub const MEM_LS_ENABLE: Field = Field::new(0x80000, 19);
        pub const OFFDLY: Field = Field::new(0xfc0, 6);
        pub const ONDLY: Field = Field::new(0x3f, 0);
        pub const RDYDLY: Field = Field::new(0x3f000, 12);
    }
    pub mod MC_CITF_MISC_VM_CG {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x40000, 18);
        pub const MEM_LS_ENABLE: Field = Field::new(0x80000, 19);
        pub const OFFDLY: Field = Field::new(0xfc0, 6);
        pub const ONDLY: Field = Field::new(0x3f, 0);
        pub const RDYDLY: Field = Field::new(0x3f000, 12);
    }
    pub mod MC_CITF_MISC_WR_CG {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x40000, 18);
        pub const MEM_LS_ENABLE: Field = Field::new(0x80000, 19);
        pub const OFFDLY: Field = Field::new(0xfc0, 6);
        pub const ONDLY: Field = Field::new(0x3f, 0);
        pub const RDYDLY: Field = Field::new(0x3f000, 12);
    }
    pub mod MC_CITF_PERFCOUNTER0_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_CITF_PERFCOUNTER1_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_CITF_PERFCOUNTER2_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_CITF_PERFCOUNTER3_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_CITF_PERFCOUNTER_HI {
        use super::Field;
        pub const COMPARE_VALUE: Field = Field::new(0xffff0000, 16);
        pub const COUNTER_HI: Field = Field::new(0xffff, 0);
    }
    pub mod MC_CITF_PERFCOUNTER_LO {
        use super::Field;
        pub const COUNTER_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_CITF_PERFCOUNTER_RSLT_CNTL {
        use super::Field;
        pub const CLEAR_ALL: Field = Field::new(0x2000000, 25);
        pub const ENABLE_ANY: Field = Field::new(0x1000000, 24);
        pub const PERF_COUNTER_SELECT: Field = Field::new(0xf, 0);
        pub const START_TRIGGER: Field = Field::new(0xff00, 8);
        pub const STOP_ALL_ON_SATURATE: Field = Field::new(0x4000000, 26);
        pub const STOP_TRIGGER: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_CITF_PERF_MON_CNTL2 {
        use super::Field;
        pub const CID: Field = Field::new(0xff, 0);
    }
    pub mod MC_CITF_PERF_MON_RSLT2 {
        use super::Field;
        pub const CB_ATOM_BUSY: Field = Field::new(0x20000, 17);
        pub const CB_RD_BUSY: Field = Field::new(0x2, 1);
        pub const CB_WR_BUSY: Field = Field::new(0x80, 7);
        pub const DB_ATOM_BUSY: Field = Field::new(0x40000, 18);
        pub const DB_RD_BUSY: Field = Field::new(0x4, 2);
        pub const DB_WR_BUSY: Field = Field::new(0x100, 8);
        pub const SX_WR_BUSY: Field = Field::new(0x200, 9);
        pub const TC0_ATOM_BUSY: Field = Field::new(0x4000, 14);
        pub const TC0_RD_BUSY: Field = Field::new(0x8, 3);
        pub const TC0_WR_BUSY: Field = Field::new(0x800, 11);
        pub const TC1_ATOM_BUSY: Field = Field::new(0x8000, 15);
        pub const TC1_RD_BUSY: Field = Field::new(0x20, 5);
        pub const TC1_WR_BUSY: Field = Field::new(0x1000, 12);
        pub const TC2_ATOM_BUSY: Field = Field::new(0x10000, 16);
        pub const TC2_RD_BUSY: Field = Field::new(0x400, 10);
        pub const TC2_WR_BUSY: Field = Field::new(0x2000, 13);
        pub const VC0_RD_BUSY: Field = Field::new(0x10, 4);
        pub const VC1_RD_BUSY: Field = Field::new(0x40, 6);
    }
    pub mod MC_CITF_REMREQ {
        use super::Field;
        pub const CREDITS_ENABLE: Field = Field::new(0x4000, 14);
        pub const READ_CREDITS: Field = Field::new(0x7f, 0);
        pub const WRITE_CREDITS: Field = Field::new(0x3f80, 7);
    }
    pub mod MC_CITF_RET_MODE {
        use super::Field;
        pub const INORDER_RD: Field = Field::new(0x1, 0);
        pub const INORDER_WR: Field = Field::new(0x2, 1);
        pub const LCLPRI_RD: Field = Field::new(0x10, 4);
        pub const LCLPRI_WR: Field = Field::new(0x20, 5);
        pub const RDRET_STALL_EN: Field = Field::new(0x40, 6);
        pub const RDRET_STALL_THRESHOLD: Field = Field::new(0x7f80, 7);
        pub const REMPRI_RD: Field = Field::new(0x4, 2);
        pub const REMPRI_WR: Field = Field::new(0x8, 3);
    }
    pub mod MC_CITF_WTM_RD_CNTL {
        use super::Field;
        pub const DISABLE_LOCAL: Field = Field::new(0x2000000, 25);
        pub const DISABLE_REMOTE: Field = Field::new(0x1000000, 24);
        pub const GROUP0_DECREMENT: Field = Field::new(0x7, 0);
        pub const GROUP1_DECREMENT: Field = Field::new(0x38, 3);
        pub const GROUP2_DECREMENT: Field = Field::new(0x1c0, 6);
        pub const GROUP3_DECREMENT: Field = Field::new(0xe00, 9);
        pub const GROUP4_DECREMENT: Field = Field::new(0x7000, 12);
        pub const GROUP5_DECREMENT: Field = Field::new(0x38000, 15);
        pub const GROUP6_DECREMENT: Field = Field::new(0x1c0000, 18);
        pub const GROUP7_DECREMENT: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_CITF_WTM_WR_CNTL {
        use super::Field;
        pub const DISABLE_LOCAL: Field = Field::new(0x2000000, 25);
        pub const DISABLE_REMOTE: Field = Field::new(0x1000000, 24);
        pub const GROUP0_DECREMENT: Field = Field::new(0x7, 0);
        pub const GROUP1_DECREMENT: Field = Field::new(0x38, 3);
        pub const GROUP2_DECREMENT: Field = Field::new(0x1c0, 6);
        pub const GROUP3_DECREMENT: Field = Field::new(0xe00, 9);
        pub const GROUP4_DECREMENT: Field = Field::new(0x7000, 12);
        pub const GROUP5_DECREMENT: Field = Field::new(0x38000, 15);
        pub const GROUP6_DECREMENT: Field = Field::new(0x1c0000, 18);
        pub const GROUP7_DECREMENT: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_CITF_XTRA_ENABLE {
        use super::Field;
        pub const ARB_DBG: Field = Field::new(0xf00, 8);
        pub const CB0_CID_CNTL_ENABLE: Field = Field::new(0x2000000, 25);
        pub const CB0_CONNECT_CNTL: Field = Field::new(0x6000, 13);
        pub const CB1_CID_CNTL_ENABLE: Field = Field::new(0x8000000, 27);
        pub const CB1_CONNECT_CNTL: Field = Field::new(0x60000, 17);
        pub const CB1_RD: Field = Field::new(0x1, 0);
        pub const CB1_WR: Field = Field::new(0x2, 1);
        pub const DB0_CID_CNTL_ENABLE: Field = Field::new(0x4000000, 26);
        pub const DB0_CONNECT_CNTL: Field = Field::new(0x18000, 15);
        pub const DB1_CID_CNTL_ENABLE: Field = Field::new(0x10000000, 28);
        pub const DB1_CONNECT_CNTL: Field = Field::new(0x180000, 19);
        pub const DB1_RD: Field = Field::new(0x4, 2);
        pub const DB1_WR: Field = Field::new(0x8, 3);
        pub const TC0_CONNECT_CNTL: Field = Field::new(0x600000, 21);
        pub const TC1_CONNECT_CNTL: Field = Field::new(0x1800000, 23);
        pub const TC2_RD: Field = Field::new(0x10, 4);
        pub const TC2_REPAIR_ENABLE: Field = Field::new(0x60000000, 29);
        pub const TC2_WR: Field = Field::new(0x1000, 12);
    }
    pub mod MC_CONFIG {
        use super::Field;
        pub const MCC_INDEX_MODE_ENABLE: Field = Field::new(0x80000000, 31);
        pub const MCDS_WR_ENABLE: Field = Field::new(0x10, 4);
        pub const MCDT_WR_ENABLE: Field = Field::new(0x20, 5);
        pub const MCDU_WR_ENABLE: Field = Field::new(0x40, 6);
        pub const MCDV_WR_ENABLE: Field = Field::new(0x80, 7);
        pub const MCDW_WR_ENABLE: Field = Field::new(0x1, 0);
        pub const MCDX_WR_ENABLE: Field = Field::new(0x2, 1);
        pub const MCDY_WR_ENABLE: Field = Field::new(0x4, 2);
        pub const MCDZ_WR_ENABLE: Field = Field::new(0x8, 3);
        pub const MC_RD_ENABLE: Field = Field::new(0x700, 8);
    }
    pub mod MC_CONFIG_MCD {
        use super::Field;
        pub const ARB0_WR_ENABLE: Field = Field::new(0x1000, 12);
        pub const ARB1_WR_ENABLE: Field = Field::new(0x2000, 13);
        pub const MCD0_WR_ENABLE: Field = Field::new(0x1, 0);
        pub const MCD1_WR_ENABLE: Field = Field::new(0x2, 1);
        pub const MCD2_WR_ENABLE: Field = Field::new(0x4, 2);
        pub const MCD3_WR_ENABLE: Field = Field::new(0x8, 3);
        pub const MCD4_WR_ENABLE: Field = Field::new(0x10, 4);
        pub const MCD5_WR_ENABLE: Field = Field::new(0x20, 5);
        pub const MCD6_WR_ENABLE: Field = Field::new(0x40, 6);
        pub const MCD7_WR_ENABLE: Field = Field::new(0x80, 7);
        pub const MCD_INDEX_MODE_ENABLE: Field = Field::new(0x80000000, 31);
        pub const MC_RD_ENABLE: Field = Field::new(0x700, 8);
        pub const MC_RD_ENABLE_SUB: Field = Field::new(0x800, 11);
    }
    pub mod MC_DLB_CONFIG0 {
        use super::Field;
        pub const CONF_AUTO_EN: Field = Field::new(0x4, 2);
        pub const CONF_EN_CH0: Field = Field::new(0x1, 0);
        pub const CONF_EN_CH1: Field = Field::new(0x2, 1);
        pub const MASK: Field = Field::new(0xf0, 4);
        pub const PTR: Field = Field::new(0x3ff00, 8);
    }
    pub mod MC_DLB_CONFIG1 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_DLB_MISCCTRL0 {
        use super::Field;
        pub const ADR_STATUS_SEL: Field = Field::new(0x8, 3);
        pub const DATA_SEL: Field = Field::new(0xf0, 4);
        pub const LOAD_DATA_SEL: Field = Field::new(0x2, 1);
        pub const LOAD_UDD: Field = Field::new(0x4, 2);
        pub const PRBS_CHK_LOAD_CNT: Field = Field::new(0x7f00, 8);
        pub const UDD: Field = Field::new(0xffff0000, 16);
        pub const UDD_ON_STATUS_BITS: Field = Field::new(0x1, 0);
    }
    pub mod MC_DLB_MISCCTRL1 {
        use super::Field;
        pub const PRBS_ERR_CNT_LIMIT: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_DLB_MISCCTRL2 {
        use super::Field;
        pub const GRAY_CODE_EN: Field = Field::new(0x4000000, 26);
        pub const PRBS15_MODE: Field = Field::new(0x40000, 18);
        pub const PRBS23_MODE: Field = Field::new(0x80000, 19);
        pub const PRBS_FREERUN: Field = Field::new(0x20000, 17);
        pub const PRBS_RUN_LENGTH: Field = Field::new(0x1ffff, 0);
        pub const SEL_AC_PRBS_CHK: Field = Field::new(0x20000000, 29);
        pub const SEL_PHY_PRBS_CHK: Field = Field::new(0x10000000, 28);
        pub const STATUS_SEL: Field = Field::new(0x40000000, 30);
        pub const STOP_CLK: Field = Field::new(0x200000, 21);
        pub const STOP_ON_NEXT_ERR: Field = Field::new(0x100000, 20);
        pub const SWEEP_DLY: Field = Field::new(0x3000000, 24);
    }
    pub mod MC_DLB_SETUP {
        use super::Field;
        pub const CHK_DATA_BITS: Field = Field::new(0xff0000, 16);
        pub const DLB_CONFIG_EN: Field = Field::new(0x8, 3);
        pub const DLB_EN: Field = Field::new(0x1, 0);
        pub const DLB_FIFO_EN: Field = Field::new(0x2, 1);
        pub const DLB_PRBS_EN: Field = Field::new(0x10, 4);
        pub const DLB_STATUS_EN: Field = Field::new(0x4, 2);
        pub const MEM_BIT_SEL: Field = Field::new(0x1f000000, 24);
        pub const PRBS_CHK_RST: Field = Field::new(0x40, 6);
        pub const PRBS_GEN_RST: Field = Field::new(0x20, 5);
        pub const PRBS_PHY_RST: Field = Field::new(0x80, 7);
        pub const QDR_MODE: Field = Field::new(0x100, 8);
        pub const RXTXLP_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod MC_DLB_SETUPFIFO {
        use super::Field;
        pub const BOTH_FIFO_RST: Field = Field::new(0x4, 2);
        pub const DELAY_RD_FIFO_PTR: Field = Field::new(0x1c00, 10);
        pub const OUTPUT_EN_RST: Field = Field::new(0x40, 6);
        pub const READ_FIFO_RST: Field = Field::new(0x2, 1);
        pub const SHIFT_WR_FIFO_PTR: Field = Field::new(0x300, 8);
        pub const STROBE: Field = Field::new(0xf0000, 16);
        pub const SYNC_RST: Field = Field::new(0x8, 3);
        pub const SYNC_RST_MASK: Field = Field::new(0x30, 4);
        pub const WRITE_FIFO_RST: Field = Field::new(0x1, 0);
    }
    pub mod MC_DLB_SETUPSWEEP {
        use super::Field;
        pub const CONFIG: Field = Field::new(0x2, 1);
        pub const DLLDLY: Field = Field::new(0xf0, 4);
        pub const DLLSTEPS: Field = Field::new(0x1f00, 8);
        pub const DLL_RST: Field = Field::new(0x1, 0);
        pub const MASTER: Field = Field::new(0x4, 2);
    }
    pub mod MC_DLB_STATUS {
        use super::Field;
        pub const LOCK: Field = Field::new(0xf0, 4);
        pub const STICK_ERROR: Field = Field::new(0xf, 0);
        pub const SWEEP_DONE: Field = Field::new(0xf00, 8);
    }
    pub mod MC_DLB_STATUS_MISC0 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_DLB_STATUS_MISC1 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_DLB_STATUS_MISC2 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_DLB_STATUS_MISC3 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_DLB_STATUS_MISC4 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_DLB_STATUS_MISC5 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_DLB_STATUS_MISC6 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_DLB_STATUS_MISC7 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_DLB_WRITE_MASK {
        use super::Field;
        pub const BIT_MASK: Field = Field::new(0x3fffff, 0);
        pub const CH_MASK: Field = Field::new(0xf000000, 24);
    }
    pub mod MC_HUB_MISC_ATOMIC_IDLE_STATUS {
        use super::Field;
        pub const OUTSTANDING_ACP_ATOMIC: Field = Field::new(0x800, 11);
        pub const OUTSTANDING_DISP_ATOMIC: Field = Field::new(0x10, 4);
        pub const OUTSTANDING_GFX_ATOMIC: Field = Field::new(0x1, 0);
        pub const OUTSTANDING_HDP_ATOMIC: Field = Field::new(0x80, 7);
        pub const OUTSTANDING_ISP_ATOMIC: Field = Field::new(0x4000, 14);
        pub const OUTSTANDING_OTH_ATOMIC: Field = Field::new(0x100, 8);
        pub const OUTSTANDING_RLC_ATOMIC: Field = Field::new(0x2, 1);
        pub const OUTSTANDING_SAMMSP_ATOMIC: Field = Field::new(0x1000, 12);
        pub const OUTSTANDING_SDMA0_ATOMIC: Field = Field::new(0x4, 2);
        pub const OUTSTANDING_SDMA1_ATOMIC: Field = Field::new(0x8, 3);
        pub const OUTSTANDING_SMU_ATOMIC: Field = Field::new(0x40, 6);
        pub const OUTSTANDING_TLS_ATOMIC: Field = Field::new(0x200000, 21);
        pub const OUTSTANDING_TLS_READ: Field = Field::new(0x80000, 19);
        pub const OUTSTANDING_TLS_WRITE: Field = Field::new(0x100000, 20);
        pub const OUTSTANDING_UVD_ATOMIC: Field = Field::new(0x20, 5);
        pub const OUTSTANDING_VCE_ATOMIC: Field = Field::new(0x400, 10);
        pub const OUTSTANDING_VIN0_ATOMIC: Field = Field::new(0x40000, 18);
        pub const OUTSTANDING_VIN0_READ: Field = Field::new(0x10000, 16);
        pub const OUTSTANDING_VIN0_WRITE: Field = Field::new(0x20000, 17);
        pub const OUTSTANDING_VMC_ATOMIC: Field = Field::new(0x200, 9);
        pub const OUTSTANDING_VP8_ATOMIC: Field = Field::new(0x8000, 15);
        pub const OUTSTANDING_XDMA_ATOMIC: Field = Field::new(0x2000, 13);
    }
    pub mod MC_HUB_MISC_FRAMING {
        use super::Field;
        pub const BITS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_HUB_MISC_HUB_CG {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x40000, 18);
        pub const MEM_LS_ENABLE: Field = Field::new(0x80000, 19);
        pub const OFFDLY: Field = Field::new(0xfc0, 6);
        pub const ONDLY: Field = Field::new(0x3f, 0);
        pub const RDYDLY: Field = Field::new(0x3f000, 12);
    }
    pub mod MC_HUB_MISC_IDLE_STATUS {
        use super::Field;
        pub const OUTSTANDING_ACP_READ: Field = Field::new(0x400000, 22);
        pub const OUTSTANDING_ACP_WRITE: Field = Field::new(0x800000, 23);
        pub const OUTSTANDING_DISP_READ: Field = Field::new(0x100, 8);
        pub const OUTSTANDING_DISP_WRITE: Field = Field::new(0x200, 9);
        pub const OUTSTANDING_GFX_READ: Field = Field::new(0x1, 0);
        pub const OUTSTANDING_GFX_WRITE: Field = Field::new(0x2, 1);
        pub const OUTSTANDING_HDP_READ: Field = Field::new(0x4000, 14);
        pub const OUTSTANDING_HDP_WRITE: Field = Field::new(0x8000, 15);
        pub const OUTSTANDING_ISP_READ: Field = Field::new(0x10000000, 28);
        pub const OUTSTANDING_ISP_WRITE: Field = Field::new(0x20000000, 29);
        pub const OUTSTANDING_OTH_READ: Field = Field::new(0x10000, 16);
        pub const OUTSTANDING_OTH_WRITE: Field = Field::new(0x20000, 17);
        pub const OUTSTANDING_RLC_READ: Field = Field::new(0x4, 2);
        pub const OUTSTANDING_RLC_WRITE: Field = Field::new(0x8, 3);
        pub const OUTSTANDING_SAMMSP_READ: Field = Field::new(0x1000000, 24);
        pub const OUTSTANDING_SAMMSP_WRITE: Field = Field::new(0x2000000, 25);
        pub const OUTSTANDING_SDMA0_READ: Field = Field::new(0x10, 4);
        pub const OUTSTANDING_SDMA0_WRITE: Field = Field::new(0x20, 5);
        pub const OUTSTANDING_SDMA1_READ: Field = Field::new(0x40, 6);
        pub const OUTSTANDING_SDMA1_WRITE: Field = Field::new(0x80, 7);
        pub const OUTSTANDING_SMU_READ: Field = Field::new(0x1000, 12);
        pub const OUTSTANDING_SMU_WRITE: Field = Field::new(0x2000, 13);
        pub const OUTSTANDING_UVD_READ: Field = Field::new(0x400, 10);
        pub const OUTSTANDING_UVD_WRITE: Field = Field::new(0x800, 11);
        pub const OUTSTANDING_VCE_READ: Field = Field::new(0x100000, 20);
        pub const OUTSTANDING_VCE_WRITE: Field = Field::new(0x200000, 21);
        pub const OUTSTANDING_VMC_READ: Field = Field::new(0x40000, 18);
        pub const OUTSTANDING_VMC_WRITE: Field = Field::new(0x80000, 19);
        pub const OUTSTANDING_VP8_READ: Field = Field::new(0x40000000, 30);
        pub const OUTSTANDING_VP8_WRITE: Field = Field::new(0x80000000, 31);
        pub const OUTSTANDING_XDMA_READ: Field = Field::new(0x4000000, 26);
        pub const OUTSTANDING_XDMA_WRITE: Field = Field::new(0x8000000, 27);
    }
    pub mod MC_HUB_MISC_OVERRIDE {
        use super::Field;
        pub const IDLE: Field = Field::new(0x3, 0);
    }
    pub mod MC_HUB_MISC_POWER {
        use super::Field;
        pub const PM_BLACKOUT_CNTL: Field = Field::new(0x18, 3);
        pub const SRBM_GATE_OVERRIDE: Field = Field::new(0x4, 2);
    }
    pub mod MC_HUB_MISC_SIP_CG {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x40000, 18);
        pub const MEM_LS_ENABLE: Field = Field::new(0x80000, 19);
        pub const OFFDLY: Field = Field::new(0xfc0, 6);
        pub const ONDLY: Field = Field::new(0x3f, 0);
        pub const RDYDLY: Field = Field::new(0x3f000, 12);
    }
    pub mod MC_HUB_MISC_STATUS {
        use super::Field;
        pub const ATOMIC_DEADLOCK_WARNING: Field = Field::new(0x40000, 18);
        pub const GFX_BUSY: Field = Field::new(0x80000, 19);
        pub const OUTSTANDING_ATOMIC: Field = Field::new(0x4, 2);
        pub const OUTSTANDING_HUB_ATOMIC_REQ: Field = Field::new(0x80, 7);
        pub const OUTSTANDING_HUB_ATOMIC_RET: Field = Field::new(0x100, 8);
        pub const OUTSTANDING_HUB_RDREQ: Field = Field::new(0x8, 3);
        pub const OUTSTANDING_HUB_RDRET: Field = Field::new(0x10, 4);
        pub const OUTSTANDING_HUB_WRREQ: Field = Field::new(0x20, 5);
        pub const OUTSTANDING_HUB_WRRET: Field = Field::new(0x40, 6);
        pub const OUTSTANDING_MCD_ATOMIC: Field = Field::new(0x4000, 14);
        pub const OUTSTANDING_MCD_READ: Field = Field::new(0x1000, 12);
        pub const OUTSTANDING_MCD_WRITE: Field = Field::new(0x2000, 13);
        pub const OUTSTANDING_READ: Field = Field::new(0x1, 0);
        pub const OUTSTANDING_RPB_ATOMIC: Field = Field::new(0x800, 11);
        pub const OUTSTANDING_RPB_READ: Field = Field::new(0x200, 9);
        pub const OUTSTANDING_RPB_WRITE: Field = Field::new(0x400, 10);
        pub const OUTSTANDING_WRITE: Field = Field::new(0x2, 1);
        pub const READ_DEADLOCK_WARNING: Field = Field::new(0x20000, 17);
        pub const RPB_BUSY: Field = Field::new(0x8000, 15);
        pub const WRITE_DEADLOCK_WARNING: Field = Field::new(0x10000, 16);
    }
    pub mod MC_HUB_MISC_VM_CG {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x40000, 18);
        pub const MEM_LS_ENABLE: Field = Field::new(0x80000, 19);
        pub const OFFDLY: Field = Field::new(0xfc0, 6);
        pub const ONDLY: Field = Field::new(0x3f, 0);
        pub const RDYDLY: Field = Field::new(0x3f000, 12);
    }
    pub mod MC_HUB_PERFCOUNTER0_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_HUB_PERFCOUNTER1_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_HUB_PERFCOUNTER2_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_HUB_PERFCOUNTER3_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_HUB_PERFCOUNTER_HI {
        use super::Field;
        pub const COMPARE_VALUE: Field = Field::new(0xffff0000, 16);
        pub const COUNTER_HI: Field = Field::new(0xffff, 0);
    }
    pub mod MC_HUB_PERFCOUNTER_LO {
        use super::Field;
        pub const COUNTER_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_HUB_PERFCOUNTER_RSLT_CNTL {
        use super::Field;
        pub const CLEAR_ALL: Field = Field::new(0x2000000, 25);
        pub const ENABLE_ANY: Field = Field::new(0x1000000, 24);
        pub const PERF_COUNTER_SELECT: Field = Field::new(0xf, 0);
        pub const START_TRIGGER: Field = Field::new(0xff00, 8);
        pub const STOP_ALL_ON_SATURATE: Field = Field::new(0x4000000, 26);
        pub const STOP_TRIGGER: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_HUB_RDREQ_ACPG {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const PRIORITY_DISABLE: Field = Field::new(0x20000, 17);
        pub const STALL_FILTER_ENABLE: Field = Field::new(0x40000, 18);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const STALL_THRESHOLD: Field = Field::new(0x1f80000, 19);
    }
    pub mod MC_HUB_RDREQ_ACPG_LIMIT {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x3, 0);
        pub const LIMIT_COUNT: Field = Field::new(0x7c, 2);
    }
    pub mod MC_HUB_RDREQ_ACPO {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const PRIORITY_DISABLE: Field = Field::new(0x20000, 17);
        pub const STALL_FILTER_ENABLE: Field = Field::new(0x40000, 18);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const STALL_THRESHOLD: Field = Field::new(0x1f80000, 19);
    }
    pub mod MC_HUB_RDREQ_BYPASS_GBL0 {
        use super::Field;
        pub const CID1: Field = Field::new(0x1fe, 1);
        pub const CID2: Field = Field::new(0x1fe00, 9);
        pub const ENABLE: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_RDREQ_CNTL {
        use super::Field;
        pub const ACPG_HP_TO_MCD_OVERRIDE: Field = Field::new(0x1000000, 24);
        pub const BREAK_HDP_DEADLOCK: Field = Field::new(0x2000, 13);
        pub const DEBUG_REG: Field = Field::new(0x1fc000, 14);
        pub const DISABLE_SELF_INIT_GBL0: Field = Field::new(0x200000, 21);
        pub const DISABLE_SELF_INIT_GBL1: Field = Field::new(0x400000, 22);
        pub const DMIF_URG_THRESHOLD: Field = Field::new(0x78000000, 27);
        pub const GBL0_PRI_ENABLE: Field = Field::new(0x2000000, 25);
        pub const JUMPAHEAD_GBL0: Field = Field::new(0x4, 2);
        pub const JUMPAHEAD_GBL1: Field = Field::new(0x8, 3);
        pub const MCDS_STALL_MODE: Field = Field::new(0x200, 9);
        pub const MCDT_STALL_MODE: Field = Field::new(0x400, 10);
        pub const MCDU_STALL_MODE: Field = Field::new(0x800, 11);
        pub const MCDV_STALL_MODE: Field = Field::new(0x1000, 12);
        pub const MCDW_STALL_MODE: Field = Field::new(0x20, 5);
        pub const MCDX_STALL_MODE: Field = Field::new(0x40, 6);
        pub const MCDY_STALL_MODE: Field = Field::new(0x80, 7);
        pub const MCDZ_STALL_MODE: Field = Field::new(0x100, 8);
        pub const OVERRIDE_STALL_ENABLE: Field = Field::new(0x10, 4);
        pub const PWRXPRESS_MODE: Field = Field::new(0x800000, 23);
        pub const REMOTE_BLACKOUT: Field = Field::new(0x1, 0);
        pub const UVD_TRANSCODE_ENABLE: Field = Field::new(0x4000000, 26);
    }
    pub mod MC_HUB_RDREQ_CREDITS {
        use super::Field;
        pub const STOR0: Field = Field::new(0xff0000, 16);
        pub const STOR1: Field = Field::new(0xff000000, 24);
        pub const VM0: Field = Field::new(0xff, 0);
        pub const VM1: Field = Field::new(0xff00, 8);
    }
    pub mod MC_HUB_RDREQ_CREDITS2 {
        use super::Field;
        pub const STOR0_PRI: Field = Field::new(0xff, 0);
        pub const STOR1_PRI: Field = Field::new(0xff00, 8);
    }
    pub mod MC_HUB_RDREQ_DMIF {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_DMIF_LIMIT {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x3, 0);
        pub const LIMIT_COUNT: Field = Field::new(0x7c, 2);
    }
    pub mod MC_HUB_RDREQ_GBL0 {
        use super::Field;
        pub const STALL_THRESHOLD: Field = Field::new(0xff, 0);
        pub const STALL_THRESHOLD_PRI: Field = Field::new(0xff00, 8);
    }
    pub mod MC_HUB_RDREQ_GBL1 {
        use super::Field;
        pub const STALL_THRESHOLD: Field = Field::new(0xff, 0);
        pub const STALL_THRESHOLD_PRI: Field = Field::new(0xff00, 8);
    }
    pub mod MC_HUB_RDREQ_HDP {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_ISP_CCPU {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const PRIORITY_DISABLE: Field = Field::new(0x20000, 17);
        pub const STALL_FILTER_ENABLE: Field = Field::new(0x40000, 18);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const STALL_THRESHOLD: Field = Field::new(0x1f80000, 19);
    }
    pub mod MC_HUB_RDREQ_ISP_MPM {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const PRIORITY_DISABLE: Field = Field::new(0x20000, 17);
        pub const STALL_FILTER_ENABLE: Field = Field::new(0x40000, 18);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const STALL_THRESHOLD: Field = Field::new(0x1f80000, 19);
    }
    pub mod MC_HUB_RDREQ_ISP_SPM {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const PRIORITY_DISABLE: Field = Field::new(0x20000, 17);
        pub const STALL_FILTER_ENABLE: Field = Field::new(0x40000, 18);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const STALL_THRESHOLD: Field = Field::new(0x1f80000, 19);
    }
    pub mod MC_HUB_RDREQ_MCDS {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x3f800, 11);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const BUS: Field = Field::new(0x4, 2);
        pub const DISPLAY_CREDITS: Field = Field::new(0x1fc0000, 18);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x780, 7);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const MED_CREDITS: Field = Field::new(0xfe000000, 25);
    }
    pub mod MC_HUB_RDREQ_MCDT {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x3f800, 11);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const BUS: Field = Field::new(0x4, 2);
        pub const DISPLAY_CREDITS: Field = Field::new(0x1fc0000, 18);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x780, 7);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const MED_CREDITS: Field = Field::new(0xfe000000, 25);
    }
    pub mod MC_HUB_RDREQ_MCDU {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x3f800, 11);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const BUS: Field = Field::new(0x4, 2);
        pub const DISPLAY_CREDITS: Field = Field::new(0x1fc0000, 18);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x780, 7);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const MED_CREDITS: Field = Field::new(0xfe000000, 25);
    }
    pub mod MC_HUB_RDREQ_MCDV {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x3f800, 11);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const BUS: Field = Field::new(0x4, 2);
        pub const DISPLAY_CREDITS: Field = Field::new(0x1fc0000, 18);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x780, 7);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const MED_CREDITS: Field = Field::new(0xfe000000, 25);
    }
    pub mod MC_HUB_RDREQ_MCDW {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x3f800, 11);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const BUS: Field = Field::new(0x4, 2);
        pub const DISPLAY_CREDITS: Field = Field::new(0x1fc0000, 18);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x780, 7);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const MED_CREDITS: Field = Field::new(0xfe000000, 25);
    }
    pub mod MC_HUB_RDREQ_MCDX {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x3f800, 11);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const BUS: Field = Field::new(0x4, 2);
        pub const DISPLAY_CREDITS: Field = Field::new(0x1fc0000, 18);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x780, 7);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const MED_CREDITS: Field = Field::new(0xfe000000, 25);
    }
    pub mod MC_HUB_RDREQ_MCDY {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x3f800, 11);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const BUS: Field = Field::new(0x4, 2);
        pub const DISPLAY_CREDITS: Field = Field::new(0x1fc0000, 18);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x780, 7);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const MED_CREDITS: Field = Field::new(0xfe000000, 25);
    }
    pub mod MC_HUB_RDREQ_MCDZ {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x3f800, 11);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const BUS: Field = Field::new(0x4, 2);
        pub const DISPLAY_CREDITS: Field = Field::new(0x1fc0000, 18);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x780, 7);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const MED_CREDITS: Field = Field::new(0xfe000000, 25);
    }
    pub mod MC_HUB_RDREQ_MCIF {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_RLC {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_SAMMSP {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_SDMA0 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_SDMA1 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_SEM {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_SIP {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x7f, 0);
        pub const DISPLAY_CREDITS: Field = Field::new(0x7f00, 8);
        pub const MED_CREDIT_SEL: Field = Field::new(0x80, 7);
    }
    pub mod MC_HUB_RDREQ_SMU {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_STATUS {
        use super::Field;
        pub const GBL0_BYPASS_STOR_FULL: Field = Field::new(0x800, 11);
        pub const GBL0_STOR_FULL: Field = Field::new(0x400, 10);
        pub const GBL0_VM_FULL: Field = Field::new(0x200, 9);
        pub const GBL1_BYPASS_STOR_FULL: Field = Field::new(0x4000, 14);
        pub const GBL1_STOR_FULL: Field = Field::new(0x2000, 13);
        pub const GBL1_VM_FULL: Field = Field::new(0x1000, 12);
        pub const MCDS_RD_AVAIL: Field = Field::new(0x20, 5);
        pub const MCDT_RD_AVAIL: Field = Field::new(0x40, 6);
        pub const MCDU_RD_AVAIL: Field = Field::new(0x80, 7);
        pub const MCDV_RD_AVAIL: Field = Field::new(0x100, 8);
        pub const MCDW_RD_AVAIL: Field = Field::new(0x2, 1);
        pub const MCDX_RD_AVAIL: Field = Field::new(0x4, 2);
        pub const MCDY_RD_AVAIL: Field = Field::new(0x8, 3);
        pub const MCDZ_RD_AVAIL: Field = Field::new(0x10, 4);
        pub const PWRXPRESS_ERR: Field = Field::new(0x8000, 15);
        pub const SIP_AVAIL: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_RDREQ_TLS {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_UMC {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const VM_BYPASS: Field = Field::new(0x10000, 16);
    }
    pub mod MC_HUB_RDREQ_UVD {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const VM_BYPASS: Field = Field::new(0x10000, 16);
    }
    pub mod MC_HUB_RDREQ_VCE0 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const VM_BYPASS: Field = Field::new(0x10000, 16);
    }
    pub mod MC_HUB_RDREQ_VCE1 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const VM_BYPASS: Field = Field::new(0x10000, 16);
    }
    pub mod MC_HUB_RDREQ_VCEU0 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_VCEU1 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_VMC {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_VP8 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_VP8U {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_RDREQ_WTM_CNTL {
        use super::Field;
        pub const GROUP0_DECREMENT: Field = Field::new(0x7, 0);
        pub const GROUP1_DECREMENT: Field = Field::new(0x38, 3);
        pub const GROUP2_DECREMENT: Field = Field::new(0x1c0, 6);
        pub const GROUP3_DECREMENT: Field = Field::new(0xe00, 9);
        pub const GROUP4_DECREMENT: Field = Field::new(0x7000, 12);
        pub const GROUP5_DECREMENT: Field = Field::new(0x38000, 15);
        pub const GROUP6_DECREMENT: Field = Field::new(0x1c0000, 18);
        pub const GROUP7_DECREMENT: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_HUB_RDREQ_XDMAM {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_HUB_SHARED_DAGB_DLY {
        use super::Field;
        pub const CLI: Field = Field::new(0x3f0000, 16);
        pub const DLY: Field = Field::new(0x3f, 0);
        pub const POS: Field = Field::new(0x1f000000, 24);
    }
    pub mod MC_HUB_WDP_ACPG {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const PRIORITY_DISABLE: Field = Field::new(0x40000, 18);
        pub const STALL_FILTER_ENABLE: Field = Field::new(0x80000, 19);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const STALL_THRESHOLD: Field = Field::new(0x3f00000, 20);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_ACPO {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const PRIORITY_DISABLE: Field = Field::new(0x40000, 18);
        pub const STALL_FILTER_ENABLE: Field = Field::new(0x80000, 19);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const STALL_THRESHOLD: Field = Field::new(0x3f00000, 20);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_BP {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const RDRET: Field = Field::new(0x3fffe, 1);
        pub const WRREQ: Field = Field::new(0x3ffc0000, 18);
    }
    pub mod MC_HUB_WDP_BP2 {
        use super::Field;
        pub const RDRET: Field = Field::new(0xffff, 0);
    }
    pub mod MC_HUB_WDP_BYPASS_GBL0 {
        use super::Field;
        pub const CID1: Field = Field::new(0x1fe, 1);
        pub const CID2: Field = Field::new(0x1fe00, 9);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const HDP_PRIORITY_TIME: Field = Field::new(0xfe0000, 17);
        pub const OTH_PRIORITY_TIME: Field = Field::new(0x7f000000, 24);
    }
    pub mod MC_HUB_WDP_BYPASS_GBL1 {
        use super::Field;
        pub const CID1: Field = Field::new(0x1fe, 1);
        pub const CID2: Field = Field::new(0x1fe00, 9);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const HDP_PRIORITY_TIME: Field = Field::new(0xfe0000, 17);
        pub const OTH_PRIORITY_TIME: Field = Field::new(0x7f000000, 24);
    }
    pub mod MC_HUB_WDP_CNTL {
        use super::Field;
        pub const DEBUG_REG: Field = Field::new(0x1fe0, 5);
        pub const DISABLE_SELF_INIT_GBL0: Field = Field::new(0x2000, 13);
        pub const DISABLE_SELF_INIT_GBL1: Field = Field::new(0x4000, 14);
        pub const DISABLE_SELF_INIT_INTERNAL: Field = Field::new(0x8000, 15);
        pub const DISP_WAIT_EOP: Field = Field::new(0x40000, 18);
        pub const FAIR_CH_SW: Field = Field::new(0x10000, 16);
        pub const IH_PHYSADDR_ENABLE: Field = Field::new(0x800000, 23);
        pub const JUMPAHEAD_GBL0: Field = Field::new(0x2, 1);
        pub const JUMPAHEAD_GBL1: Field = Field::new(0x4, 2);
        pub const JUMPAHEAD_INTERNAL: Field = Field::new(0x8, 3);
        pub const LCLWRREQ_BYPASS: Field = Field::new(0x20000, 17);
        pub const MCD_WAIT_EOP: Field = Field::new(0x80000, 19);
        pub const OVERRIDE_STALL_ENABLE: Field = Field::new(0x10, 4);
        pub const SIP_WAIT_EOP: Field = Field::new(0x100000, 20);
        pub const UVD_VCE_WRITE_PRI_EN: Field = Field::new(0x200000, 21);
        pub const WRITE_PRI_EN: Field = Field::new(0x400000, 22);
    }
    pub mod MC_HUB_WDP_CREDITS {
        use super::Field;
        pub const STOR0: Field = Field::new(0xff0000, 16);
        pub const STOR1: Field = Field::new(0xff000000, 24);
        pub const VM0: Field = Field::new(0xff, 0);
        pub const VM1: Field = Field::new(0xff00, 8);
    }
    pub mod MC_HUB_WDP_CREDITS2 {
        use super::Field;
        pub const STOR0_PRI: Field = Field::new(0xff, 0);
        pub const STOR1_PRI: Field = Field::new(0xff00, 8);
        pub const VM2: Field = Field::new(0xff0000, 16);
        pub const VM3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_HUB_WDP_CREDITS3 {
        use super::Field;
        pub const STOR0_URG: Field = Field::new(0xff, 0);
        pub const STOR1_URG: Field = Field::new(0xff00, 8);
    }
    pub mod MC_HUB_WDP_CREDITS_MCDS {
        use super::Field;
        pub const WR_PRI: Field = Field::new(0x7f, 0);
        pub const WR_PRI_STALL_THRESHOLD: Field = Field::new(0x3f80, 7);
        pub const WR_URG: Field = Field::new(0x1fc000, 14);
        pub const WR_URG_STALL_THRESHOLD: Field = Field::new(0xfe00000, 21);
    }
    pub mod MC_HUB_WDP_CREDITS_MCDT {
        use super::Field;
        pub const WR_PRI: Field = Field::new(0x7f, 0);
        pub const WR_PRI_STALL_THRESHOLD: Field = Field::new(0x3f80, 7);
        pub const WR_URG: Field = Field::new(0x1fc000, 14);
        pub const WR_URG_STALL_THRESHOLD: Field = Field::new(0xfe00000, 21);
    }
    pub mod MC_HUB_WDP_CREDITS_MCDU {
        use super::Field;
        pub const WR_PRI: Field = Field::new(0x7f, 0);
        pub const WR_PRI_STALL_THRESHOLD: Field = Field::new(0x3f80, 7);
        pub const WR_URG: Field = Field::new(0x1fc000, 14);
        pub const WR_URG_STALL_THRESHOLD: Field = Field::new(0xfe00000, 21);
    }
    pub mod MC_HUB_WDP_CREDITS_MCDV {
        use super::Field;
        pub const WR_PRI: Field = Field::new(0x7f, 0);
        pub const WR_PRI_STALL_THRESHOLD: Field = Field::new(0x3f80, 7);
        pub const WR_URG: Field = Field::new(0x1fc000, 14);
        pub const WR_URG_STALL_THRESHOLD: Field = Field::new(0xfe00000, 21);
    }
    pub mod MC_HUB_WDP_CREDITS_MCDW {
        use super::Field;
        pub const WR_PRI: Field = Field::new(0x7f, 0);
        pub const WR_PRI_STALL_THRESHOLD: Field = Field::new(0x3f80, 7);
        pub const WR_URG: Field = Field::new(0x1fc000, 14);
        pub const WR_URG_STALL_THRESHOLD: Field = Field::new(0xfe00000, 21);
    }
    pub mod MC_HUB_WDP_CREDITS_MCDX {
        use super::Field;
        pub const WR_PRI: Field = Field::new(0x7f, 0);
        pub const WR_PRI_STALL_THRESHOLD: Field = Field::new(0x3f80, 7);
        pub const WR_URG: Field = Field::new(0x1fc000, 14);
        pub const WR_URG_STALL_THRESHOLD: Field = Field::new(0xfe00000, 21);
    }
    pub mod MC_HUB_WDP_CREDITS_MCDY {
        use super::Field;
        pub const WR_PRI: Field = Field::new(0x7f, 0);
        pub const WR_PRI_STALL_THRESHOLD: Field = Field::new(0x3f80, 7);
        pub const WR_URG: Field = Field::new(0x1fc000, 14);
        pub const WR_URG_STALL_THRESHOLD: Field = Field::new(0xfe00000, 21);
    }
    pub mod MC_HUB_WDP_CREDITS_MCDZ {
        use super::Field;
        pub const WR_PRI: Field = Field::new(0x7f, 0);
        pub const WR_PRI_STALL_THRESHOLD: Field = Field::new(0x3f80, 7);
        pub const WR_URG: Field = Field::new(0x1fc000, 14);
        pub const WR_URG_STALL_THRESHOLD: Field = Field::new(0xfe00000, 21);
    }
    pub mod MC_HUB_WDP_ERR {
        use super::Field;
        pub const MGPU1_TARG_SYS: Field = Field::new(0x1, 0);
        pub const MGPU2_TARG_SYS: Field = Field::new(0x2, 1);
    }
    pub mod MC_HUB_WDP_GBL0 {
        use super::Field;
        pub const LAZY_TIMER: Field = Field::new(0xf0, 4);
        pub const MAXBURST: Field = Field::new(0xf, 0);
        pub const STALL_MODE: Field = Field::new(0x10000, 16);
        pub const STALL_THRESHOLD: Field = Field::new(0xff00, 8);
        pub const STALL_THRESHOLD_PRI: Field = Field::new(0x1fe0000, 17);
        pub const STALL_THRESHOLD_URG: Field = Field::new(0xfe000000, 25);
    }
    pub mod MC_HUB_WDP_GBL1 {
        use super::Field;
        pub const LAZY_TIMER: Field = Field::new(0xf0, 4);
        pub const MAXBURST: Field = Field::new(0xf, 0);
        pub const STALL_MODE: Field = Field::new(0x10000, 16);
        pub const STALL_THRESHOLD: Field = Field::new(0xff00, 8);
        pub const STALL_THRESHOLD_PRI: Field = Field::new(0x1fe0000, 17);
        pub const STALL_THRESHOLD_URG: Field = Field::new(0xfe000000, 25);
    }
    pub mod MC_HUB_WDP_HDP {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_IH {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_ISP_CCPU {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const PRIORITY_DISABLE: Field = Field::new(0x40000, 18);
        pub const STALL_FILTER_ENABLE: Field = Field::new(0x80000, 19);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const STALL_THRESHOLD: Field = Field::new(0x3f00000, 20);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_ISP_MPM {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const PRIORITY_DISABLE: Field = Field::new(0x40000, 18);
        pub const STALL_FILTER_ENABLE: Field = Field::new(0x80000, 19);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const STALL_THRESHOLD: Field = Field::new(0x3f00000, 20);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_ISP_MPS {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const PRIORITY_DISABLE: Field = Field::new(0x40000, 18);
        pub const STALL_FILTER_ENABLE: Field = Field::new(0x80000, 19);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const STALL_THRESHOLD: Field = Field::new(0x3f00000, 20);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_ISP_SPM {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const PRIORITY_DISABLE: Field = Field::new(0x40000, 18);
        pub const STALL_FILTER_ENABLE: Field = Field::new(0x80000, 19);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const STALL_THRESHOLD: Field = Field::new(0x3f00000, 20);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_MCDS {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x1f80, 7);
        pub const ASK_CREDITS_W: Field = Field::new(0x7f000000, 24);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x1e000, 13);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const STALL_MODE: Field = Field::new(0x4, 2);
        pub const STALL_THRESHOLD: Field = Field::new(0xfe0000, 17);
    }
    pub mod MC_HUB_WDP_MCDT {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x1f80, 7);
        pub const ASK_CREDITS_W: Field = Field::new(0x7f000000, 24);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x1e000, 13);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const STALL_MODE: Field = Field::new(0x4, 2);
        pub const STALL_THRESHOLD: Field = Field::new(0xfe0000, 17);
    }
    pub mod MC_HUB_WDP_MCDU {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x1f80, 7);
        pub const ASK_CREDITS_W: Field = Field::new(0x7f000000, 24);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x1e000, 13);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const STALL_MODE: Field = Field::new(0x4, 2);
        pub const STALL_THRESHOLD: Field = Field::new(0xfe0000, 17);
    }
    pub mod MC_HUB_WDP_MCDV {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x1f80, 7);
        pub const ASK_CREDITS_W: Field = Field::new(0x7f000000, 24);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x1e000, 13);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const STALL_MODE: Field = Field::new(0x4, 2);
        pub const STALL_THRESHOLD: Field = Field::new(0xfe0000, 17);
    }
    pub mod MC_HUB_WDP_MCDW {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x1f80, 7);
        pub const ASK_CREDITS_W: Field = Field::new(0x7f000000, 24);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x1e000, 13);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const STALL_MODE: Field = Field::new(0x4, 2);
        pub const STALL_THRESHOLD: Field = Field::new(0xfe0000, 17);
    }
    pub mod MC_HUB_WDP_MCDX {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x1f80, 7);
        pub const ASK_CREDITS_W: Field = Field::new(0x7f000000, 24);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x1e000, 13);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const STALL_MODE: Field = Field::new(0x4, 2);
        pub const STALL_THRESHOLD: Field = Field::new(0xfe0000, 17);
    }
    pub mod MC_HUB_WDP_MCDY {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x1f80, 7);
        pub const ASK_CREDITS_W: Field = Field::new(0x7f000000, 24);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x1e000, 13);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const STALL_MODE: Field = Field::new(0x4, 2);
        pub const STALL_THRESHOLD: Field = Field::new(0xfe0000, 17);
    }
    pub mod MC_HUB_WDP_MCDZ {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x1f80, 7);
        pub const ASK_CREDITS_W: Field = Field::new(0x7f000000, 24);
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x2, 1);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x1e000, 13);
        pub const MAXBURST: Field = Field::new(0x78, 3);
        pub const STALL_MODE: Field = Field::new(0x4, 2);
        pub const STALL_THRESHOLD: Field = Field::new(0xfe0000, 17);
    }
    pub mod MC_HUB_WDP_MCIF {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_RLC {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_SAMMSP {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_SDMA0 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_SDMA1 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_SEM {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_SH0 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_SH1 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_SH2 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_SH3 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_SIP {
        use super::Field;
        pub const ASK_CREDITS: Field = Field::new(0x1fc, 2);
        pub const STALL_MODE: Field = Field::new(0x3, 0);
    }
    pub mod MC_HUB_WDP_SMU {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_STATUS {
        use super::Field;
        pub const GBL0_BYPASS_STOR_FULL: Field = Field::new(0x80000, 19);
        pub const GBL0_STOR_FULL: Field = Field::new(0x40000, 18);
        pub const GBL0_VM_FULL: Field = Field::new(0x20000, 17);
        pub const GBL1_BYPASS_STOR_FULL: Field = Field::new(0x400000, 22);
        pub const GBL1_STOR_FULL: Field = Field::new(0x200000, 21);
        pub const GBL1_VM_FULL: Field = Field::new(0x100000, 20);
        pub const MCDS_RD_AVAIL: Field = Field::new(0x20, 5);
        pub const MCDS_WR_AVAIL: Field = Field::new(0x2000, 13);
        pub const MCDT_RD_AVAIL: Field = Field::new(0x40, 6);
        pub const MCDT_WR_AVAIL: Field = Field::new(0x4000, 14);
        pub const MCDU_RD_AVAIL: Field = Field::new(0x80, 7);
        pub const MCDU_WR_AVAIL: Field = Field::new(0x8000, 15);
        pub const MCDV_RD_AVAIL: Field = Field::new(0x100, 8);
        pub const MCDV_WR_AVAIL: Field = Field::new(0x10000, 16);
        pub const MCDW_RD_AVAIL: Field = Field::new(0x2, 1);
        pub const MCDW_WR_AVAIL: Field = Field::new(0x200, 9);
        pub const MCDX_RD_AVAIL: Field = Field::new(0x4, 2);
        pub const MCDX_WR_AVAIL: Field = Field::new(0x400, 10);
        pub const MCDY_RD_AVAIL: Field = Field::new(0x8, 3);
        pub const MCDY_WR_AVAIL: Field = Field::new(0x800, 11);
        pub const MCDZ_RD_AVAIL: Field = Field::new(0x10, 4);
        pub const MCDZ_WR_AVAIL: Field = Field::new(0x1000, 12);
        pub const SIP_AVAIL: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_WDP_UMC {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_UVD {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x40000, 18);
        pub const VM_BYPASS: Field = Field::new(0x10000, 16);
    }
    pub mod MC_HUB_WDP_VCE0 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x40000, 18);
        pub const VM_BYPASS: Field = Field::new(0x10000, 16);
    }
    pub mod MC_HUB_WDP_VCE1 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x40000, 18);
        pub const VM_BYPASS: Field = Field::new(0x10000, 16);
    }
    pub mod MC_HUB_WDP_VCEU0 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_VCEU1 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_VIN0 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_VP8 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_VP8U {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_WTM_CNTL {
        use super::Field;
        pub const GROUP0_DECREMENT: Field = Field::new(0x7, 0);
        pub const GROUP1_DECREMENT: Field = Field::new(0x38, 3);
        pub const GROUP2_DECREMENT: Field = Field::new(0x1c0, 6);
        pub const GROUP3_DECREMENT: Field = Field::new(0xe00, 9);
        pub const GROUP4_DECREMENT: Field = Field::new(0x7000, 12);
        pub const GROUP5_DECREMENT: Field = Field::new(0x38000, 15);
        pub const GROUP6_DECREMENT: Field = Field::new(0x1c0000, 18);
        pub const GROUP7_DECREMENT: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_HUB_WDP_XDMA {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_XDMAM {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WDP_XDP {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x10000, 16);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAXBURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
        pub const URG_BYPASS_AVAIL_OVERRIDE: Field = Field::new(0x20000, 17);
    }
    pub mod MC_HUB_WRRET_CNTL {
        use super::Field;
        pub const BP: Field = Field::new(0x1ffffe, 1);
        pub const BP_ENABLE: Field = Field::new(0x200000, 21);
        pub const DEBUG_REG: Field = Field::new(0x3fc00000, 22);
        pub const DISABLE_SELF_INIT: Field = Field::new(0x40000000, 30);
        pub const FAIR_CH_SW: Field = Field::new(0x80000000, 31);
        pub const JUMPAHEAD: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_WRRET_MCDS {
        use super::Field;
        pub const CREDIT_COUNT: Field = Field::new(0xfe, 1);
        pub const STALL_MODE: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_WRRET_MCDT {
        use super::Field;
        pub const CREDIT_COUNT: Field = Field::new(0xfe, 1);
        pub const STALL_MODE: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_WRRET_MCDU {
        use super::Field;
        pub const CREDIT_COUNT: Field = Field::new(0xfe, 1);
        pub const STALL_MODE: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_WRRET_MCDV {
        use super::Field;
        pub const CREDIT_COUNT: Field = Field::new(0xfe, 1);
        pub const STALL_MODE: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_WRRET_MCDW {
        use super::Field;
        pub const CREDIT_COUNT: Field = Field::new(0xfe, 1);
        pub const STALL_MODE: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_WRRET_MCDX {
        use super::Field;
        pub const CREDIT_COUNT: Field = Field::new(0xfe, 1);
        pub const STALL_MODE: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_WRRET_MCDY {
        use super::Field;
        pub const CREDIT_COUNT: Field = Field::new(0xfe, 1);
        pub const STALL_MODE: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_WRRET_MCDZ {
        use super::Field;
        pub const CREDIT_COUNT: Field = Field::new(0xfe, 1);
        pub const STALL_MODE: Field = Field::new(0x1, 0);
    }
    pub mod MC_HUB_WRRET_STATUS {
        use super::Field;
        pub const MCDS_AVAIL: Field = Field::new(0x10, 4);
        pub const MCDT_AVAIL: Field = Field::new(0x20, 5);
        pub const MCDU_AVAIL: Field = Field::new(0x40, 6);
        pub const MCDV_AVAIL: Field = Field::new(0x80, 7);
        pub const MCDW_AVAIL: Field = Field::new(0x1, 0);
        pub const MCDX_AVAIL: Field = Field::new(0x2, 1);
        pub const MCDY_AVAIL: Field = Field::new(0x4, 2);
        pub const MCDZ_AVAIL: Field = Field::new(0x8, 3);
    }
    pub mod MC_IMP_CNTL {
        use super::Field;
        pub const CAL_PWRON: Field = Field::new(0x80000000, 31);
        pub const CAL_VREF: Field = Field::new(0x7f0000, 16);
        pub const CAL_VREFMODE: Field = Field::new(0x40, 6);
        pub const CAL_VREF_SEL: Field = Field::new(0x20, 5);
        pub const CAL_WHEN_IDLE: Field = Field::new(0x20000000, 29);
        pub const CAL_WHEN_REFRESH: Field = Field::new(0x40000000, 30);
        pub const CLEAR_TIMEOUT_ERR: Field = Field::new(0x200, 9);
        pub const MEM_IO_SAMPLE_CNT: Field = Field::new(0xe000, 13);
        pub const MEM_IO_UPDATE_RATE: Field = Field::new(0x1f, 0);
        pub const TIMEOUT_ERR: Field = Field::new(0x100, 8);
    }
    pub mod MC_IMP_DEBUG {
        use super::Field;
        pub const DEBUG_CAL_DONE: Field = Field::new(0x80000000, 31);
        pub const DEBUG_CAL_EN: Field = Field::new(0x10000000, 28);
        pub const DEBUG_CAL_INTR: Field = Field::new(0x40000000, 30);
        pub const DEBUG_CAL_START: Field = Field::new(0x20000000, 29);
        pub const PMVCAL_RESERVED: Field = Field::new(0xfff0000, 16);
        pub const TIMEOUT_CNTR: Field = Field::new(0xff00, 8);
        pub const TSTARTUP_CNTR: Field = Field::new(0xff, 0);
    }
    pub mod MC_IMP_DQ_STATUS {
        use super::Field;
        pub const CH0_DQ_NSTR: Field = Field::new(0xff00, 8);
        pub const CH0_DQ_PSTR: Field = Field::new(0xff, 0);
        pub const CH1_DQ_NSTR: Field = Field::new(0xff000000, 24);
        pub const CH1_DQ_PSTR: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_IMP_STATUS {
        use super::Field;
        pub const NSTR_ACCUM_VAL: Field = Field::new(0xff000000, 24);
        pub const NSTR_CAL: Field = Field::new(0xff0000, 16);
        pub const PSTR_ACCUM_VAL: Field = Field::new(0xff00, 8);
        pub const PSTR_CAL: Field = Field::new(0xff, 0);
    }
    pub mod MC_IO_APHY_STR_CNTL_D0 {
        use super::Field;
        pub const CAL_SEL: Field = Field::new(0xc000000, 26);
        pub const LOAD_A_STR: Field = Field::new(0x10000000, 28);
        pub const LOAD_D_RD_STR: Field = Field::new(0x20000000, 29);
        pub const NSTR_OFF_A: Field = Field::new(0xfc0, 6);
        pub const PSTR_OFF_A: Field = Field::new(0x3f, 0);
        pub const PSTR_OFF_D_RD: Field = Field::new(0x3f000, 12);
        pub const USE_A_CAL: Field = Field::new(0x1000000, 24);
        pub const USE_D_RD_CAL: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_IO_APHY_STR_CNTL_D1 {
        use super::Field;
        pub const CAL_SEL: Field = Field::new(0xc000000, 26);
        pub const LOAD_A_STR: Field = Field::new(0x10000000, 28);
        pub const LOAD_D_RD_STR: Field = Field::new(0x20000000, 29);
        pub const NSTR_OFF_A: Field = Field::new(0xfc0, 6);
        pub const PSTR_OFF_A: Field = Field::new(0x3f, 0);
        pub const PSTR_OFF_D_RD: Field = Field::new(0x3f000, 12);
        pub const USE_A_CAL: Field = Field::new(0x1000000, 24);
        pub const USE_D_RD_CAL: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_IO_CDRCNTL1_D0 {
        use super::Field;
        pub const DQ_RXPHASE_B0: Field = Field::new(0xff, 0);
        pub const DQ_RXPHASE_B1: Field = Field::new(0xff00, 8);
        pub const WCDR_TXPHASE_B0: Field = Field::new(0xff0000, 16);
        pub const WCDR_TXPHASE_B1: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_CDRCNTL1_D1 {
        use super::Field;
        pub const DQ_RXPHASE_B0: Field = Field::new(0xff, 0);
        pub const DQ_RXPHASE_B1: Field = Field::new(0xff00, 8);
        pub const WCDR_TXPHASE_B0: Field = Field::new(0xff0000, 16);
        pub const WCDR_TXPHASE_B1: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_CDRCNTL2_D0 {
        use super::Field;
        pub const CDR_FB_SEL0: Field = Field::new(0x1, 0);
        pub const CDR_FB_SEL1: Field = Field::new(0x2, 1);
        pub const EDC_RXEN_OVR0: Field = Field::new(0x4, 2);
        pub const EDC_RXEN_OVR1: Field = Field::new(0x8, 3);
        pub const TXCDRBYPASS0: Field = Field::new(0x10, 4);
        pub const TXCDRBYPASS1: Field = Field::new(0x20, 5);
        pub const WCDRTRACK01: Field = Field::new(0xf0000, 16);
        pub const WCDRTXPWRON: Field = Field::new(0xf00, 8);
        pub const WCDRTXSEL: Field = Field::new(0xf000, 12);
        pub const WCK_RXEN_OVR0: Field = Field::new(0x40, 6);
        pub const WCK_RXEN_OVR1: Field = Field::new(0x80, 7);
    }
    pub mod MC_IO_CDRCNTL2_D1 {
        use super::Field;
        pub const CDR_FB_SEL0: Field = Field::new(0x1, 0);
        pub const CDR_FB_SEL1: Field = Field::new(0x2, 1);
        pub const EDC_RXEN_OVR0: Field = Field::new(0x4, 2);
        pub const EDC_RXEN_OVR1: Field = Field::new(0x8, 3);
        pub const TXCDRBYPASS0: Field = Field::new(0x10, 4);
        pub const TXCDRBYPASS1: Field = Field::new(0x20, 5);
        pub const WCDRTRACK01: Field = Field::new(0xf0000, 16);
        pub const WCDRTXPWRON: Field = Field::new(0xf00, 8);
        pub const WCDRTXSEL: Field = Field::new(0xf000, 12);
        pub const WCK_RXEN_OVR0: Field = Field::new(0x40, 6);
        pub const WCK_RXEN_OVR1: Field = Field::new(0x80, 7);
    }
    pub mod MC_IO_CDRCNTL_D0 {
        use super::Field;
        pub const DQRXCDREN_B0: Field = Field::new(0x400000, 22);
        pub const DQRXCDREN_B1: Field = Field::new(0x800000, 23);
        pub const DQRXSEL_B0: Field = Field::new(0x10000000, 28);
        pub const DQRXSEL_B1: Field = Field::new(0x20000000, 29);
        pub const DQTXCDREN_B0: Field = Field::new(0x100000, 20);
        pub const DQTXCDREN_B1: Field = Field::new(0x200000, 21);
        pub const DQTXSEL_B0: Field = Field::new(0x40000000, 30);
        pub const DQTXSEL_B1: Field = Field::new(0x80000000, 31);
        pub const RXCDRBYPASS_B01: Field = Field::new(0x400, 10);
        pub const RXCDRBYPASS_B23: Field = Field::new(0x800, 11);
        pub const RXCDREN_B01: Field = Field::new(0x100, 8);
        pub const RXCDREN_B23: Field = Field::new(0x200, 9);
        pub const RXPHASE1_B01: Field = Field::new(0xf000, 12);
        pub const RXPHASE1_B23: Field = Field::new(0xf0000, 16);
        pub const RXPHASE_B01: Field = Field::new(0xf, 0);
        pub const RXPHASE_B23: Field = Field::new(0xf0, 4);
        pub const WCDREDC_B0: Field = Field::new(0x4000000, 26);
        pub const WCDREDC_B1: Field = Field::new(0x8000000, 27);
        pub const WCDRRXCDREN_B0: Field = Field::new(0x1000000, 24);
        pub const WCDRRXCDREN_B1: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_IO_CDRCNTL_D1 {
        use super::Field;
        pub const DQRXCDREN_B0: Field = Field::new(0x400000, 22);
        pub const DQRXCDREN_B1: Field = Field::new(0x800000, 23);
        pub const DQRXSEL_B0: Field = Field::new(0x10000000, 28);
        pub const DQRXSEL_B1: Field = Field::new(0x20000000, 29);
        pub const DQTXCDREN_B0: Field = Field::new(0x100000, 20);
        pub const DQTXCDREN_B1: Field = Field::new(0x200000, 21);
        pub const DQTXSEL_B0: Field = Field::new(0x40000000, 30);
        pub const DQTXSEL_B1: Field = Field::new(0x80000000, 31);
        pub const RXCDRBYPASS_B01: Field = Field::new(0x400, 10);
        pub const RXCDRBYPASS_B23: Field = Field::new(0x800, 11);
        pub const RXCDREN_B01: Field = Field::new(0x100, 8);
        pub const RXCDREN_B23: Field = Field::new(0x200, 9);
        pub const RXPHASE1_B01: Field = Field::new(0xf000, 12);
        pub const RXPHASE1_B23: Field = Field::new(0xf0000, 16);
        pub const RXPHASE_B01: Field = Field::new(0xf, 0);
        pub const RXPHASE_B23: Field = Field::new(0xf0, 4);
        pub const WCDREDC_B0: Field = Field::new(0x4000000, 26);
        pub const WCDREDC_B1: Field = Field::new(0x8000000, 27);
        pub const WCDRRXCDREN_B0: Field = Field::new(0x1000000, 24);
        pub const WCDRRXCDREN_B1: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_IO_DEBUG_ACMD_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ACMD_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRH_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_ADDRL_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CK_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_CMD_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_CDR_PHSIZE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_CDR_PHSIZE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DBI_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQ0_RX_DYN_PM_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQ0_RX_DYN_PM_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQ0_RX_EQ_PM_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQ0_RX_EQ_PM_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQ1_RX_DYN_PM_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQ1_RX_DYN_PM_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQ1_RX_EQ_PM_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQ1_RX_EQ_PM_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0H_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0L_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0_CDR_PHSIZE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB0_CDR_PHSIZE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1H_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1L_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1_CDR_PHSIZE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB1_CDR_PHSIZE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2H_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2L_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2_CDR_PHSIZE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB2_CDR_PHSIZE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3H_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3L_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3_CDR_PHSIZE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_DQB3_CDR_PHSIZE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_CDR_PHSIZE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_CDR_PHSIZE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_RX_DYN_PM_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_RX_DYN_PM_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_RX_EQ_PM_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_RX_EQ_PM_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_EDC_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_10 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_100 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_101 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_102 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_103 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_104 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_105 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_106 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_107 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_108 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_109 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_11 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_110 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_111 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_112 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_113 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_114 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_115 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_116 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_117 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_118 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_119 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_12 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_120 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_121 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_122 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_123 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_124 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_125 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_126 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_127 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_128 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_129 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_13 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_130 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_131 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_132 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_133 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_134 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_135 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_136 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_137 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_138 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_139 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_14 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_140 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_141 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_142 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_143 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_144 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_145 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_146 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_147 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_148 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_149 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_15 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_150 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_151 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_152 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_153 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_154 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_155 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_156 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_157 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_158 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_159 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_16 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_17 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_18 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_19 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_2 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_20 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_21 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_22 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_23 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_24 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_25 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_26 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_27 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_28 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_29 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_3 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_30 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_31 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_32 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_33 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_34 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_35 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_36 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_37 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_38 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_39 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_4 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_40 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_41 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_42 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_43 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_44 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_45 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_46 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_47 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_48 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_49 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_5 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_50 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_51 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_52 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_53 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_54 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_55 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_56 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_57 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_58 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_59 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_6 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_60 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_61 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_62 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_63 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_64 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_65 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_66 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_67 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_68 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_69 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_7 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_70 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_71 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_72 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_73 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_74 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_75 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_76 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_77 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_78 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_79 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_8 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_80 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_81 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_82 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_83 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_84 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_85 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_86 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_87 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_88 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_89 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_9 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_90 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_91 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_92 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_93 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_94 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_95 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_96 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_97 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_98 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_UP_99 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_CDR_PHSIZE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_CDR_PHSIZE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_RX_DYN_PM_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_RX_DYN_PM_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_RX_EQ_PM_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_RX_EQ_PM_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCDR_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_CLKSEL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_CLKSEL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_MISC_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_MISC_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_OFSCAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_OFSCAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_RXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_RXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_RX_EQ_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_RX_EQ_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_RX_VREF_CAL_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_RX_VREF_CAL_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_TXBST_PD_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_TXBST_PD_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_TXBST_PU_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_TXBST_PU_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_TXPHASE_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_TXPHASE_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_TXSLF_D0 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DEBUG_WCK_TXSLF_D1 {
        use super::Field;
        pub const VALUE0: Field = Field::new(0xff, 0);
        pub const VALUE1: Field = Field::new(0xff00, 8);
        pub const VALUE2: Field = Field::new(0xff0000, 16);
        pub const VALUE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_IO_DPHY_STR_CNTL_D0 {
        use super::Field;
        pub const AUTO_LD_STR: Field = Field::new(0x40000000, 30);
        pub const CAL_SEL: Field = Field::new(0xc000000, 26);
        pub const LOAD_D_STR: Field = Field::new(0x10000000, 28);
        pub const LOAD_S_STR: Field = Field::new(0x20000000, 29);
        pub const NSTR_OFF_D: Field = Field::new(0xfc0, 6);
        pub const NSTR_OFF_S: Field = Field::new(0xfc0000, 18);
        pub const PSTR_OFF_D: Field = Field::new(0x3f, 0);
        pub const PSTR_OFF_S: Field = Field::new(0x3f000, 12);
        pub const USE_D_CAL: Field = Field::new(0x1000000, 24);
        pub const USE_S_CAL: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_IO_DPHY_STR_CNTL_D1 {
        use super::Field;
        pub const AUTO_LD_STR: Field = Field::new(0x40000000, 30);
        pub const CAL_SEL: Field = Field::new(0xc000000, 26);
        pub const LOAD_D_STR: Field = Field::new(0x10000000, 28);
        pub const LOAD_S_STR: Field = Field::new(0x20000000, 29);
        pub const NSTR_OFF_D: Field = Field::new(0xfc0, 6);
        pub const NSTR_OFF_S: Field = Field::new(0xfc0000, 18);
        pub const PSTR_OFF_D: Field = Field::new(0x3f, 0);
        pub const PSTR_OFF_S: Field = Field::new(0x3f000, 12);
        pub const USE_D_CAL: Field = Field::new(0x1000000, 24);
        pub const USE_S_CAL: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_IO_PAD_CNTL {
        use super::Field;
        pub const ATBEN: Field = Field::new(0x3f000000, 24);
        pub const ATBSEL: Field = Field::new(0xf00000, 20);
        pub const ATBSEL_D0: Field = Field::new(0x80000000, 31);
        pub const ATBSEL_D1: Field = Field::new(0x40000000, 30);
        pub const MEM_IO_IMP_MAX: Field = Field::new(0xff00, 8);
        pub const MEM_IO_IMP_MIN: Field = Field::new(0xff, 0);
        pub const OVL_YCLKON_D0: Field = Field::new(0x40000, 18);
        pub const OVL_YCLKON_D1: Field = Field::new(0x80000, 19);
        pub const RXPHASE_GRAY: Field = Field::new(0x20000, 17);
        pub const TXPHASE_GRAY: Field = Field::new(0x10000, 16);
    }
    pub mod MC_IO_PAD_CNTL_D0 {
        use super::Field;
        pub const CK_AUTO_EN: Field = Field::new(0x100000, 20);
        pub const CK_DELAY_N: Field = Field::new(0xc00000, 22);
        pub const CK_DELAY_P: Field = Field::new(0x3000000, 24);
        pub const CK_DELAY_SEL: Field = Field::new(0x200000, 21);
        pub const DELAY_ADR_SYNC: Field = Field::new(0x10, 4);
        pub const DELAY_CLK_SYNC: Field = Field::new(0x4, 2);
        pub const DELAY_CMD_SYNC: Field = Field::new(0x8, 3);
        pub const DIFF_STR: Field = Field::new(0x20000000, 29);
        pub const DISABLE_ADR: Field = Field::new(0x2000, 13);
        pub const DISABLE_CMD: Field = Field::new(0x1000, 12);
        pub const EN_RD_STR_DLY: Field = Field::new(0x800, 11);
        pub const FORCE_EN_RD_STR: Field = Field::new(0x400, 10);
        pub const GDDR_PWRON: Field = Field::new(0x40000000, 30);
        pub const MEM_FALL_OUT_ADR: Field = Field::new(0x200, 9);
        pub const MEM_FALL_OUT_CLK: Field = Field::new(0x80, 7);
        pub const MEM_FALL_OUT_CMD: Field = Field::new(0x100, 8);
        pub const TXPWROFF_CKE: Field = Field::new(0x8000000, 27);
        pub const TXPWROFF_CLK: Field = Field::new(0x80000000, 31);
        pub const UNI_STR: Field = Field::new(0x10000000, 28);
        pub const VREFI_EN: Field = Field::new(0x4000, 14);
        pub const VREFI_SEL: Field = Field::new(0xf8000, 15);
    }
    pub mod MC_IO_PAD_CNTL_D1 {
        use super::Field;
        pub const CK_AUTO_EN: Field = Field::new(0x100000, 20);
        pub const CK_DELAY_N: Field = Field::new(0xc00000, 22);
        pub const CK_DELAY_P: Field = Field::new(0x3000000, 24);
        pub const CK_DELAY_SEL: Field = Field::new(0x200000, 21);
        pub const DELAY_ADR_SYNC: Field = Field::new(0x10, 4);
        pub const DELAY_CLK_SYNC: Field = Field::new(0x4, 2);
        pub const DELAY_CMD_SYNC: Field = Field::new(0x8, 3);
        pub const DELAY_DATA_SYNC: Field = Field::new(0x1, 0);
        pub const DELAY_STR_SYNC: Field = Field::new(0x2, 1);
        pub const DIFF_STR: Field = Field::new(0x20000000, 29);
        pub const DISABLE_ADR: Field = Field::new(0x2000, 13);
        pub const DISABLE_CMD: Field = Field::new(0x1000, 12);
        pub const EN_RD_STR_DLY: Field = Field::new(0x800, 11);
        pub const FORCE_EN_RD_STR: Field = Field::new(0x400, 10);
        pub const GDDR_PWRON: Field = Field::new(0x40000000, 30);
        pub const MEM_FALL_OUT_ADR: Field = Field::new(0x200, 9);
        pub const MEM_FALL_OUT_CLK: Field = Field::new(0x80, 7);
        pub const MEM_FALL_OUT_CMD: Field = Field::new(0x100, 8);
        pub const MEM_FALL_OUT_DATA: Field = Field::new(0x20, 5);
        pub const MEM_FALL_OUT_STR: Field = Field::new(0x40, 6);
        pub const TXPWROFF_CKE: Field = Field::new(0x8000000, 27);
        pub const TXPWROFF_CLK: Field = Field::new(0x80000000, 31);
        pub const UNI_STR: Field = Field::new(0x10000000, 28);
        pub const VREFI_EN: Field = Field::new(0x4000, 14);
        pub const VREFI_SEL: Field = Field::new(0xf8000, 15);
    }
    pub mod MC_IO_RXCNTL1_DPHY0_D0 {
        use super::Field;
        pub const DLL_MSTR_STBY: Field = Field::new(0x200000, 21);
        pub const DLL_PWRGOOD_OVR: Field = Field::new(0x80000, 19);
        pub const DLL_RSV: Field = Field::new(0xf0000000, 28);
        pub const DLL_VCTRLADC_EN: Field = Field::new(0x100000, 20);
        pub const PMD_LOOPBACK: Field = Field::new(0xe000000, 25);
        pub const RXLEQ_EN: Field = Field::new(0x400000, 22);
        pub const RXLEQ_NXT: Field = Field::new(0x800000, 23);
        pub const VREFCAL1_MSB: Field = Field::new(0xf, 0);
        pub const VREFCAL2_MSB: Field = Field::new(0xf0, 4);
        pub const VREFCAL3: Field = Field::new(0xff00, 8);
        pub const VREFPDNB_1: Field = Field::new(0x40000, 18);
        pub const VREFSEL2: Field = Field::new(0x10000, 16);
        pub const VREFSEL3: Field = Field::new(0x20000, 17);
    }
    pub mod MC_IO_RXCNTL1_DPHY0_D1 {
        use super::Field;
        pub const DLL_MSTR_STBY: Field = Field::new(0x200000, 21);
        pub const DLL_PWRGOOD_OVR: Field = Field::new(0x80000, 19);
        pub const DLL_RSV: Field = Field::new(0xf0000000, 28);
        pub const DLL_VCTRLADC_EN: Field = Field::new(0x100000, 20);
        pub const PMD_LOOPBACK: Field = Field::new(0xe000000, 25);
        pub const RXLEQ_EN: Field = Field::new(0x400000, 22);
        pub const RXLEQ_NXT: Field = Field::new(0x800000, 23);
        pub const VREFCAL1_MSB: Field = Field::new(0xf, 0);
        pub const VREFCAL2_MSB: Field = Field::new(0xf0, 4);
        pub const VREFCAL3: Field = Field::new(0xff00, 8);
        pub const VREFPDNB_1: Field = Field::new(0x40000, 18);
        pub const VREFSEL2: Field = Field::new(0x10000, 16);
        pub const VREFSEL3: Field = Field::new(0x20000, 17);
    }
    pub mod MC_IO_RXCNTL1_DPHY1_D0 {
        use super::Field;
        pub const DLL_MSTR_STBY: Field = Field::new(0x200000, 21);
        pub const DLL_PWRGOOD_OVR: Field = Field::new(0x80000, 19);
        pub const DLL_RSV: Field = Field::new(0xf0000000, 28);
        pub const DLL_VCTRLADC_EN: Field = Field::new(0x100000, 20);
        pub const PMD_LOOPBACK: Field = Field::new(0xe000000, 25);
        pub const RXLEQ_EN: Field = Field::new(0x400000, 22);
        pub const RXLEQ_NXT: Field = Field::new(0x800000, 23);
        pub const VREFCAL1_MSB: Field = Field::new(0xf, 0);
        pub const VREFCAL2_MSB: Field = Field::new(0xf0, 4);
        pub const VREFCAL3: Field = Field::new(0xff00, 8);
        pub const VREFPDNB_1: Field = Field::new(0x40000, 18);
        pub const VREFSEL2: Field = Field::new(0x10000, 16);
        pub const VREFSEL3: Field = Field::new(0x20000, 17);
    }
    pub mod MC_IO_RXCNTL1_DPHY1_D1 {
        use super::Field;
        pub const DLL_MSTR_STBY: Field = Field::new(0x200000, 21);
        pub const DLL_PWRGOOD_OVR: Field = Field::new(0x80000, 19);
        pub const DLL_RSV: Field = Field::new(0xf0000000, 28);
        pub const DLL_VCTRLADC_EN: Field = Field::new(0x100000, 20);
        pub const PMD_LOOPBACK: Field = Field::new(0xe000000, 25);
        pub const RXLEQ_EN: Field = Field::new(0x400000, 22);
        pub const RXLEQ_NXT: Field = Field::new(0x800000, 23);
        pub const VREFCAL1_MSB: Field = Field::new(0xf, 0);
        pub const VREFCAL2_MSB: Field = Field::new(0xf0, 4);
        pub const VREFCAL3: Field = Field::new(0xff00, 8);
        pub const VREFPDNB_1: Field = Field::new(0x40000, 18);
        pub const VREFSEL2: Field = Field::new(0x10000, 16);
        pub const VREFSEL3: Field = Field::new(0x20000, 17);
    }
    pub mod MC_IO_RXCNTL_DPHY0_D0 {
        use super::Field;
        pub const DLL_ADJ_B0: Field = Field::new(0x700000, 20);
        pub const DLL_ADJ_B1: Field = Field::new(0x7000000, 24);
        pub const DLL_ADJ_M: Field = Field::new(0x10000000, 28);
        pub const DLL_BW_CTRL: Field = Field::new(0xc0000000, 30);
        pub const RCVSEL: Field = Field::new(0x4, 2);
        pub const REFCLK_PWRON: Field = Field::new(0x20000000, 29);
        pub const RXBIASSEL: Field = Field::new(0x3, 0);
        pub const RXDPWRON_DLY: Field = Field::new(0x30, 4);
        pub const RXLP: Field = Field::new(0x80, 7);
        pub const RXPDNB: Field = Field::new(0x40, 6);
        pub const RX_PEAKSEL: Field = Field::new(0xc0000, 18);
        pub const VREFCAL: Field = Field::new(0xf00, 8);
        pub const VREFCAL_STR: Field = Field::new(0xf000, 12);
        pub const VREFPDNB: Field = Field::new(0x8, 3);
        pub const VREFSEL: Field = Field::new(0x10000, 16);
    }
    pub mod MC_IO_RXCNTL_DPHY0_D1 {
        use super::Field;
        pub const DLL_ADJ_B0: Field = Field::new(0x700000, 20);
        pub const DLL_ADJ_B1: Field = Field::new(0x7000000, 24);
        pub const DLL_ADJ_M: Field = Field::new(0x10000000, 28);
        pub const DLL_BW_CTRL: Field = Field::new(0xc0000000, 30);
        pub const RCVSEL: Field = Field::new(0x4, 2);
        pub const REFCLK_PWRON: Field = Field::new(0x20000000, 29);
        pub const RXBIASSEL: Field = Field::new(0x3, 0);
        pub const RXDPWRON_DLY: Field = Field::new(0x30, 4);
        pub const RXLP: Field = Field::new(0x80, 7);
        pub const RXPDNB: Field = Field::new(0x40, 6);
        pub const RX_PEAKSEL: Field = Field::new(0xc0000, 18);
        pub const VREFCAL: Field = Field::new(0xf00, 8);
        pub const VREFCAL_STR: Field = Field::new(0xf000, 12);
        pub const VREFPDNB: Field = Field::new(0x8, 3);
        pub const VREFSEL: Field = Field::new(0x10000, 16);
    }
    pub mod MC_IO_RXCNTL_DPHY1_D0 {
        use super::Field;
        pub const DLL_ADJ_B0: Field = Field::new(0x700000, 20);
        pub const DLL_ADJ_B1: Field = Field::new(0x7000000, 24);
        pub const DLL_ADJ_M: Field = Field::new(0x10000000, 28);
        pub const DLL_BW_CTRL: Field = Field::new(0xc0000000, 30);
        pub const RCVSEL: Field = Field::new(0x4, 2);
        pub const REFCLK_PWRON: Field = Field::new(0x20000000, 29);
        pub const RXBIASSEL: Field = Field::new(0x3, 0);
        pub const RXDPWRON_DLY: Field = Field::new(0x30, 4);
        pub const RXLP: Field = Field::new(0x80, 7);
        pub const RXPDNB: Field = Field::new(0x40, 6);
        pub const RX_PEAKSEL: Field = Field::new(0xc0000, 18);
        pub const VREFCAL: Field = Field::new(0xf00, 8);
        pub const VREFCAL_STR: Field = Field::new(0xf000, 12);
        pub const VREFPDNB: Field = Field::new(0x8, 3);
        pub const VREFSEL: Field = Field::new(0x10000, 16);
    }
    pub mod MC_IO_RXCNTL_DPHY1_D1 {
        use super::Field;
        pub const DLL_ADJ_B0: Field = Field::new(0x700000, 20);
        pub const DLL_ADJ_B1: Field = Field::new(0x7000000, 24);
        pub const DLL_ADJ_M: Field = Field::new(0x10000000, 28);
        pub const DLL_BW_CTRL: Field = Field::new(0xc0000000, 30);
        pub const RCVSEL: Field = Field::new(0x4, 2);
        pub const REFCLK_PWRON: Field = Field::new(0x20000000, 29);
        pub const RXBIASSEL: Field = Field::new(0x3, 0);
        pub const RXDPWRON_DLY: Field = Field::new(0x30, 4);
        pub const RXLP: Field = Field::new(0x80, 7);
        pub const RXPDNB: Field = Field::new(0x40, 6);
        pub const RX_PEAKSEL: Field = Field::new(0xc0000, 18);
        pub const VREFCAL: Field = Field::new(0xf00, 8);
        pub const VREFCAL_STR: Field = Field::new(0xf000, 12);
        pub const VREFPDNB: Field = Field::new(0x8, 3);
        pub const VREFSEL: Field = Field::new(0x10000, 16);
    }
    pub mod MC_IO_TXCNTL_APHY_D0 {
        use super::Field;
        pub const BIASSEL: Field = Field::new(0x3, 0);
        pub const CKE_BIT: Field = Field::new(0x40000000, 30);
        pub const CKE_SEL: Field = Field::new(0x80000000, 31);
        pub const DRVDUTY: Field = Field::new(0xc, 2);
        pub const EMPH: Field = Field::new(0x40, 6);
        pub const LOWCMEN: Field = Field::new(0x10, 4);
        pub const NDRV: Field = Field::new(0x700000, 20);
        pub const PDRV: Field = Field::new(0xf0000, 16);
        pub const PMA_LOOPBACK: Field = Field::new(0xe000, 13);
        pub const PTERM: Field = Field::new(0xf00, 8);
        pub const QDR: Field = Field::new(0x20, 5);
        pub const TSTEN: Field = Field::new(0x1000000, 24);
        pub const TXBPASS_SEL: Field = Field::new(0x1000, 12);
        pub const TXBYPASS: Field = Field::new(0x4000000, 26);
        pub const TXBYPASS_DATA: Field = Field::new(0x38000000, 27);
        pub const TXPD: Field = Field::new(0x80, 7);
        pub const TXRESET: Field = Field::new(0x2000000, 25);
        pub const YCLKON: Field = Field::new(0x800000, 23);
    }
    pub mod MC_IO_TXCNTL_APHY_D1 {
        use super::Field;
        pub const BIASSEL: Field = Field::new(0x3, 0);
        pub const CKE_BIT: Field = Field::new(0x40000000, 30);
        pub const CKE_SEL: Field = Field::new(0x80000000, 31);
        pub const DRVDUTY: Field = Field::new(0xc, 2);
        pub const EMPH: Field = Field::new(0x40, 6);
        pub const LOWCMEN: Field = Field::new(0x10, 4);
        pub const NDRV: Field = Field::new(0x700000, 20);
        pub const PDRV: Field = Field::new(0xf0000, 16);
        pub const PMA_LOOPBACK: Field = Field::new(0xe000, 13);
        pub const PTERM: Field = Field::new(0xf00, 8);
        pub const QDR: Field = Field::new(0x20, 5);
        pub const TSTEN: Field = Field::new(0x1000000, 24);
        pub const TXBPASS_SEL: Field = Field::new(0x1000, 12);
        pub const TXBYPASS: Field = Field::new(0x4000000, 26);
        pub const TXBYPASS_DATA: Field = Field::new(0x38000000, 27);
        pub const TXPD: Field = Field::new(0x80, 7);
        pub const TXRESET: Field = Field::new(0x2000000, 25);
        pub const YCLKON: Field = Field::new(0x800000, 23);
    }
    pub mod MC_IO_TXCNTL_DPHY0_D0 {
        use super::Field;
        pub const BIASSEL: Field = Field::new(0x3, 0);
        pub const DRVDUTY: Field = Field::new(0xc, 2);
        pub const EDCTX_CLKGATE_EN: Field = Field::new(0x2000000, 25);
        pub const EMPH: Field = Field::new(0x40, 6);
        pub const LOWCMEN: Field = Field::new(0x10, 4);
        pub const NDRV: Field = Field::new(0xf00000, 20);
        pub const NTERM: Field = Field::new(0xf000, 12);
        pub const PDRV: Field = Field::new(0xf0000, 16);
        pub const PLL_LOOPBCK: Field = Field::new(0x8000000, 27);
        pub const PTERM: Field = Field::new(0xf00, 8);
        pub const QDR: Field = Field::new(0x20, 5);
        pub const TSTEN: Field = Field::new(0x1000000, 24);
        pub const TXBYPASS: Field = Field::new(0x4000000, 26);
        pub const TXBYPASS_DATA: Field = Field::new(0xf0000000, 28);
        pub const TXPD: Field = Field::new(0x80, 7);
    }
    pub mod MC_IO_TXCNTL_DPHY0_D1 {
        use super::Field;
        pub const BIASSEL: Field = Field::new(0x3, 0);
        pub const DRVDUTY: Field = Field::new(0xc, 2);
        pub const EDCTX_CLKGATE_EN: Field = Field::new(0x2000000, 25);
        pub const EMPH: Field = Field::new(0x40, 6);
        pub const LOWCMEN: Field = Field::new(0x10, 4);
        pub const NDRV: Field = Field::new(0xf00000, 20);
        pub const NTERM: Field = Field::new(0xf000, 12);
        pub const PDRV: Field = Field::new(0xf0000, 16);
        pub const PLL_LOOPBCK: Field = Field::new(0x8000000, 27);
        pub const PTERM: Field = Field::new(0xf00, 8);
        pub const QDR: Field = Field::new(0x20, 5);
        pub const TSTEN: Field = Field::new(0x1000000, 24);
        pub const TXBYPASS: Field = Field::new(0x4000000, 26);
        pub const TXBYPASS_DATA: Field = Field::new(0xf0000000, 28);
        pub const TXPD: Field = Field::new(0x80, 7);
    }
    pub mod MC_IO_TXCNTL_DPHY1_D0 {
        use super::Field;
        pub const BIASSEL: Field = Field::new(0x3, 0);
        pub const DRVDUTY: Field = Field::new(0xc, 2);
        pub const EDCTX_CLKGATE_EN: Field = Field::new(0x2000000, 25);
        pub const EMPH: Field = Field::new(0x40, 6);
        pub const LOWCMEN: Field = Field::new(0x10, 4);
        pub const NDRV: Field = Field::new(0xf00000, 20);
        pub const NTERM: Field = Field::new(0xf000, 12);
        pub const PDRV: Field = Field::new(0xf0000, 16);
        pub const PLL_LOOPBCK: Field = Field::new(0x8000000, 27);
        pub const PTERM: Field = Field::new(0xf00, 8);
        pub const QDR: Field = Field::new(0x20, 5);
        pub const TSTEN: Field = Field::new(0x1000000, 24);
        pub const TXBYPASS: Field = Field::new(0x4000000, 26);
        pub const TXBYPASS_DATA: Field = Field::new(0xf0000000, 28);
        pub const TXPD: Field = Field::new(0x80, 7);
    }
    pub mod MC_IO_TXCNTL_DPHY1_D1 {
        use super::Field;
        pub const BIASSEL: Field = Field::new(0x3, 0);
        pub const DRVDUTY: Field = Field::new(0xc, 2);
        pub const EDCTX_CLKGATE_EN: Field = Field::new(0x2000000, 25);
        pub const EMPH: Field = Field::new(0x40, 6);
        pub const LOWCMEN: Field = Field::new(0x10, 4);
        pub const NDRV: Field = Field::new(0xf00000, 20);
        pub const NTERM: Field = Field::new(0xf000, 12);
        pub const PDRV: Field = Field::new(0xf0000, 16);
        pub const PLL_LOOPBCK: Field = Field::new(0x8000000, 27);
        pub const PTERM: Field = Field::new(0xf00, 8);
        pub const QDR: Field = Field::new(0x20, 5);
        pub const TSTEN: Field = Field::new(0x1000000, 24);
        pub const TXBYPASS: Field = Field::new(0x4000000, 26);
        pub const TXBYPASS_DATA: Field = Field::new(0xf0000000, 28);
        pub const TXPD: Field = Field::new(0x80, 7);
    }
    pub mod MC_MCBVM_PERFCOUNTER0_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_MCBVM_PERFCOUNTER1_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_MCBVM_PERFCOUNTER2_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_MCBVM_PERFCOUNTER3_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_MCBVM_PERFCOUNTER_HI {
        use super::Field;
        pub const COMPARE_VALUE: Field = Field::new(0xffff0000, 16);
        pub const COUNTER_HI: Field = Field::new(0xffff, 0);
    }
    pub mod MC_MCBVM_PERFCOUNTER_LO {
        use super::Field;
        pub const COUNTER_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_MCBVM_PERFCOUNTER_RSLT_CNTL {
        use super::Field;
        pub const CLEAR_ALL: Field = Field::new(0x2000000, 25);
        pub const ENABLE_ANY: Field = Field::new(0x1000000, 24);
        pub const PERF_COUNTER_SELECT: Field = Field::new(0xf, 0);
        pub const START_TRIGGER: Field = Field::new(0xff00, 8);
        pub const STOP_ALL_ON_SATURATE: Field = Field::new(0x4000000, 26);
        pub const STOP_TRIGGER: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_MCDVM_PERFCOUNTER0_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_MCDVM_PERFCOUNTER1_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_MCDVM_PERFCOUNTER2_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_MCDVM_PERFCOUNTER3_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_MCDVM_PERFCOUNTER_HI {
        use super::Field;
        pub const COMPARE_VALUE: Field = Field::new(0xffff0000, 16);
        pub const COUNTER_HI: Field = Field::new(0xffff, 0);
    }
    pub mod MC_MCDVM_PERFCOUNTER_LO {
        use super::Field;
        pub const COUNTER_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_MCDVM_PERFCOUNTER_RSLT_CNTL {
        use super::Field;
        pub const CLEAR_ALL: Field = Field::new(0x2000000, 25);
        pub const ENABLE_ANY: Field = Field::new(0x1000000, 24);
        pub const PERF_COUNTER_SELECT: Field = Field::new(0xf, 0);
        pub const START_TRIGGER: Field = Field::new(0xff00, 8);
        pub const STOP_ALL_ON_SATURATE: Field = Field::new(0x4000000, 26);
        pub const STOP_TRIGGER: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_MEM_POWER_LS {
        use super::Field;
        pub const LS_HOLD: Field = Field::new(0xfc0, 6);
        pub const LS_SETUP: Field = Field::new(0x3f, 0);
    }
    pub mod MC_NPL_STATUS {
        use super::Field;
        pub const D0_NDELAY: Field = Field::new(0xc, 2);
        pub const D0_NEARLY: Field = Field::new(0x20, 5);
        pub const D0_PDELAY: Field = Field::new(0x3, 0);
        pub const D0_PEARLY: Field = Field::new(0x10, 4);
        pub const D1_NDELAY: Field = Field::new(0x300, 8);
        pub const D1_NEARLY: Field = Field::new(0x800, 11);
        pub const D1_PDELAY: Field = Field::new(0xc0, 6);
        pub const D1_PEARLY: Field = Field::new(0x400, 10);
    }
    pub mod MC_PHY_TIMING_2 {
        use super::Field;
        pub const ADR_CLKEN_D0: Field = Field::new(0x40000, 18);
        pub const ADR_CLKEN_D1: Field = Field::new(0x80000, 19);
        pub const IND_LD_CNT: Field = Field::new(0x7f, 0);
        pub const RXC0_FRC: Field = Field::new(0x1000, 12);
        pub const RXC0_INV: Field = Field::new(0x100, 8);
        pub const RXC1_FRC: Field = Field::new(0x2000, 13);
        pub const RXC1_INV: Field = Field::new(0x200, 9);
        pub const RXDPWRONC0_FRC: Field = Field::new(0x1000000, 24);
        pub const RXDPWRONC1_FRC: Field = Field::new(0x2000000, 25);
        pub const TXC0_FRC: Field = Field::new(0x4000, 14);
        pub const TXC0_INV: Field = Field::new(0x400, 10);
        pub const TXC1_FRC: Field = Field::new(0x8000, 15);
        pub const TXC1_INV: Field = Field::new(0x800, 11);
        pub const TX_CDREN_D0: Field = Field::new(0x10000, 16);
        pub const TX_CDREN_D1: Field = Field::new(0x20000, 17);
        pub const WR_DLY: Field = Field::new(0xf00000, 20);
    }
    pub mod MC_PHY_TIMING_D0 {
        use super::Field;
        pub const RXC0_DLY: Field = Field::new(0xf, 0);
        pub const RXC0_EXT: Field = Field::new(0xf0, 4);
        pub const RXC1_DLY: Field = Field::new(0xf00, 8);
        pub const RXC1_EXT: Field = Field::new(0xf000, 12);
        pub const TXC0_DLY: Field = Field::new(0x70000, 16);
        pub const TXC0_EXT: Field = Field::new(0xf00000, 20);
        pub const TXC1_DLY: Field = Field::new(0x7000000, 24);
        pub const TXC1_EXT: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_PHY_TIMING_D1 {
        use super::Field;
        pub const RXC0_DLY: Field = Field::new(0xf, 0);
        pub const RXC0_EXT: Field = Field::new(0xf0, 4);
        pub const RXC1_DLY: Field = Field::new(0xf00, 8);
        pub const RXC1_EXT: Field = Field::new(0xf000, 12);
        pub const TXC0_DLY: Field = Field::new(0x70000, 16);
        pub const TXC0_EXT: Field = Field::new(0xf00000, 20);
        pub const TXC1_DLY: Field = Field::new(0x7000000, 24);
        pub const TXC1_EXT: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_PMG_AUTO_CFG {
        use super::Field;
        pub const DLL_CNT: Field = Field::new(0xff000000, 24);
        pub const EXIT_ALLOW_STOP: Field = Field::new(0x800, 11);
        pub const MRS_WAIT_CNT: Field = Field::new(0xf0000, 16);
        pub const PREA_SRX: Field = Field::new(0x2000, 13);
        pub const RFS_SRX: Field = Field::new(0x1000, 12);
        pub const RST_MRS: Field = Field::new(0x2, 1);
        pub const RXPDNB: Field = Field::new(0x400000, 22);
        pub const SCDS_MODE: Field = Field::new(0x400, 10);
        pub const SELFREFR_COMMIT_0: Field = Field::new(0x8000, 15);
        pub const SELFREFR_COMMIT_1: Field = Field::new(0x800000, 23);
        pub const SS_ALWAYS_SLF: Field = Field::new(0x100, 8);
        pub const SS_S_SLF: Field = Field::new(0x200, 9);
        pub const STUTTER_EN: Field = Field::new(0x4000, 14);
        pub const SYC_CLK: Field = Field::new(0x1, 0);
        pub const TRI_MIO: Field = Field::new(0x4, 2);
        pub const WRITE_DURING_DLOCK: Field = Field::new(0x100000, 20);
        pub const XSR_TMR: Field = Field::new(0xf0, 4);
        pub const YCLK_ON: Field = Field::new(0x200000, 21);
    }
    pub mod MC_PMG_AUTO_CMD {
        use super::Field;
        pub const ADR: Field = Field::new(0x1ffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x20000000, 29);
        pub const ADR_MSB1: Field = Field::new(0x10000000, 28);
    }
    pub mod MC_PMG_CFG {
        use super::Field;
        pub const DPM_WAKE: Field = Field::new(0x400, 10);
        pub const EARLY_ACK_ACPI: Field = Field::new(0x400000, 22);
        pub const MRS_WAIT_CNT: Field = Field::new(0xf0000, 16);
        pub const PREA_SRX: Field = Field::new(0x2000, 13);
        pub const RFS_SRX: Field = Field::new(0x1000, 12);
        pub const RST_EMRS: Field = Field::new(0x4, 2);
        pub const RST_MRS: Field = Field::new(0x2, 1);
        pub const RST_MRS1: Field = Field::new(0x100, 8);
        pub const RST_MRS2: Field = Field::new(0x200, 9);
        pub const RXPDNB: Field = Field::new(0x2000000, 25);
        pub const SYC_CLK: Field = Field::new(0x1, 0);
        pub const TRI_MIO: Field = Field::new(0x8, 3);
        pub const WRITE_DURING_DLOCK: Field = Field::new(0x100000, 20);
        pub const XSR_TMR: Field = Field::new(0xf0, 4);
        pub const YCLK_ON: Field = Field::new(0x200000, 21);
        pub const ZQCL_SEND: Field = Field::new(0xc000000, 26);
    }
    pub mod MC_PMG_CMD_EMRS {
        use super::Field;
        pub const ADR: Field = Field::new(0xffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x20000000, 29);
        pub const ADR_MSB1: Field = Field::new(0x10000000, 28);
        pub const BNK_MSB: Field = Field::new(0x80000, 19);
        pub const CSB: Field = Field::new(0x600000, 21);
        pub const END: Field = Field::new(0x100000, 20);
        pub const MOP: Field = Field::new(0x70000, 16);
    }
    pub mod MC_PMG_CMD_MRS {
        use super::Field;
        pub const ADR: Field = Field::new(0xffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x20000000, 29);
        pub const ADR_MSB1: Field = Field::new(0x10000000, 28);
        pub const BNK_MSB: Field = Field::new(0x80000, 19);
        pub const CSB: Field = Field::new(0x600000, 21);
        pub const END: Field = Field::new(0x100000, 20);
        pub const MOP: Field = Field::new(0x70000, 16);
    }
    pub mod MC_PMG_CMD_MRS1 {
        use super::Field;
        pub const ADR: Field = Field::new(0xffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x20000000, 29);
        pub const ADR_MSB1: Field = Field::new(0x10000000, 28);
        pub const BNK_MSB: Field = Field::new(0x80000, 19);
        pub const CSB: Field = Field::new(0x600000, 21);
        pub const END: Field = Field::new(0x100000, 20);
        pub const MOP: Field = Field::new(0x70000, 16);
    }
    pub mod MC_PMG_CMD_MRS2 {
        use super::Field;
        pub const ADR: Field = Field::new(0xffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x20000000, 29);
        pub const ADR_MSB1: Field = Field::new(0x10000000, 28);
        pub const BNK_MSB: Field = Field::new(0x80000, 19);
        pub const CSB: Field = Field::new(0x600000, 21);
        pub const END: Field = Field::new(0x100000, 20);
        pub const MOP: Field = Field::new(0x70000, 16);
    }
    pub mod MC_RD_CB {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAX_BURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_RD_DB {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAX_BURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_RD_GRP_EXT {
        use super::Field;
        pub const DBSTEN0: Field = Field::new(0xf, 0);
        pub const TC0: Field = Field::new(0xf0, 4);
    }
    pub mod MC_RD_GRP_GFX {
        use super::Field;
        pub const ACPG: Field = Field::new(0xf000, 12);
        pub const ACPO: Field = Field::new(0xf0000, 16);
        pub const CP: Field = Field::new(0xf, 0);
        pub const ISP: Field = Field::new(0xf000000, 24);
        pub const SH: Field = Field::new(0xf0, 4);
        pub const TLS: Field = Field::new(0xf00, 8);
        pub const VP8: Field = Field::new(0xf0000000, 28);
        pub const XDMAM: Field = Field::new(0xf00000, 20);
    }
    pub mod MC_RD_GRP_LCL {
        use super::Field;
        pub const CB0: Field = Field::new(0xf000, 12);
        pub const CBCMASK0: Field = Field::new(0xf0000, 16);
        pub const CBFMASK0: Field = Field::new(0xf00000, 20);
        pub const DB0: Field = Field::new(0xf000000, 24);
        pub const DBHTILE0: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_RD_GRP_OTH {
        use super::Field;
        pub const HDP: Field = Field::new(0xf00, 8);
        pub const SAMMSP: Field = Field::new(0xf0000000, 28);
        pub const SDMA0: Field = Field::new(0xf0, 4);
        pub const SEM: Field = Field::new(0xf000, 12);
        pub const UMC: Field = Field::new(0xf0000, 16);
        pub const UVD: Field = Field::new(0xf00000, 20);
        pub const UVD_EXT0: Field = Field::new(0xf, 0);
        pub const UVD_EXT1: Field = Field::new(0xf000000, 24);
    }
    pub mod MC_RD_GRP_SYS {
        use super::Field;
        pub const DMIF: Field = Field::new(0xf000, 12);
        pub const MCIF: Field = Field::new(0xf0000, 16);
        pub const RLC: Field = Field::new(0xf, 0);
        pub const SDMA1: Field = Field::new(0xf00, 8);
        pub const SMU: Field = Field::new(0xf00000, 20);
        pub const VCE0: Field = Field::new(0xf000000, 24);
        pub const VCE1: Field = Field::new(0xf0000000, 28);
        pub const VMC: Field = Field::new(0xf0, 4);
    }
    pub mod MC_RD_HUB {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAX_BURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_RD_TC0 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAX_BURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_RD_TC1 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAX_BURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_RPB_ARB_CNTL {
        use super::Field;
        pub const ATC_SWITCH_NUM: Field = Field::new(0xff0000, 16);
        pub const RD_SWITCH_NUM: Field = Field::new(0xff00, 8);
        pub const WR_SWITCH_NUM: Field = Field::new(0xff, 0);
    }
    pub mod MC_RPB_BIF_CNTL {
        use super::Field;
        pub const ARB_SWITCH_NUM: Field = Field::new(0xff, 0);
        pub const XPB_SWITCH_NUM: Field = Field::new(0xff00, 8);
    }
    pub mod MC_RPB_CID_QUEUE_EX {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3e, 1);
        pub const START: Field = Field::new(0x1, 0);
    }
    pub mod MC_RPB_CID_QUEUE_EX_DATA {
        use super::Field;
        pub const READ_ENTRIES: Field = Field::new(0xffff0000, 16);
        pub const WRITE_ENTRIES: Field = Field::new(0xffff, 0);
    }
    pub mod MC_RPB_CID_QUEUE_RD {
        use super::Field;
        pub const CLIENT_ID: Field = Field::new(0xff, 0);
        pub const READ_QUEUE: Field = Field::new(0xc00, 10);
        pub const WRITE_QUEUE: Field = Field::new(0x300, 8);
    }
    pub mod MC_RPB_CID_QUEUE_WR {
        use super::Field;
        pub const CLIENT_ID: Field = Field::new(0xff, 0);
        pub const READ_QUEUE: Field = Field::new(0x1800, 11);
        pub const UPDATE: Field = Field::new(0x2000, 13);
        pub const UPDATE_MODE: Field = Field::new(0x100, 8);
        pub const WRITE_QUEUE: Field = Field::new(0x600, 9);
    }
    pub mod MC_RPB_CONF {
        use super::Field;
        pub const RPB_RD_PCIE_ORDER: Field = Field::new(0x10000, 16);
        pub const RPB_WR_PCIE_ORDER: Field = Field::new(0x20000, 17);
        pub const XPB_PCIE_ORDER: Field = Field::new(0x8000, 15);
    }
    pub mod MC_RPB_DBG1 {
        use super::Field;
        pub const DEBUG_BITS: Field = Field::new(0xfff00000, 20);
        pub const RPB_BIF_OUTSTANDING_RD: Field = Field::new(0xff, 0);
        pub const RPB_BIF_OUTSTANDING_RD_32B: Field = Field::new(0xfff00, 8);
    }
    pub mod MC_RPB_EFF_CNTL {
        use super::Field;
        pub const RD_LAZY_TIMER: Field = Field::new(0xff00, 8);
        pub const WR_LAZY_TIMER: Field = Field::new(0xff, 0);
    }
    pub mod MC_RPB_IF_CONF {
        use super::Field;
        pub const OUTSTANDING_WRRET_ASK: Field = Field::new(0xff00, 8);
        pub const RPB_BIF_CREDITS: Field = Field::new(0xff, 0);
    }
    pub mod MC_RPB_PERFCOUNTER0_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_RPB_PERFCOUNTER1_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_RPB_PERFCOUNTER2_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_RPB_PERFCOUNTER3_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_RPB_PERFCOUNTER_HI {
        use super::Field;
        pub const COMPARE_VALUE: Field = Field::new(0xffff0000, 16);
        pub const COUNTER_HI: Field = Field::new(0xffff, 0);
    }
    pub mod MC_RPB_PERFCOUNTER_LO {
        use super::Field;
        pub const COUNTER_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_RPB_PERFCOUNTER_RSLT_CNTL {
        use super::Field;
        pub const CLEAR_ALL: Field = Field::new(0x2000000, 25);
        pub const ENABLE_ANY: Field = Field::new(0x1000000, 24);
        pub const PERF_COUNTER_SELECT: Field = Field::new(0xf, 0);
        pub const START_TRIGGER: Field = Field::new(0xff00, 8);
        pub const STOP_ALL_ON_SATURATE: Field = Field::new(0x4000000, 26);
        pub const STOP_TRIGGER: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_RPB_PERF_COUNTER_CNTL {
        use super::Field;
        pub const CLEAR_ALL_PERF_COUNTERS: Field = Field::new(0x8, 3);
        pub const CLEAR_SELECTED_PERF_COUNTER: Field = Field::new(0x4, 2);
        pub const ENABLE_PERF_COUNTERS: Field = Field::new(0x1e0, 5);
        pub const PERF_COUNTER_ASSIGN_0: Field = Field::new(0x3e00, 9);
        pub const PERF_COUNTER_ASSIGN_1: Field = Field::new(0x7c000, 14);
        pub const PERF_COUNTER_ASSIGN_2: Field = Field::new(0xf80000, 19);
        pub const PERF_COUNTER_ASSIGN_3: Field = Field::new(0x1f000000, 24);
        pub const PERF_COUNTER_SELECT: Field = Field::new(0x3, 0);
        pub const STOP_ON_COUNTER_SATURATION: Field = Field::new(0x10, 4);
    }
    pub mod MC_RPB_PERF_COUNTER_STATUS {
        use super::Field;
        pub const PERFORMANCE_COUNTER_VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_RPB_RD_SWITCH_CNTL {
        use super::Field;
        pub const QUEUE0_SWITCH_NUM: Field = Field::new(0xff, 0);
        pub const QUEUE1_SWITCH_NUM: Field = Field::new(0xff00, 8);
        pub const QUEUE2_SWITCH_NUM: Field = Field::new(0xff0000, 16);
        pub const QUEUE3_SWITCH_NUM: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_RPB_TCI_CNTL {
        use super::Field;
        pub const TCI_ENABLE: Field = Field::new(0x1, 0);
        pub const TCI_MAX_READS: Field = Field::new(0xff000000, 24);
        pub const TCI_MAX_WRITES: Field = Field::new(0xff0000, 16);
        pub const TCI_POLICY: Field = Field::new(0x6, 1);
        pub const TCI_REQ_CREDITS: Field = Field::new(0xff00, 8);
        pub const TCI_VMID: Field = Field::new(0xf0, 4);
        pub const TCI_VOL: Field = Field::new(0x8, 3);
    }
    pub mod MC_RPB_TCI_CNTL2 {
        use super::Field;
        pub const TCI_EXE: Field = Field::new(0x40, 6);
        pub const TCI_MTYPE: Field = Field::new(0x6, 1);
        pub const TCI_PERF_CNTR_EN: Field = Field::new(0x20, 5);
        pub const TCI_PHYSICAL: Field = Field::new(0x10, 4);
        pub const TCI_POLICY: Field = Field::new(0x1, 0);
        pub const TCI_SNOOP: Field = Field::new(0x8, 3);
    }
    pub mod MC_RPB_WR_COMBINE_CNTL {
        use super::Field;
        pub const WC_ALIGN: Field = Field::new(0x80, 7);
        pub const WC_ENABLE: Field = Field::new(0x1, 0);
        pub const WC_FLUSH_TIMER: Field = Field::new(0x78, 3);
        pub const WC_MAX_PACKET_SIZE: Field = Field::new(0x6, 1);
    }
    pub mod MC_RPB_WR_SWITCH_CNTL {
        use super::Field;
        pub const QUEUE0_SWITCH_NUM: Field = Field::new(0xff, 0);
        pub const QUEUE1_SWITCH_NUM: Field = Field::new(0xff00, 8);
        pub const QUEUE2_SWITCH_NUM: Field = Field::new(0xff0000, 16);
        pub const QUEUE3_SWITCH_NUM: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_SEQ_BIT_REMAP_B0_D0 {
        use super::Field;
        pub const BIT0: Field = Field::new(0x7, 0);
        pub const BIT1: Field = Field::new(0x38, 3);
        pub const BIT2: Field = Field::new(0x1c0, 6);
        pub const BIT3: Field = Field::new(0xe00, 9);
        pub const BIT4: Field = Field::new(0x7000, 12);
        pub const BIT5: Field = Field::new(0x38000, 15);
        pub const BIT6: Field = Field::new(0x1c0000, 18);
        pub const BIT7: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_SEQ_BIT_REMAP_B0_D1 {
        use super::Field;
        pub const BIT0: Field = Field::new(0x7, 0);
        pub const BIT1: Field = Field::new(0x38, 3);
        pub const BIT2: Field = Field::new(0x1c0, 6);
        pub const BIT3: Field = Field::new(0xe00, 9);
        pub const BIT4: Field = Field::new(0x7000, 12);
        pub const BIT5: Field = Field::new(0x38000, 15);
        pub const BIT6: Field = Field::new(0x1c0000, 18);
        pub const BIT7: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_SEQ_BIT_REMAP_B1_D0 {
        use super::Field;
        pub const BIT0: Field = Field::new(0x7, 0);
        pub const BIT1: Field = Field::new(0x38, 3);
        pub const BIT2: Field = Field::new(0x1c0, 6);
        pub const BIT3: Field = Field::new(0xe00, 9);
        pub const BIT4: Field = Field::new(0x7000, 12);
        pub const BIT5: Field = Field::new(0x38000, 15);
        pub const BIT6: Field = Field::new(0x1c0000, 18);
        pub const BIT7: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_SEQ_BIT_REMAP_B1_D1 {
        use super::Field;
        pub const BIT0: Field = Field::new(0x7, 0);
        pub const BIT1: Field = Field::new(0x38, 3);
        pub const BIT2: Field = Field::new(0x1c0, 6);
        pub const BIT3: Field = Field::new(0xe00, 9);
        pub const BIT4: Field = Field::new(0x7000, 12);
        pub const BIT5: Field = Field::new(0x38000, 15);
        pub const BIT6: Field = Field::new(0x1c0000, 18);
        pub const BIT7: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_SEQ_BIT_REMAP_B2_D0 {
        use super::Field;
        pub const BIT0: Field = Field::new(0x7, 0);
        pub const BIT1: Field = Field::new(0x38, 3);
        pub const BIT2: Field = Field::new(0x1c0, 6);
        pub const BIT3: Field = Field::new(0xe00, 9);
        pub const BIT4: Field = Field::new(0x7000, 12);
        pub const BIT5: Field = Field::new(0x38000, 15);
        pub const BIT6: Field = Field::new(0x1c0000, 18);
        pub const BIT7: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_SEQ_BIT_REMAP_B2_D1 {
        use super::Field;
        pub const BIT0: Field = Field::new(0x7, 0);
        pub const BIT1: Field = Field::new(0x38, 3);
        pub const BIT2: Field = Field::new(0x1c0, 6);
        pub const BIT3: Field = Field::new(0xe00, 9);
        pub const BIT4: Field = Field::new(0x7000, 12);
        pub const BIT5: Field = Field::new(0x38000, 15);
        pub const BIT6: Field = Field::new(0x1c0000, 18);
        pub const BIT7: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_SEQ_BIT_REMAP_B3_D0 {
        use super::Field;
        pub const BIT0: Field = Field::new(0x7, 0);
        pub const BIT1: Field = Field::new(0x38, 3);
        pub const BIT2: Field = Field::new(0x1c0, 6);
        pub const BIT3: Field = Field::new(0xe00, 9);
        pub const BIT4: Field = Field::new(0x7000, 12);
        pub const BIT5: Field = Field::new(0x38000, 15);
        pub const BIT6: Field = Field::new(0x1c0000, 18);
        pub const BIT7: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_SEQ_BIT_REMAP_B3_D1 {
        use super::Field;
        pub const BIT0: Field = Field::new(0x7, 0);
        pub const BIT1: Field = Field::new(0x38, 3);
        pub const BIT2: Field = Field::new(0x1c0, 6);
        pub const BIT3: Field = Field::new(0xe00, 9);
        pub const BIT4: Field = Field::new(0x7000, 12);
        pub const BIT5: Field = Field::new(0x38000, 15);
        pub const BIT6: Field = Field::new(0x1c0000, 18);
        pub const BIT7: Field = Field::new(0xe00000, 21);
    }
    pub mod MC_SEQ_BYTE_REMAP_D0 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0x3, 0);
        pub const BYTE1: Field = Field::new(0xc, 2);
        pub const BYTE2: Field = Field::new(0x30, 4);
        pub const BYTE3: Field = Field::new(0xc0, 6);
    }
    pub mod MC_SEQ_BYTE_REMAP_D1 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0x3, 0);
        pub const BYTE1: Field = Field::new(0xc, 2);
        pub const BYTE2: Field = Field::new(0x30, 4);
        pub const BYTE3: Field = Field::new(0xc0, 6);
    }
    pub mod MC_SEQ_CAS_TIMING {
        use super::Field;
        pub const TCCDL: Field = Field::new(0xe00, 9);
        pub const TCL: Field = Field::new(0x1f000000, 24);
        pub const TNOPR: Field = Field::new(0xc, 2);
        pub const TNOPW: Field = Field::new(0x3, 0);
        pub const TR2R: Field = Field::new(0xf000, 12);
        pub const TR2W: Field = Field::new(0x1f0, 4);
        pub const TW2R: Field = Field::new(0x1f0000, 16);
    }
    pub mod MC_SEQ_CAS_TIMING_LP {
        use super::Field;
        pub const TCCDL: Field = Field::new(0xe00, 9);
        pub const TCL: Field = Field::new(0x1f000000, 24);
        pub const TNOPR: Field = Field::new(0xc, 2);
        pub const TNOPW: Field = Field::new(0x3, 0);
        pub const TR2R: Field = Field::new(0xf000, 12);
        pub const TR2W: Field = Field::new(0x1f0, 4);
        pub const TW2R: Field = Field::new(0x1f0000, 16);
    }
    pub mod MC_SEQ_CG {
        use super::Field;
        pub const CG_SEQ_REQ: Field = Field::new(0xff, 0);
        pub const CG_SEQ_RESP: Field = Field::new(0xff00, 8);
        pub const SEQ_CG_REQ: Field = Field::new(0xff0000, 16);
        pub const SEQ_CG_RESP: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_SEQ_CMD {
        use super::Field;
        pub const ADR: Field = Field::new(0xffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x20000000, 29);
        pub const ADR_MSB1: Field = Field::new(0x10000000, 28);
        pub const CHAN0: Field = Field::new(0x1000000, 24);
        pub const CHAN1: Field = Field::new(0x2000000, 25);
        pub const CSB: Field = Field::new(0x600000, 21);
        pub const END: Field = Field::new(0x100000, 20);
        pub const MOP: Field = Field::new(0xf0000, 16);
    }
    pub mod MC_SEQ_CNTL {
        use super::Field;
        pub const ARB_REQCMD_WMK: Field = Field::new(0xf00000, 20);
        pub const ARB_REQDAT_WMK: Field = Field::new(0xf000000, 24);
        pub const ARB_RTDAT_WMK: Field = Field::new(0xf0000000, 28);
        pub const BANKGROUP_ENB: Field = Field::new(0x40000, 18);
        pub const BANKGROUP_SIZE: Field = Field::new(0x20000, 17);
        pub const CHANNEL_DISABLE: Field = Field::new(0x300, 8);
        pub const DAT_INV: Field = Field::new(0x40, 6);
        pub const MEM_ADDR_MAP_BANK: Field = Field::new(0xc, 2);
        pub const MEM_ADDR_MAP_COLS: Field = Field::new(0x3, 0);
        pub const MSKOFF_DAT_TH: Field = Field::new(0x8000, 15);
        pub const MSKOFF_DAT_TL: Field = Field::new(0x4000, 14);
        pub const MSK_DF1: Field = Field::new(0x80, 7);
        pub const RET_HOLD_EOP: Field = Field::new(0x10000, 16);
        pub const RTR_OVERRIDE: Field = Field::new(0x80000, 19);
        pub const SAFE_MODE: Field = Field::new(0x30, 4);
    }
    pub mod MC_SEQ_CNTL_2 {
        use super::Field;
        pub const ARB_RTDAT_WMK_MSB: Field = Field::new(0x300, 8);
        pub const DRST_NSTR: Field = Field::new(0xfc00, 10);
        pub const DRST_PD: Field = Field::new(0x20, 5);
        pub const DRST_PDRV: Field = Field::new(0xf, 0);
        pub const DRST_PSTR: Field = Field::new(0x3f0000, 16);
        pub const DRST_PU: Field = Field::new(0x10, 4);
        pub const PLL_RX_PWRON_D0: Field = Field::new(0xf000000, 24);
        pub const PLL_RX_PWRON_D1: Field = Field::new(0xf0000000, 28);
        pub const PLL_TX_PWRON_D0: Field = Field::new(0x400000, 22);
        pub const PLL_TX_PWRON_D1: Field = Field::new(0x800000, 23);
    }
    pub mod MC_SEQ_CNTL_3 {
        use super::Field;
        pub const CAC_EN: Field = Field::new(0x80000000, 31);
        pub const DBI_FRC: Field = Field::new(0x200000, 21);
        pub const DQS_FRC: Field = Field::new(0x800000, 23);
        pub const DQS_FRC_PAT: Field = Field::new(0xf000000, 24);
        pub const FCK_FRC: Field = Field::new(0x100000, 20);
        pub const IDSC_EN: Field = Field::new(0x40000000, 30);
        pub const PIPE_DELAY_IN_D0: Field = Field::new(0x38, 3);
        pub const PIPE_DELAY_IN_D1: Field = Field::new(0xe00, 9);
        pub const PIPE_DELAY_OUT_D0: Field = Field::new(0x7, 0);
        pub const PIPE_DELAY_OUT_D1: Field = Field::new(0x1c0, 6);
        pub const PRGRM_CDC: Field = Field::new(0x400000, 22);
        pub const REPCG_EN_D0: Field = Field::new(0x1000, 12);
        pub const REPCG_EN_D1: Field = Field::new(0x2000, 13);
        pub const REPCG_OFF_DLY: Field = Field::new(0xf0000, 16);
    }
    pub mod MC_SEQ_DLL_STBY {
        use super::Field;
        pub const EN: Field = Field::new(0x1, 0);
        pub const ENTR_DLY: Field = Field::new(0xe0, 5);
        pub const EXIT_DLY: Field = Field::new(0x3f000000, 24);
        pub const MSTRSTBY_FRC: Field = Field::new(0x8, 3);
        pub const MSTRSTBY_VAL: Field = Field::new(0x10, 4);
        pub const STBY_DLY: Field = Field::new(0xf00, 8);
        pub const TCKE_EXTN: Field = Field::new(0xff0000, 16);
        pub const TCKE_PULSE_EXTN: Field = Field::new(0xf000, 12);
        pub const VCTRLADC_FRC: Field = Field::new(0x2, 1);
        pub const VCTRLADC_VAL: Field = Field::new(0x4, 2);
    }
    pub mod MC_SEQ_DLL_STBY_LP {
        use super::Field;
        pub const EN: Field = Field::new(0x1, 0);
        pub const ENTR_DLY: Field = Field::new(0xe0, 5);
        pub const EXIT_DLY: Field = Field::new(0x3f000000, 24);
        pub const MSTRSTBY_FRC: Field = Field::new(0x8, 3);
        pub const MSTRSTBY_VAL: Field = Field::new(0x10, 4);
        pub const STBY_DLY: Field = Field::new(0xf00, 8);
        pub const TCKE_EXTN: Field = Field::new(0xff0000, 16);
        pub const TCKE_PULSE_EXTN: Field = Field::new(0xf000, 12);
        pub const VCTRLADC_FRC: Field = Field::new(0x2, 1);
        pub const VCTRLADC_VAL: Field = Field::new(0x4, 2);
    }
    pub mod MC_SEQ_DRAM {
        use super::Field;
        pub const ADR_2CK: Field = Field::new(0x1, 0);
        pub const ADR_DF1: Field = Field::new(0x4, 2);
        pub const ADR_MUX: Field = Field::new(0x2, 1);
        pub const AP8: Field = Field::new(0x8, 3);
        pub const BO4: Field = Field::new(0x4000, 14);
        pub const CKE_ACT: Field = Field::new(0x2000, 13);
        pub const CKE_DYN: Field = Field::new(0x1000, 12);
        pub const DAT_DF1: Field = Field::new(0x10, 4);
        pub const DAT_INV: Field = Field::new(0x1000000, 24);
        pub const DLL_CLR: Field = Field::new(0x8000, 15);
        pub const DLL_CNT: Field = Field::new(0xff0000, 16);
        pub const DQM_ACT: Field = Field::new(0x80, 7);
        pub const DQM_DF1: Field = Field::new(0x40, 6);
        pub const DQS_DF1: Field = Field::new(0x20, 5);
        pub const INV_ACM: Field = Field::new(0x2000000, 25);
        pub const ODT_ACT: Field = Field::new(0x8000000, 27);
        pub const ODT_ENB: Field = Field::new(0x4000000, 26);
        pub const RDSTRB_RSYC_DIS: Field = Field::new(0x80000000, 31);
        pub const RST_CTL: Field = Field::new(0x10000000, 28);
        pub const STB_CNT: Field = Field::new(0xf00, 8);
        pub const TRI_CKE: Field = Field::new(0x40000000, 30);
        pub const TRI_MIO_DYN: Field = Field::new(0x20000000, 29);
    }
    pub mod MC_SEQ_DRAM_2 {
        use super::Field;
        pub const ADBI_ACT: Field = Field::new(0x4000000, 26);
        pub const ADBI_DF1: Field = Field::new(0x2000000, 25);
        pub const ADR_DBI: Field = Field::new(0x2, 1);
        pub const ADR_DBI_ACM: Field = Field::new(0x4, 2);
        pub const ADR_DDR: Field = Field::new(0x1, 0);
        pub const BNK_MRS: Field = Field::new(0x2000, 13);
        pub const CMD_QDR: Field = Field::new(0x8, 3);
        pub const CS_BY16: Field = Field::new(0x80000000, 31);
        pub const DAT_QDR: Field = Field::new(0x10, 4);
        pub const DBI_ACT: Field = Field::new(0x10000000, 28);
        pub const DBI_DF1: Field = Field::new(0x8000000, 27);
        pub const DBI_EDC_DF1: Field = Field::new(0x20000000, 29);
        pub const DBI_OVR: Field = Field::new(0x4000, 14);
        pub const DLL_EST: Field = Field::new(0x1000, 12);
        pub const DQM_EST: Field = Field::new(0x80, 7);
        pub const PCH_BNK: Field = Field::new(0x1000000, 24);
        pub const PLL_CLR: Field = Field::new(0x800, 11);
        pub const PLL_CNT: Field = Field::new(0xff0000, 16);
        pub const PLL_EST: Field = Field::new(0x400, 10);
        pub const RDAT_EDC: Field = Field::new(0x40, 6);
        pub const RD_DQS: Field = Field::new(0x100, 8);
        pub const TESTCHIP_EN: Field = Field::new(0x40000000, 30);
        pub const TRI_CLK: Field = Field::new(0x8000, 15);
        pub const WDAT_EDC: Field = Field::new(0x20, 5);
        pub const WR_DQS: Field = Field::new(0x200, 9);
    }
    pub mod MC_SEQ_DRAM_ERROR_INSERTION {
        use super::Field;
        pub const RX: Field = Field::new(0xffff0000, 16);
        pub const TX: Field = Field::new(0xffff, 0);
    }
    pub mod MC_SEQ_FIFO_CTL {
        use super::Field;
        pub const CG_DIS_D0: Field = Field::new(0x100, 8);
        pub const CG_DIS_D1: Field = Field::new(0x200, 9);
        pub const R_DQS_FRC: Field = Field::new(0x10000000, 28);
        pub const R_DQS_LD_INIT: Field = Field::new(0xf00000, 20);
        pub const R_DQS_STEP: Field = Field::new(0xf000000, 24);
        pub const R_LD_INIT: Field = Field::new(0x30, 4);
        pub const R_SYC_SEL: Field = Field::new(0xc0, 6);
        pub const SYC_DLY: Field = Field::new(0x7000, 12);
        pub const W_ASYC_EXT: Field = Field::new(0x30000, 16);
        pub const W_DSYC_EXT: Field = Field::new(0xc0000, 18);
        pub const W_LD_INIT_D0: Field = Field::new(0x3, 0);
        pub const W_LD_INIT_D1: Field = Field::new(0xc00, 10);
        pub const W_SYC_SEL: Field = Field::new(0xc, 2);
    }
    pub mod MC_SEQ_G5PDX_CMD0 {
        use super::Field;
        pub const CMD: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_G5PDX_CMD0_LP {
        use super::Field;
        pub const CMD: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_G5PDX_CMD1 {
        use super::Field;
        pub const CMD: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_G5PDX_CMD1_LP {
        use super::Field;
        pub const CMD: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_G5PDX_CTRL {
        use super::Field;
        pub const CH0_ENABLE: Field = Field::new(0x1, 0);
        pub const CH1_ENABLE: Field = Field::new(0x2, 1);
        pub const TMRD: Field = Field::new(0xf00000, 20);
        pub const TMRS2WCK: Field = Field::new(0xf000, 12);
        pub const TPD2MRS: Field = Field::new(0x3f0, 4);
        pub const TWCK2MRS: Field = Field::new(0xf0000, 16);
        pub const WCKOFF_EARLY: Field = Field::new(0x4, 2);
        pub const WCKOFF_LATE: Field = Field::new(0x8, 3);
    }
    pub mod MC_SEQ_G5PDX_CTRL_LP {
        use super::Field;
        pub const CH0_ENABLE: Field = Field::new(0x1, 0);
        pub const CH1_ENABLE: Field = Field::new(0x2, 1);
        pub const TMRD: Field = Field::new(0xf00000, 20);
        pub const TMRS2WCK: Field = Field::new(0xf000, 12);
        pub const TPD2MRS: Field = Field::new(0x3f0, 4);
        pub const TWCK2MRS: Field = Field::new(0xf0000, 16);
        pub const WCKOFF_EARLY: Field = Field::new(0x4, 2);
        pub const WCKOFF_LATE: Field = Field::new(0x8, 3);
    }
    pub mod MC_SEQ_IO_DEBUG_DATA {
        use super::Field;
        pub const IO_DEBUG_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_IO_DEBUG_INDEX {
        use super::Field;
        pub const IO_DEBUG_INDEX: Field = Field::new(0x1ff, 0);
    }
    pub mod MC_SEQ_IO_RDBI {
        use super::Field;
        pub const MASK: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_IO_REDC {
        use super::Field;
        pub const EDC: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_IO_RESERVE_D0 {
        use super::Field;
        pub const APHY_RSV: Field = Field::new(0xff000000, 24);
        pub const DPHY0_RSV: Field = Field::new(0xfff, 0);
        pub const DPHY1_RSV: Field = Field::new(0xfff000, 12);
    }
    pub mod MC_SEQ_IO_RESERVE_D1 {
        use super::Field;
        pub const APHY_RSV: Field = Field::new(0xff000000, 24);
        pub const DPHY0_RSV: Field = Field::new(0xfff, 0);
        pub const DPHY1_RSV: Field = Field::new(0xfff000, 12);
    }
    pub mod MC_SEQ_IO_RWORD0 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_IO_RWORD1 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_IO_RWORD2 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_IO_RWORD3 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_IO_RWORD4 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_IO_RWORD5 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_IO_RWORD6 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_IO_RWORD7 {
        use super::Field;
        pub const RDATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_MISC0 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_MISC1 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_MISC3 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_MISC4 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_MISC5 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_MISC6 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_MISC7 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_MISC8 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_MISC9 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_MISC_TIMING {
        use super::Field;
        pub const TRFC: Field = Field::new(0x1ff00000, 20);
        pub const TRP: Field = Field::new(0xf8000, 15);
        pub const TRP_RDA: Field = Field::new(0x3f00, 8);
        pub const TRP_WRA: Field = Field::new(0x3f, 0);
    }
    pub mod MC_SEQ_MISC_TIMING2 {
        use super::Field;
        pub const FAW: Field = Field::new(0x1f00, 8);
        pub const PA2RDATA: Field = Field::new(0x7, 0);
        pub const PA2WDATA: Field = Field::new(0x70, 4);
        pub const T32AW: Field = Field::new(0x1e00000, 21);
        pub const TREDC: Field = Field::new(0xe000, 13);
        pub const TWDATATR: Field = Field::new(0xf0000000, 28);
        pub const TWEDC: Field = Field::new(0x1f0000, 16);
    }
    pub mod MC_SEQ_MISC_TIMING2_LP {
        use super::Field;
        pub const FAW: Field = Field::new(0x1f00, 8);
        pub const PA2RDATA: Field = Field::new(0x7, 0);
        pub const PA2WDATA: Field = Field::new(0x70, 4);
        pub const TADR: Field = Field::new(0xe00000, 21);
        pub const TFCKTR: Field = Field::new(0xf000000, 24);
        pub const TREDC: Field = Field::new(0xe000, 13);
        pub const TWDATATR: Field = Field::new(0xf0000000, 28);
        pub const TWEDC: Field = Field::new(0x1f0000, 16);
    }
    pub mod MC_SEQ_MISC_TIMING_LP {
        use super::Field;
        pub const TRFC: Field = Field::new(0x1ff00000, 20);
        pub const TRP: Field = Field::new(0xf8000, 15);
        pub const TRP_RDA: Field = Field::new(0x3f00, 8);
        pub const TRP_WRA: Field = Field::new(0x3f, 0);
    }
    pub mod MC_SEQ_MPLL_OVERRIDE {
        use super::Field;
        pub const AD_PLL_RESET_OVERRIDE: Field = Field::new(0x1, 0);
        pub const ATGM_CLK_SEL_OVERRIDE: Field = Field::new(0x20, 5);
        pub const DQ_0_0_PLL_RESET_OVERRIDE: Field = Field::new(0x2, 1);
        pub const DQ_0_1_PLL_RESET_OVERRIDE: Field = Field::new(0x4, 2);
        pub const DQ_1_0_PLL_RESET_OVERRIDE: Field = Field::new(0x8, 3);
        pub const DQ_1_1_PLL_RESET_OVERRIDE: Field = Field::new(0x10, 4);
        pub const TEST_BYPASS_CLK_EN_OVERRIDE: Field = Field::new(0x40, 6);
        pub const TEST_BYPASS_CLK_SEL_OVERRIDE: Field = Field::new(0x80, 7);
    }
    pub mod MC_SEQ_PERF_CNTL {
        use super::Field;
        pub const CNTL: Field = Field::new(0xc0000000, 30);
        pub const MONITOR_PERIOD: Field = Field::new(0x3fffffff, 0);
    }
    pub mod MC_SEQ_PERF_CNTL_1 {
        use super::Field;
        pub const PAUSE: Field = Field::new(0x1, 0);
        pub const SEL_A_MSB: Field = Field::new(0x100, 8);
        pub const SEL_B_MSB: Field = Field::new(0x200, 9);
        pub const SEL_CH0_C_MSB: Field = Field::new(0x400, 10);
        pub const SEL_CH0_D_MSB: Field = Field::new(0x800, 11);
        pub const SEL_CH1_A_MSB: Field = Field::new(0x1000, 12);
        pub const SEL_CH1_B_MSB: Field = Field::new(0x2000, 13);
        pub const SEL_CH1_C_MSB: Field = Field::new(0x4000, 14);
        pub const SEL_CH1_D_MSB: Field = Field::new(0x8000, 15);
    }
    pub mod MC_SEQ_PERF_SEQ_CNT_A_I0 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_PERF_SEQ_CNT_A_I1 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_PERF_SEQ_CNT_B_I0 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_PERF_SEQ_CNT_B_I1 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_PERF_SEQ_CNT_C_I0 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_PERF_SEQ_CNT_C_I1 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_PERF_SEQ_CNT_D_I0 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_PERF_SEQ_CNT_D_I1 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_PERF_SEQ_CTL {
        use super::Field;
        pub const SEL_A: Field = Field::new(0xf, 0);
        pub const SEL_B: Field = Field::new(0xf0, 4);
        pub const SEL_CH0_C: Field = Field::new(0xf00, 8);
        pub const SEL_CH0_D: Field = Field::new(0xf000, 12);
        pub const SEL_CH1_A: Field = Field::new(0xf0000, 16);
        pub const SEL_CH1_B: Field = Field::new(0xf00000, 20);
        pub const SEL_CH1_C: Field = Field::new(0xf000000, 24);
        pub const SEL_CH1_D: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_PHYREG_BCAST {
        use super::Field;
        pub const ADR_MASK: Field = Field::new(0x8000, 15);
        pub const CH0_EN: Field = Field::new(0x1, 0);
        pub const CH1_EN: Field = Field::new(0x2, 1);
        pub const CKE_MASK: Field = Field::new(0x80, 7);
        pub const CLK_MASK: Field = Field::new(0x2000, 13);
        pub const CMD_MASK: Field = Field::new(0x4000, 14);
        pub const DBI_MASK: Field = Field::new(0x200, 9);
        pub const DQ_MASK: Field = Field::new(0x100, 8);
        pub const EDC_MASK: Field = Field::new(0x400, 10);
        pub const WCDR_MASK: Field = Field::new(0x1000, 12);
        pub const WCK_MASK: Field = Field::new(0x800, 11);
    }
    pub mod MC_SEQ_PMG_CMD_EMRS_LP {
        use super::Field;
        pub const ADR: Field = Field::new(0xffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x20000000, 29);
        pub const ADR_MSB1: Field = Field::new(0x10000000, 28);
        pub const BNK_MSB: Field = Field::new(0x80000, 19);
        pub const CSB: Field = Field::new(0x600000, 21);
        pub const END: Field = Field::new(0x100000, 20);
        pub const MOP: Field = Field::new(0x70000, 16);
    }
    pub mod MC_SEQ_PMG_CMD_MRS1_LP {
        use super::Field;
        pub const ADR: Field = Field::new(0xffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x20000000, 29);
        pub const ADR_MSB1: Field = Field::new(0x10000000, 28);
        pub const BNK_MSB: Field = Field::new(0x80000, 19);
        pub const CSB: Field = Field::new(0x600000, 21);
        pub const END: Field = Field::new(0x100000, 20);
        pub const MOP: Field = Field::new(0x70000, 16);
    }
    pub mod MC_SEQ_PMG_CMD_MRS2_LP {
        use super::Field;
        pub const ADR: Field = Field::new(0xffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x20000000, 29);
        pub const ADR_MSB1: Field = Field::new(0x10000000, 28);
        pub const BNK_MSB: Field = Field::new(0x80000, 19);
        pub const CSB: Field = Field::new(0x600000, 21);
        pub const END: Field = Field::new(0x100000, 20);
        pub const MOP: Field = Field::new(0x70000, 16);
    }
    pub mod MC_SEQ_PMG_CMD_MRS_LP {
        use super::Field;
        pub const ADR: Field = Field::new(0xffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x20000000, 29);
        pub const ADR_MSB1: Field = Field::new(0x10000000, 28);
        pub const BNK_MSB: Field = Field::new(0x80000, 19);
        pub const CSB: Field = Field::new(0x600000, 21);
        pub const END: Field = Field::new(0x100000, 20);
        pub const MOP: Field = Field::new(0x70000, 16);
    }
    pub mod MC_SEQ_PMG_DVS_CMD {
        use super::Field;
        pub const ADR: Field = Field::new(0xffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x1000000, 24);
        pub const ADR_MSB1: Field = Field::new(0x800000, 23);
        pub const BNK_MSB: Field = Field::new(0x80000, 19);
        pub const CSB: Field = Field::new(0x600000, 21);
        pub const END: Field = Field::new(0x100000, 20);
        pub const MOP: Field = Field::new(0x70000, 16);
    }
    pub mod MC_SEQ_PMG_DVS_CMD_LP {
        use super::Field;
        pub const ADR: Field = Field::new(0xffff, 0);
        pub const ADR_MSB0: Field = Field::new(0x1000000, 24);
        pub const ADR_MSB1: Field = Field::new(0x800000, 23);
        pub const BNK_MSB: Field = Field::new(0x80000, 19);
        pub const CSB: Field = Field::new(0x600000, 21);
        pub const END: Field = Field::new(0x100000, 20);
        pub const MOP: Field = Field::new(0x70000, 16);
    }
    pub mod MC_SEQ_PMG_DVS_CTL {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const TDVS: Field = Field::new(0x3e, 1);
    }
    pub mod MC_SEQ_PMG_DVS_CTL_LP {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const TDVS: Field = Field::new(0x3e, 1);
    }
    pub mod MC_SEQ_PMG_PG_HWCNTL {
        use super::Field;
        pub const ACAO: Field = Field::new(0x40000, 18);
        pub const AC_DLY: Field = Field::new(0x300, 8);
        pub const D_DLY: Field = Field::new(0xc0, 6);
        pub const G_DLY: Field = Field::new(0x3c00, 10);
        pub const PWRGATE_EN: Field = Field::new(0x1, 0);
        pub const RXAO: Field = Field::new(0x20000, 17);
        pub const STAGGER_EN: Field = Field::new(0x2, 1);
        pub const TPGCG: Field = Field::new(0x3c, 2);
        pub const TXAO: Field = Field::new(0x10000, 16);
    }
    pub mod MC_SEQ_PMG_PG_SWCNTL_0 {
        use super::Field;
        pub const GMCON_SR_COMMIT: Field = Field::new(0x80000000, 31);
        pub const PMA0_AC_ENB: Field = Field::new(0x10000, 16);
        pub const PMD0_DBI_RX_ENB: Field = Field::new(0x20, 5);
        pub const PMD0_DBI_TX_ENB: Field = Field::new(0x2, 1);
        pub const PMD0_DQ_RX_ENB: Field = Field::new(0x10, 4);
        pub const PMD0_DQ_TX_ENB: Field = Field::new(0x1, 0);
        pub const PMD0_EDC_RX_ENB: Field = Field::new(0x40, 6);
        pub const PMD0_EDC_TX_ENB: Field = Field::new(0x4, 2);
        pub const PMD0_WCLKX_RX_ENB: Field = Field::new(0x80, 7);
        pub const PMD0_WCLKX_TX_ENB: Field = Field::new(0x8, 3);
        pub const PMD1_DBI_RX_ENB: Field = Field::new(0x2000, 13);
        pub const PMD1_DBI_TX_ENB: Field = Field::new(0x200, 9);
        pub const PMD1_DQ_RX_ENB: Field = Field::new(0x1000, 12);
        pub const PMD1_DQ_TX_ENB: Field = Field::new(0x100, 8);
        pub const PMD1_EDC_RX_ENB: Field = Field::new(0x4000, 14);
        pub const PMD1_EDC_TX_ENB: Field = Field::new(0x400, 10);
        pub const PMD1_WCLKX_RX_ENB: Field = Field::new(0x8000, 15);
        pub const PMD1_WCLKX_TX_ENB: Field = Field::new(0x800, 11);
    }
    pub mod MC_SEQ_PMG_PG_SWCNTL_1 {
        use super::Field;
        pub const GMCON_SR_COMMIT: Field = Field::new(0x80000000, 31);
        pub const PMA1_AC_ENB: Field = Field::new(0x10000, 16);
        pub const PMD2_DBI_RX_ENB: Field = Field::new(0x20, 5);
        pub const PMD2_DBI_TX_ENB: Field = Field::new(0x2, 1);
        pub const PMD2_DQ_RX_ENB: Field = Field::new(0x10, 4);
        pub const PMD2_DQ_TX_ENB: Field = Field::new(0x1, 0);
        pub const PMD2_EDC_RX_ENB: Field = Field::new(0x40, 6);
        pub const PMD2_EDC_TX_ENB: Field = Field::new(0x4, 2);
        pub const PMD2_WCLKX_RX_ENB: Field = Field::new(0x80, 7);
        pub const PMD2_WCLKX_TX_ENB: Field = Field::new(0x8, 3);
        pub const PMD3_DBI_RX_ENB: Field = Field::new(0x2000, 13);
        pub const PMD3_DBI_TX_ENB: Field = Field::new(0x200, 9);
        pub const PMD3_DQ_RX_ENB: Field = Field::new(0x1000, 12);
        pub const PMD3_DQ_TX_ENB: Field = Field::new(0x100, 8);
        pub const PMD3_EDC_RX_ENB: Field = Field::new(0x4000, 14);
        pub const PMD3_EDC_TX_ENB: Field = Field::new(0x400, 10);
        pub const PMD3_WCLKX_RX_ENB: Field = Field::new(0x8000, 15);
        pub const PMD3_WCLKX_TX_ENB: Field = Field::new(0x800, 11);
    }
    pub mod MC_SEQ_PMG_TIMING {
        use super::Field;
        pub const SEQ_IDLE: Field = Field::new(0x1c0000, 18);
        pub const SEQ_IDLE_SS: Field = Field::new(0xff000000, 24);
        pub const TCKE: Field = Field::new(0x3f000, 12);
        pub const TCKE_PULSE: Field = Field::new(0xf00, 8);
        pub const TCKE_PULSE_MSB: Field = Field::new(0x800000, 23);
        pub const TCKSRE: Field = Field::new(0x7, 0);
        pub const TCKSRX: Field = Field::new(0x70, 4);
    }
    pub mod MC_SEQ_PMG_TIMING_LP {
        use super::Field;
        pub const SEQ_IDLE: Field = Field::new(0x1c0000, 18);
        pub const SEQ_IDLE_SS: Field = Field::new(0xff000000, 24);
        pub const TCKE: Field = Field::new(0x3f000, 12);
        pub const TCKE_PULSE: Field = Field::new(0xf00, 8);
        pub const TCKE_PULSE_MSB: Field = Field::new(0x800000, 23);
        pub const TCKSRE: Field = Field::new(0x7, 0);
        pub const TCKSRX: Field = Field::new(0x70, 4);
    }
    pub mod MC_SEQ_RAS_TIMING {
        use super::Field;
        pub const TRC: Field = Field::new(0x7f000000, 24);
        pub const TRCDR: Field = Field::new(0x7c00, 10);
        pub const TRCDRA: Field = Field::new(0xf8000, 15);
        pub const TRCDW: Field = Field::new(0x1f, 0);
        pub const TRCDWA: Field = Field::new(0x3e0, 5);
        pub const TRRD: Field = Field::new(0xf00000, 20);
    }
    pub mod MC_SEQ_RAS_TIMING_LP {
        use super::Field;
        pub const TRC: Field = Field::new(0x7f000000, 24);
        pub const TRCDR: Field = Field::new(0x7c00, 10);
        pub const TRCDRA: Field = Field::new(0xf8000, 15);
        pub const TRCDW: Field = Field::new(0x1f, 0);
        pub const TRCDWA: Field = Field::new(0x3e0, 5);
        pub const TRRD: Field = Field::new(0xf00000, 20);
    }
    pub mod MC_SEQ_RD_CTL_D0 {
        use super::Field;
        pub const RBS_DLY: Field = Field::new(0x1f00000, 20);
        pub const RBS_WEDC_DLY: Field = Field::new(0x3e000000, 25);
        pub const RCV_DLY: Field = Field::new(0x7, 0);
        pub const RCV_EXT: Field = Field::new(0xf8, 3);
        pub const RST_HLD: Field = Field::new(0xf000, 12);
        pub const RST_SEL: Field = Field::new(0x300, 8);
        pub const RXDPWRON_DLY: Field = Field::new(0xc00, 10);
        pub const STR_PRE: Field = Field::new(0x10000, 16);
        pub const STR_PST: Field = Field::new(0x20000, 17);
    }
    pub mod MC_SEQ_RD_CTL_D0_LP {
        use super::Field;
        pub const RBS_DLY: Field = Field::new(0x1f00000, 20);
        pub const RBS_WEDC_DLY: Field = Field::new(0x3e000000, 25);
        pub const RCV_DLY: Field = Field::new(0x7, 0);
        pub const RCV_EXT: Field = Field::new(0xf8, 3);
        pub const RST_HLD: Field = Field::new(0xf000, 12);
        pub const RST_SEL: Field = Field::new(0x300, 8);
        pub const RXDPWRON_DLY: Field = Field::new(0xc00, 10);
        pub const STR_PRE: Field = Field::new(0x10000, 16);
        pub const STR_PST: Field = Field::new(0x20000, 17);
    }
    pub mod MC_SEQ_RD_CTL_D1 {
        use super::Field;
        pub const RBS_DLY: Field = Field::new(0x1f00000, 20);
        pub const RBS_WEDC_DLY: Field = Field::new(0x3e000000, 25);
        pub const RCV_DLY: Field = Field::new(0x7, 0);
        pub const RCV_EXT: Field = Field::new(0xf8, 3);
        pub const RST_HLD: Field = Field::new(0xf000, 12);
        pub const RST_SEL: Field = Field::new(0x300, 8);
        pub const RXDPWRON_DLY: Field = Field::new(0xc00, 10);
        pub const STR_PRE: Field = Field::new(0x10000, 16);
        pub const STR_PST: Field = Field::new(0x20000, 17);
    }
    pub mod MC_SEQ_RD_CTL_D1_LP {
        use super::Field;
        pub const RBS_DLY: Field = Field::new(0x1f00000, 20);
        pub const RBS_WEDC_DLY: Field = Field::new(0x3e000000, 25);
        pub const RCV_DLY: Field = Field::new(0x7, 0);
        pub const RCV_EXT: Field = Field::new(0xf8, 3);
        pub const RST_HLD: Field = Field::new(0xf000, 12);
        pub const RST_SEL: Field = Field::new(0x300, 8);
        pub const RXDPWRON_DLY: Field = Field::new(0xc00, 10);
        pub const STR_PRE: Field = Field::new(0x10000, 16);
        pub const STR_PST: Field = Field::new(0x20000, 17);
    }
    pub mod MC_SEQ_RESERVE_0_S {
        use super::Field;
        pub const SCLK_FIELD: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_RESERVE_1_S {
        use super::Field;
        pub const SCLK_FIELD: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_RESERVE_M {
        use super::Field;
        pub const MCLK_FIELD: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_RXFRAMING_BYTE0_D0 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_RXFRAMING_BYTE0_D1 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_RXFRAMING_BYTE1_D0 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_RXFRAMING_BYTE1_D1 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_RXFRAMING_BYTE2_D0 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_RXFRAMING_BYTE2_D1 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_RXFRAMING_BYTE3_D0 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_RXFRAMING_BYTE3_D1 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_RXFRAMING_DBI_D0 {
        use super::Field;
        pub const DBI0: Field = Field::new(0xf, 0);
        pub const DBI1: Field = Field::new(0xf0, 4);
        pub const DBI2: Field = Field::new(0xf00, 8);
        pub const DBI3: Field = Field::new(0xf000, 12);
    }
    pub mod MC_SEQ_RXFRAMING_DBI_D1 {
        use super::Field;
        pub const DBI0: Field = Field::new(0xf, 0);
        pub const DBI1: Field = Field::new(0xf0, 4);
        pub const DBI2: Field = Field::new(0xf00, 8);
        pub const DBI3: Field = Field::new(0xf000, 12);
    }
    pub mod MC_SEQ_RXFRAMING_EDC_D0 {
        use super::Field;
        pub const EDC0: Field = Field::new(0xf, 0);
        pub const EDC1: Field = Field::new(0xf0, 4);
        pub const EDC2: Field = Field::new(0xf00, 8);
        pub const EDC3: Field = Field::new(0xf000, 12);
        pub const WCDR0: Field = Field::new(0xf0000, 16);
        pub const WCDR1: Field = Field::new(0xf00000, 20);
        pub const WCDR2: Field = Field::new(0xf000000, 24);
        pub const WCDR3: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_RXFRAMING_EDC_D1 {
        use super::Field;
        pub const EDC0: Field = Field::new(0xf, 0);
        pub const EDC1: Field = Field::new(0xf0, 4);
        pub const EDC2: Field = Field::new(0xf00, 8);
        pub const EDC3: Field = Field::new(0xf000, 12);
        pub const WCDR0: Field = Field::new(0xf0000, 16);
        pub const WCDR1: Field = Field::new(0xf00000, 20);
        pub const WCDR2: Field = Field::new(0xf000000, 24);
        pub const WCDR3: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_SREG_READ {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_SREG_STATUS {
        use super::Field;
        pub const AVAIL_RTN: Field = Field::new(0xf, 0);
        pub const PND_RD: Field = Field::new(0xf00, 8);
        pub const PND_WR: Field = Field::new(0xf000, 12);
    }
    pub mod MC_SEQ_STATUS_M {
        use super::Field;
        pub const CMD_RDY_D0: Field = Field::new(0x4, 2);
        pub const CMD_RDY_D1: Field = Field::new(0x8, 3);
        pub const PMG_FSMSTATE: Field = Field::new(0x1f00000, 20);
        pub const PMG_PWRSTATE: Field = Field::new(0x10000, 16);
        pub const PWRUP_COMPL_D0: Field = Field::new(0x1, 0);
        pub const PWRUP_COMPL_D1: Field = Field::new(0x2, 1);
        pub const SEQ0_ALLOWSTOP: Field = Field::new(0x8000000, 27);
        pub const SEQ0_ARB_CMD_FIFO_EMPTY: Field = Field::new(0x100, 8);
        pub const SEQ0_BUSY: Field = Field::new(0x4000, 14);
        pub const SEQ0_BUSY_HYS: Field = Field::new(0x2000000, 25);
        pub const SEQ0_RS_DATA_FIFO_FULL: Field = Field::new(0x1000, 12);
        pub const SEQ1_ALLOWSTOP: Field = Field::new(0x10000000, 28);
        pub const SEQ1_ARB_CMD_FIFO_EMPTY: Field = Field::new(0x200, 9);
        pub const SEQ1_BUSY: Field = Field::new(0x8000, 15);
        pub const SEQ1_BUSY_HYS: Field = Field::new(0x4000000, 26);
        pub const SEQ1_RS_DATA_FIFO_FULL: Field = Field::new(0x2000, 13);
        pub const SLF_D0: Field = Field::new(0x10, 4);
        pub const SLF_D1: Field = Field::new(0x20, 5);
        pub const SS_SLF_D0: Field = Field::new(0x40, 6);
        pub const SS_SLF_D1: Field = Field::new(0x80, 7);
    }
    pub mod MC_SEQ_STATUS_S {
        use super::Field;
        pub const SEQ0_ARB_CMD_FIFO_FULL: Field = Field::new(0x10, 4);
        pub const SEQ0_ARB_DATA_FIFO_FULL: Field = Field::new(0x1, 0);
        pub const SEQ0_RS_DATA_FIFO_EMPTY: Field = Field::new(0x100, 8);
        pub const SEQ1_ARB_CMD_FIFO_FULL: Field = Field::new(0x20, 5);
        pub const SEQ1_ARB_DATA_FIFO_FULL: Field = Field::new(0x2, 1);
        pub const SEQ1_RS_DATA_FIFO_EMPTY: Field = Field::new(0x200, 9);
    }
    pub mod MC_SEQ_SUP_CNTL {
        use super::Field;
        pub const BKPT_CLEAR: Field = Field::new(0x80, 7);
        pub const FAST_WRITE: Field = Field::new(0x40, 6);
        pub const PGM_CHKSUM: Field = Field::new(0xff800000, 23);
        pub const PGM_READ: Field = Field::new(0x20, 5);
        pub const PGM_WRITE: Field = Field::new(0x10, 4);
        pub const RESET_PC: Field = Field::new(0x8, 3);
        pub const RUN: Field = Field::new(0x1, 0);
        pub const SINGLE_STEP: Field = Field::new(0x2, 1);
        pub const SW_WAKE: Field = Field::new(0x4, 2);
    }
    pub mod MC_SEQ_SUP_DEC_STAT {
        use super::Field;
        pub const STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_SUP_GP0_STAT {
        use super::Field;
        pub const STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_SUP_GP1_STAT {
        use super::Field;
        pub const STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_SUP_GP2_STAT {
        use super::Field;
        pub const STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_SUP_GP3_STAT {
        use super::Field;
        pub const STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_SUP_IR_STAT {
        use super::Field;
        pub const STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_SUP_PGM {
        use super::Field;
        pub const CNTL: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_SUP_PGM_STAT {
        use super::Field;
        pub const STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_SUP_R_PGM {
        use super::Field;
        pub const PGM: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_TCG_CNTL {
        use super::Field;
        pub const AREF_BOTH: Field = Field::new(0x4000000, 26);
        pub const AREF_LAST: Field = Field::new(0x2000000, 25);
        pub const BURST_NUM: Field = Field::new(0x380000, 19);
        pub const DATA_CNT: Field = Field::new(0xf000, 12);
        pub const DONE: Field = Field::new(0x80000000, 31);
        pub const ENABLE_D0: Field = Field::new(0x2, 1);
        pub const ENABLE_D1: Field = Field::new(0x4, 2);
        pub const FRAME_TRAIN: Field = Field::new(0x40000, 18);
        pub const INFINITE_CMD: Field = Field::new(0x80, 7);
        pub const ISSUE_AREF: Field = Field::new(0x400000, 22);
        pub const LD_RTDATA_CH: Field = Field::new(0x20000000, 29);
        pub const LD_RTDATA_OVR: Field = Field::new(0x10000000, 28);
        pub const LOAD_FIFO: Field = Field::new(0x10000, 16);
        pub const MOP: Field = Field::new(0xf00, 8);
        pub const NFIFO: Field = Field::new(0x70, 4);
        pub const RESET: Field = Field::new(0x1, 0);
        pub const SHORT_LDFF: Field = Field::new(0x20000, 17);
        pub const START: Field = Field::new(0x8, 3);
        pub const TXDBI_CNTL: Field = Field::new(0x800000, 23);
        pub const VPTR_MASK: Field = Field::new(0x1000000, 24);
    }
    pub mod MC_SEQ_TIMER_RD {
        use super::Field;
        pub const COUNTER: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_TIMER_WR {
        use super::Field;
        pub const COUNTER: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_TRAIN_CAPTURE {
        use super::Field;
        pub const ALLOWSTOP0_WAKEUP: Field = Field::new(0x40000, 18);
        pub const ALLOWSTOP1_WAKEUP: Field = Field::new(0x80000, 19);
        pub const ALLOWSTOPB0_WAKEUP: Field = Field::new(0x200000, 21);
        pub const ALLOWSTOPB1_WAKEUP: Field = Field::new(0x400000, 22);
        pub const D0_ARF_WAKEUP: Field = Field::new(0x1, 0);
        pub const D0_CMD_FIFO_READY_WAKEUP: Field = Field::new(0x100, 8);
        pub const D0_DATA_FIFO_READY_WAKEUP: Field = Field::new(0x400, 10);
        pub const D0_IDLEH_WAKEUP: Field = Field::new(0x1000000, 24);
        pub const D0_REDC_WAKEUP: Field = Field::new(0x4, 2);
        pub const D0_WEDC_WAKEUP: Field = Field::new(0x10, 4);
        pub const D1_ARF_WAKEUP: Field = Field::new(0x2, 1);
        pub const D1_CMD_FIFO_READY_WAKEUP: Field = Field::new(0x200, 9);
        pub const D1_DATA_FIFO_READY_WAKEUP: Field = Field::new(0x800, 11);
        pub const D1_IDLEH_WAKEUP: Field = Field::new(0x2000000, 25);
        pub const D1_REDC_WAKEUP: Field = Field::new(0x8, 3);
        pub const D1_WEDC_WAKEUP: Field = Field::new(0x20, 5);
        pub const DPM_LPT_WAKEUP: Field = Field::new(0x800000, 23);
        pub const DPM_WAKEUP: Field = Field::new(0x100000, 20);
        pub const MCLK_FREQ_CHANGE_WAKEUP: Field = Field::new(0x40, 6);
        pub const PHY_PG_WAKEUP: Field = Field::new(0x4000000, 26);
        pub const RESERVE0_WAKEUP: Field = Field::new(0x2000, 13);
        pub const SCLK_SRBM_READY_WAKEUP: Field = Field::new(0x80, 7);
        pub const SOFTWARE_WAKEUP_WAKEUP: Field = Field::new(0x1000, 12);
        pub const SREG_WAKEUP: Field = Field::new(0x8000000, 27);
        pub const TCG_DONE_WAKEUP: Field = Field::new(0x20000, 17);
        pub const TIMER_DONE_WAKEUP: Field = Field::new(0x8000, 15);
        pub const TSM_DONE_WAKEUP: Field = Field::new(0x4000, 14);
    }
    pub mod MC_SEQ_TRAIN_EDC_THRESHOLD {
        use super::Field;
        pub const READ_EDC_THRESHOLD: Field = Field::new(0xffff0000, 16);
        pub const WRITE_EDC_THRESHOLD: Field = Field::new(0xffff, 0);
    }
    pub mod MC_SEQ_TRAIN_EDC_THRESHOLD2 {
        use super::Field;
        pub const THRESHOLD_PERIOD: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_TRAIN_EDC_THRESHOLD3 {
        use super::Field;
        pub const CH0_LINK_RETRAIN_IN_PROGRESS: Field = Field::new(0x100, 8);
        pub const CH0_LINK_RETRAIN_STATUS: Field = Field::new(0x1, 0);
        pub const CH1_LINK_RETRAIN_IN_PROGRESS: Field = Field::new(0x200, 9);
        pub const CH1_LINK_RETRAIN_STATUS: Field = Field::new(0x2, 1);
        pub const CLEAR_RETRAIN_STATUS: Field = Field::new(0x4, 2);
        pub const RETRAIN_MONITOR: Field = Field::new(0x30, 4);
        pub const RETRAIN_VBI: Field = Field::new(0x8, 3);
    }
    pub mod MC_SEQ_TRAIN_TIMING {
        use super::Field;
        pub const TARF2T: Field = Field::new(0x3e0, 5);
        pub const TLD2LD: Field = Field::new(0xf8000, 15);
        pub const TT2ROW: Field = Field::new(0x7c00, 10);
        pub const TWT2RT: Field = Field::new(0x1f, 0);
    }
    pub mod MC_SEQ_TRAIN_WAKEUP_CLEAR {
        use super::Field;
        pub const ALLOWSTOP0_WAKEUP: Field = Field::new(0x40000, 18);
        pub const ALLOWSTOP1_WAKEUP: Field = Field::new(0x80000, 19);
        pub const ALLOWSTOPB0_WAKEUP: Field = Field::new(0x200000, 21);
        pub const ALLOWSTOPB1_WAKEUP: Field = Field::new(0x400000, 22);
        pub const CLEARALL: Field = Field::new(0x10000, 16);
        pub const D0_ARF_WAKEUP: Field = Field::new(0x1, 0);
        pub const D0_CMD_FIFO_READY_WAKEUP: Field = Field::new(0x100, 8);
        pub const D0_DATA_FIFO_READY_WAKEUP: Field = Field::new(0x400, 10);
        pub const D0_IDLEH_WAKEUP: Field = Field::new(0x1000000, 24);
        pub const D0_REDC_WAKEUP: Field = Field::new(0x4, 2);
        pub const D0_WEDC_WAKEUP: Field = Field::new(0x10, 4);
        pub const D1_ARF_WAKEUP: Field = Field::new(0x2, 1);
        pub const D1_CMD_FIFO_READY_WAKEUP: Field = Field::new(0x200, 9);
        pub const D1_DATA_FIFO_READY_WAKEUP: Field = Field::new(0x800, 11);
        pub const D1_IDLEH_WAKEUP: Field = Field::new(0x2000000, 25);
        pub const D1_REDC_WAKEUP: Field = Field::new(0x8, 3);
        pub const D1_WEDC_WAKEUP: Field = Field::new(0x20, 5);
        pub const DPM_LPT_WAKEUP: Field = Field::new(0x800000, 23);
        pub const DPM_WAKEUP: Field = Field::new(0x100000, 20);
        pub const MCLK_FREQ_CHANGE_WAKEUP: Field = Field::new(0x40, 6);
        pub const PHY_PG_WAKEUP: Field = Field::new(0x4000000, 26);
        pub const RESERVE0_WAKEUP: Field = Field::new(0x2000, 13);
        pub const SCLK_SRBM_READY_WAKEUP: Field = Field::new(0x80, 7);
        pub const SOFTWARE_WAKEUP_WAKEUP: Field = Field::new(0x1000, 12);
        pub const SREG_WAKEUP: Field = Field::new(0x8000000, 27);
        pub const TCG_DONE_WAKEUP: Field = Field::new(0x20000, 17);
        pub const TIMER_DONE_WAKEUP: Field = Field::new(0x8000, 15);
        pub const TSM_DONE_WAKEUP: Field = Field::new(0x4000, 14);
    }
    pub mod MC_SEQ_TRAIN_WAKEUP_CNTL {
        use super::Field;
        pub const AUTO_REFRESH_ADDR_TRAIN: Field = Field::new(0x100, 8);
        pub const AUTO_REFRESH_READ_TRAIN: Field = Field::new(0x400, 10);
        pub const AUTO_REFRESH_WAKEUP_EARLY: Field = Field::new(0x100000, 20);
        pub const AUTO_REFRESH_WCK_TRAIN: Field = Field::new(0x200, 9);
        pub const AUTO_REFRESH_WRITE_TRAIN: Field = Field::new(0x800, 11);
        pub const BLOCK_ARB_RD_D0: Field = Field::new(0x1000000, 24);
        pub const BLOCK_ARB_RD_D1: Field = Field::new(0x4000000, 26);
        pub const BLOCK_ARB_WR_D0: Field = Field::new(0x2000000, 25);
        pub const BLOCK_ARB_WR_D1: Field = Field::new(0x8000000, 27);
        pub const BOOT_UP_ADDR_TRAIN: Field = Field::new(0x1, 0);
        pub const BOOT_UP_READ_TRAIN: Field = Field::new(0x4, 2);
        pub const BOOT_UP_WCK_TRAIN: Field = Field::new(0x2, 1);
        pub const BOOT_UP_WRITE_TRAIN: Field = Field::new(0x8, 3);
        pub const DISP_ASTOP_WAKEUP: Field = Field::new(0x20000000, 29);
        pub const READ_ECC_ADDR_TRAIN: Field = Field::new(0x10000, 16);
        pub const READ_ECC_READ_TRAIN: Field = Field::new(0x40000, 18);
        pub const READ_ECC_WCK_TRAIN: Field = Field::new(0x20000, 17);
        pub const READ_ECC_WRITE_TRAIN: Field = Field::new(0x80000, 19);
        pub const SELF_REFRESH_ADDR_TRAIN: Field = Field::new(0x10, 4);
        pub const SELF_REFRESH_READ_TRAIN: Field = Field::new(0x40, 6);
        pub const SELF_REFRESH_WCK_TRAIN: Field = Field::new(0x20, 5);
        pub const SELF_REFRESH_WRITE_TRAIN: Field = Field::new(0x80, 7);
        pub const STOP_WCK_D0: Field = Field::new(0x200000, 21);
        pub const STOP_WCK_D1: Field = Field::new(0x400000, 22);
        pub const SW_WAKEUP: Field = Field::new(0x10000000, 28);
        pub const TRAIN_DONE_D0: Field = Field::new(0x40000000, 30);
        pub const TRAIN_DONE_D1: Field = Field::new(0x80000000, 31);
        pub const WRITE_ECC_ADDR_TRAIN: Field = Field::new(0x1000, 12);
        pub const WRITE_ECC_READ_TRAIN: Field = Field::new(0x4000, 14);
        pub const WRITE_ECC_WCK_TRAIN: Field = Field::new(0x2000, 13);
        pub const WRITE_ECC_WRITE_TRAIN: Field = Field::new(0x8000, 15);
    }
    pub mod MC_SEQ_TRAIN_WAKEUP_EDGE {
        use super::Field;
        pub const ALLOWSTOP0_WAKEUP: Field = Field::new(0x40000, 18);
        pub const ALLOWSTOP1_WAKEUP: Field = Field::new(0x80000, 19);
        pub const ALLOWSTOPB0_WAKEUP: Field = Field::new(0x200000, 21);
        pub const ALLOWSTOPB1_WAKEUP: Field = Field::new(0x400000, 22);
        pub const D0_ARF_WAKEUP: Field = Field::new(0x1, 0);
        pub const D0_CMD_FIFO_READY_WAKEUP: Field = Field::new(0x100, 8);
        pub const D0_DATA_FIFO_READY_WAKEUP: Field = Field::new(0x400, 10);
        pub const D0_IDLEH_WAKEUP: Field = Field::new(0x1000000, 24);
        pub const D0_REDC_WAKEUP: Field = Field::new(0x4, 2);
        pub const D0_WEDC_WAKEUP: Field = Field::new(0x10, 4);
        pub const D1_ARF_WAKEUP: Field = Field::new(0x2, 1);
        pub const D1_CMD_FIFO_READY_WAKEUP: Field = Field::new(0x200, 9);
        pub const D1_DATA_FIFO_READY_WAKEUP: Field = Field::new(0x800, 11);
        pub const D1_IDLEH_WAKEUP: Field = Field::new(0x2000000, 25);
        pub const D1_REDC_WAKEUP: Field = Field::new(0x8, 3);
        pub const D1_WEDC_WAKEUP: Field = Field::new(0x20, 5);
        pub const DPM_LPT_WAKEUP: Field = Field::new(0x800000, 23);
        pub const DPM_WAKEUP: Field = Field::new(0x100000, 20);
        pub const MCLK_FREQ_CHANGE_WAKEUP: Field = Field::new(0x40, 6);
        pub const PHY_PG_WAKEUP: Field = Field::new(0x4000000, 26);
        pub const RESERVE0_WAKEUP: Field = Field::new(0x2000, 13);
        pub const SCLK_SRBM_READY_WAKEUP: Field = Field::new(0x80, 7);
        pub const SOFTWARE_WAKEUP_WAKEUP: Field = Field::new(0x1000, 12);
        pub const SREG_WAKEUP: Field = Field::new(0x8000000, 27);
        pub const TCG_DONE_WAKEUP: Field = Field::new(0x20000, 17);
        pub const TIMER_DONE_WAKEUP: Field = Field::new(0x8000, 15);
        pub const TSM_DONE_WAKEUP: Field = Field::new(0x4000, 14);
    }
    pub mod MC_SEQ_TRAIN_WAKEUP_MASK {
        use super::Field;
        pub const ALLOWSTOP0_WAKEUP: Field = Field::new(0x40000, 18);
        pub const ALLOWSTOP1_WAKEUP: Field = Field::new(0x80000, 19);
        pub const ALLOWSTOPB0_WAKEUP: Field = Field::new(0x200000, 21);
        pub const ALLOWSTOPB1_WAKEUP: Field = Field::new(0x400000, 22);
        pub const D0_ARF_WAKEUP: Field = Field::new(0x1, 0);
        pub const D0_CMD_FIFO_READY_WAKEUP: Field = Field::new(0x100, 8);
        pub const D0_DATA_FIFO_READY_WAKEUP: Field = Field::new(0x400, 10);
        pub const D0_IDLEH_WAKEUP: Field = Field::new(0x1000000, 24);
        pub const D0_REDC_WAKEUP: Field = Field::new(0x4, 2);
        pub const D0_WEDC_WAKEUP: Field = Field::new(0x10, 4);
        pub const D1_ARF_WAKEUP: Field = Field::new(0x2, 1);
        pub const D1_CMD_FIFO_READY_WAKEUP: Field = Field::new(0x200, 9);
        pub const D1_DATA_FIFO_READY_WAKEUP: Field = Field::new(0x800, 11);
        pub const D1_IDLEH_WAKEUP: Field = Field::new(0x2000000, 25);
        pub const D1_REDC_WAKEUP: Field = Field::new(0x8, 3);
        pub const D1_WEDC_WAKEUP: Field = Field::new(0x20, 5);
        pub const DPM_LPT_WAKEUP: Field = Field::new(0x800000, 23);
        pub const DPM_WAKEUP: Field = Field::new(0x100000, 20);
        pub const MCLK_FREQ_CHANGE_WAKEUP: Field = Field::new(0x40, 6);
        pub const PHY_PG_WAKEUP: Field = Field::new(0x4000000, 26);
        pub const RESERVE0_WAKEUP: Field = Field::new(0x2000, 13);
        pub const SCLK_SRBM_READY_WAKEUP: Field = Field::new(0x80, 7);
        pub const SOFTWARE_WAKEUP_WAKEUP: Field = Field::new(0x1000, 12);
        pub const SREG_WAKEUP: Field = Field::new(0x8000000, 27);
        pub const TCG_DONE_WAKEUP: Field = Field::new(0x20000, 17);
        pub const TIMER_DONE_WAKEUP: Field = Field::new(0x8000, 15);
        pub const TSM_DONE_WAKEUP: Field = Field::new(0x4000, 14);
    }
    pub mod MC_SEQ_TSM_BCNT {
        use super::Field;
        pub const BCNT_TESTS: Field = Field::new(0xff00, 8);
        pub const COMP_VALUE: Field = Field::new(0xff0000, 16);
        pub const DONE_TESTS: Field = Field::new(0xff000000, 24);
        pub const FALSE_ACT: Field = Field::new(0xf0, 4);
        pub const TRUE_ACT: Field = Field::new(0xf, 0);
    }
    pub mod MC_SEQ_TSM_CTRL {
        use super::Field;
        pub const CAPTURE_START: Field = Field::new(0x2, 1);
        pub const DIRECTION: Field = Field::new(0x20, 5);
        pub const DONE: Field = Field::new(0x4, 2);
        pub const DONE0: Field = Field::new(0x1000, 12);
        pub const DONE1: Field = Field::new(0x2000, 13);
        pub const DUAL_CH_EN: Field = Field::new(0x800, 11);
        pub const ERR: Field = Field::new(0x8, 3);
        pub const INVERT: Field = Field::new(0x40, 6);
        pub const MASK_BITS: Field = Field::new(0x80, 7);
        pub const POINTER: Field = Field::new(0xffff0000, 16);
        pub const ROT_INV: Field = Field::new(0x400, 10);
        pub const START: Field = Field::new(0x1, 0);
        pub const STEP: Field = Field::new(0x10, 4);
        pub const UPDATE_LOOP: Field = Field::new(0x300, 8);
    }
    pub mod MC_SEQ_TSM_DBI {
        use super::Field;
        pub const DBI: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_TSM_DEBUG_DATA {
        use super::Field;
        pub const TSM_DEBUG_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_TSM_DEBUG_INDEX {
        use super::Field;
        pub const TSM_DEBUG_INDEX: Field = Field::new(0x1f, 0);
    }
    pub mod MC_SEQ_TSM_EDC {
        use super::Field;
        pub const EDC: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_TSM_FLAG {
        use super::Field;
        pub const ERROR_TESTS: Field = Field::new(0xff000000, 24);
        pub const FALSE_ACT: Field = Field::new(0xf0, 4);
        pub const FLAG_TESTS: Field = Field::new(0xff00, 8);
        pub const NBBL_MASK: Field = Field::new(0xf0000, 16);
        pub const TRUE_ACT: Field = Field::new(0xf, 0);
    }
    pub mod MC_SEQ_TSM_GCNT {
        use super::Field;
        pub const COMP_VALUE: Field = Field::new(0xffff0000, 16);
        pub const FALSE_ACT: Field = Field::new(0xf0, 4);
        pub const TESTS: Field = Field::new(0xff00, 8);
        pub const TRUE_ACT: Field = Field::new(0xf, 0);
    }
    pub mod MC_SEQ_TSM_MISC {
        use super::Field;
        pub const CH1_OFFSET: Field = Field::new(0x3f00000, 20);
        pub const CH1_WCDR_OFFSET: Field = Field::new(0xfc000000, 26);
        pub const WCDR_MASK: Field = Field::new(0xf0000, 16);
        pub const WCDR_PTR: Field = Field::new(0xffff, 0);
    }
    pub mod MC_SEQ_TSM_NCNT {
        use super::Field;
        pub const FALSE_ACT: Field = Field::new(0xf0, 4);
        pub const NIBBLE_SKIP: Field = Field::new(0xf000000, 24);
        pub const RANGE_HIGH: Field = Field::new(0xf00000, 20);
        pub const RANGE_LOW: Field = Field::new(0xf0000, 16);
        pub const TESTS: Field = Field::new(0xff00, 8);
        pub const TRUE_ACT: Field = Field::new(0xf, 0);
    }
    pub mod MC_SEQ_TSM_OCNT {
        use super::Field;
        pub const CMP_VALUE: Field = Field::new(0xffff0000, 16);
        pub const FALSE_ACT: Field = Field::new(0xf0, 4);
        pub const TESTS: Field = Field::new(0xff00, 8);
        pub const TRUE_ACT: Field = Field::new(0xf, 0);
    }
    pub mod MC_SEQ_TSM_UPDATE {
        use super::Field;
        pub const AREF_COUNT: Field = Field::new(0xff0000, 16);
        pub const CAPTR_TESTS: Field = Field::new(0xff000000, 24);
        pub const FALSE_ACT: Field = Field::new(0xf0, 4);
        pub const TRUE_ACT: Field = Field::new(0xf, 0);
        pub const UPDT_TESTS: Field = Field::new(0xff00, 8);
    }
    pub mod MC_SEQ_TSM_WCDR {
        use super::Field;
        pub const WCDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_TXFRAMING_BYTE0_D0 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_TXFRAMING_BYTE0_D1 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_TXFRAMING_BYTE1_D0 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_TXFRAMING_BYTE1_D1 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_TXFRAMING_BYTE2_D0 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_TXFRAMING_BYTE2_D1 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_TXFRAMING_BYTE3_D0 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_TXFRAMING_BYTE3_D1 {
        use super::Field;
        pub const DQ0: Field = Field::new(0xf, 0);
        pub const DQ1: Field = Field::new(0xf0, 4);
        pub const DQ2: Field = Field::new(0xf00, 8);
        pub const DQ3: Field = Field::new(0xf000, 12);
        pub const DQ4: Field = Field::new(0xf0000, 16);
        pub const DQ5: Field = Field::new(0xf00000, 20);
        pub const DQ6: Field = Field::new(0xf000000, 24);
        pub const DQ7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_TXFRAMING_DBI_D0 {
        use super::Field;
        pub const DBI0: Field = Field::new(0xf, 0);
        pub const DBI1: Field = Field::new(0xf0, 4);
        pub const DBI2: Field = Field::new(0xf00, 8);
        pub const DBI3: Field = Field::new(0xf000, 12);
    }
    pub mod MC_SEQ_TXFRAMING_DBI_D1 {
        use super::Field;
        pub const DBI0: Field = Field::new(0xf, 0);
        pub const DBI1: Field = Field::new(0xf0, 4);
        pub const DBI2: Field = Field::new(0xf00, 8);
        pub const DBI3: Field = Field::new(0xf000, 12);
    }
    pub mod MC_SEQ_TXFRAMING_EDC_D0 {
        use super::Field;
        pub const EDC0: Field = Field::new(0xf, 0);
        pub const EDC1: Field = Field::new(0xf0, 4);
        pub const EDC2: Field = Field::new(0xf00, 8);
        pub const EDC3: Field = Field::new(0xf000, 12);
        pub const WCDR0: Field = Field::new(0xf0000, 16);
        pub const WCDR1: Field = Field::new(0xf00000, 20);
        pub const WCDR2: Field = Field::new(0xf000000, 24);
        pub const WCDR3: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_TXFRAMING_EDC_D1 {
        use super::Field;
        pub const EDC0: Field = Field::new(0xf, 0);
        pub const EDC1: Field = Field::new(0xf0, 4);
        pub const EDC2: Field = Field::new(0xf00, 8);
        pub const EDC3: Field = Field::new(0xf000, 12);
        pub const WCDR0: Field = Field::new(0xf0000, 16);
        pub const WCDR1: Field = Field::new(0xf00000, 20);
        pub const WCDR2: Field = Field::new(0xf000000, 24);
        pub const WCDR3: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SEQ_TXFRAMING_FCK_D0 {
        use super::Field;
        pub const FCK0: Field = Field::new(0xf, 0);
        pub const FCK1: Field = Field::new(0xf0, 4);
        pub const FCK2: Field = Field::new(0xf00, 8);
        pub const FCK3: Field = Field::new(0xf000, 12);
    }
    pub mod MC_SEQ_TXFRAMING_FCK_D1 {
        use super::Field;
        pub const FCK0: Field = Field::new(0xf, 0);
        pub const FCK1: Field = Field::new(0xf0, 4);
        pub const FCK2: Field = Field::new(0xf00, 8);
        pub const FCK3: Field = Field::new(0xf000, 12);
    }
    pub mod MC_SEQ_VENDOR_ID_I0 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_VENDOR_ID_I1 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_SEQ_WCDR_CTRL {
        use super::Field;
        pub const AREF_EN: Field = Field::new(0x4000, 14);
        pub const PRBS_EN: Field = Field::new(0x100000, 20);
        pub const PRBS_RST: Field = Field::new(0x200000, 21);
        pub const PREAMBLE: Field = Field::new(0xf000000, 24);
        pub const PRE_MASK: Field = Field::new(0xf0000000, 28);
        pub const RD_EN: Field = Field::new(0x2000, 13);
        pub const TRAIN_EN: Field = Field::new(0x8000, 15);
        pub const TWCDRL: Field = Field::new(0xf0000, 16);
        pub const WCDR_PRE: Field = Field::new(0xff, 0);
        pub const WCDR_TIM: Field = Field::new(0xf00, 8);
        pub const WR_EN: Field = Field::new(0x1000, 12);
    }
    pub mod MC_SEQ_WR_CTL_2 {
        use super::Field;
        pub const DAT_DLY_H_D0: Field = Field::new(0x1, 0);
        pub const DAT_DLY_H_D1: Field = Field::new(0x8, 3);
        pub const DQS_DLY_H_D0: Field = Field::new(0x2, 1);
        pub const DQS_DLY_H_D1: Field = Field::new(0x10, 4);
        pub const OEN_DLY_H_D0: Field = Field::new(0x4, 2);
        pub const OEN_DLY_H_D1: Field = Field::new(0x20, 5);
        pub const WCDR_EN: Field = Field::new(0x40, 6);
    }
    pub mod MC_SEQ_WR_CTL_2_LP {
        use super::Field;
        pub const DAT_DLY_H_D0: Field = Field::new(0x1, 0);
        pub const DAT_DLY_H_D1: Field = Field::new(0x8, 3);
        pub const DQS_DLY_H_D0: Field = Field::new(0x2, 1);
        pub const DQS_DLY_H_D1: Field = Field::new(0x10, 4);
        pub const OEN_DLY_H_D0: Field = Field::new(0x4, 2);
        pub const OEN_DLY_H_D1: Field = Field::new(0x20, 5);
        pub const WCDR_EN: Field = Field::new(0x40, 6);
    }
    pub mod MC_SEQ_WR_CTL_D0 {
        use super::Field;
        pub const ADR_2Y_DLY: Field = Field::new(0x400, 10);
        pub const ADR_DLY: Field = Field::new(0x20000000, 29);
        pub const CMD_2Y_DLY: Field = Field::new(0x800, 11);
        pub const CMD_DLY: Field = Field::new(0x40000000, 30);
        pub const DAT_2Y_DLY: Field = Field::new(0x200, 9);
        pub const DAT_DLY: Field = Field::new(0xf, 0);
        pub const DQS_DLY: Field = Field::new(0xf0, 4);
        pub const DQS_XTR: Field = Field::new(0x100, 8);
        pub const ODT_DLY: Field = Field::new(0xf000000, 24);
        pub const ODT_EXT: Field = Field::new(0x10000000, 28);
        pub const OEN_DLY: Field = Field::new(0xf000, 12);
        pub const OEN_EXT: Field = Field::new(0xf0000, 16);
        pub const OEN_SEL: Field = Field::new(0x300000, 20);
    }
    pub mod MC_SEQ_WR_CTL_D0_LP {
        use super::Field;
        pub const ADR_2Y_DLY: Field = Field::new(0x400, 10);
        pub const ADR_DLY: Field = Field::new(0x20000000, 29);
        pub const CMD_2Y_DLY: Field = Field::new(0x800, 11);
        pub const CMD_DLY: Field = Field::new(0x40000000, 30);
        pub const DAT_2Y_DLY: Field = Field::new(0x200, 9);
        pub const DAT_DLY: Field = Field::new(0xf, 0);
        pub const DQS_DLY: Field = Field::new(0xf0, 4);
        pub const DQS_XTR: Field = Field::new(0x100, 8);
        pub const ODT_DLY: Field = Field::new(0xf000000, 24);
        pub const ODT_EXT: Field = Field::new(0x10000000, 28);
        pub const OEN_DLY: Field = Field::new(0xf000, 12);
        pub const OEN_EXT: Field = Field::new(0xf0000, 16);
        pub const OEN_SEL: Field = Field::new(0x300000, 20);
    }
    pub mod MC_SEQ_WR_CTL_D1 {
        use super::Field;
        pub const ADR_2Y_DLY: Field = Field::new(0x400, 10);
        pub const ADR_DLY: Field = Field::new(0x20000000, 29);
        pub const CMD_2Y_DLY: Field = Field::new(0x800, 11);
        pub const CMD_DLY: Field = Field::new(0x40000000, 30);
        pub const DAT_2Y_DLY: Field = Field::new(0x200, 9);
        pub const DAT_DLY: Field = Field::new(0xf, 0);
        pub const DQS_DLY: Field = Field::new(0xf0, 4);
        pub const DQS_XTR: Field = Field::new(0x100, 8);
        pub const ODT_DLY: Field = Field::new(0xf000000, 24);
        pub const ODT_EXT: Field = Field::new(0x10000000, 28);
        pub const OEN_DLY: Field = Field::new(0xf000, 12);
        pub const OEN_EXT: Field = Field::new(0xf0000, 16);
        pub const OEN_SEL: Field = Field::new(0x300000, 20);
    }
    pub mod MC_SEQ_WR_CTL_D1_LP {
        use super::Field;
        pub const ADR_2Y_DLY: Field = Field::new(0x400, 10);
        pub const ADR_DLY: Field = Field::new(0x20000000, 29);
        pub const CMD_2Y_DLY: Field = Field::new(0x800, 11);
        pub const CMD_DLY: Field = Field::new(0x40000000, 30);
        pub const DAT_2Y_DLY: Field = Field::new(0x200, 9);
        pub const DAT_DLY: Field = Field::new(0xf, 0);
        pub const DQS_DLY: Field = Field::new(0xf0, 4);
        pub const DQS_XTR: Field = Field::new(0x100, 8);
        pub const ODT_DLY: Field = Field::new(0xf000000, 24);
        pub const ODT_EXT: Field = Field::new(0x10000000, 28);
        pub const OEN_DLY: Field = Field::new(0xf000, 12);
        pub const OEN_EXT: Field = Field::new(0xf0000, 16);
        pub const OEN_SEL: Field = Field::new(0x300000, 20);
    }
    pub mod MC_SHARED_ACTIVE_FCN_ID {
        use super::Field;
        pub const VF: Field = Field::new(0x80000000, 31);
        pub const VFID: Field = Field::new(0xf, 0);
    }
    pub mod MC_SHARED_BLACKOUT_CNTL {
        use super::Field;
        pub const BLACKOUT_MCD_NUM: Field = Field::new(0xff0, 4);
        pub const BLACKOUT_MODE: Field = Field::new(0x7, 0);
        pub const BLACKOUT_SEQ_FREE: Field = Field::new(0x8, 3);
        pub const FREE_TIE_HIGH: Field = Field::new(0x1000, 12);
        pub const SRBM_DUMMY_READ_RETURN: Field = Field::new(0x2000, 13);
    }
    pub mod MC_SHARED_CHMAP {
        use super::Field;
        pub const CHAN0: Field = Field::new(0xf, 0);
        pub const CHAN1: Field = Field::new(0xf0, 4);
        pub const CHAN2: Field = Field::new(0xf00, 8);
        pub const CHAN3: Field = Field::new(0xf0000, 16);
        pub const CHAN4: Field = Field::new(0xf00000, 20);
        pub const NOOFCHAN: Field = Field::new(0xf000, 12);
    }
    pub mod MC_SHARED_CHREMAP {
        use super::Field;
        pub const CHAN0: Field = Field::new(0xf, 0);
        pub const CHAN1: Field = Field::new(0xf0, 4);
        pub const CHAN2: Field = Field::new(0xf00, 8);
        pub const CHAN3: Field = Field::new(0xf000, 12);
        pub const CHAN4: Field = Field::new(0xf0000, 16);
        pub const CHAN5: Field = Field::new(0xf00000, 20);
        pub const CHAN6: Field = Field::new(0xf000000, 24);
        pub const CHAN7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_SHARED_CHREMAP2 {
        use super::Field;
        pub const CHAN10: Field = Field::new(0xf00, 8);
        pub const CHAN11: Field = Field::new(0xf000, 12);
        pub const CHAN12: Field = Field::new(0xf0000, 16);
        pub const CHAN13: Field = Field::new(0xf00000, 20);
        pub const CHAN14: Field = Field::new(0xf000000, 24);
        pub const CHAN15: Field = Field::new(0xf0000000, 28);
        pub const CHAN8: Field = Field::new(0xf, 0);
        pub const CHAN9: Field = Field::new(0xf0, 4);
    }
    pub mod MC_SHARED_VF_ENABLE {
        use super::Field;
        pub const VF_ENABLE: Field = Field::new(0x1, 0);
    }
    pub mod MC_SHARED_VIRT_RESET_REQ {
        use super::Field;
        pub const PF: Field = Field::new(0x80000000, 31);
        pub const VF: Field = Field::new(0xffff, 0);
    }
    pub mod MC_TRAIN_EDCCDR_R_D0 {
        use super::Field;
        pub const EDC0: Field = Field::new(0xff, 0);
        pub const EDC1: Field = Field::new(0xff00, 8);
        pub const EDC2: Field = Field::new(0xff0000, 16);
        pub const EDC3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TRAIN_EDCCDR_R_D1 {
        use super::Field;
        pub const EDC0: Field = Field::new(0xff, 0);
        pub const EDC1: Field = Field::new(0xff00, 8);
        pub const EDC2: Field = Field::new(0xff0000, 16);
        pub const EDC3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TRAIN_EDC_STATUS_D0 {
        use super::Field;
        pub const REDC_CNT: Field = Field::new(0xffff0000, 16);
        pub const WEDC_CNT: Field = Field::new(0xffff, 0);
    }
    pub mod MC_TRAIN_EDC_STATUS_D1 {
        use super::Field;
        pub const REDC_CNT: Field = Field::new(0xffff0000, 16);
        pub const WEDC_CNT: Field = Field::new(0xffff, 0);
    }
    pub mod MC_TRAIN_PRBSERR_0_D0 {
        use super::Field;
        pub const DQ_STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_TRAIN_PRBSERR_0_D1 {
        use super::Field;
        pub const DQ_STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_TRAIN_PRBSERR_1_D0 {
        use super::Field;
        pub const DBI_STATUS: Field = Field::new(0xf, 0);
        pub const EDC_STATUS: Field = Field::new(0xf0, 4);
        pub const PMA_PRBSCLR: Field = Field::new(0x10000000, 28);
        pub const PMD0_PRBSCLR: Field = Field::new(0x20000000, 29);
        pub const PMD1_PRBSCLR: Field = Field::new(0x40000000, 30);
        pub const WCDR_STATUS: Field = Field::new(0xf000, 12);
        pub const WCK_STATUS: Field = Field::new(0xf00, 8);
    }
    pub mod MC_TRAIN_PRBSERR_1_D1 {
        use super::Field;
        pub const DBI_STATUS: Field = Field::new(0xf, 0);
        pub const EDC_STATUS: Field = Field::new(0xf0, 4);
        pub const PMA_PRBSCLR: Field = Field::new(0x10000000, 28);
        pub const PMD0_PRBSCLR: Field = Field::new(0x20000000, 29);
        pub const PMD1_PRBSCLR: Field = Field::new(0x40000000, 30);
        pub const WCDR_STATUS: Field = Field::new(0xf000, 12);
        pub const WCK_STATUS: Field = Field::new(0xf00, 8);
    }
    pub mod MC_TRAIN_PRBSERR_2_D0 {
        use super::Field;
        pub const ABI_STATUS: Field = Field::new(0x10000000, 28);
        pub const ADDR_STATUS: Field = Field::new(0x3ff0000, 16);
        pub const CAS_STATUS: Field = Field::new(0x400, 10);
        pub const CKB_STATUS: Field = Field::new(0x2, 1);
        pub const CKE_STATUS: Field = Field::new(0x100, 8);
        pub const CK_STATUS: Field = Field::new(0x1, 0);
        pub const CS_STATUS: Field = Field::new(0x30, 4);
        pub const RAS_STATUS: Field = Field::new(0x200, 9);
        pub const WE_STATUS: Field = Field::new(0x800, 11);
    }
    pub mod MC_TRAIN_PRBSERR_2_D1 {
        use super::Field;
        pub const ABI_STATUS: Field = Field::new(0x10000000, 28);
        pub const ADDR_STATUS: Field = Field::new(0x3ff0000, 16);
        pub const CAS_STATUS: Field = Field::new(0x400, 10);
        pub const CKB_STATUS: Field = Field::new(0x2, 1);
        pub const CKE_STATUS: Field = Field::new(0x100, 8);
        pub const CK_STATUS: Field = Field::new(0x1, 0);
        pub const CS_STATUS: Field = Field::new(0x30, 4);
        pub const RAS_STATUS: Field = Field::new(0x200, 9);
        pub const WE_STATUS: Field = Field::new(0x800, 11);
    }
    pub mod MC_TSM_DEBUG_BCNT0 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0xff, 0);
        pub const BYTE1: Field = Field::new(0xff00, 8);
        pub const BYTE2: Field = Field::new(0xff0000, 16);
        pub const BYTE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TSM_DEBUG_BCNT1 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0xff, 0);
        pub const BYTE1: Field = Field::new(0xff00, 8);
        pub const BYTE2: Field = Field::new(0xff0000, 16);
        pub const BYTE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TSM_DEBUG_BCNT10 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0xff, 0);
        pub const BYTE1: Field = Field::new(0xff00, 8);
        pub const BYTE2: Field = Field::new(0xff0000, 16);
        pub const BYTE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TSM_DEBUG_BCNT2 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0xff, 0);
        pub const BYTE1: Field = Field::new(0xff00, 8);
        pub const BYTE2: Field = Field::new(0xff0000, 16);
        pub const BYTE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TSM_DEBUG_BCNT3 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0xff, 0);
        pub const BYTE1: Field = Field::new(0xff00, 8);
        pub const BYTE2: Field = Field::new(0xff0000, 16);
        pub const BYTE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TSM_DEBUG_BCNT4 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0xff, 0);
        pub const BYTE1: Field = Field::new(0xff00, 8);
        pub const BYTE2: Field = Field::new(0xff0000, 16);
        pub const BYTE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TSM_DEBUG_BCNT5 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0xff, 0);
        pub const BYTE1: Field = Field::new(0xff00, 8);
        pub const BYTE2: Field = Field::new(0xff0000, 16);
        pub const BYTE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TSM_DEBUG_BCNT6 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0xff, 0);
        pub const BYTE1: Field = Field::new(0xff00, 8);
        pub const BYTE2: Field = Field::new(0xff0000, 16);
        pub const BYTE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TSM_DEBUG_BCNT7 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0xff, 0);
        pub const BYTE1: Field = Field::new(0xff00, 8);
        pub const BYTE2: Field = Field::new(0xff0000, 16);
        pub const BYTE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TSM_DEBUG_BCNT8 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0xff, 0);
        pub const BYTE1: Field = Field::new(0xff00, 8);
        pub const BYTE2: Field = Field::new(0xff0000, 16);
        pub const BYTE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TSM_DEBUG_BCNT9 {
        use super::Field;
        pub const BYTE0: Field = Field::new(0xff, 0);
        pub const BYTE1: Field = Field::new(0xff00, 8);
        pub const BYTE2: Field = Field::new(0xff0000, 16);
        pub const BYTE3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_TSM_DEBUG_BKPT {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_TSM_DEBUG_FLAG {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_TSM_DEBUG_GCNT {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_TSM_DEBUG_MISC {
        use super::Field;
        pub const FLAG: Field = Field::new(0xff, 0);
        pub const NCNT_RD: Field = Field::new(0xf00, 8);
        pub const NCNT_WR: Field = Field::new(0xf000, 12);
    }
    pub mod MC_TSM_DEBUG_ST01 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_TSM_DEBUG_ST23 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_TSM_DEBUG_ST45 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_VM_AGP_BASE {
        use super::Field;
        pub const AGP_BASE: Field = Field::new(0x3ffff, 0);
    }
    pub mod MC_VM_AGP_BOT {
        use super::Field;
        pub const AGP_BOT: Field = Field::new(0x3ffff, 0);
    }
    pub mod MC_VM_AGP_TOP {
        use super::Field;
        pub const AGP_TOP: Field = Field::new(0x3ffff, 0);
    }
    pub mod MC_VM_DC_WRITE_CNTL {
        use super::Field;
        pub const DC_MEMORY_WRITE_LOCAL: Field = Field::new(0x100, 8);
        pub const DC_MEMORY_WRITE_SYSTEM: Field = Field::new(0x200, 9);
        pub const DC_WRITE_HIT_REGION_0_MODE: Field = Field::new(0x3, 0);
        pub const DC_WRITE_HIT_REGION_1_MODE: Field = Field::new(0xc, 2);
        pub const DC_WRITE_HIT_REGION_2_MODE: Field = Field::new(0x30, 4);
        pub const DC_WRITE_HIT_REGION_3_MODE: Field = Field::new(0xc0, 6);
    }
    pub mod MC_VM_DC_WRITE_HIT_REGION_0_HIGH_ADDR {
        use super::Field;
        pub const PHYSICAL_ADDRESS: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_DC_WRITE_HIT_REGION_0_LOW_ADDR {
        use super::Field;
        pub const PHYSICAL_ADDRESS: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_DC_WRITE_HIT_REGION_1_HIGH_ADDR {
        use super::Field;
        pub const PHYSICAL_ADDRESS: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_DC_WRITE_HIT_REGION_1_LOW_ADDR {
        use super::Field;
        pub const PHYSICAL_ADDRESS: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_DC_WRITE_HIT_REGION_2_HIGH_ADDR {
        use super::Field;
        pub const PHYSICAL_ADDRESS: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_DC_WRITE_HIT_REGION_2_LOW_ADDR {
        use super::Field;
        pub const PHYSICAL_ADDRESS: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_DC_WRITE_HIT_REGION_3_HIGH_ADDR {
        use super::Field;
        pub const PHYSICAL_ADDRESS: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_DC_WRITE_HIT_REGION_3_LOW_ADDR {
        use super::Field;
        pub const PHYSICAL_ADDRESS: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_FB_LOCATION {
        use super::Field;
        pub const FB_BASE: Field = Field::new(0xffff, 0);
        pub const FB_TOP: Field = Field::new(0xffff0000, 16);
    }
    pub mod MC_VM_FB_OFFSET {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0x3ffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF0 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF1 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF10 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF11 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF12 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF13 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF14 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF15 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF2 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF3 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF4 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF5 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF6 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF7 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF8 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_FB_SIZE_OFFSET_VF9 {
        use super::Field;
        pub const VF_FB_OFFSET: Field = Field::new(0xffff0000, 16);
        pub const VF_FB_SIZE: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_L2_PERFCOUNTER0_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_VM_L2_PERFCOUNTER1_CFG {
        use super::Field;
        pub const CLEAR: Field = Field::new(0x20000000, 29);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const PERF_MODE: Field = Field::new(0xf000000, 24);
        pub const PERF_SEL: Field = Field::new(0xff, 0);
        pub const PERF_SEL_END: Field = Field::new(0xff00, 8);
    }
    pub mod MC_VM_L2_PERFCOUNTER_HI {
        use super::Field;
        pub const COMPARE_VALUE: Field = Field::new(0xffff0000, 16);
        pub const COUNTER_HI: Field = Field::new(0xffff, 0);
    }
    pub mod MC_VM_L2_PERFCOUNTER_LO {
        use super::Field;
        pub const COUNTER_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_VM_L2_PERFCOUNTER_RSLT_CNTL {
        use super::Field;
        pub const CLEAR_ALL: Field = Field::new(0x2000000, 25);
        pub const ENABLE_ANY: Field = Field::new(0x1000000, 24);
        pub const PERF_COUNTER_SELECT: Field = Field::new(0xf, 0);
        pub const START_TRIGGER: Field = Field::new(0xff00, 8);
        pub const STOP_ALL_ON_SATURATE: Field = Field::new(0x4000000, 26);
        pub const STOP_TRIGGER: Field = Field::new(0xff0000, 16);
    }
    pub mod MC_VM_MARC_BASE_HI_0 {
        use super::Field;
        pub const MARC_BASE_HI_0: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_BASE_HI_1 {
        use super::Field;
        pub const MARC_BASE_HI_1: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_BASE_HI_2 {
        use super::Field;
        pub const MARC_BASE_HI_2: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_BASE_HI_3 {
        use super::Field;
        pub const MARC_BASE_HI_3: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_BASE_LO_0 {
        use super::Field;
        pub const MARC_BASE_LO_0: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MARC_BASE_LO_1 {
        use super::Field;
        pub const MARC_BASE_LO_1: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MARC_BASE_LO_2 {
        use super::Field;
        pub const MARC_BASE_LO_2: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MARC_BASE_LO_3 {
        use super::Field;
        pub const MARC_BASE_LO_3: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MARC_CNTL {
        use super::Field;
        pub const ENABLE_ALL_CLIENTS: Field = Field::new(0x1, 0);
    }
    pub mod MC_VM_MARC_LEN_HI_0 {
        use super::Field;
        pub const MARC_LEN_HI_0: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_LEN_HI_1 {
        use super::Field;
        pub const MARC_LEN_HI_1: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_LEN_HI_2 {
        use super::Field;
        pub const MARC_LEN_HI_2: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_LEN_HI_3 {
        use super::Field;
        pub const MARC_LEN_HI_3: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_LEN_LO_0 {
        use super::Field;
        pub const MARC_LEN_LO_0: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MARC_LEN_LO_1 {
        use super::Field;
        pub const MARC_LEN_LO_1: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MARC_LEN_LO_2 {
        use super::Field;
        pub const MARC_LEN_LO_2: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MARC_LEN_LO_3 {
        use super::Field;
        pub const MARC_LEN_LO_3: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MARC_RELOC_HI_0 {
        use super::Field;
        pub const MARC_RELOC_HI_0: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_RELOC_HI_1 {
        use super::Field;
        pub const MARC_RELOC_HI_1: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_RELOC_HI_2 {
        use super::Field;
        pub const MARC_RELOC_HI_2: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_RELOC_HI_3 {
        use super::Field;
        pub const MARC_RELOC_HI_3: Field = Field::new(0xfffff, 0);
    }
    pub mod MC_VM_MARC_RELOC_LO_0 {
        use super::Field;
        pub const MARC_ENABLE_0: Field = Field::new(0x1, 0);
        pub const MARC_READONLY_0: Field = Field::new(0x2, 1);
        pub const MARC_RELOC_LO_0: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MARC_RELOC_LO_1 {
        use super::Field;
        pub const MARC_ENABLE_1: Field = Field::new(0x1, 0);
        pub const MARC_READONLY_1: Field = Field::new(0x2, 1);
        pub const MARC_RELOC_LO_1: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MARC_RELOC_LO_2 {
        use super::Field;
        pub const MARC_ENABLE_2: Field = Field::new(0x1, 0);
        pub const MARC_READONLY_2: Field = Field::new(0x2, 1);
        pub const MARC_RELOC_LO_2: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MARC_RELOC_LO_3 {
        use super::Field;
        pub const MARC_ENABLE_3: Field = Field::new(0x1, 0);
        pub const MARC_READONLY_3: Field = Field::new(0x2, 1);
        pub const MARC_RELOC_LO_3: Field = Field::new(0xfffff000, 12);
    }
    pub mod MC_VM_MB_L1_TLB0_DEBUG {
        use super::Field;
        pub const EFFECTIVE_L1_QUEUE_SIZE: Field = Field::new(0x7000, 12);
        pub const EFFECTIVE_L1_TLB_SIZE: Field = Field::new(0xe00, 9);
        pub const INVALIDATE_L1_TLB: Field = Field::new(0x1, 0);
        pub const L1_TLB_DEBUG: Field = Field::new(0x78000, 15);
        pub const L1_TLB_FORCE_MISS: Field = Field::new(0x80000, 19);
        pub const SEND_FREE_AT_RTN: Field = Field::new(0x100, 8);
    }
    pub mod MC_VM_MB_L1_TLB0_STATUS {
        use super::Field;
        pub const BUSY: Field = Field::new(0x1, 0);
    }
    pub mod MC_VM_MB_L1_TLB1_DEBUG {
        use super::Field;
        pub const EFFECTIVE_L1_QUEUE_SIZE: Field = Field::new(0x7000, 12);
        pub const EFFECTIVE_L1_TLB_SIZE: Field = Field::new(0xe00, 9);
        pub const INVALIDATE_L1_TLB: Field = Field::new(0x1, 0);
        pub const L1_TLB_DEBUG: Field = Field::new(0x78000, 15);
        pub const L1_TLB_FORCE_MISS: Field = Field::new(0x80000, 19);
        pub const SEND_FREE_AT_RTN: Field = Field::new(0x100, 8);
    }
    pub mod MC_VM_MB_L1_TLB1_STATUS {
        use super::Field;
        pub const BUSY: Field = Field::new(0x1, 0);
    }
    pub mod MC_VM_MB_L1_TLB2_DEBUG {
        use super::Field;
        pub const EFFECTIVE_L1_QUEUE_SIZE: Field = Field::new(0x7000, 12);
        pub const EFFECTIVE_L1_TLB_SIZE: Field = Field::new(0xe00, 9);
        pub const INVALIDATE_L1_TLB: Field = Field::new(0x1, 0);
        pub const L1_TLB_DEBUG: Field = Field::new(0x78000, 15);
        pub const L1_TLB_FORCE_MISS: Field = Field::new(0x80000, 19);
        pub const SEND_FREE_AT_RTN: Field = Field::new(0x100, 8);
    }
    pub mod MC_VM_MB_L1_TLB2_STATUS {
        use super::Field;
        pub const BUSY: Field = Field::new(0x1, 0);
    }
    pub mod MC_VM_MB_L1_TLB3_DEBUG {
        use super::Field;
        pub const EFFECTIVE_L1_QUEUE_SIZE: Field = Field::new(0x7000, 12);
        pub const EFFECTIVE_L1_TLB_SIZE: Field = Field::new(0xe00, 9);
        pub const INVALIDATE_L1_TLB: Field = Field::new(0x1, 0);
        pub const L1_TLB_DEBUG: Field = Field::new(0x78000, 15);
        pub const L1_TLB_FORCE_MISS: Field = Field::new(0x80000, 19);
        pub const SEND_FREE_AT_RTN: Field = Field::new(0x100, 8);
    }
    pub mod MC_VM_MB_L1_TLB3_STATUS {
        use super::Field;
        pub const BUSY: Field = Field::new(0x1, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_CNTL0 {
        use super::Field;
        pub const EN: Field = Field::new(0x1000, 12);
        pub const PREFETCH_DONE: Field = Field::new(0x2000, 13);
        pub const REQ_STREAM_ID: Field = Field::new(0x1ff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_CNTL1 {
        use super::Field;
        pub const EN: Field = Field::new(0x1000, 12);
        pub const PREFETCH_DONE: Field = Field::new(0x2000, 13);
        pub const REQ_STREAM_ID: Field = Field::new(0x1ff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_CNTL2 {
        use super::Field;
        pub const EN: Field = Field::new(0x1000, 12);
        pub const PREFETCH_DONE: Field = Field::new(0x2000, 13);
        pub const REQ_STREAM_ID: Field = Field::new(0x1ff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_CNTL3 {
        use super::Field;
        pub const EN: Field = Field::new(0x1000, 12);
        pub const PREFETCH_DONE: Field = Field::new(0x2000, 13);
        pub const REQ_STREAM_ID: Field = Field::new(0x1ff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_CNTL4 {
        use super::Field;
        pub const EN: Field = Field::new(0x1000, 12);
        pub const PREFETCH_DONE: Field = Field::new(0x2000, 13);
        pub const REQ_STREAM_ID: Field = Field::new(0x1ff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_CNTL5 {
        use super::Field;
        pub const EN: Field = Field::new(0x1000, 12);
        pub const PREFETCH_DONE: Field = Field::new(0x2000, 13);
        pub const REQ_STREAM_ID: Field = Field::new(0x1ff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_CNTL6 {
        use super::Field;
        pub const EN: Field = Field::new(0x1000, 12);
        pub const PREFETCH_DONE: Field = Field::new(0x2000, 13);
        pub const REQ_STREAM_ID: Field = Field::new(0x1ff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_CNTL7 {
        use super::Field;
        pub const EN: Field = Field::new(0x1000, 12);
        pub const PREFETCH_DONE: Field = Field::new(0x2000, 13);
        pub const REQ_STREAM_ID: Field = Field::new(0x1ff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_CNTL8 {
        use super::Field;
        pub const EN: Field = Field::new(0x1000, 12);
        pub const PREFETCH_DONE: Field = Field::new(0x2000, 13);
        pub const REQ_STREAM_ID: Field = Field::new(0x1ff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_END_ADDR0 {
        use super::Field;
        pub const END_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_END_ADDR1 {
        use super::Field;
        pub const END_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_END_ADDR2 {
        use super::Field;
        pub const END_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_END_ADDR3 {
        use super::Field;
        pub const END_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_END_ADDR4 {
        use super::Field;
        pub const END_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_END_ADDR5 {
        use super::Field;
        pub const END_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_END_ADDR6 {
        use super::Field;
        pub const END_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_END_ADDR7 {
        use super::Field;
        pub const END_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_END_ADDR8 {
        use super::Field;
        pub const END_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_PROTECTION_FAULT_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_PROTECTION_FAULT_STATUS {
        use super::Field;
        pub const ATOMIC: Field = Field::new(0x20000000, 29);
        pub const MEMORY_CLIENT_ID: Field = Field::new(0x1ff000, 12);
        pub const MEMORY_CLIENT_RW: Field = Field::new(0x1000000, 24);
        pub const PROTECTIONS: Field = Field::new(0xff, 0);
        pub const VMID: Field = Field::new(0x1e000000, 25);
    }
    pub mod MC_VM_MB_L1_TLS0_START_ADDR0 {
        use super::Field;
        pub const START_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_START_ADDR1 {
        use super::Field;
        pub const START_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_START_ADDR2 {
        use super::Field;
        pub const START_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_START_ADDR3 {
        use super::Field;
        pub const START_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_START_ADDR4 {
        use super::Field;
        pub const START_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_START_ADDR5 {
        use super::Field;
        pub const START_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_START_ADDR6 {
        use super::Field;
        pub const START_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_START_ADDR7 {
        use super::Field;
        pub const START_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L1_TLS0_START_ADDR8 {
        use super::Field;
        pub const START_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_MB_L2ARBITER_L2_CREDITS {
        use super::Field;
        pub const L2_IF_CREDITS: Field = Field::new(0x3f, 0);
    }
    pub mod MC_VM_MD_L1_TLB0_DEBUG {
        use super::Field;
        pub const EFFECTIVE_L1_QUEUE_SIZE: Field = Field::new(0x7000, 12);
        pub const EFFECTIVE_L1_TLB_SIZE: Field = Field::new(0xe00, 9);
        pub const INVALIDATE_L1_TLB: Field = Field::new(0x1, 0);
        pub const L1_TLB_DEBUG: Field = Field::new(0x78000, 15);
        pub const L1_TLB_FORCE_MISS: Field = Field::new(0x80000, 19);
        pub const SEND_FREE_AT_RTN: Field = Field::new(0x100, 8);
    }
    pub mod MC_VM_MD_L1_TLB0_STATUS {
        use super::Field;
        pub const BUSY: Field = Field::new(0x1, 0);
    }
    pub mod MC_VM_MD_L1_TLB1_DEBUG {
        use super::Field;
        pub const EFFECTIVE_L1_QUEUE_SIZE: Field = Field::new(0x7000, 12);
        pub const EFFECTIVE_L1_TLB_SIZE: Field = Field::new(0xe00, 9);
        pub const INVALIDATE_L1_TLB: Field = Field::new(0x1, 0);
        pub const L1_TLB_DEBUG: Field = Field::new(0x78000, 15);
        pub const L1_TLB_FORCE_MISS: Field = Field::new(0x80000, 19);
        pub const SEND_FREE_AT_RTN: Field = Field::new(0x100, 8);
    }
    pub mod MC_VM_MD_L1_TLB1_STATUS {
        use super::Field;
        pub const BUSY: Field = Field::new(0x1, 0);
    }
    pub mod MC_VM_MD_L1_TLB2_DEBUG {
        use super::Field;
        pub const EFFECTIVE_L1_QUEUE_SIZE: Field = Field::new(0x7000, 12);
        pub const EFFECTIVE_L1_TLB_SIZE: Field = Field::new(0xe00, 9);
        pub const INVALIDATE_L1_TLB: Field = Field::new(0x1, 0);
        pub const L1_TLB_DEBUG: Field = Field::new(0x78000, 15);
        pub const L1_TLB_FORCE_MISS: Field = Field::new(0x80000, 19);
        pub const SEND_FREE_AT_RTN: Field = Field::new(0x100, 8);
    }
    pub mod MC_VM_MD_L1_TLB2_STATUS {
        use super::Field;
        pub const BUSY: Field = Field::new(0x1, 0);
    }
    pub mod MC_VM_MD_L1_TLB3_DEBUG {
        use super::Field;
        pub const EFFECTIVE_L1_QUEUE_SIZE: Field = Field::new(0x7000, 12);
        pub const EFFECTIVE_L1_TLB_SIZE: Field = Field::new(0xe00, 9);
        pub const INVALIDATE_L1_TLB: Field = Field::new(0x1, 0);
        pub const L1_TLB_DEBUG: Field = Field::new(0x78000, 15);
        pub const L1_TLB_FORCE_MISS: Field = Field::new(0x80000, 19);
        pub const SEND_FREE_AT_RTN: Field = Field::new(0x100, 8);
    }
    pub mod MC_VM_MD_L1_TLB3_STATUS {
        use super::Field;
        pub const BUSY: Field = Field::new(0x1, 0);
    }
    pub mod MC_VM_MD_L2ARBITER_L2_CREDITS {
        use super::Field;
        pub const L2_IF_CREDITS: Field = Field::new(0x3f, 0);
    }
    pub mod MC_VM_MX_L1_TLB_CNTL {
        use super::Field;
        pub const ECO_BITS: Field = Field::new(0x780, 7);
        pub const ENABLE_ADVANCED_DRIVER_MODEL: Field = Field::new(0x40, 6);
        pub const ENABLE_L1_FRAGMENT_PROCESSING: Field = Field::new(0x2, 1);
        pub const ENABLE_L1_TLB: Field = Field::new(0x1, 0);
        pub const SYSTEM_ACCESS_MODE: Field = Field::new(0x18, 3);
        pub const SYSTEM_APERTURE_UNMAPPED_ACCESS: Field = Field::new(0x20, 5);
    }
    pub mod MC_VM_NB_LOWER_TOP_OF_DRAM2 {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LOWER_TOM2: Field = Field::new(0xff800000, 23);
    }
    pub mod MC_VM_NB_MMIOBASE {
        use super::Field;
        pub const MMIOBASE: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_VM_NB_MMIOLIMIT {
        use super::Field;
        pub const MMIOLIMIT: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_VM_NB_PCI_ARB {
        use super::Field;
        pub const VGA_HOLE: Field = Field::new(0x8, 3);
    }
    pub mod MC_VM_NB_PCI_CTRL {
        use super::Field;
        pub const MMIOENABLE: Field = Field::new(0x800000, 23);
    }
    pub mod MC_VM_NB_TOP_OF_DRAM3 {
        use super::Field;
        pub const TOM3_ENABLE: Field = Field::new(0x80000000, 31);
        pub const TOM3_LIMIT: Field = Field::new(0x3fffffff, 0);
    }
    pub mod MC_VM_NB_TOP_OF_DRAM_SLOT1 {
        use super::Field;
        pub const TOP_OF_DRAM: Field = Field::new(0xff800000, 23);
    }
    pub mod MC_VM_NB_UPPER_TOP_OF_DRAM2 {
        use super::Field;
        pub const UPPER_TOM2: Field = Field::new(0xff, 0);
    }
    pub mod MC_VM_STEERING {
        use super::Field;
        pub const DEFAULT_STEERING: Field = Field::new(0x3, 0);
    }
    pub mod MC_VM_SYSTEM_APERTURE_DEFAULT_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_SYSTEM_APERTURE_HIGH_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_VM_SYSTEM_APERTURE_LOW_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod MC_WR_CB {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAX_BURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_WR_DB {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAX_BURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_WR_GRP_EXT {
        use super::Field;
        pub const DBSTEN0: Field = Field::new(0xf, 0);
        pub const TC0: Field = Field::new(0xf0, 4);
    }
    pub mod MC_WR_GRP_GFX {
        use super::Field;
        pub const ACPG: Field = Field::new(0xf00, 8);
        pub const ACPO: Field = Field::new(0xf000, 12);
        pub const ISP: Field = Field::new(0xf0000, 16);
        pub const SH: Field = Field::new(0xf0, 4);
        pub const VIN0: Field = Field::new(0xf, 0);
        pub const VP8: Field = Field::new(0xf00000, 20);
        pub const XDMA: Field = Field::new(0xf000000, 24);
        pub const XDMAM: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_WR_GRP_LCL {
        use super::Field;
        pub const CB0: Field = Field::new(0xf, 0);
        pub const CBCMASK0: Field = Field::new(0xf0, 4);
        pub const CBFMASK0: Field = Field::new(0xf00, 8);
        pub const CBIMMED0: Field = Field::new(0xf0000000, 28);
        pub const DB0: Field = Field::new(0xf000, 12);
        pub const DBHTILE0: Field = Field::new(0xf0000, 16);
        pub const SX0: Field = Field::new(0xf00000, 20);
    }
    pub mod MC_WR_GRP_OTH {
        use super::Field;
        pub const HDP: Field = Field::new(0xf00, 8);
        pub const SDMA0: Field = Field::new(0xf0, 4);
        pub const SEM: Field = Field::new(0xf000, 12);
        pub const UMC: Field = Field::new(0xf0000, 16);
        pub const UVD: Field = Field::new(0xf00000, 20);
        pub const UVD_EXT0: Field = Field::new(0xf, 0);
        pub const UVD_EXT1: Field = Field::new(0xf0000000, 28);
        pub const XDP: Field = Field::new(0xf000000, 24);
    }
    pub mod MC_WR_GRP_SYS {
        use super::Field;
        pub const IH: Field = Field::new(0xf, 0);
        pub const MCIF: Field = Field::new(0xf0, 4);
        pub const RLC: Field = Field::new(0xf00, 8);
        pub const SAMMSP: Field = Field::new(0xf000, 12);
        pub const SDMA1: Field = Field::new(0xf00000, 20);
        pub const SMU: Field = Field::new(0xf0000, 16);
        pub const VCE0: Field = Field::new(0xf000000, 24);
        pub const VCE1: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_WR_HUB {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAX_BURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_WR_TC0 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAX_BURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_WR_TC1 {
        use super::Field;
        pub const BLACKOUT_EXEMPT: Field = Field::new(0x8, 3);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const LAZY_TIMER: Field = Field::new(0x7800, 11);
        pub const MAX_BURST: Field = Field::new(0x780, 7);
        pub const PRESCALE: Field = Field::new(0x6, 1);
        pub const STALL_MODE: Field = Field::new(0x30, 4);
        pub const STALL_OVERRIDE: Field = Field::new(0x40, 6);
        pub const STALL_OVERRIDE_WTM: Field = Field::new(0x8000, 15);
    }
    pub mod MC_XBAR_ADDR_DEC {
        use super::Field;
        pub const GECC: Field = Field::new(0x2, 1);
        pub const NO_DIV_BY_3: Field = Field::new(0x1, 0);
        pub const RB_SPLIT: Field = Field::new(0x4, 2);
        pub const RB_SPLIT_COLHI: Field = Field::new(0x8, 3);
    }
    pub mod MC_XBAR_ARB {
        use super::Field;
        pub const ACP_RDRET_URG: Field = Field::new(0x8, 3);
        pub const BREAK_BURST_BY_URG: Field = Field::new(0x20, 5);
        pub const BREAK_BURST_CID_CHANGE: Field = Field::new(0x4, 2);
        pub const DISABLE_HUB_STALL_HIGHEST: Field = Field::new(0x2, 1);
        pub const HDP_RDRET_URG: Field = Field::new(0x10, 4);
        pub const HUBRD_HIGHEST: Field = Field::new(0x1, 0);
    }
    pub mod MC_XBAR_ARB_MAX_BURST {
        use super::Field;
        pub const RD_PORT0: Field = Field::new(0xf, 0);
        pub const RD_PORT1: Field = Field::new(0xf0, 4);
        pub const RD_PORT2: Field = Field::new(0xf00, 8);
        pub const RD_PORT3: Field = Field::new(0xf000, 12);
        pub const WR_PORT0: Field = Field::new(0xf0000, 16);
        pub const WR_PORT1: Field = Field::new(0xf00000, 20);
        pub const WR_PORT2: Field = Field::new(0xf000000, 24);
        pub const WR_PORT3: Field = Field::new(0xf0000000, 28);
    }
    pub mod MC_XBAR_CHTRIREMAP {
        use super::Field;
        pub const CH0: Field = Field::new(0x3, 0);
        pub const CH1: Field = Field::new(0xc, 2);
        pub const CH2: Field = Field::new(0x30, 4);
    }
    pub mod MC_XBAR_FIFO_MON_CNTL0 {
        use super::Field;
        pub const ALLOW_WRAP: Field = Field::new(0x10000000, 28);
        pub const START_MODE: Field = Field::new(0x3000000, 24);
        pub const START_THRESH: Field = Field::new(0xfff, 0);
        pub const STOP_MODE: Field = Field::new(0xc000000, 26);
        pub const STOP_THRESH: Field = Field::new(0xfff000, 12);
    }
    pub mod MC_XBAR_FIFO_MON_CNTL1 {
        use super::Field;
        pub const START_TRIG_ID: Field = Field::new(0xff00, 8);
        pub const STOP_TRIG_ID: Field = Field::new(0xff0000, 16);
        pub const THRESH_CNTR_ID: Field = Field::new(0xff, 0);
    }
    pub mod MC_XBAR_FIFO_MON_CNTL2 {
        use super::Field;
        pub const MON0_ID: Field = Field::new(0xff, 0);
        pub const MON1_ID: Field = Field::new(0xff00, 8);
        pub const MON2_ID: Field = Field::new(0xff0000, 16);
        pub const MON3_ID: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_XBAR_FIFO_MON_MAX_THSH {
        use super::Field;
        pub const MON0: Field = Field::new(0xff, 0);
        pub const MON1: Field = Field::new(0xff00, 8);
        pub const MON2: Field = Field::new(0xff0000, 16);
        pub const MON3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_XBAR_FIFO_MON_RSLT0 {
        use super::Field;
        pub const COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_XBAR_FIFO_MON_RSLT1 {
        use super::Field;
        pub const COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_XBAR_FIFO_MON_RSLT2 {
        use super::Field;
        pub const COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_XBAR_FIFO_MON_RSLT3 {
        use super::Field;
        pub const COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_XBAR_RDREQ_CREDIT {
        use super::Field;
        pub const OUT0: Field = Field::new(0xff, 0);
        pub const OUT1: Field = Field::new(0xff00, 8);
        pub const OUT2: Field = Field::new(0xff0000, 16);
        pub const OUT3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_XBAR_RDREQ_PRI_CREDIT {
        use super::Field;
        pub const OUT0: Field = Field::new(0xff, 0);
        pub const OUT1: Field = Field::new(0xff00, 8);
        pub const OUT2: Field = Field::new(0xff0000, 16);
        pub const OUT3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_XBAR_RDRET_CREDIT1 {
        use super::Field;
        pub const OUT0: Field = Field::new(0xff, 0);
        pub const OUT1: Field = Field::new(0xff00, 8);
        pub const OUT2: Field = Field::new(0xff0000, 16);
        pub const OUT3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_XBAR_RDRET_CREDIT2 {
        use super::Field;
        pub const HUB_LP_RDRET_SKID: Field = Field::new(0xff0000, 16);
        pub const OUT4: Field = Field::new(0xff, 0);
        pub const OUT5: Field = Field::new(0xff00, 8);
    }
    pub mod MC_XBAR_RDRET_PRI_CREDIT1 {
        use super::Field;
        pub const OUT0: Field = Field::new(0xff, 0);
        pub const OUT1: Field = Field::new(0xff00, 8);
        pub const OUT2: Field = Field::new(0xff0000, 16);
        pub const OUT3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_XBAR_RDRET_PRI_CREDIT2 {
        use super::Field;
        pub const OUT4: Field = Field::new(0xff, 0);
        pub const OUT5: Field = Field::new(0xff00, 8);
    }
    pub mod MC_XBAR_REMOTE {
        use super::Field;
        pub const RDREQ_EN_GOQ: Field = Field::new(0x2, 1);
        pub const WRREQ_EN_GOQ: Field = Field::new(0x1, 0);
    }
    pub mod MC_XBAR_SPARE0 {
        use super::Field;
        pub const BIT: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_XBAR_SPARE1 {
        use super::Field;
        pub const BIT: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_XBAR_TWOCHAN {
        use super::Field;
        pub const CH0: Field = Field::new(0x6, 1);
        pub const CH1: Field = Field::new(0x18, 3);
        pub const DISABLE_ONEPORT: Field = Field::new(0x1, 0);
    }
    pub mod MC_XBAR_WRREQ_CREDIT {
        use super::Field;
        pub const OUT0: Field = Field::new(0xff, 0);
        pub const OUT1: Field = Field::new(0xff00, 8);
        pub const OUT2: Field = Field::new(0xff0000, 16);
        pub const OUT3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_XBAR_WRRET_CREDIT1 {
        use super::Field;
        pub const OUT0: Field = Field::new(0xff, 0);
        pub const OUT1: Field = Field::new(0xff00, 8);
        pub const OUT2: Field = Field::new(0xff0000, 16);
        pub const OUT3: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_XBAR_WRRET_CREDIT2 {
        use super::Field;
        pub const OUT4: Field = Field::new(0xff, 0);
        pub const OUT5: Field = Field::new(0xff00, 8);
    }
    pub mod MC_XPB_CLG_CFG0 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG1 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG10 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG11 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG12 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG13 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG14 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG15 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG16 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG17 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG18 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG19 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG2 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG20 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG21 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG22 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG23 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG24 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG25 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG26 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG27 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG28 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG29 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG3 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG30 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG31 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG32 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG33 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG34 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG35 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG36 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG4 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG5 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG6 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG7 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG8 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_CFG9 {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0x3c00, 10);
        pub const LB_TYPE: Field = Field::new(0x70, 4);
        pub const P2P_BAR: Field = Field::new(0x380, 7);
        pub const SIDE_FLUSH: Field = Field::new(0x3c000, 14);
        pub const WCB_NUM: Field = Field::new(0xf, 0);
    }
    pub mod MC_XPB_CLG_EXTRA {
        use super::Field;
        pub const CMP0: Field = Field::new(0xff, 0);
        pub const CMP1: Field = Field::new(0x1fe0000, 17);
        pub const MSK0: Field = Field::new(0xff00, 8);
        pub const VLD0: Field = Field::new(0x10000, 16);
        pub const VLD1: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_CLG_EXTRA_RD {
        use super::Field;
        pub const CMP0: Field = Field::new(0xff, 0);
        pub const CMP1: Field = Field::new(0x1fe0000, 17);
        pub const MSK0: Field = Field::new(0xff00, 8);
        pub const VLD0: Field = Field::new(0x10000, 16);
        pub const VLD1: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_CLK_GAT {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x40000, 18);
        pub const MEM_LS_ENABLE: Field = Field::new(0x80000, 19);
        pub const OFFDLY: Field = Field::new(0xfc0, 6);
        pub const ONDLY: Field = Field::new(0x3f, 0);
        pub const RDYDLY: Field = Field::new(0x3f000, 12);
    }
    pub mod MC_XPB_INTF_CFG {
        use super::Field;
        pub const BIF_MEM_SNOOP_SEL: Field = Field::new(0x2000000, 25);
        pub const BIF_MEM_SNOOP_VAL: Field = Field::new(0x4000000, 26);
        pub const BIF_REG_SNOOP_SEL: Field = Field::new(0x800000, 23);
        pub const BIF_REG_SNOOP_VAL: Field = Field::new(0x1000000, 24);
        pub const MC_WRRET_ASK: Field = Field::new(0xff00, 8);
        pub const RPB_WRREQ_CRD: Field = Field::new(0xff, 0);
        pub const XSP_ORDERING_SEL: Field = Field::new(0x40000000, 30);
        pub const XSP_ORDERING_VAL: Field = Field::new(0x80000000, 31);
        pub const XSP_REQ_CRD: Field = Field::new(0x7f0000, 16);
        pub const XSP_SNOOP_SEL: Field = Field::new(0x18000000, 27);
        pub const XSP_SNOOP_VAL: Field = Field::new(0x20000000, 29);
    }
    pub mod MC_XPB_INTF_CFG2 {
        use super::Field;
        pub const RPB_RDREQ_CRD: Field = Field::new(0xff, 0);
    }
    pub mod MC_XPB_INTF_STS {
        use super::Field;
        pub const CNS_BUF_BUSY: Field = Field::new(0x40000, 18);
        pub const CNS_BUF_FULL: Field = Field::new(0x20000, 17);
        pub const HOP_ATTR_BUF_FULL: Field = Field::new(0x10000, 16);
        pub const HOP_DATA_BUF_FULL: Field = Field::new(0x8000, 15);
        pub const RPB_RDREQ_CRD: Field = Field::new(0x7f80000, 19);
        pub const RPB_WRREQ_CRD: Field = Field::new(0xff, 0);
        pub const XSP_REQ_CRD: Field = Field::new(0x7f00, 8);
    }
    pub mod MC_XPB_LB_ADDR {
        use super::Field;
        pub const CMP0: Field = Field::new(0x3ff, 0);
        pub const CMP1: Field = Field::new(0x3f00000, 20);
        pub const MASK0: Field = Field::new(0xffc00, 10);
        pub const MASK1: Field = Field::new(0xfc000000, 26);
    }
    pub mod MC_XPB_MAP_INVERT_FLUSH_NUM_LSB {
        use super::Field;
        pub const ALTER_FLUSH_NUM: Field = Field::new(0xffff, 0);
    }
    pub mod MC_XPB_MISC_CFG {
        use super::Field;
        pub const FIELDNAME0: Field = Field::new(0xff, 0);
        pub const FIELDNAME1: Field = Field::new(0xff00, 8);
        pub const FIELDNAME2: Field = Field::new(0xff0000, 16);
        pub const FIELDNAME3: Field = Field::new(0x7f000000, 24);
        pub const TRIGGERNAME: Field = Field::new(0x80000000, 31);
    }
    pub mod MC_XPB_P2P_BAR0 {
        use super::Field;
        pub const ADDRESS: Field = Field::new(0xffff0000, 16);
        pub const COMPRESS_DIS: Field = Field::new(0x4000, 14);
        pub const HOST_FLUSH: Field = Field::new(0xf, 0);
        pub const MEM_SYS_BAR: Field = Field::new(0xf00, 8);
        pub const REG_SYS_BAR: Field = Field::new(0xf0, 4);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const SEND_DIS: Field = Field::new(0x2000, 13);
        pub const VALID: Field = Field::new(0x1000, 12);
    }
    pub mod MC_XPB_P2P_BAR1 {
        use super::Field;
        pub const ADDRESS: Field = Field::new(0xffff0000, 16);
        pub const COMPRESS_DIS: Field = Field::new(0x4000, 14);
        pub const HOST_FLUSH: Field = Field::new(0xf, 0);
        pub const MEM_SYS_BAR: Field = Field::new(0xf00, 8);
        pub const REG_SYS_BAR: Field = Field::new(0xf0, 4);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const SEND_DIS: Field = Field::new(0x2000, 13);
        pub const VALID: Field = Field::new(0x1000, 12);
    }
    pub mod MC_XPB_P2P_BAR2 {
        use super::Field;
        pub const ADDRESS: Field = Field::new(0xffff0000, 16);
        pub const COMPRESS_DIS: Field = Field::new(0x4000, 14);
        pub const HOST_FLUSH: Field = Field::new(0xf, 0);
        pub const MEM_SYS_BAR: Field = Field::new(0xf00, 8);
        pub const REG_SYS_BAR: Field = Field::new(0xf0, 4);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const SEND_DIS: Field = Field::new(0x2000, 13);
        pub const VALID: Field = Field::new(0x1000, 12);
    }
    pub mod MC_XPB_P2P_BAR3 {
        use super::Field;
        pub const ADDRESS: Field = Field::new(0xffff0000, 16);
        pub const COMPRESS_DIS: Field = Field::new(0x4000, 14);
        pub const HOST_FLUSH: Field = Field::new(0xf, 0);
        pub const MEM_SYS_BAR: Field = Field::new(0xf00, 8);
        pub const REG_SYS_BAR: Field = Field::new(0xf0, 4);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const SEND_DIS: Field = Field::new(0x2000, 13);
        pub const VALID: Field = Field::new(0x1000, 12);
    }
    pub mod MC_XPB_P2P_BAR4 {
        use super::Field;
        pub const ADDRESS: Field = Field::new(0xffff0000, 16);
        pub const COMPRESS_DIS: Field = Field::new(0x4000, 14);
        pub const HOST_FLUSH: Field = Field::new(0xf, 0);
        pub const MEM_SYS_BAR: Field = Field::new(0xf00, 8);
        pub const REG_SYS_BAR: Field = Field::new(0xf0, 4);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const SEND_DIS: Field = Field::new(0x2000, 13);
        pub const VALID: Field = Field::new(0x1000, 12);
    }
    pub mod MC_XPB_P2P_BAR5 {
        use super::Field;
        pub const ADDRESS: Field = Field::new(0xffff0000, 16);
        pub const COMPRESS_DIS: Field = Field::new(0x4000, 14);
        pub const HOST_FLUSH: Field = Field::new(0xf, 0);
        pub const MEM_SYS_BAR: Field = Field::new(0xf00, 8);
        pub const REG_SYS_BAR: Field = Field::new(0xf0, 4);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const SEND_DIS: Field = Field::new(0x2000, 13);
        pub const VALID: Field = Field::new(0x1000, 12);
    }
    pub mod MC_XPB_P2P_BAR6 {
        use super::Field;
        pub const ADDRESS: Field = Field::new(0xffff0000, 16);
        pub const COMPRESS_DIS: Field = Field::new(0x4000, 14);
        pub const HOST_FLUSH: Field = Field::new(0xf, 0);
        pub const MEM_SYS_BAR: Field = Field::new(0xf00, 8);
        pub const REG_SYS_BAR: Field = Field::new(0xf0, 4);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const SEND_DIS: Field = Field::new(0x2000, 13);
        pub const VALID: Field = Field::new(0x1000, 12);
    }
    pub mod MC_XPB_P2P_BAR7 {
        use super::Field;
        pub const ADDRESS: Field = Field::new(0xffff0000, 16);
        pub const COMPRESS_DIS: Field = Field::new(0x4000, 14);
        pub const HOST_FLUSH: Field = Field::new(0xf, 0);
        pub const MEM_SYS_BAR: Field = Field::new(0xf00, 8);
        pub const REG_SYS_BAR: Field = Field::new(0xf0, 4);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const SEND_DIS: Field = Field::new(0x2000, 13);
        pub const VALID: Field = Field::new(0x1000, 12);
    }
    pub mod MC_XPB_P2P_BAR_CFG {
        use super::Field;
        pub const ADDR_SIZE: Field = Field::new(0xf, 0);
        pub const ATC_TRANSLATED: Field = Field::new(0x1000, 12);
        pub const COMPRESS_DIS: Field = Field::new(0x100, 8);
        pub const RD_EN: Field = Field::new(0x800, 11);
        pub const REGBAR_FROM_SYSBAR: Field = Field::new(0x400, 10);
        pub const SEND_BAR: Field = Field::new(0x30, 4);
        pub const SEND_DIS: Field = Field::new(0x80, 7);
        pub const SNOOP: Field = Field::new(0x40, 6);
        pub const UPDATE_DIS: Field = Field::new(0x200, 9);
    }
    pub mod MC_XPB_P2P_BAR_DEBUG {
        use super::Field;
        pub const HOST_FLUSH: Field = Field::new(0xf00, 8);
        pub const MEM_SYS_BAR: Field = Field::new(0xf000, 12);
        pub const SEL: Field = Field::new(0xff, 0);
    }
    pub mod MC_XPB_P2P_BAR_DELTA_ABOVE {
        use super::Field;
        pub const DELTA: Field = Field::new(0xfffff00, 8);
        pub const EN: Field = Field::new(0xff, 0);
    }
    pub mod MC_XPB_P2P_BAR_DELTA_BELOW {
        use super::Field;
        pub const DELTA: Field = Field::new(0xfffff00, 8);
        pub const EN: Field = Field::new(0xff, 0);
    }
    pub mod MC_XPB_P2P_BAR_SETUP {
        use super::Field;
        pub const ADDRESS: Field = Field::new(0xffff0000, 16);
        pub const COMPRESS_DIS: Field = Field::new(0x4000, 14);
        pub const REG_SYS_BAR: Field = Field::new(0xf00, 8);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const SEL: Field = Field::new(0xff, 0);
        pub const SEND_DIS: Field = Field::new(0x2000, 13);
        pub const VALID: Field = Field::new(0x1000, 12);
    }
    pub mod MC_XPB_PEER_SYS_BAR0 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_PEER_SYS_BAR1 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_PEER_SYS_BAR2 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_PEER_SYS_BAR3 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_PEER_SYS_BAR4 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_PEER_SYS_BAR5 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_PEER_SYS_BAR6 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_PEER_SYS_BAR7 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_PEER_SYS_BAR8 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_PEER_SYS_BAR9 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_PERF_KNOBS {
        use super::Field;
        pub const CNS_FIFO_DEPTH: Field = Field::new(0x3f, 0);
        pub const WCB_HST_FIFO_DEPTH: Field = Field::new(0xfc0, 6);
        pub const WCB_SID_FIFO_DEPTH: Field = Field::new(0x3f000, 12);
    }
    pub mod MC_XPB_PIPE_STS {
        use super::Field;
        pub const RET_BUF_FULL: Field = Field::new(0x800000, 23);
        pub const WCB_ANY_PBUF: Field = Field::new(0x1, 0);
        pub const WCB_HST_DATA_BUF_CNT: Field = Field::new(0xfe, 1);
        pub const WCB_HST_DATA_OBUF_FULL: Field = Field::new(0x200000, 21);
        pub const WCB_HST_RD_PTR_BUF_FULL: Field = Field::new(0x8000, 15);
        pub const WCB_HST_REQ_FIFO_FULL: Field = Field::new(0x20000, 17);
        pub const WCB_HST_REQ_OBUF_FULL: Field = Field::new(0x80000, 19);
        pub const WCB_SID_DATA_BUF_CNT: Field = Field::new(0x7f00, 8);
        pub const WCB_SID_DATA_OBUF_FULL: Field = Field::new(0x400000, 22);
        pub const WCB_SID_RD_PTR_BUF_FULL: Field = Field::new(0x10000, 16);
        pub const WCB_SID_REQ_FIFO_FULL: Field = Field::new(0x40000, 18);
        pub const WCB_SID_REQ_OBUF_FULL: Field = Field::new(0x100000, 20);
        pub const XPB_CLK_BUSY_BITS: Field = Field::new(0xff000000, 24);
    }
    pub mod MC_XPB_RTR_DEST_MAP0 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_RTR_DEST_MAP1 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_RTR_DEST_MAP2 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_RTR_DEST_MAP3 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_RTR_DEST_MAP4 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_RTR_DEST_MAP5 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_RTR_DEST_MAP6 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_RTR_DEST_MAP7 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_RTR_DEST_MAP8 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_RTR_DEST_MAP9 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_RTR_SRC_APRTR0 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_RTR_SRC_APRTR1 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_RTR_SRC_APRTR2 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_RTR_SRC_APRTR3 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_RTR_SRC_APRTR4 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_RTR_SRC_APRTR5 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_RTR_SRC_APRTR6 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_RTR_SRC_APRTR7 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_RTR_SRC_APRTR8 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_RTR_SRC_APRTR9 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_STICKY {
        use super::Field;
        pub const BITS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_XPB_STICKY_W1C {
        use super::Field;
        pub const BITS: Field = Field::new(0xffffffff, 0);
    }
    pub mod MC_XPB_SUB_CTRL {
        use super::Field;
        pub const RESET_CGR: Field = Field::new(0x80000, 19);
        pub const RESET_CNS: Field = Field::new(0x400, 10);
        pub const RESET_HOP: Field = Field::new(0x10000, 16);
        pub const RESET_HST: Field = Field::new(0x8000, 15);
        pub const RESET_MAP: Field = Field::new(0x2000, 13);
        pub const RESET_RET: Field = Field::new(0x1000, 12);
        pub const RESET_RTR: Field = Field::new(0x800, 11);
        pub const RESET_SID: Field = Field::new(0x20000, 17);
        pub const RESET_SRB: Field = Field::new(0x40000, 18);
        pub const RESET_WCB: Field = Field::new(0x4000, 14);
        pub const STALL_CNS_RTR_REQ: Field = Field::new(0x2, 1);
        pub const STALL_HST_HOP_REQ: Field = Field::new(0x100, 8);
        pub const STALL_MAP_WCB_REQ: Field = Field::new(0x10, 4);
        pub const STALL_MC_XSP_REQ_SEND: Field = Field::new(0x40, 6);
        pub const STALL_RTR_MAP_REQ: Field = Field::new(0x8, 3);
        pub const STALL_RTR_RPB_WRREQ: Field = Field::new(0x4, 2);
        pub const STALL_WCB_HST_REQ: Field = Field::new(0x80, 7);
        pub const STALL_WCB_SID_REQ: Field = Field::new(0x20, 5);
        pub const STALL_XPB_RPB_REQ_ATTR: Field = Field::new(0x200, 9);
        pub const WRREQ_BYPASS_XPB: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_UNC_THRESH_HST {
        use super::Field;
        pub const CHANGE_PREF: Field = Field::new(0x3f, 0);
        pub const STRONG_PREF: Field = Field::new(0xfc0, 6);
        pub const USE_UNFULL: Field = Field::new(0x3f000, 12);
    }
    pub mod MC_XPB_UNC_THRESH_SID {
        use super::Field;
        pub const CHANGE_PREF: Field = Field::new(0x3f, 0);
        pub const STRONG_PREF: Field = Field::new(0xfc0, 6);
        pub const USE_UNFULL: Field = Field::new(0x3f000, 12);
    }
    pub mod MC_XPB_WCB_CFG {
        use super::Field;
        pub const HST_MAX: Field = Field::new(0x30000, 16);
        pub const SID_MAX: Field = Field::new(0xc0000, 18);
        pub const TIMEOUT: Field = Field::new(0xffff, 0);
    }
    pub mod MC_XPB_WCB_STS {
        use super::Field;
        pub const PBUF_VLD: Field = Field::new(0xffff, 0);
        pub const WCB_HST_DATA_BUF_CNT: Field = Field::new(0x7f0000, 16);
        pub const WCB_SID_DATA_BUF_CNT: Field = Field::new(0x3f800000, 23);
    }
    pub mod MC_XPB_XDMA_PEER_SYS_BAR0 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_XDMA_PEER_SYS_BAR1 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_XDMA_PEER_SYS_BAR2 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_XDMA_PEER_SYS_BAR3 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x7fffffc, 2);
        pub const SIDE_OK: Field = Field::new(0x2, 1);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod MC_XPB_XDMA_RTR_DEST_MAP0 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_XDMA_RTR_DEST_MAP1 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_XDMA_RTR_DEST_MAP2 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_XDMA_RTR_DEST_MAP3 {
        use super::Field;
        pub const APRTR_SIZE: Field = Field::new(0x7c000000, 26);
        pub const DEST_OFFSET: Field = Field::new(0xffffe, 1);
        pub const DEST_SEL: Field = Field::new(0xf00000, 20);
        pub const DEST_SEL_RPB: Field = Field::new(0x1000000, 24);
        pub const NMR: Field = Field::new(0x1, 0);
        pub const SIDE_OK: Field = Field::new(0x2000000, 25);
    }
    pub mod MC_XPB_XDMA_RTR_SRC_APRTR0 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_XDMA_RTR_SRC_APRTR1 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_XDMA_RTR_SRC_APRTR2 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MC_XPB_XDMA_RTR_SRC_APRTR3 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0x1ffffff, 0);
    }
    pub mod MPLL_AD_FUNC_CNTL {
        use super::Field;
        pub const SPARE: Field = Field::new(0xfffffff8, 3);
        pub const YCLK_POST_DIV: Field = Field::new(0x7, 0);
    }
    pub mod MPLL_AD_STATUS {
        use super::Field;
        pub const FREQ_LOCK: Field = Field::new(0x40000, 18);
        pub const FREQ_UNLOCK_STICKY: Field = Field::new(0x80000, 19);
        pub const OINT_RESET: Field = Field::new(0x20000, 17);
        pub const TEST_FBDIV_FRAC: Field = Field::new(0x70, 4);
        pub const TEST_FBDIV_INT: Field = Field::new(0x1ff80, 7);
        pub const VCTRLADC: Field = Field::new(0x7, 0);
    }
    pub mod MPLL_CNTL_MODE {
        use super::Field;
        pub const FAST_LOCK_CNTRL: Field = Field::new(0x600000, 21);
        pub const FAST_LOCK_EN: Field = Field::new(0x100000, 20);
        pub const FORCE_TESTMODE: Field = Field::new(0x20000, 17);
        pub const GDDR_PWRON_OVR: Field = Field::new(0x200, 9);
        pub const GLOBAL_MPLL_RESET: Field = Field::new(0x80000000, 31);
        pub const INSTR_DELAY: Field = Field::new(0xff, 0);
        pub const MPLL_CHG_STATUS: Field = Field::new(0x10000, 16);
        pub const MPLL_CTLREQ: Field = Field::new(0x4000, 14);
        pub const MPLL_MCLK_SEL: Field = Field::new(0x800, 11);
        pub const MPLL_SW_DIR_CONTROL: Field = Field::new(0x100, 8);
        pub const QDR: Field = Field::new(0x2000, 13);
        pub const SPARE_1: Field = Field::new(0x1000, 12);
        pub const SPARE_2: Field = Field::new(0x800000, 23);
        pub const SPARE_3: Field = Field::new(0x70000000, 28);
        pub const SS_DSMODE_EN: Field = Field::new(0x4000000, 26);
        pub const SS_SSEN: Field = Field::new(0x3000000, 24);
        pub const VTOI_BIAS_CNTRL: Field = Field::new(0x8000000, 27);
    }
    pub mod MPLL_CONTROL {
        use super::Field;
        pub const AD_BG_PWRON: Field = Field::new(0x1000, 12);
        pub const AD_PLL_PWRON: Field = Field::new(0x2000, 13);
        pub const AD_PLL_RESET: Field = Field::new(0x4000, 14);
        pub const DQ_0_0_BG_PWRON: Field = Field::new(0x10000, 16);
        pub const DQ_0_0_PLL_PWRON: Field = Field::new(0x20000, 17);
        pub const DQ_0_0_PLL_RESET: Field = Field::new(0x40000, 18);
        pub const DQ_0_1_BG_PWRON: Field = Field::new(0x100000, 20);
        pub const DQ_0_1_PLL_PWRON: Field = Field::new(0x200000, 21);
        pub const DQ_0_1_PLL_RESET: Field = Field::new(0x400000, 22);
        pub const DQ_1_0_BG_PWRON: Field = Field::new(0x1000000, 24);
        pub const DQ_1_0_PLL_PWRON: Field = Field::new(0x2000000, 25);
        pub const DQ_1_0_PLL_RESET: Field = Field::new(0x4000000, 26);
        pub const DQ_1_1_BG_PWRON: Field = Field::new(0x10000000, 28);
        pub const DQ_1_1_PLL_PWRON: Field = Field::new(0x20000000, 29);
        pub const DQ_1_1_PLL_RESET: Field = Field::new(0x40000000, 30);
        pub const GDDR_PWRON: Field = Field::new(0x1, 0);
        pub const PLL_BUF_PWRON_TX: Field = Field::new(0x4, 2);
        pub const REFCLK_PWRON: Field = Field::new(0x2, 1);
        pub const SPARE_AD_0: Field = Field::new(0x8000, 15);
        pub const SPARE_DQ_0_0: Field = Field::new(0x80000, 19);
        pub const SPARE_DQ_0_1: Field = Field::new(0x800000, 23);
        pub const SPARE_DQ_1_0: Field = Field::new(0x8000000, 27);
        pub const SPARE_DQ_1_1: Field = Field::new(0x80000000, 31);
    }
    pub mod MPLL_DQ_0_0_STATUS {
        use super::Field;
        pub const FREQ_LOCK: Field = Field::new(0x40000, 18);
        pub const FREQ_UNLOCK_STICKY: Field = Field::new(0x80000, 19);
        pub const OINT_RESET: Field = Field::new(0x20000, 17);
        pub const TEST_FBDIV_FRAC: Field = Field::new(0x70, 4);
        pub const TEST_FBDIV_INT: Field = Field::new(0x1ff80, 7);
        pub const VCTRLADC: Field = Field::new(0x7, 0);
    }
    pub mod MPLL_DQ_0_1_STATUS {
        use super::Field;
        pub const FREQ_LOCK: Field = Field::new(0x40000, 18);
        pub const FREQ_UNLOCK_STICKY: Field = Field::new(0x80000, 19);
        pub const OINT_RESET: Field = Field::new(0x20000, 17);
        pub const TEST_FBDIV_FRAC: Field = Field::new(0x70, 4);
        pub const TEST_FBDIV_INT: Field = Field::new(0x1ff80, 7);
        pub const VCTRLADC: Field = Field::new(0x7, 0);
    }
    pub mod MPLL_DQ_1_0_STATUS {
        use super::Field;
        pub const FREQ_LOCK: Field = Field::new(0x40000, 18);
        pub const FREQ_UNLOCK_STICKY: Field = Field::new(0x80000, 19);
        pub const OINT_RESET: Field = Field::new(0x20000, 17);
        pub const TEST_FBDIV_FRAC: Field = Field::new(0x70, 4);
        pub const TEST_FBDIV_INT: Field = Field::new(0x1ff80, 7);
        pub const VCTRLADC: Field = Field::new(0x7, 0);
    }
    pub mod MPLL_DQ_1_1_STATUS {
        use super::Field;
        pub const FREQ_LOCK: Field = Field::new(0x40000, 18);
        pub const FREQ_UNLOCK_STICKY: Field = Field::new(0x80000, 19);
        pub const OINT_RESET: Field = Field::new(0x20000, 17);
        pub const TEST_FBDIV_FRAC: Field = Field::new(0x70, 4);
        pub const TEST_FBDIV_INT: Field = Field::new(0x1ff80, 7);
        pub const VCTRLADC: Field = Field::new(0x7, 0);
    }
    pub mod MPLL_DQ_FUNC_CNTL {
        use super::Field;
        pub const SPARE: Field = Field::new(0xffffffe0, 5);
        pub const SPARE_0: Field = Field::new(0x8, 3);
        pub const YCLK_POST_DIV: Field = Field::new(0x7, 0);
        pub const YCLK_SEL: Field = Field::new(0x10, 4);
    }
    pub mod MPLL_FUNC_CNTL {
        use super::Field;
        pub const BG_100ADJ: Field = Field::new(0xf00, 8);
        pub const BG_135ADJ: Field = Field::new(0xf0000, 16);
        pub const BWCTRL: Field = Field::new(0xff00000, 20);
        pub const REG_BIAS: Field = Field::new(0xc0000000, 30);
        pub const SPARE_0: Field = Field::new(0x20, 5);
    }
    pub mod MPLL_FUNC_CNTL_1 {
        use super::Field;
        pub const CLKF: Field = Field::new(0xfff0000, 16);
        pub const CLKFRAC: Field = Field::new(0xfff0, 4);
        pub const SPARE_0: Field = Field::new(0xc, 2);
        pub const SPARE_1: Field = Field::new(0xf0000000, 28);
        pub const VCO_MODE: Field = Field::new(0x3, 0);
    }
    pub mod MPLL_FUNC_CNTL_2 {
        use super::Field;
        pub const BACKUP: Field = Field::new(0xf8000000, 27);
        pub const BACKUP_2: Field = Field::new(0xe0000, 17);
        pub const ISO_DIS_P: Field = Field::new(0x10000, 16);
        pub const LF_CNTRL: Field = Field::new(0x7f00000, 20);
        pub const MPLL_UNLOCK_CLEAR: Field = Field::new(0x80, 7);
        pub const PFD_RESET_CNTRL: Field = Field::new(0x3000, 12);
        pub const PWRGOOD_OVR: Field = Field::new(0x8000, 15);
        pub const RESET_EN: Field = Field::new(0x4, 2);
        pub const RESET_TIMER: Field = Field::new(0xc00, 10);
        pub const RISEFBVCO_EN: Field = Field::new(0x4000, 14);
        pub const TEST_BYPCLK_EN: Field = Field::new(0x8, 3);
        pub const TEST_BYPCLK_SRC: Field = Field::new(0x10, 4);
        pub const TEST_BYPMCLK: Field = Field::new(0x40, 6);
        pub const TEST_FBDIV_FRAC_BYPASS: Field = Field::new(0x20, 5);
        pub const TEST_FBDIV_SSC_BYPASS: Field = Field::new(0x200, 9);
        pub const TEST_VCTL_CNTRL: Field = Field::new(0x100, 8);
        pub const TEST_VCTL_EN: Field = Field::new(0x2, 1);
        pub const VCTRLADC_EN: Field = Field::new(0x1, 0);
    }
    pub mod MPLL_SEQ_UCODE_1 {
        use super::Field;
        pub const INSTR0: Field = Field::new(0xf, 0);
        pub const INSTR1: Field = Field::new(0xf0, 4);
        pub const INSTR2: Field = Field::new(0xf00, 8);
        pub const INSTR3: Field = Field::new(0xf000, 12);
        pub const INSTR4: Field = Field::new(0xf0000, 16);
        pub const INSTR5: Field = Field::new(0xf00000, 20);
        pub const INSTR6: Field = Field::new(0xf000000, 24);
        pub const INSTR7: Field = Field::new(0xf0000000, 28);
    }
    pub mod MPLL_SEQ_UCODE_2 {
        use super::Field;
        pub const INSTR10: Field = Field::new(0xf00, 8);
        pub const INSTR11: Field = Field::new(0xf000, 12);
        pub const INSTR12: Field = Field::new(0xf0000, 16);
        pub const INSTR13: Field = Field::new(0xf00000, 20);
        pub const INSTR14: Field = Field::new(0xf000000, 24);
        pub const INSTR15: Field = Field::new(0xf0000000, 28);
        pub const INSTR8: Field = Field::new(0xf, 0);
        pub const INSTR9: Field = Field::new(0xf0, 4);
    }
    pub mod MPLL_SS1 {
        use super::Field;
        pub const CLKV: Field = Field::new(0x3ffffff, 0);
        pub const SPARE: Field = Field::new(0xfc000000, 26);
    }
    pub mod MPLL_SS2 {
        use super::Field;
        pub const CLKS: Field = Field::new(0xfff, 0);
        pub const SPARE: Field = Field::new(0xfffff000, 12);
    }
    pub mod MPLL_TIME {
        use super::Field;
        pub const MPLL_LOCK_TIME: Field = Field::new(0xffff, 0);
        pub const MPLL_RESET_TIME: Field = Field::new(0xffff0000, 16);
    }
    pub mod VM_CONTEXT0_CNTL {
        use super::Field;
        pub const DUMMY_PAGE_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x80, 7);
        pub const DUMMY_PAGE_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x40, 6);
        pub const ENABLE_CONTEXT: Field = Field::new(0x1, 0);
        pub const EXECUTE_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x400000, 22);
        pub const EXECUTE_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x200000, 21);
        pub const EXECUTE_PROTECTION_FAULT_ENABLE_SAVE: Field = Field::new(0x800000, 23);
        pub const PAGE_TABLE_BLOCK_SIZE: Field = Field::new(0xf000000, 24);
        pub const PAGE_TABLE_DEPTH: Field = Field::new(0x6, 1);
        pub const PDE0_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x400, 10);
        pub const PDE0_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x200, 9);
        pub const PDE0_PROTECTION_FAULT_ENABLE_SAVE: Field = Field::new(0x800, 11);
        pub const RANGE_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x10, 4);
        pub const RANGE_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x8, 3);
        pub const READ_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x10000, 16);
        pub const READ_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x8000, 15);
        pub const READ_PROTECTION_FAULT_ENABLE_SAVE: Field = Field::new(0x20000, 17);
        pub const VALID_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x2000, 13);
        pub const VALID_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x1000, 12);
        pub const VALID_PROTECTION_FAULT_ENABLE_SAVE: Field = Field::new(0x4000, 14);
        pub const WRITE_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x80000, 19);
        pub const WRITE_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x40000, 18);
        pub const WRITE_PROTECTION_FAULT_ENABLE_SAVE: Field = Field::new(0x100000, 20);
    }
    pub mod VM_CONTEXT0_CNTL2 {
        use super::Field;
        pub const ALLOW_SUBSEQUENT_PROTECTION_FAULT_STATUS_ADDR_UPDATES: Field = Field::new(0x8, 3);
        pub const CLEAR_PROTECTION_FAULT_STATUS_ADDR: Field = Field::new(0x1, 0);
        pub const ENABLE_CLEAR_PROTECTION_FAULT_STATUS_ADDR_WHEN_INVALIDATE_CONTEXT: Field = Field::new(0x2, 1);
        pub const ENABLE_INTERRUPT_PROCESSING_FOR_SUBSEQUENT_FAULTS_PER_CONTEXT: Field = Field::new(0x4, 2);
        pub const WAIT_FOR_IDLE_WHEN_INVALIDATE: Field = Field::new(0x10, 4);
    }
    pub mod VM_CONTEXT0_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT0_PAGE_TABLE_END_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT0_PAGE_TABLE_START_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT0_PROTECTION_FAULT_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT0_PROTECTION_FAULT_DEFAULT_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT0_PROTECTION_FAULT_MCCLIENT {
        use super::Field;
        pub const NAME: Field = Field::new(0xffffffff, 0);
    }
    pub mod VM_CONTEXT0_PROTECTION_FAULT_STATUS {
        use super::Field;
        pub const ATOMIC: Field = Field::new(0x20000000, 29);
        pub const MEMORY_CLIENT_ID: Field = Field::new(0x1ff000, 12);
        pub const MEMORY_CLIENT_RW: Field = Field::new(0x1000000, 24);
        pub const PROTECTIONS: Field = Field::new(0xff, 0);
        pub const VMID: Field = Field::new(0x1e000000, 25);
    }
    pub mod VM_CONTEXT10_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT11_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT12_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT13_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT14_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT15_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT1_CNTL {
        use super::Field;
        pub const DUMMY_PAGE_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x80, 7);
        pub const DUMMY_PAGE_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x40, 6);
        pub const ENABLE_CONTEXT: Field = Field::new(0x1, 0);
        pub const EXECUTE_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x400000, 22);
        pub const EXECUTE_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x200000, 21);
        pub const EXECUTE_PROTECTION_FAULT_ENABLE_SAVE: Field = Field::new(0x800000, 23);
        pub const PAGE_TABLE_BLOCK_SIZE: Field = Field::new(0xf000000, 24);
        pub const PAGE_TABLE_DEPTH: Field = Field::new(0x6, 1);
        pub const PDE0_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x400, 10);
        pub const PDE0_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x200, 9);
        pub const PDE0_PROTECTION_FAULT_ENABLE_SAVE: Field = Field::new(0x800, 11);
        pub const RANGE_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x10, 4);
        pub const RANGE_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x8, 3);
        pub const READ_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x10000, 16);
        pub const READ_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x8000, 15);
        pub const READ_PROTECTION_FAULT_ENABLE_SAVE: Field = Field::new(0x20000, 17);
        pub const VALID_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x2000, 13);
        pub const VALID_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x1000, 12);
        pub const VALID_PROTECTION_FAULT_ENABLE_SAVE: Field = Field::new(0x4000, 14);
        pub const WRITE_PROTECTION_FAULT_ENABLE_DEFAULT: Field = Field::new(0x80000, 19);
        pub const WRITE_PROTECTION_FAULT_ENABLE_INTERRUPT: Field = Field::new(0x40000, 18);
        pub const WRITE_PROTECTION_FAULT_ENABLE_SAVE: Field = Field::new(0x100000, 20);
    }
    pub mod VM_CONTEXT1_CNTL2 {
        use super::Field;
        pub const ALLOW_SUBSEQUENT_PROTECTION_FAULT_STATUS_ADDR_UPDATES: Field = Field::new(0x8, 3);
        pub const CLEAR_PROTECTION_FAULT_STATUS_ADDR: Field = Field::new(0x1, 0);
        pub const ENABLE_CLEAR_PROTECTION_FAULT_STATUS_ADDR_WHEN_INVALIDATE_CONTEXT: Field = Field::new(0x2, 1);
        pub const ENABLE_INTERRUPT_PROCESSING_FOR_SUBSEQUENT_FAULTS_PER_CONTEXT: Field = Field::new(0x4, 2);
        pub const WAIT_FOR_IDLE_WHEN_INVALIDATE: Field = Field::new(0x10, 4);
    }
    pub mod VM_CONTEXT1_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT1_PAGE_TABLE_END_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT1_PAGE_TABLE_START_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT1_PROTECTION_FAULT_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT1_PROTECTION_FAULT_DEFAULT_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT1_PROTECTION_FAULT_MCCLIENT {
        use super::Field;
        pub const NAME: Field = Field::new(0xffffffff, 0);
    }
    pub mod VM_CONTEXT1_PROTECTION_FAULT_STATUS {
        use super::Field;
        pub const ATOMIC: Field = Field::new(0x20000000, 29);
        pub const MEMORY_CLIENT_ID: Field = Field::new(0x1ff000, 12);
        pub const MEMORY_CLIENT_RW: Field = Field::new(0x1000000, 24);
        pub const PROTECTIONS: Field = Field::new(0xff, 0);
        pub const VMID: Field = Field::new(0x1e000000, 25);
    }
    pub mod VM_CONTEXT2_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT3_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT4_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT5_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT6_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT7_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT8_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXT9_PAGE_TABLE_BASE_ADDR {
        use super::Field;
        pub const PHYSICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_CONTEXTS_DISABLE {
        use super::Field;
        pub const DISABLE_CONTEXT_0: Field = Field::new(0x1, 0);
        pub const DISABLE_CONTEXT_1: Field = Field::new(0x2, 1);
        pub const DISABLE_CONTEXT_10: Field = Field::new(0x400, 10);
        pub const DISABLE_CONTEXT_11: Field = Field::new(0x800, 11);
        pub const DISABLE_CONTEXT_12: Field = Field::new(0x1000, 12);
        pub const DISABLE_CONTEXT_13: Field = Field::new(0x2000, 13);
        pub const DISABLE_CONTEXT_14: Field = Field::new(0x4000, 14);
        pub const DISABLE_CONTEXT_15: Field = Field::new(0x8000, 15);
        pub const DISABLE_CONTEXT_2: Field = Field::new(0x4, 2);
        pub const DISABLE_CONTEXT_3: Field = Field::new(0x8, 3);
        pub const DISABLE_CONTEXT_4: Field = Field::new(0x10, 4);
        pub const DISABLE_CONTEXT_5: Field = Field::new(0x20, 5);
        pub const DISABLE_CONTEXT_6: Field = Field::new(0x40, 6);
        pub const DISABLE_CONTEXT_7: Field = Field::new(0x80, 7);
        pub const DISABLE_CONTEXT_8: Field = Field::new(0x100, 8);
        pub const DISABLE_CONTEXT_9: Field = Field::new(0x200, 9);
    }
    pub mod VM_DEBUG {
        use super::Field;
        pub const FLAGS: Field = Field::new(0xffffffff, 0);
    }
    pub mod VM_DUMMY_PAGE_FAULT_ADDR {
        use super::Field;
        pub const DUMMY_PAGE_ADDR: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_DUMMY_PAGE_FAULT_CNTL {
        use super::Field;
        pub const DUMMY_PAGE_ADDRESS_LOGICAL: Field = Field::new(0x2, 1);
        pub const DUMMY_PAGE_COMPARE_MASK: Field = Field::new(0xc, 2);
        pub const DUMMY_PAGE_FAULT_ENABLE: Field = Field::new(0x1, 0);
    }
    pub mod VM_FAULT_CLIENT_ID {
        use super::Field;
        pub const MEMORY_CLIENT: Field = Field::new(0x1ff, 0);
        pub const MEMORY_CLIENT_ID_MASK_MSB: Field = Field::new(0x80000, 19);
        pub const MEMORY_CLIENT_ID_MSB: Field = Field::new(0x40000, 18);
        pub const MEMORY_CLIENT_MASK: Field = Field::new(0x3fe00, 9);
    }
    pub mod VM_INVALIDATE_REQUEST {
        use super::Field;
        pub const INVALIDATE_DOMAIN_0: Field = Field::new(0x1, 0);
        pub const INVALIDATE_DOMAIN_1: Field = Field::new(0x2, 1);
        pub const INVALIDATE_DOMAIN_10: Field = Field::new(0x400, 10);
        pub const INVALIDATE_DOMAIN_11: Field = Field::new(0x800, 11);
        pub const INVALIDATE_DOMAIN_12: Field = Field::new(0x1000, 12);
        pub const INVALIDATE_DOMAIN_13: Field = Field::new(0x2000, 13);
        pub const INVALIDATE_DOMAIN_14: Field = Field::new(0x4000, 14);
        pub const INVALIDATE_DOMAIN_15: Field = Field::new(0x8000, 15);
        pub const INVALIDATE_DOMAIN_2: Field = Field::new(0x4, 2);
        pub const INVALIDATE_DOMAIN_3: Field = Field::new(0x8, 3);
        pub const INVALIDATE_DOMAIN_4: Field = Field::new(0x10, 4);
        pub const INVALIDATE_DOMAIN_5: Field = Field::new(0x20, 5);
        pub const INVALIDATE_DOMAIN_6: Field = Field::new(0x40, 6);
        pub const INVALIDATE_DOMAIN_7: Field = Field::new(0x80, 7);
        pub const INVALIDATE_DOMAIN_8: Field = Field::new(0x100, 8);
        pub const INVALIDATE_DOMAIN_9: Field = Field::new(0x200, 9);
    }
    pub mod VM_INVALIDATE_RESPONSE {
        use super::Field;
        pub const DOMAIN_INVALIDATED_0: Field = Field::new(0x1, 0);
        pub const DOMAIN_INVALIDATED_1: Field = Field::new(0x2, 1);
        pub const DOMAIN_INVALIDATED_10: Field = Field::new(0x400, 10);
        pub const DOMAIN_INVALIDATED_11: Field = Field::new(0x800, 11);
        pub const DOMAIN_INVALIDATED_12: Field = Field::new(0x1000, 12);
        pub const DOMAIN_INVALIDATED_13: Field = Field::new(0x2000, 13);
        pub const DOMAIN_INVALIDATED_14: Field = Field::new(0x4000, 14);
        pub const DOMAIN_INVALIDATED_15: Field = Field::new(0x8000, 15);
        pub const DOMAIN_INVALIDATED_2: Field = Field::new(0x4, 2);
        pub const DOMAIN_INVALIDATED_3: Field = Field::new(0x8, 3);
        pub const DOMAIN_INVALIDATED_4: Field = Field::new(0x10, 4);
        pub const DOMAIN_INVALIDATED_5: Field = Field::new(0x20, 5);
        pub const DOMAIN_INVALIDATED_6: Field = Field::new(0x40, 6);
        pub const DOMAIN_INVALIDATED_7: Field = Field::new(0x80, 7);
        pub const DOMAIN_INVALIDATED_8: Field = Field::new(0x100, 8);
        pub const DOMAIN_INVALIDATED_9: Field = Field::new(0x200, 9);
    }
    pub mod VM_L2_BANK_SELECT_MASKA {
        use super::Field;
        pub const BANK_SELECT_MASK: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_L2_BANK_SELECT_MASKB {
        use super::Field;
        pub const BANK_SELECT_MASK: Field = Field::new(0xff, 0);
    }
    pub mod VM_L2_BANK_SELECT_RESERVED_CID {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x100000, 20);
        pub const RESERVED_CACHE_INVALIDATION_MODE: Field = Field::new(0x1000000, 24);
        pub const RESERVED_CACHE_PRIVATE_INVALIDATION: Field = Field::new(0x2000000, 25);
        pub const RESERVED_READ_CLIENT_ID: Field = Field::new(0x1ff, 0);
        pub const RESERVED_WRITE_CLIENT_ID: Field = Field::new(0x7fc00, 10);
    }
    pub mod VM_L2_BANK_SELECT_RESERVED_CID2 {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x100000, 20);
        pub const RESERVED_CACHE_INVALIDATION_MODE: Field = Field::new(0x1000000, 24);
        pub const RESERVED_CACHE_PRIVATE_INVALIDATION: Field = Field::new(0x2000000, 25);
        pub const RESERVED_READ_CLIENT_ID: Field = Field::new(0x1ff, 0);
        pub const RESERVED_WRITE_CLIENT_ID: Field = Field::new(0x7fc00, 10);
    }
    pub mod VM_L2_CG {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x40000, 18);
        pub const MEM_LS_ENABLE: Field = Field::new(0x80000, 19);
        pub const OFFDLY: Field = Field::new(0xfc0, 6);
        pub const OVERRIDE: Field = Field::new(0x100000, 20);
    }
    pub mod VM_L2_CNTL {
        use super::Field;
        pub const CONTEXT1_IDENTITY_ACCESS_MODE: Field = Field::new(0x180000, 19);
        pub const EFFECTIVE_L2_QUEUE_SIZE: Field = Field::new(0x38000, 15);
        pub const ENABLE_DEFAULT_PAGE_OUT_TO_SYSTEM_MEMORY: Field = Field::new(0x800, 11);
        pub const ENABLE_L2_CACHE: Field = Field::new(0x1, 0);
        pub const ENABLE_L2_FRAGMENT_PROCESSING: Field = Field::new(0x2, 1);
        pub const ENABLE_L2_PDE0_CACHE_LRU_UPDATE_BY_WRITE: Field = Field::new(0x400, 10);
        pub const ENABLE_L2_PTE_CACHE_LRU_UPDATE_BY_WRITE: Field = Field::new(0x200, 9);
        pub const IDENTITY_MODE_FRAGMENT_SIZE: Field = Field::new(0x3e00000, 21);
        pub const L2_CACHE_4K_SWAP_TAG_INDEX_LSBS: Field = Field::new(0xc000000, 26);
        pub const L2_CACHE_BIGK_SWAP_TAG_INDEX_LSBS: Field = Field::new(0x70000000, 28);
        pub const L2_CACHE_PDE_ENDIAN_SWAP_MODE: Field = Field::new(0x30, 4);
        pub const L2_CACHE_PTE_ENDIAN_SWAP_MODE: Field = Field::new(0xc, 2);
        pub const L2_PDE0_CACHE_SPLIT_MODE: Field = Field::new(0x7000, 12);
        pub const L2_PDE0_CACHE_TAG_GENERATION_MODE: Field = Field::new(0x100, 8);
        pub const PDE_FAULT_CLASSIFICATION: Field = Field::new(0x40000, 18);
    }
    pub mod VM_L2_CNTL2 {
        use super::Field;
        pub const DISABLE_BIGK_CACHE_OPTIMIZATION: Field = Field::new(0x400000, 22);
        pub const DISABLE_INVALIDATE_PER_DOMAIN: Field = Field::new(0x200000, 21);
        pub const INVALIDATE_ALL_L1_TLBS: Field = Field::new(0x1, 0);
        pub const INVALIDATE_CACHE_MODE: Field = Field::new(0xc000000, 26);
        pub const INVALIDATE_L2_CACHE: Field = Field::new(0x2, 1);
        pub const L2_CACHE_BIGK_VMID_MODE: Field = Field::new(0x3800000, 23);
        pub const PDE_CACHE_EFFECTIVE_SIZE: Field = Field::new(0x70000000, 28);
    }
    pub mod VM_L2_CNTL3 {
        use super::Field;
        pub const BANK_SELECT: Field = Field::new(0x3f, 0);
        pub const L2_CACHE_4K_ASSOCIATIVITY: Field = Field::new(0x80000000, 31);
        pub const L2_CACHE_4K_EFFECTIVE_SIZE: Field = Field::new(0xe00000, 21);
        pub const L2_CACHE_4K_FORCE_MISS: Field = Field::new(0x10000000, 28);
        pub const L2_CACHE_BIGK_ASSOCIATIVITY: Field = Field::new(0x100000, 20);
        pub const L2_CACHE_BIGK_EFFECTIVE_SIZE: Field = Field::new(0xf000000, 24);
        pub const L2_CACHE_BIGK_FORCE_MISS: Field = Field::new(0x20000000, 29);
        pub const L2_CACHE_BIGK_FRAGMENT_SIZE: Field = Field::new(0xf8000, 15);
        pub const L2_CACHE_UPDATE_MODE: Field = Field::new(0xc0, 6);
        pub const L2_CACHE_UPDATE_WILDCARD_REFERENCE_VALUE: Field = Field::new(0x1f00, 8);
        pub const PDE_CACHE_FORCE_MISS: Field = Field::new(0x40000000, 30);
    }
    pub mod VM_L2_CNTL4 {
        use super::Field;
        pub const L2_CACHE_4K_LRU_ADDR_MATCHING: Field = Field::new(0x40000, 18);
        pub const L2_CACHE_4K_PARTITION_COUNT: Field = Field::new(0x3f, 0);
        pub const VMC_TAP_CONTEXT0_PDE_REQUEST_PHYSICAL: Field = Field::new(0x40, 6);
        pub const VMC_TAP_CONTEXT0_PDE_REQUEST_SHARED: Field = Field::new(0x80, 7);
        pub const VMC_TAP_CONTEXT0_PDE_REQUEST_SNOOP: Field = Field::new(0x100, 8);
        pub const VMC_TAP_CONTEXT0_PTE_REQUEST_PHYSICAL: Field = Field::new(0x200, 9);
        pub const VMC_TAP_CONTEXT0_PTE_REQUEST_SHARED: Field = Field::new(0x400, 10);
        pub const VMC_TAP_CONTEXT0_PTE_REQUEST_SNOOP: Field = Field::new(0x800, 11);
        pub const VMC_TAP_CONTEXT1_PDE_REQUEST_PHYSICAL: Field = Field::new(0x1000, 12);
        pub const VMC_TAP_CONTEXT1_PDE_REQUEST_SHARED: Field = Field::new(0x2000, 13);
        pub const VMC_TAP_CONTEXT1_PDE_REQUEST_SNOOP: Field = Field::new(0x4000, 14);
        pub const VMC_TAP_CONTEXT1_PTE_REQUEST_PHYSICAL: Field = Field::new(0x8000, 15);
        pub const VMC_TAP_CONTEXT1_PTE_REQUEST_SHARED: Field = Field::new(0x10000, 16);
        pub const VMC_TAP_CONTEXT1_PTE_REQUEST_SNOOP: Field = Field::new(0x20000, 17);
    }
    pub mod VM_L2_CONTEXT1_IDENTITY_APERTURE_HIGH_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_L2_CONTEXT1_IDENTITY_APERTURE_LOW_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_L2_CONTEXT_IDENTITY_PHYSICAL_OFFSET {
        use super::Field;
        pub const PHYSICAL_PAGE_OFFSET: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_L2_STATUS {
        use super::Field;
        pub const CONTEXT_DOMAIN_BUSY: Field = Field::new(0x1fffe, 1);
        pub const L2_BUSY: Field = Field::new(0x1, 0);
    }
    pub mod VM_PRT_APERTURE0_HIGH_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_PRT_APERTURE0_LOW_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_PRT_APERTURE1_HIGH_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_PRT_APERTURE1_LOW_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_PRT_APERTURE2_HIGH_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_PRT_APERTURE2_LOW_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_PRT_APERTURE3_HIGH_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_PRT_APERTURE3_LOW_ADDR {
        use super::Field;
        pub const LOGICAL_PAGE_NUMBER: Field = Field::new(0xfffffff, 0);
    }
    pub mod VM_PRT_CNTL {
        use super::Field;
        pub const CB_DISABLE_READ_FAULT_ON_UNMAPPED_ACCESS: Field = Field::new(0x1, 0);
        pub const CB_DISABLE_WRITE_FAULT_ON_UNMAPPED_ACCESS: Field = Field::new(0x10, 4);
        pub const L1_TLB_STORE_INVALID_ENTRIES: Field = Field::new(0x8, 3);
        pub const L2_CACHE_STORE_INVALID_ENTRIES: Field = Field::new(0x4, 2);
        pub const MASK_PDE0_FAULT: Field = Field::new(0x40, 6);
        pub const TC_DISABLE_READ_FAULT_ON_UNMAPPED_ACCESS: Field = Field::new(0x2, 1);
        pub const TC_DISABLE_WRITE_FAULT_ON_UNMAPPED_ACCESS: Field = Field::new(0x20, 5);
    }
}
