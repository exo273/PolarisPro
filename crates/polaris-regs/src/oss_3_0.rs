// @generated por regs-gen; no editar a mano.
// Fuente: linux 0810bd27d7bb, drivers/gpu/drm/amd/include/asic_reg/oss/oss_3_0_{d,sh_mask}.h
// Aviso de la fuente original (MIT), que debe acompañar a este archivo:
//
//
// OSS_3_0 Register documentation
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

//! Registros de `oss_3_0`: offsets, índices y campos.
#![allow(non_upper_case_globals, non_snake_case, clippy::all)]

use crate::Field;

/// Offsets MMIO en dwords (`mm*` en Linux).
pub mod mm {
    pub const CC_DRM_ID_STRAPS: u32 = 0x1559;
    pub const CC_SYS_RB_BACKEND_DISABLE: u32 = 0x3a0;
    pub const CC_SYS_RB_REDUNDANCY: u32 = 0x39f;
    pub const CGTT_DRM_CLK_CTRL0: u32 = 0x1579;
    pub const CP_CONFIG: u32 = 0xf96;
    pub const DC_TEST_DEBUG_DATA: u32 = 0x157d;
    pub const DC_TEST_DEBUG_INDEX: u32 = 0x157c;
    pub const GC_USER_SYS_RB_BACKEND_DISABLE: u32 = 0x3a1;
    pub const HDP_ADDR_CONFIG: u32 = 0xbd2;
    pub const HDP_DEBUG0: u32 = 0xbcc;
    pub const HDP_DEBUG1: u32 = 0xbcd;
    pub const HDP_HOST_PATH_CNTL: u32 = 0xb00;
    pub const HDP_LAST_SURFACE_HIT: u32 = 0xbce;
    pub const HDP_MEMIO_ADDR: u32 = 0xbf7;
    pub const HDP_MEMIO_CNTL: u32 = 0xbf6;
    pub const HDP_MEMIO_RD_DATA: u32 = 0xbfa;
    pub const HDP_MEMIO_STATUS: u32 = 0xbf8;
    pub const HDP_MEMIO_WR_DATA: u32 = 0xbf9;
    pub const HDP_MEM_POWER_LS: u32 = 0xbd4;
    pub const HDP_MISC_CNTL: u32 = 0xbd3;
    pub const HDP_NONSURFACE_BASE: u32 = 0xb01;
    pub const HDP_NONSURFACE_INFO: u32 = 0xb02;
    pub const HDP_NONSURFACE_PREFETCH: u32 = 0xbd5;
    pub const HDP_NONSURFACE_SIZE: u32 = 0xb03;
    pub const HDP_NONSURF_FLAGS: u32 = 0xbc9;
    pub const HDP_NONSURF_FLAGS_CLR: u32 = 0xbca;
    pub const HDP_OUTSTANDING_REQ: u32 = 0xbd1;
    pub const HDP_SC_MULTI_CHIP_CNTL: u32 = 0xbd0;
    pub const HDP_SW_SEMAPHORE: u32 = 0xbcb;
    pub const HDP_TILING_CONFIG: u32 = 0xbcf;
    pub const HDP_VF_ENABLE: u32 = 0xbfb;
    pub const HDP_XDP_BARS_ADDR_39_36: u32 = 0xc44;
    pub const HDP_XDP_BUSY_STS: u32 = 0xc3e;
    pub const HDP_XDP_CGTT_BLK_CTRL: u32 = 0xc33;
    pub const HDP_XDP_CHKN: u32 = 0xc40;
    pub const HDP_XDP_D2H_BAR_UPDATE: u32 = 0xc02;
    pub const HDP_XDP_D2H_FLUSH: u32 = 0xc01;
    pub const HDP_XDP_D2H_RSVD_10: u32 = 0xc0a;
    pub const HDP_XDP_D2H_RSVD_11: u32 = 0xc0b;
    pub const HDP_XDP_D2H_RSVD_12: u32 = 0xc0c;
    pub const HDP_XDP_D2H_RSVD_13: u32 = 0xc0d;
    pub const HDP_XDP_D2H_RSVD_14: u32 = 0xc0e;
    pub const HDP_XDP_D2H_RSVD_15: u32 = 0xc0f;
    pub const HDP_XDP_D2H_RSVD_16: u32 = 0xc10;
    pub const HDP_XDP_D2H_RSVD_17: u32 = 0xc11;
    pub const HDP_XDP_D2H_RSVD_18: u32 = 0xc12;
    pub const HDP_XDP_D2H_RSVD_19: u32 = 0xc13;
    pub const HDP_XDP_D2H_RSVD_20: u32 = 0xc14;
    pub const HDP_XDP_D2H_RSVD_21: u32 = 0xc15;
    pub const HDP_XDP_D2H_RSVD_22: u32 = 0xc16;
    pub const HDP_XDP_D2H_RSVD_23: u32 = 0xc17;
    pub const HDP_XDP_D2H_RSVD_24: u32 = 0xc18;
    pub const HDP_XDP_D2H_RSVD_25: u32 = 0xc19;
    pub const HDP_XDP_D2H_RSVD_26: u32 = 0xc1a;
    pub const HDP_XDP_D2H_RSVD_27: u32 = 0xc1b;
    pub const HDP_XDP_D2H_RSVD_28: u32 = 0xc1c;
    pub const HDP_XDP_D2H_RSVD_29: u32 = 0xc1d;
    pub const HDP_XDP_D2H_RSVD_3: u32 = 0xc03;
    pub const HDP_XDP_D2H_RSVD_30: u32 = 0xc1e;
    pub const HDP_XDP_D2H_RSVD_31: u32 = 0xc1f;
    pub const HDP_XDP_D2H_RSVD_32: u32 = 0xc20;
    pub const HDP_XDP_D2H_RSVD_33: u32 = 0xc21;
    pub const HDP_XDP_D2H_RSVD_34: u32 = 0xc22;
    pub const HDP_XDP_D2H_RSVD_4: u32 = 0xc04;
    pub const HDP_XDP_D2H_RSVD_5: u32 = 0xc05;
    pub const HDP_XDP_D2H_RSVD_6: u32 = 0xc06;
    pub const HDP_XDP_D2H_RSVD_7: u32 = 0xc07;
    pub const HDP_XDP_D2H_RSVD_8: u32 = 0xc08;
    pub const HDP_XDP_D2H_RSVD_9: u32 = 0xc09;
    pub const HDP_XDP_DBG_ADDR: u32 = 0xc41;
    pub const HDP_XDP_DBG_DATA: u32 = 0xc42;
    pub const HDP_XDP_DBG_MASK: u32 = 0xc43;
    pub const HDP_XDP_DIRECT2HDP_FIRST: u32 = 0xc00;
    pub const HDP_XDP_DIRECT2HDP_LAST: u32 = 0xc23;
    pub const HDP_XDP_FLUSH_ARMED_STS: u32 = 0xc3c;
    pub const HDP_XDP_FLUSH_CNTR0_STS: u32 = 0xc3d;
    pub const HDP_XDP_HDP_IPH_CFG: u32 = 0xc31;
    pub const HDP_XDP_HDP_MBX_MC_CFG: u32 = 0xc2d;
    pub const HDP_XDP_HDP_MC_CFG: u32 = 0xc2e;
    pub const HDP_XDP_HST_CFG: u32 = 0xc2f;
    pub const HDP_XDP_P2P_BAR0: u32 = 0xc34;
    pub const HDP_XDP_P2P_BAR1: u32 = 0xc35;
    pub const HDP_XDP_P2P_BAR2: u32 = 0xc36;
    pub const HDP_XDP_P2P_BAR3: u32 = 0xc37;
    pub const HDP_XDP_P2P_BAR4: u32 = 0xc38;
    pub const HDP_XDP_P2P_BAR5: u32 = 0xc39;
    pub const HDP_XDP_P2P_BAR6: u32 = 0xc3a;
    pub const HDP_XDP_P2P_BAR7: u32 = 0xc3b;
    pub const HDP_XDP_P2P_BAR_CFG: u32 = 0xc24;
    pub const HDP_XDP_P2P_MBX_ADDR0: u32 = 0xc26;
    pub const HDP_XDP_P2P_MBX_ADDR1: u32 = 0xc27;
    pub const HDP_XDP_P2P_MBX_ADDR2: u32 = 0xc28;
    pub const HDP_XDP_P2P_MBX_ADDR3: u32 = 0xc29;
    pub const HDP_XDP_P2P_MBX_ADDR4: u32 = 0xc2a;
    pub const HDP_XDP_P2P_MBX_ADDR5: u32 = 0xc2b;
    pub const HDP_XDP_P2P_MBX_ADDR6: u32 = 0xc2c;
    pub const HDP_XDP_P2P_MBX_OFFSET: u32 = 0xc25;
    pub const HDP_XDP_SID_CFG: u32 = 0xc30;
    pub const HDP_XDP_SRBM_CFG: u32 = 0xc32;
    pub const HDP_XDP_STICKY: u32 = 0xc3f;
    pub const IH_ACTIVE_FCN_ID: u32 = 0xe43;
    pub const IH_CLIENT_MAY_SEND_INCOMPLETE_INT: u32 = 0xe4b;
    pub const IH_CNTL: u32 = 0xe36;
    pub const IH_DEBUG: u32 = 0xe3c;
    pub const IH_DOORBELL_RPTR: u32 = 0xe42;
    pub const IH_DSM_MATCH_DATA_CONTROL: u32 = 0xe41;
    pub const IH_DSM_MATCH_FIELD_CONTROL: u32 = 0xe40;
    pub const IH_DSM_MATCH_VALUE_BIT_31_0: u32 = 0xe3d;
    pub const IH_DSM_MATCH_VALUE_BIT_63_32: u32 = 0xe3e;
    pub const IH_DSM_MATCH_VALUE_BIT_95_64: u32 = 0xe3f;
    pub const IH_LEVEL_INTR_MASK: u32 = 0xe49;
    pub const IH_LEVEL_STATUS: u32 = 0xe37;
    pub const IH_PERFCOUNTER0_RESULT: u32 = 0xe3a;
    pub const IH_PERFCOUNTER1_RESULT: u32 = 0xe3b;
    pub const IH_PERFMON_CNTL: u32 = 0xe39;
    pub const IH_RB_BASE: u32 = 0xe31;
    pub const IH_RB_CNTL: u32 = 0xe30;
    pub const IH_RB_RPTR: u32 = 0xe32;
    pub const IH_RB_WPTR: u32 = 0xe33;
    pub const IH_RB_WPTR_ADDR_HI: u32 = 0xe34;
    pub const IH_RB_WPTR_ADDR_LO: u32 = 0xe35;
    pub const IH_RESET_INCOMPLETE_INT_CNTL: u32 = 0xe4a;
    pub const IH_STATUS: u32 = 0xe38;
    pub const IH_VERSION: u32 = 0xe48;
    pub const IH_VF_ENABLE: u32 = 0xe45;
    pub const IH_VF_RB_BIF_STATUS: u32 = 0xe47;
    pub const IH_VF_RB_STATUS: u32 = 0xe44;
    pub const IH_VIRT_RESET_REQ: u32 = 0xe46;
    pub const IH_VMID_0_LUT: u32 = 0xe00;
    pub const IH_VMID_10_LUT: u32 = 0xe0a;
    pub const IH_VMID_11_LUT: u32 = 0xe0b;
    pub const IH_VMID_12_LUT: u32 = 0xe0c;
    pub const IH_VMID_13_LUT: u32 = 0xe0d;
    pub const IH_VMID_14_LUT: u32 = 0xe0e;
    pub const IH_VMID_15_LUT: u32 = 0xe0f;
    pub const IH_VMID_1_LUT: u32 = 0xe01;
    pub const IH_VMID_2_LUT: u32 = 0xe02;
    pub const IH_VMID_3_LUT: u32 = 0xe03;
    pub const IH_VMID_4_LUT: u32 = 0xe04;
    pub const IH_VMID_5_LUT: u32 = 0xe05;
    pub const IH_VMID_6_LUT: u32 = 0xe06;
    pub const IH_VMID_7_LUT: u32 = 0xe07;
    pub const IH_VMID_8_LUT: u32 = 0xe08;
    pub const IH_VMID_9_LUT: u32 = 0xe09;
    pub const SDMA0_ACTIVE_FCN_ID: u32 = 0x3424;
    pub const SDMA0_ATOMIC_CNTL: u32 = 0x3428;
    pub const SDMA0_ATOMIC_PREOP_HI: u32 = 0x342a;
    pub const SDMA0_ATOMIC_PREOP_LO: u32 = 0x3429;
    pub const SDMA0_BA_THRESHOLD: u32 = 0x341b;
    pub const SDMA0_CHICKEN_BITS: u32 = 0x3405;
    pub const SDMA0_CLK_CTRL: u32 = 0x3403;
    pub const SDMA0_CNTL: u32 = 0x3404;
    pub const SDMA0_CONTEXT_REG_TYPE0: u32 = 0x3478;
    pub const SDMA0_CONTEXT_REG_TYPE1: u32 = 0x3479;
    pub const SDMA0_CONTEXT_REG_TYPE2: u32 = 0x347a;
    pub const SDMA0_EDC_CONFIG: u32 = 0x341a;
    pub const SDMA0_F32_CNTL: u32 = 0x3412;
    pub const SDMA0_FREEZE: u32 = 0x3413;
    pub const SDMA0_GFX_APE1_CNTL: u32 = 0x34a8;
    pub const SDMA0_GFX_CONTEXT_CNTL: u32 = 0x3493;
    pub const SDMA0_GFX_CONTEXT_STATUS: u32 = 0x3491;
    pub const SDMA0_GFX_CSA_ADDR_HI: u32 = 0x34ad;
    pub const SDMA0_GFX_CSA_ADDR_LO: u32 = 0x34ac;
    pub const SDMA0_GFX_DOORBELL: u32 = 0x3492;
    pub const SDMA0_GFX_DOORBELL_LOG: u32 = 0x34a9;
    pub const SDMA0_GFX_DUMMY_REG: u32 = 0x34b1;
    pub const SDMA0_GFX_IB_BASE_HI: u32 = 0x348e;
    pub const SDMA0_GFX_IB_BASE_LO: u32 = 0x348d;
    pub const SDMA0_GFX_IB_CNTL: u32 = 0x348a;
    pub const SDMA0_GFX_IB_OFFSET: u32 = 0x348c;
    pub const SDMA0_GFX_IB_RPTR: u32 = 0x348b;
    pub const SDMA0_GFX_IB_SIZE: u32 = 0x348f;
    pub const SDMA0_GFX_IB_SUB_REMAIN: u32 = 0x34af;
    pub const SDMA0_GFX_MIDCMD_CNTL: u32 = 0x34c7;
    pub const SDMA0_GFX_MIDCMD_DATA0: u32 = 0x34c1;
    pub const SDMA0_GFX_MIDCMD_DATA1: u32 = 0x34c2;
    pub const SDMA0_GFX_MIDCMD_DATA2: u32 = 0x34c3;
    pub const SDMA0_GFX_MIDCMD_DATA3: u32 = 0x34c4;
    pub const SDMA0_GFX_MIDCMD_DATA4: u32 = 0x34c5;
    pub const SDMA0_GFX_MIDCMD_DATA5: u32 = 0x34c6;
    pub const SDMA0_GFX_PREEMPT: u32 = 0x34b0;
    pub const SDMA0_GFX_RB_BASE: u32 = 0x3481;
    pub const SDMA0_GFX_RB_BASE_HI: u32 = 0x3482;
    pub const SDMA0_GFX_RB_CNTL: u32 = 0x3480;
    pub const SDMA0_GFX_RB_RPTR: u32 = 0x3483;
    pub const SDMA0_GFX_RB_RPTR_ADDR_HI: u32 = 0x3488;
    pub const SDMA0_GFX_RB_RPTR_ADDR_LO: u32 = 0x3489;
    pub const SDMA0_GFX_RB_WPTR: u32 = 0x3484;
    pub const SDMA0_GFX_RB_WPTR_POLL_ADDR_HI: u32 = 0x3486;
    pub const SDMA0_GFX_RB_WPTR_POLL_ADDR_LO: u32 = 0x3487;
    pub const SDMA0_GFX_RB_WPTR_POLL_CNTL: u32 = 0x3485;
    pub const SDMA0_GFX_SKIP_CNTL: u32 = 0x3490;
    pub const SDMA0_GFX_VIRTUAL_ADDR: u32 = 0x34a7;
    pub const SDMA0_GFX_WATERMARK: u32 = 0x34aa;
    pub const SDMA0_HASH: u32 = 0x3407;
    pub const SDMA0_IB_OFFSET_FETCH: u32 = 0x340b;
    pub const SDMA0_ID: u32 = 0x341c;
    pub const SDMA0_PERFCOUNTER0_RESULT: u32 = 0x9001;
    pub const SDMA0_PERFCOUNTER1_RESULT: u32 = 0x9002;
    pub const SDMA0_PERFMON_CNTL: u32 = 0x9000;
    pub const SDMA0_PERF_REG_TYPE0: u32 = 0x3477;
    pub const SDMA0_PHASE0_QUANTUM: u32 = 0x3414;
    pub const SDMA0_PHASE1_QUANTUM: u32 = 0x3415;
    pub const SDMA0_POWER_CNTL: u32 = 0x3402;
    pub const SDMA0_POWER_CNTL_IDLE: u32 = 0x342c;
    pub const SDMA0_PROGRAM: u32 = 0x340c;
    pub const SDMA0_PUB_REG_TYPE0: u32 = 0x347c;
    pub const SDMA0_PUB_REG_TYPE1: u32 = 0x347d;
    pub const SDMA0_RB_RPTR_FETCH: u32 = 0x340a;
    pub const SDMA0_RD_BURST_CNTL: u32 = 0x340f;
    pub const SDMA0_RLC0_APE1_CNTL: u32 = 0x3528;
    pub const SDMA0_RLC0_CONTEXT_STATUS: u32 = 0x3511;
    pub const SDMA0_RLC0_CSA_ADDR_HI: u32 = 0x352d;
    pub const SDMA0_RLC0_CSA_ADDR_LO: u32 = 0x352c;
    pub const SDMA0_RLC0_DOORBELL: u32 = 0x3512;
    pub const SDMA0_RLC0_DOORBELL_LOG: u32 = 0x3529;
    pub const SDMA0_RLC0_DUMMY_REG: u32 = 0x3531;
    pub const SDMA0_RLC0_IB_BASE_HI: u32 = 0x350e;
    pub const SDMA0_RLC0_IB_BASE_LO: u32 = 0x350d;
    pub const SDMA0_RLC0_IB_CNTL: u32 = 0x350a;
    pub const SDMA0_RLC0_IB_OFFSET: u32 = 0x350c;
    pub const SDMA0_RLC0_IB_RPTR: u32 = 0x350b;
    pub const SDMA0_RLC0_IB_SIZE: u32 = 0x350f;
    pub const SDMA0_RLC0_IB_SUB_REMAIN: u32 = 0x352f;
    pub const SDMA0_RLC0_MIDCMD_CNTL: u32 = 0x3547;
    pub const SDMA0_RLC0_MIDCMD_DATA0: u32 = 0x3541;
    pub const SDMA0_RLC0_MIDCMD_DATA1: u32 = 0x3542;
    pub const SDMA0_RLC0_MIDCMD_DATA2: u32 = 0x3543;
    pub const SDMA0_RLC0_MIDCMD_DATA3: u32 = 0x3544;
    pub const SDMA0_RLC0_MIDCMD_DATA4: u32 = 0x3545;
    pub const SDMA0_RLC0_MIDCMD_DATA5: u32 = 0x3546;
    pub const SDMA0_RLC0_PREEMPT: u32 = 0x3530;
    pub const SDMA0_RLC0_RB_BASE: u32 = 0x3501;
    pub const SDMA0_RLC0_RB_BASE_HI: u32 = 0x3502;
    pub const SDMA0_RLC0_RB_CNTL: u32 = 0x3500;
    pub const SDMA0_RLC0_RB_RPTR: u32 = 0x3503;
    pub const SDMA0_RLC0_RB_RPTR_ADDR_HI: u32 = 0x3508;
    pub const SDMA0_RLC0_RB_RPTR_ADDR_LO: u32 = 0x3509;
    pub const SDMA0_RLC0_RB_WPTR: u32 = 0x3504;
    pub const SDMA0_RLC0_RB_WPTR_POLL_ADDR_HI: u32 = 0x3506;
    pub const SDMA0_RLC0_RB_WPTR_POLL_ADDR_LO: u32 = 0x3507;
    pub const SDMA0_RLC0_RB_WPTR_POLL_CNTL: u32 = 0x3505;
    pub const SDMA0_RLC0_SKIP_CNTL: u32 = 0x3510;
    pub const SDMA0_RLC0_VIRTUAL_ADDR: u32 = 0x3527;
    pub const SDMA0_RLC0_WATERMARK: u32 = 0x352a;
    pub const SDMA0_RLC1_APE1_CNTL: u32 = 0x35a8;
    pub const SDMA0_RLC1_CONTEXT_STATUS: u32 = 0x3591;
    pub const SDMA0_RLC1_CSA_ADDR_HI: u32 = 0x35ad;
    pub const SDMA0_RLC1_CSA_ADDR_LO: u32 = 0x35ac;
    pub const SDMA0_RLC1_DOORBELL: u32 = 0x3592;
    pub const SDMA0_RLC1_DOORBELL_LOG: u32 = 0x35a9;
    pub const SDMA0_RLC1_DUMMY_REG: u32 = 0x35b1;
    pub const SDMA0_RLC1_IB_BASE_HI: u32 = 0x358e;
    pub const SDMA0_RLC1_IB_BASE_LO: u32 = 0x358d;
    pub const SDMA0_RLC1_IB_CNTL: u32 = 0x358a;
    pub const SDMA0_RLC1_IB_OFFSET: u32 = 0x358c;
    pub const SDMA0_RLC1_IB_RPTR: u32 = 0x358b;
    pub const SDMA0_RLC1_IB_SIZE: u32 = 0x358f;
    pub const SDMA0_RLC1_IB_SUB_REMAIN: u32 = 0x35af;
    pub const SDMA0_RLC1_MIDCMD_CNTL: u32 = 0x35c7;
    pub const SDMA0_RLC1_MIDCMD_DATA0: u32 = 0x35c1;
    pub const SDMA0_RLC1_MIDCMD_DATA1: u32 = 0x35c2;
    pub const SDMA0_RLC1_MIDCMD_DATA2: u32 = 0x35c3;
    pub const SDMA0_RLC1_MIDCMD_DATA3: u32 = 0x35c4;
    pub const SDMA0_RLC1_MIDCMD_DATA4: u32 = 0x35c5;
    pub const SDMA0_RLC1_MIDCMD_DATA5: u32 = 0x35c6;
    pub const SDMA0_RLC1_PREEMPT: u32 = 0x35b0;
    pub const SDMA0_RLC1_RB_BASE: u32 = 0x3581;
    pub const SDMA0_RLC1_RB_BASE_HI: u32 = 0x3582;
    pub const SDMA0_RLC1_RB_CNTL: u32 = 0x3580;
    pub const SDMA0_RLC1_RB_RPTR: u32 = 0x3583;
    pub const SDMA0_RLC1_RB_RPTR_ADDR_HI: u32 = 0x3588;
    pub const SDMA0_RLC1_RB_RPTR_ADDR_LO: u32 = 0x3589;
    pub const SDMA0_RLC1_RB_WPTR: u32 = 0x3584;
    pub const SDMA0_RLC1_RB_WPTR_POLL_ADDR_HI: u32 = 0x3586;
    pub const SDMA0_RLC1_RB_WPTR_POLL_ADDR_LO: u32 = 0x3587;
    pub const SDMA0_RLC1_RB_WPTR_POLL_CNTL: u32 = 0x3585;
    pub const SDMA0_RLC1_SKIP_CNTL: u32 = 0x3590;
    pub const SDMA0_RLC1_VIRTUAL_ADDR: u32 = 0x35a7;
    pub const SDMA0_RLC1_WATERMARK: u32 = 0x35aa;
    pub const SDMA0_SEM_WAIT_FAIL_TIMER_CNTL: u32 = 0x3409;
    pub const SDMA0_STATUS1_REG: u32 = 0x340e;
    pub const SDMA0_STATUS2_REG: u32 = 0x3423;
    pub const SDMA0_STATUS_REG: u32 = 0x340d;
    pub const SDMA0_TILING_CONFIG: u32 = 0x3406;
    pub const SDMA0_UCODE_ADDR: u32 = 0x3400;
    pub const SDMA0_UCODE_DATA: u32 = 0x3401;
    pub const SDMA0_VERSION: u32 = 0x341d;
    pub const SDMA0_VF_ENABLE: u32 = 0x3427;
    pub const SDMA0_VIRT_RESET_REQ: u32 = 0x3426;
    pub const SDMA0_VM_CNTL: u32 = 0x3420;
    pub const SDMA0_VM_CTX_CNTL: u32 = 0x3425;
    pub const SDMA0_VM_CTX_HI: u32 = 0x3422;
    pub const SDMA0_VM_CTX_LO: u32 = 0x3421;
    pub const SDMA1_ACTIVE_FCN_ID: u32 = 0x3624;
    pub const SDMA1_ATOMIC_CNTL: u32 = 0x3628;
    pub const SDMA1_ATOMIC_PREOP_HI: u32 = 0x362a;
    pub const SDMA1_ATOMIC_PREOP_LO: u32 = 0x3629;
    pub const SDMA1_BA_THRESHOLD: u32 = 0x361b;
    pub const SDMA1_CHICKEN_BITS: u32 = 0x3605;
    pub const SDMA1_CLK_CTRL: u32 = 0x3603;
    pub const SDMA1_CNTL: u32 = 0x3604;
    pub const SDMA1_CONFIG: u32 = 0xf92;
    pub const SDMA1_CONTEXT_REG_TYPE0: u32 = 0x3678;
    pub const SDMA1_CONTEXT_REG_TYPE1: u32 = 0x3679;
    pub const SDMA1_CONTEXT_REG_TYPE2: u32 = 0x367a;
    pub const SDMA1_EDC_CONFIG: u32 = 0x361a;
    pub const SDMA1_F32_CNTL: u32 = 0x3612;
    pub const SDMA1_FREEZE: u32 = 0x3613;
    pub const SDMA1_GFX_APE1_CNTL: u32 = 0x36a8;
    pub const SDMA1_GFX_CONTEXT_CNTL: u32 = 0x3693;
    pub const SDMA1_GFX_CONTEXT_STATUS: u32 = 0x3691;
    pub const SDMA1_GFX_CSA_ADDR_HI: u32 = 0x36ad;
    pub const SDMA1_GFX_CSA_ADDR_LO: u32 = 0x36ac;
    pub const SDMA1_GFX_DOORBELL: u32 = 0x3692;
    pub const SDMA1_GFX_DOORBELL_LOG: u32 = 0x36a9;
    pub const SDMA1_GFX_DUMMY_REG: u32 = 0x36b1;
    pub const SDMA1_GFX_IB_BASE_HI: u32 = 0x368e;
    pub const SDMA1_GFX_IB_BASE_LO: u32 = 0x368d;
    pub const SDMA1_GFX_IB_CNTL: u32 = 0x368a;
    pub const SDMA1_GFX_IB_OFFSET: u32 = 0x368c;
    pub const SDMA1_GFX_IB_RPTR: u32 = 0x368b;
    pub const SDMA1_GFX_IB_SIZE: u32 = 0x368f;
    pub const SDMA1_GFX_IB_SUB_REMAIN: u32 = 0x36af;
    pub const SDMA1_GFX_MIDCMD_CNTL: u32 = 0x36c7;
    pub const SDMA1_GFX_MIDCMD_DATA0: u32 = 0x36c1;
    pub const SDMA1_GFX_MIDCMD_DATA1: u32 = 0x36c2;
    pub const SDMA1_GFX_MIDCMD_DATA2: u32 = 0x36c3;
    pub const SDMA1_GFX_MIDCMD_DATA3: u32 = 0x36c4;
    pub const SDMA1_GFX_MIDCMD_DATA4: u32 = 0x36c5;
    pub const SDMA1_GFX_MIDCMD_DATA5: u32 = 0x36c6;
    pub const SDMA1_GFX_PREEMPT: u32 = 0x36b0;
    pub const SDMA1_GFX_RB_BASE: u32 = 0x3681;
    pub const SDMA1_GFX_RB_BASE_HI: u32 = 0x3682;
    pub const SDMA1_GFX_RB_CNTL: u32 = 0x3680;
    pub const SDMA1_GFX_RB_RPTR: u32 = 0x3683;
    pub const SDMA1_GFX_RB_RPTR_ADDR_HI: u32 = 0x3688;
    pub const SDMA1_GFX_RB_RPTR_ADDR_LO: u32 = 0x3689;
    pub const SDMA1_GFX_RB_WPTR: u32 = 0x3684;
    pub const SDMA1_GFX_RB_WPTR_POLL_ADDR_HI: u32 = 0x3686;
    pub const SDMA1_GFX_RB_WPTR_POLL_ADDR_LO: u32 = 0x3687;
    pub const SDMA1_GFX_RB_WPTR_POLL_CNTL: u32 = 0x3685;
    pub const SDMA1_GFX_SKIP_CNTL: u32 = 0x3690;
    pub const SDMA1_GFX_VIRTUAL_ADDR: u32 = 0x36a7;
    pub const SDMA1_GFX_WATERMARK: u32 = 0x36aa;
    pub const SDMA1_HASH: u32 = 0x3607;
    pub const SDMA1_IB_OFFSET_FETCH: u32 = 0x360b;
    pub const SDMA1_ID: u32 = 0x361c;
    pub const SDMA1_PERFCOUNTER0_RESULT: u32 = 0x9011;
    pub const SDMA1_PERFCOUNTER1_RESULT: u32 = 0x9012;
    pub const SDMA1_PERFMON_CNTL: u32 = 0x9010;
    pub const SDMA1_PERF_REG_TYPE0: u32 = 0x3677;
    pub const SDMA1_PHASE0_QUANTUM: u32 = 0x3614;
    pub const SDMA1_PHASE1_QUANTUM: u32 = 0x3615;
    pub const SDMA1_POWER_CNTL: u32 = 0x3602;
    pub const SDMA1_POWER_CNTL_IDLE: u32 = 0x362c;
    pub const SDMA1_PROGRAM: u32 = 0x360c;
    pub const SDMA1_PUB_REG_TYPE0: u32 = 0x367c;
    pub const SDMA1_PUB_REG_TYPE1: u32 = 0x367d;
    pub const SDMA1_RB_RPTR_FETCH: u32 = 0x360a;
    pub const SDMA1_RD_BURST_CNTL: u32 = 0x360f;
    pub const SDMA1_RLC0_APE1_CNTL: u32 = 0x3728;
    pub const SDMA1_RLC0_CONTEXT_STATUS: u32 = 0x3711;
    pub const SDMA1_RLC0_CSA_ADDR_HI: u32 = 0x372d;
    pub const SDMA1_RLC0_CSA_ADDR_LO: u32 = 0x372c;
    pub const SDMA1_RLC0_DOORBELL: u32 = 0x3712;
    pub const SDMA1_RLC0_DOORBELL_LOG: u32 = 0x3729;
    pub const SDMA1_RLC0_DUMMY_REG: u32 = 0x3731;
    pub const SDMA1_RLC0_IB_BASE_HI: u32 = 0x370e;
    pub const SDMA1_RLC0_IB_BASE_LO: u32 = 0x370d;
    pub const SDMA1_RLC0_IB_CNTL: u32 = 0x370a;
    pub const SDMA1_RLC0_IB_OFFSET: u32 = 0x370c;
    pub const SDMA1_RLC0_IB_RPTR: u32 = 0x370b;
    pub const SDMA1_RLC0_IB_SIZE: u32 = 0x370f;
    pub const SDMA1_RLC0_IB_SUB_REMAIN: u32 = 0x372f;
    pub const SDMA1_RLC0_MIDCMD_CNTL: u32 = 0x3747;
    pub const SDMA1_RLC0_MIDCMD_DATA0: u32 = 0x3741;
    pub const SDMA1_RLC0_MIDCMD_DATA1: u32 = 0x3742;
    pub const SDMA1_RLC0_MIDCMD_DATA2: u32 = 0x3743;
    pub const SDMA1_RLC0_MIDCMD_DATA3: u32 = 0x3744;
    pub const SDMA1_RLC0_MIDCMD_DATA4: u32 = 0x3745;
    pub const SDMA1_RLC0_MIDCMD_DATA5: u32 = 0x3746;
    pub const SDMA1_RLC0_PREEMPT: u32 = 0x3730;
    pub const SDMA1_RLC0_RB_BASE: u32 = 0x3701;
    pub const SDMA1_RLC0_RB_BASE_HI: u32 = 0x3702;
    pub const SDMA1_RLC0_RB_CNTL: u32 = 0x3700;
    pub const SDMA1_RLC0_RB_RPTR: u32 = 0x3703;
    pub const SDMA1_RLC0_RB_RPTR_ADDR_HI: u32 = 0x3708;
    pub const SDMA1_RLC0_RB_RPTR_ADDR_LO: u32 = 0x3709;
    pub const SDMA1_RLC0_RB_WPTR: u32 = 0x3704;
    pub const SDMA1_RLC0_RB_WPTR_POLL_ADDR_HI: u32 = 0x3706;
    pub const SDMA1_RLC0_RB_WPTR_POLL_ADDR_LO: u32 = 0x3707;
    pub const SDMA1_RLC0_RB_WPTR_POLL_CNTL: u32 = 0x3705;
    pub const SDMA1_RLC0_SKIP_CNTL: u32 = 0x3710;
    pub const SDMA1_RLC0_VIRTUAL_ADDR: u32 = 0x3727;
    pub const SDMA1_RLC0_WATERMARK: u32 = 0x372a;
    pub const SDMA1_RLC1_APE1_CNTL: u32 = 0x37a8;
    pub const SDMA1_RLC1_CONTEXT_STATUS: u32 = 0x3791;
    pub const SDMA1_RLC1_CSA_ADDR_HI: u32 = 0x37ad;
    pub const SDMA1_RLC1_CSA_ADDR_LO: u32 = 0x37ac;
    pub const SDMA1_RLC1_DOORBELL: u32 = 0x3792;
    pub const SDMA1_RLC1_DOORBELL_LOG: u32 = 0x37a9;
    pub const SDMA1_RLC1_DUMMY_REG: u32 = 0x37b1;
    pub const SDMA1_RLC1_IB_BASE_HI: u32 = 0x378e;
    pub const SDMA1_RLC1_IB_BASE_LO: u32 = 0x378d;
    pub const SDMA1_RLC1_IB_CNTL: u32 = 0x378a;
    pub const SDMA1_RLC1_IB_OFFSET: u32 = 0x378c;
    pub const SDMA1_RLC1_IB_RPTR: u32 = 0x378b;
    pub const SDMA1_RLC1_IB_SIZE: u32 = 0x378f;
    pub const SDMA1_RLC1_IB_SUB_REMAIN: u32 = 0x37af;
    pub const SDMA1_RLC1_MIDCMD_CNTL: u32 = 0x37c7;
    pub const SDMA1_RLC1_MIDCMD_DATA0: u32 = 0x37c1;
    pub const SDMA1_RLC1_MIDCMD_DATA1: u32 = 0x37c2;
    pub const SDMA1_RLC1_MIDCMD_DATA2: u32 = 0x37c3;
    pub const SDMA1_RLC1_MIDCMD_DATA3: u32 = 0x37c4;
    pub const SDMA1_RLC1_MIDCMD_DATA4: u32 = 0x37c5;
    pub const SDMA1_RLC1_MIDCMD_DATA5: u32 = 0x37c6;
    pub const SDMA1_RLC1_PREEMPT: u32 = 0x37b0;
    pub const SDMA1_RLC1_RB_BASE: u32 = 0x3781;
    pub const SDMA1_RLC1_RB_BASE_HI: u32 = 0x3782;
    pub const SDMA1_RLC1_RB_CNTL: u32 = 0x3780;
    pub const SDMA1_RLC1_RB_RPTR: u32 = 0x3783;
    pub const SDMA1_RLC1_RB_RPTR_ADDR_HI: u32 = 0x3788;
    pub const SDMA1_RLC1_RB_RPTR_ADDR_LO: u32 = 0x3789;
    pub const SDMA1_RLC1_RB_WPTR: u32 = 0x3784;
    pub const SDMA1_RLC1_RB_WPTR_POLL_ADDR_HI: u32 = 0x3786;
    pub const SDMA1_RLC1_RB_WPTR_POLL_ADDR_LO: u32 = 0x3787;
    pub const SDMA1_RLC1_RB_WPTR_POLL_CNTL: u32 = 0x3785;
    pub const SDMA1_RLC1_SKIP_CNTL: u32 = 0x3790;
    pub const SDMA1_RLC1_VIRTUAL_ADDR: u32 = 0x37a7;
    pub const SDMA1_RLC1_WATERMARK: u32 = 0x37aa;
    pub const SDMA1_SEM_WAIT_FAIL_TIMER_CNTL: u32 = 0x3609;
    pub const SDMA1_STATUS1_REG: u32 = 0x360e;
    pub const SDMA1_STATUS2_REG: u32 = 0x3623;
    pub const SDMA1_STATUS_REG: u32 = 0x360d;
    pub const SDMA1_TILING_CONFIG: u32 = 0x3606;
    pub const SDMA1_UCODE_ADDR: u32 = 0x3600;
    pub const SDMA1_UCODE_DATA: u32 = 0x3601;
    pub const SDMA1_VERSION: u32 = 0x361d;
    pub const SDMA1_VF_ENABLE: u32 = 0x3627;
    pub const SDMA1_VIRT_RESET_REQ: u32 = 0x3626;
    pub const SDMA1_VM_CNTL: u32 = 0x3620;
    pub const SDMA1_VM_CTX_CNTL: u32 = 0x3625;
    pub const SDMA1_VM_CTX_HI: u32 = 0x3622;
    pub const SDMA1_VM_CTX_LO: u32 = 0x3621;
    pub const SDMA_CONFIG: u32 = 0xf91;
    pub const SDMA_PGFSM_CONFIG: u32 = 0x3417;
    pub const SDMA_PGFSM_READ: u32 = 0x3419;
    pub const SDMA_PGFSM_WRITE: u32 = 0x3418;
    pub const SDMA_POWER_GATING: u32 = 0x3416;
    pub const SEM_ACTIVE_FCN_ID: u32 = 0xf97;
    pub const SEM_CHICKEN_BITS: u32 = 0xf9e;
    pub const SEM_EDC_CONFIG: u32 = 0xf9a;
    pub const SEM_MAILBOX: u32 = 0xf9c;
    pub const SEM_MAILBOX_CLIENTCONFIG: u32 = 0xf9b;
    pub const SEM_MAILBOX_CLIENTCONFIG_EXTRA: u32 = 0xf9f;
    pub const SEM_MAILBOX_CONTROL: u32 = 0xf9d;
    pub const SEM_MCIF_CONFIG: u32 = 0xf90;
    pub const SEM_STATUS: u32 = 0xf99;
    pub const SEM_VF_ENABLE: u32 = 0xf95;
    pub const SEM_VIRT_RESET_REQ: u32 = 0xf98;
    pub const SRBM_CAM_DATA: u32 = 0xfe35;
    pub const SRBM_CAM_INDEX: u32 = 0xfe34;
    pub const SRBM_CHIP_REVISION: u32 = 0x39b;
    pub const SRBM_CNTL: u32 = 0x390;
    pub const SRBM_CREDIT_RECOVER: u32 = 0x39d;
    pub const SRBM_CREDIT_RECOVER_CNTL: u32 = 0x39c;
    pub const SRBM_CREDIT_RESET: u32 = 0x39e;
    pub const SRBM_DEBUG: u32 = 0x3a4;
    pub const SRBM_DEBUG_CNTL: u32 = 0x399;
    pub const SRBM_DEBUG_DATA: u32 = 0x39a;
    pub const SRBM_DEBUG_SNAPSHOT: u32 = 0x3a5;
    pub const SRBM_DEBUG_SNAPSHOT2: u32 = 0x3ad;
    pub const SRBM_DSM_TRIG_CNTL0: u32 = 0x3af;
    pub const SRBM_DSM_TRIG_CNTL1: u32 = 0x3b0;
    pub const SRBM_DSM_TRIG_MASK0: u32 = 0x3b1;
    pub const SRBM_DSM_TRIG_MASK1: u32 = 0x3b2;
    pub const SRBM_FIREWALL_ERROR_ADDR: u32 = 0x3ac;
    pub const SRBM_FIREWALL_ERROR_SRC: u32 = 0x3ab;
    pub const SRBM_GFX_CNTL: u32 = 0x391;
    pub const SRBM_GFX_CNTL_DATA: u32 = 0xfa2f;
    pub const SRBM_GFX_CNTL_SELECT: u32 = 0xfa2e;
    pub const SRBM_INT_ACK: u32 = 0x3aa;
    pub const SRBM_INT_CNTL: u32 = 0x3a8;
    pub const SRBM_INT_STATUS: u32 = 0x3a9;
    pub const SRBM_ISP_CLKEN_CNTL: u32 = 0x3b9;
    pub const SRBM_ISP_DOMAIN_ADDR0: u32 = 0xfa20;
    pub const SRBM_ISP_DOMAIN_ADDR1: u32 = 0xfa21;
    pub const SRBM_ISP_DOMAIN_ADDR2: u32 = 0xfa22;
    pub const SRBM_MC_CLKEN_CNTL: u32 = 0x3b3;
    pub const SRBM_MC_DOMAIN_ADDR0: u32 = 0xfa00;
    pub const SRBM_MC_DOMAIN_ADDR1: u32 = 0xfa01;
    pub const SRBM_MC_DOMAIN_ADDR2: u32 = 0xfa02;
    pub const SRBM_MC_DOMAIN_ADDR3: u32 = 0xfa03;
    pub const SRBM_MC_DOMAIN_ADDR4: u32 = 0xfa04;
    pub const SRBM_MC_DOMAIN_ADDR5: u32 = 0xfa05;
    pub const SRBM_MC_DOMAIN_ADDR6: u32 = 0xfa06;
    pub const SRBM_PERFCOUNTER0_HI: u32 = 0x7c04;
    pub const SRBM_PERFCOUNTER0_LO: u32 = 0x7c03;
    pub const SRBM_PERFCOUNTER0_SELECT: u32 = 0x7c01;
    pub const SRBM_PERFCOUNTER1_HI: u32 = 0x7c06;
    pub const SRBM_PERFCOUNTER1_LO: u32 = 0x7c05;
    pub const SRBM_PERFCOUNTER1_SELECT: u32 = 0x7c02;
    pub const SRBM_PERFMON_CNTL: u32 = 0x7c00;
    pub const SRBM_READ_CNTL: u32 = 0x392;
    pub const SRBM_READ_ERROR: u32 = 0x3a6;
    pub const SRBM_READ_ERROR2: u32 = 0x3ae;
    pub const SRBM_SAM_CLKEN_CNTL: u32 = 0x3b8;
    pub const SRBM_SAM_DOMAIN_ADDR0: u32 = 0xfa1c;
    pub const SRBM_SAM_DOMAIN_ADDR1: u32 = 0xfa1d;
    pub const SRBM_SAM_DOMAIN_ADDR2: u32 = 0xfa1e;
    pub const SRBM_SDMA_CLKEN_CNTL: u32 = 0x3b7;
    pub const SRBM_SDMA_DOMAIN_ADDR0: u32 = 0xfa10;
    pub const SRBM_SDMA_DOMAIN_ADDR1: u32 = 0xfa11;
    pub const SRBM_SDMA_DOMAIN_ADDR2: u32 = 0xfa12;
    pub const SRBM_SDMA_DOMAIN_ADDR3: u32 = 0xfa13;
    pub const SRBM_SOFT_RESET: u32 = 0x398;
    pub const SRBM_STATUS: u32 = 0x394;
    pub const SRBM_STATUS2: u32 = 0x393;
    pub const SRBM_STATUS3: u32 = 0x395;
    pub const SRBM_SYS_CLKEN_CNTL: u32 = 0x3b4;
    pub const SRBM_SYS_DOMAIN_ADDR0: u32 = 0xfa08;
    pub const SRBM_SYS_DOMAIN_ADDR1: u32 = 0xfa09;
    pub const SRBM_SYS_DOMAIN_ADDR2: u32 = 0xfa0a;
    pub const SRBM_SYS_DOMAIN_ADDR3: u32 = 0xfa0b;
    pub const SRBM_SYS_DOMAIN_ADDR4: u32 = 0xfa0c;
    pub const SRBM_SYS_DOMAIN_ADDR5: u32 = 0xfa0d;
    pub const SRBM_SYS_DOMAIN_ADDR6: u32 = 0xfa0e;
    pub const SRBM_UVD_CLKEN_CNTL: u32 = 0x3b6;
    pub const SRBM_UVD_DOMAIN_ADDR0: u32 = 0xfa14;
    pub const SRBM_UVD_DOMAIN_ADDR1: u32 = 0xfa15;
    pub const SRBM_UVD_DOMAIN_ADDR2: u32 = 0xfa16;
    pub const SRBM_VCE_CLKEN_CNTL: u32 = 0x3b5;
    pub const SRBM_VCE_DOMAIN_ADDR0: u32 = 0xfa18;
    pub const SRBM_VCE_DOMAIN_ADDR1: u32 = 0xfa19;
    pub const SRBM_VCE_DOMAIN_ADDR2: u32 = 0xfa1a;
    pub const SRBM_VF_ENABLE: u32 = 0xfa30;
    pub const SRBM_VIRT_CNTL: u32 = 0xfa31;
    pub const SRBM_VIRT_RESET_REQ: u32 = 0xfa32;
    pub const SRBM_VP8_CLKEN_CNTL: u32 = 0x3ba;
    pub const SRBM_VP8_DOMAIN_ADDR0: u32 = 0xfa24;
    pub const SYS_GRBM_GFX_INDEX_DATA: u32 = 0xfa2d;
    pub const SYS_GRBM_GFX_INDEX_SELECT: u32 = 0xfa2c;
    pub const UVD_CONFIG: u32 = 0xf93;
    pub const VCE_CONFIG: u32 = 0xf94;
}

/// Índices de registros indirectos (`ix*` en Linux).
pub mod ix {
    pub const CLIENT0_BM: u32 = 0x220;
    pub const CLIENT0_CD0: u32 = 0x210;
    pub const CLIENT0_CD1: u32 = 0x214;
    pub const CLIENT0_CD2: u32 = 0x218;
    pub const CLIENT0_CD3: u32 = 0x21c;
    pub const CLIENT0_CK0: u32 = 0x200;
    pub const CLIENT0_CK1: u32 = 0x204;
    pub const CLIENT0_CK2: u32 = 0x208;
    pub const CLIENT0_CK3: u32 = 0x20c;
    pub const CLIENT0_K0: u32 = 0x1f0;
    pub const CLIENT0_K1: u32 = 0x1f4;
    pub const CLIENT0_K2: u32 = 0x1f8;
    pub const CLIENT0_K3: u32 = 0x1fc;
    pub const CLIENT0_OFFSET: u32 = 0x224;
    pub const CLIENT0_OFFSET_HI: u32 = 0x290;
    pub const CLIENT0_STATUS: u32 = 0x228;
    pub const CLIENT1_BM: u32 = 0x25c;
    pub const CLIENT1_CD0: u32 = 0x24c;
    pub const CLIENT1_CD1: u32 = 0x250;
    pub const CLIENT1_CD2: u32 = 0x254;
    pub const CLIENT1_CD3: u32 = 0x258;
    pub const CLIENT1_CK0: u32 = 0x23c;
    pub const CLIENT1_CK1: u32 = 0x240;
    pub const CLIENT1_CK2: u32 = 0x244;
    pub const CLIENT1_CK3: u32 = 0x248;
    pub const CLIENT1_K0: u32 = 0x22c;
    pub const CLIENT1_K1: u32 = 0x230;
    pub const CLIENT1_K2: u32 = 0x234;
    pub const CLIENT1_K3: u32 = 0x238;
    pub const CLIENT1_OFFSET: u32 = 0x260;
    pub const CLIENT1_OFFSET_HI: u32 = 0x294;
    pub const CLIENT1_PORT_STATUS: u32 = 0x264;
    pub const CLIENT2_BM: u32 = 0x1e4;
    pub const CLIENT2_CD0: u32 = 0x1d4;
    pub const CLIENT2_CD1: u32 = 0x1d8;
    pub const CLIENT2_CD2: u32 = 0x1dc;
    pub const CLIENT2_CD3: u32 = 0x1e0;
    pub const CLIENT2_CK0: u32 = 0x1c4;
    pub const CLIENT2_CK1: u32 = 0x1c8;
    pub const CLIENT2_CK2: u32 = 0x1cc;
    pub const CLIENT2_CK3: u32 = 0x1d0;
    pub const CLIENT2_K0: u32 = 0x1b4;
    pub const CLIENT2_K1: u32 = 0x1b8;
    pub const CLIENT2_K2: u32 = 0x1bc;
    pub const CLIENT2_K3: u32 = 0x1c0;
    pub const CLIENT2_OFFSET: u32 = 0x1e8;
    pub const CLIENT2_OFFSET_HI: u32 = 0x298;
    pub const CLIENT2_STATUS: u32 = 0x1ec;
    pub const CLIENT3_BM: u32 = 0x2d4;
    pub const CLIENT3_CD0: u32 = 0x2c4;
    pub const CLIENT3_CD1: u32 = 0x2c8;
    pub const CLIENT3_CD2: u32 = 0x2cc;
    pub const CLIENT3_CD3: u32 = 0x2d0;
    pub const CLIENT3_CK0: u32 = 0x2b4;
    pub const CLIENT3_CK1: u32 = 0x2b8;
    pub const CLIENT3_CK2: u32 = 0x2bc;
    pub const CLIENT3_CK3: u32 = 0x2c0;
    pub const CLIENT3_K0: u32 = 0x2a4;
    pub const CLIENT3_K1: u32 = 0x2a8;
    pub const CLIENT3_K2: u32 = 0x2ac;
    pub const CLIENT3_K3: u32 = 0x2b0;
    pub const CLIENT3_OFFSET: u32 = 0x2d8;
    pub const CLIENT3_OFFSET_HI: u32 = 0x2a0;
    pub const CLIENT3_STATUS: u32 = 0x2dc;
    pub const CLIENT4_BM: u32 = 0x314;
    pub const CLIENT4_CD0: u32 = 0x304;
    pub const CLIENT4_CD1: u32 = 0x308;
    pub const CLIENT4_CD2: u32 = 0x30c;
    pub const CLIENT4_CD3: u32 = 0x310;
    pub const CLIENT4_CK0: u32 = 0x2f4;
    pub const CLIENT4_CK1: u32 = 0x2f8;
    pub const CLIENT4_CK2: u32 = 0x2fc;
    pub const CLIENT4_CK3: u32 = 0x300;
    pub const CLIENT4_K0: u32 = 0x2e4;
    pub const CLIENT4_K1: u32 = 0x2e8;
    pub const CLIENT4_K2: u32 = 0x2ec;
    pub const CLIENT4_K3: u32 = 0x2f0;
    pub const CLIENT4_OFFSET: u32 = 0x318;
    pub const CLIENT4_OFFSET_HI: u32 = 0x2e0;
    pub const CLIENT4_STATUS: u32 = 0x31c;
    pub const DH_TEST: u32 = 0x0;
    pub const EXP0: u32 = 0x34;
    pub const EXP1: u32 = 0x38;
    pub const EXP2: u32 = 0x3c;
    pub const EXP3: u32 = 0x40;
    pub const EXP4: u32 = 0x44;
    pub const EXP5: u32 = 0x48;
    pub const EXP6: u32 = 0x4c;
    pub const EXP7: u32 = 0x50;
    pub const HFS_SEED0: u32 = 0x278;
    pub const HFS_SEED1: u32 = 0x27c;
    pub const HFS_SEED2: u32 = 0x280;
    pub const HFS_SEED3: u32 = 0x284;
    pub const KEFUSE0: u32 = 0x268;
    pub const KEFUSE1: u32 = 0x26c;
    pub const KEFUSE2: u32 = 0x270;
    pub const KEFUSE3: u32 = 0x274;
    pub const KHFS0: u32 = 0x4;
    pub const KHFS1: u32 = 0x8;
    pub const KHFS2: u32 = 0xc;
    pub const KHFS3: u32 = 0x10;
    pub const KSESSION0: u32 = 0x14;
    pub const KSESSION1: u32 = 0x18;
    pub const KSESSION2: u32 = 0x1c;
    pub const KSESSION3: u32 = 0x20;
    pub const KSIG0: u32 = 0x24;
    pub const KSIG1: u32 = 0x28;
    pub const KSIG2: u32 = 0x2c;
    pub const KSIG3: u32 = 0x30;
    pub const LX0: u32 = 0x54;
    pub const LX1: u32 = 0x58;
    pub const LX2: u32 = 0x5c;
    pub const LX3: u32 = 0x60;
    pub const RINGOSC_MASK: u32 = 0x288;
    pub const SPU_PORT_STATUS: u32 = 0x29c;
}

/// Campos por registro (`REG__CAMPO_MASK` / `__SHIFT` en Linux).
// Omitido: __SHIFT sin _MASK en Linux: HDP_DEBUG0__HDP_DEBUG
// Omitido: __SHIFT sin _MASK en Linux: HDP_DEBUG1__HDP_DEBUG
pub mod fields {
    use super::Field;
    pub mod CC_DRM_ID_STRAPS {
        use super::Field;
        pub const ATI_REV_ID: Field = Field::new(0xf0000000, 28);
        pub const DEVICE_ID: Field = Field::new(0xffff0, 4);
        pub const MAJOR_REV_ID: Field = Field::new(0xf00000, 20);
        pub const MINOR_REV_ID: Field = Field::new(0xf000000, 24);
    }
    pub mod CC_SYS_RB_BACKEND_DISABLE {
        use super::Field;
        pub const BACKEND_DISABLE: Field = Field::new(0xff0000, 16);
    }
    pub mod CC_SYS_RB_REDUNDANCY {
        use super::Field;
        pub const EN_REDUNDANCY0: Field = Field::new(0x1000, 12);
        pub const EN_REDUNDANCY1: Field = Field::new(0x100000, 20);
        pub const FAILED_RB0: Field = Field::new(0xf00, 8);
        pub const FAILED_RB1: Field = Field::new(0xf0000, 16);
    }
    pub mod CLIENT0_BM {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_CD0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_CD1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_CD2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_CD3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_CK0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_CK1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_CK2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_CK3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_K0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_K1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_K2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_K3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_OFFSET {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_OFFSET_HI {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT0_STATUS {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_BM {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_CD0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_CD1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_CD2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_CD3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_CK0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_CK1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_CK2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_CK3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_K0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_K1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_K2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_K3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_OFFSET {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_OFFSET_HI {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT1_PORT_STATUS {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_BM {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_CD0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_CD1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_CD2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_CD3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_CK0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_CK1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_CK2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_CK3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_K0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_K1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_K2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_K3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_OFFSET {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_OFFSET_HI {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT2_STATUS {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_BM {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_CD0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_CD1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_CD2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_CD3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_CK0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_CK1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_CK2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_CK3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_K0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_K1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_K2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_K3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_OFFSET {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_OFFSET_HI {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT3_STATUS {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_BM {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_CD0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_CD1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_CD2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_CD3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_CK0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_CK1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_CK2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_CK3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_K0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_K1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_K2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_K3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_OFFSET {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_OFFSET_HI {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CLIENT4_STATUS {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CP_CONFIG {
        use super::Field;
        pub const CP_RDREQ_URG: Field = Field::new(0xf00, 8);
        pub const CP_REQ_TRAN: Field = Field::new(0x10000, 16);
    }
    pub mod DC_TEST_DEBUG_DATA {
        use super::Field;
        pub const DC_TEST_DEBUG_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod DC_TEST_DEBUG_INDEX {
        use super::Field;
        pub const DC_TEST_DEBUG_INDEX: Field = Field::new(0xff, 0);
        pub const DC_TEST_DEBUG_WRITE_EN: Field = Field::new(0x100, 8);
    }
    pub mod DH_TEST {
        use super::Field;
        pub const DH_TEST: Field = Field::new(0x1, 0);
    }
    pub mod EXP0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod EXP1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod EXP2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod EXP3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod EXP4 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod EXP5 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod EXP6 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod EXP7 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_USER_SYS_RB_BACKEND_DISABLE {
        use super::Field;
        pub const BACKEND_DISABLE: Field = Field::new(0xff0000, 16);
    }
    pub mod HDP_ADDR_CONFIG {
        use super::Field;
        pub const BANK_INTERLEAVE_SIZE: Field = Field::new(0x700, 8);
        pub const MULTI_GPU_TILE_SIZE: Field = Field::new(0x3000000, 24);
        pub const NUM_GPUS: Field = Field::new(0x700000, 20);
        pub const NUM_LOWER_PIPES: Field = Field::new(0x40000000, 30);
        pub const NUM_PIPES: Field = Field::new(0x7, 0);
        pub const NUM_SHADER_ENGINES: Field = Field::new(0x3000, 12);
        pub const PIPE_INTERLEAVE_SIZE: Field = Field::new(0x70, 4);
        pub const ROW_SIZE: Field = Field::new(0x30000000, 28);
        pub const SHADER_ENGINE_TILE_SIZE: Field = Field::new(0x70000, 16);
    }
    pub mod HDP_HOST_PATH_CNTL {
        use super::Field;
        pub const ALL_SURFACES_DIS: Field = Field::new(0x20000000, 29);
        pub const BIF_RDRET_CREDIT: Field = Field::new(0x7, 0);
        pub const CACHE_INVALIDATE: Field = Field::new(0x400000, 22);
        pub const CLOCK_GATING_DIS: Field = Field::new(0x800000, 23);
        pub const LIN_RD_CACHE_DIS: Field = Field::new(0x80000000, 31);
        pub const MC_WRREQ_CREDIT: Field = Field::new(0x1f8, 3);
        pub const RD_STALL_TIMER: Field = Field::new(0x1800, 11);
        pub const REG_CLK_ENABLE_COUNT: Field = Field::new(0xf000000, 24);
        pub const WRITE_COMBINE_EN: Field = Field::new(0x200000, 21);
        pub const WRITE_COMBINE_TIMER: Field = Field::new(0x180000, 19);
        pub const WRITE_THROUGH_CACHE_DIS: Field = Field::new(0x40000000, 30);
        pub const WR_STALL_TIMER: Field = Field::new(0x600, 9);
    }
    pub mod HDP_LAST_SURFACE_HIT {
        use super::Field;
        pub const LAST_SURFACE_HIT: Field = Field::new(0x3f, 0);
    }
    pub mod HDP_MEMIO_ADDR {
        use super::Field;
        pub const MEMIO_ADDR_LOWER: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_MEMIO_CNTL {
        use super::Field;
        pub const MEMIO_ADDR_UPPER: Field = Field::new(0x3f00, 8);
        pub const MEMIO_BE: Field = Field::new(0x3c, 2);
        pub const MEMIO_CLR_RD_ERROR: Field = Field::new(0x8000, 15);
        pub const MEMIO_CLR_WR_ERROR: Field = Field::new(0x4000, 14);
        pub const MEMIO_OP: Field = Field::new(0x2, 1);
        pub const MEMIO_RD_STROBE: Field = Field::new(0x80, 7);
        pub const MEMIO_SEND: Field = Field::new(0x1, 0);
        pub const MEMIO_VF: Field = Field::new(0x10000, 16);
        pub const MEMIO_VFID: Field = Field::new(0x1e0000, 17);
        pub const MEMIO_WR_STROBE: Field = Field::new(0x40, 6);
    }
    pub mod HDP_MEMIO_RD_DATA {
        use super::Field;
        pub const MEMIO_RD_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_MEMIO_STATUS {
        use super::Field;
        pub const MEMIO_RD_ERROR: Field = Field::new(0x8, 3);
        pub const MEMIO_RD_STATUS: Field = Field::new(0x2, 1);
        pub const MEMIO_WR_ERROR: Field = Field::new(0x4, 2);
        pub const MEMIO_WR_STATUS: Field = Field::new(0x1, 0);
    }
    pub mod HDP_MEMIO_WR_DATA {
        use super::Field;
        pub const MEMIO_WR_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_MEM_POWER_LS {
        use super::Field;
        pub const LS_ENABLE: Field = Field::new(0x1, 0);
        pub const LS_HOLD: Field = Field::new(0x1f80, 7);
        pub const LS_SETUP: Field = Field::new(0x7e, 1);
    }
    pub mod HDP_MISC_CNTL {
        use super::Field;
        pub const ADDRLIB_LINEAR_BYPASS: Field = Field::new(0x100000, 20);
        pub const FED_ENABLE: Field = Field::new(0x200000, 21);
        pub const FLUSH_INVALIDATE_CACHE: Field = Field::new(0x1, 0);
        pub const HDP_BIF_RDRET_CREDIT: Field = Field::new(0x780, 7);
        pub const LEGACY_SURFACES_ENABLE: Field = Field::new(0x800000, 23);
        pub const LEGACY_TILING_ENABLE: Field = Field::new(0x400000, 22);
        pub const MC_RDREQ_CREDIT: Field = Field::new(0x7e000, 13);
        pub const MULTIPLE_READS: Field = Field::new(0x40, 6);
        pub const NO_SPLIT_ARRAY_LINEAR: Field = Field::new(0x1000, 12);
        pub const OUTSTANDING_WRITE_COUNT_1024: Field = Field::new(0x20, 5);
        pub const READ_CACHE_INVALIDATE: Field = Field::new(0x80000, 19);
        pub const SIMULTANEOUS_READS_WRITES: Field = Field::new(0x800, 11);
        pub const VM_ID: Field = Field::new(0x1e, 1);
    }
    pub mod HDP_NONSURFACE_BASE {
        use super::Field;
        pub const NONSURF_BASE: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_NONSURFACE_INFO {
        use super::Field;
        pub const NONSURF_ADDR_TYPE: Field = Field::new(0x1, 0);
        pub const NONSURF_ARRAY_MODE: Field = Field::new(0x1e, 1);
        pub const NONSURF_BANK_HEIGHT: Field = Field::new(0x3000000, 24);
        pub const NONSURF_BANK_WIDTH: Field = Field::new(0xc00000, 22);
        pub const NONSURF_ENDIAN: Field = Field::new(0x60, 5);
        pub const NONSURF_MACRO_TILE_ASPECT: Field = Field::new(0xc000000, 26);
        pub const NONSURF_MICRO_TILE_MODE: Field = Field::new(0x70000000, 28);
        pub const NONSURF_NUM_BANKS: Field = Field::new(0x300000, 20);
        pub const NONSURF_PIXEL_SIZE: Field = Field::new(0x380, 7);
        pub const NONSURF_PRIV: Field = Field::new(0x8000, 15);
        pub const NONSURF_SAMPLE_NUM: Field = Field::new(0x1c00, 10);
        pub const NONSURF_SAMPLE_SIZE: Field = Field::new(0x6000, 13);
        pub const NONSURF_SLICE_TILE_MAX_MSB: Field = Field::new(0x80000000, 31);
        pub const NONSURF_TILE_COMPACT: Field = Field::new(0x10000, 16);
        pub const NONSURF_TILE_SPLIT: Field = Field::new(0xe0000, 17);
    }
    pub mod HDP_NONSURFACE_PREFETCH {
        use super::Field;
        pub const NONSURF_PIPE_CONFIG: Field = Field::new(0xf8000000, 27);
        pub const NONSURF_PREFETCH_DIR: Field = Field::new(0x38, 3);
        pub const NONSURF_PREFETCH_MAX_Z: Field = Field::new(0xffe00, 9);
        pub const NONSURF_PREFETCH_NUM: Field = Field::new(0x1c0, 6);
        pub const NONSURF_PREFETCH_PRI: Field = Field::new(0x7, 0);
    }
    pub mod HDP_NONSURFACE_SIZE {
        use super::Field;
        pub const NONSURF_PITCH_TILE_MAX: Field = Field::new(0x7ff, 0);
        pub const NONSURF_SLICE_TILE_MAX: Field = Field::new(0xfffff800, 11);
    }
    pub mod HDP_NONSURF_FLAGS {
        use super::Field;
        pub const NONSURF_READ_FLAG: Field = Field::new(0x2, 1);
        pub const NONSURF_WRITE_FLAG: Field = Field::new(0x1, 0);
    }
    pub mod HDP_NONSURF_FLAGS_CLR {
        use super::Field;
        pub const NONSURF_READ_FLAG_CLR: Field = Field::new(0x2, 1);
        pub const NONSURF_WRITE_FLAG_CLR: Field = Field::new(0x1, 0);
    }
    pub mod HDP_OUTSTANDING_REQ {
        use super::Field;
        pub const READ_REQ: Field = Field::new(0xff00, 8);
        pub const WRITE_REQ: Field = Field::new(0xff, 0);
    }
    pub mod HDP_SC_MULTI_CHIP_CNTL {
        use super::Field;
        pub const LOG2_NUM_CHIPS: Field = Field::new(0x7, 0);
        pub const MULTI_CHIP_TILE_SIZE: Field = Field::new(0x18, 3);
    }
    pub mod HDP_SW_SEMAPHORE {
        use super::Field;
        pub const SW_SEMAPHORE: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_TILING_CONFIG {
        use super::Field;
        pub const BANK_SWAPS: Field = Field::new(0x3800, 11);
        pub const BANK_TILING: Field = Field::new(0x30, 4);
        pub const GROUP_SIZE: Field = Field::new(0xc0, 6);
        pub const PIPE_TILING: Field = Field::new(0xe, 1);
        pub const ROW_TILING: Field = Field::new(0x700, 8);
        pub const SAMPLE_SPLIT: Field = Field::new(0xc000, 14);
    }
    pub mod HDP_VF_ENABLE {
        use super::Field;
        pub const VF_EN: Field = Field::new(0x1, 0);
        pub const VF_NUM: Field = Field::new(0xffff0000, 16);
    }
    pub mod HDP_XDP_BARS_ADDR_39_36 {
        use super::Field;
        pub const BAR0_ADDR_39_36: Field = Field::new(0xf, 0);
        pub const BAR1_ADDR_39_36: Field = Field::new(0xf0, 4);
        pub const BAR2_ADDR_39_36: Field = Field::new(0xf00, 8);
        pub const BAR3_ADDR_39_36: Field = Field::new(0xf000, 12);
        pub const BAR4_ADDR_39_36: Field = Field::new(0xf0000, 16);
        pub const BAR5_ADDR_39_36: Field = Field::new(0xf00000, 20);
        pub const BAR6_ADDR_39_36: Field = Field::new(0xf000000, 24);
        pub const BAR7_ADDR_39_36: Field = Field::new(0xf0000000, 28);
    }
    pub mod HDP_XDP_BUSY_STS {
        use super::Field;
        pub const BUSY_BITS: Field = Field::new(0x3ffff, 0);
    }
    pub mod HDP_XDP_CGTT_BLK_CTRL {
        use super::Field;
        pub const CGTT_BLK_CTRL_0_ON_DELAY: Field = Field::new(0xf, 0);
        pub const CGTT_BLK_CTRL_1_OFF_DELAY: Field = Field::new(0xff0, 4);
        pub const CGTT_BLK_CTRL_2_RSVD: Field = Field::new(0x3ffff000, 12);
        pub const CGTT_BLK_CTRL_3_SOFT_CORE_OVERRIDE: Field = Field::new(0x40000000, 30);
        pub const CGTT_BLK_CTRL_4_SOFT_REG_OVERRIDE: Field = Field::new(0x80000000, 31);
    }
    pub mod HDP_XDP_CHKN {
        use super::Field;
        pub const CHKN_0_RSVD: Field = Field::new(0xff, 0);
        pub const CHKN_1_RSVD: Field = Field::new(0xff00, 8);
        pub const CHKN_2_RSVD: Field = Field::new(0xff0000, 16);
        pub const CHKN_3_RSVD: Field = Field::new(0xff000000, 24);
    }
    pub mod HDP_XDP_D2H_BAR_UPDATE {
        use super::Field;
        pub const D2H_BAR_UPDATE_ADDR: Field = Field::new(0xffff, 0);
        pub const D2H_BAR_UPDATE_BAR_NUM: Field = Field::new(0x700000, 20);
        pub const D2H_BAR_UPDATE_FLUSH_NUM: Field = Field::new(0xf0000, 16);
    }
    pub mod HDP_XDP_D2H_FLUSH {
        use super::Field;
        pub const D2H_FLUSH_ALTER_FLUSH_NUM: Field = Field::new(0x40000, 18);
        pub const D2H_FLUSH_FLUSH_NUM: Field = Field::new(0xf, 0);
        pub const D2H_FLUSH_MBX_ADDR_SEL: Field = Field::new(0x700, 8);
        pub const D2H_FLUSH_MBX_ENC_DATA: Field = Field::new(0xf0, 4);
        pub const D2H_FLUSH_RSVD_0: Field = Field::new(0x80000, 19);
        pub const D2H_FLUSH_RSVD_1: Field = Field::new(0x100000, 20);
        pub const D2H_FLUSH_SEND_HOST: Field = Field::new(0x10000, 16);
        pub const D2H_FLUSH_SEND_SIDE: Field = Field::new(0x20000, 17);
        pub const D2H_FLUSH_XPB_CLG: Field = Field::new(0xf800, 11);
    }
    pub mod HDP_XDP_D2H_RSVD_10 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_11 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_12 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_13 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_14 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_15 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_16 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_17 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_18 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_19 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_20 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_21 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_22 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_23 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_24 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_25 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_26 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_27 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_28 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_29 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_30 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_31 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_32 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_33 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_34 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_4 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_5 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_6 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_7 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_8 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_D2H_RSVD_9 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_DBG_ADDR {
        use super::Field;
        pub const CTRL: Field = Field::new(0xffff0000, 16);
        pub const STS: Field = Field::new(0xffff, 0);
    }
    pub mod HDP_XDP_DBG_DATA {
        use super::Field;
        pub const CTRL: Field = Field::new(0xffff0000, 16);
        pub const STS: Field = Field::new(0xffff, 0);
    }
    pub mod HDP_XDP_DBG_MASK {
        use super::Field;
        pub const CTRL: Field = Field::new(0xffff0000, 16);
        pub const STS: Field = Field::new(0xffff, 0);
    }
    pub mod HDP_XDP_DIRECT2HDP_FIRST {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_DIRECT2HDP_LAST {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_FLUSH_ARMED_STS {
        use super::Field;
        pub const FLUSH_ARMED_STS: Field = Field::new(0xffffffff, 0);
    }
    pub mod HDP_XDP_FLUSH_CNTR0_STS {
        use super::Field;
        pub const FLUSH_CNTR0_STS: Field = Field::new(0x3ffffff, 0);
    }
    pub mod HDP_XDP_HDP_IPH_CFG {
        use super::Field;
        pub const HDP_IPH_CFG_INVERSE_PEER_TAG_MATCHING: Field = Field::new(0x1000, 12);
        pub const HDP_IPH_CFG_P2P_RD_EN: Field = Field::new(0x2000, 13);
        pub const HDP_IPH_CFG_SYS_FIFO_DEPTH_OVERRIDE: Field = Field::new(0x3f, 0);
        pub const HDP_IPH_CFG_XDP_FIFO_DEPTH_OVERRIDE: Field = Field::new(0xfc0, 6);
    }
    pub mod HDP_XDP_HDP_MBX_MC_CFG {
        use super::Field;
        pub const HDP_MBX_MC_CFG_TAP_WRREQ_PRIV: Field = Field::new(0x1, 0);
        pub const HDP_MBX_MC_CFG_TAP_WRREQ_SWAP: Field = Field::new(0x6, 1);
        pub const HDP_MBX_MC_CFG_TAP_WRREQ_TRAN: Field = Field::new(0x8, 3);
        pub const HDP_MBX_MC_CFG_TAP_WRREQ_VMID: Field = Field::new(0xf0, 4);
    }
    pub mod HDP_XDP_HDP_MC_CFG {
        use super::Field;
        pub const HDP_MC_CFG_HST_TAP_WRREQ_PRIV: Field = Field::new(0x1, 0);
        pub const HDP_MC_CFG_HST_TAP_WRREQ_SWAP: Field = Field::new(0x6, 1);
        pub const HDP_MC_CFG_HST_TAP_WRREQ_TRAN: Field = Field::new(0x8, 3);
        pub const HDP_MC_CFG_HST_TAP_WRREQ_VMID: Field = Field::new(0x7800000, 23);
        pub const HDP_MC_CFG_MC_STALL_ON_BUF_FULL_MASK: Field = Field::new(0x700000, 20);
        pub const HDP_MC_CFG_SID_TAP_WRREQ_PRIV: Field = Field::new(0x10, 4);
        pub const HDP_MC_CFG_SID_TAP_WRREQ_SWAP: Field = Field::new(0x60, 5);
        pub const HDP_MC_CFG_SID_TAP_WRREQ_TRAN: Field = Field::new(0x80, 7);
        pub const HDP_MC_CFG_SID_TAP_WRREQ_VMID: Field = Field::new(0x78000000, 27);
        pub const HDP_MC_CFG_XDP_HIGHER_PRI_THRESH: Field = Field::new(0xfc000, 14);
        pub const HDP_MC_CFG_XL8R_WRREQ_CRD_OVERRIDE: Field = Field::new(0x3f00, 8);
    }
    pub mod HDP_XDP_HST_CFG {
        use super::Field;
        pub const HST_CFG_WR_COMBINE_EN: Field = Field::new(0x1, 0);
        pub const HST_CFG_WR_COMBINE_TIMER: Field = Field::new(0x6, 1);
    }
    pub mod HDP_XDP_P2P_BAR0 {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffff, 0);
        pub const FLUSH: Field = Field::new(0xf0000, 16);
        pub const VALID: Field = Field::new(0x100000, 20);
    }
    pub mod HDP_XDP_P2P_BAR1 {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffff, 0);
        pub const FLUSH: Field = Field::new(0xf0000, 16);
        pub const VALID: Field = Field::new(0x100000, 20);
    }
    pub mod HDP_XDP_P2P_BAR2 {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffff, 0);
        pub const FLUSH: Field = Field::new(0xf0000, 16);
        pub const VALID: Field = Field::new(0x100000, 20);
    }
    pub mod HDP_XDP_P2P_BAR3 {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffff, 0);
        pub const FLUSH: Field = Field::new(0xf0000, 16);
        pub const VALID: Field = Field::new(0x100000, 20);
    }
    pub mod HDP_XDP_P2P_BAR4 {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffff, 0);
        pub const FLUSH: Field = Field::new(0xf0000, 16);
        pub const VALID: Field = Field::new(0x100000, 20);
    }
    pub mod HDP_XDP_P2P_BAR5 {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffff, 0);
        pub const FLUSH: Field = Field::new(0xf0000, 16);
        pub const VALID: Field = Field::new(0x100000, 20);
    }
    pub mod HDP_XDP_P2P_BAR6 {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffff, 0);
        pub const FLUSH: Field = Field::new(0xf0000, 16);
        pub const VALID: Field = Field::new(0x100000, 20);
    }
    pub mod HDP_XDP_P2P_BAR7 {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffff, 0);
        pub const FLUSH: Field = Field::new(0xf0000, 16);
        pub const VALID: Field = Field::new(0x100000, 20);
    }
    pub mod HDP_XDP_P2P_BAR_CFG {
        use super::Field;
        pub const P2P_BAR_CFG_ADDR_SIZE: Field = Field::new(0xf, 0);
        pub const P2P_BAR_CFG_BAR_FROM: Field = Field::new(0x30, 4);
    }
    pub mod HDP_XDP_P2P_MBX_ADDR0 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x1ffffe, 1);
        pub const ADDR_39_36: Field = Field::new(0x1e00000, 21);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod HDP_XDP_P2P_MBX_ADDR1 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x1ffffe, 1);
        pub const ADDR_39_36: Field = Field::new(0x1e00000, 21);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod HDP_XDP_P2P_MBX_ADDR2 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x1ffffe, 1);
        pub const ADDR_39_36: Field = Field::new(0x1e00000, 21);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod HDP_XDP_P2P_MBX_ADDR3 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x1ffffe, 1);
        pub const ADDR_39_36: Field = Field::new(0x1e00000, 21);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod HDP_XDP_P2P_MBX_ADDR4 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x1ffffe, 1);
        pub const ADDR_39_36: Field = Field::new(0x1e00000, 21);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod HDP_XDP_P2P_MBX_ADDR5 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x1ffffe, 1);
        pub const ADDR_39_36: Field = Field::new(0x1e00000, 21);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod HDP_XDP_P2P_MBX_ADDR6 {
        use super::Field;
        pub const ADDR: Field = Field::new(0x1ffffe, 1);
        pub const ADDR_39_36: Field = Field::new(0x1e00000, 21);
        pub const VALID: Field = Field::new(0x1, 0);
    }
    pub mod HDP_XDP_P2P_MBX_OFFSET {
        use super::Field;
        pub const P2P_MBX_OFFSET: Field = Field::new(0x3fff, 0);
    }
    pub mod HDP_XDP_SID_CFG {
        use super::Field;
        pub const SID_CFG_FLNUM_MSB_SEL: Field = Field::new(0x18, 3);
        pub const SID_CFG_WR_COMBINE_EN: Field = Field::new(0x1, 0);
        pub const SID_CFG_WR_COMBINE_TIMER: Field = Field::new(0x6, 1);
    }
    pub mod HDP_XDP_SRBM_CFG {
        use super::Field;
        pub const SRBM_CFG_REG_CLK_ENABLE_COUNT: Field = Field::new(0x3f, 0);
        pub const SRBM_CFG_REG_CLK_GATING_DIS: Field = Field::new(0x40, 6);
        pub const SRBM_CFG_WAKE_DYN_CLK: Field = Field::new(0x80, 7);
    }
    pub mod HDP_XDP_STICKY {
        use super::Field;
        pub const STICKY_STS: Field = Field::new(0xffff, 0);
        pub const STICKY_W1C: Field = Field::new(0xffff0000, 16);
    }
    pub mod HFS_SEED0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HFS_SEED1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HFS_SEED2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod HFS_SEED3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod IH_ACTIVE_FCN_ID {
        use super::Field;
        pub const PF_VF: Field = Field::new(0x80000000, 31);
        pub const RESERVED: Field = Field::new(0x7ffffff0, 4);
        pub const VF_ID: Field = Field::new(0xf, 0);
    }
    pub mod IH_CLIENT_MAY_SEND_INCOMPLETE_INT {
        use super::Field;
        pub const ACP: Field = Field::new(0x20000, 17);
        pub const ATC: Field = Field::new(0x8000, 15);
        pub const BIF: Field = Field::new(0x200, 9);
        pub const CG: Field = Field::new(0x1, 0);
        pub const DC: Field = Field::new(0x2, 1);
        pub const ISP: Field = Field::new(0x1000, 12);
        pub const RLC: Field = Field::new(0x10, 4);
        pub const ROM: Field = Field::new(0x20, 5);
        pub const SAMMSP: Field = Field::new(0x8, 3);
        pub const SDMA0: Field = Field::new(0x400, 10);
        pub const SDMA1: Field = Field::new(0x800, 11);
        pub const SH: Field = Field::new(0x40000, 18);
        pub const SH1: Field = Field::new(0x80000, 19);
        pub const SH2: Field = Field::new(0x100000, 20);
        pub const SH3: Field = Field::new(0x200000, 21);
        pub const SRBM: Field = Field::new(0x40, 6);
        pub const UVD: Field = Field::new(0x100, 8);
        pub const VCE0: Field = Field::new(0x2000, 13);
        pub const VCE1: Field = Field::new(0x4000, 14);
        pub const VMC: Field = Field::new(0x80, 7);
        pub const XDMA: Field = Field::new(0x10000, 16);
    }
    pub mod IH_CNTL {
        use super::Field;
        pub const CLIENT_FIFO_HIGHWATER: Field = Field::new(0x300, 8);
        pub const MC_FIFO_HIGHWATER: Field = Field::new(0x7c00, 10);
        pub const MC_WRREQ_CREDIT: Field = Field::new(0xf8000, 15);
        pub const MC_WR_CLEAN_CNT: Field = Field::new(0x1f00000, 20);
        pub const WPTR_WRITEBACK_TIMER: Field = Field::new(0x1f, 0);
    }
    pub mod IH_DEBUG {
        use super::Field;
        pub const MC_WR_FIFO_BLOCK_ENABLE: Field = Field::new(0x4, 2);
        pub const RB_FULL_DRAIN_ENABLE: Field = Field::new(0x1, 0);
        pub const WPTR_OVERFLOW_ENABLE: Field = Field::new(0x2, 1);
    }
    pub mod IH_DOORBELL_RPTR {
        use super::Field;
        pub const CAPTURED: Field = Field::new(0x40000000, 30);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const OFFSET: Field = Field::new(0x1fffff, 0);
    }
    pub mod IH_DSM_MATCH_DATA_CONTROL {
        use super::Field;
        pub const VALUE: Field = Field::new(0xfffffff, 0);
    }
    pub mod IH_DSM_MATCH_FIELD_CONTROL {
        use super::Field;
        pub const FCNID_EN: Field = Field::new(0x2, 1);
        pub const PASID_EN: Field = Field::new(0x20, 5);
        pub const RINGID_EN: Field = Field::new(0x8, 3);
        pub const SRC_EN: Field = Field::new(0x1, 0);
        pub const TIMESTAMP_EN: Field = Field::new(0x4, 2);
        pub const VMID_EN: Field = Field::new(0x10, 4);
    }
    pub mod IH_DSM_MATCH_VALUE_BIT_31_0 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod IH_DSM_MATCH_VALUE_BIT_63_32 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod IH_DSM_MATCH_VALUE_BIT_95_64 {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod IH_LEVEL_INTR_MASK {
        use super::Field;
        pub const MASK: Field = Field::new(0x1, 0);
    }
    pub mod IH_LEVEL_STATUS {
        use super::Field;
        pub const BIF_STATUS: Field = Field::new(0x10, 4);
        pub const DC_STATUS: Field = Field::new(0x1, 0);
        pub const ROM_STATUS: Field = Field::new(0x4, 2);
        pub const SRBM_STATUS: Field = Field::new(0x8, 3);
        pub const XDMA_STATUS: Field = Field::new(0x20, 5);
    }
    pub mod IH_PERFCOUNTER0_RESULT {
        use super::Field;
        pub const PERF_COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod IH_PERFCOUNTER1_RESULT {
        use super::Field;
        pub const PERF_COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod IH_PERFMON_CNTL {
        use super::Field;
        pub const CLEAR0: Field = Field::new(0x2, 1);
        pub const CLEAR1: Field = Field::new(0x800, 11);
        pub const ENABLE0: Field = Field::new(0x1, 0);
        pub const ENABLE1: Field = Field::new(0x400, 10);
        pub const PERF_SEL0: Field = Field::new(0x3fc, 2);
        pub const PERF_SEL1: Field = Field::new(0xff000, 12);
    }
    pub mod IH_RB_BASE {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod IH_RB_CNTL {
        use super::Field;
        pub const ENABLE_INTR: Field = Field::new(0x20000, 17);
        pub const MC_SWAP: Field = Field::new(0xc0000, 18);
        pub const MC_VMID: Field = Field::new(0xf000000, 24);
        pub const RB_ENABLE: Field = Field::new(0x1, 0);
        pub const RB_GPU_TS_ENABLE: Field = Field::new(0x80, 7);
        pub const RB_SIZE: Field = Field::new(0x3e, 1);
        pub const RPTR_REARM: Field = Field::new(0x200000, 21);
        pub const WPTR_OVERFLOW_CLEAR: Field = Field::new(0x80000000, 31);
        pub const WPTR_WRITEBACK_ENABLE: Field = Field::new(0x100, 8);
    }
    pub mod IH_RB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3fffc, 2);
    }
    pub mod IH_RB_WPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3fffc, 2);
        pub const RB_LEFT_NONE: Field = Field::new(0x40000, 18);
        pub const RB_MAY_OVERFLOW: Field = Field::new(0x80000, 19);
        pub const RB_OVERFLOW: Field = Field::new(0x1, 0);
    }
    pub mod IH_RB_WPTR_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xff, 0);
    }
    pub mod IH_RB_WPTR_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod IH_RESET_INCOMPLETE_INT_CNTL {
        use super::Field;
        pub const ACP: Field = Field::new(0x20000, 17);
        pub const ATC: Field = Field::new(0x8000, 15);
        pub const BIF: Field = Field::new(0x200, 9);
        pub const CG: Field = Field::new(0x1, 0);
        pub const DC: Field = Field::new(0x2, 1);
        pub const INCOMPLETE_CNT: Field = Field::new(0xf000000, 24);
        pub const ISP: Field = Field::new(0x1000, 12);
        pub const RESET_ENABLE: Field = Field::new(0x400000, 22);
        pub const RLC: Field = Field::new(0x10, 4);
        pub const ROM: Field = Field::new(0x20, 5);
        pub const SAMMSP: Field = Field::new(0x8, 3);
        pub const SDMA0: Field = Field::new(0x400, 10);
        pub const SDMA1: Field = Field::new(0x800, 11);
        pub const SH: Field = Field::new(0x40000, 18);
        pub const SH1: Field = Field::new(0x80000, 19);
        pub const SH2: Field = Field::new(0x100000, 20);
        pub const SH3: Field = Field::new(0x200000, 21);
        pub const SRBM: Field = Field::new(0x40, 6);
        pub const UVD: Field = Field::new(0x100, 8);
        pub const VCE0: Field = Field::new(0x2000, 13);
        pub const VCE1: Field = Field::new(0x4000, 14);
        pub const VMC: Field = Field::new(0x80, 7);
        pub const XDMA: Field = Field::new(0x10000, 16);
    }
    pub mod IH_STATUS {
        use super::Field;
        pub const BIF_INTERRUPT_LINE: Field = Field::new(0x400, 10);
        pub const IDLE: Field = Field::new(0x1, 0);
        pub const INPUT_IDLE: Field = Field::new(0x2, 1);
        pub const MC_WR_CLEAN_PENDING: Field = Field::new(0x100, 8);
        pub const MC_WR_CLEAN_STALL: Field = Field::new(0x200, 9);
        pub const MC_WR_IDLE: Field = Field::new(0x40, 6);
        pub const MC_WR_STALL: Field = Field::new(0x80, 7);
        pub const RB_FULL: Field = Field::new(0x8, 3);
        pub const RB_FULL_DRAIN: Field = Field::new(0x10, 4);
        pub const RB_IDLE: Field = Field::new(0x4, 2);
        pub const RB_OVERFLOW: Field = Field::new(0x20, 5);
        pub const SWITCH_READY: Field = Field::new(0x800, 11);
    }
    pub mod IH_VERSION {
        use super::Field;
        pub const VALUE: Field = Field::new(0xfff, 0);
    }
    pub mod IH_VF_ENABLE {
        use super::Field;
        pub const VALUE: Field = Field::new(0x1, 0);
    }
    pub mod IH_VF_RB_BIF_STATUS {
        use super::Field;
        pub const BIF_INTERRUPT_LINE_VF: Field = Field::new(0xffff0000, 16);
        pub const RB_FULL_VF: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VF_RB_STATUS {
        use super::Field;
        pub const RB_FULL_DRAIN_VF: Field = Field::new(0xffff, 0);
        pub const RB_OVERFLOW_VF: Field = Field::new(0xffff0000, 16);
    }
    pub mod IH_VIRT_RESET_REQ {
        use super::Field;
        pub const PF: Field = Field::new(0x80000000, 31);
        pub const VF: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_0_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_10_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_11_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_12_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_13_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_14_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_15_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_1_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_2_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_3_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_4_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_5_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_6_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_7_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_8_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod IH_VMID_9_LUT {
        use super::Field;
        pub const PASID: Field = Field::new(0xffff, 0);
    }
    pub mod KEFUSE0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KEFUSE1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KEFUSE2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KEFUSE3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KHFS0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KHFS1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KHFS2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KHFS3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KSESSION0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KSESSION1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KSESSION2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KSESSION3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KSIG0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KSIG1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KSIG2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod KSIG3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod LX0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod LX1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod LX2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod LX3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod RINGOSC_MASK {
        use super::Field;
        pub const MASK: Field = Field::new(0xffff, 0);
    }
    pub mod SDMA0_ACTIVE_FCN_ID {
        use super::Field;
        pub const VF: Field = Field::new(0x80000000, 31);
        pub const VFID: Field = Field::new(0xf, 0);
    }
    pub mod SDMA0_ATOMIC_CNTL {
        use super::Field;
        pub const ATOMIC_RTN_INT_ENABLE: Field = Field::new(0x80000000, 31);
        pub const LOOP_TIMER: Field = Field::new(0x7fffffff, 0);
    }
    pub mod SDMA0_ATOMIC_PREOP_HI {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_ATOMIC_PREOP_LO {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_BA_THRESHOLD {
        use super::Field;
        pub const READ_THRES: Field = Field::new(0x3ff, 0);
        pub const WRITE_THRES: Field = Field::new(0x3ff0000, 16);
    }
    pub mod SDMA0_CHICKEN_BITS {
        use super::Field;
        pub const CE_AFIFO_WATERMARK: Field = Field::new(0xc000000, 26);
        pub const CE_DFIFO_WATERMARK: Field = Field::new(0x30000000, 28);
        pub const CE_LFIFO_WATERMARK: Field = Field::new(0xc0000000, 30);
        pub const CG_STATUS_OUTPUT: Field = Field::new(0x800000, 23);
        pub const COPY_EFFICIENCY_ENABLE: Field = Field::new(0x1, 0);
        pub const COPY_OVERLAP_ENABLE: Field = Field::new(0x10000, 16);
        pub const SRBM_POLL_RETRYING: Field = Field::new(0x100000, 20);
        pub const STALL_ON_NO_FREE_DATA_BUFFER_ENABLE: Field = Field::new(0x4, 2);
        pub const STALL_ON_TRANS_FULL_ENABLE: Field = Field::new(0x2, 1);
    }
    pub mod SDMA0_CLK_CTRL {
        use super::Field;
        pub const OFF_HYSTERESIS: Field = Field::new(0xff0, 4);
        pub const ON_DELAY: Field = Field::new(0xf, 0);
        pub const SOFT_OVERRIDE0: Field = Field::new(0x80000000, 31);
        pub const SOFT_OVERRIDE1: Field = Field::new(0x40000000, 30);
        pub const SOFT_OVERRIDE2: Field = Field::new(0x20000000, 29);
        pub const SOFT_OVERRIDE3: Field = Field::new(0x10000000, 28);
        pub const SOFT_OVERRIDE4: Field = Field::new(0x8000000, 27);
        pub const SOFT_OVERRIDE5: Field = Field::new(0x4000000, 26);
        pub const SOFT_OVERRIDE6: Field = Field::new(0x2000000, 25);
        pub const SOFT_OVERRIDE7: Field = Field::new(0x1000000, 24);
    }
    pub mod SDMA0_CNTL {
        use super::Field;
        pub const ATC_L1_ENABLE: Field = Field::new(0x2, 1);
        pub const AUTO_CTXSW_ENABLE: Field = Field::new(0x40000, 18);
        pub const CTXEMPTY_INT_ENABLE: Field = Field::new(0x10000000, 28);
        pub const DATA_SWAP_ENABLE: Field = Field::new(0x8, 3);
        pub const FENCE_SWAP_ENABLE: Field = Field::new(0x10, 4);
        pub const FROZEN_INT_ENABLE: Field = Field::new(0x20000000, 29);
        pub const IB_PREEMPT_INT_ENABLE: Field = Field::new(0x40000000, 30);
        pub const MC_RDREQ_CREDIT: Field = Field::new(0xfc00000, 22);
        pub const MC_WRREQ_CREDIT: Field = Field::new(0x1f800, 11);
        pub const MIDCMD_PREEMPT_ENABLE: Field = Field::new(0x20, 5);
        pub const MIDCMD_WORLDSWITCH_ENABLE: Field = Field::new(0x20000, 17);
        pub const SEM_WAIT_INT_ENABLE: Field = Field::new(0x4, 2);
        pub const TRAP_ENABLE: Field = Field::new(0x1, 0);
    }
    pub mod SDMA0_CONTEXT_REG_TYPE0 {
        use super::Field;
        pub const SDMA0_GFX_CONTEXT_CNTL: Field = Field::new(0x80000, 19);
        pub const SDMA0_GFX_CONTEXT_STATUS: Field = Field::new(0x20000, 17);
        pub const SDMA0_GFX_DOORBELL: Field = Field::new(0x40000, 18);
        pub const SDMA0_GFX_IB_BASE_HI: Field = Field::new(0x4000, 14);
        pub const SDMA0_GFX_IB_BASE_LO: Field = Field::new(0x2000, 13);
        pub const SDMA0_GFX_IB_CNTL: Field = Field::new(0x400, 10);
        pub const SDMA0_GFX_IB_OFFSET: Field = Field::new(0x1000, 12);
        pub const SDMA0_GFX_IB_RPTR: Field = Field::new(0x800, 11);
        pub const SDMA0_GFX_IB_SIZE: Field = Field::new(0x8000, 15);
        pub const SDMA0_GFX_RB_BASE: Field = Field::new(0x2, 1);
        pub const SDMA0_GFX_RB_BASE_HI: Field = Field::new(0x4, 2);
        pub const SDMA0_GFX_RB_CNTL: Field = Field::new(0x1, 0);
        pub const SDMA0_GFX_RB_RPTR: Field = Field::new(0x8, 3);
        pub const SDMA0_GFX_RB_RPTR_ADDR_HI: Field = Field::new(0x100, 8);
        pub const SDMA0_GFX_RB_RPTR_ADDR_LO: Field = Field::new(0x200, 9);
        pub const SDMA0_GFX_RB_WPTR: Field = Field::new(0x10, 4);
        pub const SDMA0_GFX_RB_WPTR_POLL_ADDR_HI: Field = Field::new(0x40, 6);
        pub const SDMA0_GFX_RB_WPTR_POLL_ADDR_LO: Field = Field::new(0x80, 7);
        pub const SDMA0_GFX_RB_WPTR_POLL_CNTL: Field = Field::new(0x20, 5);
        pub const SDMA0_GFX_SKIP_CNTL: Field = Field::new(0x10000, 16);
    }
    pub mod SDMA0_CONTEXT_REG_TYPE1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xfffc0000, 18);
        pub const SDMA0_GFX_APE1_CNTL: Field = Field::new(0x100, 8);
        pub const SDMA0_GFX_CSA_ADDR_HI: Field = Field::new(0x2000, 13);
        pub const SDMA0_GFX_CSA_ADDR_LO: Field = Field::new(0x1000, 12);
        pub const SDMA0_GFX_DOORBELL_LOG: Field = Field::new(0x200, 9);
        pub const SDMA0_GFX_DUMMY_REG: Field = Field::new(0x20000, 17);
        pub const SDMA0_GFX_IB_SUB_REMAIN: Field = Field::new(0x8000, 15);
        pub const SDMA0_GFX_PREEMPT: Field = Field::new(0x10000, 16);
        pub const SDMA0_GFX_VIRTUAL_ADDR: Field = Field::new(0x80, 7);
        pub const SDMA0_GFX_WATERMARK: Field = Field::new(0x400, 10);
        pub const VOID_REG1: Field = Field::new(0x800, 11);
        pub const VOID_REG2: Field = Field::new(0x4000, 14);
    }
    pub mod SDMA0_CONTEXT_REG_TYPE2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffff80, 7);
        pub const SDMA0_GFX_MIDCMD_CNTL: Field = Field::new(0x40, 6);
        pub const SDMA0_GFX_MIDCMD_DATA0: Field = Field::new(0x1, 0);
        pub const SDMA0_GFX_MIDCMD_DATA1: Field = Field::new(0x2, 1);
        pub const SDMA0_GFX_MIDCMD_DATA2: Field = Field::new(0x4, 2);
        pub const SDMA0_GFX_MIDCMD_DATA3: Field = Field::new(0x8, 3);
        pub const SDMA0_GFX_MIDCMD_DATA4: Field = Field::new(0x10, 4);
        pub const SDMA0_GFX_MIDCMD_DATA5: Field = Field::new(0x20, 5);
    }
    pub mod SDMA0_EDC_CONFIG {
        use super::Field;
        pub const DIS_EDC: Field = Field::new(0x2, 1);
        pub const ECC_INT_ENABLE: Field = Field::new(0x4, 2);
    }
    pub mod SDMA0_F32_CNTL {
        use super::Field;
        pub const DBG_SELECT_BITS: Field = Field::new(0xfc, 2);
        pub const HALT: Field = Field::new(0x1, 0);
        pub const STEP: Field = Field::new(0x2, 1);
    }
    pub mod SDMA0_FREEZE {
        use super::Field;
        pub const F32_FREEZE: Field = Field::new(0x40, 6);
        pub const FREEZE: Field = Field::new(0x10, 4);
        pub const FROZEN: Field = Field::new(0x20, 5);
    }
    pub mod SDMA0_GFX_APE1_CNTL {
        use super::Field;
        pub const BASE: Field = Field::new(0xffff, 0);
        pub const LIMIT: Field = Field::new(0xffff0000, 16);
    }
    pub mod SDMA0_GFX_CONTEXT_CNTL {
        use super::Field;
        pub const RESUME_CTX: Field = Field::new(0x10000, 16);
        pub const SESSION_SEL: Field = Field::new(0xf000000, 24);
    }
    pub mod SDMA0_GFX_CONTEXT_STATUS {
        use super::Field;
        pub const CTXSW_ABLE: Field = Field::new(0x80, 7);
        pub const CTXSW_READY: Field = Field::new(0x100, 8);
        pub const EXCEPTION: Field = Field::new(0x70, 4);
        pub const EXPIRED: Field = Field::new(0x8, 3);
        pub const IDLE: Field = Field::new(0x4, 2);
        pub const PREEMPTED: Field = Field::new(0x200, 9);
        pub const PREEMPT_DISABLE: Field = Field::new(0x400, 10);
        pub const SELECTED: Field = Field::new(0x1, 0);
    }
    pub mod SDMA0_GFX_CSA_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_CSA_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_GFX_DOORBELL {
        use super::Field;
        pub const CAPTURED: Field = Field::new(0x40000000, 30);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const OFFSET: Field = Field::new(0x1fffff, 0);
    }
    pub mod SDMA0_GFX_DOORBELL_LOG {
        use super::Field;
        pub const BE_ERROR: Field = Field::new(0x1, 0);
        pub const DATA: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_GFX_DUMMY_REG {
        use super::Field;
        pub const DUMMY: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_IB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_IB_BASE_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffe0, 5);
    }
    pub mod SDMA0_GFX_IB_CNTL {
        use super::Field;
        pub const CMD_VMID: Field = Field::new(0xf0000, 16);
        pub const IB_ENABLE: Field = Field::new(0x1, 0);
        pub const IB_SWAP_ENABLE: Field = Field::new(0x10, 4);
        pub const SWITCH_INSIDE_IB: Field = Field::new(0x100, 8);
    }
    pub mod SDMA0_GFX_IB_OFFSET {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA0_GFX_IB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA0_GFX_IB_SIZE {
        use super::Field;
        pub const SIZE: Field = Field::new(0xfffff, 0);
    }
    pub mod SDMA0_GFX_IB_SUB_REMAIN {
        use super::Field;
        pub const SIZE: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA0_GFX_MIDCMD_CNTL {
        use super::Field;
        pub const ALLOW_PREEMPT: Field = Field::new(0x100, 8);
        pub const COPY_MODE: Field = Field::new(0x2, 1);
        pub const DATA_VALID: Field = Field::new(0x1, 0);
        pub const SPLIT_STATE: Field = Field::new(0xf0, 4);
    }
    pub mod SDMA0_GFX_MIDCMD_DATA0 {
        use super::Field;
        pub const DATA0: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_MIDCMD_DATA1 {
        use super::Field;
        pub const DATA1: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_MIDCMD_DATA2 {
        use super::Field;
        pub const DATA2: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_MIDCMD_DATA3 {
        use super::Field;
        pub const DATA3: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_MIDCMD_DATA4 {
        use super::Field;
        pub const DATA4: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_MIDCMD_DATA5 {
        use super::Field;
        pub const DATA5: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_PREEMPT {
        use super::Field;
        pub const IB_PREEMPT: Field = Field::new(0x1, 0);
    }
    pub mod SDMA0_GFX_RB_BASE {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_RB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffff, 0);
    }
    pub mod SDMA0_GFX_RB_CNTL {
        use super::Field;
        pub const RB_ENABLE: Field = Field::new(0x1, 0);
        pub const RB_PRIV: Field = Field::new(0x800000, 23);
        pub const RB_SIZE: Field = Field::new(0x3e, 1);
        pub const RB_SWAP_ENABLE: Field = Field::new(0x200, 9);
        pub const RB_VMID: Field = Field::new(0xf000000, 24);
        pub const RPTR_WRITEBACK_ENABLE: Field = Field::new(0x1000, 12);
        pub const RPTR_WRITEBACK_SWAP_ENABLE: Field = Field::new(0x2000, 13);
        pub const RPTR_WRITEBACK_TIMER: Field = Field::new(0x1f0000, 16);
    }
    pub mod SDMA0_GFX_RB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_GFX_RB_RPTR_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_RB_RPTR_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_GFX_RB_WPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_GFX_RB_WPTR_POLL_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_GFX_RB_WPTR_POLL_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_GFX_RB_WPTR_POLL_CNTL {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const F32_POLL_ENABLE: Field = Field::new(0x4, 2);
        pub const FREQUENCY: Field = Field::new(0xfff0, 4);
        pub const IDLE_POLL_COUNT: Field = Field::new(0xffff0000, 16);
        pub const SWAP_ENABLE: Field = Field::new(0x2, 1);
    }
    pub mod SDMA0_GFX_SKIP_CNTL {
        use super::Field;
        pub const SKIP_COUNT: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA0_GFX_VIRTUAL_ADDR {
        use super::Field;
        pub const ATC: Field = Field::new(0x1, 0);
        pub const INVAL: Field = Field::new(0x2, 1);
        pub const PTR32: Field = Field::new(0x10, 4);
        pub const SHARED_BASE: Field = Field::new(0x700, 8);
        pub const VM_HOLE: Field = Field::new(0x40000000, 30);
    }
    pub mod SDMA0_GFX_WATERMARK {
        use super::Field;
        pub const RD_OUTSTANDING: Field = Field::new(0xfff, 0);
        pub const WR_OUTSTANDING: Field = Field::new(0x1ff0000, 16);
    }
    pub mod SDMA0_HASH {
        use super::Field;
        pub const BANK_BITS: Field = Field::new(0x70, 4);
        pub const BANK_XOR_COUNT: Field = Field::new(0x7000, 12);
        pub const CHANNEL_BITS: Field = Field::new(0x7, 0);
        pub const CHANNEL_XOR_COUNT: Field = Field::new(0x700, 8);
    }
    pub mod SDMA0_IB_OFFSET_FETCH {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA0_ID {
        use super::Field;
        pub const DEVICE_ID: Field = Field::new(0xff, 0);
    }
    pub mod SDMA0_PERFCOUNTER0_RESULT {
        use super::Field;
        pub const PERF_COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_PERFCOUNTER1_RESULT {
        use super::Field;
        pub const PERF_COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_PERFMON_CNTL {
        use super::Field;
        pub const PERF_CLEAR0: Field = Field::new(0x2, 1);
        pub const PERF_CLEAR1: Field = Field::new(0x200, 9);
        pub const PERF_ENABLE0: Field = Field::new(0x1, 0);
        pub const PERF_ENABLE1: Field = Field::new(0x100, 8);
        pub const PERF_SEL0: Field = Field::new(0xfc, 2);
        pub const PERF_SEL1: Field = Field::new(0xfc00, 10);
    }
    pub mod SDMA0_PERF_REG_TYPE0 {
        use super::Field;
        pub const RESERVED_31_3: Field = Field::new(0xfffffff8, 3);
        pub const SDMA0_PERFCOUNTER0_RESULT: Field = Field::new(0x2, 1);
        pub const SDMA0_PERFCOUNTER1_RESULT: Field = Field::new(0x4, 2);
        pub const SDMA0_PERFMON_CNTL: Field = Field::new(0x1, 0);
    }
    pub mod SDMA0_PHASE0_QUANTUM {
        use super::Field;
        pub const PREFER: Field = Field::new(0x40000000, 30);
        pub const UNIT: Field = Field::new(0xf, 0);
        pub const VALUE: Field = Field::new(0xffff00, 8);
    }
    pub mod SDMA0_PHASE1_QUANTUM {
        use super::Field;
        pub const PREFER: Field = Field::new(0x40000000, 30);
        pub const UNIT: Field = Field::new(0xf, 0);
        pub const VALUE: Field = Field::new(0xffff00, 8);
    }
    pub mod SDMA0_POWER_CNTL {
        use super::Field;
        pub const MEM_POWER_DELAY: Field = Field::new(0x3ff000, 12);
        pub const MEM_POWER_DS_EN: Field = Field::new(0x400, 10);
        pub const MEM_POWER_LS_EN: Field = Field::new(0x200, 9);
        pub const MEM_POWER_OVERRIDE: Field = Field::new(0x100, 8);
        pub const MEM_POWER_SD_EN: Field = Field::new(0x800, 11);
    }
    pub mod SDMA0_POWER_CNTL_IDLE {
        use super::Field;
        pub const DELAY1: Field = Field::new(0xffff, 0);
        pub const DELAY2: Field = Field::new(0xffff0000, 16);
    }
    pub mod SDMA0_PROGRAM {
        use super::Field;
        pub const STREAM: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_PUB_REG_TYPE0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xc0000000, 30);
        pub const RESERVED_16: Field = Field::new(0x10000, 16);
        pub const RESERVED_17: Field = Field::new(0x20000, 17);
        pub const SDMA0_BA_THRESHOLD: Field = Field::new(0x8000000, 27);
        pub const SDMA0_CHICKEN_BITS: Field = Field::new(0x20, 5);
        pub const SDMA0_CLK_CTRL: Field = Field::new(0x8, 3);
        pub const SDMA0_CNTL: Field = Field::new(0x10, 4);
        pub const SDMA0_DEVICE_ID: Field = Field::new(0x10000000, 28);
        pub const SDMA0_EDC_CONFIG: Field = Field::new(0x4000000, 26);
        pub const SDMA0_F32_CNTL: Field = Field::new(0x40000, 18);
        pub const SDMA0_FREEZE: Field = Field::new(0x80000, 19);
        pub const SDMA0_HASH: Field = Field::new(0x80, 7);
        pub const SDMA0_IB_OFFSET_FETCH: Field = Field::new(0x800, 11);
        pub const SDMA0_PHASE0_QUANTUM: Field = Field::new(0x100000, 20);
        pub const SDMA0_PHASE1_QUANTUM: Field = Field::new(0x200000, 21);
        pub const SDMA0_POWER_CNTL: Field = Field::new(0x4, 2);
        pub const SDMA0_PROGRAM: Field = Field::new(0x1000, 12);
        pub const SDMA0_RB_RPTR_FETCH: Field = Field::new(0x400, 10);
        pub const SDMA0_RD_BURST_CNTL: Field = Field::new(0x8000, 15);
        pub const SDMA0_SEM_WAIT_FAIL_TIMER_CNTL: Field = Field::new(0x200, 9);
        pub const SDMA0_STATUS1_REG: Field = Field::new(0x4000, 14);
        pub const SDMA0_STATUS_REG: Field = Field::new(0x2000, 13);
        pub const SDMA0_TILING_CONFIG: Field = Field::new(0x40, 6);
        pub const SDMA0_UCODE_ADDR: Field = Field::new(0x1, 0);
        pub const SDMA0_UCODE_DATA: Field = Field::new(0x2, 1);
        pub const SDMA0_VERSION: Field = Field::new(0x20000000, 29);
        pub const SDMA_PGFSM_CONFIG: Field = Field::new(0x800000, 23);
        pub const SDMA_PGFSM_READ: Field = Field::new(0x2000000, 25);
        pub const SDMA_PGFSM_WRITE: Field = Field::new(0x1000000, 24);
        pub const SDMA_POWER_GATING: Field = Field::new(0x400000, 22);
    }
    pub mod SDMA0_PUB_REG_TYPE1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xfffff800, 11);
        pub const SDMA0_ACTIVE_FCN_ID: Field = Field::new(0x10, 4);
        pub const SDMA0_ATOMIC_CNTL: Field = Field::new(0x100, 8);
        pub const SDMA0_ATOMIC_PREOP_HI: Field = Field::new(0x400, 10);
        pub const SDMA0_ATOMIC_PREOP_LO: Field = Field::new(0x200, 9);
        pub const SDMA0_STATUS2_REG: Field = Field::new(0x8, 3);
        pub const SDMA0_VF_ENABLE: Field = Field::new(0x80, 7);
        pub const SDMA0_VIRT_RESET_REQ: Field = Field::new(0x40, 6);
        pub const SDMA0_VM_CNTL: Field = Field::new(0x1, 0);
        pub const SDMA0_VM_CTX_CNTL: Field = Field::new(0x20, 5);
        pub const SDMA0_VM_CTX_HI: Field = Field::new(0x4, 2);
        pub const SDMA0_VM_CTX_LO: Field = Field::new(0x2, 1);
    }
    pub mod SDMA0_RB_RPTR_FETCH {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RD_BURST_CNTL {
        use super::Field;
        pub const RD_BURST: Field = Field::new(0x3, 0);
    }
    pub mod SDMA0_RLC0_APE1_CNTL {
        use super::Field;
        pub const BASE: Field = Field::new(0xffff, 0);
        pub const LIMIT: Field = Field::new(0xffff0000, 16);
    }
    pub mod SDMA0_RLC0_CONTEXT_STATUS {
        use super::Field;
        pub const CTXSW_ABLE: Field = Field::new(0x80, 7);
        pub const CTXSW_READY: Field = Field::new(0x100, 8);
        pub const EXCEPTION: Field = Field::new(0x70, 4);
        pub const EXPIRED: Field = Field::new(0x8, 3);
        pub const IDLE: Field = Field::new(0x4, 2);
        pub const PREEMPTED: Field = Field::new(0x200, 9);
        pub const PREEMPT_DISABLE: Field = Field::new(0x400, 10);
        pub const SELECTED: Field = Field::new(0x1, 0);
    }
    pub mod SDMA0_RLC0_CSA_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_CSA_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC0_DOORBELL {
        use super::Field;
        pub const CAPTURED: Field = Field::new(0x40000000, 30);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const OFFSET: Field = Field::new(0x1fffff, 0);
    }
    pub mod SDMA0_RLC0_DOORBELL_LOG {
        use super::Field;
        pub const BE_ERROR: Field = Field::new(0x1, 0);
        pub const DATA: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC0_DUMMY_REG {
        use super::Field;
        pub const DUMMY: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_IB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_IB_BASE_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffe0, 5);
    }
    pub mod SDMA0_RLC0_IB_CNTL {
        use super::Field;
        pub const CMD_VMID: Field = Field::new(0xf0000, 16);
        pub const IB_ENABLE: Field = Field::new(0x1, 0);
        pub const IB_SWAP_ENABLE: Field = Field::new(0x10, 4);
        pub const SWITCH_INSIDE_IB: Field = Field::new(0x100, 8);
    }
    pub mod SDMA0_RLC0_IB_OFFSET {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA0_RLC0_IB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA0_RLC0_IB_SIZE {
        use super::Field;
        pub const SIZE: Field = Field::new(0xfffff, 0);
    }
    pub mod SDMA0_RLC0_IB_SUB_REMAIN {
        use super::Field;
        pub const SIZE: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA0_RLC0_MIDCMD_CNTL {
        use super::Field;
        pub const ALLOW_PREEMPT: Field = Field::new(0x100, 8);
        pub const COPY_MODE: Field = Field::new(0x2, 1);
        pub const DATA_VALID: Field = Field::new(0x1, 0);
        pub const SPLIT_STATE: Field = Field::new(0xf0, 4);
    }
    pub mod SDMA0_RLC0_MIDCMD_DATA0 {
        use super::Field;
        pub const DATA0: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_MIDCMD_DATA1 {
        use super::Field;
        pub const DATA1: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_MIDCMD_DATA2 {
        use super::Field;
        pub const DATA2: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_MIDCMD_DATA3 {
        use super::Field;
        pub const DATA3: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_MIDCMD_DATA4 {
        use super::Field;
        pub const DATA4: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_MIDCMD_DATA5 {
        use super::Field;
        pub const DATA5: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_PREEMPT {
        use super::Field;
        pub const IB_PREEMPT: Field = Field::new(0x1, 0);
    }
    pub mod SDMA0_RLC0_RB_BASE {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_RB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffff, 0);
    }
    pub mod SDMA0_RLC0_RB_CNTL {
        use super::Field;
        pub const RB_ENABLE: Field = Field::new(0x1, 0);
        pub const RB_PRIV: Field = Field::new(0x800000, 23);
        pub const RB_SIZE: Field = Field::new(0x3e, 1);
        pub const RB_SWAP_ENABLE: Field = Field::new(0x200, 9);
        pub const RB_VMID: Field = Field::new(0xf000000, 24);
        pub const RPTR_WRITEBACK_ENABLE: Field = Field::new(0x1000, 12);
        pub const RPTR_WRITEBACK_SWAP_ENABLE: Field = Field::new(0x2000, 13);
        pub const RPTR_WRITEBACK_TIMER: Field = Field::new(0x1f0000, 16);
    }
    pub mod SDMA0_RLC0_RB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC0_RB_RPTR_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_RB_RPTR_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC0_RB_WPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC0_RB_WPTR_POLL_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC0_RB_WPTR_POLL_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC0_RB_WPTR_POLL_CNTL {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const F32_POLL_ENABLE: Field = Field::new(0x4, 2);
        pub const FREQUENCY: Field = Field::new(0xfff0, 4);
        pub const IDLE_POLL_COUNT: Field = Field::new(0xffff0000, 16);
        pub const SWAP_ENABLE: Field = Field::new(0x2, 1);
    }
    pub mod SDMA0_RLC0_SKIP_CNTL {
        use super::Field;
        pub const SKIP_COUNT: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA0_RLC0_VIRTUAL_ADDR {
        use super::Field;
        pub const ATC: Field = Field::new(0x1, 0);
        pub const INVAL: Field = Field::new(0x2, 1);
        pub const PTR32: Field = Field::new(0x10, 4);
        pub const SHARED_BASE: Field = Field::new(0x700, 8);
        pub const VM_HOLE: Field = Field::new(0x40000000, 30);
    }
    pub mod SDMA0_RLC0_WATERMARK {
        use super::Field;
        pub const RD_OUTSTANDING: Field = Field::new(0xfff, 0);
        pub const WR_OUTSTANDING: Field = Field::new(0x1ff0000, 16);
    }
    pub mod SDMA0_RLC1_APE1_CNTL {
        use super::Field;
        pub const BASE: Field = Field::new(0xffff, 0);
        pub const LIMIT: Field = Field::new(0xffff0000, 16);
    }
    pub mod SDMA0_RLC1_CONTEXT_STATUS {
        use super::Field;
        pub const CTXSW_ABLE: Field = Field::new(0x80, 7);
        pub const CTXSW_READY: Field = Field::new(0x100, 8);
        pub const EXCEPTION: Field = Field::new(0x70, 4);
        pub const EXPIRED: Field = Field::new(0x8, 3);
        pub const IDLE: Field = Field::new(0x4, 2);
        pub const PREEMPTED: Field = Field::new(0x200, 9);
        pub const PREEMPT_DISABLE: Field = Field::new(0x400, 10);
        pub const SELECTED: Field = Field::new(0x1, 0);
    }
    pub mod SDMA0_RLC1_CSA_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_CSA_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC1_DOORBELL {
        use super::Field;
        pub const CAPTURED: Field = Field::new(0x40000000, 30);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const OFFSET: Field = Field::new(0x1fffff, 0);
    }
    pub mod SDMA0_RLC1_DOORBELL_LOG {
        use super::Field;
        pub const BE_ERROR: Field = Field::new(0x1, 0);
        pub const DATA: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC1_DUMMY_REG {
        use super::Field;
        pub const DUMMY: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_IB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_IB_BASE_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffe0, 5);
    }
    pub mod SDMA0_RLC1_IB_CNTL {
        use super::Field;
        pub const CMD_VMID: Field = Field::new(0xf0000, 16);
        pub const IB_ENABLE: Field = Field::new(0x1, 0);
        pub const IB_SWAP_ENABLE: Field = Field::new(0x10, 4);
        pub const SWITCH_INSIDE_IB: Field = Field::new(0x100, 8);
    }
    pub mod SDMA0_RLC1_IB_OFFSET {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA0_RLC1_IB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA0_RLC1_IB_SIZE {
        use super::Field;
        pub const SIZE: Field = Field::new(0xfffff, 0);
    }
    pub mod SDMA0_RLC1_IB_SUB_REMAIN {
        use super::Field;
        pub const SIZE: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA0_RLC1_MIDCMD_CNTL {
        use super::Field;
        pub const ALLOW_PREEMPT: Field = Field::new(0x100, 8);
        pub const COPY_MODE: Field = Field::new(0x2, 1);
        pub const DATA_VALID: Field = Field::new(0x1, 0);
        pub const SPLIT_STATE: Field = Field::new(0xf0, 4);
    }
    pub mod SDMA0_RLC1_MIDCMD_DATA0 {
        use super::Field;
        pub const DATA0: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_MIDCMD_DATA1 {
        use super::Field;
        pub const DATA1: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_MIDCMD_DATA2 {
        use super::Field;
        pub const DATA2: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_MIDCMD_DATA3 {
        use super::Field;
        pub const DATA3: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_MIDCMD_DATA4 {
        use super::Field;
        pub const DATA4: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_MIDCMD_DATA5 {
        use super::Field;
        pub const DATA5: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_PREEMPT {
        use super::Field;
        pub const IB_PREEMPT: Field = Field::new(0x1, 0);
    }
    pub mod SDMA0_RLC1_RB_BASE {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_RB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffff, 0);
    }
    pub mod SDMA0_RLC1_RB_CNTL {
        use super::Field;
        pub const RB_ENABLE: Field = Field::new(0x1, 0);
        pub const RB_PRIV: Field = Field::new(0x800000, 23);
        pub const RB_SIZE: Field = Field::new(0x3e, 1);
        pub const RB_SWAP_ENABLE: Field = Field::new(0x200, 9);
        pub const RB_VMID: Field = Field::new(0xf000000, 24);
        pub const RPTR_WRITEBACK_ENABLE: Field = Field::new(0x1000, 12);
        pub const RPTR_WRITEBACK_SWAP_ENABLE: Field = Field::new(0x2000, 13);
        pub const RPTR_WRITEBACK_TIMER: Field = Field::new(0x1f0000, 16);
    }
    pub mod SDMA0_RLC1_RB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC1_RB_RPTR_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_RB_RPTR_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC1_RB_WPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC1_RB_WPTR_POLL_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_RLC1_RB_WPTR_POLL_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA0_RLC1_RB_WPTR_POLL_CNTL {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const F32_POLL_ENABLE: Field = Field::new(0x4, 2);
        pub const FREQUENCY: Field = Field::new(0xfff0, 4);
        pub const IDLE_POLL_COUNT: Field = Field::new(0xffff0000, 16);
        pub const SWAP_ENABLE: Field = Field::new(0x2, 1);
    }
    pub mod SDMA0_RLC1_SKIP_CNTL {
        use super::Field;
        pub const SKIP_COUNT: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA0_RLC1_VIRTUAL_ADDR {
        use super::Field;
        pub const ATC: Field = Field::new(0x1, 0);
        pub const INVAL: Field = Field::new(0x2, 1);
        pub const PTR32: Field = Field::new(0x10, 4);
        pub const SHARED_BASE: Field = Field::new(0x700, 8);
        pub const VM_HOLE: Field = Field::new(0x40000000, 30);
    }
    pub mod SDMA0_RLC1_WATERMARK {
        use super::Field;
        pub const RD_OUTSTANDING: Field = Field::new(0xfff, 0);
        pub const WR_OUTSTANDING: Field = Field::new(0x1ff0000, 16);
    }
    pub mod SDMA0_SEM_WAIT_FAIL_TIMER_CNTL {
        use super::Field;
        pub const TIMER: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_STATUS1_REG {
        use super::Field;
        pub const CE_AFIFO_FULL: Field = Field::new(0x400, 10);
        pub const CE_CMD_IDLE: Field = Field::new(0x200, 9);
        pub const CE_DST_IDLE: Field = Field::new(0x40, 6);
        pub const CE_INFO1_FULL: Field = Field::new(0x4000, 14);
        pub const CE_INFO_FULL: Field = Field::new(0x2000, 13);
        pub const CE_IN_IDLE: Field = Field::new(0x20, 5);
        pub const CE_OUT_IDLE: Field = Field::new(0x10, 4);
        pub const CE_RD_STALL: Field = Field::new(0x20000, 17);
        pub const CE_RREQ_IDLE: Field = Field::new(0x8, 3);
        pub const CE_SPLIT_IDLE: Field = Field::new(0x4, 2);
        pub const CE_WREQ_IDLE: Field = Field::new(0x1, 0);
        pub const CE_WR_IDLE: Field = Field::new(0x2, 1);
        pub const CE_WR_STALL: Field = Field::new(0x40000, 18);
    }
    pub mod SDMA0_STATUS2_REG {
        use super::Field;
        pub const CMD_OP: Field = Field::new(0xffff0000, 16);
        pub const CURRENT_FCN_IDLE: Field = Field::new(0xc000, 14);
        pub const F32_INSTR_PTR: Field = Field::new(0xffc, 2);
        pub const ID: Field = Field::new(0x3, 0);
    }
    pub mod SDMA0_STATUS_REG {
        use super::Field;
        pub const BLOCK_IDLE: Field = Field::new(0x100, 8);
        pub const CONTEXT_EMPTY: Field = Field::new(0x8000, 15);
        pub const DELTA_RPTR_EMPTY: Field = Field::new(0x100000, 20);
        pub const DELTA_RPTR_FULL: Field = Field::new(0x10000, 16);
        pub const EX_IDLE: Field = Field::new(0x400, 10);
        pub const EX_IDLE_POLL_TIMER_EXPIRE: Field = Field::new(0x800, 11);
        pub const IB_CMD_FULL: Field = Field::new(0x80, 7);
        pub const IB_CMD_IDLE: Field = Field::new(0x40, 6);
        pub const IB_MC_RREQ_IDLE: Field = Field::new(0x40000, 18);
        pub const IDLE: Field = Field::new(0x1, 0);
        pub const INSIDE_IB: Field = Field::new(0x200, 9);
        pub const INT_IDLE: Field = Field::new(0x40000000, 30);
        pub const INT_REQ_STALL: Field = Field::new(0x80000000, 31);
        pub const MC_RD_IDLE: Field = Field::new(0x80000, 19);
        pub const MC_RD_NO_POLL_IDLE: Field = Field::new(0x400000, 22);
        pub const MC_RD_RET_STALL: Field = Field::new(0x200000, 21);
        pub const MC_WR_IDLE: Field = Field::new(0x2000, 13);
        pub const PACKET_READY: Field = Field::new(0x1000, 12);
        pub const PREV_CMD_IDLE: Field = Field::new(0x2000000, 25);
        pub const RB_CMD_FULL: Field = Field::new(0x20, 5);
        pub const RB_CMD_IDLE: Field = Field::new(0x10, 4);
        pub const RB_EMPTY: Field = Field::new(0x4, 2);
        pub const RB_FULL: Field = Field::new(0x8, 3);
        pub const RB_MC_RREQ_IDLE: Field = Field::new(0x20000, 17);
        pub const REG_IDLE: Field = Field::new(0x2, 1);
        pub const SEM_IDLE: Field = Field::new(0x4000000, 26);
        pub const SEM_REQ_STALL: Field = Field::new(0x8000000, 27);
        pub const SEM_RESP_STATE: Field = Field::new(0x30000000, 28);
        pub const SRBM_IDLE: Field = Field::new(0x4000, 14);
    }
    pub mod SDMA0_TILING_CONFIG {
        use super::Field;
        pub const PIPE_INTERLEAVE_SIZE: Field = Field::new(0x70, 4);
    }
    pub mod SDMA0_UCODE_ADDR {
        use super::Field;
        pub const VALUE: Field = Field::new(0x1fff, 0);
    }
    pub mod SDMA0_UCODE_DATA {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_VERSION {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffff, 0);
    }
    pub mod SDMA0_VF_ENABLE {
        use super::Field;
        pub const VF_ENABLE: Field = Field::new(0x1, 0);
    }
    pub mod SDMA0_VIRT_RESET_REQ {
        use super::Field;
        pub const PF: Field = Field::new(0x80000000, 31);
        pub const VF: Field = Field::new(0xffff, 0);
    }
    pub mod SDMA0_VM_CNTL {
        use super::Field;
        pub const CMD: Field = Field::new(0xf, 0);
    }
    pub mod SDMA0_VM_CTX_CNTL {
        use super::Field;
        pub const PRIV: Field = Field::new(0x1, 0);
        pub const VMID: Field = Field::new(0xf0, 4);
    }
    pub mod SDMA0_VM_CTX_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA0_VM_CTX_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_ACTIVE_FCN_ID {
        use super::Field;
        pub const VF: Field = Field::new(0x80000000, 31);
        pub const VFID: Field = Field::new(0xf, 0);
    }
    pub mod SDMA1_ATOMIC_CNTL {
        use super::Field;
        pub const ATOMIC_RTN_INT_ENABLE: Field = Field::new(0x80000000, 31);
        pub const LOOP_TIMER: Field = Field::new(0x7fffffff, 0);
    }
    pub mod SDMA1_ATOMIC_PREOP_HI {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_ATOMIC_PREOP_LO {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_BA_THRESHOLD {
        use super::Field;
        pub const READ_THRES: Field = Field::new(0x3ff, 0);
        pub const WRITE_THRES: Field = Field::new(0x3ff0000, 16);
    }
    pub mod SDMA1_CHICKEN_BITS {
        use super::Field;
        pub const CE_AFIFO_WATERMARK: Field = Field::new(0xc000000, 26);
        pub const CE_DFIFO_WATERMARK: Field = Field::new(0x30000000, 28);
        pub const CE_LFIFO_WATERMARK: Field = Field::new(0xc0000000, 30);
        pub const CG_STATUS_OUTPUT: Field = Field::new(0x800000, 23);
        pub const COPY_EFFICIENCY_ENABLE: Field = Field::new(0x1, 0);
        pub const COPY_OVERLAP_ENABLE: Field = Field::new(0x10000, 16);
        pub const SRBM_POLL_RETRYING: Field = Field::new(0x100000, 20);
        pub const STALL_ON_NO_FREE_DATA_BUFFER_ENABLE: Field = Field::new(0x4, 2);
        pub const STALL_ON_TRANS_FULL_ENABLE: Field = Field::new(0x2, 1);
    }
    pub mod SDMA1_CLK_CTRL {
        use super::Field;
        pub const OFF_HYSTERESIS: Field = Field::new(0xff0, 4);
        pub const ON_DELAY: Field = Field::new(0xf, 0);
        pub const SOFT_OVERRIDE0: Field = Field::new(0x80000000, 31);
        pub const SOFT_OVERRIDE1: Field = Field::new(0x40000000, 30);
        pub const SOFT_OVERRIDE2: Field = Field::new(0x20000000, 29);
        pub const SOFT_OVERRIDE3: Field = Field::new(0x10000000, 28);
        pub const SOFT_OVERRIDE4: Field = Field::new(0x8000000, 27);
        pub const SOFT_OVERRIDE5: Field = Field::new(0x4000000, 26);
        pub const SOFT_OVERRIDE6: Field = Field::new(0x2000000, 25);
        pub const SOFT_OVERRIDE7: Field = Field::new(0x1000000, 24);
    }
    pub mod SDMA1_CNTL {
        use super::Field;
        pub const ATC_L1_ENABLE: Field = Field::new(0x2, 1);
        pub const AUTO_CTXSW_ENABLE: Field = Field::new(0x40000, 18);
        pub const CTXEMPTY_INT_ENABLE: Field = Field::new(0x10000000, 28);
        pub const DATA_SWAP_ENABLE: Field = Field::new(0x8, 3);
        pub const FENCE_SWAP_ENABLE: Field = Field::new(0x10, 4);
        pub const FROZEN_INT_ENABLE: Field = Field::new(0x20000000, 29);
        pub const IB_PREEMPT_INT_ENABLE: Field = Field::new(0x40000000, 30);
        pub const MC_RDREQ_CREDIT: Field = Field::new(0xfc00000, 22);
        pub const MC_WRREQ_CREDIT: Field = Field::new(0x1f800, 11);
        pub const MIDCMD_PREEMPT_ENABLE: Field = Field::new(0x20, 5);
        pub const MIDCMD_WORLDSWITCH_ENABLE: Field = Field::new(0x20000, 17);
        pub const SEM_WAIT_INT_ENABLE: Field = Field::new(0x4, 2);
        pub const TRAP_ENABLE: Field = Field::new(0x1, 0);
    }
    pub mod SDMA1_CONFIG {
        use super::Field;
        pub const SDMA_RDREQ_URG: Field = Field::new(0xf00, 8);
        pub const SDMA_REQ_TRAN: Field = Field::new(0x10000, 16);
    }
    pub mod SDMA1_CONTEXT_REG_TYPE0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xfff00000, 20);
        pub const SDMA1_GFX_CONTEXT_CNTL: Field = Field::new(0x80000, 19);
        pub const SDMA1_GFX_CONTEXT_STATUS: Field = Field::new(0x20000, 17);
        pub const SDMA1_GFX_DOORBELL: Field = Field::new(0x40000, 18);
        pub const SDMA1_GFX_IB_BASE_HI: Field = Field::new(0x4000, 14);
        pub const SDMA1_GFX_IB_BASE_LO: Field = Field::new(0x2000, 13);
        pub const SDMA1_GFX_IB_CNTL: Field = Field::new(0x400, 10);
        pub const SDMA1_GFX_IB_OFFSET: Field = Field::new(0x1000, 12);
        pub const SDMA1_GFX_IB_RPTR: Field = Field::new(0x800, 11);
        pub const SDMA1_GFX_IB_SIZE: Field = Field::new(0x8000, 15);
        pub const SDMA1_GFX_RB_BASE: Field = Field::new(0x2, 1);
        pub const SDMA1_GFX_RB_BASE_HI: Field = Field::new(0x4, 2);
        pub const SDMA1_GFX_RB_CNTL: Field = Field::new(0x1, 0);
        pub const SDMA1_GFX_RB_RPTR: Field = Field::new(0x8, 3);
        pub const SDMA1_GFX_RB_RPTR_ADDR_HI: Field = Field::new(0x100, 8);
        pub const SDMA1_GFX_RB_RPTR_ADDR_LO: Field = Field::new(0x200, 9);
        pub const SDMA1_GFX_RB_WPTR: Field = Field::new(0x10, 4);
        pub const SDMA1_GFX_RB_WPTR_POLL_ADDR_HI: Field = Field::new(0x40, 6);
        pub const SDMA1_GFX_RB_WPTR_POLL_ADDR_LO: Field = Field::new(0x80, 7);
        pub const SDMA1_GFX_RB_WPTR_POLL_CNTL: Field = Field::new(0x20, 5);
        pub const SDMA1_GFX_SKIP_CNTL: Field = Field::new(0x10000, 16);
    }
    pub mod SDMA1_CONTEXT_REG_TYPE1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xfffc0000, 18);
        pub const SDMA1_GFX_APE1_CNTL: Field = Field::new(0x100, 8);
        pub const SDMA1_GFX_CSA_ADDR_HI: Field = Field::new(0x2000, 13);
        pub const SDMA1_GFX_CSA_ADDR_LO: Field = Field::new(0x1000, 12);
        pub const SDMA1_GFX_DOORBELL_LOG: Field = Field::new(0x200, 9);
        pub const SDMA1_GFX_DUMMY_REG: Field = Field::new(0x20000, 17);
        pub const SDMA1_GFX_IB_SUB_REMAIN: Field = Field::new(0x8000, 15);
        pub const SDMA1_GFX_PREEMPT: Field = Field::new(0x10000, 16);
        pub const SDMA1_GFX_VIRTUAL_ADDR: Field = Field::new(0x80, 7);
        pub const SDMA1_GFX_WATERMARK: Field = Field::new(0x400, 10);
        pub const VOID_REG0: Field = Field::new(0x7f, 0);
        pub const VOID_REG2: Field = Field::new(0x800, 11);
        pub const VOID_REG3: Field = Field::new(0x4000, 14);
    }
    pub mod SDMA1_CONTEXT_REG_TYPE2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffff80, 7);
        pub const SDMA1_GFX_MIDCMD_CNTL: Field = Field::new(0x40, 6);
        pub const SDMA1_GFX_MIDCMD_DATA0: Field = Field::new(0x1, 0);
        pub const SDMA1_GFX_MIDCMD_DATA1: Field = Field::new(0x2, 1);
        pub const SDMA1_GFX_MIDCMD_DATA2: Field = Field::new(0x4, 2);
        pub const SDMA1_GFX_MIDCMD_DATA3: Field = Field::new(0x8, 3);
        pub const SDMA1_GFX_MIDCMD_DATA4: Field = Field::new(0x10, 4);
        pub const SDMA1_GFX_MIDCMD_DATA5: Field = Field::new(0x20, 5);
    }
    pub mod SDMA1_EDC_CONFIG {
        use super::Field;
        pub const DIS_EDC: Field = Field::new(0x2, 1);
        pub const ECC_INT_ENABLE: Field = Field::new(0x4, 2);
    }
    pub mod SDMA1_F32_CNTL {
        use super::Field;
        pub const DBG_SELECT_BITS: Field = Field::new(0xfc, 2);
        pub const HALT: Field = Field::new(0x1, 0);
        pub const STEP: Field = Field::new(0x2, 1);
    }
    pub mod SDMA1_FREEZE {
        use super::Field;
        pub const F32_FREEZE: Field = Field::new(0x40, 6);
        pub const FREEZE: Field = Field::new(0x10, 4);
        pub const FROZEN: Field = Field::new(0x20, 5);
    }
    pub mod SDMA1_GFX_APE1_CNTL {
        use super::Field;
        pub const BASE: Field = Field::new(0xffff, 0);
        pub const LIMIT: Field = Field::new(0xffff0000, 16);
    }
    pub mod SDMA1_GFX_CONTEXT_CNTL {
        use super::Field;
        pub const RESUME_CTX: Field = Field::new(0x10000, 16);
        pub const SESSION_SEL: Field = Field::new(0xf000000, 24);
    }
    pub mod SDMA1_GFX_CONTEXT_STATUS {
        use super::Field;
        pub const CTXSW_ABLE: Field = Field::new(0x80, 7);
        pub const CTXSW_READY: Field = Field::new(0x100, 8);
        pub const EXCEPTION: Field = Field::new(0x70, 4);
        pub const EXPIRED: Field = Field::new(0x8, 3);
        pub const IDLE: Field = Field::new(0x4, 2);
        pub const PREEMPTED: Field = Field::new(0x200, 9);
        pub const PREEMPT_DISABLE: Field = Field::new(0x400, 10);
        pub const SELECTED: Field = Field::new(0x1, 0);
    }
    pub mod SDMA1_GFX_CSA_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_CSA_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_GFX_DOORBELL {
        use super::Field;
        pub const CAPTURED: Field = Field::new(0x40000000, 30);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const OFFSET: Field = Field::new(0x1fffff, 0);
    }
    pub mod SDMA1_GFX_DOORBELL_LOG {
        use super::Field;
        pub const BE_ERROR: Field = Field::new(0x1, 0);
        pub const DATA: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_GFX_DUMMY_REG {
        use super::Field;
        pub const DUMMY: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_IB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_IB_BASE_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffe0, 5);
    }
    pub mod SDMA1_GFX_IB_CNTL {
        use super::Field;
        pub const CMD_VMID: Field = Field::new(0xf0000, 16);
        pub const IB_ENABLE: Field = Field::new(0x1, 0);
        pub const IB_SWAP_ENABLE: Field = Field::new(0x10, 4);
        pub const SWITCH_INSIDE_IB: Field = Field::new(0x100, 8);
    }
    pub mod SDMA1_GFX_IB_OFFSET {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA1_GFX_IB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA1_GFX_IB_SIZE {
        use super::Field;
        pub const SIZE: Field = Field::new(0xfffff, 0);
    }
    pub mod SDMA1_GFX_IB_SUB_REMAIN {
        use super::Field;
        pub const SIZE: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA1_GFX_MIDCMD_CNTL {
        use super::Field;
        pub const ALLOW_PREEMPT: Field = Field::new(0x100, 8);
        pub const COPY_MODE: Field = Field::new(0x2, 1);
        pub const DATA_VALID: Field = Field::new(0x1, 0);
        pub const SPLIT_STATE: Field = Field::new(0xf0, 4);
    }
    pub mod SDMA1_GFX_MIDCMD_DATA0 {
        use super::Field;
        pub const DATA0: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_MIDCMD_DATA1 {
        use super::Field;
        pub const DATA1: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_MIDCMD_DATA2 {
        use super::Field;
        pub const DATA2: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_MIDCMD_DATA3 {
        use super::Field;
        pub const DATA3: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_MIDCMD_DATA4 {
        use super::Field;
        pub const DATA4: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_MIDCMD_DATA5 {
        use super::Field;
        pub const DATA5: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_PREEMPT {
        use super::Field;
        pub const IB_PREEMPT: Field = Field::new(0x1, 0);
    }
    pub mod SDMA1_GFX_RB_BASE {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_RB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffff, 0);
    }
    pub mod SDMA1_GFX_RB_CNTL {
        use super::Field;
        pub const RB_ENABLE: Field = Field::new(0x1, 0);
        pub const RB_PRIV: Field = Field::new(0x800000, 23);
        pub const RB_SIZE: Field = Field::new(0x3e, 1);
        pub const RB_SWAP_ENABLE: Field = Field::new(0x200, 9);
        pub const RB_VMID: Field = Field::new(0xf000000, 24);
        pub const RPTR_WRITEBACK_ENABLE: Field = Field::new(0x1000, 12);
        pub const RPTR_WRITEBACK_SWAP_ENABLE: Field = Field::new(0x2000, 13);
        pub const RPTR_WRITEBACK_TIMER: Field = Field::new(0x1f0000, 16);
    }
    pub mod SDMA1_GFX_RB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_GFX_RB_RPTR_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_RB_RPTR_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_GFX_RB_WPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_GFX_RB_WPTR_POLL_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_GFX_RB_WPTR_POLL_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_GFX_RB_WPTR_POLL_CNTL {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const F32_POLL_ENABLE: Field = Field::new(0x4, 2);
        pub const FREQUENCY: Field = Field::new(0xfff0, 4);
        pub const IDLE_POLL_COUNT: Field = Field::new(0xffff0000, 16);
        pub const SWAP_ENABLE: Field = Field::new(0x2, 1);
    }
    pub mod SDMA1_GFX_SKIP_CNTL {
        use super::Field;
        pub const SKIP_COUNT: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA1_GFX_VIRTUAL_ADDR {
        use super::Field;
        pub const ATC: Field = Field::new(0x1, 0);
        pub const INVAL: Field = Field::new(0x2, 1);
        pub const PTR32: Field = Field::new(0x10, 4);
        pub const SHARED_BASE: Field = Field::new(0x700, 8);
        pub const VM_HOLE: Field = Field::new(0x40000000, 30);
    }
    pub mod SDMA1_GFX_WATERMARK {
        use super::Field;
        pub const RD_OUTSTANDING: Field = Field::new(0xfff, 0);
        pub const WR_OUTSTANDING: Field = Field::new(0x1ff0000, 16);
    }
    pub mod SDMA1_HASH {
        use super::Field;
        pub const BANK_BITS: Field = Field::new(0x70, 4);
        pub const BANK_XOR_COUNT: Field = Field::new(0x7000, 12);
        pub const CHANNEL_BITS: Field = Field::new(0x7, 0);
        pub const CHANNEL_XOR_COUNT: Field = Field::new(0x700, 8);
    }
    pub mod SDMA1_IB_OFFSET_FETCH {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA1_ID {
        use super::Field;
        pub const DEVICE_ID: Field = Field::new(0xff, 0);
    }
    pub mod SDMA1_PERFCOUNTER0_RESULT {
        use super::Field;
        pub const PERF_COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_PERFCOUNTER1_RESULT {
        use super::Field;
        pub const PERF_COUNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_PERFMON_CNTL {
        use super::Field;
        pub const PERF_CLEAR0: Field = Field::new(0x2, 1);
        pub const PERF_CLEAR1: Field = Field::new(0x200, 9);
        pub const PERF_ENABLE0: Field = Field::new(0x1, 0);
        pub const PERF_ENABLE1: Field = Field::new(0x100, 8);
        pub const PERF_SEL0: Field = Field::new(0xfc, 2);
        pub const PERF_SEL1: Field = Field::new(0xfc00, 10);
    }
    pub mod SDMA1_PERF_REG_TYPE0 {
        use super::Field;
        pub const RESERVED_31_3: Field = Field::new(0xfffffff8, 3);
        pub const SDMA1_PERFCOUNTER0_RESULT: Field = Field::new(0x2, 1);
        pub const SDMA1_PERFCOUNTER1_RESULT: Field = Field::new(0x4, 2);
        pub const SDMA1_PERFMON_CNTL: Field = Field::new(0x1, 0);
    }
    pub mod SDMA1_PHASE0_QUANTUM {
        use super::Field;
        pub const PREFER: Field = Field::new(0x40000000, 30);
        pub const UNIT: Field = Field::new(0xf, 0);
        pub const VALUE: Field = Field::new(0xffff00, 8);
    }
    pub mod SDMA1_PHASE1_QUANTUM {
        use super::Field;
        pub const PREFER: Field = Field::new(0x40000000, 30);
        pub const UNIT: Field = Field::new(0xf, 0);
        pub const VALUE: Field = Field::new(0xffff00, 8);
    }
    pub mod SDMA1_POWER_CNTL {
        use super::Field;
        pub const MEM_POWER_DELAY: Field = Field::new(0x3ff000, 12);
        pub const MEM_POWER_DS_EN: Field = Field::new(0x400, 10);
        pub const MEM_POWER_LS_EN: Field = Field::new(0x200, 9);
        pub const MEM_POWER_OVERRIDE: Field = Field::new(0x100, 8);
        pub const MEM_POWER_SD_EN: Field = Field::new(0x800, 11);
    }
    pub mod SDMA1_POWER_CNTL_IDLE {
        use super::Field;
        pub const DELAY1: Field = Field::new(0xffff, 0);
        pub const DELAY2: Field = Field::new(0xffff0000, 16);
    }
    pub mod SDMA1_PROGRAM {
        use super::Field;
        pub const STREAM: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_PUB_REG_TYPE0 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xc0000000, 30);
        pub const RESERVED_16: Field = Field::new(0x10000, 16);
        pub const RESERVED_17: Field = Field::new(0x20000, 17);
        pub const SDMA1_BA_THRESHOLD: Field = Field::new(0x8000000, 27);
        pub const SDMA1_CHICKEN_BITS: Field = Field::new(0x20, 5);
        pub const SDMA1_CLK_CTRL: Field = Field::new(0x8, 3);
        pub const SDMA1_CNTL: Field = Field::new(0x10, 4);
        pub const SDMA1_DEVICE_ID: Field = Field::new(0x10000000, 28);
        pub const SDMA1_EDC_CONFIG: Field = Field::new(0x4000000, 26);
        pub const SDMA1_F32_CNTL: Field = Field::new(0x40000, 18);
        pub const SDMA1_FREEZE: Field = Field::new(0x80000, 19);
        pub const SDMA1_HASH: Field = Field::new(0x80, 7);
        pub const SDMA1_IB_OFFSET_FETCH: Field = Field::new(0x800, 11);
        pub const SDMA1_PHASE0_QUANTUM: Field = Field::new(0x100000, 20);
        pub const SDMA1_PHASE1_QUANTUM: Field = Field::new(0x200000, 21);
        pub const SDMA1_POWER_CNTL: Field = Field::new(0x4, 2);
        pub const SDMA1_PROGRAM: Field = Field::new(0x1000, 12);
        pub const SDMA1_RB_RPTR_FETCH: Field = Field::new(0x400, 10);
        pub const SDMA1_RD_BURST_CNTL: Field = Field::new(0x8000, 15);
        pub const SDMA1_SEM_WAIT_FAIL_TIMER_CNTL: Field = Field::new(0x200, 9);
        pub const SDMA1_STATUS1_REG: Field = Field::new(0x4000, 14);
        pub const SDMA1_STATUS_REG: Field = Field::new(0x2000, 13);
        pub const SDMA1_TILING_CONFIG: Field = Field::new(0x40, 6);
        pub const SDMA1_UCODE_ADDR: Field = Field::new(0x1, 0);
        pub const SDMA1_UCODE_DATA: Field = Field::new(0x2, 1);
        pub const SDMA1_VERSION: Field = Field::new(0x20000000, 29);
        pub const VOID_REG0: Field = Field::new(0x3c00000, 22);
    }
    pub mod SDMA1_PUB_REG_TYPE1 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xfffff800, 11);
        pub const SDMA1_ACTIVE_FCN_ID: Field = Field::new(0x10, 4);
        pub const SDMA1_ATOMIC_CNTL: Field = Field::new(0x100, 8);
        pub const SDMA1_ATOMIC_PREOP_HI: Field = Field::new(0x400, 10);
        pub const SDMA1_ATOMIC_PREOP_LO: Field = Field::new(0x200, 9);
        pub const SDMA1_STATUS2_REG: Field = Field::new(0x8, 3);
        pub const SDMA1_VF_ENABLE: Field = Field::new(0x80, 7);
        pub const SDMA1_VIRT_RESET_REQ: Field = Field::new(0x40, 6);
        pub const SDMA1_VM_CNTL: Field = Field::new(0x1, 0);
        pub const SDMA1_VM_CTX_CNTL: Field = Field::new(0x20, 5);
        pub const SDMA1_VM_CTX_HI: Field = Field::new(0x4, 2);
        pub const SDMA1_VM_CTX_LO: Field = Field::new(0x2, 1);
    }
    pub mod SDMA1_RB_RPTR_FETCH {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RD_BURST_CNTL {
        use super::Field;
        pub const RD_BURST: Field = Field::new(0x3, 0);
    }
    pub mod SDMA1_RLC0_APE1_CNTL {
        use super::Field;
        pub const BASE: Field = Field::new(0xffff, 0);
        pub const LIMIT: Field = Field::new(0xffff0000, 16);
    }
    pub mod SDMA1_RLC0_CONTEXT_STATUS {
        use super::Field;
        pub const CTXSW_ABLE: Field = Field::new(0x80, 7);
        pub const CTXSW_READY: Field = Field::new(0x100, 8);
        pub const EXCEPTION: Field = Field::new(0x70, 4);
        pub const EXPIRED: Field = Field::new(0x8, 3);
        pub const IDLE: Field = Field::new(0x4, 2);
        pub const PREEMPTED: Field = Field::new(0x200, 9);
        pub const PREEMPT_DISABLE: Field = Field::new(0x400, 10);
        pub const SELECTED: Field = Field::new(0x1, 0);
    }
    pub mod SDMA1_RLC0_CSA_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_CSA_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC0_DOORBELL {
        use super::Field;
        pub const CAPTURED: Field = Field::new(0x40000000, 30);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const OFFSET: Field = Field::new(0x1fffff, 0);
    }
    pub mod SDMA1_RLC0_DOORBELL_LOG {
        use super::Field;
        pub const BE_ERROR: Field = Field::new(0x1, 0);
        pub const DATA: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC0_DUMMY_REG {
        use super::Field;
        pub const DUMMY: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_IB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_IB_BASE_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffe0, 5);
    }
    pub mod SDMA1_RLC0_IB_CNTL {
        use super::Field;
        pub const CMD_VMID: Field = Field::new(0xf0000, 16);
        pub const IB_ENABLE: Field = Field::new(0x1, 0);
        pub const IB_SWAP_ENABLE: Field = Field::new(0x10, 4);
        pub const SWITCH_INSIDE_IB: Field = Field::new(0x100, 8);
    }
    pub mod SDMA1_RLC0_IB_OFFSET {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA1_RLC0_IB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA1_RLC0_IB_SIZE {
        use super::Field;
        pub const SIZE: Field = Field::new(0xfffff, 0);
    }
    pub mod SDMA1_RLC0_IB_SUB_REMAIN {
        use super::Field;
        pub const SIZE: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA1_RLC0_MIDCMD_CNTL {
        use super::Field;
        pub const ALLOW_PREEMPT: Field = Field::new(0x100, 8);
        pub const COPY_MODE: Field = Field::new(0x2, 1);
        pub const DATA_VALID: Field = Field::new(0x1, 0);
        pub const SPLIT_STATE: Field = Field::new(0xf0, 4);
    }
    pub mod SDMA1_RLC0_MIDCMD_DATA0 {
        use super::Field;
        pub const DATA0: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_MIDCMD_DATA1 {
        use super::Field;
        pub const DATA1: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_MIDCMD_DATA2 {
        use super::Field;
        pub const DATA2: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_MIDCMD_DATA3 {
        use super::Field;
        pub const DATA3: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_MIDCMD_DATA4 {
        use super::Field;
        pub const DATA4: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_MIDCMD_DATA5 {
        use super::Field;
        pub const DATA5: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_PREEMPT {
        use super::Field;
        pub const IB_PREEMPT: Field = Field::new(0x1, 0);
    }
    pub mod SDMA1_RLC0_RB_BASE {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_RB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffff, 0);
    }
    pub mod SDMA1_RLC0_RB_CNTL {
        use super::Field;
        pub const RB_ENABLE: Field = Field::new(0x1, 0);
        pub const RB_PRIV: Field = Field::new(0x800000, 23);
        pub const RB_SIZE: Field = Field::new(0x3e, 1);
        pub const RB_SWAP_ENABLE: Field = Field::new(0x200, 9);
        pub const RB_VMID: Field = Field::new(0xf000000, 24);
        pub const RPTR_WRITEBACK_ENABLE: Field = Field::new(0x1000, 12);
        pub const RPTR_WRITEBACK_SWAP_ENABLE: Field = Field::new(0x2000, 13);
        pub const RPTR_WRITEBACK_TIMER: Field = Field::new(0x1f0000, 16);
    }
    pub mod SDMA1_RLC0_RB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC0_RB_RPTR_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_RB_RPTR_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC0_RB_WPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC0_RB_WPTR_POLL_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC0_RB_WPTR_POLL_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC0_RB_WPTR_POLL_CNTL {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const F32_POLL_ENABLE: Field = Field::new(0x4, 2);
        pub const FREQUENCY: Field = Field::new(0xfff0, 4);
        pub const IDLE_POLL_COUNT: Field = Field::new(0xffff0000, 16);
        pub const SWAP_ENABLE: Field = Field::new(0x2, 1);
    }
    pub mod SDMA1_RLC0_SKIP_CNTL {
        use super::Field;
        pub const SKIP_COUNT: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA1_RLC0_VIRTUAL_ADDR {
        use super::Field;
        pub const ATC: Field = Field::new(0x1, 0);
        pub const INVAL: Field = Field::new(0x2, 1);
        pub const PTR32: Field = Field::new(0x10, 4);
        pub const SHARED_BASE: Field = Field::new(0x700, 8);
        pub const VM_HOLE: Field = Field::new(0x40000000, 30);
    }
    pub mod SDMA1_RLC0_WATERMARK {
        use super::Field;
        pub const RD_OUTSTANDING: Field = Field::new(0xfff, 0);
        pub const WR_OUTSTANDING: Field = Field::new(0x1ff0000, 16);
    }
    pub mod SDMA1_RLC1_APE1_CNTL {
        use super::Field;
        pub const BASE: Field = Field::new(0xffff, 0);
        pub const LIMIT: Field = Field::new(0xffff0000, 16);
    }
    pub mod SDMA1_RLC1_CONTEXT_STATUS {
        use super::Field;
        pub const CTXSW_ABLE: Field = Field::new(0x80, 7);
        pub const CTXSW_READY: Field = Field::new(0x100, 8);
        pub const EXCEPTION: Field = Field::new(0x70, 4);
        pub const EXPIRED: Field = Field::new(0x8, 3);
        pub const IDLE: Field = Field::new(0x4, 2);
        pub const PREEMPTED: Field = Field::new(0x200, 9);
        pub const PREEMPT_DISABLE: Field = Field::new(0x400, 10);
        pub const SELECTED: Field = Field::new(0x1, 0);
    }
    pub mod SDMA1_RLC1_CSA_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_CSA_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC1_DOORBELL {
        use super::Field;
        pub const CAPTURED: Field = Field::new(0x40000000, 30);
        pub const ENABLE: Field = Field::new(0x10000000, 28);
        pub const OFFSET: Field = Field::new(0x1fffff, 0);
    }
    pub mod SDMA1_RLC1_DOORBELL_LOG {
        use super::Field;
        pub const BE_ERROR: Field = Field::new(0x1, 0);
        pub const DATA: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC1_DUMMY_REG {
        use super::Field;
        pub const DUMMY: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_IB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_IB_BASE_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffe0, 5);
    }
    pub mod SDMA1_RLC1_IB_CNTL {
        use super::Field;
        pub const CMD_VMID: Field = Field::new(0xf0000, 16);
        pub const IB_ENABLE: Field = Field::new(0x1, 0);
        pub const IB_SWAP_ENABLE: Field = Field::new(0x10, 4);
        pub const SWITCH_INSIDE_IB: Field = Field::new(0x100, 8);
    }
    pub mod SDMA1_RLC1_IB_OFFSET {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA1_RLC1_IB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3ffffc, 2);
    }
    pub mod SDMA1_RLC1_IB_SIZE {
        use super::Field;
        pub const SIZE: Field = Field::new(0xfffff, 0);
    }
    pub mod SDMA1_RLC1_IB_SUB_REMAIN {
        use super::Field;
        pub const SIZE: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA1_RLC1_MIDCMD_CNTL {
        use super::Field;
        pub const ALLOW_PREEMPT: Field = Field::new(0x100, 8);
        pub const COPY_MODE: Field = Field::new(0x2, 1);
        pub const DATA_VALID: Field = Field::new(0x1, 0);
        pub const SPLIT_STATE: Field = Field::new(0xf0, 4);
    }
    pub mod SDMA1_RLC1_MIDCMD_DATA0 {
        use super::Field;
        pub const DATA0: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_MIDCMD_DATA1 {
        use super::Field;
        pub const DATA1: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_MIDCMD_DATA2 {
        use super::Field;
        pub const DATA2: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_MIDCMD_DATA3 {
        use super::Field;
        pub const DATA3: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_MIDCMD_DATA4 {
        use super::Field;
        pub const DATA4: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_MIDCMD_DATA5 {
        use super::Field;
        pub const DATA5: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_PREEMPT {
        use super::Field;
        pub const IB_PREEMPT: Field = Field::new(0x1, 0);
    }
    pub mod SDMA1_RLC1_RB_BASE {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_RB_BASE_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffff, 0);
    }
    pub mod SDMA1_RLC1_RB_CNTL {
        use super::Field;
        pub const RB_ENABLE: Field = Field::new(0x1, 0);
        pub const RB_PRIV: Field = Field::new(0x800000, 23);
        pub const RB_SIZE: Field = Field::new(0x3e, 1);
        pub const RB_SWAP_ENABLE: Field = Field::new(0x200, 9);
        pub const RB_VMID: Field = Field::new(0xf000000, 24);
        pub const RPTR_WRITEBACK_ENABLE: Field = Field::new(0x1000, 12);
        pub const RPTR_WRITEBACK_SWAP_ENABLE: Field = Field::new(0x2000, 13);
        pub const RPTR_WRITEBACK_TIMER: Field = Field::new(0x1f0000, 16);
    }
    pub mod SDMA1_RLC1_RB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC1_RB_RPTR_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_RB_RPTR_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC1_RB_WPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC1_RB_WPTR_POLL_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_RLC1_RB_WPTR_POLL_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA1_RLC1_RB_WPTR_POLL_CNTL {
        use super::Field;
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const F32_POLL_ENABLE: Field = Field::new(0x4, 2);
        pub const FREQUENCY: Field = Field::new(0xfff0, 4);
        pub const IDLE_POLL_COUNT: Field = Field::new(0xffff0000, 16);
        pub const SWAP_ENABLE: Field = Field::new(0x2, 1);
    }
    pub mod SDMA1_RLC1_SKIP_CNTL {
        use super::Field;
        pub const SKIP_COUNT: Field = Field::new(0x3fff, 0);
    }
    pub mod SDMA1_RLC1_VIRTUAL_ADDR {
        use super::Field;
        pub const ATC: Field = Field::new(0x1, 0);
        pub const INVAL: Field = Field::new(0x2, 1);
        pub const PTR32: Field = Field::new(0x10, 4);
        pub const SHARED_BASE: Field = Field::new(0x700, 8);
        pub const VM_HOLE: Field = Field::new(0x40000000, 30);
    }
    pub mod SDMA1_RLC1_WATERMARK {
        use super::Field;
        pub const RD_OUTSTANDING: Field = Field::new(0xfff, 0);
        pub const WR_OUTSTANDING: Field = Field::new(0x1ff0000, 16);
    }
    pub mod SDMA1_SEM_WAIT_FAIL_TIMER_CNTL {
        use super::Field;
        pub const TIMER: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_STATUS1_REG {
        use super::Field;
        pub const CE_AFIFO_FULL: Field = Field::new(0x400, 10);
        pub const CE_CMD_IDLE: Field = Field::new(0x200, 9);
        pub const CE_DST_IDLE: Field = Field::new(0x40, 6);
        pub const CE_INFO1_FULL: Field = Field::new(0x4000, 14);
        pub const CE_INFO_FULL: Field = Field::new(0x2000, 13);
        pub const CE_IN_IDLE: Field = Field::new(0x20, 5);
        pub const CE_OUT_IDLE: Field = Field::new(0x10, 4);
        pub const CE_RD_STALL: Field = Field::new(0x20000, 17);
        pub const CE_RREQ_IDLE: Field = Field::new(0x8, 3);
        pub const CE_SPLIT_IDLE: Field = Field::new(0x4, 2);
        pub const CE_WREQ_IDLE: Field = Field::new(0x1, 0);
        pub const CE_WR_IDLE: Field = Field::new(0x2, 1);
        pub const CE_WR_STALL: Field = Field::new(0x40000, 18);
    }
    pub mod SDMA1_STATUS2_REG {
        use super::Field;
        pub const CMD_OP: Field = Field::new(0xffff0000, 16);
        pub const CURRENT_FCN_IDLE: Field = Field::new(0xc000, 14);
        pub const F32_INSTR_PTR: Field = Field::new(0xffc, 2);
        pub const ID: Field = Field::new(0x3, 0);
    }
    pub mod SDMA1_STATUS_REG {
        use super::Field;
        pub const BLOCK_IDLE: Field = Field::new(0x100, 8);
        pub const CONTEXT_EMPTY: Field = Field::new(0x8000, 15);
        pub const DELTA_RPTR_EMPTY: Field = Field::new(0x100000, 20);
        pub const DELTA_RPTR_FULL: Field = Field::new(0x10000, 16);
        pub const EX_IDLE: Field = Field::new(0x400, 10);
        pub const EX_IDLE_POLL_TIMER_EXPIRE: Field = Field::new(0x800, 11);
        pub const IB_CMD_FULL: Field = Field::new(0x80, 7);
        pub const IB_CMD_IDLE: Field = Field::new(0x40, 6);
        pub const IB_MC_RREQ_IDLE: Field = Field::new(0x40000, 18);
        pub const IDLE: Field = Field::new(0x1, 0);
        pub const INSIDE_IB: Field = Field::new(0x200, 9);
        pub const INT_IDLE: Field = Field::new(0x40000000, 30);
        pub const INT_REQ_STALL: Field = Field::new(0x80000000, 31);
        pub const MC_RD_IDLE: Field = Field::new(0x80000, 19);
        pub const MC_RD_NO_POLL_IDLE: Field = Field::new(0x400000, 22);
        pub const MC_RD_RET_STALL: Field = Field::new(0x200000, 21);
        pub const MC_WR_IDLE: Field = Field::new(0x2000, 13);
        pub const PACKET_READY: Field = Field::new(0x1000, 12);
        pub const PREV_CMD_IDLE: Field = Field::new(0x2000000, 25);
        pub const RB_CMD_FULL: Field = Field::new(0x20, 5);
        pub const RB_CMD_IDLE: Field = Field::new(0x10, 4);
        pub const RB_EMPTY: Field = Field::new(0x4, 2);
        pub const RB_FULL: Field = Field::new(0x8, 3);
        pub const RB_MC_RREQ_IDLE: Field = Field::new(0x20000, 17);
        pub const REG_IDLE: Field = Field::new(0x2, 1);
        pub const SEM_IDLE: Field = Field::new(0x4000000, 26);
        pub const SEM_REQ_STALL: Field = Field::new(0x8000000, 27);
        pub const SEM_RESP_STATE: Field = Field::new(0x30000000, 28);
        pub const SRBM_IDLE: Field = Field::new(0x4000, 14);
    }
    pub mod SDMA1_TILING_CONFIG {
        use super::Field;
        pub const PIPE_INTERLEAVE_SIZE: Field = Field::new(0x70, 4);
    }
    pub mod SDMA1_UCODE_ADDR {
        use super::Field;
        pub const VALUE: Field = Field::new(0x1fff, 0);
    }
    pub mod SDMA1_UCODE_DATA {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_VERSION {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffff, 0);
    }
    pub mod SDMA1_VF_ENABLE {
        use super::Field;
        pub const VF_ENABLE: Field = Field::new(0x1, 0);
    }
    pub mod SDMA1_VIRT_RESET_REQ {
        use super::Field;
        pub const PF: Field = Field::new(0x80000000, 31);
        pub const VF: Field = Field::new(0xffff, 0);
    }
    pub mod SDMA1_VM_CNTL {
        use super::Field;
        pub const CMD: Field = Field::new(0xf, 0);
    }
    pub mod SDMA1_VM_CTX_CNTL {
        use super::Field;
        pub const PRIV: Field = Field::new(0x1, 0);
        pub const VMID: Field = Field::new(0xf0, 4);
    }
    pub mod SDMA1_VM_CTX_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA1_VM_CTX_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod SDMA_CONFIG {
        use super::Field;
        pub const SDMA_RDREQ_URG: Field = Field::new(0xf00, 8);
        pub const SDMA_REQ_TRAN: Field = Field::new(0x10000, 16);
    }
    pub mod SDMA_PGFSM_CONFIG {
        use super::Field;
        pub const FSM_ADDR: Field = Field::new(0xff, 0);
        pub const P1_SELECT: Field = Field::new(0x400, 10);
        pub const P2_SELECT: Field = Field::new(0x800, 11);
        pub const POWER_DOWN: Field = Field::new(0x100, 8);
        pub const POWER_UP: Field = Field::new(0x200, 9);
        pub const READ: Field = Field::new(0x2000, 13);
        pub const REG_ADDR: Field = Field::new(0xf0000000, 28);
        pub const SRBM_OVERRIDE: Field = Field::new(0x8000000, 27);
        pub const WRITE: Field = Field::new(0x1000, 12);
    }
    pub mod SDMA_PGFSM_READ {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffff, 0);
    }
    pub mod SDMA_PGFSM_WRITE {
        use super::Field;
        pub const VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod SDMA_POWER_GATING {
        use super::Field;
        pub const AUTOMATIC_STATUS_ENABLE: Field = Field::new(0x2, 1);
        pub const PG_CNTL_ENABLE: Field = Field::new(0x1, 0);
        pub const PG_CNTL_STATUS: Field = Field::new(0x30, 4);
        pub const PG_STATE_VALID: Field = Field::new(0x4, 2);
        pub const POWER_OFF_DELAY: Field = Field::new(0xfff00, 8);
        pub const POWER_ON_DELAY: Field = Field::new(0xfff00000, 20);
        pub const SDMA0_ON_CONDITION: Field = Field::new(0x40, 6);
        pub const SDMA1_ON_CONDITION: Field = Field::new(0x80, 7);
    }
    pub mod SEM_ACTIVE_FCN_ID {
        use super::Field;
        pub const VF: Field = Field::new(0x80000000, 31);
        pub const VFID: Field = Field::new(0xf, 0);
    }
    pub mod SEM_CHICKEN_BITS {
        use super::Field;
        pub const CHECK_COUNTER_EN: Field = Field::new(0x4, 2);
        pub const ECC_BEHAVIOR: Field = Field::new(0x18, 3);
        pub const ENTRY_PIPELINE_EN: Field = Field::new(0x2, 1);
        pub const IDLE_COUNTER_INDEX: Field = Field::new(0xf00, 8);
        pub const VMID_PIPELINE_EN: Field = Field::new(0x1, 0);
    }
    pub mod SEM_EDC_CONFIG {
        use super::Field;
        pub const DIS_EDC: Field = Field::new(0x2, 1);
    }
    pub mod SEM_MAILBOX {
        use super::Field;
        pub const HOSTPORT: Field = Field::new(0xff00, 8);
        pub const HOSTPORT_EXTRA: Field = Field::new(0xff000000, 24);
        pub const SIDEPORT: Field = Field::new(0xff, 0);
        pub const SIDEPORT_EXTRA: Field = Field::new(0xff0000, 16);
    }
    pub mod SEM_MAILBOX_CLIENTCONFIG {
        use super::Field;
        pub const CP_CLIENT0: Field = Field::new(0x7, 0);
        pub const CP_CLIENT1: Field = Field::new(0x38, 3);
        pub const CP_CLIENT2: Field = Field::new(0x1c0, 6);
        pub const CP_CLIENT3: Field = Field::new(0xe00, 9);
        pub const SDMA1_CLIENT0: Field = Field::new(0x1c0000, 18);
        pub const SDMA_CLIENT0: Field = Field::new(0x7000, 12);
        pub const UVD_CLIENT0: Field = Field::new(0x38000, 15);
        pub const VCE_CLIENT0: Field = Field::new(0xe00000, 21);
    }
    pub mod SEM_MAILBOX_CLIENTCONFIG_EXTRA {
        use super::Field;
        pub const VCE1_CLIENT0: Field = Field::new(0x1f, 0);
    }
    pub mod SEM_MAILBOX_CONTROL {
        use super::Field;
        pub const HOSTPORT_ENABLE: Field = Field::new(0xff00, 8);
        pub const HOSTPORT_ENABLE_EXTRA: Field = Field::new(0xff000000, 24);
        pub const SIDEPORT_ENABLE: Field = Field::new(0xff, 0);
        pub const SIDEPORT_ENABLE_EXTRA: Field = Field::new(0xff0000, 16);
    }
    pub mod SEM_MCIF_CONFIG {
        use super::Field;
        pub const MC_RDREQ_CREDIT: Field = Field::new(0x3f00, 8);
        pub const MC_REQ_SWAP: Field = Field::new(0x3, 0);
        pub const MC_WRREQ_CREDIT: Field = Field::new(0xfc, 2);
    }
    pub mod SEM_STATUS {
        use super::Field;
        pub const CHECK0_FIFO_FULL: Field = Field::new(0x20, 5);
        pub const CPG1_MAILBOX_PENDING: Field = Field::new(0x1000, 12);
        pub const CPG2_MAILBOX_PENDING: Field = Field::new(0x2000, 13);
        pub const MC_RDREQ_FIFO_FULL: Field = Field::new(0x4, 2);
        pub const MC_RDREQ_PENDING: Field = Field::new(0x40, 6);
        pub const MC_WRREQ_FIFO_FULL: Field = Field::new(0x8, 3);
        pub const MC_WRREQ_PENDING: Field = Field::new(0x80, 7);
        pub const SDMA0_MAILBOX_PENDING: Field = Field::new(0x100, 8);
        pub const SDMA1_MAILBOX_PENDING: Field = Field::new(0x200, 9);
        pub const SEM_IDLE: Field = Field::new(0x1, 0);
        pub const SEM_INTERNAL_IDLE: Field = Field::new(0x2, 1);
        pub const SWITCH_READY: Field = Field::new(0x80000000, 31);
        pub const UVD_MAILBOX_PENDING: Field = Field::new(0x400, 10);
        pub const VCE1_MAILBOX_PENDING: Field = Field::new(0x4000, 14);
        pub const VCE_MAILBOX_PENDING: Field = Field::new(0x800, 11);
        pub const WRITE1_FIFO_FULL: Field = Field::new(0x10, 4);
    }
    pub mod SEM_VF_ENABLE {
        use super::Field;
        pub const VALUE: Field = Field::new(0x1, 0);
    }
    pub mod SEM_VIRT_RESET_REQ {
        use super::Field;
        pub const PF: Field = Field::new(0x80000000, 31);
        pub const VF: Field = Field::new(0xffff, 0);
    }
    pub mod SPU_PORT_STATUS {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod SRBM_CAM_DATA {
        use super::Field;
        pub const CAM_ADDR: Field = Field::new(0xffff, 0);
        pub const CAM_REMAPADDR: Field = Field::new(0xffff0000, 16);
    }
    pub mod SRBM_CAM_INDEX {
        use super::Field;
        pub const CAM_INDEX: Field = Field::new(0x3, 0);
    }
    pub mod SRBM_CHIP_REVISION {
        use super::Field;
        pub const CHIP_REVISION: Field = Field::new(0xff, 0);
    }
    pub mod SRBM_CNTL {
        use super::Field;
        pub const COMBINE_SYSTEM_MC: Field = Field::new(0x20000, 17);
        pub const PWR_REQUEST_HALT: Field = Field::new(0x10000, 16);
        pub const REPORT_LAST_RDERR: Field = Field::new(0x40000, 18);
    }
    pub mod SRBM_CREDIT_RECOVER {
        use super::Field;
        pub const CREDIT_RECOVER_ACP: Field = Field::new(0x10, 4);
        pub const CREDIT_RECOVER_BIF: Field = Field::new(0x1, 0);
        pub const CREDIT_RECOVER_DC: Field = Field::new(0x4, 2);
        pub const CREDIT_RECOVER_GIONB: Field = Field::new(0x8, 3);
        pub const CREDIT_RECOVER_GRBM: Field = Field::new(0x200, 9);
        pub const CREDIT_RECOVER_ISP: Field = Field::new(0x2000, 13);
        pub const CREDIT_RECOVER_MCB: Field = Field::new(0x8000, 15);
        pub const CREDIT_RECOVER_MCC0: Field = Field::new(0x10000, 16);
        pub const CREDIT_RECOVER_MCC1: Field = Field::new(0x20000, 17);
        pub const CREDIT_RECOVER_MCC2: Field = Field::new(0x40000, 18);
        pub const CREDIT_RECOVER_MCC3: Field = Field::new(0x80000, 19);
        pub const CREDIT_RECOVER_MCC4: Field = Field::new(0x100000, 20);
        pub const CREDIT_RECOVER_MCC5: Field = Field::new(0x200000, 21);
        pub const CREDIT_RECOVER_MCC6: Field = Field::new(0x400000, 22);
        pub const CREDIT_RECOVER_MCC7: Field = Field::new(0x800000, 23);
        pub const CREDIT_RECOVER_MCD0: Field = Field::new(0x1000000, 24);
        pub const CREDIT_RECOVER_MCD1: Field = Field::new(0x2000000, 25);
        pub const CREDIT_RECOVER_MCD2: Field = Field::new(0x4000000, 26);
        pub const CREDIT_RECOVER_MCD3: Field = Field::new(0x8000000, 27);
        pub const CREDIT_RECOVER_MCD4: Field = Field::new(0x10000000, 28);
        pub const CREDIT_RECOVER_MCD5: Field = Field::new(0x20000000, 29);
        pub const CREDIT_RECOVER_MCD6: Field = Field::new(0x40000000, 30);
        pub const CREDIT_RECOVER_MCD7: Field = Field::new(0x80000000, 31);
        pub const CREDIT_RECOVER_ODE: Field = Field::new(0x40, 6);
        pub const CREDIT_RECOVER_REGBB: Field = Field::new(0x80, 7);
        pub const CREDIT_RECOVER_SAM: Field = Field::new(0x4000, 14);
        pub const CREDIT_RECOVER_SMU: Field = Field::new(0x2, 1);
        pub const CREDIT_RECOVER_UVD: Field = Field::new(0x400, 10);
        pub const CREDIT_RECOVER_VCE0: Field = Field::new(0x800, 11);
        pub const CREDIT_RECOVER_VCE1: Field = Field::new(0x1000, 12);
        pub const CREDIT_RECOVER_VP8: Field = Field::new(0x100, 8);
        pub const CREDIT_RECOVER_XDMA: Field = Field::new(0x20, 5);
    }
    pub mod SRBM_CREDIT_RECOVER_CNTL {
        use super::Field;
        pub const CREDIT_RECOVER_ENABLE: Field = Field::new(0x80000000, 31);
        pub const CREDIT_RECOVER_TIME: Field = Field::new(0xfff, 0);
    }
    pub mod SRBM_CREDIT_RESET {
        use super::Field;
        pub const CREDIT_RESET_ACP: Field = Field::new(0x10, 4);
        pub const CREDIT_RESET_BIF: Field = Field::new(0x1, 0);
        pub const CREDIT_RESET_DC: Field = Field::new(0x4, 2);
        pub const CREDIT_RESET_GIONB: Field = Field::new(0x8, 3);
        pub const CREDIT_RESET_GRBM: Field = Field::new(0x200, 9);
        pub const CREDIT_RESET_ISP: Field = Field::new(0x2000, 13);
        pub const CREDIT_RESET_MCB: Field = Field::new(0x8000, 15);
        pub const CREDIT_RESET_MCC0: Field = Field::new(0x10000, 16);
        pub const CREDIT_RESET_MCC1: Field = Field::new(0x20000, 17);
        pub const CREDIT_RESET_MCC2: Field = Field::new(0x40000, 18);
        pub const CREDIT_RESET_MCC3: Field = Field::new(0x80000, 19);
        pub const CREDIT_RESET_MCC4: Field = Field::new(0x100000, 20);
        pub const CREDIT_RESET_MCC5: Field = Field::new(0x200000, 21);
        pub const CREDIT_RESET_MCC6: Field = Field::new(0x400000, 22);
        pub const CREDIT_RESET_MCC7: Field = Field::new(0x800000, 23);
        pub const CREDIT_RESET_MCD0: Field = Field::new(0x1000000, 24);
        pub const CREDIT_RESET_MCD1: Field = Field::new(0x2000000, 25);
        pub const CREDIT_RESET_MCD2: Field = Field::new(0x4000000, 26);
        pub const CREDIT_RESET_MCD3: Field = Field::new(0x8000000, 27);
        pub const CREDIT_RESET_MCD4: Field = Field::new(0x10000000, 28);
        pub const CREDIT_RESET_MCD5: Field = Field::new(0x20000000, 29);
        pub const CREDIT_RESET_MCD6: Field = Field::new(0x40000000, 30);
        pub const CREDIT_RESET_MCD7: Field = Field::new(0x80000000, 31);
        pub const CREDIT_RESET_ODE: Field = Field::new(0x40, 6);
        pub const CREDIT_RESET_REGBB: Field = Field::new(0x80, 7);
        pub const CREDIT_RESET_SAM: Field = Field::new(0x4000, 14);
        pub const CREDIT_RESET_SMU: Field = Field::new(0x2, 1);
        pub const CREDIT_RESET_UVD: Field = Field::new(0x400, 10);
        pub const CREDIT_RESET_VCE0: Field = Field::new(0x800, 11);
        pub const CREDIT_RESET_VCE1: Field = Field::new(0x1000, 12);
        pub const CREDIT_RESET_VP8: Field = Field::new(0x100, 8);
        pub const CREDIT_RESET_XDMA: Field = Field::new(0x20, 5);
    }
    pub mod SRBM_DEBUG {
        use super::Field;
        pub const DISABLE_READ_TIMEOUT: Field = Field::new(0x2, 1);
        pub const IGNORE_RDY: Field = Field::new(0x1, 0);
        pub const ISP_CLOCK_DOMAIN_OVERRIDE: Field = Field::new(0x400, 10);
        pub const MC_CLOCK_DOMAIN_OVERRIDE: Field = Field::new(0x100, 8);
        pub const SAM_CLOCK_DOMAIN_OVERRIDE: Field = Field::new(0x200, 9);
        pub const SDMA_CLOCK_DOMAIN_OVERRIDE: Field = Field::new(0x80, 7);
        pub const SNAPSHOT_FREE_CNTRS: Field = Field::new(0x4, 2);
        pub const SYS_CLOCK_DOMAIN_OVERRIDE: Field = Field::new(0x10, 4);
        pub const UVD_CLOCK_DOMAIN_OVERRIDE: Field = Field::new(0x40, 6);
        pub const VCE_CLOCK_DOMAIN_OVERRIDE: Field = Field::new(0x20, 5);
        pub const VP8_CLOCK_DOMAIN_OVERRIDE: Field = Field::new(0x800, 11);
    }
    pub mod SRBM_DEBUG_CNTL {
        use super::Field;
        pub const SRBM_DEBUG_INDEX: Field = Field::new(0x3f, 0);
    }
    pub mod SRBM_DEBUG_DATA {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SRBM_DEBUG_SNAPSHOT {
        use super::Field;
        pub const ACP_RDY: Field = Field::new(0x10, 4);
        pub const BIF_RDY: Field = Field::new(0x80, 7);
        pub const DC_RDY: Field = Field::new(0x40, 6);
        pub const GIONB_RDY: Field = Field::new(0x2, 1);
        pub const GRBM_RDY: Field = Field::new(0x20, 5);
        pub const ISP_RDY: Field = Field::new(0x80000000, 31);
        pub const MCB_RDY: Field = Field::new(0x1, 0);
        pub const MCC0_RDY: Field = Field::new(0x10000000, 28);
        pub const MCC1_RDY: Field = Field::new(0x8000000, 27);
        pub const MCC2_RDY: Field = Field::new(0x4000000, 26);
        pub const MCC3_RDY: Field = Field::new(0x2000000, 25);
        pub const MCC4_RDY: Field = Field::new(0x1000000, 24);
        pub const MCC5_RDY: Field = Field::new(0x800000, 23);
        pub const MCC6_RDY: Field = Field::new(0x400000, 22);
        pub const MCC7_RDY: Field = Field::new(0x200000, 21);
        pub const MCD0_RDY: Field = Field::new(0x100000, 20);
        pub const MCD1_RDY: Field = Field::new(0x80000, 19);
        pub const MCD2_RDY: Field = Field::new(0x40000, 18);
        pub const MCD3_RDY: Field = Field::new(0x20000, 17);
        pub const MCD4_RDY: Field = Field::new(0x10000, 16);
        pub const MCD5_RDY: Field = Field::new(0x8000, 15);
        pub const MCD6_RDY: Field = Field::new(0x4000, 14);
        pub const MCD7_RDY: Field = Field::new(0x2000, 13);
        pub const ODE_RDY: Field = Field::new(0x1000, 12);
        pub const REGBB_RDY: Field = Field::new(0x800, 11);
        pub const SAMMSP_RDY: Field = Field::new(0x8, 3);
        pub const SAMSCP_RDY: Field = Field::new(0x40000000, 30);
        pub const SMU_RDY: Field = Field::new(0x4, 2);
        pub const UVD_RDY: Field = Field::new(0x200, 9);
        pub const VCE0_RDY: Field = Field::new(0x20000000, 29);
        pub const VP8_RDY: Field = Field::new(0x400, 10);
        pub const XDMA_RDY: Field = Field::new(0x100, 8);
    }
    pub mod SRBM_DEBUG_SNAPSHOT2 {
        use super::Field;
        pub const VCE1_RDY: Field = Field::new(0x1, 0);
    }
    pub mod SRBM_DSM_TRIG_CNTL0 {
        use super::Field;
        pub const DSM_TRIG_ADDR: Field = Field::new(0xffff, 0);
        pub const DSM_TRIG_OP: Field = Field::new(0x10000, 16);
    }
    pub mod SRBM_DSM_TRIG_CNTL1 {
        use super::Field;
        pub const DSM_TRIG_WD: Field = Field::new(0xffffffff, 0);
    }
    pub mod SRBM_DSM_TRIG_MASK0 {
        use super::Field;
        pub const DSM_TRIG_ADDR_MASK: Field = Field::new(0xffff, 0);
        pub const DSM_TRIG_OP_MASK: Field = Field::new(0x10000, 16);
    }
    pub mod SRBM_DSM_TRIG_MASK1 {
        use super::Field;
        pub const DSM_TRIG_WD_MASK: Field = Field::new(0xffffffff, 0);
    }
    pub mod SRBM_FIREWALL_ERROR_ADDR {
        use super::Field;
        pub const ACCESS_ADDRESS: Field = Field::new(0x3fffc, 2);
        pub const ACCESS_VF: Field = Field::new(0x80000, 19);
        pub const ACCESS_VFID: Field = Field::new(0xf00000, 20);
        pub const FIREWALL_VIOLATION: Field = Field::new(0x80000000, 31);
    }
    pub mod SRBM_FIREWALL_ERROR_SRC {
        use super::Field;
        pub const ACCESS_REQUESTER_ACP: Field = Field::new(0x2, 1);
        pub const ACCESS_REQUESTER_BIF: Field = Field::new(0x1, 0);
        pub const ACCESS_REQUESTER_BIFHYP: Field = Field::new(0x100000, 20);
        pub const ACCESS_REQUESTER_CPU: Field = Field::new(0x8000, 15);
        pub const ACCESS_REQUESTER_GRBM: Field = Field::new(0x1000, 12);
        pub const ACCESS_REQUESTER_ISP: Field = Field::new(0x10000, 16);
        pub const ACCESS_REQUESTER_PEER: Field = Field::new(0x4000, 14);
        pub const ACCESS_REQUESTER_RLCHYP: Field = Field::new(0x40000, 18);
        pub const ACCESS_REQUESTER_SAMMSP: Field = Field::new(0x8, 3);
        pub const ACCESS_REQUESTER_SAMSCP: Field = Field::new(0x4, 2);
        pub const ACCESS_REQUESTER_SDMA0: Field = Field::new(0x200, 9);
        pub const ACCESS_REQUESTER_SDMA1: Field = Field::new(0x100, 8);
        pub const ACCESS_REQUESTER_SDMA2: Field = Field::new(0x80, 7);
        pub const ACCESS_REQUESTER_SDMA3: Field = Field::new(0x40, 6);
        pub const ACCESS_REQUESTER_SMU: Field = Field::new(0x2000, 13);
        pub const ACCESS_REQUESTER_SMUHYP: Field = Field::new(0x80000, 19);
        pub const ACCESS_REQUESTER_TST: Field = Field::new(0x20, 5);
        pub const ACCESS_REQUESTER_UVD: Field = Field::new(0x400, 10);
        pub const ACCESS_REQUESTER_VCE0: Field = Field::new(0x800, 11);
        pub const ACCESS_REQUESTER_VCE1: Field = Field::new(0x20000, 17);
        pub const RAERR_BIF_ADDR_OVERFLOW: Field = Field::new(0x4000000, 26);
        pub const RAERR_FIREWALL_VIOLATION: Field = Field::new(0x1000000, 24);
        pub const RAERR_HAR_REGIONSIZE_OVERFLOW: Field = Field::new(0x2000000, 25);
        pub const RAERR_P2SRP_FIREWALL_VIOLATION: Field = Field::new(0x10000000, 28);
        pub const RAERR_P2SRP_REGIONSIZE_OVERFLOW: Field = Field::new(0x8000000, 27);
    }
    pub mod SRBM_GFX_CNTL {
        use super::Field;
        pub const MEID: Field = Field::new(0xc, 2);
        pub const PIPEID: Field = Field::new(0x3, 0);
        pub const QUEUEID: Field = Field::new(0x700, 8);
        pub const VMID: Field = Field::new(0xf0, 4);
    }
    pub mod SRBM_GFX_CNTL_DATA {
        use super::Field;
        pub const MEID: Field = Field::new(0xc, 2);
        pub const PIPEID: Field = Field::new(0x3, 0);
        pub const QUEUEID: Field = Field::new(0x700, 8);
        pub const VMID: Field = Field::new(0xf0, 4);
    }
    pub mod SRBM_GFX_CNTL_SELECT {
        use super::Field;
        pub const SRBM_GFX_CNTL_SEL: Field = Field::new(0xf, 0);
    }
    pub mod SRBM_INT_ACK {
        use super::Field;
        pub const RAERR_INT_ACK: Field = Field::new(0x2, 1);
        pub const RDERR_INT_ACK: Field = Field::new(0x1, 0);
    }
    pub mod SRBM_INT_CNTL {
        use super::Field;
        pub const RAERR_INT_MASK: Field = Field::new(0x2, 1);
        pub const RDERR_INT_MASK: Field = Field::new(0x1, 0);
    }
    pub mod SRBM_INT_STATUS {
        use super::Field;
        pub const RAERR_INT_STAT: Field = Field::new(0x2, 1);
        pub const RDERR_INT_STAT: Field = Field::new(0x1, 0);
    }
    pub mod SRBM_ISP_CLKEN_CNTL {
        use super::Field;
        pub const POST_DELAY_CNT: Field = Field::new(0x1f00, 8);
        pub const PREFIX_DELAY_CNT: Field = Field::new(0xf, 0);
    }
    pub mod SRBM_ISP_DOMAIN_ADDR0 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_ISP_DOMAIN_ADDR1 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_ISP_DOMAIN_ADDR2 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_MC_CLKEN_CNTL {
        use super::Field;
        pub const POST_DELAY_CNT: Field = Field::new(0x1f00, 8);
        pub const PREFIX_DELAY_CNT: Field = Field::new(0xf, 0);
    }
    pub mod SRBM_MC_DOMAIN_ADDR0 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_MC_DOMAIN_ADDR1 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_MC_DOMAIN_ADDR2 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_MC_DOMAIN_ADDR3 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_MC_DOMAIN_ADDR4 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_MC_DOMAIN_ADDR5 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_MC_DOMAIN_ADDR6 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_PERFCOUNTER0_HI {
        use super::Field;
        pub const PERF_COUNT0_HI: Field = Field::new(0xffffffff, 0);
    }
    pub mod SRBM_PERFCOUNTER0_LO {
        use super::Field;
        pub const PERF_COUNT0_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod SRBM_PERFCOUNTER0_SELECT {
        use super::Field;
        pub const PERF_SEL: Field = Field::new(0x3f, 0);
    }
    pub mod SRBM_PERFCOUNTER1_HI {
        use super::Field;
        pub const PERF_COUNT1_HI: Field = Field::new(0xffffffff, 0);
    }
    pub mod SRBM_PERFCOUNTER1_LO {
        use super::Field;
        pub const PERF_COUNT1_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod SRBM_PERFCOUNTER1_SELECT {
        use super::Field;
        pub const PERF_SEL: Field = Field::new(0x3f, 0);
    }
    pub mod SRBM_PERFMON_CNTL {
        use super::Field;
        pub const PERFMON_ENABLE_MODE: Field = Field::new(0x300, 8);
        pub const PERFMON_SAMPLE_ENABLE: Field = Field::new(0x400, 10);
        pub const PERFMON_STATE: Field = Field::new(0xf, 0);
    }
    pub mod SRBM_READ_CNTL {
        use super::Field;
        pub const READ_TIMEOUT: Field = Field::new(0xffffff, 0);
    }
    pub mod SRBM_READ_ERROR {
        use super::Field;
        pub const READ_ADDRESS: Field = Field::new(0x3fffc, 2);
        pub const READ_ERROR: Field = Field::new(0x80000000, 31);
        pub const READ_REQUESTER_GRBM: Field = Field::new(0x2000000, 25);
        pub const READ_REQUESTER_HI: Field = Field::new(0x1000000, 24);
        pub const READ_REQUESTER_SAMMSP: Field = Field::new(0x800000, 23);
        pub const READ_REQUESTER_SAMSCP: Field = Field::new(0x8000000, 27);
        pub const READ_REQUESTER_SDMA: Field = Field::new(0x10000000, 28);
        pub const READ_REQUESTER_SDMA1: Field = Field::new(0x200000, 21);
        pub const READ_REQUESTER_SDMA2: Field = Field::new(0x80000, 19);
        pub const READ_REQUESTER_SDMA3: Field = Field::new(0x40000, 18);
        pub const READ_REQUESTER_SMU: Field = Field::new(0x4000000, 26);
        pub const READ_REQUESTER_TST: Field = Field::new(0x400000, 22);
        pub const READ_REQUESTER_UVD: Field = Field::new(0x20000000, 29);
        pub const READ_REQUESTER_VCE0: Field = Field::new(0x100000, 20);
    }
    pub mod SRBM_READ_ERROR2 {
        use super::Field;
        pub const READ_REQUESTER_ACP: Field = Field::new(0x1, 0);
        pub const READ_REQUESTER_ISP: Field = Field::new(0x2, 1);
        pub const READ_REQUESTER_VCE1: Field = Field::new(0x4, 2);
        pub const READ_VF: Field = Field::new(0x800000, 23);
        pub const READ_VFID: Field = Field::new(0xf000000, 24);
    }
    pub mod SRBM_SAM_CLKEN_CNTL {
        use super::Field;
        pub const POST_DELAY_CNT: Field = Field::new(0x1f00, 8);
        pub const PREFIX_DELAY_CNT: Field = Field::new(0xf, 0);
    }
    pub mod SRBM_SAM_DOMAIN_ADDR0 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SAM_DOMAIN_ADDR1 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SAM_DOMAIN_ADDR2 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SDMA_CLKEN_CNTL {
        use super::Field;
        pub const POST_DELAY_CNT: Field = Field::new(0x1f00, 8);
        pub const PREFIX_DELAY_CNT: Field = Field::new(0xf, 0);
    }
    pub mod SRBM_SDMA_DOMAIN_ADDR0 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SDMA_DOMAIN_ADDR1 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SDMA_DOMAIN_ADDR2 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SDMA_DOMAIN_ADDR3 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SOFT_RESET {
        use super::Field;
        pub const SOFT_RESET_ACP: Field = Field::new(0x4000000, 26);
        pub const SOFT_RESET_ATCL2: Field = Field::new(0x1, 0);
        pub const SOFT_RESET_BIF: Field = Field::new(0x2, 1);
        pub const SOFT_RESET_CHUB: Field = Field::new(0x1000, 12);
        pub const SOFT_RESET_DC: Field = Field::new(0x20, 5);
        pub const SOFT_RESET_ESRAM: Field = Field::new(0x2000, 13);
        pub const SOFT_RESET_GIONB: Field = Field::new(0x10, 4);
        pub const SOFT_RESET_GRBM: Field = Field::new(0x100, 8);
        pub const SOFT_RESET_GRN: Field = Field::new(0x20000000, 29);
        pub const SOFT_RESET_HDP: Field = Field::new(0x200, 9);
        pub const SOFT_RESET_IH: Field = Field::new(0x400, 10);
        pub const SOFT_RESET_ISP: Field = Field::new(0x40000000, 30);
        pub const SOFT_RESET_MC: Field = Field::new(0x800, 11);
        pub const SOFT_RESET_ODE: Field = Field::new(0x800000, 23);
        pub const SOFT_RESET_REGBB: Field = Field::new(0x400000, 22);
        pub const SOFT_RESET_ROM: Field = Field::new(0x4000, 14);
        pub const SOFT_RESET_SAMMSP: Field = Field::new(0x8000000, 27);
        pub const SOFT_RESET_SAMSCP: Field = Field::new(0x10000000, 28);
        pub const SOFT_RESET_SDMA: Field = Field::new(0x100000, 20);
        pub const SOFT_RESET_SDMA1: Field = Field::new(0x40, 6);
        pub const SOFT_RESET_SDMA2: Field = Field::new(0x8, 3);
        pub const SOFT_RESET_SDMA3: Field = Field::new(0x4, 2);
        pub const SOFT_RESET_SEM: Field = Field::new(0x8000, 15);
        pub const SOFT_RESET_SMU: Field = Field::new(0x10000, 16);
        pub const SOFT_RESET_TST: Field = Field::new(0x200000, 21);
        pub const SOFT_RESET_UVD: Field = Field::new(0x40000, 18);
        pub const SOFT_RESET_VCE0: Field = Field::new(0x1000000, 24);
        pub const SOFT_RESET_VCE1: Field = Field::new(0x80000000, 31);
        pub const SOFT_RESET_VMC: Field = Field::new(0x20000, 17);
        pub const SOFT_RESET_VP8: Field = Field::new(0x80000, 19);
        pub const SOFT_RESET_XDMA: Field = Field::new(0x2000000, 25);
    }
    pub mod SRBM_STATUS {
        use super::Field;
        pub const ACP_BUSY: Field = Field::new(0x10000, 16);
        pub const ACP_RQ_PENDING: Field = Field::new(0x8, 3);
        pub const BIF_BUSY: Field = Field::new(0x20000000, 29);
        pub const GCATCL2_BUSY: Field = Field::new(0x200000, 21);
        pub const GRBM_RQ_PENDING: Field = Field::new(0x20, 5);
        pub const HI_RQ_PENDING: Field = Field::new(0x40, 6);
        pub const IH_BUSY: Field = Field::new(0x20000, 17);
        pub const MCB_BUSY: Field = Field::new(0x200, 9);
        pub const MCB_NON_DISPLAY_BUSY: Field = Field::new(0x400, 10);
        pub const MCC_BUSY: Field = Field::new(0x800, 11);
        pub const MCD_BUSY: Field = Field::new(0x1000, 12);
        pub const OSATCL2_BUSY: Field = Field::new(0x400000, 22);
        pub const SAMMSP_BUSY: Field = Field::new(0x100000, 20);
        pub const SAMMSP_RQ_PENDING: Field = Field::new(0x4, 2);
        pub const SEM_BUSY: Field = Field::new(0x4000, 14);
        pub const SMU_RQ_PENDING: Field = Field::new(0x10, 4);
        pub const UVD_BUSY: Field = Field::new(0x80000, 19);
        pub const UVD_RQ_PENDING: Field = Field::new(0x2, 1);
        pub const VMC1_BUSY: Field = Field::new(0x2000, 13);
        pub const VMC_BUSY: Field = Field::new(0x100, 8);
    }
    pub mod SRBM_STATUS2 {
        use super::Field;
        pub const CHUB_BUSY: Field = Field::new(0x200, 9);
        pub const ISP_BUSY: Field = Field::new(0x2000, 13);
        pub const ISP_RQ_PENDING: Field = Field::new(0x80000, 19);
        pub const ODE_BUSY: Field = Field::new(0x8000, 15);
        pub const SAMSCP_BUSY: Field = Field::new(0x1000, 12);
        pub const SAMSCP_RQ_PENDING: Field = Field::new(0x40000, 18);
        pub const SDMA1_BUSY: Field = Field::new(0x40, 6);
        pub const SDMA1_RQ_PENDING: Field = Field::new(0x4, 2);
        pub const SDMA2_BUSY: Field = Field::new(0x400, 10);
        pub const SDMA2_RQ_PENDING: Field = Field::new(0x10000, 16);
        pub const SDMA3_BUSY: Field = Field::new(0x800, 11);
        pub const SDMA3_RQ_PENDING: Field = Field::new(0x20000, 17);
        pub const SDMA_BUSY: Field = Field::new(0x20, 5);
        pub const SDMA_RQ_PENDING: Field = Field::new(0x1, 0);
        pub const TST_RQ_PENDING: Field = Field::new(0x2, 1);
        pub const VCE0_BUSY: Field = Field::new(0x80, 7);
        pub const VCE0_RQ_PENDING: Field = Field::new(0x8, 3);
        pub const VCE1_BUSY: Field = Field::new(0x4000, 14);
        pub const VCE1_RQ_PENDING: Field = Field::new(0x100000, 20);
        pub const VP8_BUSY: Field = Field::new(0x10, 4);
        pub const XDMA_BUSY: Field = Field::new(0x100, 8);
    }
    pub mod SRBM_STATUS3 {
        use super::Field;
        pub const MCC0_BUSY: Field = Field::new(0x1, 0);
        pub const MCC1_BUSY: Field = Field::new(0x2, 1);
        pub const MCC2_BUSY: Field = Field::new(0x4, 2);
        pub const MCC3_BUSY: Field = Field::new(0x8, 3);
        pub const MCC4_BUSY: Field = Field::new(0x10, 4);
        pub const MCC5_BUSY: Field = Field::new(0x20, 5);
        pub const MCC6_BUSY: Field = Field::new(0x40, 6);
        pub const MCC7_BUSY: Field = Field::new(0x80, 7);
        pub const MCD0_BUSY: Field = Field::new(0x100, 8);
        pub const MCD1_BUSY: Field = Field::new(0x200, 9);
        pub const MCD2_BUSY: Field = Field::new(0x400, 10);
        pub const MCD3_BUSY: Field = Field::new(0x800, 11);
        pub const MCD4_BUSY: Field = Field::new(0x1000, 12);
        pub const MCD5_BUSY: Field = Field::new(0x2000, 13);
        pub const MCD6_BUSY: Field = Field::new(0x4000, 14);
        pub const MCD7_BUSY: Field = Field::new(0x8000, 15);
    }
    pub mod SRBM_SYS_CLKEN_CNTL {
        use super::Field;
        pub const POST_DELAY_CNT: Field = Field::new(0x1f00, 8);
        pub const PREFIX_DELAY_CNT: Field = Field::new(0xf, 0);
    }
    pub mod SRBM_SYS_DOMAIN_ADDR0 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SYS_DOMAIN_ADDR1 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SYS_DOMAIN_ADDR2 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SYS_DOMAIN_ADDR3 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SYS_DOMAIN_ADDR4 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SYS_DOMAIN_ADDR5 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_SYS_DOMAIN_ADDR6 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_UVD_CLKEN_CNTL {
        use super::Field;
        pub const POST_DELAY_CNT: Field = Field::new(0x1f00, 8);
        pub const PREFIX_DELAY_CNT: Field = Field::new(0xf, 0);
    }
    pub mod SRBM_UVD_DOMAIN_ADDR0 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_UVD_DOMAIN_ADDR1 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_UVD_DOMAIN_ADDR2 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_VCE_CLKEN_CNTL {
        use super::Field;
        pub const POST_DELAY_CNT: Field = Field::new(0x1f00, 8);
        pub const PREFIX_DELAY_CNT: Field = Field::new(0xf, 0);
    }
    pub mod SRBM_VCE_DOMAIN_ADDR0 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_VCE_DOMAIN_ADDR1 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_VCE_DOMAIN_ADDR2 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_VF_ENABLE {
        use super::Field;
        pub const VF_ENABLE: Field = Field::new(0x1, 0);
    }
    pub mod SRBM_VIRT_CNTL {
        use super::Field;
        pub const VF_WRITE_ENABLE: Field = Field::new(0x1, 0);
    }
    pub mod SRBM_VIRT_RESET_REQ {
        use super::Field;
        pub const PF: Field = Field::new(0x80000000, 31);
        pub const VF: Field = Field::new(0xffff, 0);
    }
    pub mod SRBM_VP8_CLKEN_CNTL {
        use super::Field;
        pub const POST_DELAY_CNT: Field = Field::new(0x1f00, 8);
        pub const PREFIX_DELAY_CNT: Field = Field::new(0xf, 0);
    }
    pub mod SRBM_VP8_DOMAIN_ADDR0 {
        use super::Field;
        pub const ADDR_HI: Field = Field::new(0xffff0000, 16);
        pub const ADDR_LO: Field = Field::new(0xffff, 0);
    }
    pub mod SYS_GRBM_GFX_INDEX_DATA {
        use super::Field;
        pub const INSTANCE_BROADCAST_WRITES: Field = Field::new(0x40000000, 30);
        pub const INSTANCE_INDEX: Field = Field::new(0xff, 0);
        pub const SE_BROADCAST_WRITES: Field = Field::new(0x80000000, 31);
        pub const SE_INDEX: Field = Field::new(0xff0000, 16);
        pub const SH_BROADCAST_WRITES: Field = Field::new(0x20000000, 29);
        pub const SH_INDEX: Field = Field::new(0xff00, 8);
    }
    pub mod SYS_GRBM_GFX_INDEX_SELECT {
        use super::Field;
        pub const SYS_GRBM_GFX_INDEX_SEL: Field = Field::new(0xf, 0);
    }
    pub mod UVD_CONFIG {
        use super::Field;
        pub const UVD_RDREQ_URG: Field = Field::new(0xf00, 8);
        pub const UVD_REQ_TRAN: Field = Field::new(0x10000, 16);
    }
    pub mod VCE_CONFIG {
        use super::Field;
        pub const VCE_RDREQ_URG: Field = Field::new(0xf00, 8);
        pub const VCE_REQ_TRAN: Field = Field::new(0x10000, 16);
    }
}
