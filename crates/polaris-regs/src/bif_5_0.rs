// @generated por regs-gen; no editar a mano.
// Fuente: linux 0810bd27d7bb, drivers/gpu/drm/amd/include/asic_reg/bif/bif_5_0_{d,sh_mask}.h
// Aviso de la fuente original (MIT), que debe acompañar a este archivo:
//
//
// BIF_5_0 Register documentation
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

//! Registros de `bif_5_0`: offsets, índices y campos.
#![allow(non_upper_case_globals, non_snake_case, clippy::all)]

use crate::Field;

/// Offsets MMIO en dwords (`mm*` en Linux).
pub mod mm {
    pub const ADAPTER_ID: u32 = 0xb;
    pub const ADAPTER_ID_W: u32 = 0x13;
    pub const BACO_CNTL: u32 = 0x14e5;
    pub const BACO_CNTL_MISC: u32 = 0x14db;
    pub const BASE_ADDR_1: u32 = 0x4;
    pub const BASE_ADDR_2: u32 = 0x5;
    pub const BASE_ADDR_3: u32 = 0x6;
    pub const BASE_ADDR_4: u32 = 0x7;
    pub const BASE_ADDR_5: u32 = 0x8;
    pub const BASE_ADDR_6: u32 = 0x9;
    pub const BASE_CLASS: u32 = 0x2;
    pub const BF_ANA_ISO_CNTL: u32 = 0x14c7;
    pub const BIF_ATOMIC_ERR_LOG: u32 = 0x1512;
    pub const BIF_BACO_DEBUG: u32 = 0x14df;
    pub const BIF_BACO_DEBUG_LATCH: u32 = 0x14dc;
    pub const BIF_BME_STATUS: u32 = 0x1511;
    pub const BIF_BUSNUM_CNTL1: u32 = 0x1525;
    pub const BIF_BUSNUM_CNTL2: u32 = 0x152b;
    pub const BIF_BUSNUM_LIST0: u32 = 0x1526;
    pub const BIF_BUSNUM_LIST1: u32 = 0x1527;
    pub const BIF_BUSY_DELAY_CNTR: u32 = 0x1529;
    pub const BIF_CC_RFE_IMP_OVERRIDECNTL: u32 = 0x1455;
    pub const BIF_CLK_CTRL: u32 = 0x14c5;
    pub const BIF_DEBUG_CNTL: u32 = 0x151c;
    pub const BIF_DEBUG_MUX: u32 = 0x151d;
    pub const BIF_DEBUG_OUT: u32 = 0x151e;
    pub const BIF_DEVFUNCNUM_LIST0: u32 = 0x14e8;
    pub const BIF_DEVFUNCNUM_LIST1: u32 = 0x14e7;
    pub const BIF_DOORBELL_APER_EN: u32 = 0x1501;
    pub const BIF_DOORBELL_CNTL: u32 = 0x14c3;
    pub const BIF_DOORBELL_GBLAPER1_LOWER: u32 = 0x14fc;
    pub const BIF_DOORBELL_GBLAPER1_UPPER: u32 = 0x14fd;
    pub const BIF_DOORBELL_GBLAPER2_LOWER: u32 = 0x14fe;
    pub const BIF_DOORBELL_GBLAPER2_UPPER: u32 = 0x14ff;
    pub const BIF_FB_EN: u32 = 0x1524;
    pub const BIF_FEATURES_CONTROL_MISC: u32 = 0x14c2;
    pub const BIF_GPUIOV_FB_TOTAL_FB_INFO: u32 = 0x14d8;
    pub const BIF_GPUIOV_GPU_IDLE_LATENCY: u32 = 0x141c;
    pub const BIF_GPUIOV_MMIO_MAP_RANGE0: u32 = 0x141d;
    pub const BIF_GPUIOV_MMIO_MAP_RANGE1: u32 = 0x141e;
    pub const BIF_GPUIOV_MMIO_MAP_RANGE2: u32 = 0x141f;
    pub const BIF_GPUIOV_MMIO_MAP_RANGE3: u32 = 0x1420;
    pub const BIF_GPUIOV_MMIO_MAP_RANGE4: u32 = 0x1421;
    pub const BIF_GPUIOV_MMIO_MAP_RANGE5: u32 = 0x1422;
    pub const BIF_GPUIOV_RESET_NOTIFICATION: u32 = 0x14d5;
    pub const BIF_GPUIOV_VM_INIT_STATUS: u32 = 0x14d6;
    pub const BIF_GPU_IDLE_LATENCY: u32 = 0x1415;
    pub const BIF_IMPCTL_CONTINUOUS_CALIBRATION_PERIOD: u32 = 0x1454;
    pub const BIF_IMPCTL_RXCNTL: u32 = 0x1451;
    pub const BIF_IMPCTL_SMPLCNTL: u32 = 0x1450;
    pub const BIF_IMPCTL_TXCNTL_pd: u32 = 0x1452;
    pub const BIF_IMPCTL_TXCNTL_pu: u32 = 0x1453;
    pub const BIF_IOV_FUNC_IDENTIFIER: u32 = 0x1503;
    pub const BIF_MMIO_MAP_RANGE0: u32 = 0x1416;
    pub const BIF_MMIO_MAP_RANGE1: u32 = 0x1417;
    pub const BIF_MMIO_MAP_RANGE2: u32 = 0x1418;
    pub const BIF_MMIO_MAP_RANGE3: u32 = 0x1419;
    pub const BIF_MMIO_MAP_RANGE4: u32 = 0x141a;
    pub const BIF_MMIO_MAP_RANGE5: u32 = 0x141b;
    pub const BIF_MM_INDACCESS_CNTL: u32 = 0x1500;
    pub const BIF_MST_TRANS_PENDING: u32 = 0x14ea;
    pub const BIF_PERFCOUNTER0_RESULT: u32 = 0x152d;
    pub const BIF_PERFCOUNTER1_RESULT: u32 = 0x152e;
    pub const BIF_PERFMON_CNTL: u32 = 0x152c;
    pub const BIF_PWDN_COMMAND: u32 = 0x1444;
    pub const BIF_PWDN_STATUS: u32 = 0x1445;
    pub const BIF_RB_BASE: u32 = 0x1531;
    pub const BIF_RB_CNTL: u32 = 0x1530;
    pub const BIF_RB_RPTR: u32 = 0x1532;
    pub const BIF_RB_WPTR: u32 = 0x1533;
    pub const BIF_RB_WPTR_ADDR_HI: u32 = 0x1534;
    pub const BIF_RB_WPTR_ADDR_LO: u32 = 0x1535;
    pub const BIF_RFE_CLIENT_SOFTRST_TRIGGER: u32 = 0x1442;
    pub const BIF_RFE_IMPRST_CNTL: u32 = 0x1458;
    pub const BIF_RFE_MASTER_SOFTRST_TRIGGER: u32 = 0x1443;
    pub const BIF_RFE_MMCFG_CNTL: u32 = 0x144c;
    pub const BIF_RFE_MST_BU_CMDSTATUS: u32 = 0x1446;
    pub const BIF_RFE_MST_BX_CMDSTATUS: u32 = 0x1449;
    pub const BIF_RFE_MST_RWREG_RFEWDBIF_CMDSTATUS: u32 = 0x1447;
    pub const BIF_RFE_MST_SMBUS_CMDSTATUS: u32 = 0x1448;
    pub const BIF_RFE_MST_TMOUT_STATUS: u32 = 0x144b;
    pub const BIF_RFE_SNOOP_REG: u32 = 0x27;
    pub const BIF_RFE_SOFTRST_CNTL: u32 = 0x1441;
    pub const BIF_RFE_WARMRST_CNTL: u32 = 0x1459;
    pub const BIF_RLC_INTR_CNTL: u32 = 0x1510;
    pub const BIF_SCRATCH0: u32 = 0x150e;
    pub const BIF_SCRATCH1: u32 = 0x150f;
    pub const BIF_SLVARB_MODE: u32 = 0x14c4;
    pub const BIF_SLV_TRANS_PENDING: u32 = 0x14e9;
    pub const BIF_SMU_DATA: u32 = 0x143e;
    pub const BIF_SMU_INDEX: u32 = 0x143d;
    pub const BIF_VDDGFX_FB_CMP: u32 = 0x143c;
    pub const BIF_VDDGFX_GFX0_LOWER: u32 = 0x1428;
    pub const BIF_VDDGFX_GFX0_UPPER: u32 = 0x1429;
    pub const BIF_VDDGFX_GFX1_LOWER: u32 = 0x142a;
    pub const BIF_VDDGFX_GFX1_UPPER: u32 = 0x142b;
    pub const BIF_VDDGFX_GFX2_LOWER: u32 = 0x142c;
    pub const BIF_VDDGFX_GFX2_UPPER: u32 = 0x142d;
    pub const BIF_VDDGFX_GFX3_LOWER: u32 = 0x142e;
    pub const BIF_VDDGFX_GFX3_UPPER: u32 = 0x142f;
    pub const BIF_VDDGFX_GFX4_LOWER: u32 = 0x1430;
    pub const BIF_VDDGFX_GFX4_UPPER: u32 = 0x1431;
    pub const BIF_VDDGFX_GFX5_LOWER: u32 = 0x1432;
    pub const BIF_VDDGFX_GFX5_UPPER: u32 = 0x1433;
    pub const BIF_VDDGFX_RSV1_LOWER: u32 = 0x1434;
    pub const BIF_VDDGFX_RSV1_UPPER: u32 = 0x1435;
    pub const BIF_VDDGFX_RSV2_LOWER: u32 = 0x1436;
    pub const BIF_VDDGFX_RSV2_UPPER: u32 = 0x1437;
    pub const BIF_VDDGFX_RSV3_LOWER: u32 = 0x1438;
    pub const BIF_VDDGFX_RSV3_UPPER: u32 = 0x1439;
    pub const BIF_VDDGFX_RSV4_LOWER: u32 = 0x143a;
    pub const BIF_VDDGFX_RSV4_UPPER: u32 = 0x143b;
    pub const BIF_VIRT_RESET_REQ: u32 = 0x14d2;
    pub const BIF_XDMA_HI: u32 = 0x14c1;
    pub const BIF_XDMA_LO: u32 = 0x14c0;
    pub const BIOS_SCRATCH_0: u32 = 0x5c9;
    pub const BIOS_SCRATCH_1: u32 = 0x5ca;
    pub const BIOS_SCRATCH_10: u32 = 0x5d3;
    pub const BIOS_SCRATCH_11: u32 = 0x5d4;
    pub const BIOS_SCRATCH_12: u32 = 0x5d5;
    pub const BIOS_SCRATCH_13: u32 = 0x5d6;
    pub const BIOS_SCRATCH_14: u32 = 0x5d7;
    pub const BIOS_SCRATCH_15: u32 = 0x5d8;
    pub const BIOS_SCRATCH_2: u32 = 0x5cb;
    pub const BIOS_SCRATCH_3: u32 = 0x5cc;
    pub const BIOS_SCRATCH_4: u32 = 0x5cd;
    pub const BIOS_SCRATCH_5: u32 = 0x5ce;
    pub const BIOS_SCRATCH_6: u32 = 0x5cf;
    pub const BIOS_SCRATCH_7: u32 = 0x5d0;
    pub const BIOS_SCRATCH_8: u32 = 0x5d1;
    pub const BIOS_SCRATCH_9: u32 = 0x5d2;
    pub const BIST: u32 = 0x3;
    pub const BUS_CNTL: u32 = 0x1508;
    pub const BX_RESET_CNTL: u32 = 0x1518;
    pub const BX_RESET_EN: u32 = 0x1514;
    pub const CACHE_LINE: u32 = 0x3;
    pub const CAPTURE_HOST_BUSNUM: u32 = 0x153c;
    pub const CAP_PTR: u32 = 0xd;
    pub const CC_BIF_BX_FUSESTRAP0: u32 = 0x14d7;
    pub const CC_BIF_BX_STRAP2: u32 = 0x152a;
    pub const CLKREQB_PAD_CNTL: u32 = 0x1521;
    pub const CLKREQB_PERF_COUNTER: u32 = 0x1522;
    pub const COMMAND: u32 = 0x1;
    pub const CONFIG_APER_SIZE: u32 = 0x150c;
    pub const CONFIG_CNTL: u32 = 0x1509;
    pub const CONFIG_F0_BASE: u32 = 0x150b;
    pub const CONFIG_MEMSIZE: u32 = 0x150a;
    pub const CONFIG_REG_APER_SIZE: u32 = 0x150d;
    pub const CONFIG_RESERVED: u32 = 0x1502;
    pub const CPM_CONTROL: u32 = 0x14b8;
    pub const DBG_SMB_BYPASS_SRBM_ACCESS: u32 = 0x14eb;
    pub const DEVICE_CAP: u32 = 0x17;
    pub const DEVICE_CAP2: u32 = 0x1f;
    pub const DEVICE_CNTL: u32 = 0x18;
    pub const DEVICE_CNTL2: u32 = 0x20;
    pub const DEVICE_ID: u32 = 0x0;
    pub const DEVICE_STATUS: u32 = 0x18;
    pub const DEVICE_STATUS2: u32 = 0x20;
    pub const GARLIC_FLUSH_ADDR_END_0: u32 = 0x1403;
    pub const GARLIC_FLUSH_ADDR_END_1: u32 = 0x1405;
    pub const GARLIC_FLUSH_ADDR_END_2: u32 = 0x1407;
    pub const GARLIC_FLUSH_ADDR_END_3: u32 = 0x1409;
    pub const GARLIC_FLUSH_ADDR_END_4: u32 = 0x140b;
    pub const GARLIC_FLUSH_ADDR_END_5: u32 = 0x140d;
    pub const GARLIC_FLUSH_ADDR_END_6: u32 = 0x140f;
    pub const GARLIC_FLUSH_ADDR_END_7: u32 = 0x1411;
    pub const GARLIC_FLUSH_ADDR_START_0: u32 = 0x1402;
    pub const GARLIC_FLUSH_ADDR_START_1: u32 = 0x1404;
    pub const GARLIC_FLUSH_ADDR_START_2: u32 = 0x1406;
    pub const GARLIC_FLUSH_ADDR_START_3: u32 = 0x1408;
    pub const GARLIC_FLUSH_ADDR_START_4: u32 = 0x140a;
    pub const GARLIC_FLUSH_ADDR_START_5: u32 = 0x140c;
    pub const GARLIC_FLUSH_ADDR_START_6: u32 = 0x140e;
    pub const GARLIC_FLUSH_ADDR_START_7: u32 = 0x1410;
    pub const GARLIC_FLUSH_CNTL: u32 = 0x1401;
    pub const GARLIC_FLUSH_REQ: u32 = 0x1412;
    pub const GPU_GARLIC_FLUSH_DONE: u32 = 0x1414;
    pub const GPU_GARLIC_FLUSH_REQ: u32 = 0x1413;
    pub const GPU_HDP_FLUSH_DONE: u32 = 0x1538;
    pub const GPU_HDP_FLUSH_REQ: u32 = 0x1537;
    pub const GSKT_CONTROL: u32 = 0x14bf;
    pub const HDP_MEM_COHERENCY_FLUSH_CNTL: u32 = 0x1520;
    pub const HDP_REG_COHERENCY_FLUSH_CNTL: u32 = 0x1528;
    pub const HEADER: u32 = 0x3;
    pub const HOST_BUSNUM: u32 = 0x153d;
    pub const HW_DEBUG: u32 = 0x1515;
    pub const IMPCTL_RESET: u32 = 0x14f5;
    pub const INTERRUPT_CNTL: u32 = 0x151a;
    pub const INTERRUPT_CNTL2: u32 = 0x151b;
    pub const INTERRUPT_LINE: u32 = 0xf;
    pub const INTERRUPT_PIN: u32 = 0xf;
    pub const LATENCY: u32 = 0x3;
    pub const LINK_CAP: u32 = 0x19;
    pub const LINK_CAP2: u32 = 0x21;
    pub const LINK_CNTL: u32 = 0x1a;
    pub const LINK_CNTL2: u32 = 0x22;
    pub const LINK_STATUS: u32 = 0x1a;
    pub const LINK_STATUS2: u32 = 0x22;
    pub const MAILBOX_CONTROL: u32 = 0x14d0;
    pub const MAILBOX_INDEX: u32 = 0x14c6;
    pub const MAILBOX_INT_CNTL: u32 = 0x14d1;
    pub const MAILBOX_MSGBUF_RCV_DW0: u32 = 0x14cc;
    pub const MAILBOX_MSGBUF_RCV_DW1: u32 = 0x14cd;
    pub const MAILBOX_MSGBUF_RCV_DW2: u32 = 0x14ce;
    pub const MAILBOX_MSGBUF_RCV_DW3: u32 = 0x14cf;
    pub const MAILBOX_MSGBUF_TRN_DW0: u32 = 0x14c8;
    pub const MAILBOX_MSGBUF_TRN_DW1: u32 = 0x14c9;
    pub const MAILBOX_MSGBUF_TRN_DW2: u32 = 0x14ca;
    pub const MAILBOX_MSGBUF_TRN_DW3: u32 = 0x14cb;
    pub const MASTER_CREDIT_CNTL: u32 = 0x1516;
    pub const MAX_LATENCY: u32 = 0xf;
    pub const MEM_TYPE_CNTL: u32 = 0x14e4;
    pub const MIN_GRANT: u32 = 0xf;
    pub const MM_CFGREGS_CNTL: u32 = 0x1513;
    pub const MM_DATA: u32 = 0x1;
    pub const MM_INDEX: u32 = 0x0;
    pub const MM_INDEX_HI: u32 = 0x6;
    pub const MSIX_CAP_LIST: u32 = 0x30;
    pub const MSIX_MSG_CNTL: u32 = 0x30;
    pub const MSIX_PBA: u32 = 0x32;
    pub const MSIX_TABLE: u32 = 0x31;
    pub const MSI_CAP_LIST: u32 = 0x28;
    pub const MSI_MASK: u32 = 0x2b;
    pub const MSI_MASK_64: u32 = 0x2c;
    pub const MSI_MSG_ADDR_HI: u32 = 0x2a;
    pub const MSI_MSG_ADDR_LO: u32 = 0x29;
    pub const MSI_MSG_CNTL: u32 = 0x28;
    pub const MSI_MSG_DATA: u32 = 0x2a;
    pub const MSI_MSG_DATA_64: u32 = 0x2b;
    pub const MSI_PENDING: u32 = 0x2c;
    pub const MSI_PENDING_64: u32 = 0x2d;
    pub const PCIEMSIX_PBA: u32 = 0x6200;
    pub const PCIEMSIX_VECT0_ADDR_HI: u32 = 0x6001;
    pub const PCIEMSIX_VECT0_ADDR_LO: u32 = 0x6000;
    pub const PCIEMSIX_VECT0_CONTROL: u32 = 0x6003;
    pub const PCIEMSIX_VECT0_MSG_DATA: u32 = 0x6002;
    pub const PCIEMSIX_VECT1_ADDR_HI: u32 = 0x6005;
    pub const PCIEMSIX_VECT1_ADDR_LO: u32 = 0x6004;
    pub const PCIEMSIX_VECT1_CONTROL: u32 = 0x6007;
    pub const PCIEMSIX_VECT1_MSG_DATA: u32 = 0x6006;
    pub const PCIEMSIX_VECT2_ADDR_HI: u32 = 0x6009;
    pub const PCIEMSIX_VECT2_ADDR_LO: u32 = 0x6008;
    pub const PCIEMSIX_VECT2_CONTROL: u32 = 0x600b;
    pub const PCIEMSIX_VECT2_MSG_DATA: u32 = 0x600a;
    pub const PCIEMSIX_VECT3_ADDR_HI: u32 = 0x600d;
    pub const PCIEMSIX_VECT3_ADDR_LO: u32 = 0x600c;
    pub const PCIEMSIX_VECT3_CONTROL: u32 = 0x600f;
    pub const PCIEMSIX_VECT3_MSG_DATA: u32 = 0x600e;
    pub const PCIE_ACS_CAP: u32 = 0xa9;
    pub const PCIE_ACS_CNTL: u32 = 0xa9;
    pub const PCIE_ACS_ENH_CAP_LIST: u32 = 0xa8;
    pub const PCIE_ADV_ERR_CAP_CNTL: u32 = 0x5a;
    pub const PCIE_ADV_ERR_RPT_ENH_CAP_LIST: u32 = 0x54;
    pub const PCIE_ARI_CAP: u32 = 0xcb;
    pub const PCIE_ARI_CNTL: u32 = 0xcb;
    pub const PCIE_ARI_ENH_CAP_LIST: u32 = 0xca;
    pub const PCIE_ATS_CAP: u32 = 0xad;
    pub const PCIE_ATS_CNTL: u32 = 0xad;
    pub const PCIE_ATS_ENH_CAP_LIST: u32 = 0xac;
    pub const PCIE_BAR1_CAP: u32 = 0x81;
    pub const PCIE_BAR1_CNTL: u32 = 0x82;
    pub const PCIE_BAR2_CAP: u32 = 0x83;
    pub const PCIE_BAR2_CNTL: u32 = 0x84;
    pub const PCIE_BAR3_CAP: u32 = 0x85;
    pub const PCIE_BAR3_CNTL: u32 = 0x86;
    pub const PCIE_BAR4_CAP: u32 = 0x87;
    pub const PCIE_BAR4_CNTL: u32 = 0x88;
    pub const PCIE_BAR5_CAP: u32 = 0x89;
    pub const PCIE_BAR5_CNTL: u32 = 0x8a;
    pub const PCIE_BAR6_CAP: u32 = 0x8b;
    pub const PCIE_BAR6_CNTL: u32 = 0x8c;
    pub const PCIE_BAR_ENH_CAP_LIST: u32 = 0x80;
    pub const PCIE_CAP: u32 = 0x16;
    pub const PCIE_CAP_LIST: u32 = 0x16;
    pub const PCIE_CORR_ERR_MASK: u32 = 0x59;
    pub const PCIE_CORR_ERR_STATUS: u32 = 0x58;
    pub const PCIE_DATA: u32 = 0xf;
    pub const PCIE_DATA_2: u32 = 0xd;
    pub const PCIE_DEV_SERIAL_NUM_DW1: u32 = 0x51;
    pub const PCIE_DEV_SERIAL_NUM_DW2: u32 = 0x52;
    pub const PCIE_DEV_SERIAL_NUM_ENH_CAP_LIST: u32 = 0x50;
    pub const PCIE_DPA_CAP: u32 = 0x95;
    pub const PCIE_DPA_CNTL: u32 = 0x97;
    pub const PCIE_DPA_ENH_CAP_LIST: u32 = 0x94;
    pub const PCIE_DPA_LATENCY_INDICATOR: u32 = 0x96;
    pub const PCIE_DPA_STATUS: u32 = 0x97;
    pub const PCIE_DPA_SUBSTATE_PWR_ALLOC_0: u32 = 0x98;
    pub const PCIE_DPA_SUBSTATE_PWR_ALLOC_1: u32 = 0x98;
    pub const PCIE_DPA_SUBSTATE_PWR_ALLOC_2: u32 = 0x98;
    pub const PCIE_DPA_SUBSTATE_PWR_ALLOC_3: u32 = 0x98;
    pub const PCIE_DPA_SUBSTATE_PWR_ALLOC_4: u32 = 0x99;
    pub const PCIE_DPA_SUBSTATE_PWR_ALLOC_5: u32 = 0x99;
    pub const PCIE_DPA_SUBSTATE_PWR_ALLOC_6: u32 = 0x99;
    pub const PCIE_DPA_SUBSTATE_PWR_ALLOC_7: u32 = 0x99;
    pub const PCIE_EFUSE: u32 = 0xfc0;
    pub const PCIE_EFUSE2: u32 = 0xfc1;
    pub const PCIE_EFUSE3: u32 = 0xfc2;
    pub const PCIE_EFUSE4: u32 = 0xfc3;
    pub const PCIE_EFUSE5: u32 = 0xfc4;
    pub const PCIE_EFUSE6: u32 = 0xfc5;
    pub const PCIE_EFUSE7: u32 = 0xfc6;
    pub const PCIE_HDR_LOG0: u32 = 0x5b;
    pub const PCIE_HDR_LOG1: u32 = 0x5c;
    pub const PCIE_HDR_LOG2: u32 = 0x5d;
    pub const PCIE_HDR_LOG3: u32 = 0x5e;
    pub const PCIE_INDEX: u32 = 0xe;
    pub const PCIE_INDEX_2: u32 = 0xc;
    pub const PCIE_LANE_0_EQUALIZATION_CNTL: u32 = 0x9f;
    pub const PCIE_LANE_10_EQUALIZATION_CNTL: u32 = 0xa4;
    pub const PCIE_LANE_11_EQUALIZATION_CNTL: u32 = 0xa4;
    pub const PCIE_LANE_12_EQUALIZATION_CNTL: u32 = 0xa5;
    pub const PCIE_LANE_13_EQUALIZATION_CNTL: u32 = 0xa5;
    pub const PCIE_LANE_14_EQUALIZATION_CNTL: u32 = 0xa6;
    pub const PCIE_LANE_15_EQUALIZATION_CNTL: u32 = 0xa6;
    pub const PCIE_LANE_1_EQUALIZATION_CNTL: u32 = 0x9f;
    pub const PCIE_LANE_2_EQUALIZATION_CNTL: u32 = 0xa0;
    pub const PCIE_LANE_3_EQUALIZATION_CNTL: u32 = 0xa0;
    pub const PCIE_LANE_4_EQUALIZATION_CNTL: u32 = 0xa1;
    pub const PCIE_LANE_5_EQUALIZATION_CNTL: u32 = 0xa1;
    pub const PCIE_LANE_6_EQUALIZATION_CNTL: u32 = 0xa2;
    pub const PCIE_LANE_7_EQUALIZATION_CNTL: u32 = 0xa2;
    pub const PCIE_LANE_8_EQUALIZATION_CNTL: u32 = 0xa3;
    pub const PCIE_LANE_9_EQUALIZATION_CNTL: u32 = 0xa3;
    pub const PCIE_LANE_ERROR_STATUS: u32 = 0x9e;
    pub const PCIE_LINK_CNTL3: u32 = 0x9d;
    pub const PCIE_LTR_CAP: u32 = 0xc9;
    pub const PCIE_LTR_ENH_CAP_LIST: u32 = 0xc8;
    pub const PCIE_MC_ADDR0: u32 = 0xbe;
    pub const PCIE_MC_ADDR1: u32 = 0xbf;
    pub const PCIE_MC_BLOCK_ALL0: u32 = 0xc2;
    pub const PCIE_MC_BLOCK_ALL1: u32 = 0xc3;
    pub const PCIE_MC_BLOCK_UNTRANSLATED_0: u32 = 0xc4;
    pub const PCIE_MC_BLOCK_UNTRANSLATED_1: u32 = 0xc5;
    pub const PCIE_MC_CAP: u32 = 0xbd;
    pub const PCIE_MC_CNTL: u32 = 0xbd;
    pub const PCIE_MC_ENH_CAP_LIST: u32 = 0xbc;
    pub const PCIE_MC_RCV0: u32 = 0xc0;
    pub const PCIE_MC_RCV1: u32 = 0xc1;
    pub const PCIE_OUTSTAND_PAGE_REQ_ALLOC: u32 = 0xb3;
    pub const PCIE_OUTSTAND_PAGE_REQ_CAPACITY: u32 = 0xb2;
    pub const PCIE_PAGE_REQ_CNTL: u32 = 0xb1;
    pub const PCIE_PAGE_REQ_ENH_CAP_LIST: u32 = 0xb0;
    pub const PCIE_PAGE_REQ_STATUS: u32 = 0xb1;
    pub const PCIE_PASID_CAP: u32 = 0xb5;
    pub const PCIE_PASID_CNTL: u32 = 0xb5;
    pub const PCIE_PASID_ENH_CAP_LIST: u32 = 0xb4;
    pub const PCIE_PORT_VC_CAP_REG1: u32 = 0x45;
    pub const PCIE_PORT_VC_CAP_REG2: u32 = 0x46;
    pub const PCIE_PORT_VC_CNTL: u32 = 0x47;
    pub const PCIE_PORT_VC_STATUS: u32 = 0x47;
    pub const PCIE_PWR_BUDGET_CAP: u32 = 0x93;
    pub const PCIE_PWR_BUDGET_DATA: u32 = 0x92;
    pub const PCIE_PWR_BUDGET_DATA_SELECT: u32 = 0x91;
    pub const PCIE_PWR_BUDGET_ENH_CAP_LIST: u32 = 0x90;
    pub const PCIE_SECONDARY_ENH_CAP_LIST: u32 = 0x9c;
    pub const PCIE_SRIOV_CAP: u32 = 0xcd;
    pub const PCIE_SRIOV_CONTROL: u32 = 0xce;
    pub const PCIE_SRIOV_ENH_CAP_LIST: u32 = 0xcc;
    pub const PCIE_SRIOV_FIRST_VF_OFFSET: u32 = 0xd1;
    pub const PCIE_SRIOV_FUNC_DEP_LINK: u32 = 0xd0;
    pub const PCIE_SRIOV_INITIAL_VFS: u32 = 0xcf;
    pub const PCIE_SRIOV_NUM_VFS: u32 = 0xd0;
    pub const PCIE_SRIOV_STATUS: u32 = 0xce;
    pub const PCIE_SRIOV_SUPPORTED_PAGE_SIZE: u32 = 0xd3;
    pub const PCIE_SRIOV_SYSTEM_PAGE_SIZE: u32 = 0xd4;
    pub const PCIE_SRIOV_TOTAL_VFS: u32 = 0xcf;
    pub const PCIE_SRIOV_VF_BASE_ADDR_0: u32 = 0xd5;
    pub const PCIE_SRIOV_VF_BASE_ADDR_1: u32 = 0xd6;
    pub const PCIE_SRIOV_VF_BASE_ADDR_2: u32 = 0xd7;
    pub const PCIE_SRIOV_VF_BASE_ADDR_3: u32 = 0xd8;
    pub const PCIE_SRIOV_VF_BASE_ADDR_4: u32 = 0xd9;
    pub const PCIE_SRIOV_VF_BASE_ADDR_5: u32 = 0xda;
    pub const PCIE_SRIOV_VF_DEVICE_ID: u32 = 0xd2;
    pub const PCIE_SRIOV_VF_MIGRATION_STATE_ARRAY_OFFSET: u32 = 0xdb;
    pub const PCIE_SRIOV_VF_STRIDE: u32 = 0xd1;
    pub const PCIE_TLP_PREFIX_LOG0: u32 = 0x62;
    pub const PCIE_TLP_PREFIX_LOG1: u32 = 0x63;
    pub const PCIE_TLP_PREFIX_LOG2: u32 = 0x64;
    pub const PCIE_TLP_PREFIX_LOG3: u32 = 0x65;
    pub const PCIE_TPH_REQR_CAP: u32 = 0xb9;
    pub const PCIE_TPH_REQR_CNTL: u32 = 0xba;
    pub const PCIE_TPH_REQR_ENH_CAP_LIST: u32 = 0xb8;
    pub const PCIE_UNCORR_ERR_MASK: u32 = 0x56;
    pub const PCIE_UNCORR_ERR_SEVERITY: u32 = 0x57;
    pub const PCIE_UNCORR_ERR_STATUS: u32 = 0x55;
    pub const PCIE_VC0_RESOURCE_CAP: u32 = 0x48;
    pub const PCIE_VC0_RESOURCE_CNTL: u32 = 0x49;
    pub const PCIE_VC0_RESOURCE_STATUS: u32 = 0x4a;
    pub const PCIE_VC1_RESOURCE_CAP: u32 = 0x4b;
    pub const PCIE_VC1_RESOURCE_CNTL: u32 = 0x4c;
    pub const PCIE_VC1_RESOURCE_STATUS: u32 = 0x4d;
    pub const PCIE_VC_ENH_CAP_LIST: u32 = 0x44;
    pub const PCIE_VENDOR_SPECIFIC1: u32 = 0x42;
    pub const PCIE_VENDOR_SPECIFIC2: u32 = 0x43;
    pub const PCIE_VENDOR_SPECIFIC_ENH_CAP_LIST: u32 = 0x40;
    pub const PCIE_VENDOR_SPECIFIC_ENH_CAP_LIST_GPUIOV: u32 = 0x100;
    pub const PCIE_VENDOR_SPECIFIC_HDR: u32 = 0x41;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV: u32 = 0x101;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_CMD_CTRL_N_FUNC: u32 = 0x103;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_CMD_STATUS: u32 = 0x104;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_CONTEXT: u32 = 0x108;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_GPU_IDLE_LAT: u32 = 0x11c;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE0: u32 = 0x11d;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE1: u32 = 0x11e;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE2: u32 = 0x11f;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE3: u32 = 0x120;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE4: u32 = 0x121;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE5: u32 = 0x122;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_OFFSETS: u32 = 0x10b;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_RESET_CONTROL: u32 = 0x105;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_RESET_NOTIFICATION: u32 = 0x106;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_SCH_0: u32 = 0x124;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_SCH_1: u32 = 0x125;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_SCH_2: u32 = 0x126;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_SCH_3: u32 = 0x127;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_SRIOV_SHADOW: u32 = 0x102;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_TOTAL_FB: u32 = 0x109;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF0_FB: u32 = 0x10c;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF10_FB: u32 = 0x116;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF11_FB: u32 = 0x117;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF12_FB: u32 = 0x118;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF13_FB: u32 = 0x119;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF14_FB: u32 = 0x11a;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF15_FB: u32 = 0x11b;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF1_FB: u32 = 0x10d;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF2_FB: u32 = 0x10e;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF3_FB: u32 = 0x10f;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF4_FB: u32 = 0x110;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF5_FB: u32 = 0x111;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF6_FB: u32 = 0x112;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF7_FB: u32 = 0x113;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF8_FB: u32 = 0x114;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF9_FB: u32 = 0x115;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VM_BUSY_STATUS: u32 = 0x10a;
    pub const PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VM_INIT_STATUS: u32 = 0x107;
    pub const PEER0_FB_OFFSET_HI: u32 = 0x14f3;
    pub const PEER0_FB_OFFSET_LO: u32 = 0x14f2;
    pub const PEER1_FB_OFFSET_HI: u32 = 0x14f1;
    pub const PEER1_FB_OFFSET_LO: u32 = 0x14f0;
    pub const PEER2_FB_OFFSET_HI: u32 = 0x14ef;
    pub const PEER2_FB_OFFSET_LO: u32 = 0x14ee;
    pub const PEER3_FB_OFFSET_HI: u32 = 0x14ed;
    pub const PEER3_FB_OFFSET_LO: u32 = 0x14ec;
    pub const PEER_REG_RANGE0: u32 = 0x153e;
    pub const PEER_REG_RANGE1: u32 = 0x153f;
    pub const PMI_CAP: u32 = 0x14;
    pub const PMI_CAP_LIST: u32 = 0x14;
    pub const PMI_STATUS_CNTL: u32 = 0x15;
    pub const PROG_INTERFACE: u32 = 0x2;
    pub const REMAP_HDP_MEM_FLUSH_CNTL: u32 = 0x1426;
    pub const REMAP_HDP_REG_FLUSH_CNTL: u32 = 0x1427;
    pub const REVISION_ID: u32 = 0x2;
    pub const ROM_BASE_ADDR: u32 = 0xc;
    pub const SLAVE_HANG_ERROR: u32 = 0x153b;
    pub const SLAVE_HANG_PROTECTION_CNTL: u32 = 0x1536;
    pub const SLAVE_REQ_CREDIT_CNTL: u32 = 0x1517;
    pub const SMU_BIF_VDDGFX_PWR_STATUS: u32 = 0x14f8;
    pub const STATUS: u32 = 0x1;
    pub const SUB_CLASS: u32 = 0x2;
    pub const SWRST_COMMAND_0: u32 = 0x14a2;
    pub const SWRST_COMMAND_1: u32 = 0x14a3;
    pub const SWRST_COMMAND_STATUS: u32 = 0x14a0;
    pub const SWRST_CONTROL_0: u32 = 0x14a4;
    pub const SWRST_CONTROL_1: u32 = 0x14a5;
    pub const SWRST_CONTROL_2: u32 = 0x14a6;
    pub const SWRST_CONTROL_3: u32 = 0x14a7;
    pub const SWRST_CONTROL_4: u32 = 0x14a8;
    pub const SWRST_CONTROL_5: u32 = 0x14a9;
    pub const SWRST_CONTROL_6: u32 = 0x14aa;
    pub const SWRST_EP_COMMAND_0: u32 = 0x14ab;
    pub const SWRST_EP_CONTROL_0: u32 = 0x14ac;
    pub const SWRST_GENERAL_CONTROL: u32 = 0x14a1;
    pub const VENDOR_CAP_LIST: u32 = 0x12;
    pub const VENDOR_ID: u32 = 0x0;
    pub const VM_INIT_STATUS: u32 = 0x14d3;
}

/// Índices de registros indirectos (`ix*` en Linux).
pub mod ix {
    pub const CFG_LNC_WINDOW: u32 = 0x1508031;
    pub const LM_CONTROL: u32 = 0x1400120;
    pub const LM_LANEENABLE: u32 = 0x1400129;
    pub const LM_PCIERXMUX0: u32 = 0x1400125;
    pub const LM_PCIERXMUX1: u32 = 0x1400126;
    pub const LM_PCIERXMUX2: u32 = 0x1400127;
    pub const LM_PCIERXMUX3: u32 = 0x1400128;
    pub const LM_PCIETXMUX0: u32 = 0x1400121;
    pub const LM_PCIETXMUX1: u32 = 0x1400122;
    pub const LM_PCIETXMUX2: u32 = 0x1400123;
    pub const LM_PCIETXMUX3: u32 = 0x1400124;
    pub const LM_POWERCONTROL: u32 = 0x140012b;
    pub const LM_POWERCONTROL1: u32 = 0x140012c;
    pub const LM_POWERCONTROL2: u32 = 0x140012d;
    pub const LM_POWERCONTROL3: u32 = 0x140012e;
    pub const LM_POWERCONTROL4: u32 = 0x140012f;
    pub const LM_PRBSCONTROL: u32 = 0x140012a;
    pub const LNCNT_CONTROL: u32 = 0x1508030;
    pub const LNCNT_QUAN_THRD: u32 = 0x1508032;
    pub const LNCNT_WEIGHT: u32 = 0x1508033;
    pub const LNC_BW_WACC: u32 = 0x1508035;
    pub const LNC_CMN_WACC: u32 = 0x1508036;
    pub const LNC_TOTAL_WACC: u32 = 0x1508034;
    pub const PB0_DFT_DEBUG_CTRL_REG0: u32 = 0x120300c;
    pub const PB0_DFT_JIT_INJ_REG0: u32 = 0x1203000;
    pub const PB0_DFT_JIT_INJ_REG1: u32 = 0x1203004;
    pub const PB0_DFT_JIT_INJ_REG2: u32 = 0x1203008;
    pub const PB0_DFT_JIT_INJ_STAT_REG0: u32 = 0x1203010;
    pub const PB0_GLB_CTRL_REG0: u32 = 0x1200004;
    pub const PB0_GLB_CTRL_REG1: u32 = 0x1200008;
    pub const PB0_GLB_CTRL_REG2: u32 = 0x120000c;
    pub const PB0_GLB_CTRL_REG3: u32 = 0x1200010;
    pub const PB0_GLB_CTRL_REG4: u32 = 0x1200014;
    pub const PB0_GLB_CTRL_REG5: u32 = 0x1200018;
    pub const PB0_GLB_OVRD_REG0: u32 = 0x1200030;
    pub const PB0_GLB_OVRD_REG1: u32 = 0x1200034;
    pub const PB0_GLB_OVRD_REG2: u32 = 0x1200038;
    pub const PB0_GLB_SCI_STAT_OVRD_REG0: u32 = 0x120001c;
    pub const PB0_GLB_SCI_STAT_OVRD_REG1: u32 = 0x1200020;
    pub const PB0_GLB_SCI_STAT_OVRD_REG2: u32 = 0x1200024;
    pub const PB0_GLB_SCI_STAT_OVRD_REG3: u32 = 0x1200028;
    pub const PB0_GLB_SCI_STAT_OVRD_REG4: u32 = 0x120002c;
    pub const PB0_HW_DEBUG: u32 = 0x1202004;
    pub const PB0_PIF_BIF_CMD_STATUS: u32 = 0x1100010;
    pub const PB0_PIF_CMD_BUS_CTRL: u32 = 0x1100011;
    pub const PB0_PIF_CMD_BUS_GLB_OVRD: u32 = 0x1100013;
    pub const PB0_PIF_CTRL: u32 = 0x1100004;
    pub const PB0_PIF_GLB_OVRD: u32 = 0x110000c;
    pub const PB0_PIF_GLB_OVRD2: u32 = 0x110000d;
    pub const PB0_PIF_HW_DEBUG: u32 = 0x1100002;
    pub const PB0_PIF_LANE0_OVRD: u32 = 0x1100014;
    pub const PB0_PIF_LANE0_OVRD2: u32 = 0x1100015;
    pub const PB0_PIF_LANE1_OVRD: u32 = 0x1100016;
    pub const PB0_PIF_LANE1_OVRD2: u32 = 0x1100017;
    pub const PB0_PIF_LANE2_OVRD: u32 = 0x1100018;
    pub const PB0_PIF_LANE2_OVRD2: u32 = 0x1100019;
    pub const PB0_PIF_LANE3_OVRD: u32 = 0x110001a;
    pub const PB0_PIF_LANE3_OVRD2: u32 = 0x110001b;
    pub const PB0_PIF_LANE4_OVRD: u32 = 0x110001c;
    pub const PB0_PIF_LANE4_OVRD2: u32 = 0x110001d;
    pub const PB0_PIF_LANE5_OVRD: u32 = 0x110001e;
    pub const PB0_PIF_LANE5_OVRD2: u32 = 0x110001f;
    pub const PB0_PIF_LANE6_OVRD: u32 = 0x1100020;
    pub const PB0_PIF_LANE6_OVRD2: u32 = 0x1100021;
    pub const PB0_PIF_LANE7_OVRD: u32 = 0x1100022;
    pub const PB0_PIF_LANE7_OVRD2: u32 = 0x1100023;
    pub const PB0_PIF_RX_CTRL: u32 = 0x110000a;
    pub const PB0_PIF_RX_CTRL2: u32 = 0x110000b;
    pub const PB0_PIF_SCRATCH: u32 = 0x1100001;
    pub const PB0_PIF_STRAP_0: u32 = 0x1100003;
    pub const PB0_PIF_TX_CTRL: u32 = 0x1100008;
    pub const PB0_PIF_TX_CTRL2: u32 = 0x1100009;
    pub const PB0_PLL_LC0_CTRL_REG0: u32 = 0x1204480;
    pub const PB0_PLL_LC0_OVRD_REG0: u32 = 0x1204490;
    pub const PB0_PLL_LC0_OVRD_REG1: u32 = 0x1204494;
    pub const PB0_PLL_LC0_SCI_STAT_OVRD_REG0: u32 = 0x1204500;
    pub const PB0_PLL_LC1_SCI_STAT_OVRD_REG0: u32 = 0x1204504;
    pub const PB0_PLL_LC2_SCI_STAT_OVRD_REG0: u32 = 0x1204508;
    pub const PB0_PLL_LC3_SCI_STAT_OVRD_REG0: u32 = 0x120450c;
    pub const PB0_PLL_RO0_CTRL_REG0: u32 = 0x1204440;
    pub const PB0_PLL_RO0_OVRD_REG0: u32 = 0x1204450;
    pub const PB0_PLL_RO0_OVRD_REG1: u32 = 0x1204454;
    pub const PB0_PLL_RO0_SCI_STAT_OVRD_REG0: u32 = 0x1204460;
    pub const PB0_PLL_RO1_SCI_STAT_OVRD_REG0: u32 = 0x1204464;
    pub const PB0_PLL_RO2_SCI_STAT_OVRD_REG0: u32 = 0x1204468;
    pub const PB0_PLL_RO3_SCI_STAT_OVRD_REG0: u32 = 0x120446c;
    pub const PB0_PLL_RO_GLB_CTRL_REG0: u32 = 0x1204000;
    pub const PB0_PLL_RO_GLB_OVRD_REG0: u32 = 0x1204010;
    pub const PB0_RX_GLB_CTRL_REG0: u32 = 0x1206000;
    pub const PB0_RX_GLB_CTRL_REG1: u32 = 0x1206004;
    pub const PB0_RX_GLB_CTRL_REG2: u32 = 0x1206008;
    pub const PB0_RX_GLB_CTRL_REG3: u32 = 0x120600c;
    pub const PB0_RX_GLB_CTRL_REG4: u32 = 0x1206010;
    pub const PB0_RX_GLB_CTRL_REG5: u32 = 0x1206014;
    pub const PB0_RX_GLB_CTRL_REG6: u32 = 0x1206018;
    pub const PB0_RX_GLB_CTRL_REG7: u32 = 0x120601c;
    pub const PB0_RX_GLB_CTRL_REG8: u32 = 0x1206020;
    pub const PB0_RX_GLB_OVRD_REG0: u32 = 0x1206030;
    pub const PB0_RX_GLB_OVRD_REG1: u32 = 0x1206034;
    pub const PB0_RX_GLB_SCI_STAT_OVRD_REG0: u32 = 0x1206028;
    pub const PB0_RX_LANE0_CTRL_REG0: u32 = 0x1206440;
    pub const PB0_RX_LANE0_SCI_STAT_OVRD_REG0: u32 = 0x1206448;
    pub const PB0_RX_LANE10_CTRL_REG0: u32 = 0x1207500;
    pub const PB0_RX_LANE10_SCI_STAT_OVRD_REG0: u32 = 0x1207508;
    pub const PB0_RX_LANE11_CTRL_REG0: u32 = 0x1207600;
    pub const PB0_RX_LANE11_SCI_STAT_OVRD_REG0: u32 = 0x1207608;
    pub const PB0_RX_LANE12_CTRL_REG0: u32 = 0x1207840;
    pub const PB0_RX_LANE12_SCI_STAT_OVRD_REG0: u32 = 0x1207848;
    pub const PB0_RX_LANE13_CTRL_REG0: u32 = 0x1207880;
    pub const PB0_RX_LANE13_SCI_STAT_OVRD_REG0: u32 = 0x1207888;
    pub const PB0_RX_LANE14_CTRL_REG0: u32 = 0x1207900;
    pub const PB0_RX_LANE14_SCI_STAT_OVRD_REG0: u32 = 0x1207908;
    pub const PB0_RX_LANE15_CTRL_REG0: u32 = 0x1207a00;
    pub const PB0_RX_LANE15_SCI_STAT_OVRD_REG0: u32 = 0x1207a08;
    pub const PB0_RX_LANE1_CTRL_REG0: u32 = 0x1206480;
    pub const PB0_RX_LANE1_SCI_STAT_OVRD_REG0: u32 = 0x1206488;
    pub const PB0_RX_LANE2_CTRL_REG0: u32 = 0x1206500;
    pub const PB0_RX_LANE2_SCI_STAT_OVRD_REG0: u32 = 0x1206508;
    pub const PB0_RX_LANE3_CTRL_REG0: u32 = 0x1206600;
    pub const PB0_RX_LANE3_SCI_STAT_OVRD_REG0: u32 = 0x1206608;
    pub const PB0_RX_LANE4_CTRL_REG0: u32 = 0x1206800;
    pub const PB0_RX_LANE4_SCI_STAT_OVRD_REG0: u32 = 0x1206848;
    pub const PB0_RX_LANE5_CTRL_REG0: u32 = 0x1206880;
    pub const PB0_RX_LANE5_SCI_STAT_OVRD_REG0: u32 = 0x1206888;
    pub const PB0_RX_LANE6_CTRL_REG0: u32 = 0x1206900;
    pub const PB0_RX_LANE6_SCI_STAT_OVRD_REG0: u32 = 0x1206908;
    pub const PB0_RX_LANE7_CTRL_REG0: u32 = 0x1206a00;
    pub const PB0_RX_LANE7_SCI_STAT_OVRD_REG0: u32 = 0x1206a08;
    pub const PB0_RX_LANE8_CTRL_REG0: u32 = 0x1207440;
    pub const PB0_RX_LANE8_SCI_STAT_OVRD_REG0: u32 = 0x1207448;
    pub const PB0_RX_LANE9_CTRL_REG0: u32 = 0x1207480;
    pub const PB0_RX_LANE9_SCI_STAT_OVRD_REG0: u32 = 0x1207488;
    pub const PB0_STRAP_GLB_REG0: u32 = 0x1202020;
    pub const PB0_STRAP_GLB_REG1: u32 = 0x1202038;
    pub const PB0_STRAP_GLB_REG2: u32 = 0x120203c;
    pub const PB0_STRAP_PIN_REG0: u32 = 0x1202034;
    pub const PB0_STRAP_PLL_REG0: u32 = 0x1202030;
    pub const PB0_STRAP_RX_REG0: u32 = 0x1202028;
    pub const PB0_STRAP_RX_REG1: u32 = 0x120202c;
    pub const PB0_STRAP_TX_REG0: u32 = 0x1202024;
    pub const PB0_TX_GLB_COEFF_ACCEPT_TABLE_REG0: u32 = 0x1208014;
    pub const PB0_TX_GLB_COEFF_ACCEPT_TABLE_REG1: u32 = 0x1208018;
    pub const PB0_TX_GLB_COEFF_ACCEPT_TABLE_REG2: u32 = 0x120801c;
    pub const PB0_TX_GLB_COEFF_ACCEPT_TABLE_REG3: u32 = 0x1208020;
    pub const PB0_TX_GLB_CTRL_REG0: u32 = 0x1208000;
    pub const PB0_TX_GLB_LANE_SKEW_CTRL: u32 = 0x1208004;
    pub const PB0_TX_GLB_OVRD_REG0: u32 = 0x1208030;
    pub const PB0_TX_GLB_OVRD_REG1: u32 = 0x1208034;
    pub const PB0_TX_GLB_OVRD_REG2: u32 = 0x1208038;
    pub const PB0_TX_GLB_OVRD_REG3: u32 = 0x120803c;
    pub const PB0_TX_GLB_OVRD_REG4: u32 = 0x1208040;
    pub const PB0_TX_GLB_SCI_STAT_OVRD_REG0: u32 = 0x1208010;
    pub const PB0_TX_LANE0_CTRL_REG0: u32 = 0x1208440;
    pub const PB0_TX_LANE0_OVRD_REG0: u32 = 0x1208444;
    pub const PB0_TX_LANE0_SCI_STAT_OVRD_REG0: u32 = 0x1208448;
    pub const PB0_TX_LANE10_CTRL_REG0: u32 = 0x1209500;
    pub const PB0_TX_LANE10_OVRD_REG0: u32 = 0x1209504;
    pub const PB0_TX_LANE10_SCI_STAT_OVRD_REG0: u32 = 0x1209508;
    pub const PB0_TX_LANE11_CTRL_REG0: u32 = 0x1209600;
    pub const PB0_TX_LANE11_OVRD_REG0: u32 = 0x1209604;
    pub const PB0_TX_LANE11_SCI_STAT_OVRD_REG0: u32 = 0x1209608;
    pub const PB0_TX_LANE12_CTRL_REG0: u32 = 0x1209840;
    pub const PB0_TX_LANE12_OVRD_REG0: u32 = 0x1209844;
    pub const PB0_TX_LANE12_SCI_STAT_OVRD_REG0: u32 = 0x1209848;
    pub const PB0_TX_LANE13_CTRL_REG0: u32 = 0x1209880;
    pub const PB0_TX_LANE13_OVRD_REG0: u32 = 0x1209884;
    pub const PB0_TX_LANE13_SCI_STAT_OVRD_REG0: u32 = 0x1209888;
    pub const PB0_TX_LANE14_CTRL_REG0: u32 = 0x1209900;
    pub const PB0_TX_LANE14_OVRD_REG0: u32 = 0x1209904;
    pub const PB0_TX_LANE14_SCI_STAT_OVRD_REG0: u32 = 0x1209908;
    pub const PB0_TX_LANE15_CTRL_REG0: u32 = 0x1209a00;
    pub const PB0_TX_LANE15_OVRD_REG0: u32 = 0x1209a04;
    pub const PB0_TX_LANE15_SCI_STAT_OVRD_REG0: u32 = 0x1209a08;
    pub const PB0_TX_LANE1_CTRL_REG0: u32 = 0x1208480;
    pub const PB0_TX_LANE1_OVRD_REG0: u32 = 0x1208484;
    pub const PB0_TX_LANE1_SCI_STAT_OVRD_REG0: u32 = 0x1208488;
    pub const PB0_TX_LANE2_CTRL_REG0: u32 = 0x1208500;
    pub const PB0_TX_LANE2_OVRD_REG0: u32 = 0x1208504;
    pub const PB0_TX_LANE2_SCI_STAT_OVRD_REG0: u32 = 0x1208508;
    pub const PB0_TX_LANE3_CTRL_REG0: u32 = 0x1208600;
    pub const PB0_TX_LANE3_OVRD_REG0: u32 = 0x1208604;
    pub const PB0_TX_LANE3_SCI_STAT_OVRD_REG0: u32 = 0x1208608;
    pub const PB0_TX_LANE4_CTRL_REG0: u32 = 0x1208840;
    pub const PB0_TX_LANE4_OVRD_REG0: u32 = 0x1208844;
    pub const PB0_TX_LANE4_SCI_STAT_OVRD_REG0: u32 = 0x1208848;
    pub const PB0_TX_LANE5_CTRL_REG0: u32 = 0x1208880;
    pub const PB0_TX_LANE5_OVRD_REG0: u32 = 0x1208884;
    pub const PB0_TX_LANE5_SCI_STAT_OVRD_REG0: u32 = 0x1208888;
    pub const PB0_TX_LANE6_CTRL_REG0: u32 = 0x1208900;
    pub const PB0_TX_LANE6_OVRD_REG0: u32 = 0x1208904;
    pub const PB0_TX_LANE6_SCI_STAT_OVRD_REG0: u32 = 0x1208908;
    pub const PB0_TX_LANE7_CTRL_REG0: u32 = 0x1208a00;
    pub const PB0_TX_LANE7_OVRD_REG0: u32 = 0x1208a04;
    pub const PB0_TX_LANE7_SCI_STAT_OVRD_REG0: u32 = 0x1208a08;
    pub const PB0_TX_LANE8_CTRL_REG0: u32 = 0x1209440;
    pub const PB0_TX_LANE8_OVRD_REG0: u32 = 0x1209444;
    pub const PB0_TX_LANE8_SCI_STAT_OVRD_REG0: u32 = 0x1209448;
    pub const PB0_TX_LANE9_CTRL_REG0: u32 = 0x1209480;
    pub const PB0_TX_LANE9_OVRD_REG0: u32 = 0x1209484;
    pub const PB0_TX_LANE9_SCI_STAT_OVRD_REG0: u32 = 0x1209488;
    pub const PB1_DFT_DEBUG_CTRL_REG0: u32 = 0x220300c;
    pub const PB1_DFT_JIT_INJ_REG0: u32 = 0x2203000;
    pub const PB1_DFT_JIT_INJ_REG1: u32 = 0x2203004;
    pub const PB1_DFT_JIT_INJ_REG2: u32 = 0x2203008;
    pub const PB1_DFT_JIT_INJ_STAT_REG0: u32 = 0x2203010;
    pub const PB1_GLB_CTRL_REG0: u32 = 0x2200004;
    pub const PB1_GLB_CTRL_REG1: u32 = 0x2200008;
    pub const PB1_GLB_CTRL_REG2: u32 = 0x220000c;
    pub const PB1_GLB_CTRL_REG3: u32 = 0x2200010;
    pub const PB1_GLB_CTRL_REG4: u32 = 0x2200014;
    pub const PB1_GLB_CTRL_REG5: u32 = 0x2200018;
    pub const PB1_GLB_OVRD_REG0: u32 = 0x2200030;
    pub const PB1_GLB_OVRD_REG1: u32 = 0x2200034;
    pub const PB1_GLB_OVRD_REG2: u32 = 0x2200038;
    pub const PB1_GLB_SCI_STAT_OVRD_REG0: u32 = 0x220001c;
    pub const PB1_GLB_SCI_STAT_OVRD_REG1: u32 = 0x2200020;
    pub const PB1_GLB_SCI_STAT_OVRD_REG2: u32 = 0x2200024;
    pub const PB1_GLB_SCI_STAT_OVRD_REG3: u32 = 0x2200028;
    pub const PB1_GLB_SCI_STAT_OVRD_REG4: u32 = 0x220002c;
    pub const PB1_HW_DEBUG: u32 = 0x2202004;
    pub const PB1_PIF_BIF_CMD_STATUS: u32 = 0x2100010;
    pub const PB1_PIF_CMD_BUS_CTRL: u32 = 0x2100011;
    pub const PB1_PIF_CMD_BUS_GLB_OVRD: u32 = 0x2100013;
    pub const PB1_PIF_CTRL: u32 = 0x2100004;
    pub const PB1_PIF_GLB_OVRD: u32 = 0x210000c;
    pub const PB1_PIF_GLB_OVRD2: u32 = 0x210000d;
    pub const PB1_PIF_HW_DEBUG: u32 = 0x2100002;
    pub const PB1_PIF_LANE0_OVRD: u32 = 0x2100014;
    pub const PB1_PIF_LANE0_OVRD2: u32 = 0x2100015;
    pub const PB1_PIF_LANE1_OVRD: u32 = 0x2100016;
    pub const PB1_PIF_LANE1_OVRD2: u32 = 0x2100017;
    pub const PB1_PIF_LANE2_OVRD: u32 = 0x2100018;
    pub const PB1_PIF_LANE2_OVRD2: u32 = 0x2100019;
    pub const PB1_PIF_LANE3_OVRD: u32 = 0x210001a;
    pub const PB1_PIF_LANE3_OVRD2: u32 = 0x210001b;
    pub const PB1_PIF_LANE4_OVRD: u32 = 0x210001c;
    pub const PB1_PIF_LANE4_OVRD2: u32 = 0x210001d;
    pub const PB1_PIF_LANE5_OVRD: u32 = 0x210001e;
    pub const PB1_PIF_LANE5_OVRD2: u32 = 0x210001f;
    pub const PB1_PIF_LANE6_OVRD: u32 = 0x2100020;
    pub const PB1_PIF_LANE6_OVRD2: u32 = 0x2100021;
    pub const PB1_PIF_LANE7_OVRD: u32 = 0x2100022;
    pub const PB1_PIF_LANE7_OVRD2: u32 = 0x2100023;
    pub const PB1_PIF_RX_CTRL: u32 = 0x210000a;
    pub const PB1_PIF_RX_CTRL2: u32 = 0x210000b;
    pub const PB1_PIF_SCRATCH: u32 = 0x2100001;
    pub const PB1_PIF_STRAP_0: u32 = 0x2100003;
    pub const PB1_PIF_TX_CTRL: u32 = 0x2100008;
    pub const PB1_PIF_TX_CTRL2: u32 = 0x2100009;
    pub const PB1_PLL_LC0_CTRL_REG0: u32 = 0x2204480;
    pub const PB1_PLL_LC0_OVRD_REG0: u32 = 0x2204490;
    pub const PB1_PLL_LC0_OVRD_REG1: u32 = 0x2204494;
    pub const PB1_PLL_LC0_SCI_STAT_OVRD_REG0: u32 = 0x2204500;
    pub const PB1_PLL_LC1_SCI_STAT_OVRD_REG0: u32 = 0x2204504;
    pub const PB1_PLL_LC2_SCI_STAT_OVRD_REG0: u32 = 0x2204508;
    pub const PB1_PLL_LC3_SCI_STAT_OVRD_REG0: u32 = 0x220450c;
    pub const PB1_PLL_RO0_CTRL_REG0: u32 = 0x2204440;
    pub const PB1_PLL_RO0_OVRD_REG0: u32 = 0x2204450;
    pub const PB1_PLL_RO0_OVRD_REG1: u32 = 0x2204454;
    pub const PB1_PLL_RO0_SCI_STAT_OVRD_REG0: u32 = 0x2204460;
    pub const PB1_PLL_RO1_SCI_STAT_OVRD_REG0: u32 = 0x2204464;
    pub const PB1_PLL_RO2_SCI_STAT_OVRD_REG0: u32 = 0x2204468;
    pub const PB1_PLL_RO3_SCI_STAT_OVRD_REG0: u32 = 0x220446c;
    pub const PB1_PLL_RO_GLB_CTRL_REG0: u32 = 0x2204000;
    pub const PB1_PLL_RO_GLB_OVRD_REG0: u32 = 0x2204010;
    pub const PB1_RX_GLB_CTRL_REG0: u32 = 0x2206000;
    pub const PB1_RX_GLB_CTRL_REG1: u32 = 0x2206004;
    pub const PB1_RX_GLB_CTRL_REG2: u32 = 0x2206008;
    pub const PB1_RX_GLB_CTRL_REG3: u32 = 0x220600c;
    pub const PB1_RX_GLB_CTRL_REG4: u32 = 0x2206010;
    pub const PB1_RX_GLB_CTRL_REG5: u32 = 0x2206014;
    pub const PB1_RX_GLB_CTRL_REG6: u32 = 0x2206018;
    pub const PB1_RX_GLB_CTRL_REG7: u32 = 0x220601c;
    pub const PB1_RX_GLB_CTRL_REG8: u32 = 0x2206020;
    pub const PB1_RX_GLB_OVRD_REG0: u32 = 0x2206030;
    pub const PB1_RX_GLB_OVRD_REG1: u32 = 0x2206034;
    pub const PB1_RX_GLB_SCI_STAT_OVRD_REG0: u32 = 0x2206028;
    pub const PB1_RX_LANE0_CTRL_REG0: u32 = 0x2206440;
    pub const PB1_RX_LANE0_SCI_STAT_OVRD_REG0: u32 = 0x2206448;
    pub const PB1_RX_LANE10_CTRL_REG0: u32 = 0x2207500;
    pub const PB1_RX_LANE10_SCI_STAT_OVRD_REG0: u32 = 0x2207508;
    pub const PB1_RX_LANE11_CTRL_REG0: u32 = 0x2207600;
    pub const PB1_RX_LANE11_SCI_STAT_OVRD_REG0: u32 = 0x2207608;
    pub const PB1_RX_LANE12_CTRL_REG0: u32 = 0x2207840;
    pub const PB1_RX_LANE12_SCI_STAT_OVRD_REG0: u32 = 0x2207848;
    pub const PB1_RX_LANE13_CTRL_REG0: u32 = 0x2207880;
    pub const PB1_RX_LANE13_SCI_STAT_OVRD_REG0: u32 = 0x2207888;
    pub const PB1_RX_LANE14_CTRL_REG0: u32 = 0x2207900;
    pub const PB1_RX_LANE14_SCI_STAT_OVRD_REG0: u32 = 0x2207908;
    pub const PB1_RX_LANE15_CTRL_REG0: u32 = 0x2207a00;
    pub const PB1_RX_LANE15_SCI_STAT_OVRD_REG0: u32 = 0x2207a08;
    pub const PB1_RX_LANE1_CTRL_REG0: u32 = 0x2206480;
    pub const PB1_RX_LANE1_SCI_STAT_OVRD_REG0: u32 = 0x2206488;
    pub const PB1_RX_LANE2_CTRL_REG0: u32 = 0x2206500;
    pub const PB1_RX_LANE2_SCI_STAT_OVRD_REG0: u32 = 0x2206508;
    pub const PB1_RX_LANE3_CTRL_REG0: u32 = 0x2206600;
    pub const PB1_RX_LANE3_SCI_STAT_OVRD_REG0: u32 = 0x2206608;
    pub const PB1_RX_LANE4_CTRL_REG0: u32 = 0x2206800;
    pub const PB1_RX_LANE4_SCI_STAT_OVRD_REG0: u32 = 0x2206848;
    pub const PB1_RX_LANE5_CTRL_REG0: u32 = 0x2206880;
    pub const PB1_RX_LANE5_SCI_STAT_OVRD_REG0: u32 = 0x2206888;
    pub const PB1_RX_LANE6_CTRL_REG0: u32 = 0x2206900;
    pub const PB1_RX_LANE6_SCI_STAT_OVRD_REG0: u32 = 0x2206908;
    pub const PB1_RX_LANE7_CTRL_REG0: u32 = 0x2206a00;
    pub const PB1_RX_LANE7_SCI_STAT_OVRD_REG0: u32 = 0x2206a08;
    pub const PB1_RX_LANE8_CTRL_REG0: u32 = 0x2207440;
    pub const PB1_RX_LANE8_SCI_STAT_OVRD_REG0: u32 = 0x2207448;
    pub const PB1_RX_LANE9_CTRL_REG0: u32 = 0x2207480;
    pub const PB1_RX_LANE9_SCI_STAT_OVRD_REG0: u32 = 0x2207488;
    pub const PB1_STRAP_GLB_REG0: u32 = 0x2202020;
    pub const PB1_STRAP_GLB_REG1: u32 = 0x2202038;
    pub const PB1_STRAP_GLB_REG2: u32 = 0x220203c;
    pub const PB1_STRAP_PIN_REG0: u32 = 0x2202034;
    pub const PB1_STRAP_PLL_REG0: u32 = 0x2202030;
    pub const PB1_STRAP_RX_REG0: u32 = 0x2202028;
    pub const PB1_STRAP_RX_REG1: u32 = 0x220202c;
    pub const PB1_STRAP_TX_REG0: u32 = 0x2202024;
    pub const PB1_TX_GLB_COEFF_ACCEPT_TABLE_REG0: u32 = 0x2208014;
    pub const PB1_TX_GLB_COEFF_ACCEPT_TABLE_REG1: u32 = 0x2208018;
    pub const PB1_TX_GLB_COEFF_ACCEPT_TABLE_REG2: u32 = 0x220801c;
    pub const PB1_TX_GLB_COEFF_ACCEPT_TABLE_REG3: u32 = 0x2208020;
    pub const PB1_TX_GLB_CTRL_REG0: u32 = 0x2208000;
    pub const PB1_TX_GLB_LANE_SKEW_CTRL: u32 = 0x2208004;
    pub const PB1_TX_GLB_OVRD_REG0: u32 = 0x2208030;
    pub const PB1_TX_GLB_OVRD_REG1: u32 = 0x2208034;
    pub const PB1_TX_GLB_OVRD_REG2: u32 = 0x2208038;
    pub const PB1_TX_GLB_OVRD_REG3: u32 = 0x220803c;
    pub const PB1_TX_GLB_OVRD_REG4: u32 = 0x2208040;
    pub const PB1_TX_GLB_SCI_STAT_OVRD_REG0: u32 = 0x2208010;
    pub const PB1_TX_LANE0_CTRL_REG0: u32 = 0x2208440;
    pub const PB1_TX_LANE0_OVRD_REG0: u32 = 0x2208444;
    pub const PB1_TX_LANE0_SCI_STAT_OVRD_REG0: u32 = 0x2208448;
    pub const PB1_TX_LANE10_CTRL_REG0: u32 = 0x2209500;
    pub const PB1_TX_LANE10_OVRD_REG0: u32 = 0x2209504;
    pub const PB1_TX_LANE10_SCI_STAT_OVRD_REG0: u32 = 0x2209508;
    pub const PB1_TX_LANE11_CTRL_REG0: u32 = 0x2209600;
    pub const PB1_TX_LANE11_OVRD_REG0: u32 = 0x2209604;
    pub const PB1_TX_LANE11_SCI_STAT_OVRD_REG0: u32 = 0x2209608;
    pub const PB1_TX_LANE12_CTRL_REG0: u32 = 0x2209840;
    pub const PB1_TX_LANE12_OVRD_REG0: u32 = 0x2209844;
    pub const PB1_TX_LANE12_SCI_STAT_OVRD_REG0: u32 = 0x2209848;
    pub const PB1_TX_LANE13_CTRL_REG0: u32 = 0x2209880;
    pub const PB1_TX_LANE13_OVRD_REG0: u32 = 0x2209884;
    pub const PB1_TX_LANE13_SCI_STAT_OVRD_REG0: u32 = 0x2209888;
    pub const PB1_TX_LANE14_CTRL_REG0: u32 = 0x2209900;
    pub const PB1_TX_LANE14_OVRD_REG0: u32 = 0x2209904;
    pub const PB1_TX_LANE14_SCI_STAT_OVRD_REG0: u32 = 0x2209908;
    pub const PB1_TX_LANE15_CTRL_REG0: u32 = 0x2209a00;
    pub const PB1_TX_LANE15_OVRD_REG0: u32 = 0x2209a04;
    pub const PB1_TX_LANE15_SCI_STAT_OVRD_REG0: u32 = 0x2209a08;
    pub const PB1_TX_LANE1_CTRL_REG0: u32 = 0x2208480;
    pub const PB1_TX_LANE1_OVRD_REG0: u32 = 0x2208484;
    pub const PB1_TX_LANE1_SCI_STAT_OVRD_REG0: u32 = 0x2208488;
    pub const PB1_TX_LANE2_CTRL_REG0: u32 = 0x2208500;
    pub const PB1_TX_LANE2_OVRD_REG0: u32 = 0x2208504;
    pub const PB1_TX_LANE2_SCI_STAT_OVRD_REG0: u32 = 0x2208508;
    pub const PB1_TX_LANE3_CTRL_REG0: u32 = 0x2208600;
    pub const PB1_TX_LANE3_OVRD_REG0: u32 = 0x2208604;
    pub const PB1_TX_LANE3_SCI_STAT_OVRD_REG0: u32 = 0x2208608;
    pub const PB1_TX_LANE4_CTRL_REG0: u32 = 0x2208840;
    pub const PB1_TX_LANE4_OVRD_REG0: u32 = 0x2208844;
    pub const PB1_TX_LANE4_SCI_STAT_OVRD_REG0: u32 = 0x2208848;
    pub const PB1_TX_LANE5_CTRL_REG0: u32 = 0x2208880;
    pub const PB1_TX_LANE5_OVRD_REG0: u32 = 0x2208884;
    pub const PB1_TX_LANE5_SCI_STAT_OVRD_REG0: u32 = 0x2208888;
    pub const PB1_TX_LANE6_CTRL_REG0: u32 = 0x2208900;
    pub const PB1_TX_LANE6_OVRD_REG0: u32 = 0x2208904;
    pub const PB1_TX_LANE6_SCI_STAT_OVRD_REG0: u32 = 0x2208908;
    pub const PB1_TX_LANE7_CTRL_REG0: u32 = 0x2208a00;
    pub const PB1_TX_LANE7_OVRD_REG0: u32 = 0x2208a04;
    pub const PB1_TX_LANE7_SCI_STAT_OVRD_REG0: u32 = 0x2208a08;
    pub const PB1_TX_LANE8_CTRL_REG0: u32 = 0x2209440;
    pub const PB1_TX_LANE8_OVRD_REG0: u32 = 0x2209444;
    pub const PB1_TX_LANE8_SCI_STAT_OVRD_REG0: u32 = 0x2209448;
    pub const PB1_TX_LANE9_CTRL_REG0: u32 = 0x2209480;
    pub const PB1_TX_LANE9_OVRD_REG0: u32 = 0x2209484;
    pub const PB1_TX_LANE9_SCI_STAT_OVRD_REG0: u32 = 0x2209488;
    pub const PCIEP_BCH_ECC_CNTL: u32 = 0x100100d0;
    pub const PCIEP_ERROR_INJECT_PHYSICAL: u32 = 0x10010083;
    pub const PCIEP_ERROR_INJECT_TRANSACTION: u32 = 0x10010084;
    pub const PCIEP_HPGI: u32 = 0x100100da;
    pub const PCIEP_HPGI_PRIVATE: u32 = 0x100100d2;
    pub const PCIEP_HW_DEBUG: u32 = 0x10010002;
    pub const PCIEP_PORT_CNTL: u32 = 0x10010010;
    pub const PCIEP_RESERVED: u32 = 0x10010000;
    pub const PCIEP_SCRATCH: u32 = 0x10010001;
    pub const PCIEP_SRIOV_PRIV_CTRL: u32 = 0x10010085;
    pub const PCIEP_STRAP_LC: u32 = 0x100100c0;
    pub const PCIEP_STRAP_MISC: u32 = 0x100100c1;
    pub const PCIE_BUS_CNTL: u32 = 0x1400021;
    pub const PCIE_CFG_CNTL: u32 = 0x140003c;
    pub const PCIE_CI_CNTL: u32 = 0x1400020;
    pub const PCIE_CNTL: u32 = 0x1400010;
    pub const PCIE_CNTL2: u32 = 0x140001c;
    pub const PCIE_CONFIG_CNTL: u32 = 0x1400011;
    pub const PCIE_DEBUG_CNTL: u32 = 0x1400012;
    pub const PCIE_ERR_CNTL: u32 = 0x1001006a;
    pub const PCIE_F0_DPA_CAP: u32 = 0x14000e0;
    pub const PCIE_F0_DPA_CNTL: u32 = 0x14000e5;
    pub const PCIE_F0_DPA_LATENCY_INDICATOR: u32 = 0x14000e4;
    pub const PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_0: u32 = 0x14000e7;
    pub const PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_1: u32 = 0x14000e8;
    pub const PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_2: u32 = 0x14000e9;
    pub const PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_3: u32 = 0x14000ea;
    pub const PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_4: u32 = 0x14000eb;
    pub const PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_5: u32 = 0x14000ec;
    pub const PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_6: u32 = 0x14000ed;
    pub const PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_7: u32 = 0x14000ee;
    pub const PCIE_FC_CPL: u32 = 0x10010062;
    pub const PCIE_FC_NP: u32 = 0x10010061;
    pub const PCIE_FC_P: u32 = 0x10010060;
    pub const PCIE_HOLD_TRAINING_A: u32 = 0x1500820;
    pub const PCIE_HW_DEBUG: u32 = 0x1400002;
    pub const PCIE_I2C_REG_ADDR_EXPAND: u32 = 0x140003a;
    pub const PCIE_I2C_REG_DATA: u32 = 0x140003b;
    pub const PCIE_IDLE_STATUS: u32 = 0x1400062;
    pub const PCIE_INT_CNTL: u32 = 0x140001a;
    pub const PCIE_INT_STATUS: u32 = 0x140001b;
    pub const PCIE_LC_BEST_EQ_SETTINGS: u32 = 0x100100b9;
    pub const PCIE_LC_BW_CHANGE_CNTL: u32 = 0x100100b2;
    pub const PCIE_LC_CDR_CNTL: u32 = 0x100100b3;
    pub const PCIE_LC_CNTL: u32 = 0x100100a0;
    pub const PCIE_LC_CNTL2: u32 = 0x100100b1;
    pub const PCIE_LC_CNTL3: u32 = 0x100100b5;
    pub const PCIE_LC_CNTL4: u32 = 0x100100b6;
    pub const PCIE_LC_CNTL5: u32 = 0x100100b7;
    pub const PCIE_LC_CNTL6: u32 = 0x100100bb;
    pub const PCIE_LC_FORCE_COEFF: u32 = 0x100100b8;
    pub const PCIE_LC_FORCE_EQ_REQ_COEFF: u32 = 0x100100ba;
    pub const PCIE_LC_LANE_CNTL: u32 = 0x100100b4;
    pub const PCIE_LC_LINK_WIDTH_CNTL: u32 = 0x100100a2;
    pub const PCIE_LC_N_FTS_CNTL: u32 = 0x100100a3;
    pub const PCIE_LC_PM_CNTL: u32 = 0x140003d;
    pub const PCIE_LC_SPEED_CNTL: u32 = 0x100100a4;
    pub const PCIE_LC_STATE0: u32 = 0x100100a5;
    pub const PCIE_LC_STATE1: u32 = 0x100100a6;
    pub const PCIE_LC_STATE10: u32 = 0x1400026;
    pub const PCIE_LC_STATE11: u32 = 0x1400027;
    pub const PCIE_LC_STATE2: u32 = 0x100100a7;
    pub const PCIE_LC_STATE3: u32 = 0x100100a8;
    pub const PCIE_LC_STATE4: u32 = 0x100100a9;
    pub const PCIE_LC_STATE5: u32 = 0x100100aa;
    pub const PCIE_LC_STATE6: u32 = 0x1400022;
    pub const PCIE_LC_STATE7: u32 = 0x1400023;
    pub const PCIE_LC_STATE8: u32 = 0x1400024;
    pub const PCIE_LC_STATE9: u32 = 0x1400025;
    pub const PCIE_LC_STATUS1: u32 = 0x1400028;
    pub const PCIE_LC_STATUS2: u32 = 0x1400029;
    pub const PCIE_LC_TRAINING_CNTL: u32 = 0x100100a1;
    pub const PCIE_OBFF_CNTL: u32 = 0x1400061;
    pub const PCIE_PERF_CNTL_EVENT0_PORT_SEL: u32 = 0x1400093;
    pub const PCIE_PERF_CNTL_EVENT1_PORT_SEL: u32 = 0x1400094;
    pub const PCIE_PERF_CNTL_MST_C_CLK: u32 = 0x1400087;
    pub const PCIE_PERF_CNTL_MST_R_CLK: u32 = 0x1400084;
    pub const PCIE_PERF_CNTL_SLV_NS_C_CLK: u32 = 0x1400090;
    pub const PCIE_PERF_CNTL_SLV_R_CLK: u32 = 0x140008a;
    pub const PCIE_PERF_CNTL_SLV_S_C_CLK: u32 = 0x140008d;
    pub const PCIE_PERF_CNTL_TXCLK: u32 = 0x1400081;
    pub const PCIE_PERF_CNTL_TXCLK2: u32 = 0x1400095;
    pub const PCIE_PERF_COUNT0_MST_C_CLK: u32 = 0x1400088;
    pub const PCIE_PERF_COUNT0_MST_R_CLK: u32 = 0x1400085;
    pub const PCIE_PERF_COUNT0_SLV_NS_C_CLK: u32 = 0x1400091;
    pub const PCIE_PERF_COUNT0_SLV_R_CLK: u32 = 0x140008b;
    pub const PCIE_PERF_COUNT0_SLV_S_C_CLK: u32 = 0x140008e;
    pub const PCIE_PERF_COUNT0_TXCLK: u32 = 0x1400082;
    pub const PCIE_PERF_COUNT0_TXCLK2: u32 = 0x1400096;
    pub const PCIE_PERF_COUNT1_MST_C_CLK: u32 = 0x1400089;
    pub const PCIE_PERF_COUNT1_MST_R_CLK: u32 = 0x1400086;
    pub const PCIE_PERF_COUNT1_SLV_NS_C_CLK: u32 = 0x1400092;
    pub const PCIE_PERF_COUNT1_SLV_R_CLK: u32 = 0x140008c;
    pub const PCIE_PERF_COUNT1_SLV_S_C_CLK: u32 = 0x140008f;
    pub const PCIE_PERF_COUNT1_TXCLK: u32 = 0x1400083;
    pub const PCIE_PERF_COUNT1_TXCLK2: u32 = 0x1400097;
    pub const PCIE_PERF_COUNT_CNTL: u32 = 0x1400080;
    pub const PCIE_PRBS_CLR: u32 = 0x14000c8;
    pub const PCIE_PRBS_ERRCNT_0: u32 = 0x14000d0;
    pub const PCIE_PRBS_ERRCNT_1: u32 = 0x14000d1;
    pub const PCIE_PRBS_ERRCNT_10: u32 = 0x14000da;
    pub const PCIE_PRBS_ERRCNT_11: u32 = 0x14000db;
    pub const PCIE_PRBS_ERRCNT_12: u32 = 0x14000dc;
    pub const PCIE_PRBS_ERRCNT_13: u32 = 0x14000dd;
    pub const PCIE_PRBS_ERRCNT_14: u32 = 0x14000de;
    pub const PCIE_PRBS_ERRCNT_15: u32 = 0x14000df;
    pub const PCIE_PRBS_ERRCNT_2: u32 = 0x14000d2;
    pub const PCIE_PRBS_ERRCNT_3: u32 = 0x14000d3;
    pub const PCIE_PRBS_ERRCNT_4: u32 = 0x14000d4;
    pub const PCIE_PRBS_ERRCNT_5: u32 = 0x14000d5;
    pub const PCIE_PRBS_ERRCNT_6: u32 = 0x14000d6;
    pub const PCIE_PRBS_ERRCNT_7: u32 = 0x14000d7;
    pub const PCIE_PRBS_ERRCNT_8: u32 = 0x14000d8;
    pub const PCIE_PRBS_ERRCNT_9: u32 = 0x14000d9;
    pub const PCIE_PRBS_FREERUN: u32 = 0x14000cb;
    pub const PCIE_PRBS_HI_BITCNT: u32 = 0x14000cf;
    pub const PCIE_PRBS_LO_BITCNT: u32 = 0x14000ce;
    pub const PCIE_PRBS_MISC: u32 = 0x14000cc;
    pub const PCIE_PRBS_STATUS1: u32 = 0x14000c9;
    pub const PCIE_PRBS_STATUS2: u32 = 0x14000ca;
    pub const PCIE_PRBS_USER_PATTERN: u32 = 0x14000cd;
    pub const PCIE_P_BUF_STATUS: u32 = 0x1400041;
    pub const PCIE_P_CNTL: u32 = 0x1400040;
    pub const PCIE_P_DECODER_STATUS: u32 = 0x1400042;
    pub const PCIE_P_MISC_STATUS: u32 = 0x1400043;
    pub const PCIE_P_PORT_LANE_STATUS: u32 = 0x10010050;
    pub const PCIE_P_RCV_L0S_FTS_DET: u32 = 0x1400050;
    pub const PCIE_RESERVED: u32 = 0x1400000;
    pub const PCIE_RXDET_OVERRIDE: u32 = 0x130800a;
    pub const PCIE_RX_CNTL: u32 = 0x10010070;
    pub const PCIE_RX_CNTL2: u32 = 0x140001d;
    pub const PCIE_RX_CNTL3: u32 = 0x10010074;
    pub const PCIE_RX_CREDITS_ALLOCATED_CPL: u32 = 0x10010082;
    pub const PCIE_RX_CREDITS_ALLOCATED_NP: u32 = 0x10010081;
    pub const PCIE_RX_CREDITS_ALLOCATED_P: u32 = 0x10010080;
    pub const PCIE_RX_EXPECTED_SEQNUM: u32 = 0x10010071;
    pub const PCIE_RX_LAST_TLP0: u32 = 0x1400031;
    pub const PCIE_RX_LAST_TLP1: u32 = 0x1400032;
    pub const PCIE_RX_LAST_TLP2: u32 = 0x1400033;
    pub const PCIE_RX_LAST_TLP3: u32 = 0x1400034;
    pub const PCIE_RX_NUM_NAK: u32 = 0x140000e;
    pub const PCIE_RX_NUM_NAK_GENERATED: u32 = 0x140000f;
    pub const PCIE_RX_VENDOR_SPECIFIC: u32 = 0x10010072;
    pub const PCIE_SCRATCH: u32 = 0x1400001;
    pub const PCIE_STRAP_F0: u32 = 0x14000b0;
    pub const PCIE_STRAP_F1: u32 = 0x14000b1;
    pub const PCIE_STRAP_F2: u32 = 0x14000b2;
    pub const PCIE_STRAP_F3: u32 = 0x14000b3;
    pub const PCIE_STRAP_F4: u32 = 0x14000b4;
    pub const PCIE_STRAP_F5: u32 = 0x14000b5;
    pub const PCIE_STRAP_F6: u32 = 0x14000b6;
    pub const PCIE_STRAP_I2C_BD: u32 = 0x14000c4;
    pub const PCIE_STRAP_MISC: u32 = 0x14000c0;
    pub const PCIE_STRAP_MISC2: u32 = 0x14000c1;
    pub const PCIE_STRAP_MSIX: u32 = 0x14000b7;
    pub const PCIE_STRAP_PI: u32 = 0x14000c2;
    pub const PCIE_TX_ACK_LATENCY_LIMIT: u32 = 0x10010026;
    pub const PCIE_TX_CNTL: u32 = 0x10010020;
    pub const PCIE_TX_CREDITS_ADVT_CPL: u32 = 0x10010032;
    pub const PCIE_TX_CREDITS_ADVT_NP: u32 = 0x10010031;
    pub const PCIE_TX_CREDITS_ADVT_P: u32 = 0x10010030;
    pub const PCIE_TX_CREDITS_FCU_THRESHOLD: u32 = 0x10010037;
    pub const PCIE_TX_CREDITS_INIT_CPL: u32 = 0x10010035;
    pub const PCIE_TX_CREDITS_INIT_NP: u32 = 0x10010034;
    pub const PCIE_TX_CREDITS_INIT_P: u32 = 0x10010033;
    pub const PCIE_TX_CREDITS_STATUS: u32 = 0x10010036;
    pub const PCIE_TX_F0_ATTR_CNTL: u32 = 0x140001e;
    pub const PCIE_TX_F1_F2_ATTR_CNTL: u32 = 0x140001f;
    pub const PCIE_TX_LAST_TLP0: u32 = 0x1400035;
    pub const PCIE_TX_LAST_TLP1: u32 = 0x1400036;
    pub const PCIE_TX_LAST_TLP2: u32 = 0x1400037;
    pub const PCIE_TX_LAST_TLP3: u32 = 0x1400038;
    pub const PCIE_TX_LTR_CNTL: u32 = 0x1400060;
    pub const PCIE_TX_REPLAY: u32 = 0x10010025;
    pub const PCIE_TX_REQUESTER_ID: u32 = 0x10010021;
    pub const PCIE_TX_REQUEST_NUM_CNTL: u32 = 0x10010023;
    pub const PCIE_TX_SEQ: u32 = 0x10010024;
    pub const PCIE_TX_VENDOR_SPECIFIC: u32 = 0x10010022;
    pub const PCIE_WPR_CNTL: u32 = 0x1400030;
    pub const PCIE_WRAP_DTM_MISC: u32 = 0x1308006;
    pub const PCIE_WRAP_MISC: u32 = 0x1308008;
    pub const PCIE_WRAP_PIF_MISC: u32 = 0x1308009;
    pub const PCIE_WRAP_REG_TARG_MISC: u32 = 0x1308005;
    pub const PCIE_WRAP_SCRATCH1: u32 = 0x1308001;
    pub const PCIE_WRAP_SCRATCH2: u32 = 0x1308002;
    pub const PCIE_WRAP_TURNAROUND_DAISYCHAIN: u32 = 0x1308007;
    pub const REG_ADAPT_pciecore0_CONTROL: u32 = 0x1308090;
    pub const REG_ADAPT_pif0_CONTROL: u32 = 0x1308098;
    pub const REG_ADAPT_pwregr_CONTROL: u32 = 0x1308097;
    pub const REG_ADAPT_pwregt_CONTROL: u32 = 0x1308096;
    pub const SWRST_COMMAND_1: u32 = 0x1400103;
}

/// Campos por registro (`REG__CAMPO_MASK` / `__SHIFT` en Linux).
pub mod fields {
    use super::Field;
    pub mod ADAPTER_ID {
        use super::Field;
        pub const SUBSYSTEM_ID: Field = Field::new(0xffff0000, 16);
        pub const SUBSYSTEM_VENDOR_ID: Field = Field::new(0xffff, 0);
    }
    pub mod ADAPTER_ID_W {
        use super::Field;
        pub const SUBSYSTEM_ID: Field = Field::new(0xffff0000, 16);
        pub const SUBSYSTEM_VENDOR_ID: Field = Field::new(0xffff, 0);
    }
    pub mod BACO_CNTL {
        use super::Field;
        pub const BACO_ANA_ISO_DIS: Field = Field::new(0x80, 7);
        pub const BACO_BCLK_OFF: Field = Field::new(0x2, 1);
        pub const BACO_BF_MEM_PHY_ISO_CNTRL: Field = Field::new(0x20000, 17);
        pub const BACO_BIF_SCLK_SWITCH: Field = Field::new(0x40000, 18);
        pub const BACO_EN: Field = Field::new(0x1, 0);
        pub const BACO_HANG_PROTECTION_EN: Field = Field::new(0x20, 5);
        pub const BACO_ISO_DIS: Field = Field::new(0x4, 2);
        pub const BACO_MODE: Field = Field::new(0x40, 6);
        pub const BACO_POWER_OFF: Field = Field::new(0x8, 3);
        pub const BACO_POWER_OFF_DRAM: Field = Field::new(0x10000, 16);
        pub const BACO_RESET_EN: Field = Field::new(0x10, 4);
        pub const PWRGOOD_BF: Field = Field::new(0x200, 9);
        pub const PWRGOOD_DVO: Field = Field::new(0x1000, 12);
        pub const PWRGOOD_GPIO: Field = Field::new(0x400, 10);
        pub const PWRGOOD_IDSC: Field = Field::new(0x2000, 13);
        pub const PWRGOOD_MEM: Field = Field::new(0x800, 11);
        pub const RCU_BIF_CONFIG_DONE: Field = Field::new(0x100, 8);
    }
    pub mod BACO_CNTL_MISC {
        use super::Field;
        pub const BACO_LINK_RST_WIDTH_SEL: Field = Field::new(0xc, 2);
        pub const BACO_REFCLK_SEL: Field = Field::new(0x10, 4);
        pub const BIF_AZ_REQ_DIS: Field = Field::new(0x2, 1);
        pub const BIF_ROM_REQ_DIS: Field = Field::new(0x1, 0);
    }
    pub mod BASE_ADDR_1 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod BASE_ADDR_2 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod BASE_ADDR_3 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod BASE_ADDR_4 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod BASE_ADDR_5 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod BASE_ADDR_6 {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod BASE_CLASS {
        use super::Field;
        pub const BASE_CLASS: Field = Field::new(0xff, 0);
    }
    pub mod BF_ANA_ISO_CNTL {
        use super::Field;
        pub const BF_ANA_ISO_DIS_MASK: Field = Field::new(0x1, 0);
        pub const BF_VDDC_ISO_DIS_MASK: Field = Field::new(0x2, 1);
    }
    pub mod BIF_ATOMIC_ERR_LOG {
        use super::Field;
        pub const CLEAR_UR_ATOMIC_OPCODE: Field = Field::new(0x10000, 16);
        pub const CLEAR_UR_ATOMIC_REQEN_LOW: Field = Field::new(0x20000, 17);
        pub const UR_ATOMIC_OPCODE: Field = Field::new(0x1, 0);
        pub const UR_ATOMIC_REQEN_LOW: Field = Field::new(0x2, 1);
    }
    pub mod BIF_BACO_DEBUG {
        use super::Field;
        pub const BIF_BACO_SCANDUMP_FLG: Field = Field::new(0x1, 0);
    }
    pub mod BIF_BACO_DEBUG_LATCH {
        use super::Field;
        pub const BIF_BACO_LATCH_FLG: Field = Field::new(0x1, 0);
    }
    pub mod BIF_BME_STATUS {
        use super::Field;
        pub const CLEAR_DMA_ON_BME_LOW: Field = Field::new(0x10000, 16);
        pub const DMA_ON_BME_LOW: Field = Field::new(0x1, 0);
    }
    pub mod BIF_BUSNUM_CNTL1 {
        use super::Field;
        pub const ID_MASK: Field = Field::new(0xff, 0);
    }
    pub mod BIF_BUSNUM_CNTL2 {
        use super::Field;
        pub const AUTOUPDATE_EN: Field = Field::new(0x100, 8);
        pub const AUTOUPDATE_SEL: Field = Field::new(0xff, 0);
        pub const ERROR_MULTIPLE_ID_MATCH: Field = Field::new(0x20000, 17);
        pub const HDPREG_CNTL: Field = Field::new(0x10000, 16);
    }
    pub mod BIF_BUSNUM_LIST0 {
        use super::Field;
        pub const ID0: Field = Field::new(0xff, 0);
        pub const ID1: Field = Field::new(0xff00, 8);
        pub const ID2: Field = Field::new(0xff0000, 16);
        pub const ID3: Field = Field::new(0xff000000, 24);
    }
    pub mod BIF_BUSNUM_LIST1 {
        use super::Field;
        pub const ID4: Field = Field::new(0xff, 0);
        pub const ID5: Field = Field::new(0xff00, 8);
        pub const ID6: Field = Field::new(0xff0000, 16);
        pub const ID7: Field = Field::new(0xff000000, 24);
    }
    pub mod BIF_BUSY_DELAY_CNTR {
        use super::Field;
        pub const DELAY_CNT: Field = Field::new(0x3f, 0);
    }
    pub mod BIF_CC_RFE_IMP_OVERRIDECNTL {
        use super::Field;
        pub const STRAP_PLL_IMP_DBG_ANALOG_EN: Field = Field::new(0x10000, 16);
        pub const STRAP_PLL_IMP_IGNORE_QUICKSIM: Field = Field::new(0x20000, 17);
        pub const STRAP_PLL_RX_IMPVAL: Field = Field::new(0x1e, 1);
        pub const STRAP_PLL_RX_IMPVAL_EN: Field = Field::new(0x20, 5);
        pub const STRAP_PLL_TX_IMPVAL_EN_PD: Field = Field::new(0x400, 10);
        pub const STRAP_PLL_TX_IMPVAL_EN_PU: Field = Field::new(0x8000, 15);
        pub const STRAP_PLL_TX_IMPVAL_PD: Field = Field::new(0x3c0, 6);
        pub const STRAP_PLL_TX_IMPVAL_PU: Field = Field::new(0x7800, 11);
    }
    pub mod BIF_CLK_CTRL {
        use super::Field;
        pub const BACO_XSTCLK_SWITCH_BYPASS: Field = Field::new(0x2, 1);
        pub const BIF_XSTCLK_READY: Field = Field::new(0x1, 0);
    }
    pub mod BIF_DEBUG_CNTL {
        use super::Field;
        pub const DEBUG_BYTESEL_BLK1: Field = Field::new(0x10, 4);
        pub const DEBUG_BYTESEL_BLK2: Field = Field::new(0x20, 5);
        pub const DEBUG_EN: Field = Field::new(0x1, 0);
        pub const DEBUG_IDSEL_BLK1: Field = Field::new(0x1f00, 8);
        pub const DEBUG_IDSEL_BLK2: Field = Field::new(0x1f0000, 16);
        pub const DEBUG_IDSEL_XSP: Field = Field::new(0x1000000, 24);
        pub const DEBUG_MULTIBLOCKEN: Field = Field::new(0x2, 1);
        pub const DEBUG_OUT_EN: Field = Field::new(0x4, 2);
        pub const DEBUG_PAD_SEL: Field = Field::new(0x8, 3);
        pub const DEBUG_SWAP: Field = Field::new(0x80, 7);
        pub const DEBUG_SYNC_CLKSEL: Field = Field::new(0xc0000000, 30);
        pub const DEBUG_SYNC_EN: Field = Field::new(0x40, 6);
    }
    pub mod BIF_DEBUG_MUX {
        use super::Field;
        pub const DEBUG_MUX_BLK1: Field = Field::new(0x3f, 0);
        pub const DEBUG_MUX_BLK2: Field = Field::new(0x3f00, 8);
    }
    pub mod BIF_DEBUG_OUT {
        use super::Field;
        pub const DEBUG_OUTPUT: Field = Field::new(0x1ffff, 0);
    }
    pub mod BIF_DEVFUNCNUM_LIST0 {
        use super::Field;
        pub const DEVFUNC_ID0: Field = Field::new(0xff, 0);
        pub const DEVFUNC_ID1: Field = Field::new(0xff00, 8);
        pub const DEVFUNC_ID2: Field = Field::new(0xff0000, 16);
        pub const DEVFUNC_ID3: Field = Field::new(0xff000000, 24);
    }
    pub mod BIF_DEVFUNCNUM_LIST1 {
        use super::Field;
        pub const DEVFUNC_ID4: Field = Field::new(0xff, 0);
        pub const DEVFUNC_ID5: Field = Field::new(0xff00, 8);
        pub const DEVFUNC_ID6: Field = Field::new(0xff0000, 16);
        pub const DEVFUNC_ID7: Field = Field::new(0xff000000, 24);
    }
    pub mod BIF_DOORBELL_APER_EN {
        use super::Field;
        pub const BIF_DOORBELL_APER_EN: Field = Field::new(0x1, 0);
    }
    pub mod BIF_DOORBELL_CNTL {
        use super::Field;
        pub const DB_MNTR_INTGEN_DIS: Field = Field::new(0x1000000, 24);
        pub const DB_MNTR_INTGEN_MODE_0: Field = Field::new(0x2000000, 25);
        pub const DB_MNTR_INTGEN_MODE_1: Field = Field::new(0x4000000, 26);
        pub const DB_MNTR_INTGEN_MODE_2: Field = Field::new(0x8000000, 27);
        pub const DOORBELL_INTERRUPT_CLEAR: Field = Field::new(0x10000, 16);
        pub const DOORBELL_INTERRUPT_STATUS: Field = Field::new(0x20, 5);
        pub const DOORBELL_MONITOR_EN: Field = Field::new(0x10, 4);
        pub const NON_CONSECUTIVE_BE_ZERO_DIS: Field = Field::new(0x8, 3);
        pub const SELF_RING_DIS: Field = Field::new(0x1, 0);
        pub const TRANS_CHECK_DIS: Field = Field::new(0x2, 1);
        pub const UNTRANS_LBACK_EN: Field = Field::new(0x4, 2);
    }
    pub mod BIF_DOORBELL_GBLAPER1_LOWER {
        use super::Field;
        pub const DOORBELL_GBLAPER1_EN: Field = Field::new(0x80000000, 31);
        pub const DOORBELL_GBLAPER1_LOWER: Field = Field::new(0xffc, 2);
    }
    pub mod BIF_DOORBELL_GBLAPER1_UPPER {
        use super::Field;
        pub const DOORBELL_GBLAPER1_UPPER: Field = Field::new(0xffc, 2);
    }
    pub mod BIF_DOORBELL_GBLAPER2_LOWER {
        use super::Field;
        pub const DOORBELL_GBLAPER2_EN: Field = Field::new(0x80000000, 31);
        pub const DOORBELL_GBLAPER2_LOWER: Field = Field::new(0xffc, 2);
    }
    pub mod BIF_DOORBELL_GBLAPER2_UPPER {
        use super::Field;
        pub const DOORBELL_GBLAPER2_UPPER: Field = Field::new(0xffc, 2);
    }
    pub mod BIF_FB_EN {
        use super::Field;
        pub const FB_READ_EN: Field = Field::new(0x1, 0);
        pub const FB_WRITE_EN: Field = Field::new(0x2, 1);
    }
    pub mod BIF_FEATURES_CONTROL_MISC {
        use super::Field;
        pub const ATC_PRG_RESP_PASID_UR_EN: Field = Field::new(0x800, 11);
        pub const ATOMIC_ERR_INT_DIS: Field = Field::new(0x2000, 13);
        pub const AZ_BIF_REQ_ID_ROUTING_DIS: Field = Field::new(0x400, 10);
        pub const BIF_MST_CPL_EP_DIS: Field = Field::new(0x8, 3);
        pub const BIF_RB_SET_OVERFLOW_EN: Field = Field::new(0x1000, 12);
        pub const BIF_SLV_REQ_EP_DIS: Field = Field::new(0x4, 2);
        pub const BME_HDL_NONVIR_EN: Field = Field::new(0x8000, 15);
        pub const DUMMY_TRANS_CPL_RET_DIS: Field = Field::new(0x1000000, 24);
        pub const FLR_CRS_CFG_DIS: Field = Field::new(0x800000, 23);
        pub const FLR_MST_PEND_CHK_DIS: Field = Field::new(0x20000, 17);
        pub const FLR_NEWREQ_HDL_DIS: Field = Field::new(0x400000, 22);
        pub const FLR_OSTD_HDL_DIS: Field = Field::new(0x200000, 21);
        pub const FLR_OSTD_UR_DIS: Field = Field::new(0x100000, 20);
        pub const FLR_SLV_PEND_CHK_DIS: Field = Field::new(0x40000, 18);
        pub const IGNORE_BE_CHECK_GASKET_COMB_DIS: Field = Field::new(0x100, 8);
        pub const INIT_PFFLR_CRS_RET_DIS: Field = Field::new(0x10000, 16);
        pub const MC_BIF_REQ_ID_ROUTING_DIS: Field = Field::new(0x200, 9);
        pub const MST_BIF_REQ_EP_DIS: Field = Field::new(0x1, 0);
        pub const PLL_SWITCH_IMPCTL_CAL_DONE_DIS: Field = Field::new(0x80, 7);
        pub const POST_PSN_ONLY_PKT_REPORT_UR_ALL_DIS: Field = Field::new(0x20, 5);
        pub const POST_PSN_ONLY_PKT_REPORT_UR_PART_DIS: Field = Field::new(0x40, 6);
        pub const SLV_BIF_CPL_EP_DIS: Field = Field::new(0x2, 1);
        pub const SOFT_PF_FLR_UR_CFG_EN: Field = Field::new(0x80000, 19);
        pub const UR_PSN_PKT_REPORT_POISON_DIS: Field = Field::new(0x10, 4);
    }
    pub mod BIF_GPUIOV_FB_TOTAL_FB_INFO {
        use super::Field;
        pub const TOTAL_FB_AVAILABLE: Field = Field::new(0xffff, 0);
        pub const TOTAL_FB_CONSUMED: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_GPUIOV_GPU_IDLE_LATENCY {
        use super::Field;
        pub const GPU_IDLE_LATENCY: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_GPUIOV_MMIO_MAP_RANGE0 {
        use super::Field;
        pub const MMIO_MAP_RANGE0_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE0_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_GPUIOV_MMIO_MAP_RANGE1 {
        use super::Field;
        pub const MMIO_MAP_RANGE1_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE1_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_GPUIOV_MMIO_MAP_RANGE2 {
        use super::Field;
        pub const MMIO_MAP_RANGE2_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE2_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_GPUIOV_MMIO_MAP_RANGE3 {
        use super::Field;
        pub const MMIO_MAP_RANGE3_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE3_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_GPUIOV_MMIO_MAP_RANGE4 {
        use super::Field;
        pub const MMIO_MAP_RANGE4_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE4_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_GPUIOV_MMIO_MAP_RANGE5 {
        use super::Field;
        pub const MMIO_MAP_RANGE5_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE5_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_GPUIOV_RESET_NOTIFICATION {
        use super::Field;
        pub const RESET_NOTIFICATION: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_GPUIOV_VM_INIT_STATUS {
        use super::Field;
        pub const VM_INIT_STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_GPU_IDLE_LATENCY {
        use super::Field;
        pub const GPU_IDLE_LATENCY: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_IMPCTL_CONTINUOUS_CALIBRATION_PERIOD {
        use super::Field;
        pub const UPDATE_PERIOD: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_IMPCTL_RXCNTL {
        use super::Field;
        pub const CAL_DONE: Field = Field::new(0x20000000, 29);
        pub const CONT_AFTER_RX_DECT: Field = Field::new(0x10, 4);
        pub const FORCE_RST: Field = Field::new(0x80, 7);
        pub const LOWER_RX_ADJ: Field = Field::new(0x1000, 12);
        pub const LOWER_RX_ADJ_THRESH: Field = Field::new(0xf00, 8);
        pub const RX_ADJUST: Field = Field::new(0x7, 0);
        pub const RX_BIAS_HIGH: Field = Field::new(0x8, 3);
        pub const RX_CMP_AMBIG: Field = Field::new(0x10000000, 28);
        pub const RX_IMP_LOCKED: Field = Field::new(0x40000, 18);
        pub const RX_IMP_READBACK: Field = Field::new(0xf00000, 20);
        pub const RX_IMP_READBACK_SEL: Field = Field::new(0x80000, 19);
        pub const SUSPEND: Field = Field::new(0x40, 6);
        pub const UPPER_RX_ADJ: Field = Field::new(0x20000, 17);
        pub const UPPER_RX_ADJ_THRESH: Field = Field::new(0x1e000, 13);
    }
    pub mod BIF_IMPCTL_SMPLCNTL {
        use super::Field;
        pub const EXTEND_SAMPLES: Field = Field::new(0x2000, 13);
        pub const FORCE_DONE: Field = Field::new(0x1, 0);
        pub const FORCE_ENABLE: Field = Field::new(0x4000, 14);
        pub const LOWER_SAMPLE_THRESH: Field = Field::new(0x3f00000, 20);
        pub const RxPDNB: Field = Field::new(0x2, 1);
        pub const SAMPLE_PERIOD: Field = Field::new(0x1f00, 8);
        pub const SETUP_TIME: Field = Field::new(0xf8000, 15);
        pub const TxPDNB_pd: Field = Field::new(0x4, 2);
        pub const TxPDNB_pu: Field = Field::new(0x8, 3);
        pub const UPPER_SAMPLE_THRESH: Field = Field::new(0xfc000000, 26);
    }
    pub mod BIF_IMPCTL_TXCNTL_pd {
        use super::Field;
        pub const LOWER_TX_ADJ_THRESH_pd: Field = Field::new(0xf00, 8);
        pub const LOWER_TX_ADJ_pd: Field = Field::new(0x1000, 12);
        pub const TX_ADJUST_pd: Field = Field::new(0x7, 0);
        pub const TX_BIAS_HIGH_pd: Field = Field::new(0x8, 3);
        pub const TX_CMP_AMBIG_pd: Field = Field::new(0x10000000, 28);
        pub const TX_IMP_LOCKED_pd: Field = Field::new(0x40000, 18);
        pub const TX_IMP_READBACK_SEL_pd: Field = Field::new(0x80000, 19);
        pub const TX_IMP_READBACK_pd: Field = Field::new(0xf00000, 20);
        pub const UPPER_TX_ADJ_THRESH_pd: Field = Field::new(0x1e000, 13);
        pub const UPPER_TX_ADJ_pd: Field = Field::new(0x20000, 17);
    }
    pub mod BIF_IMPCTL_TXCNTL_pu {
        use super::Field;
        pub const LOWER_TX_ADJ_THRESH_pu: Field = Field::new(0xf00, 8);
        pub const LOWER_TX_ADJ_pu: Field = Field::new(0x1000, 12);
        pub const TX_ADJUST_pu: Field = Field::new(0x7, 0);
        pub const TX_BIAS_HIGH_pu: Field = Field::new(0x8, 3);
        pub const TX_CMP_AMBIG_pu: Field = Field::new(0x10000000, 28);
        pub const TX_IMP_LOCKED_pu: Field = Field::new(0x40000, 18);
        pub const TX_IMP_READBACK_SEL_pu: Field = Field::new(0x80000, 19);
        pub const TX_IMP_READBACK_pu: Field = Field::new(0xf00000, 20);
        pub const UPPER_TX_ADJ_THRESH_pu: Field = Field::new(0x1e000, 13);
        pub const UPPER_TX_ADJ_pu: Field = Field::new(0x20000, 17);
    }
    pub mod BIF_IOV_FUNC_IDENTIFIER {
        use super::Field;
        pub const FUNC_IDENTIFIER: Field = Field::new(0x1, 0);
        pub const IOV_ENABLE: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_MMIO_MAP_RANGE0 {
        use super::Field;
        pub const MMIO_MAP_RANGE0_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE0_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_MMIO_MAP_RANGE1 {
        use super::Field;
        pub const MMIO_MAP_RANGE1_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE1_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_MMIO_MAP_RANGE2 {
        use super::Field;
        pub const MMIO_MAP_RANGE2_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE2_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_MMIO_MAP_RANGE3 {
        use super::Field;
        pub const MMIO_MAP_RANGE3_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE3_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_MMIO_MAP_RANGE4 {
        use super::Field;
        pub const MMIO_MAP_RANGE4_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE4_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_MMIO_MAP_RANGE5 {
        use super::Field;
        pub const MMIO_MAP_RANGE5_LOWER: Field = Field::new(0xffff, 0);
        pub const MMIO_MAP_RANGE5_UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod BIF_MM_INDACCESS_CNTL {
        use super::Field;
        pub const MM_INDACCESS_DIS: Field = Field::new(0x2, 1);
    }
    pub mod BIF_MST_TRANS_PENDING {
        use super::Field;
        pub const BIF_MST_TRANS_PENDING: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_PERFCOUNTER0_RESULT {
        use super::Field;
        pub const PERFCOUNTER_RESULT: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_PERFCOUNTER1_RESULT {
        use super::Field;
        pub const PERFCOUNTER_RESULT: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_PERFMON_CNTL {
        use super::Field;
        pub const PERFCOUNTER_EN: Field = Field::new(0x1, 0);
        pub const PERFCOUNTER_RESET0: Field = Field::new(0x2, 1);
        pub const PERFCOUNTER_RESET1: Field = Field::new(0x4, 2);
        pub const PERF_SEL0: Field = Field::new(0x1f00, 8);
        pub const PERF_SEL1: Field = Field::new(0x3e000, 13);
    }
    pub mod BIF_PWDN_COMMAND {
        use super::Field;
        pub const REG_BU_pw_cmd: Field = Field::new(0x1, 0);
        pub const REG_BX_pw_cmd: Field = Field::new(0x8, 3);
        pub const REG_RWREG_RFEWDBIF_pw_cmd: Field = Field::new(0x2, 1);
        pub const REG_SMBUS_pw_cmd: Field = Field::new(0x4, 2);
    }
    pub mod BIF_PWDN_STATUS {
        use super::Field;
        pub const BU_REG_pw_status: Field = Field::new(0x1, 0);
        pub const BX_REG_pw_status: Field = Field::new(0x8, 3);
        pub const RWREG_RFEWDBIF_REG_pw_status: Field = Field::new(0x2, 1);
        pub const SMBUS_REG_pw_status: Field = Field::new(0x4, 2);
    }
    pub mod BIF_RB_BASE {
        use super::Field;
        pub const ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_RB_CNTL {
        use super::Field;
        pub const BIF_RB_TRAN: Field = Field::new(0x20000, 17);
        pub const RB_ENABLE: Field = Field::new(0x1, 0);
        pub const RB_SIZE: Field = Field::new(0x3e, 1);
        pub const WPTR_OVERFLOW_CLEAR: Field = Field::new(0x80000000, 31);
        pub const WPTR_WRITEBACK_ENABLE: Field = Field::new(0x100, 8);
        pub const WPTR_WRITEBACK_TIMER: Field = Field::new(0x3e00, 9);
    }
    pub mod BIF_RB_RPTR {
        use super::Field;
        pub const OFFSET: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_RB_WPTR {
        use super::Field;
        pub const BIF_RB_OVERFLOW: Field = Field::new(0x1, 0);
        pub const OFFSET: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_RB_WPTR_ADDR_HI {
        use super::Field;
        pub const ADDR: Field = Field::new(0xff, 0);
    }
    pub mod BIF_RB_WPTR_ADDR_LO {
        use super::Field;
        pub const ADDR: Field = Field::new(0xfffffffc, 2);
    }
    pub mod BIF_RFE_CLIENT_SOFTRST_TRIGGER {
        use super::Field;
        pub const CLIENT0_RFE_RFEWDBIF_rst: Field = Field::new(0x1, 0);
        pub const CLIENT1_RFE_RFEWDBIF_rst: Field = Field::new(0x2, 1);
    }
    pub mod BIF_RFE_IMPRST_CNTL {
        use super::Field;
        pub const REG_RST_impEn: Field = Field::new(0x1, 0);
    }
    pub mod BIF_RFE_MASTER_SOFTRST_TRIGGER {
        use super::Field;
        pub const BU_rst: Field = Field::new(0x1, 0);
        pub const BX_rst: Field = Field::new(0x8, 3);
        pub const RWREG_RFEWDBIF_rst: Field = Field::new(0x2, 1);
        pub const SMBUS_rst: Field = Field::new(0x4, 2);
    }
    pub mod BIF_RFE_MMCFG_CNTL {
        use super::Field;
        pub const CLIENT0_RFE_RFEWDBIF_MM_CFG_FUNC_SEL: Field = Field::new(0xe, 1);
        pub const CLIENT0_RFE_RFEWDBIF_MM_WR_TO_CFG_EN: Field = Field::new(0x1, 0);
        pub const CLIENT1_RFE_RFEWDBIF_MM_CFG_FUNC_SEL: Field = Field::new(0xe0, 5);
        pub const CLIENT1_RFE_RFEWDBIF_MM_WR_TO_CFG_EN: Field = Field::new(0x10, 4);
    }
    pub mod BIF_RFE_MST_BU_CMDSTATUS {
        use super::Field;
        pub const BU_RFE_mstTimeout: Field = Field::new(0x1000000, 24);
        pub const REG_BU_clkGate_timer: Field = Field::new(0xff, 0);
        pub const REG_BU_clkSetup_timer: Field = Field::new(0xf00, 8);
        pub const REG_BU_timeout_timer: Field = Field::new(0xff0000, 16);
    }
    pub mod BIF_RFE_MST_BX_CMDSTATUS {
        use super::Field;
        pub const BX_RFE_mstTimeout: Field = Field::new(0x1000000, 24);
        pub const REG_BX_clkGate_timer: Field = Field::new(0xff, 0);
        pub const REG_BX_clkSetup_timer: Field = Field::new(0xf00, 8);
        pub const REG_BX_timeout_timer: Field = Field::new(0xff0000, 16);
    }
    pub mod BIF_RFE_MST_RWREG_RFEWDBIF_CMDSTATUS {
        use super::Field;
        pub const REG_RWREG_RFEWDBIF_clkGate_timer: Field = Field::new(0xff, 0);
        pub const REG_RWREG_RFEWDBIF_clkSetup_timer: Field = Field::new(0xf00, 8);
        pub const REG_RWREG_RFEWDBIF_timeout_timer: Field = Field::new(0xff0000, 16);
        pub const RWREG_RFEWDBIF_RFE_mstTimeout: Field = Field::new(0x1000000, 24);
    }
    pub mod BIF_RFE_MST_SMBUS_CMDSTATUS {
        use super::Field;
        pub const REG_SMBUS_clkGate_timer: Field = Field::new(0xff, 0);
        pub const REG_SMBUS_clkSetup_timer: Field = Field::new(0xf00, 8);
        pub const REG_SMBUS_timeout_timer: Field = Field::new(0xff0000, 16);
        pub const SMBUS_RFE_mstTimeout: Field = Field::new(0x1000000, 24);
    }
    pub mod BIF_RFE_MST_TMOUT_STATUS {
        use super::Field;
        pub const MstTmoutStatus: Field = Field::new(0x1, 0);
    }
    pub mod BIF_RFE_SNOOP_REG {
        use super::Field;
        pub const REG_SNOOP_ALLMASTER: Field = Field::new(0x2, 1);
        pub const REG_SNOOP_ARBITER: Field = Field::new(0x1, 0);
    }
    pub mod BIF_RFE_SOFTRST_CNTL {
        use super::Field;
        pub const REG_RST_rstTimer: Field = Field::new(0xffff, 0);
        pub const REG_RST_softRstPropEn: Field = Field::new(0x40000000, 30);
        pub const SoftRstReg: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_RFE_WARMRST_CNTL {
        use super::Field;
        pub const REG_RST_warmRstImpEn: Field = Field::new(0x2, 1);
        pub const REG_RST_warmRstRfeEn: Field = Field::new(0x1, 0);
    }
    pub mod BIF_RLC_INTR_CNTL {
        use super::Field;
        pub const RLC_HVCMD_INTERRUPT: Field = Field::new(0x1, 0);
        pub const RLC_VM_IDLE_INTERRUPT: Field = Field::new(0x100, 8);
    }
    pub mod BIF_SCRATCH0 {
        use super::Field;
        pub const BIF_SCRATCH0: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_SCRATCH1 {
        use super::Field;
        pub const BIF_SCRATCH1: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_SLVARB_MODE {
        use super::Field;
        pub const SLVARB_MODE: Field = Field::new(0x3, 0);
    }
    pub mod BIF_SLV_TRANS_PENDING {
        use super::Field;
        pub const BIF_SLV_TRANS_PENDING: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIF_SMU_DATA {
        use super::Field;
        pub const BIF_SMU_DATA: Field = Field::new(0x7fffc, 2);
    }
    pub mod BIF_SMU_INDEX {
        use super::Field;
        pub const BIF_SMU_INDEX: Field = Field::new(0x7fffc, 2);
    }
    pub mod BIF_VDDGFX_FB_CMP {
        use super::Field;
        pub const VDDGFX_FB_HDP_CMP_EN: Field = Field::new(0x1, 0);
        pub const VDDGFX_FB_HDP_STALL_EN: Field = Field::new(0x2, 1);
        pub const VDDGFX_FB_VGA_CMP_EN: Field = Field::new(0x10, 4);
        pub const VDDGFX_FB_VGA_STALL_EN: Field = Field::new(0x20, 5);
        pub const VDDGFX_FB_XDMA_CMP_EN: Field = Field::new(0x4, 2);
        pub const VDDGFX_FB_XDMA_STALL_EN: Field = Field::new(0x8, 3);
    }
    pub mod BIF_VDDGFX_GFX0_LOWER {
        use super::Field;
        pub const VDDGFX_GFX0_REG_CMP_EN: Field = Field::new(0x40000000, 30);
        pub const VDDGFX_GFX0_REG_LOWER: Field = Field::new(0x3fffc, 2);
        pub const VDDGFX_GFX0_REG_STALL_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_VDDGFX_GFX0_UPPER {
        use super::Field;
        pub const VDDGFX_GFX0_REG_UPPER: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_VDDGFX_GFX1_LOWER {
        use super::Field;
        pub const VDDGFX_GFX1_REG_CMP_EN: Field = Field::new(0x40000000, 30);
        pub const VDDGFX_GFX1_REG_LOWER: Field = Field::new(0x3fffc, 2);
        pub const VDDGFX_GFX1_REG_STALL_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_VDDGFX_GFX1_UPPER {
        use super::Field;
        pub const VDDGFX_GFX1_REG_UPPER: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_VDDGFX_GFX2_LOWER {
        use super::Field;
        pub const VDDGFX_GFX2_REG_CMP_EN: Field = Field::new(0x40000000, 30);
        pub const VDDGFX_GFX2_REG_LOWER: Field = Field::new(0x3fffc, 2);
        pub const VDDGFX_GFX2_REG_STALL_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_VDDGFX_GFX2_UPPER {
        use super::Field;
        pub const VDDGFX_GFX2_REG_UPPER: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_VDDGFX_GFX3_LOWER {
        use super::Field;
        pub const VDDGFX_GFX3_REG_CMP_EN: Field = Field::new(0x40000000, 30);
        pub const VDDGFX_GFX3_REG_LOWER: Field = Field::new(0x3fffc, 2);
        pub const VDDGFX_GFX3_REG_STALL_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_VDDGFX_GFX3_UPPER {
        use super::Field;
        pub const VDDGFX_GFX3_REG_UPPER: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_VDDGFX_GFX4_LOWER {
        use super::Field;
        pub const VDDGFX_GFX4_REG_CMP_EN: Field = Field::new(0x40000000, 30);
        pub const VDDGFX_GFX4_REG_LOWER: Field = Field::new(0x3fffc, 2);
        pub const VDDGFX_GFX4_REG_STALL_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_VDDGFX_GFX4_UPPER {
        use super::Field;
        pub const VDDGFX_GFX4_REG_UPPER: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_VDDGFX_GFX5_LOWER {
        use super::Field;
        pub const VDDGFX_GFX5_REG_CMP_EN: Field = Field::new(0x40000000, 30);
        pub const VDDGFX_GFX5_REG_LOWER: Field = Field::new(0x3fffc, 2);
        pub const VDDGFX_GFX5_REG_STALL_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_VDDGFX_GFX5_UPPER {
        use super::Field;
        pub const VDDGFX_GFX5_REG_UPPER: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_VDDGFX_RSV1_LOWER {
        use super::Field;
        pub const VDDGFX_RSV1_REG_CMP_EN: Field = Field::new(0x40000000, 30);
        pub const VDDGFX_RSV1_REG_LOWER: Field = Field::new(0x3fffc, 2);
        pub const VDDGFX_RSV1_REG_STALL_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_VDDGFX_RSV1_UPPER {
        use super::Field;
        pub const VDDGFX_RSV1_REG_UPPER: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_VDDGFX_RSV2_LOWER {
        use super::Field;
        pub const VDDGFX_RSV2_REG_CMP_EN: Field = Field::new(0x40000000, 30);
        pub const VDDGFX_RSV2_REG_LOWER: Field = Field::new(0x3fffc, 2);
        pub const VDDGFX_RSV2_REG_STALL_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_VDDGFX_RSV2_UPPER {
        use super::Field;
        pub const VDDGFX_RSV2_REG_UPPER: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_VDDGFX_RSV3_LOWER {
        use super::Field;
        pub const VDDGFX_RSV3_REG_CMP_EN: Field = Field::new(0x40000000, 30);
        pub const VDDGFX_RSV3_REG_LOWER: Field = Field::new(0x3fffc, 2);
        pub const VDDGFX_RSV3_REG_STALL_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_VDDGFX_RSV3_UPPER {
        use super::Field;
        pub const VDDGFX_RSV3_REG_UPPER: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_VDDGFX_RSV4_LOWER {
        use super::Field;
        pub const VDDGFX_RSV4_REG_CMP_EN: Field = Field::new(0x40000000, 30);
        pub const VDDGFX_RSV4_REG_LOWER: Field = Field::new(0x3fffc, 2);
        pub const VDDGFX_RSV4_REG_STALL_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod BIF_VDDGFX_RSV4_UPPER {
        use super::Field;
        pub const VDDGFX_RSV4_REG_UPPER: Field = Field::new(0x3fffc, 2);
    }
    pub mod BIF_VIRT_RESET_REQ {
        use super::Field;
        pub const VIRT_RESET_REQ_SOFTPF: Field = Field::new(0x80000000, 31);
        pub const VIRT_RESET_REQ_VF: Field = Field::new(0xffff, 0);
    }
    pub mod BIF_XDMA_HI {
        use super::Field;
        pub const BIF_XDMA_UPPER_BOUND: Field = Field::new(0x1fffffff, 0);
    }
    pub mod BIF_XDMA_LO {
        use super::Field;
        pub const BIF_XDMA_APER_EN: Field = Field::new(0x80000000, 31);
        pub const BIF_XDMA_LOWER_BOUND: Field = Field::new(0x1fffffff, 0);
    }
    pub mod BIOS_SCRATCH_0 {
        use super::Field;
        pub const BIOS_SCRATCH_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_1 {
        use super::Field;
        pub const BIOS_SCRATCH_1: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_10 {
        use super::Field;
        pub const BIOS_SCRATCH_10: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_11 {
        use super::Field;
        pub const BIOS_SCRATCH_11: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_12 {
        use super::Field;
        pub const BIOS_SCRATCH_12: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_13 {
        use super::Field;
        pub const BIOS_SCRATCH_13: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_14 {
        use super::Field;
        pub const BIOS_SCRATCH_14: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_15 {
        use super::Field;
        pub const BIOS_SCRATCH_15: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_2 {
        use super::Field;
        pub const BIOS_SCRATCH_2: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_3 {
        use super::Field;
        pub const BIOS_SCRATCH_3: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_4 {
        use super::Field;
        pub const BIOS_SCRATCH_4: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_5 {
        use super::Field;
        pub const BIOS_SCRATCH_5: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_6 {
        use super::Field;
        pub const BIOS_SCRATCH_6: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_7 {
        use super::Field;
        pub const BIOS_SCRATCH_7: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_8 {
        use super::Field;
        pub const BIOS_SCRATCH_8: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIOS_SCRATCH_9 {
        use super::Field;
        pub const BIOS_SCRATCH_9: Field = Field::new(0xffffffff, 0);
    }
    pub mod BIST {
        use super::Field;
        pub const BIST_CAP: Field = Field::new(0x80, 7);
        pub const BIST_COMP: Field = Field::new(0xf, 0);
        pub const BIST_STRT: Field = Field::new(0x40, 6);
    }
    pub mod BUS_CNTL {
        use super::Field;
        pub const BIF_ERR_RTR_BKPRESSURE_EN: Field = Field::new(0x100, 8);
        pub const BIOS_ROM_DIS: Field = Field::new(0x2, 1);
        pub const BIOS_ROM_WRT_EN: Field = Field::new(0x1, 0);
        pub const PMI_BM_DIS: Field = Field::new(0x10, 4);
        pub const PMI_INT_DIS: Field = Field::new(0x20, 5);
        pub const PMI_IO_DIS: Field = Field::new(0x4, 2);
        pub const PMI_MEM_DIS: Field = Field::new(0x8, 3);
        pub const RD_STALL_IO_WR: Field = Field::new(0x40000, 18);
        pub const SET_AZ_TC: Field = Field::new(0x1c00, 10);
        pub const SET_MC_TC: Field = Field::new(0xe000, 13);
        pub const VGA_MEM_COHERENCY_DIS: Field = Field::new(0x80, 7);
        pub const VGA_REG_COHERENCY_DIS: Field = Field::new(0x40, 6);
        pub const ZERO_BE_RD_EN: Field = Field::new(0x20000, 17);
        pub const ZERO_BE_WR_EN: Field = Field::new(0x10000, 16);
    }
    pub mod BX_RESET_CNTL {
        use super::Field;
        pub const LINK_TRAIN_EN: Field = Field::new(0x1, 0);
    }
    pub mod BX_RESET_EN {
        use super::Field;
        pub const COR_RESET_EN: Field = Field::new(0x1, 0);
        pub const DB_APER_RESET_EN: Field = Field::new(0x8000, 15);
        pub const FLR_TIMER_SEL: Field = Field::new(0x600, 9);
        pub const FLR_TWICE_EN: Field = Field::new(0x100, 8);
        pub const PF_FLR_NEWHDL_EN: Field = Field::new(0x20000, 17);
        pub const REG_RESET_EN: Field = Field::new(0x2, 1);
        pub const RESET_ON_VFENABLE_LOW_EN: Field = Field::new(0x10000, 16);
        pub const STY_RESET_EN: Field = Field::new(0x4, 2);
    }
    pub mod CACHE_LINE {
        use super::Field;
        pub const CACHE_LINE_SIZE: Field = Field::new(0xff, 0);
    }
    pub mod CAPTURE_HOST_BUSNUM {
        use super::Field;
        pub const CHECK_EN: Field = Field::new(0x1, 0);
    }
    pub mod CAP_PTR {
        use super::Field;
        pub const CAP_PTR: Field = Field::new(0xff, 0);
    }
    pub mod CC_BIF_BX_FUSESTRAP0 {
        use super::Field;
        pub const STRAP_BIF_PX_CAPABLE: Field = Field::new(0x2, 1);
    }
    pub mod CFG_LNC_WINDOW {
        use super::Field;
        pub const CFG_LNC_WINDOW0: Field = Field::new(0xffffff, 0);
    }
    pub mod CLKREQB_PAD_CNTL {
        use super::Field;
        pub const CLKREQB_PAD_A: Field = Field::new(0x1, 0);
        pub const CLKREQB_PAD_CNTL_EN: Field = Field::new(0x1000, 12);
        pub const CLKREQB_PAD_MODE: Field = Field::new(0x4, 2);
        pub const CLKREQB_PAD_SCHMEN: Field = Field::new(0x800, 11);
        pub const CLKREQB_PAD_SEL: Field = Field::new(0x2, 1);
        pub const CLKREQB_PAD_SLEWN: Field = Field::new(0x200, 9);
        pub const CLKREQB_PAD_SN0: Field = Field::new(0x20, 5);
        pub const CLKREQB_PAD_SN1: Field = Field::new(0x40, 6);
        pub const CLKREQB_PAD_SN2: Field = Field::new(0x80, 7);
        pub const CLKREQB_PAD_SN3: Field = Field::new(0x100, 8);
        pub const CLKREQB_PAD_SPARE: Field = Field::new(0x18, 3);
        pub const CLKREQB_PAD_WAKE: Field = Field::new(0x400, 10);
        pub const CLKREQB_PAD_Y: Field = Field::new(0x2000, 13);
        pub const CLKREQB_PERF_COUNTER_UPPER: Field = Field::new(0xff000000, 24);
    }
    pub mod CLKREQB_PERF_COUNTER {
        use super::Field;
        pub const CLKREQB_PERF_COUNTER_LOWER: Field = Field::new(0xffffffff, 0);
    }
    pub mod COMMAND {
        use super::Field;
        pub const AD_STEPPING: Field = Field::new(0x80, 7);
        pub const BUS_MASTER_EN: Field = Field::new(0x4, 2);
        pub const FAST_B2B_EN: Field = Field::new(0x200, 9);
        pub const INT_DIS: Field = Field::new(0x400, 10);
        pub const IO_ACCESS_EN: Field = Field::new(0x1, 0);
        pub const MEM_ACCESS_EN: Field = Field::new(0x2, 1);
        pub const MEM_WRITE_INVALIDATE_EN: Field = Field::new(0x10, 4);
        pub const PAL_SNOOP_EN: Field = Field::new(0x20, 5);
        pub const PARITY_ERROR_RESPONSE: Field = Field::new(0x40, 6);
        pub const SERR_EN: Field = Field::new(0x100, 8);
        pub const SPECIAL_CYCLE_EN: Field = Field::new(0x8, 3);
    }
    pub mod CONFIG_APER_SIZE {
        use super::Field;
        pub const APER_SIZE: Field = Field::new(0xffffffff, 0);
    }
    pub mod CONFIG_CNTL {
        use super::Field;
        pub const CFG_VGA_RAM_EN: Field = Field::new(0x1, 0);
        pub const GENMO_MONO_ADDRESS_B: Field = Field::new(0x4, 2);
        pub const GRPH_ADRSEL: Field = Field::new(0x18, 3);
        pub const VGA_DIS: Field = Field::new(0x2, 1);
    }
    pub mod CONFIG_F0_BASE {
        use super::Field;
        pub const F0_BASE: Field = Field::new(0xffffffff, 0);
    }
    pub mod CONFIG_MEMSIZE {
        use super::Field;
        pub const CONFIG_MEMSIZE: Field = Field::new(0xffffffff, 0);
    }
    pub mod CONFIG_REG_APER_SIZE {
        use super::Field;
        pub const REG_APER_SIZE: Field = Field::new(0xfffff, 0);
    }
    pub mod CONFIG_RESERVED {
        use super::Field;
        pub const CONFIG_RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod CPM_CONTROL {
        use super::Field;
        pub const FAST_TXCLK_LATENCY: Field = Field::new(0xe0000, 17);
        pub const LCLK_DYN_GATE_ENABLE: Field = Field::new(0x1, 0);
        pub const LCLK_DYN_GATE_LATENCY: Field = Field::new(0x200, 9);
        pub const LCLK_GATE_TXCLK_FREE: Field = Field::new(0x4000, 14);
        pub const MASTER_PCIE_PLL_AUTO: Field = Field::new(0x200000, 21);
        pub const MASTER_PCIE_PLL_SELECT: Field = Field::new(0x100000, 20);
        pub const RCVR_DET_CLK_ENABLE: Field = Field::new(0x8000, 15);
        pub const REFCLK_REGS_GATE_ENABLE: Field = Field::new(0x100, 8);
        pub const REFCLK_REGS_GATE_LATENCY: Field = Field::new(0x2000, 13);
        pub const REFCLK_XSTCLK_ENABLE: Field = Field::new(0x400000, 22);
        pub const REFCLK_XSTCLK_LATENCY: Field = Field::new(0x800000, 23);
        pub const SPARE_REGS: Field = Field::new(0xff000000, 24);
        pub const TXCLK_DYN_GATE_ENABLE: Field = Field::new(0x2, 1);
        pub const TXCLK_DYN_GATE_LATENCY: Field = Field::new(0x400, 10);
        pub const TXCLK_GSKT_GATE_ENABLE: Field = Field::new(0x10, 4);
        pub const TXCLK_LCNT_GATE_ENABLE: Field = Field::new(0x20, 5);
        pub const TXCLK_PERM_GATE_ENABLE: Field = Field::new(0x4, 2);
        pub const TXCLK_PERM_GATE_LATENCY: Field = Field::new(0x800, 11);
        pub const TXCLK_PERM_GATE_PLL_PDN: Field = Field::new(0x10000, 16);
        pub const TXCLK_PIF_GATE_ENABLE: Field = Field::new(0x8, 3);
        pub const TXCLK_PRBS_GATE_ENABLE: Field = Field::new(0x80, 7);
        pub const TXCLK_REGS_GATE_ENABLE: Field = Field::new(0x40, 6);
        pub const TXCLK_REGS_GATE_LATENCY: Field = Field::new(0x1000, 12);
    }
    pub mod DBG_SMB_BYPASS_SRBM_ACCESS {
        use super::Field;
        pub const DBG_SMB_BYPASS_SRBM_EN: Field = Field::new(0x1, 0);
    }
    pub mod DEVICE_CAP {
        use super::Field;
        pub const CAPTURED_SLOT_POWER_LIMIT: Field = Field::new(0x3fc0000, 18);
        pub const CAPTURED_SLOT_POWER_SCALE: Field = Field::new(0xc000000, 26);
        pub const EXTENDED_TAG: Field = Field::new(0x20, 5);
        pub const FLR_CAPABLE: Field = Field::new(0x10000000, 28);
        pub const L0S_ACCEPTABLE_LATENCY: Field = Field::new(0x1c0, 6);
        pub const L1_ACCEPTABLE_LATENCY: Field = Field::new(0xe00, 9);
        pub const MAX_PAYLOAD_SUPPORT: Field = Field::new(0x7, 0);
        pub const PHANTOM_FUNC: Field = Field::new(0x18, 3);
        pub const ROLE_BASED_ERR_REPORTING: Field = Field::new(0x8000, 15);
    }
    pub mod DEVICE_CAP2 {
        use super::Field;
        pub const ARI_FORWARDING_SUPPORTED: Field = Field::new(0x20, 5);
        pub const ATOMICOP_32CMPLT_SUPPORTED: Field = Field::new(0x80, 7);
        pub const ATOMICOP_64CMPLT_SUPPORTED: Field = Field::new(0x100, 8);
        pub const ATOMICOP_ROUTING_SUPPORTED: Field = Field::new(0x40, 6);
        pub const CAS128_CMPLT_SUPPORTED: Field = Field::new(0x200, 9);
        pub const CPL_TIMEOUT_DIS_SUPPORTED: Field = Field::new(0x10, 4);
        pub const CPL_TIMEOUT_RANGE_SUPPORTED: Field = Field::new(0xf, 0);
        pub const END_END_TLP_PREFIX_SUPPORTED: Field = Field::new(0x200000, 21);
        pub const EXTENDED_FMT_FIELD_SUPPORTED: Field = Field::new(0x100000, 20);
        pub const LTR_SUPPORTED: Field = Field::new(0x800, 11);
        pub const MAX_END_END_TLP_PREFIXES: Field = Field::new(0xc00000, 22);
        pub const NO_RO_ENABLED_P2P_PASSING: Field = Field::new(0x400, 10);
        pub const OBFF_SUPPORTED: Field = Field::new(0xc0000, 18);
        pub const TPH_CPLR_SUPPORTED: Field = Field::new(0x3000, 12);
    }
    pub mod DEVICE_CNTL {
        use super::Field;
        pub const AUX_POWER_PM_EN: Field = Field::new(0x400, 10);
        pub const CORR_ERR_EN: Field = Field::new(0x1, 0);
        pub const EXTENDED_TAG_EN: Field = Field::new(0x100, 8);
        pub const FATAL_ERR_EN: Field = Field::new(0x4, 2);
        pub const INITIATE_FLR: Field = Field::new(0x8000, 15);
        pub const MAX_PAYLOAD_SIZE: Field = Field::new(0xe0, 5);
        pub const MAX_READ_REQUEST_SIZE: Field = Field::new(0x7000, 12);
        pub const NON_FATAL_ERR_EN: Field = Field::new(0x2, 1);
        pub const NO_SNOOP_EN: Field = Field::new(0x800, 11);
        pub const PHANTOM_FUNC_EN: Field = Field::new(0x200, 9);
        pub const RELAXED_ORD_EN: Field = Field::new(0x10, 4);
        pub const USR_REPORT_EN: Field = Field::new(0x8, 3);
    }
    pub mod DEVICE_CNTL2 {
        use super::Field;
        pub const ARI_FORWARDING_EN: Field = Field::new(0x20, 5);
        pub const ATOMICOP_EGRESS_BLOCKING: Field = Field::new(0x80, 7);
        pub const ATOMICOP_REQUEST_EN: Field = Field::new(0x40, 6);
        pub const CPL_TIMEOUT_DIS: Field = Field::new(0x10, 4);
        pub const CPL_TIMEOUT_VALUE: Field = Field::new(0xf, 0);
        pub const END_END_TLP_PREFIX_BLOCKING: Field = Field::new(0x8000, 15);
        pub const IDO_COMPLETION_ENABLE: Field = Field::new(0x200, 9);
        pub const IDO_REQUEST_ENABLE: Field = Field::new(0x100, 8);
        pub const LTR_EN: Field = Field::new(0x400, 10);
        pub const OBFF_EN: Field = Field::new(0x6000, 13);
    }
    pub mod DEVICE_ID {
        use super::Field;
        pub const DEVICE_ID: Field = Field::new(0xffff, 0);
    }
    pub mod DEVICE_STATUS {
        use super::Field;
        pub const AUX_PWR: Field = Field::new(0x10, 4);
        pub const CORR_ERR: Field = Field::new(0x1, 0);
        pub const FATAL_ERR: Field = Field::new(0x4, 2);
        pub const NON_FATAL_ERR: Field = Field::new(0x2, 1);
        pub const TRANSACTIONS_PEND: Field = Field::new(0x20, 5);
        pub const USR_DETECTED: Field = Field::new(0x8, 3);
    }
    pub mod DEVICE_STATUS2 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffff, 0);
    }
    pub mod GARLIC_FLUSH_ADDR_END_0 {
        use super::Field;
        pub const ADDR_END: Field = Field::new(0xfffffffc, 2);
    }
    pub mod GARLIC_FLUSH_ADDR_END_1 {
        use super::Field;
        pub const ADDR_END: Field = Field::new(0xfffffffc, 2);
    }
    pub mod GARLIC_FLUSH_ADDR_END_2 {
        use super::Field;
        pub const ADDR_END: Field = Field::new(0xfffffffc, 2);
    }
    pub mod GARLIC_FLUSH_ADDR_END_3 {
        use super::Field;
        pub const ADDR_END: Field = Field::new(0xfffffffc, 2);
    }
    pub mod GARLIC_FLUSH_ADDR_END_4 {
        use super::Field;
        pub const ADDR_END: Field = Field::new(0xfffffffc, 2);
    }
    pub mod GARLIC_FLUSH_ADDR_END_5 {
        use super::Field;
        pub const ADDR_END: Field = Field::new(0xfffffffc, 2);
    }
    pub mod GARLIC_FLUSH_ADDR_END_6 {
        use super::Field;
        pub const ADDR_END: Field = Field::new(0xfffffffc, 2);
    }
    pub mod GARLIC_FLUSH_ADDR_END_7 {
        use super::Field;
        pub const ADDR_END: Field = Field::new(0xfffffffc, 2);
    }
    pub mod GARLIC_FLUSH_ADDR_START_0 {
        use super::Field;
        pub const ADDR_START: Field = Field::new(0xfffffffc, 2);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const MODE: Field = Field::new(0x2, 1);
    }
    pub mod GARLIC_FLUSH_ADDR_START_1 {
        use super::Field;
        pub const ADDR_START: Field = Field::new(0xfffffffc, 2);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const MODE: Field = Field::new(0x2, 1);
    }
    pub mod GARLIC_FLUSH_ADDR_START_2 {
        use super::Field;
        pub const ADDR_START: Field = Field::new(0xfffffffc, 2);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const MODE: Field = Field::new(0x2, 1);
    }
    pub mod GARLIC_FLUSH_ADDR_START_3 {
        use super::Field;
        pub const ADDR_START: Field = Field::new(0xfffffffc, 2);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const MODE: Field = Field::new(0x2, 1);
    }
    pub mod GARLIC_FLUSH_ADDR_START_4 {
        use super::Field;
        pub const ADDR_START: Field = Field::new(0xfffffffc, 2);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const MODE: Field = Field::new(0x2, 1);
    }
    pub mod GARLIC_FLUSH_ADDR_START_5 {
        use super::Field;
        pub const ADDR_START: Field = Field::new(0xfffffffc, 2);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const MODE: Field = Field::new(0x2, 1);
    }
    pub mod GARLIC_FLUSH_ADDR_START_6 {
        use super::Field;
        pub const ADDR_START: Field = Field::new(0xfffffffc, 2);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const MODE: Field = Field::new(0x2, 1);
    }
    pub mod GARLIC_FLUSH_ADDR_START_7 {
        use super::Field;
        pub const ADDR_START: Field = Field::new(0xfffffffc, 2);
        pub const ENABLE: Field = Field::new(0x1, 0);
        pub const MODE: Field = Field::new(0x2, 1);
    }
    pub mod GARLIC_FLUSH_CNTL {
        use super::Field;
        pub const CP_DMA_ME_COMMAND: Field = Field::new(0x40, 6);
        pub const CP_DMA_PFP_COMMAND: Field = Field::new(0x80, 7);
        pub const CP_DMA_PIO_COMMAND: Field = Field::new(0x8000, 15);
        pub const CP_RB0_WPTR: Field = Field::new(0x1, 0);
        pub const CP_RB1_WPTR: Field = Field::new(0x2, 1);
        pub const CP_RB2_WPTR: Field = Field::new(0x4, 2);
        pub const DISABLE_ALL: Field = Field::new(0x80000000, 31);
        pub const DISPLAY: Field = Field::new(0x10000, 16);
        pub const HOST_DOORBELL: Field = Field::new(0x2000, 13);
        pub const IGNORE_MC_DISABLE: Field = Field::new(0x40000000, 30);
        pub const SAM_SAB_RBI_WPTR: Field = Field::new(0x100, 8);
        pub const SAM_SAB_RBO_WPTR: Field = Field::new(0x200, 9);
        pub const SDMA0_GFX_RB_WPTR: Field = Field::new(0x10, 4);
        pub const SDMA1_GFX_RB_WPTR: Field = Field::new(0x20, 5);
        pub const SDMA2_GFX_RB_WPTR: Field = Field::new(0x20000, 17);
        pub const SDMA3_GFX_RB_WPTR: Field = Field::new(0x40000, 18);
        pub const SELFRING_DOORBELL: Field = Field::new(0x4000, 14);
        pub const UVD_RBC_RB_WPTR: Field = Field::new(0x8, 3);
        pub const VCE_OUT_RB_WPTR: Field = Field::new(0x400, 10);
        pub const VCE_RB_WPTR: Field = Field::new(0x1000, 12);
        pub const VCE_RB_WPTR2: Field = Field::new(0x800, 11);
    }
    pub mod GARLIC_FLUSH_REQ {
        use super::Field;
        pub const FLUSH_REQ: Field = Field::new(0x1, 0);
    }
    pub mod GPU_GARLIC_FLUSH_DONE {
        use super::Field;
        pub const CP0: Field = Field::new(0x1, 0);
        pub const CP1: Field = Field::new(0x2, 1);
        pub const CP2: Field = Field::new(0x4, 2);
        pub const CP3: Field = Field::new(0x8, 3);
        pub const CP4: Field = Field::new(0x10, 4);
        pub const CP5: Field = Field::new(0x20, 5);
        pub const CP6: Field = Field::new(0x40, 6);
        pub const CP7: Field = Field::new(0x80, 7);
        pub const CP8: Field = Field::new(0x100, 8);
        pub const CP9: Field = Field::new(0x200, 9);
        pub const SDMA0: Field = Field::new(0x400, 10);
        pub const SDMA1: Field = Field::new(0x800, 11);
        pub const SDMA2: Field = Field::new(0x1000, 12);
        pub const SDMA3: Field = Field::new(0x2000, 13);
    }
    pub mod GPU_GARLIC_FLUSH_REQ {
        use super::Field;
        pub const CP0: Field = Field::new(0x1, 0);
        pub const CP1: Field = Field::new(0x2, 1);
        pub const CP2: Field = Field::new(0x4, 2);
        pub const CP3: Field = Field::new(0x8, 3);
        pub const CP4: Field = Field::new(0x10, 4);
        pub const CP5: Field = Field::new(0x20, 5);
        pub const CP6: Field = Field::new(0x40, 6);
        pub const CP7: Field = Field::new(0x80, 7);
        pub const CP8: Field = Field::new(0x100, 8);
        pub const CP9: Field = Field::new(0x200, 9);
        pub const SDMA0: Field = Field::new(0x400, 10);
        pub const SDMA1: Field = Field::new(0x800, 11);
        pub const SDMA2: Field = Field::new(0x1000, 12);
        pub const SDMA3: Field = Field::new(0x2000, 13);
    }
    pub mod GPU_HDP_FLUSH_DONE {
        use super::Field;
        pub const CP0: Field = Field::new(0x1, 0);
        pub const CP1: Field = Field::new(0x2, 1);
        pub const CP2: Field = Field::new(0x4, 2);
        pub const CP3: Field = Field::new(0x8, 3);
        pub const CP4: Field = Field::new(0x10, 4);
        pub const CP5: Field = Field::new(0x20, 5);
        pub const CP6: Field = Field::new(0x40, 6);
        pub const CP7: Field = Field::new(0x80, 7);
        pub const CP8: Field = Field::new(0x100, 8);
        pub const CP9: Field = Field::new(0x200, 9);
        pub const SDMA0: Field = Field::new(0x400, 10);
        pub const SDMA1: Field = Field::new(0x800, 11);
    }
    pub mod GPU_HDP_FLUSH_REQ {
        use super::Field;
        pub const CP0: Field = Field::new(0x1, 0);
        pub const CP1: Field = Field::new(0x2, 1);
        pub const CP2: Field = Field::new(0x4, 2);
        pub const CP3: Field = Field::new(0x8, 3);
        pub const CP4: Field = Field::new(0x10, 4);
        pub const CP5: Field = Field::new(0x20, 5);
        pub const CP6: Field = Field::new(0x40, 6);
        pub const CP7: Field = Field::new(0x80, 7);
        pub const CP8: Field = Field::new(0x100, 8);
        pub const CP9: Field = Field::new(0x200, 9);
        pub const SDMA0: Field = Field::new(0x400, 10);
        pub const SDMA1: Field = Field::new(0x800, 11);
    }
    pub mod GSKT_CONTROL {
        use super::Field;
        pub const GSKT_SpareRegs: Field = Field::new(0xf8, 3);
        pub const GSKT_TxFifoBypass: Field = Field::new(0x1, 0);
        pub const GSKT_TxFifoDelay: Field = Field::new(0x2, 1);
        pub const GSKT_TxFifoDelay2: Field = Field::new(0x4, 2);
    }
    pub mod HDP_MEM_COHERENCY_FLUSH_CNTL {
        use super::Field;
        pub const HDP_MEM_FLUSH_ADDR: Field = Field::new(0x1, 0);
    }
    pub mod HDP_REG_COHERENCY_FLUSH_CNTL {
        use super::Field;
        pub const HDP_REG_FLUSH_ADDR: Field = Field::new(0x1, 0);
    }
    pub mod HEADER {
        use super::Field;
        pub const DEVICE_TYPE: Field = Field::new(0x80, 7);
        pub const HEADER_TYPE: Field = Field::new(0x7f, 0);
    }
    pub mod HOST_BUSNUM {
        use super::Field;
        pub const HOST_ID: Field = Field::new(0xffff, 0);
    }
    pub mod HW_DEBUG {
        use super::Field;
        pub const HW_00_DEBUG: Field = Field::new(0x1, 0);
        pub const HW_01_DEBUG: Field = Field::new(0x2, 1);
        pub const HW_02_DEBUG: Field = Field::new(0x4, 2);
        pub const HW_03_DEBUG: Field = Field::new(0x8, 3);
        pub const HW_04_DEBUG: Field = Field::new(0x10, 4);
        pub const HW_05_DEBUG: Field = Field::new(0x20, 5);
        pub const HW_06_DEBUG: Field = Field::new(0x40, 6);
        pub const HW_07_DEBUG: Field = Field::new(0x80, 7);
        pub const HW_08_DEBUG: Field = Field::new(0x100, 8);
        pub const HW_09_DEBUG: Field = Field::new(0x200, 9);
        pub const HW_10_DEBUG: Field = Field::new(0x400, 10);
        pub const HW_11_DEBUG: Field = Field::new(0x800, 11);
        pub const HW_12_DEBUG: Field = Field::new(0x1000, 12);
        pub const HW_13_DEBUG: Field = Field::new(0x2000, 13);
        pub const HW_14_DEBUG: Field = Field::new(0x4000, 14);
        pub const HW_15_DEBUG: Field = Field::new(0x8000, 15);
        pub const HW_16_DEBUG: Field = Field::new(0x10000, 16);
        pub const HW_17_DEBUG: Field = Field::new(0x20000, 17);
        pub const HW_18_DEBUG: Field = Field::new(0x40000, 18);
        pub const HW_19_DEBUG: Field = Field::new(0x80000, 19);
        pub const HW_20_DEBUG: Field = Field::new(0x100000, 20);
        pub const HW_21_DEBUG: Field = Field::new(0x200000, 21);
        pub const HW_22_DEBUG: Field = Field::new(0x400000, 22);
        pub const HW_23_DEBUG: Field = Field::new(0x800000, 23);
        pub const HW_24_DEBUG: Field = Field::new(0x1000000, 24);
        pub const HW_25_DEBUG: Field = Field::new(0x2000000, 25);
        pub const HW_26_DEBUG: Field = Field::new(0x4000000, 26);
        pub const HW_27_DEBUG: Field = Field::new(0x8000000, 27);
        pub const HW_28_DEBUG: Field = Field::new(0x10000000, 28);
        pub const HW_29_DEBUG: Field = Field::new(0x20000000, 29);
        pub const HW_30_DEBUG: Field = Field::new(0x40000000, 30);
        pub const HW_31_DEBUG: Field = Field::new(0x80000000, 31);
    }
    pub mod IMPCTL_RESET {
        use super::Field;
        pub const IMP_SW_RESET: Field = Field::new(0x1, 0);
    }
    pub mod INTERRUPT_CNTL {
        use super::Field;
        pub const BIF_RB_REQ_NONSNOOP_EN: Field = Field::new(0x8000, 15);
        pub const GEN_GPIO_INT_EN: Field = Field::new(0x1e00, 9);
        pub const GEN_IH_INT_EN: Field = Field::new(0x100, 8);
        pub const IH_DUMMY_RD_EN: Field = Field::new(0x2, 1);
        pub const IH_DUMMY_RD_OVERRIDE: Field = Field::new(0x1, 0);
        pub const IH_INTR_DLY_CNTR: Field = Field::new(0xf0, 4);
        pub const IH_REQ_NONSNOOP_EN: Field = Field::new(0x8, 3);
        pub const SELECT_INT_GPIO_OUTPUT: Field = Field::new(0x6000, 13);
    }
    pub mod INTERRUPT_CNTL2 {
        use super::Field;
        pub const IH_DUMMY_RD_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod INTERRUPT_LINE {
        use super::Field;
        pub const INTERRUPT_LINE: Field = Field::new(0xff, 0);
    }
    pub mod INTERRUPT_PIN {
        use super::Field;
        pub const INTERRUPT_PIN: Field = Field::new(0xff, 0);
    }
    pub mod LATENCY {
        use super::Field;
        pub const LATENCY_TIMER: Field = Field::new(0xff, 0);
    }
    pub mod LINK_CAP {
        use super::Field;
        pub const ASPM_OPTIONALITY_COMPLIANCE: Field = Field::new(0x400000, 22);
        pub const CLOCK_POWER_MANAGEMENT: Field = Field::new(0x40000, 18);
        pub const DL_ACTIVE_REPORTING_CAPABLE: Field = Field::new(0x100000, 20);
        pub const L0S_EXIT_LATENCY: Field = Field::new(0x7000, 12);
        pub const L1_EXIT_LATENCY: Field = Field::new(0x38000, 15);
        pub const LINK_BW_NOTIFICATION_CAP: Field = Field::new(0x200000, 21);
        pub const LINK_SPEED: Field = Field::new(0xf, 0);
        pub const LINK_WIDTH: Field = Field::new(0x3f0, 4);
        pub const PM_SUPPORT: Field = Field::new(0xc00, 10);
        pub const PORT_NUMBER: Field = Field::new(0xff000000, 24);
        pub const SURPRISE_DOWN_ERR_REPORTING: Field = Field::new(0x80000, 19);
    }
    pub mod LINK_CAP2 {
        use super::Field;
        pub const CROSSLINK_SUPPORTED: Field = Field::new(0x100, 8);
        pub const RESERVED: Field = Field::new(0xfffffe00, 9);
        pub const SUPPORTED_LINK_SPEED: Field = Field::new(0xfe, 1);
    }
    pub mod LINK_CNTL {
        use super::Field;
        pub const CLOCK_POWER_MANAGEMENT_EN: Field = Field::new(0x100, 8);
        pub const COMMON_CLOCK_CFG: Field = Field::new(0x40, 6);
        pub const EXTENDED_SYNC: Field = Field::new(0x80, 7);
        pub const HW_AUTONOMOUS_WIDTH_DISABLE: Field = Field::new(0x200, 9);
        pub const LINK_AUTONOMOUS_BW_INT_EN: Field = Field::new(0x800, 11);
        pub const LINK_BW_MANAGEMENT_INT_EN: Field = Field::new(0x400, 10);
        pub const LINK_DIS: Field = Field::new(0x10, 4);
        pub const PM_CONTROL: Field = Field::new(0x3, 0);
        pub const READ_CPL_BOUNDARY: Field = Field::new(0x8, 3);
        pub const RETRAIN_LINK: Field = Field::new(0x20, 5);
    }
    pub mod LINK_CNTL2 {
        use super::Field;
        pub const COMPLIANCE_DEEMPHASIS: Field = Field::new(0xf000, 12);
        pub const COMPLIANCE_SOS: Field = Field::new(0x800, 11);
        pub const ENTER_COMPLIANCE: Field = Field::new(0x10, 4);
        pub const ENTER_MOD_COMPLIANCE: Field = Field::new(0x400, 10);
        pub const HW_AUTONOMOUS_SPEED_DISABLE: Field = Field::new(0x20, 5);
        pub const SELECTABLE_DEEMPHASIS: Field = Field::new(0x40, 6);
        pub const TARGET_LINK_SPEED: Field = Field::new(0xf, 0);
        pub const XMIT_MARGIN: Field = Field::new(0x380, 7);
    }
    pub mod LINK_STATUS {
        use super::Field;
        pub const CURRENT_LINK_SPEED: Field = Field::new(0xf, 0);
        pub const DL_ACTIVE: Field = Field::new(0x2000, 13);
        pub const LINK_AUTONOMOUS_BW_STATUS: Field = Field::new(0x8000, 15);
        pub const LINK_BW_MANAGEMENT_STATUS: Field = Field::new(0x4000, 14);
        pub const LINK_TRAINING: Field = Field::new(0x800, 11);
        pub const NEGOTIATED_LINK_WIDTH: Field = Field::new(0x3f0, 4);
        pub const SLOT_CLOCK_CFG: Field = Field::new(0x1000, 12);
    }
    pub mod LINK_STATUS2 {
        use super::Field;
        pub const CUR_DEEMPHASIS_LEVEL: Field = Field::new(0x1, 0);
        pub const EQUALIZATION_COMPLETE: Field = Field::new(0x2, 1);
        pub const EQUALIZATION_PHASE1_SUCCESS: Field = Field::new(0x4, 2);
        pub const EQUALIZATION_PHASE2_SUCCESS: Field = Field::new(0x8, 3);
        pub const EQUALIZATION_PHASE3_SUCCESS: Field = Field::new(0x10, 4);
        pub const LINK_EQUALIZATION_REQUEST: Field = Field::new(0x20, 5);
    }
    pub mod LM_CONTROL {
        use super::Field;
        pub const LoopbackFifoPtr: Field = Field::new(0x700, 8);
        pub const LoopbackHalfRate: Field = Field::new(0xc0, 6);
        pub const LoopbackSelect: Field = Field::new(0x1e, 1);
        pub const PRBSPCIeLbSelect: Field = Field::new(0x20, 5);
    }
    pub mod LM_LANEENABLE {
        use super::Field;
        pub const LANE_enable: Field = Field::new(0xffff, 0);
    }
    pub mod LM_PCIERXMUX0 {
        use super::Field;
        pub const RXLANE0: Field = Field::new(0xff, 0);
        pub const RXLANE1: Field = Field::new(0xff00, 8);
        pub const RXLANE2: Field = Field::new(0xff0000, 16);
        pub const RXLANE3: Field = Field::new(0xff000000, 24);
    }
    pub mod LM_PCIERXMUX1 {
        use super::Field;
        pub const RXLANE4: Field = Field::new(0xff, 0);
        pub const RXLANE5: Field = Field::new(0xff00, 8);
        pub const RXLANE6: Field = Field::new(0xff0000, 16);
        pub const RXLANE7: Field = Field::new(0xff000000, 24);
    }
    pub mod LM_PCIERXMUX2 {
        use super::Field;
        pub const RXLANE10: Field = Field::new(0xff0000, 16);
        pub const RXLANE11: Field = Field::new(0xff000000, 24);
        pub const RXLANE8: Field = Field::new(0xff, 0);
        pub const RXLANE9: Field = Field::new(0xff00, 8);
    }
    pub mod LM_PCIERXMUX3 {
        use super::Field;
        pub const RXLANE12: Field = Field::new(0xff, 0);
        pub const RXLANE13: Field = Field::new(0xff00, 8);
        pub const RXLANE14: Field = Field::new(0xff0000, 16);
        pub const RXLANE15: Field = Field::new(0xff000000, 24);
    }
    pub mod LM_PCIETXMUX0 {
        use super::Field;
        pub const TXLANE0: Field = Field::new(0xff, 0);
        pub const TXLANE1: Field = Field::new(0xff00, 8);
        pub const TXLANE2: Field = Field::new(0xff0000, 16);
        pub const TXLANE3: Field = Field::new(0xff000000, 24);
    }
    pub mod LM_PCIETXMUX1 {
        use super::Field;
        pub const TXLANE4: Field = Field::new(0xff, 0);
        pub const TXLANE5: Field = Field::new(0xff00, 8);
        pub const TXLANE6: Field = Field::new(0xff0000, 16);
        pub const TXLANE7: Field = Field::new(0xff000000, 24);
    }
    pub mod LM_PCIETXMUX2 {
        use super::Field;
        pub const TXLANE10: Field = Field::new(0xff0000, 16);
        pub const TXLANE11: Field = Field::new(0xff000000, 24);
        pub const TXLANE8: Field = Field::new(0xff, 0);
        pub const TXLANE9: Field = Field::new(0xff00, 8);
    }
    pub mod LM_PCIETXMUX3 {
        use super::Field;
        pub const TXLANE12: Field = Field::new(0xff, 0);
        pub const TXLANE13: Field = Field::new(0xff00, 8);
        pub const TXLANE14: Field = Field::new(0xff0000, 16);
        pub const TXLANE15: Field = Field::new(0xff000000, 24);
    }
    pub mod LM_POWERCONTROL {
        use super::Field;
        pub const LMLinkSpeed0: Field = Field::new(0xc0, 6);
        pub const LMLinkSpeed1: Field = Field::new(0xc000, 14);
        pub const LMLinkSpeed2: Field = Field::new(0xc00000, 22);
        pub const LMLinkSpeed3: Field = Field::new(0xc0000000, 30);
        pub const LMRxPhyCmd0: Field = Field::new(0x38, 3);
        pub const LMRxPhyCmd1: Field = Field::new(0x3800, 11);
        pub const LMRxPhyCmd2: Field = Field::new(0x380000, 19);
        pub const LMRxPhyCmd3: Field = Field::new(0x38000000, 27);
        pub const LMTxPhyCmd0: Field = Field::new(0x7, 0);
        pub const LMTxPhyCmd1: Field = Field::new(0x700, 8);
        pub const LMTxPhyCmd2: Field = Field::new(0x70000, 16);
        pub const LMTxPhyCmd3: Field = Field::new(0x7000000, 24);
    }
    pub mod LM_POWERCONTROL1 {
        use super::Field;
        pub const LMDeemph0: Field = Field::new(0x100, 8);
        pub const LMDeemph1: Field = Field::new(0x20000, 17);
        pub const LMDeemph2: Field = Field::new(0x4000000, 26);
        pub const LMLaneUnused0: Field = Field::new(0x40, 6);
        pub const LMLaneUnused1: Field = Field::new(0x8000, 15);
        pub const LMLaneUnused2: Field = Field::new(0x1000000, 24);
        pub const LMSkipBit0: Field = Field::new(0x20, 5);
        pub const LMSkipBit1: Field = Field::new(0x4000, 14);
        pub const LMSkipBit2: Field = Field::new(0x800000, 23);
        pub const LMTxClkEn0: Field = Field::new(0x2, 1);
        pub const LMTxClkEn1: Field = Field::new(0x400, 10);
        pub const LMTxClkEn2: Field = Field::new(0x80000, 19);
        pub const LMTxEn0: Field = Field::new(0x1, 0);
        pub const LMTxEn1: Field = Field::new(0x200, 9);
        pub const LMTxEn2: Field = Field::new(0x40000, 18);
        pub const LMTxMargin0: Field = Field::new(0x1c, 2);
        pub const LMTxMargin1: Field = Field::new(0x3800, 11);
        pub const LMTxMargin2: Field = Field::new(0x700000, 20);
        pub const LMTxMarginEn0: Field = Field::new(0x80, 7);
        pub const LMTxMarginEn1: Field = Field::new(0x10000, 16);
        pub const LMTxMarginEn2: Field = Field::new(0x2000000, 25);
        pub const TxCoeffID0: Field = Field::new(0x18000000, 27);
        pub const TxCoeffID1: Field = Field::new(0x60000000, 29);
    }
    pub mod LM_POWERCONTROL2 {
        use super::Field;
        pub const LMDeemph3: Field = Field::new(0x100, 8);
        pub const LMLaneUnused3: Field = Field::new(0x40, 6);
        pub const LMSkipBit3: Field = Field::new(0x20, 5);
        pub const LMTxClkEn3: Field = Field::new(0x2, 1);
        pub const LMTxEn3: Field = Field::new(0x1, 0);
        pub const LMTxMargin3: Field = Field::new(0x1c, 2);
        pub const LMTxMarginEn3: Field = Field::new(0x80, 7);
        pub const TxCoeff0: Field = Field::new(0x7e000, 13);
        pub const TxCoeff1: Field = Field::new(0x1f80000, 19);
        pub const TxCoeff2: Field = Field::new(0x7e000000, 25);
        pub const TxCoeffID2: Field = Field::new(0x600, 9);
        pub const TxCoeffID3: Field = Field::new(0x1800, 11);
    }
    pub mod LM_POWERCONTROL3 {
        use super::Field;
        pub const RxEqCtl0: Field = Field::new(0xfc0, 6);
        pub const RxEqCtl1: Field = Field::new(0x3f000, 12);
        pub const RxEqCtl2: Field = Field::new(0xfc0000, 18);
        pub const RxEqCtl3: Field = Field::new(0x3f000000, 24);
        pub const TxCoeff3: Field = Field::new(0x3f, 0);
    }
    pub mod LM_POWERCONTROL4 {
        use super::Field;
        pub const LaneNum0: Field = Field::new(0xf000, 12);
        pub const LaneNum1: Field = Field::new(0xf0000, 16);
        pub const LaneNum2: Field = Field::new(0xf00000, 20);
        pub const LaneNum3: Field = Field::new(0xf000000, 24);
        pub const LinkNum0: Field = Field::new(0x7, 0);
        pub const LinkNum1: Field = Field::new(0x38, 3);
        pub const LinkNum2: Field = Field::new(0x1c0, 6);
        pub const LinkNum3: Field = Field::new(0xe00, 9);
        pub const SpcMode0: Field = Field::new(0x10000000, 28);
        pub const SpcMode1: Field = Field::new(0x20000000, 29);
        pub const SpcMode2: Field = Field::new(0x40000000, 30);
        pub const SpcMode3: Field = Field::new(0x80000000, 31);
    }
    pub mod LM_PRBSCONTROL {
        use super::Field;
        pub const LMLaneDegrade0: Field = Field::new(0x10000000, 28);
        pub const LMLaneDegrade1: Field = Field::new(0x20000000, 29);
        pub const LMLaneDegrade2: Field = Field::new(0x40000000, 30);
        pub const LMLaneDegrade3: Field = Field::new(0x80000000, 31);
        pub const PRBSPCIeSelect: Field = Field::new(0xffff, 0);
    }
    pub mod LNCNT_CONTROL {
        use super::Field;
        pub const CFG_LNC_BW_CNT_EN1: Field = Field::new(0x2, 1);
        pub const CFG_LNC_CMN_CNT_EN2: Field = Field::new(0x4, 2);
        pub const CFG_LNC_OVRD_EN3: Field = Field::new(0x8, 3);
        pub const CFG_LNC_OVRD_VAL4: Field = Field::new(0x10, 4);
        pub const CFG_LNC_WINDOW_EN0: Field = Field::new(0x1, 0);
    }
    pub mod LNCNT_QUAN_THRD {
        use super::Field;
        pub const CFG_LNC_BW_QUAN_THRD0: Field = Field::new(0x7, 0);
        pub const CFG_LNC_CMN_QUAN_THRD4: Field = Field::new(0x70, 4);
    }
    pub mod LNCNT_WEIGHT {
        use super::Field;
        pub const CFG_LNC_BW_WEIGHT0: Field = Field::new(0xffff, 0);
        pub const CFG_LNC_CMN_WEIGHT16: Field = Field::new(0xffff0000, 16);
    }
    pub mod LNC_BW_WACC {
        use super::Field;
        pub const LNC_BW_WACC: Field = Field::new(0xffffffff, 0);
    }
    pub mod LNC_CMN_WACC {
        use super::Field;
        pub const LNC_CMN_WACC: Field = Field::new(0xffffffff, 0);
    }
    pub mod LNC_TOTAL_WACC {
        use super::Field;
        pub const LNC_TOTAL_WACC: Field = Field::new(0xffffffff, 0);
    }
    pub mod MAILBOX_CONTROL {
        use super::Field;
        pub const RCV_MSG_ACK: Field = Field::new(0x200, 9);
        pub const RCV_MSG_VALID: Field = Field::new(0x100, 8);
        pub const TRN_MSG_ACK: Field = Field::new(0x2, 1);
        pub const TRN_MSG_VALID: Field = Field::new(0x1, 0);
    }
    pub mod MAILBOX_INDEX {
        use super::Field;
        pub const MAILBOX_INDEX: Field = Field::new(0xf, 0);
    }
    pub mod MAILBOX_INT_CNTL {
        use super::Field;
        pub const ACK_INT_EN: Field = Field::new(0x2, 1);
        pub const VALID_INT_EN: Field = Field::new(0x1, 0);
    }
    pub mod MAILBOX_MSGBUF_RCV_DW0 {
        use super::Field;
        pub const MSGBUF_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MAILBOX_MSGBUF_RCV_DW1 {
        use super::Field;
        pub const MSGBUF_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MAILBOX_MSGBUF_RCV_DW2 {
        use super::Field;
        pub const MSGBUF_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MAILBOX_MSGBUF_RCV_DW3 {
        use super::Field;
        pub const MSGBUF_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MAILBOX_MSGBUF_TRN_DW0 {
        use super::Field;
        pub const MSGBUF_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MAILBOX_MSGBUF_TRN_DW1 {
        use super::Field;
        pub const MSGBUF_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MAILBOX_MSGBUF_TRN_DW2 {
        use super::Field;
        pub const MSGBUF_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MAILBOX_MSGBUF_TRN_DW3 {
        use super::Field;
        pub const MSGBUF_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MASTER_CREDIT_CNTL {
        use super::Field;
        pub const BIF_AZ_RDRET_CREDIT: Field = Field::new(0x3f0000, 16);
        pub const BIF_MC_RDRET_CREDIT: Field = Field::new(0x7f, 0);
    }
    pub mod MAX_LATENCY {
        use super::Field;
        pub const MAX_LAT: Field = Field::new(0xff, 0);
    }
    pub mod MEM_TYPE_CNTL {
        use super::Field;
        pub const BF_MEM_PHY_G5_G3: Field = Field::new(0x1, 0);
    }
    pub mod MIN_GRANT {
        use super::Field;
        pub const MIN_GNT: Field = Field::new(0xff, 0);
    }
    pub mod MM_CFGREGS_CNTL {
        use super::Field;
        pub const MM_CFG_FUNC_SEL: Field = Field::new(0x7, 0);
        pub const MM_WR_TO_CFG_EN: Field = Field::new(0x8, 3);
    }
    pub mod MM_DATA {
        use super::Field;
        pub const MM_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod MM_INDEX {
        use super::Field;
        pub const MM_APER: Field = Field::new(0x80000000, 31);
        pub const MM_OFFSET: Field = Field::new(0x7fffffff, 0);
    }
    pub mod MM_INDEX_HI {
        use super::Field;
        pub const MM_OFFSET_HI: Field = Field::new(0xffffffff, 0);
    }
    pub mod MSIX_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xff, 0);
        pub const NEXT_PTR: Field = Field::new(0xff00, 8);
    }
    pub mod MSIX_MSG_CNTL {
        use super::Field;
        pub const MSIX_EN: Field = Field::new(0x8000, 15);
        pub const MSIX_FUNC_MASK: Field = Field::new(0x4000, 14);
        pub const MSIX_TABLE_SIZE: Field = Field::new(0x7ff, 0);
    }
    pub mod MSIX_PBA {
        use super::Field;
        pub const MSIX_PBA_BIR: Field = Field::new(0x7, 0);
        pub const MSIX_PBA_OFFSET: Field = Field::new(0xfffffff8, 3);
    }
    pub mod MSIX_TABLE {
        use super::Field;
        pub const MSIX_TABLE_BIR: Field = Field::new(0x7, 0);
        pub const MSIX_TABLE_OFFSET: Field = Field::new(0xfffffff8, 3);
    }
    pub mod MSI_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xff, 0);
        pub const NEXT_PTR: Field = Field::new(0xff00, 8);
    }
    pub mod MSI_MASK {
        use super::Field;
        pub const MSI_MASK: Field = Field::new(0xffffffff, 0);
    }
    pub mod MSI_MASK_64 {
        use super::Field;
        pub const MSI_MASK_64: Field = Field::new(0xffffffff, 0);
    }
    pub mod MSI_MSG_ADDR_HI {
        use super::Field;
        pub const MSI_MSG_ADDR_HI: Field = Field::new(0xffffffff, 0);
    }
    pub mod MSI_MSG_ADDR_LO {
        use super::Field;
        pub const MSI_MSG_ADDR_LO: Field = Field::new(0xfffffffc, 2);
    }
    pub mod MSI_MSG_CNTL {
        use super::Field;
        pub const MSI_64BIT: Field = Field::new(0x80, 7);
        pub const MSI_EN: Field = Field::new(0x1, 0);
        pub const MSI_MULTI_CAP: Field = Field::new(0xe, 1);
        pub const MSI_MULTI_EN: Field = Field::new(0x70, 4);
        pub const MSI_PERVECTOR_MASKING_CAP: Field = Field::new(0x100, 8);
    }
    pub mod MSI_MSG_DATA {
        use super::Field;
        pub const MSI_DATA: Field = Field::new(0xffff, 0);
    }
    pub mod MSI_MSG_DATA_64 {
        use super::Field;
        pub const MSI_DATA_64: Field = Field::new(0xffff, 0);
    }
    pub mod MSI_PENDING {
        use super::Field;
        pub const MSI_PENDING: Field = Field::new(0xffffffff, 0);
    }
    pub mod MSI_PENDING_64 {
        use super::Field;
        pub const MSI_PENDING_64: Field = Field::new(0xffffffff, 0);
    }
    pub mod PB0_DFT_DEBUG_CTRL_REG0 {
        use super::Field;
        pub const DFT_PHY_DEBUG_EN: Field = Field::new(0x1, 0);
        pub const DFT_PHY_DEBUG_MODE: Field = Field::new(0x3e, 1);
    }
    pub mod PB0_DFT_JIT_INJ_REG0 {
        use super::Field;
        pub const DFT_CLK_PER_STEP: Field = Field::new(0xf00, 8);
        pub const DFT_DECR_SWP_EN: Field = Field::new(0x800000, 23);
        pub const DFT_DISABLE_ERR: Field = Field::new(0x80, 7);
        pub const DFT_EN_RECOVERY: Field = Field::new(0x200000, 21);
        pub const DFT_INCR_SWP_EN: Field = Field::new(0x400000, 22);
        pub const DFT_MODE_CDR_EN: Field = Field::new(0x100000, 20);
        pub const DFT_NUM_STEPS: Field = Field::new(0x3f, 0);
        pub const DFT_RECOVERY_TIME: Field = Field::new(0xff000000, 24);
    }
    pub mod PB0_DFT_JIT_INJ_REG1 {
        use super::Field;
        pub const DFT_BLOCK_EN: Field = Field::new(0x10000, 16);
        pub const DFT_BYPASS_EN: Field = Field::new(0x100, 8);
        pub const DFT_BYPASS_VALUE: Field = Field::new(0xff, 0);
        pub const DFT_CHECK_TIME: Field = Field::new(0xf00000, 20);
        pub const DFT_NUM_OF_TESTS: Field = Field::new(0xe0000, 17);
    }
    pub mod PB0_DFT_JIT_INJ_REG2 {
        use super::Field;
        pub const DFT_LANE_EN: Field = Field::new(0xffff, 0);
    }
    pub mod PB0_DFT_JIT_INJ_STAT_REG0 {
        use super::Field;
        pub const DFT_STAT_DECR: Field = Field::new(0xff, 0);
        pub const DFT_STAT_FINISHED: Field = Field::new(0x10000, 16);
        pub const DFT_STAT_INCR: Field = Field::new(0xff00, 8);
    }
    pub mod PB0_GLB_CTRL_REG0 {
        use super::Field;
        pub const BACKUP: Field = Field::new(0xffff, 0);
        pub const CFG_IDLEDET_TH: Field = Field::new(0x30000, 16);
        pub const DBG_RX2TXBYP_SEL: Field = Field::new(0x700000, 20);
        pub const DBG_RXFEBYP_EN: Field = Field::new(0x800000, 23);
        pub const DBG_RXPRBS_CLR: Field = Field::new(0x1000000, 24);
        pub const DBG_RXTOGGLE_EN: Field = Field::new(0x2000000, 25);
        pub const DBG_TX2RXLBACK_EN: Field = Field::new(0x4000000, 26);
        pub const TXCFG_CMGOOD_RANGE: Field = Field::new(0xc0000000, 30);
    }
    pub mod PB0_GLB_CTRL_REG1 {
        use super::Field;
        pub const PLL_CFG_DISPCLK_DIV: Field = Field::new(0x80000000, 31);
        pub const RXDBG_CDR_FR_BYP_EN: Field = Field::new(0x1, 0);
        pub const RXDBG_CDR_FR_BYP_VAL: Field = Field::new(0x7e, 1);
        pub const RXDBG_CDR_PH_BYP_EN: Field = Field::new(0x80, 7);
        pub const RXDBG_CDR_PH_BYP_VAL: Field = Field::new(0x3f00, 8);
        pub const RXDBG_D0TH_BYP_EN: Field = Field::new(0x4000, 14);
        pub const RXDBG_D0TH_BYP_VAL: Field = Field::new(0x3f8000, 15);
        pub const RXDBG_D1TH_BYP_EN: Field = Field::new(0x400000, 22);
        pub const RXDBG_D1TH_BYP_VAL: Field = Field::new(0x3f800000, 23);
        pub const TST_LOSPDTST_EN: Field = Field::new(0x40000000, 30);
    }
    pub mod PB0_GLB_CTRL_REG2 {
        use super::Field;
        pub const RXDBG_D2TH_BYP_EN: Field = Field::new(0x1, 0);
        pub const RXDBG_D2TH_BYP_VAL: Field = Field::new(0xfe, 1);
        pub const RXDBG_D3TH_BYP_EN: Field = Field::new(0x100, 8);
        pub const RXDBG_D3TH_BYP_VAL: Field = Field::new(0xfe00, 9);
        pub const RXDBG_DXTH_BYP_EN: Field = Field::new(0x10000, 16);
        pub const RXDBG_DXTH_BYP_VAL: Field = Field::new(0xfe0000, 17);
        pub const RXDBG_ETH_BYP_EN: Field = Field::new(0x1000000, 24);
        pub const RXDBG_ETH_BYP_VAL: Field = Field::new(0xfe000000, 25);
    }
    pub mod PB0_GLB_CTRL_REG3 {
        use super::Field;
        pub const BG_CFG_LC_REG_VREF0_SEL: Field = Field::new(0x60, 5);
        pub const BG_CFG_LC_REG_VREF1_SEL: Field = Field::new(0x180, 7);
        pub const BG_CFG_RO_REG_VREF_SEL: Field = Field::new(0x600, 9);
        pub const BG_DBG_ANALOG_SEL: Field = Field::new(0x1c000, 14);
        pub const BG_DBG_IREFBYP_EN: Field = Field::new(0x1000, 12);
        pub const BG_DBG_VREFBYP_EN: Field = Field::new(0x800, 11);
        pub const DBG_DLL_CLK_SEL: Field = Field::new(0x1c0000, 18);
        pub const DBG_RXLEQ_DCATTN_BYP_OVR_DISABLE: Field = Field::new(0x80000000, 31);
        pub const DBG_RXPI_OFFSET_BYP_EN: Field = Field::new(0x400000, 22);
        pub const DBG_RXPI_OFFSET_BYP_VAL: Field = Field::new(0x7800000, 23);
        pub const DBG_RXSWAPDX_BYP_EN: Field = Field::new(0x8000000, 27);
        pub const DBG_RXSWAPDX_BYP_VAL: Field = Field::new(0x70000000, 28);
        pub const PLL_DISPCLK_CMOS_SEL: Field = Field::new(0x200000, 21);
        pub const RXDBG_SEL: Field = Field::new(0x1f, 0);
    }
    pub mod PB0_GLB_CTRL_REG4 {
        use super::Field;
        pub const DBG_RXAPU_EXEC: Field = Field::new(0x3c00000, 22);
        pub const DBG_RXAPU_INST: Field = Field::new(0xffff, 0);
        pub const DBG_RXDFEMUX_BYP_EN: Field = Field::new(0x40000, 18);
        pub const DBG_RXDFEMUX_BYP_VAL: Field = Field::new(0x30000, 16);
        pub const DBG_RXDLL_VREG_REF_SEL: Field = Field::new(0x4000000, 26);
        pub const DBG_RXRDATA_GATING_DISABLE: Field = Field::new(0x10000000, 28);
        pub const PWRGOOD_OVRD: Field = Field::new(0x8000000, 27);
    }
    pub mod PB0_GLB_CTRL_REG5 {
        use super::Field;
        pub const DBG_RXAPU_MODE: Field = Field::new(0xff, 0);
    }
    pub mod PB0_GLB_OVRD_REG0 {
        use super::Field;
        pub const TXPDTERM_VAL_OVRD_VAL: Field = Field::new(0xffff, 0);
        pub const TXPUTERM_VAL_OVRD_VAL: Field = Field::new(0xffff0000, 16);
    }
    pub mod PB0_GLB_OVRD_REG1 {
        use super::Field;
        pub const RXTERM_VAL_OVRD_EN: Field = Field::new(0x8000, 15);
        pub const RXTERM_VAL_OVRD_VAL: Field = Field::new(0xffff0000, 16);
        pub const TST_LOSPDTST_RST_OVRD_EN: Field = Field::new(0x4, 2);
        pub const TST_LOSPDTST_RST_OVRD_VAL: Field = Field::new(0x8, 3);
        pub const TXPDTERM_VAL_OVRD_EN: Field = Field::new(0x1, 0);
        pub const TXPUTERM_VAL_OVRD_EN: Field = Field::new(0x2, 1);
    }
    pub mod PB0_GLB_OVRD_REG2 {
        use super::Field;
        pub const BG_PWRON_OVRD_EN: Field = Field::new(0x1, 0);
        pub const BG_PWRON_OVRD_VAL: Field = Field::new(0x2, 1);
        pub const PLL_DBG_LC_EXT_RESET_OVRD_EN: Field = Field::new(0x4, 2);
        pub const PLL_DBG_LC_EXT_RESET_OVRD_VAL: Field = Field::new(0x8, 3);
        pub const PLL_DBG_RO_EXT_RESET_OVRD_EN: Field = Field::new(0x10, 4);
        pub const PLL_DBG_RO_EXT_RESET_OVRD_VAL: Field = Field::new(0x20, 5);
    }
    pub mod PB0_GLB_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const IGNR_ALL_CBI_UPDT_L0T3: Field = Field::new(0x1, 0);
        pub const IGNR_ALL_CBI_UPDT_L12T15: Field = Field::new(0x8, 3);
        pub const IGNR_ALL_CBI_UPDT_L4T7: Field = Field::new(0x2, 1);
        pub const IGNR_ALL_CBI_UPDT_L8T11: Field = Field::new(0x4, 2);
        pub const IGNR_IMPCAL_ACTIVE_CBI_UPDT: Field = Field::new(0x10, 4);
        pub const IMPCAL_ACTIVE: Field = Field::new(0x100000, 20);
        pub const RXIMP: Field = Field::new(0xf0000, 16);
        pub const TXNIMP: Field = Field::new(0xf00, 8);
        pub const TXPIMP: Field = Field::new(0xf000, 12);
    }
    pub mod PB0_GLB_SCI_STAT_OVRD_REG1 {
        use super::Field;
        pub const DLL_LOCK_0: Field = Field::new(0x1000, 12);
        pub const DLL_LOCK_1: Field = Field::new(0x2000, 13);
        pub const DLL_LOCK_2: Field = Field::new(0x4000, 14);
        pub const DLL_LOCK_3: Field = Field::new(0x8000, 15);
        pub const FREQDIV_0: Field = Field::new(0xc0000, 18);
        pub const FREQDIV_1: Field = Field::new(0xc00000, 22);
        pub const FREQDIV_2: Field = Field::new(0xc000000, 26);
        pub const FREQDIV_3: Field = Field::new(0xc0000000, 30);
        pub const IGNR_DLL_LOCK_CBI_UPDT_L0T3: Field = Field::new(0x4, 2);
        pub const IGNR_FREQDIV_CBI_UPDT_L0T3: Field = Field::new(0x2, 1);
        pub const IGNR_LINKSPEED_CBI_UPDT_L0T3: Field = Field::new(0x1, 0);
        pub const LINKSPEED_0: Field = Field::new(0x30000, 16);
        pub const LINKSPEED_1: Field = Field::new(0x300000, 20);
        pub const LINKSPEED_2: Field = Field::new(0x3000000, 24);
        pub const LINKSPEED_3: Field = Field::new(0x30000000, 28);
    }
    pub mod PB0_GLB_SCI_STAT_OVRD_REG2 {
        use super::Field;
        pub const DLL_LOCK_4: Field = Field::new(0x1000, 12);
        pub const DLL_LOCK_5: Field = Field::new(0x2000, 13);
        pub const DLL_LOCK_6: Field = Field::new(0x4000, 14);
        pub const DLL_LOCK_7: Field = Field::new(0x8000, 15);
        pub const FREQDIV_4: Field = Field::new(0xc0000, 18);
        pub const FREQDIV_5: Field = Field::new(0xc00000, 22);
        pub const FREQDIV_6: Field = Field::new(0xc000000, 26);
        pub const FREQDIV_7: Field = Field::new(0xc0000000, 30);
        pub const IGNR_DLL_LOCK_CBI_UPDT_L4T7: Field = Field::new(0x4, 2);
        pub const IGNR_FREQDIV_CBI_UPDT_L4T7: Field = Field::new(0x2, 1);
        pub const IGNR_LINKSPEED_CBI_UPDT_L4T7: Field = Field::new(0x1, 0);
        pub const LINKSPEED_4: Field = Field::new(0x30000, 16);
        pub const LINKSPEED_5: Field = Field::new(0x300000, 20);
        pub const LINKSPEED_6: Field = Field::new(0x3000000, 24);
        pub const LINKSPEED_7: Field = Field::new(0x30000000, 28);
    }
    pub mod PB0_GLB_SCI_STAT_OVRD_REG3 {
        use super::Field;
        pub const DLL_LOCK_10: Field = Field::new(0x4000, 14);
        pub const DLL_LOCK_11: Field = Field::new(0x8000, 15);
        pub const DLL_LOCK_8: Field = Field::new(0x1000, 12);
        pub const DLL_LOCK_9: Field = Field::new(0x2000, 13);
        pub const FREQDIV_10: Field = Field::new(0xc000000, 26);
        pub const FREQDIV_11: Field = Field::new(0xc0000000, 30);
        pub const FREQDIV_8: Field = Field::new(0xc0000, 18);
        pub const FREQDIV_9: Field = Field::new(0xc00000, 22);
        pub const IGNR_DLL_LOCK_CBI_UPDT_L8T11: Field = Field::new(0x4, 2);
        pub const IGNR_FREQDIV_CBI_UPDT_L8T11: Field = Field::new(0x2, 1);
        pub const IGNR_LINKSPEED_CBI_UPDT_L8T11: Field = Field::new(0x1, 0);
        pub const LINKSPEED_10: Field = Field::new(0x3000000, 24);
        pub const LINKSPEED_11: Field = Field::new(0x30000000, 28);
        pub const LINKSPEED_8: Field = Field::new(0x30000, 16);
        pub const LINKSPEED_9: Field = Field::new(0x300000, 20);
    }
    pub mod PB0_GLB_SCI_STAT_OVRD_REG4 {
        use super::Field;
        pub const DLL_LOCK_12: Field = Field::new(0x1000, 12);
        pub const DLL_LOCK_13: Field = Field::new(0x2000, 13);
        pub const DLL_LOCK_14: Field = Field::new(0x4000, 14);
        pub const DLL_LOCK_15: Field = Field::new(0x8000, 15);
        pub const FREQDIV_12: Field = Field::new(0xc0000, 18);
        pub const FREQDIV_13: Field = Field::new(0xc00000, 22);
        pub const FREQDIV_14: Field = Field::new(0xc000000, 26);
        pub const FREQDIV_15: Field = Field::new(0xc0000000, 30);
        pub const IGNR_DLL_LOCK_CBI_UPDT_L12T15: Field = Field::new(0x4, 2);
        pub const IGNR_FREQDIV_CBI_UPDT_L12T15: Field = Field::new(0x2, 1);
        pub const IGNR_LINKSPEED_CBI_UPDT_L12T15: Field = Field::new(0x1, 0);
        pub const LINKSPEED_12: Field = Field::new(0x30000, 16);
        pub const LINKSPEED_13: Field = Field::new(0x300000, 20);
        pub const LINKSPEED_14: Field = Field::new(0x3000000, 24);
        pub const LINKSPEED_15: Field = Field::new(0x30000000, 28);
    }
    pub mod PB0_HW_DEBUG {
        use super::Field;
        pub const HW_00_DEBUG: Field = Field::new(0x1, 0);
        pub const HW_01_DEBUG: Field = Field::new(0x2, 1);
        pub const HW_02_DEBUG: Field = Field::new(0x4, 2);
        pub const HW_03_DEBUG: Field = Field::new(0x8, 3);
        pub const HW_04_DEBUG: Field = Field::new(0x10, 4);
        pub const HW_05_DEBUG: Field = Field::new(0x20, 5);
        pub const HW_06_DEBUG: Field = Field::new(0x40, 6);
        pub const HW_07_DEBUG: Field = Field::new(0x80, 7);
        pub const HW_08_DEBUG: Field = Field::new(0x100, 8);
        pub const HW_09_DEBUG: Field = Field::new(0x200, 9);
        pub const HW_10_DEBUG: Field = Field::new(0x400, 10);
        pub const HW_11_DEBUG: Field = Field::new(0x800, 11);
        pub const HW_12_DEBUG: Field = Field::new(0x1000, 12);
        pub const HW_13_DEBUG: Field = Field::new(0x2000, 13);
        pub const HW_14_DEBUG: Field = Field::new(0x4000, 14);
        pub const HW_15_DEBUG: Field = Field::new(0x8000, 15);
        pub const HW_16_DEBUG: Field = Field::new(0x10000, 16);
        pub const HW_17_DEBUG: Field = Field::new(0x20000, 17);
        pub const HW_18_DEBUG: Field = Field::new(0x40000, 18);
        pub const HW_19_DEBUG: Field = Field::new(0x80000, 19);
        pub const HW_20_DEBUG: Field = Field::new(0x100000, 20);
        pub const HW_21_DEBUG: Field = Field::new(0x200000, 21);
        pub const HW_22_DEBUG: Field = Field::new(0x400000, 22);
        pub const HW_23_DEBUG: Field = Field::new(0x800000, 23);
        pub const HW_24_DEBUG: Field = Field::new(0x1000000, 24);
        pub const HW_25_DEBUG: Field = Field::new(0x2000000, 25);
        pub const HW_26_DEBUG: Field = Field::new(0x4000000, 26);
        pub const HW_27_DEBUG: Field = Field::new(0x8000000, 27);
        pub const HW_28_DEBUG: Field = Field::new(0x10000000, 28);
        pub const HW_29_DEBUG: Field = Field::new(0x20000000, 29);
        pub const HW_30_DEBUG: Field = Field::new(0x40000000, 30);
        pub const HW_31_DEBUG: Field = Field::new(0x80000000, 31);
    }
    pub mod PB0_PIF_BIF_CMD_STATUS {
        use super::Field;
        pub const BPHY_CORE_RX_RDY_0: Field = Field::new(0x1000000, 24);
        pub const BPHY_CORE_RX_RDY_1: Field = Field::new(0x2000000, 25);
        pub const BPHY_CORE_RX_RDY_2: Field = Field::new(0x4000000, 26);
        pub const BPHY_CORE_RX_RDY_3: Field = Field::new(0x8000000, 27);
        pub const BPHY_CORE_RX_RDY_4: Field = Field::new(0x10000000, 28);
        pub const BPHY_CORE_RX_RDY_5: Field = Field::new(0x20000000, 29);
        pub const BPHY_CORE_RX_RDY_6: Field = Field::new(0x40000000, 30);
        pub const BPHY_CORE_RX_RDY_7: Field = Field::new(0x80000000, 31);
        pub const BPHY_CORE_TX_RDY_0: Field = Field::new(0x10000, 16);
        pub const BPHY_CORE_TX_RDY_1: Field = Field::new(0x20000, 17);
        pub const BPHY_CORE_TX_RDY_2: Field = Field::new(0x40000, 18);
        pub const BPHY_CORE_TX_RDY_3: Field = Field::new(0x80000, 19);
        pub const BPHY_CORE_TX_RDY_4: Field = Field::new(0x100000, 20);
        pub const BPHY_CORE_TX_RDY_5: Field = Field::new(0x200000, 21);
        pub const BPHY_CORE_TX_RDY_6: Field = Field::new(0x400000, 22);
        pub const BPHY_CORE_TX_RDY_7: Field = Field::new(0x800000, 23);
        pub const RXPHYSTATUS_0: Field = Field::new(0x100, 8);
        pub const RXPHYSTATUS_1: Field = Field::new(0x200, 9);
        pub const RXPHYSTATUS_2: Field = Field::new(0x400, 10);
        pub const RXPHYSTATUS_3: Field = Field::new(0x800, 11);
        pub const RXPHYSTATUS_4: Field = Field::new(0x1000, 12);
        pub const RXPHYSTATUS_5: Field = Field::new(0x2000, 13);
        pub const RXPHYSTATUS_6: Field = Field::new(0x4000, 14);
        pub const RXPHYSTATUS_7: Field = Field::new(0x8000, 15);
        pub const TXPHYSTATUS_0: Field = Field::new(0x1, 0);
        pub const TXPHYSTATUS_1: Field = Field::new(0x2, 1);
        pub const TXPHYSTATUS_2: Field = Field::new(0x4, 2);
        pub const TXPHYSTATUS_3: Field = Field::new(0x8, 3);
        pub const TXPHYSTATUS_4: Field = Field::new(0x10, 4);
        pub const TXPHYSTATUS_5: Field = Field::new(0x20, 5);
        pub const TXPHYSTATUS_6: Field = Field::new(0x40, 6);
        pub const TXPHYSTATUS_7: Field = Field::new(0x80, 7);
    }
    pub mod PB0_PIF_CMD_BUS_CTRL {
        use super::Field;
        pub const CMD_BUS_IGNR_PEND_PWR: Field = Field::new(0x80, 7);
        pub const CMD_BUS_IGNR_PWR_NOT_ON: Field = Field::new(0x200, 9);
        pub const CMD_BUS_SCHL_MODE: Field = Field::new(0x3, 0);
        pub const CMD_BUS_SCH_REQ_MODE: Field = Field::new(0x60, 5);
        pub const CMD_BUS_STAG_DIS: Field = Field::new(0x10, 4);
        pub const CMD_BUS_STAG_MODE: Field = Field::new(0xc, 2);
        pub const SEND_GANGED_MODE_UPDATE_FOR_OFFPG_LANES: Field = Field::new(0x100, 8);
    }
    pub mod PB0_PIF_CMD_BUS_GLB_OVRD {
        use super::Field;
        pub const CMD_BUS_LANE_DIS_0: Field = Field::new(0x10000, 16);
        pub const CMD_BUS_LANE_DIS_1: Field = Field::new(0x20000, 17);
        pub const CMD_BUS_LANE_DIS_2: Field = Field::new(0x40000, 18);
        pub const CMD_BUS_LANE_DIS_3: Field = Field::new(0x80000, 19);
        pub const CMD_BUS_LANE_DIS_4: Field = Field::new(0x100000, 20);
        pub const CMD_BUS_LANE_DIS_5: Field = Field::new(0x200000, 21);
        pub const CMD_BUS_LANE_DIS_6: Field = Field::new(0x400000, 22);
        pub const CMD_BUS_LANE_DIS_7: Field = Field::new(0x800000, 23);
        pub const DEEMPH: Field = Field::new(0x40, 6);
        pub const DEEMPH_OVRD_EN: Field = Field::new(0x2, 1);
        pub const PLLFREQ: Field = Field::new(0x180, 7);
        pub const PLLFREQ_OVRD_EN: Field = Field::new(0x4, 2);
        pub const RESPONSEMODE_PIF_OVRD: Field = Field::new(0x200, 9);
        pub const TXMARG: Field = Field::new(0x38, 3);
        pub const TXMARG_OVRD_EN: Field = Field::new(0x1, 0);
    }
    pub mod PB0_PIF_CTRL {
        use super::Field;
        pub const DTM_FORCE_FREQDIV_X1: Field = Field::new(0x2, 1);
        pub const PHY_RST_PWROK_VDD: Field = Field::new(0x10, 4);
        pub const PIF_DEGRADE_PWR_PLL_MODE: Field = Field::new(0x1000, 12);
        pub const PIF_LANEUNUSED_AFFECT_GANG: Field = Field::new(0x2000, 13);
        pub const PIF_PG_ABORT_DISABLE: Field = Field::new(0x4000, 14);
        pub const PIF_PG_EXIT_MODE: Field = Field::new(0x800, 11);
        pub const PIF_PLL_DEGRADE_OFF_VOTE: Field = Field::new(0x100, 8);
        pub const PIF_PLL_DEGRADE_S2_VOTE: Field = Field::new(0x400, 10);
        pub const PIF_PLL_HNDSHK_EARLY_ABORT: Field = Field::new(0x4, 2);
        pub const PIF_PLL_PWRDN_EARLY_EXIT: Field = Field::new(0x8, 3);
        pub const PIF_PLL_PWRDN_EN: Field = Field::new(0x1, 0);
        pub const PIF_PLL_STATUS: Field = Field::new(0xc0, 6);
        pub const PIF_PLL_UNUSED_OFF_VOTE: Field = Field::new(0x200, 9);
    }
    pub mod PB0_PIF_GLB_OVRD {
        use super::Field;
        pub const RXDETECT_OVERRIDE_EN: Field = Field::new(0x10000, 16);
        pub const RXDETECT_OVERRIDE_VAL_0: Field = Field::new(0x1, 0);
        pub const RXDETECT_OVERRIDE_VAL_1: Field = Field::new(0x2, 1);
        pub const RXDETECT_OVERRIDE_VAL_2: Field = Field::new(0x4, 2);
        pub const RXDETECT_OVERRIDE_VAL_3: Field = Field::new(0x8, 3);
        pub const RXDETECT_OVERRIDE_VAL_4: Field = Field::new(0x10, 4);
        pub const RXDETECT_OVERRIDE_VAL_5: Field = Field::new(0x20, 5);
        pub const RXDETECT_OVERRIDE_VAL_6: Field = Field::new(0x40, 6);
        pub const RXDETECT_OVERRIDE_VAL_7: Field = Field::new(0x80, 7);
    }
    pub mod PB0_PIF_GLB_OVRD2 {
        use super::Field;
        pub const X16_LANE_15_0_OVRD: Field = Field::new(0x100000, 20);
        pub const X2_LANE_11_10_OVRD: Field = Field::new(0x20, 5);
        pub const X2_LANE_13_12_OVRD: Field = Field::new(0x40, 6);
        pub const X2_LANE_15_14_OVRD: Field = Field::new(0x80, 7);
        pub const X2_LANE_1_0_OVRD: Field = Field::new(0x1, 0);
        pub const X2_LANE_3_2_OVRD: Field = Field::new(0x2, 1);
        pub const X2_LANE_5_4_OVRD: Field = Field::new(0x4, 2);
        pub const X2_LANE_7_6_OVRD: Field = Field::new(0x8, 3);
        pub const X2_LANE_9_8_OVRD: Field = Field::new(0x10, 4);
        pub const X4_LANE_11_8_OVRD: Field = Field::new(0x400, 10);
        pub const X4_LANE_15_12_OVRD: Field = Field::new(0x800, 11);
        pub const X4_LANE_3_0_OVRD: Field = Field::new(0x100, 8);
        pub const X4_LANE_7_4_OVRD: Field = Field::new(0x200, 9);
        pub const X8_LANE_15_8_OVRD: Field = Field::new(0x20000, 17);
        pub const X8_LANE_7_0_OVRD: Field = Field::new(0x10000, 16);
    }
    pub mod PB0_PIF_HW_DEBUG {
        use super::Field;
        pub const HW_00_DEBUG: Field = Field::new(0x1, 0);
        pub const HW_01_DEBUG: Field = Field::new(0x2, 1);
        pub const HW_02_DEBUG: Field = Field::new(0x4, 2);
        pub const HW_03_DEBUG: Field = Field::new(0x8, 3);
        pub const HW_04_DEBUG: Field = Field::new(0x10, 4);
        pub const HW_05_DEBUG: Field = Field::new(0x20, 5);
        pub const HW_06_DEBUG: Field = Field::new(0x40, 6);
        pub const HW_07_DEBUG: Field = Field::new(0x80, 7);
        pub const HW_08_DEBUG: Field = Field::new(0x100, 8);
        pub const HW_09_DEBUG: Field = Field::new(0x200, 9);
        pub const HW_10_DEBUG: Field = Field::new(0x400, 10);
        pub const HW_11_DEBUG: Field = Field::new(0x800, 11);
        pub const HW_12_DEBUG: Field = Field::new(0x1000, 12);
        pub const HW_13_DEBUG: Field = Field::new(0x2000, 13);
        pub const HW_14_DEBUG: Field = Field::new(0x4000, 14);
        pub const HW_15_DEBUG: Field = Field::new(0x8000, 15);
    }
    pub mod PB0_PIF_LANE0_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_0: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_0: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_0: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_0: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_0: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_0: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_0: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_0: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_0: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_0: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_0: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_0: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_0: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_0: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_0: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_0: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_0: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_0: Field = Field::new(0x10, 4);
    }
    pub mod PB0_PIF_LANE0_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_0: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_0: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_0: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_0: Field = Field::new(0x80000, 19);
        pub const FREQDIV_0: Field = Field::new(0x18, 3);
        pub const GANGMODE_0: Field = Field::new(0x7, 0);
        pub const LINKSPEED_0: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_0: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_0: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_0: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_0: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_0: Field = Field::new(0x30000, 16);
        pub const RXPWR_0: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_0: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_0: Field = Field::new(0x1800, 11);
        pub const TXPWR_0: Field = Field::new(0x700, 8);
    }
    pub mod PB0_PIF_LANE1_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_1: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_1: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_1: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_1: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_1: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_1: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_1: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_1: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_1: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_1: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_1: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_1: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_1: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_1: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_1: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_1: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_1: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_1: Field = Field::new(0x10, 4);
    }
    pub mod PB0_PIF_LANE1_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_1: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_1: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_1: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_1: Field = Field::new(0x80000, 19);
        pub const FREQDIV_1: Field = Field::new(0x18, 3);
        pub const GANGMODE_1: Field = Field::new(0x7, 0);
        pub const LINKSPEED_1: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_1: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_1: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_1: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_1: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_1: Field = Field::new(0x30000, 16);
        pub const RXPWR_1: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_1: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_1: Field = Field::new(0x1800, 11);
        pub const TXPWR_1: Field = Field::new(0x700, 8);
    }
    pub mod PB0_PIF_LANE2_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_2: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_2: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_2: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_2: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_2: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_2: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_2: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_2: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_2: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_2: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_2: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_2: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_2: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_2: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_2: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_2: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_2: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_2: Field = Field::new(0x10, 4);
    }
    pub mod PB0_PIF_LANE2_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_2: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_2: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_2: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_2: Field = Field::new(0x80000, 19);
        pub const FREQDIV_2: Field = Field::new(0x18, 3);
        pub const GANGMODE_2: Field = Field::new(0x7, 0);
        pub const LINKSPEED_2: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_2: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_2: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_2: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_2: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_2: Field = Field::new(0x30000, 16);
        pub const RXPWR_2: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_2: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_2: Field = Field::new(0x1800, 11);
        pub const TXPWR_2: Field = Field::new(0x700, 8);
    }
    pub mod PB0_PIF_LANE3_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_3: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_3: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_3: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_3: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_3: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_3: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_3: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_3: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_3: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_3: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_3: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_3: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_3: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_3: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_3: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_3: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_3: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_3: Field = Field::new(0x10, 4);
    }
    pub mod PB0_PIF_LANE3_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_3: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_3: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_3: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_3: Field = Field::new(0x80000, 19);
        pub const FREQDIV_3: Field = Field::new(0x18, 3);
        pub const GANGMODE_3: Field = Field::new(0x7, 0);
        pub const LINKSPEED_3: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_3: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_3: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_3: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_3: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_3: Field = Field::new(0x30000, 16);
        pub const RXPWR_3: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_3: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_3: Field = Field::new(0x1800, 11);
        pub const TXPWR_3: Field = Field::new(0x700, 8);
    }
    pub mod PB0_PIF_LANE4_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_4: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_4: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_4: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_4: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_4: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_4: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_4: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_4: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_4: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_4: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_4: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_4: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_4: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_4: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_4: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_4: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_4: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_4: Field = Field::new(0x10, 4);
    }
    pub mod PB0_PIF_LANE4_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_4: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_4: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_4: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_4: Field = Field::new(0x80000, 19);
        pub const FREQDIV_4: Field = Field::new(0x18, 3);
        pub const GANGMODE_4: Field = Field::new(0x7, 0);
        pub const LINKSPEED_4: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_4: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_4: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_4: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_4: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_4: Field = Field::new(0x30000, 16);
        pub const RXPWR_4: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_4: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_4: Field = Field::new(0x1800, 11);
        pub const TXPWR_4: Field = Field::new(0x700, 8);
    }
    pub mod PB0_PIF_LANE5_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_5: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_5: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_5: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_5: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_5: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_5: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_5: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_5: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_5: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_5: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_5: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_5: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_5: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_5: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_5: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_5: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_5: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_5: Field = Field::new(0x10, 4);
    }
    pub mod PB0_PIF_LANE5_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_5: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_5: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_5: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_5: Field = Field::new(0x80000, 19);
        pub const FREQDIV_5: Field = Field::new(0x18, 3);
        pub const GANGMODE_5: Field = Field::new(0x7, 0);
        pub const LINKSPEED_5: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_5: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_5: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_5: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_5: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_5: Field = Field::new(0x30000, 16);
        pub const RXPWR_5: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_5: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_5: Field = Field::new(0x1800, 11);
        pub const TXPWR_5: Field = Field::new(0x700, 8);
    }
    pub mod PB0_PIF_LANE6_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_6: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_6: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_6: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_6: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_6: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_6: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_6: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_6: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_6: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_6: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_6: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_6: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_6: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_6: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_6: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_6: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_6: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_6: Field = Field::new(0x10, 4);
    }
    pub mod PB0_PIF_LANE6_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_6: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_6: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_6: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_6: Field = Field::new(0x80000, 19);
        pub const FREQDIV_6: Field = Field::new(0x18, 3);
        pub const GANGMODE_6: Field = Field::new(0x7, 0);
        pub const LINKSPEED_6: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_6: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_6: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_6: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_6: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_6: Field = Field::new(0x30000, 16);
        pub const RXPWR_6: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_6: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_6: Field = Field::new(0x1800, 11);
        pub const TXPWR_6: Field = Field::new(0x700, 8);
    }
    pub mod PB0_PIF_LANE7_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_7: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_7: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_7: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_7: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_7: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_7: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_7: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_7: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_7: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_7: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_7: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_7: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_7: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_7: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_7: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_7: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_7: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_7: Field = Field::new(0x10, 4);
    }
    pub mod PB0_PIF_LANE7_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_7: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_7: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_7: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_7: Field = Field::new(0x80000, 19);
        pub const FREQDIV_7: Field = Field::new(0x18, 3);
        pub const GANGMODE_7: Field = Field::new(0x7, 0);
        pub const LINKSPEED_7: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_7: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_7: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_7: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_7: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_7: Field = Field::new(0x30000, 16);
        pub const RXPWR_7: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_7: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_7: Field = Field::new(0x1800, 11);
        pub const TXPWR_7: Field = Field::new(0x700, 8);
    }
    pub mod PB0_PIF_RX_CTRL {
        use super::Field;
        pub const RXPWR_GATING_IN_L1: Field = Field::new(0x800000, 23);
        pub const RXPWR_GATING_IN_UNUSED: Field = Field::new(0x1000000, 24);
        pub const RXPWR_IN_DEGRADE: Field = Field::new(0xe00, 9);
        pub const RXPWR_IN_DEGRADE_MODE: Field = Field::new(0x200000, 21);
        pub const RXPWR_IN_INIT: Field = Field::new(0x38000, 15);
        pub const RXPWR_IN_OFF: Field = Field::new(0x1c0, 6);
        pub const RXPWR_IN_PLL_OFF: Field = Field::new(0x1c0000, 18);
        pub const RXPWR_IN_S2: Field = Field::new(0x7, 0);
        pub const RXPWR_IN_SPDCHNG: Field = Field::new(0x38, 3);
        pub const RXPWR_IN_UNUSED: Field = Field::new(0x7000, 12);
        pub const RXPWR_IN_UNUSED_MODE: Field = Field::new(0x400000, 22);
        pub const RX_EI_DET_IN_PS2_DEGRADE: Field = Field::new(0x4000000, 26);
        pub const RX_HLD_EIE_COUNT: Field = Field::new(0x2000000, 25);
    }
    pub mod PB0_PIF_RX_CTRL2 {
        use super::Field;
        pub const EI_DET_CYCLE_DIS_IN_PS1: Field = Field::new(0x1000000, 24);
        pub const EI_DET_CYCLE_MODE: Field = Field::new(0x60000, 17);
        pub const EI_DET_OFF_TIME: Field = Field::new(0xe00000, 21);
        pub const EI_DET_ON_TIME: Field = Field::new(0x180000, 19);
        pub const FORCE_CDREN_IN_L0S: Field = Field::new(0x10000, 16);
        pub const RXPHYSTATUS_DELAY: Field = Field::new(0x1c0, 6);
        pub const RX_CDR_XTND_MODE: Field = Field::new(0x6000000, 25);
        pub const RX_L0S_TO_L0_DETECT_EI: Field = Field::new(0x8000000, 27);
        pub const RX_L1_PG_PHY_STATUS_MODE: Field = Field::new(0x200, 9);
        pub const RX_OFF_PG_PHY_STATUS_MODE: Field = Field::new(0x400, 10);
        pub const RX_RDY_DASRT_COUNT: Field = Field::new(0x7, 0);
        pub const RX_STATUS_DASRT_COUNT: Field = Field::new(0x38, 3);
    }
    pub mod PB0_PIF_SCRATCH {
        use super::Field;
        pub const PIF_SCRATCH: Field = Field::new(0xffffffff, 0);
    }
    pub mod PB0_PIF_STRAP_0 {
        use super::Field;
        pub const STRAP_FORCE_OWN_MSTR: Field = Field::new(0x20, 5);
        pub const STRAP_PIF_BIT_12: Field = Field::new(0x1000, 12);
        pub const STRAP_PIF_BIT_13: Field = Field::new(0x2000, 13);
        pub const STRAP_PIF_BIT_14: Field = Field::new(0x4000, 14);
        pub const STRAP_PIF_BIT_15: Field = Field::new(0x8000, 15);
        pub const STRAP_PIF_BIT_16: Field = Field::new(0x10000, 16);
        pub const STRAP_PIF_CDR_EN_MODE: Field = Field::new(0xc0, 6);
        pub const STRAP_RX_DIS_HLD_EIE_IN_PS1: Field = Field::new(0x400, 10);
        pub const STRAP_RX_DIS_HLD_EIE_IN_PS2: Field = Field::new(0x800, 11);
        pub const STRAP_RX_EI_FILTER: Field = Field::new(0x300, 8);
        pub const STRAP_RX_RDY_XTND_DIS: Field = Field::new(0x4, 2);
        pub const STRAP_RX_STATUS_XTND_DIS: Field = Field::new(0x10, 4);
        pub const STRAP_TX_RDY_XTND_DIS: Field = Field::new(0x2, 1);
        pub const STRAP_TX_STATUS_XTND_DIS: Field = Field::new(0x8, 3);
    }
    pub mod PB0_PIF_TX_CTRL {
        use super::Field;
        pub const TXPWR_GATING_IN_L1: Field = Field::new(0x800000, 23);
        pub const TXPWR_GATING_IN_UNUSED: Field = Field::new(0x1000000, 24);
        pub const TXPWR_IN_DEGRADE: Field = Field::new(0xe00, 9);
        pub const TXPWR_IN_DEGRADE_MODE: Field = Field::new(0x200000, 21);
        pub const TXPWR_IN_INIT: Field = Field::new(0x38000, 15);
        pub const TXPWR_IN_OFF: Field = Field::new(0x1c0, 6);
        pub const TXPWR_IN_PLL_OFF: Field = Field::new(0x1c0000, 18);
        pub const TXPWR_IN_S2: Field = Field::new(0x7, 0);
        pub const TXPWR_IN_SPDCHNG: Field = Field::new(0x38, 3);
        pub const TXPWR_IN_UNUSED: Field = Field::new(0x7000, 12);
        pub const TXPWR_IN_UNUSED_MODE: Field = Field::new(0x400000, 22);
    }
    pub mod PB0_PIF_TX_CTRL2 {
        use super::Field;
        pub const TXPHYSTATUS_DELAY: Field = Field::new(0x1c0, 6);
        pub const TX_DELAY_FIFO_INIT_IN_S1: Field = Field::new(0x40000000, 30);
        pub const TX_FIFO_INIT_UPCONFIG: Field = Field::new(0x2000000, 25);
        pub const TX_FORCE_DATA_VALID: Field = Field::new(0x200000, 21);
        pub const TX_HIGH_IMP_STAG_MODE: Field = Field::new(0x60000, 17);
        pub const TX_HIGH_IMP_STAG_MP: Field = Field::new(0x10000, 16);
        pub const TX_HIZ_TO_L0_DLY: Field = Field::new(0x1c000000, 26);
        pub const TX_L0_TO_HIZ_DLY: Field = Field::new(0x1c00000, 22);
        pub const TX_L1_PG_PHY_STATUS_MODE: Field = Field::new(0x200, 9);
        pub const TX_LINKSPEED_ACK_IN_S2: Field = Field::new(0x20000000, 29);
        pub const TX_OFF_PG_PHY_STATUS_MODE: Field = Field::new(0x400, 10);
        pub const TX_RDY_DASRT_COUNT: Field = Field::new(0x7, 0);
        pub const TX_STATUS_DASRT_COUNT: Field = Field::new(0x38, 3);
    }
    pub mod PB0_PLL_LC0_CTRL_REG0 {
        use super::Field;
        pub const PLL_DBG_LC_ANALOG_SEL_0: Field = Field::new(0x3, 0);
        pub const PLL_DBG_LC_EXT_RESET_EN_0: Field = Field::new(0x4, 2);
        pub const PLL_DBG_LC_VCTL_ADC_EN_0: Field = Field::new(0x8, 3);
        pub const PLL_TST_LC_USAMPLE_EN_0: Field = Field::new(0x10, 4);
    }
    pub mod PB0_PLL_LC0_OVRD_REG0 {
        use super::Field;
        pub const PLL_CFG_LC_BW_CNTRL_OVRD_EN_0: Field = Field::new(0x8, 3);
        pub const PLL_CFG_LC_BW_CNTRL_OVRD_VAL_0: Field = Field::new(0x7, 0);
        pub const PLL_CFG_LC_CORECLK_DIV_OVRD_EN_0: Field = Field::new(0x80, 7);
        pub const PLL_CFG_LC_CORECLK_DIV_OVRD_VAL_0: Field = Field::new(0x70, 4);
        pub const PLL_CFG_LC_CORECLK_EN_OVRD_EN_0: Field = Field::new(0x200, 9);
        pub const PLL_CFG_LC_CORECLK_EN_OVRD_VAL_0: Field = Field::new(0x100, 8);
        pub const PLL_CFG_LC_FBDIV_OVRD_EN_0: Field = Field::new(0x40000, 18);
        pub const PLL_CFG_LC_FBDIV_OVRD_VAL_0: Field = Field::new(0x3fc00, 10);
        pub const PLL_CFG_LC_LF_CNTRL_OVRD_EN_0: Field = Field::new(0x10000000, 28);
        pub const PLL_CFG_LC_LF_CNTRL_OVRD_VAL_0: Field = Field::new(0xff80000, 19);
        pub const PLL_CFG_LC_REFDIV_OVRD_EN_0: Field = Field::new(0x80000000, 31);
        pub const PLL_CFG_LC_REFDIV_OVRD_VAL_0: Field = Field::new(0x60000000, 29);
    }
    pub mod PB0_PLL_LC0_OVRD_REG1 {
        use super::Field;
        pub const PLL_CFG_LC_REFCLK_SRC_OVRD_EN_0: Field = Field::new(0x8, 3);
        pub const PLL_CFG_LC_REFCLK_SRC_OVRD_VAL_0: Field = Field::new(0x7, 0);
        pub const PLL_CFG_LC_VCO_TUNE_OVRD_EN_0: Field = Field::new(0x40000, 18);
        pub const PLL_CFG_LC_VCO_TUNE_OVRD_VAL_0: Field = Field::new(0x3c000, 14);
        pub const PLL_LC_HSCLK_LEFT_EN_OVRD_EN_0: Field = Field::new(0x20, 5);
        pub const PLL_LC_HSCLK_LEFT_EN_OVRD_VAL_0: Field = Field::new(0x10, 4);
        pub const PLL_LC_HSCLK_RIGHT_EN_OVRD_EN_0: Field = Field::new(0x80, 7);
        pub const PLL_LC_HSCLK_RIGHT_EN_OVRD_VAL_0: Field = Field::new(0x40, 6);
        pub const PLL_LC_PWRON_OVRD_EN_0: Field = Field::new(0x200, 9);
        pub const PLL_LC_PWRON_OVRD_VAL_0: Field = Field::new(0x100, 8);
    }
    pub mod PB0_PLL_LC0_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_LC0_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_LC0_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB0_PLL_LC1_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_LC1_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_LC1_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB0_PLL_LC2_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_LC2_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_LC2_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB0_PLL_LC3_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_LC3_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_LC3_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB0_PLL_RO0_CTRL_REG0 {
        use super::Field;
        pub const PLL_DBG_RO_ANALOG_SEL_0: Field = Field::new(0x3, 0);
        pub const PLL_DBG_RO_EXT_RESET_EN_0: Field = Field::new(0x4, 2);
        pub const PLL_DBG_RO_LF_CNTRL_0: Field = Field::new(0x7f0, 4);
        pub const PLL_DBG_RO_VCTL_ADC_EN_0: Field = Field::new(0x8, 3);
        pub const PLL_TST_RO_USAMPLE_EN_0: Field = Field::new(0x800, 11);
    }
    pub mod PB0_PLL_RO0_OVRD_REG0 {
        use super::Field;
        pub const PLL_CFG_RO_BW_CNTRL_OVRD_EN_0: Field = Field::new(0x100, 8);
        pub const PLL_CFG_RO_BW_CNTRL_OVRD_VAL_0: Field = Field::new(0xff, 0);
        pub const PLL_CFG_RO_CORECLK_DIV_OVRD_EN_0: Field = Field::new(0x1000, 12);
        pub const PLL_CFG_RO_CORECLK_DIV_OVRD_VAL_0: Field = Field::new(0xe00, 9);
        pub const PLL_CFG_RO_CORECLK_EN_OVRD_EN_0: Field = Field::new(0x4000, 14);
        pub const PLL_CFG_RO_CORECLK_EN_OVRD_VAL_0: Field = Field::new(0x2000, 13);
        pub const PLL_CFG_RO_FBDIV_OVRD_EN_0: Field = Field::new(0x10000000, 28);
        pub const PLL_CFG_RO_FBDIV_OVRD_VAL_0: Field = Field::new(0xfff8000, 15);
        pub const PLL_CFG_RO_VTOI_BIAS_CNTRL_OVRD_EN_0: Field = Field::new(0x80000000, 31);
        pub const PLL_CFG_RO_VTOI_BIAS_CNTRL_OVRD_VAL_0: Field = Field::new(0x40000000, 30);
    }
    pub mod PB0_PLL_RO0_OVRD_REG1 {
        use super::Field;
        pub const PLL_CFG_RO_REFCLK_SRC_OVRD_EN_0: Field = Field::new(0x400000, 22);
        pub const PLL_CFG_RO_REFCLK_SRC_OVRD_VAL_0: Field = Field::new(0x380000, 19);
        pub const PLL_CFG_RO_REFDIV_OVRD_EN_0: Field = Field::new(0x20, 5);
        pub const PLL_CFG_RO_REFDIV_OVRD_VAL_0: Field = Field::new(0x1f, 0);
        pub const PLL_CFG_RO_VCO_MODE_OVRD_EN_0: Field = Field::new(0x100, 8);
        pub const PLL_CFG_RO_VCO_MODE_OVRD_VAL_0: Field = Field::new(0xc0, 6);
        pub const PLL_RO_HSCLK_LEFT_EN_OVRD_EN_0: Field = Field::new(0x400, 10);
        pub const PLL_RO_HSCLK_LEFT_EN_OVRD_VAL_0: Field = Field::new(0x200, 9);
        pub const PLL_RO_HSCLK_RIGHT_EN_OVRD_EN_0: Field = Field::new(0x1000, 12);
        pub const PLL_RO_HSCLK_RIGHT_EN_OVRD_VAL_0: Field = Field::new(0x800, 11);
        pub const PLL_RO_PWRON_OVRD_EN_0: Field = Field::new(0x4000, 14);
        pub const PLL_RO_PWRON_OVRD_VAL_0: Field = Field::new(0x2000, 13);
    }
    pub mod PB0_PLL_RO0_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_RO0_IGNR_PLLFREQ_CBI_UPDT: Field = Field::new(0x2, 1);
        pub const PLL_RO0_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_RO0_PLLFREQ: Field = Field::new(0x300, 8);
        pub const PLL_RO0_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB0_PLL_RO1_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_RO1_IGNR_PLLFREQ_CBI_UPDT: Field = Field::new(0x2, 1);
        pub const PLL_RO1_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_RO1_PLLFREQ: Field = Field::new(0x300, 8);
        pub const PLL_RO1_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB0_PLL_RO2_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_RO2_IGNR_PLLFREQ_CBI_UPDT: Field = Field::new(0x2, 1);
        pub const PLL_RO2_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_RO2_PLLFREQ: Field = Field::new(0x300, 8);
        pub const PLL_RO2_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB0_PLL_RO3_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_RO3_IGNR_PLLFREQ_CBI_UPDT: Field = Field::new(0x2, 1);
        pub const PLL_RO3_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_RO3_PLLFREQ: Field = Field::new(0x300, 8);
        pub const PLL_RO3_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB0_PLL_RO_GLB_CTRL_REG0 {
        use super::Field;
        pub const PLL_LC_HSCLK_LEFT_EN_GATING_EN: Field = Field::new(0x20000, 17);
        pub const PLL_LC_HSCLK_LEFT_EN_LUT_ENTRY_LS0: Field = Field::new(0x200, 9);
        pub const PLL_LC_HSCLK_LEFT_EN_LUT_ENTRY_LS1: Field = Field::new(0x400, 10);
        pub const PLL_LC_HSCLK_LEFT_EN_LUT_ENTRY_LS2: Field = Field::new(0x800, 11);
        pub const PLL_LC_HSCLK_RIGHT_EN_GATING_EN: Field = Field::new(0x40000, 18);
        pub const PLL_LC_HSCLK_RIGHT_EN_LUT_ENTRY_LS0: Field = Field::new(0x1000, 12);
        pub const PLL_LC_HSCLK_RIGHT_EN_LUT_ENTRY_LS1: Field = Field::new(0x2000, 13);
        pub const PLL_LC_HSCLK_RIGHT_EN_LUT_ENTRY_LS2: Field = Field::new(0x4000, 14);
        pub const PLL_LC_PWRON_LUT_ENTRY_LS2: Field = Field::new(0x100, 8);
        pub const PLL_RO_HSCLK_LEFT_EN_GATING_EN: Field = Field::new(0x8000, 15);
        pub const PLL_RO_HSCLK_LEFT_EN_LUT_ENTRY_LS0: Field = Field::new(0x2, 1);
        pub const PLL_RO_HSCLK_LEFT_EN_LUT_ENTRY_LS1: Field = Field::new(0x4, 2);
        pub const PLL_RO_HSCLK_LEFT_EN_LUT_ENTRY_LS2: Field = Field::new(0x8, 3);
        pub const PLL_RO_HSCLK_RIGHT_EN_GATING_EN: Field = Field::new(0x10000, 16);
        pub const PLL_RO_HSCLK_RIGHT_EN_LUT_ENTRY_LS0: Field = Field::new(0x10, 4);
        pub const PLL_RO_HSCLK_RIGHT_EN_LUT_ENTRY_LS1: Field = Field::new(0x20, 5);
        pub const PLL_RO_HSCLK_RIGHT_EN_LUT_ENTRY_LS2: Field = Field::new(0x40, 6);
        pub const PLL_RO_PWRON_LUT_ENTRY_LS2: Field = Field::new(0x80, 7);
        pub const PLL_TST_LOSPDTST_SRC: Field = Field::new(0x1, 0);
    }
    pub mod PB0_RX_GLB_CTRL_REG0 {
        use super::Field;
        pub const RX_CFG_ADAPT_MODE_GEN1: Field = Field::new(0x3ff, 0);
        pub const RX_CFG_ADAPT_MODE_GEN2: Field = Field::new(0xffc00, 10);
        pub const RX_CFG_ADAPT_MODE_GEN3: Field = Field::new(0x3ff00000, 20);
    }
    pub mod PB0_RX_GLB_CTRL_REG1 {
        use super::Field;
        pub const RX_ADAPT_HLD_ASRT_TO_DCLK_EN: Field = Field::new(0xc0000000, 30);
        pub const RX_CFG_CDR_FR_GAIN_GEN1: Field = Field::new(0xf, 0);
        pub const RX_CFG_CDR_FR_GAIN_GEN2: Field = Field::new(0xf0, 4);
        pub const RX_CFG_CDR_FR_GAIN_GEN3: Field = Field::new(0xf00, 8);
        pub const RX_CFG_CDR_PH_GAIN_GEN1: Field = Field::new(0xf000, 12);
        pub const RX_CFG_CDR_PH_GAIN_GEN2: Field = Field::new(0xf0000, 16);
        pub const RX_CFG_CDR_PH_GAIN_GEN3: Field = Field::new(0xf00000, 20);
        pub const RX_CFG_CDR_PI_STPSZ_GEN1: Field = Field::new(0x1000000, 24);
        pub const RX_CFG_CDR_PI_STPSZ_GEN2: Field = Field::new(0x2000000, 25);
        pub const RX_CFG_CDR_PI_STPSZ_GEN3: Field = Field::new(0x4000000, 26);
        pub const RX_CFG_LEQ_DCATTN_BYP_EN_GEN1: Field = Field::new(0x8000000, 27);
        pub const RX_CFG_LEQ_DCATTN_BYP_EN_GEN2: Field = Field::new(0x10000000, 28);
        pub const RX_CFG_LEQ_DCATTN_BYP_EN_GEN3: Field = Field::new(0x20000000, 29);
    }
    pub mod PB0_RX_GLB_CTRL_REG2 {
        use super::Field;
        pub const RX_CFG_CDR_TIME_GEN1: Field = Field::new(0xf000, 12);
        pub const RX_CFG_CDR_TIME_GEN2: Field = Field::new(0xf0000, 16);
        pub const RX_CFG_CDR_TIME_GEN3: Field = Field::new(0xf00000, 20);
        pub const RX_CFG_LEQ_LOOP_GAIN_GEN1: Field = Field::new(0x3000000, 24);
        pub const RX_CFG_LEQ_LOOP_GAIN_GEN2: Field = Field::new(0xc000000, 26);
        pub const RX_CFG_LEQ_LOOP_GAIN_GEN3: Field = Field::new(0x30000000, 28);
        pub const RX_DCLK_EN_ASRT_TO_ADAPT_HLD: Field = Field::new(0xc0000000, 30);
    }
    pub mod PB0_RX_GLB_CTRL_REG3 {
        use super::Field;
        pub const RX_ADAPT_RST_MODE_GEN1: Field = Field::new(0x18, 3);
        pub const RX_ADAPT_RST_MODE_GEN2: Field = Field::new(0x60, 5);
        pub const RX_ADAPT_RST_MODE_GEN3: Field = Field::new(0x180, 7);
        pub const RX_ADAPT_RST_SUB_MODE: Field = Field::new(0xe00, 9);
        pub const RX_CFG_CDR_FR_EN_GEN1: Field = Field::new(0x1, 0);
        pub const RX_CFG_CDR_FR_EN_GEN2: Field = Field::new(0x2, 1);
        pub const RX_CFG_CDR_FR_EN_GEN3: Field = Field::new(0x4, 2);
        pub const RX_CFG_DFE_TIME_GEN1: Field = Field::new(0xf00000, 20);
        pub const RX_CFG_DFE_TIME_GEN2: Field = Field::new(0xf000000, 24);
        pub const RX_CFG_DFE_TIME_GEN3: Field = Field::new(0xf0000000, 28);
        pub const RX_L0_ENTRY_MODE_GEN1: Field = Field::new(0x3000, 12);
        pub const RX_L0_ENTRY_MODE_GEN2: Field = Field::new(0xc000, 14);
        pub const RX_L0_ENTRY_MODE_GEN3: Field = Field::new(0x30000, 16);
    }
    pub mod PB0_RX_GLB_CTRL_REG4 {
        use super::Field;
        pub const RX_CFG_FOM_BER_GEN1: Field = Field::new(0x7, 0);
        pub const RX_CFG_FOM_BER_GEN2: Field = Field::new(0x38, 3);
        pub const RX_CFG_FOM_BER_GEN3: Field = Field::new(0x1c0, 6);
        pub const RX_CFG_FOM_TIME_GEN1: Field = Field::new(0xf00000, 20);
        pub const RX_CFG_FOM_TIME_GEN2: Field = Field::new(0xf000000, 24);
        pub const RX_CFG_FOM_TIME_GEN3: Field = Field::new(0xf0000000, 28);
        pub const RX_CFG_LEQ_POLE_BYP_VAL_GEN1: Field = Field::new(0xe00, 9);
        pub const RX_CFG_LEQ_POLE_BYP_VAL_GEN2: Field = Field::new(0x7000, 12);
        pub const RX_CFG_LEQ_POLE_BYP_VAL_GEN3: Field = Field::new(0x38000, 15);
    }
    pub mod PB0_RX_GLB_CTRL_REG5 {
        use super::Field;
        pub const RX_ADAPT_AUX_PWRON_MODE: Field = Field::new(0x80000000, 31);
        pub const RX_CFG_LEQ_DCATTN_BYP_VAL_GEN1: Field = Field::new(0x1f, 0);
        pub const RX_CFG_LEQ_DCATTN_BYP_VAL_GEN2: Field = Field::new(0x3e0, 5);
        pub const RX_CFG_LEQ_DCATTN_BYP_VAL_GEN3: Field = Field::new(0x7c00, 10);
        pub const RX_CFG_LEQ_POLE_BYP_EN_GEN1: Field = Field::new(0x8000, 15);
        pub const RX_CFG_LEQ_POLE_BYP_EN_GEN2: Field = Field::new(0x10000, 16);
        pub const RX_CFG_LEQ_POLE_BYP_EN_GEN3: Field = Field::new(0x20000, 17);
        pub const RX_CFG_LEQ_SHUNT_EN_GEN1: Field = Field::new(0x40000, 18);
        pub const RX_CFG_LEQ_SHUNT_EN_GEN2: Field = Field::new(0x80000, 19);
        pub const RX_CFG_LEQ_SHUNT_EN_GEN3: Field = Field::new(0x100000, 20);
        pub const RX_CFG_TERM_MODE_GEN1: Field = Field::new(0x8000000, 27);
        pub const RX_CFG_TERM_MODE_GEN2: Field = Field::new(0x10000000, 28);
        pub const RX_CFG_TERM_MODE_GEN3: Field = Field::new(0x20000000, 29);
    }
    pub mod PB0_RX_GLB_CTRL_REG6 {
        use super::Field;
        pub const RX_ADAPT_HLD_L0S_EARLY_EXIT_DIS: Field = Field::new(0x10000000, 28);
        pub const RX_ADAPT_HLD_L1_DLL_OFF: Field = Field::new(0x20000000, 29);
        pub const RX_AUX_PWRON_LUT_ENTRY_LS2: Field = Field::new(0x8000000, 27);
        pub const RX_CFG_LEQ_TIME_GEN1: Field = Field::new(0xf, 0);
        pub const RX_CFG_LEQ_TIME_GEN2: Field = Field::new(0xf0, 4);
        pub const RX_CFG_LEQ_TIME_GEN3: Field = Field::new(0xf00, 8);
        pub const RX_CFG_OC_TIME_GEN1: Field = Field::new(0xf000, 12);
        pub const RX_CFG_OC_TIME_GEN2: Field = Field::new(0xf0000, 16);
        pub const RX_CFG_OC_TIME_GEN3: Field = Field::new(0xf00000, 20);
        pub const RX_FRONTEND_PWRON_LUT_ENTRY_LS0_CDR_EN_0: Field = Field::new(0x1000000, 24);
        pub const RX_FRONTEND_PWRON_LUT_ENTRY_LS2: Field = Field::new(0x4000000, 26);
    }
    pub mod PB0_RX_GLB_CTRL_REG7 {
        use super::Field;
        pub const RX_CFG_DLL_CPI_SEL_GEN1: Field = Field::new(0x1c0000, 18);
        pub const RX_CFG_DLL_CPI_SEL_GEN2: Field = Field::new(0xe00000, 21);
        pub const RX_CFG_DLL_CPI_SEL_GEN3: Field = Field::new(0x7000000, 24);
        pub const RX_CFG_DLL_FLOCK_DISABLE_GEN1: Field = Field::new(0x8000000, 27);
        pub const RX_CFG_DLL_FLOCK_DISABLE_GEN2: Field = Field::new(0x10000000, 28);
        pub const RX_CFG_DLL_FLOCK_DISABLE_GEN3: Field = Field::new(0x20000000, 29);
        pub const RX_CFG_TH_LOOP_GAIN_GEN1: Field = Field::new(0xf, 0);
        pub const RX_CFG_TH_LOOP_GAIN_GEN2: Field = Field::new(0xf0, 4);
        pub const RX_CFG_TH_LOOP_GAIN_GEN3: Field = Field::new(0xf00, 8);
        pub const RX_DCLK_EN_AFTER_DLL_LOCK: Field = Field::new(0x4000, 14);
        pub const RX_DCLK_EN_LUT_ENTRY_LS0_CDR_EN_0: Field = Field::new(0x1000, 12);
        pub const RX_DCLK_EN_LUT_ENTRY_LS2: Field = Field::new(0x2000, 13);
        pub const RX_DLL_PWRON_LUT_ENTRY_PS2: Field = Field::new(0x20000, 17);
        pub const RX_DLL_PWRON_LUT_ENTRY_PS3: Field = Field::new(0x10000, 16);
    }
    pub mod PB0_RX_GLB_CTRL_REG8 {
        use super::Field;
        pub const RX_DLL_LOCK_TIME: Field = Field::new(0x3, 0);
        pub const RX_DLL_PWRON_IN_RAMPDOWN: Field = Field::new(0x10, 4);
        pub const RX_DLL_SPEEDCHANGE_RESET_TIME: Field = Field::new(0xc, 2);
        pub const RX_FSM_L0S_IF_RX_RDY: Field = Field::new(0x20, 5);
    }
    pub mod PB0_RX_GLB_OVRD_REG0 {
        use super::Field;
        pub const RX_ADAPT_FOM_OVRD_EN: Field = Field::new(0x80000000, 31);
        pub const RX_ADAPT_FOM_OVRD_VAL: Field = Field::new(0x40000000, 30);
        pub const RX_ADAPT_HLD_OVRD_EN: Field = Field::new(0x2, 1);
        pub const RX_ADAPT_HLD_OVRD_VAL: Field = Field::new(0x1, 0);
        pub const RX_ADAPT_RST_OVRD_EN: Field = Field::new(0x8, 3);
        pub const RX_ADAPT_RST_OVRD_VAL: Field = Field::new(0x4, 2);
        pub const RX_AUX_PWRON_OVRD_EN: Field = Field::new(0x20000000, 29);
        pub const RX_AUX_PWRON_OVRD_VAL: Field = Field::new(0x10000000, 28);
        pub const RX_CFG_DCLK_DIV_OVRD_EN: Field = Field::new(0x100, 8);
        pub const RX_CFG_DCLK_DIV_OVRD_VAL: Field = Field::new(0xc0, 6);
        pub const RX_CFG_DLL_FREQ_MODE_OVRD_EN: Field = Field::new(0x400, 10);
        pub const RX_CFG_DLL_FREQ_MODE_OVRD_VAL: Field = Field::new(0x200, 9);
        pub const RX_CFG_PLLCLK_SEL_OVRD_EN: Field = Field::new(0x1000, 12);
        pub const RX_CFG_PLLCLK_SEL_OVRD_VAL: Field = Field::new(0x800, 11);
        pub const RX_CFG_RCLK_DIV_OVRD_EN: Field = Field::new(0x4000, 14);
        pub const RX_CFG_RCLK_DIV_OVRD_VAL: Field = Field::new(0x2000, 13);
        pub const RX_DCLK_EN_OVRD_EN: Field = Field::new(0x10000, 16);
        pub const RX_DCLK_EN_OVRD_VAL: Field = Field::new(0x8000, 15);
        pub const RX_DLL_PWRON_OVRD_EN: Field = Field::new(0x40000, 18);
        pub const RX_DLL_PWRON_OVRD_VAL: Field = Field::new(0x20000, 17);
        pub const RX_FRONTEND_PWRON_OVRD_EN: Field = Field::new(0x100000, 20);
        pub const RX_FRONTEND_PWRON_OVRD_VAL: Field = Field::new(0x80000, 19);
        pub const RX_IDLEDET_PWRON_OVRD_EN: Field = Field::new(0x400000, 22);
        pub const RX_IDLEDET_PWRON_OVRD_VAL: Field = Field::new(0x200000, 21);
    }
    pub mod PB0_RX_GLB_OVRD_REG1 {
        use super::Field;
        pub const RX_ADAPT_TRK_OVRD_EN: Field = Field::new(0x2, 1);
        pub const RX_ADAPT_TRK_OVRD_VAL: Field = Field::new(0x1, 0);
    }
    pub mod PB0_RX_GLB_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const IGNR_ELECIDLEDETEN_CBI_UPDT_L0T3: Field = Field::new(0x10, 4);
        pub const IGNR_ELECIDLEDETEN_CBI_UPDT_L12T15: Field = Field::new(0x80, 7);
        pub const IGNR_ELECIDLEDETEN_CBI_UPDT_L4T7: Field = Field::new(0x20, 5);
        pub const IGNR_ELECIDLEDETEN_CBI_UPDT_L8T11: Field = Field::new(0x40, 6);
        pub const IGNR_ENABLEFOM_CBI_UPDT_L0T3: Field = Field::new(0x1000, 12);
        pub const IGNR_ENABLEFOM_CBI_UPDT_L12T15: Field = Field::new(0x8000, 15);
        pub const IGNR_ENABLEFOM_CBI_UPDT_L4T7: Field = Field::new(0x2000, 13);
        pub const IGNR_ENABLEFOM_CBI_UPDT_L8T11: Field = Field::new(0x4000, 14);
        pub const IGNR_REQUESTFOM_CBI_UPDT_L0T3: Field = Field::new(0x10000, 16);
        pub const IGNR_REQUESTFOM_CBI_UPDT_L12T15: Field = Field::new(0x80000, 19);
        pub const IGNR_REQUESTFOM_CBI_UPDT_L4T7: Field = Field::new(0x20000, 17);
        pub const IGNR_REQUESTFOM_CBI_UPDT_L8T11: Field = Field::new(0x40000, 18);
        pub const IGNR_REQUESTTRK_CBI_UPDT_L0T3: Field = Field::new(0x100, 8);
        pub const IGNR_REQUESTTRK_CBI_UPDT_L12T15: Field = Field::new(0x800, 11);
        pub const IGNR_REQUESTTRK_CBI_UPDT_L4T7: Field = Field::new(0x200, 9);
        pub const IGNR_REQUESTTRK_CBI_UPDT_L8T11: Field = Field::new(0x400, 10);
        pub const IGNR_RESPONSEMODE_CBI_UPDT_L0T3: Field = Field::new(0x100000, 20);
        pub const IGNR_RESPONSEMODE_CBI_UPDT_L12T15: Field = Field::new(0x800000, 23);
        pub const IGNR_RESPONSEMODE_CBI_UPDT_L4T7: Field = Field::new(0x200000, 21);
        pub const IGNR_RESPONSEMODE_CBI_UPDT_L8T11: Field = Field::new(0x400000, 22);
        pub const IGNR_RXPWR_CBI_UPDT_L0T3: Field = Field::new(0x1, 0);
        pub const IGNR_RXPWR_CBI_UPDT_L12T15: Field = Field::new(0x8, 3);
        pub const IGNR_RXPWR_CBI_UPDT_L4T7: Field = Field::new(0x2, 1);
        pub const IGNR_RXPWR_CBI_UPDT_L8T11: Field = Field::new(0x4, 2);
    }
    pub mod PB0_RX_LANE0_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_0: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_0: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_0: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_0: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_0: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE0_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_0: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_0: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_0: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_0: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_0: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_0: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_0: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE10_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_10: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_10: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_10: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_10: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_10: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE10_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_10: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_10: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_10: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_10: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_10: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_10: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_10: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE11_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_11: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_11: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_11: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_11: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_11: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE11_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_11: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_11: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_11: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_11: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_11: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_11: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_11: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE12_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_12: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_12: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_12: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_12: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_12: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE12_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_12: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_12: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_12: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_12: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_12: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_12: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_12: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE13_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_13: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_13: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_13: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_13: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_13: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE13_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_13: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_13: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_13: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_13: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_13: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_13: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_13: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE14_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_14: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_14: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_14: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_14: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_14: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE14_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_14: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_14: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_14: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_14: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_14: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_14: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_14: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE15_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_15: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_15: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_15: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_15: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_15: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE15_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_15: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_15: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_15: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_15: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_15: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_15: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_15: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE1_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_1: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_1: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_1: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_1: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_1: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE1_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_1: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_1: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_1: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_1: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_1: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_1: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_1: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE2_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_2: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_2: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_2: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_2: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_2: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE2_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_2: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_2: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_2: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_2: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_2: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_2: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_2: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE3_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_3: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_3: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_3: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_3: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_3: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE3_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_3: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_3: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_3: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_3: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_3: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_3: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_3: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE4_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_4: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_4: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_4: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_4: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_4: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE4_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_4: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_4: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_4: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_4: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_4: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_4: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_4: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE5_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_5: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_5: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_5: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_5: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_5: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE5_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_5: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_5: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_5: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_5: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_5: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_5: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_5: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE6_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_6: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_6: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_6: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_6: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_6: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE6_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_6: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_6: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_6: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_6: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_6: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_6: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_6: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE7_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_7: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_7: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_7: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_7: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_7: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE7_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_7: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_7: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_7: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_7: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_7: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_7: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_7: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE8_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_8: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_8: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_8: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_8: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_8: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE8_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_8: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_8: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_8: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_8: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_8: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_8: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_8: Field = Field::new(0x7, 0);
    }
    pub mod PB0_RX_LANE9_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_9: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_9: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_9: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_9: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_9: Field = Field::new(0x1000, 12);
    }
    pub mod PB0_RX_LANE9_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_9: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_9: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_9: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_9: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_9: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_9: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_9: Field = Field::new(0x7, 0);
    }
    pub mod PB0_STRAP_GLB_REG0 {
        use super::Field;
        pub const STRAP_CFG_IDLEDET_TH: Field = Field::new(0x60, 5);
        pub const STRAP_DBG_RXDLL_VREG_REF_SEL: Field = Field::new(0x8000, 15);
        pub const STRAP_DBG_RXPI_OFFSET_BYP_VAL: Field = Field::new(0x1e00000, 21);
        pub const STRAP_DBG_RXRDATA_GATING_DISABLE: Field = Field::new(0x100000, 20);
        pub const STRAP_DFT_CALIB_BYPASS: Field = Field::new(0x8, 3);
        pub const STRAP_DFT_RXBSCAN_EN_VAL: Field = Field::new(0x4, 2);
        pub const STRAP_FORCE_LC_PLL_ON: Field = Field::new(0x10, 4);
        pub const STRAP_PLL_CFG_LC_VCO_TUNE: Field = Field::new(0xf0000, 16);
        pub const STRAP_PWRGOOD_OVRD: Field = Field::new(0x4000, 14);
        pub const STRAP_QUICK_SIM_START: Field = Field::new(0x2, 1);
        pub const STRAP_RX_CFG_LEQ_DCATTN_BYP_VAL: Field = Field::new(0xf80, 7);
        pub const STRAP_RX_CFG_OVR_PWRSF: Field = Field::new(0x1000, 12);
        pub const STRAP_RX_TRK_MODE_0_: Field = Field::new(0x2000, 13);
    }
    pub mod PB0_STRAP_GLB_REG1 {
        use super::Field;
        pub const STRAP_RX_ADAPT_RST_MODE: Field = Field::new(0x6, 1);
        pub const STRAP_RX_ADAPT_RST_SUB_ENTRY: Field = Field::new(0x80, 7);
        pub const STRAP_RX_ADAPT_TIME_OUT: Field = Field::new(0x1800, 11);
        pub const STRAP_RX_DLL_RESET_IN_SPDCHG: Field = Field::new(0x400, 10);
        pub const STRAP_RX_EI_FILTER: Field = Field::new(0x60, 5);
        pub const STRAP_RX_L0_ENTRY_MODE: Field = Field::new(0x18, 3);
        pub const STRAP_RX_PS0_RDY_GEN_MODE: Field = Field::new(0x300, 8);
    }
    pub mod PB0_STRAP_GLB_REG2 {
        use super::Field;
        pub const STRAP_BG_SETTLE_TIME: Field = Field::new(0x180, 7);
        pub const STRAP_BPHYC_PLL_RAMP_UP_TIME: Field = Field::new(0x1c, 2);
        pub const STRAP_B_PCB_DIS0: Field = Field::new(0x10000000, 28);
        pub const STRAP_B_PCB_DIS1: Field = Field::new(0x20000000, 29);
        pub const STRAP_B_PCB_DRV_STR: Field = Field::new(0xc0000000, 30);
        pub const STRAP_IMPCAL_SETTLE_TIME: Field = Field::new(0x60, 5);
        pub const STRAP_TX_CMDET_TIME: Field = Field::new(0x600, 9);
        pub const STRAP_TX_STARTUP_TIME: Field = Field::new(0x1800, 11);
    }
    pub mod PB0_STRAP_PIN_REG0 {
        use super::Field;
        pub const STRAP_TX_DEEMPH_EN: Field = Field::new(0x2, 1);
        pub const STRAP_TX_FULL_SWING: Field = Field::new(0x4, 2);
    }
    pub mod PB0_STRAP_PLL_REG0 {
        use super::Field;
        pub const STRAP_PLL_CFG_LC_BW_CNTRL: Field = Field::new(0xe, 1);
        pub const STRAP_PLL_CFG_LC_LF_CNTRL: Field = Field::new(0x1ff0, 4);
        pub const STRAP_PLL_CFG_RO_BW_CNTRL: Field = Field::new(0xff0000, 16);
        pub const STRAP_PLL_CFG_RO_VTOI_BIAS_CNTRL_DIS: Field = Field::new(0x8000, 15);
        pub const STRAP_PLL_STRAP_SEL: Field = Field::new(0x1000000, 24);
        pub const STRAP_TX_RXDET_X1_SSF: Field = Field::new(0x2000, 13);
    }
    pub mod PB0_STRAP_RX_REG0 {
        use super::Field;
        pub const STRAP_BG_CFG_LC_REG_VREF0_SEL: Field = Field::new(0x300, 8);
        pub const STRAP_BG_CFG_LC_REG_VREF1_SEL: Field = Field::new(0xc00, 10);
        pub const STRAP_DBG_RXPI_OFFSET_BYP_EN: Field = Field::new(0x40, 6);
        pub const STRAP_RX_CFG_CDR_TIME: Field = Field::new(0xf000, 12);
        pub const STRAP_RX_CFG_DLL_FLOCK_DISABLE: Field = Field::new(0x20, 5);
        pub const STRAP_RX_CFG_FOM_TIME: Field = Field::new(0xf0000, 16);
        pub const STRAP_RX_CFG_LEQ_DCATTN_BYP_DIS: Field = Field::new(0x80, 7);
        pub const STRAP_RX_CFG_LEQ_TIME: Field = Field::new(0xf00000, 20);
        pub const STRAP_RX_CFG_OC_TIME: Field = Field::new(0xf000000, 24);
        pub const STRAP_RX_CFG_TERM_MODE: Field = Field::new(0x80000000, 31);
        pub const STRAP_RX_CFG_TH_LOOP_GAIN: Field = Field::new(0x1e, 1);
        pub const STRAP_TX_CFG_RPTR_RST_VAL: Field = Field::new(0x70000000, 28);
    }
    pub mod PB0_STRAP_RX_REG1 {
        use super::Field;
        pub const STRAP_BG_CFG_RO_REG_VREF_SEL: Field = Field::new(0x60, 5);
        pub const STRAP_RX_CFG_ADAPT_MODE: Field = Field::new(0x1ff8000, 15);
        pub const STRAP_RX_CFG_CDR_PH_GAIN: Field = Field::new(0x7800, 11);
        pub const STRAP_RX_CFG_CDR_PI_STPSZ: Field = Field::new(0x2, 1);
        pub const STRAP_RX_CFG_DFE_TIME: Field = Field::new(0x1e000000, 25);
        pub const STRAP_RX_CFG_LEQ_LOOP_GAIN: Field = Field::new(0x60000000, 29);
        pub const STRAP_RX_CFG_LEQ_POLE_BYP_DIS: Field = Field::new(0x80, 7);
        pub const STRAP_RX_CFG_LEQ_POLE_BYP_VAL: Field = Field::new(0x700, 8);
        pub const STRAP_RX_CFG_LEQ_SHUNT_DIS: Field = Field::new(0x80000000, 31);
        pub const STRAP_TX_DEEMPH_PRSHT_STNG: Field = Field::new(0x1c, 2);
    }
    pub mod PB0_STRAP_TX_REG0 {
        use super::Field;
        pub const STRAP_RX_TRK_MODE_1_: Field = Field::new(0x20000000, 29);
        pub const STRAP_TX_CFG_DRV0_EN: Field = Field::new(0x1e, 1);
        pub const STRAP_TX_CFG_DRV0_TAP_SEL: Field = Field::new(0x1e0, 5);
        pub const STRAP_TX_CFG_DRV1_EN: Field = Field::new(0x3e00, 9);
        pub const STRAP_TX_CFG_DRV1_TAP_SEL: Field = Field::new(0x7c000, 14);
        pub const STRAP_TX_CFG_DRV2_EN: Field = Field::new(0x780000, 19);
        pub const STRAP_TX_CFG_DRV2_TAP_SEL: Field = Field::new(0x7800000, 23);
        pub const STRAP_TX_CFG_DRVX_EN: Field = Field::new(0x8000000, 27);
        pub const STRAP_TX_CFG_DRVX_TAP_SEL: Field = Field::new(0x10000000, 28);
        pub const STRAP_TX_CFG_SWING_BOOST_EN: Field = Field::new(0x40000000, 30);
    }
    pub mod PB0_TX_GLB_COEFF_ACCEPT_TABLE_REG0 {
        use super::Field;
        pub const ACCEPT_ENTRY_0: Field = Field::new(0x1, 0);
        pub const ACCEPT_ENTRY_1: Field = Field::new(0x2, 1);
        pub const ACCEPT_ENTRY_10: Field = Field::new(0x400, 10);
        pub const ACCEPT_ENTRY_11: Field = Field::new(0x800, 11);
        pub const ACCEPT_ENTRY_12: Field = Field::new(0x1000, 12);
        pub const ACCEPT_ENTRY_13: Field = Field::new(0x2000, 13);
        pub const ACCEPT_ENTRY_14: Field = Field::new(0x4000, 14);
        pub const ACCEPT_ENTRY_15: Field = Field::new(0x8000, 15);
        pub const ACCEPT_ENTRY_16: Field = Field::new(0x10000, 16);
        pub const ACCEPT_ENTRY_17: Field = Field::new(0x20000, 17);
        pub const ACCEPT_ENTRY_18: Field = Field::new(0x40000, 18);
        pub const ACCEPT_ENTRY_19: Field = Field::new(0x80000, 19);
        pub const ACCEPT_ENTRY_2: Field = Field::new(0x4, 2);
        pub const ACCEPT_ENTRY_20: Field = Field::new(0x100000, 20);
        pub const ACCEPT_ENTRY_21: Field = Field::new(0x200000, 21);
        pub const ACCEPT_ENTRY_22: Field = Field::new(0x400000, 22);
        pub const ACCEPT_ENTRY_23: Field = Field::new(0x800000, 23);
        pub const ACCEPT_ENTRY_24: Field = Field::new(0x1000000, 24);
        pub const ACCEPT_ENTRY_25: Field = Field::new(0x2000000, 25);
        pub const ACCEPT_ENTRY_26: Field = Field::new(0x4000000, 26);
        pub const ACCEPT_ENTRY_27: Field = Field::new(0x8000000, 27);
        pub const ACCEPT_ENTRY_28: Field = Field::new(0x10000000, 28);
        pub const ACCEPT_ENTRY_29: Field = Field::new(0x20000000, 29);
        pub const ACCEPT_ENTRY_3: Field = Field::new(0x8, 3);
        pub const ACCEPT_ENTRY_30: Field = Field::new(0x40000000, 30);
        pub const ACCEPT_ENTRY_31: Field = Field::new(0x80000000, 31);
        pub const ACCEPT_ENTRY_4: Field = Field::new(0x10, 4);
        pub const ACCEPT_ENTRY_5: Field = Field::new(0x20, 5);
        pub const ACCEPT_ENTRY_6: Field = Field::new(0x40, 6);
        pub const ACCEPT_ENTRY_7: Field = Field::new(0x80, 7);
        pub const ACCEPT_ENTRY_8: Field = Field::new(0x100, 8);
        pub const ACCEPT_ENTRY_9: Field = Field::new(0x200, 9);
    }
    pub mod PB0_TX_GLB_COEFF_ACCEPT_TABLE_REG1 {
        use super::Field;
        pub const ACCEPT_ENTRY_32: Field = Field::new(0x1, 0);
        pub const ACCEPT_ENTRY_33: Field = Field::new(0x2, 1);
        pub const ACCEPT_ENTRY_34: Field = Field::new(0x4, 2);
        pub const ACCEPT_ENTRY_35: Field = Field::new(0x8, 3);
        pub const ACCEPT_ENTRY_36: Field = Field::new(0x10, 4);
        pub const ACCEPT_ENTRY_37: Field = Field::new(0x20, 5);
        pub const ACCEPT_ENTRY_38: Field = Field::new(0x40, 6);
        pub const ACCEPT_ENTRY_39: Field = Field::new(0x80, 7);
        pub const ACCEPT_ENTRY_40: Field = Field::new(0x100, 8);
        pub const ACCEPT_ENTRY_41: Field = Field::new(0x200, 9);
        pub const ACCEPT_ENTRY_42: Field = Field::new(0x400, 10);
        pub const ACCEPT_ENTRY_43: Field = Field::new(0x800, 11);
        pub const ACCEPT_ENTRY_44: Field = Field::new(0x1000, 12);
        pub const ACCEPT_ENTRY_45: Field = Field::new(0x2000, 13);
        pub const ACCEPT_ENTRY_46: Field = Field::new(0x4000, 14);
        pub const ACCEPT_ENTRY_47: Field = Field::new(0x8000, 15);
        pub const ACCEPT_ENTRY_48: Field = Field::new(0x10000, 16);
        pub const ACCEPT_ENTRY_49: Field = Field::new(0x20000, 17);
        pub const ACCEPT_ENTRY_50: Field = Field::new(0x40000, 18);
        pub const ACCEPT_ENTRY_51: Field = Field::new(0x80000, 19);
        pub const ACCEPT_ENTRY_52: Field = Field::new(0x100000, 20);
        pub const ACCEPT_ENTRY_53: Field = Field::new(0x200000, 21);
        pub const ACCEPT_ENTRY_54: Field = Field::new(0x400000, 22);
        pub const ACCEPT_ENTRY_55: Field = Field::new(0x800000, 23);
        pub const ACCEPT_ENTRY_56: Field = Field::new(0x1000000, 24);
        pub const ACCEPT_ENTRY_57: Field = Field::new(0x2000000, 25);
        pub const ACCEPT_ENTRY_58: Field = Field::new(0x4000000, 26);
        pub const ACCEPT_ENTRY_59: Field = Field::new(0x8000000, 27);
        pub const ACCEPT_ENTRY_60: Field = Field::new(0x10000000, 28);
        pub const ACCEPT_ENTRY_61: Field = Field::new(0x20000000, 29);
        pub const ACCEPT_ENTRY_62: Field = Field::new(0x40000000, 30);
        pub const ACCEPT_ENTRY_63: Field = Field::new(0x80000000, 31);
    }
    pub mod PB0_TX_GLB_COEFF_ACCEPT_TABLE_REG2 {
        use super::Field;
        pub const ACCEPT_ENTRY_64: Field = Field::new(0x1, 0);
        pub const ACCEPT_ENTRY_65: Field = Field::new(0x2, 1);
        pub const ACCEPT_ENTRY_66: Field = Field::new(0x4, 2);
        pub const ACCEPT_ENTRY_67: Field = Field::new(0x8, 3);
        pub const ACCEPT_ENTRY_68: Field = Field::new(0x10, 4);
        pub const ACCEPT_ENTRY_69: Field = Field::new(0x20, 5);
        pub const ACCEPT_ENTRY_70: Field = Field::new(0x40, 6);
        pub const ACCEPT_ENTRY_71: Field = Field::new(0x80, 7);
        pub const ACCEPT_ENTRY_72: Field = Field::new(0x100, 8);
        pub const ACCEPT_ENTRY_73: Field = Field::new(0x200, 9);
        pub const ACCEPT_ENTRY_74: Field = Field::new(0x400, 10);
        pub const ACCEPT_ENTRY_75: Field = Field::new(0x800, 11);
        pub const ACCEPT_ENTRY_76: Field = Field::new(0x1000, 12);
        pub const ACCEPT_ENTRY_77: Field = Field::new(0x2000, 13);
        pub const ACCEPT_ENTRY_78: Field = Field::new(0x4000, 14);
        pub const ACCEPT_ENTRY_79: Field = Field::new(0x8000, 15);
        pub const ACCEPT_ENTRY_80: Field = Field::new(0x10000, 16);
        pub const ACCEPT_ENTRY_81: Field = Field::new(0x20000, 17);
        pub const ACCEPT_ENTRY_82: Field = Field::new(0x40000, 18);
        pub const ACCEPT_ENTRY_83: Field = Field::new(0x80000, 19);
        pub const ACCEPT_ENTRY_84: Field = Field::new(0x100000, 20);
        pub const ACCEPT_ENTRY_85: Field = Field::new(0x200000, 21);
        pub const ACCEPT_ENTRY_86: Field = Field::new(0x400000, 22);
        pub const ACCEPT_ENTRY_87: Field = Field::new(0x800000, 23);
        pub const ACCEPT_ENTRY_88: Field = Field::new(0x1000000, 24);
        pub const ACCEPT_ENTRY_89: Field = Field::new(0x2000000, 25);
        pub const ACCEPT_ENTRY_90: Field = Field::new(0x4000000, 26);
        pub const ACCEPT_ENTRY_91: Field = Field::new(0x8000000, 27);
        pub const ACCEPT_ENTRY_92: Field = Field::new(0x10000000, 28);
        pub const ACCEPT_ENTRY_93: Field = Field::new(0x20000000, 29);
        pub const ACCEPT_ENTRY_94: Field = Field::new(0x40000000, 30);
        pub const ACCEPT_ENTRY_95: Field = Field::new(0x80000000, 31);
    }
    pub mod PB0_TX_GLB_COEFF_ACCEPT_TABLE_REG3 {
        use super::Field;
        pub const ACCEPT_ENTRY_100: Field = Field::new(0x10, 4);
        pub const ACCEPT_ENTRY_101: Field = Field::new(0x20, 5);
        pub const ACCEPT_ENTRY_102: Field = Field::new(0x40, 6);
        pub const ACCEPT_ENTRY_103: Field = Field::new(0x80, 7);
        pub const ACCEPT_ENTRY_104: Field = Field::new(0x100, 8);
        pub const ACCEPT_ENTRY_105: Field = Field::new(0x200, 9);
        pub const ACCEPT_ENTRY_106: Field = Field::new(0x400, 10);
        pub const ACCEPT_ENTRY_107: Field = Field::new(0x800, 11);
        pub const ACCEPT_ENTRY_108: Field = Field::new(0x1000, 12);
        pub const ACCEPT_ENTRY_109: Field = Field::new(0x2000, 13);
        pub const ACCEPT_ENTRY_96: Field = Field::new(0x1, 0);
        pub const ACCEPT_ENTRY_97: Field = Field::new(0x2, 1);
        pub const ACCEPT_ENTRY_98: Field = Field::new(0x4, 2);
        pub const ACCEPT_ENTRY_99: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_GLB_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_RPTR_RST_VAL_GEN1: Field = Field::new(0x700, 8);
        pub const TX_CFG_RPTR_RST_VAL_GEN2: Field = Field::new(0x3800, 11);
        pub const TX_CFG_RPTR_RST_VAL_GEN3: Field = Field::new(0x1c000, 14);
        pub const TX_COEFF_ROUND_DIR_VER: Field = Field::new(0x400000, 22);
        pub const TX_COEFF_ROUND_EN: Field = Field::new(0x200000, 21);
        pub const TX_DATA_CLK_GATING: Field = Field::new(0x80000, 19);
        pub const TX_DCLK_EN_LSX_ALWAYS_ON: Field = Field::new(0x800000, 23);
        pub const TX_DRV_DATA_ASRT_DLY_VAL: Field = Field::new(0x7, 0);
        pub const TX_DRV_DATA_DSRT_DLY_VAL: Field = Field::new(0x38, 3);
        pub const TX_FRONTEND_PWRON_IN_PS4: Field = Field::new(0x1000000, 24);
        pub const TX_PRESET_TABLE_BYPASS: Field = Field::new(0x100000, 20);
        pub const TX_STAGGER_CTRL: Field = Field::new(0x60000, 17);
    }
    pub mod PB0_TX_GLB_LANE_SKEW_CTRL {
        use super::Field;
        pub const TX_CFG_GROUPX16_EN_L0T15: Field = Field::new(0x40000000, 30);
        pub const TX_CFG_GROUPX1_EN_0: Field = Field::new(0x1, 0);
        pub const TX_CFG_GROUPX1_EN_1: Field = Field::new(0x2, 1);
        pub const TX_CFG_GROUPX1_EN_10: Field = Field::new(0x400, 10);
        pub const TX_CFG_GROUPX1_EN_11: Field = Field::new(0x800, 11);
        pub const TX_CFG_GROUPX1_EN_12: Field = Field::new(0x1000, 12);
        pub const TX_CFG_GROUPX1_EN_13: Field = Field::new(0x2000, 13);
        pub const TX_CFG_GROUPX1_EN_14: Field = Field::new(0x4000, 14);
        pub const TX_CFG_GROUPX1_EN_15: Field = Field::new(0x8000, 15);
        pub const TX_CFG_GROUPX1_EN_2: Field = Field::new(0x4, 2);
        pub const TX_CFG_GROUPX1_EN_3: Field = Field::new(0x8, 3);
        pub const TX_CFG_GROUPX1_EN_4: Field = Field::new(0x10, 4);
        pub const TX_CFG_GROUPX1_EN_5: Field = Field::new(0x20, 5);
        pub const TX_CFG_GROUPX1_EN_6: Field = Field::new(0x40, 6);
        pub const TX_CFG_GROUPX1_EN_7: Field = Field::new(0x80, 7);
        pub const TX_CFG_GROUPX1_EN_8: Field = Field::new(0x100, 8);
        pub const TX_CFG_GROUPX1_EN_9: Field = Field::new(0x200, 9);
        pub const TX_CFG_GROUPX2_EN_L0T1: Field = Field::new(0x10000, 16);
        pub const TX_CFG_GROUPX2_EN_L10T11: Field = Field::new(0x200000, 21);
        pub const TX_CFG_GROUPX2_EN_L12T13: Field = Field::new(0x400000, 22);
        pub const TX_CFG_GROUPX2_EN_L14T15: Field = Field::new(0x800000, 23);
        pub const TX_CFG_GROUPX2_EN_L2T3: Field = Field::new(0x20000, 17);
        pub const TX_CFG_GROUPX2_EN_L4T5: Field = Field::new(0x40000, 18);
        pub const TX_CFG_GROUPX2_EN_L6T7: Field = Field::new(0x80000, 19);
        pub const TX_CFG_GROUPX2_EN_L8T9: Field = Field::new(0x100000, 20);
        pub const TX_CFG_GROUPX4_EN_L0T3: Field = Field::new(0x1000000, 24);
        pub const TX_CFG_GROUPX4_EN_L12T15: Field = Field::new(0x8000000, 27);
        pub const TX_CFG_GROUPX4_EN_L4T7: Field = Field::new(0x2000000, 25);
        pub const TX_CFG_GROUPX4_EN_L8T11: Field = Field::new(0x4000000, 26);
        pub const TX_CFG_GROUPX8_EN_L0T7: Field = Field::new(0x10000000, 28);
        pub const TX_CFG_GROUPX8_EN_L8T15: Field = Field::new(0x20000000, 29);
    }
    pub mod PB0_TX_GLB_OVRD_REG0 {
        use super::Field;
        pub const TX_CFG_DCLK_DIV_OVRD_EN: Field = Field::new(0x8, 3);
        pub const TX_CFG_DCLK_DIV_OVRD_VAL: Field = Field::new(0x7, 0);
        pub const TX_CFG_DRV0_EN_GEN1_OVRD_VAL: Field = Field::new(0xf0, 4);
        pub const TX_CFG_DRV0_EN_OVRD_EN: Field = Field::new(0x100, 8);
        pub const TX_CFG_DRV0_TAP_SEL_GEN1_OVRD_VAL: Field = Field::new(0x1e00, 9);
        pub const TX_CFG_DRV0_TAP_SEL_OVRD_EN: Field = Field::new(0x2000, 13);
        pub const TX_CFG_DRV1_EN_GEN1_OVRD_VAL: Field = Field::new(0x7c000, 14);
        pub const TX_CFG_DRV1_EN_OVRD_EN: Field = Field::new(0x80000, 19);
        pub const TX_CFG_DRV1_TAP_SEL_GEN1_OVRD_VAL: Field = Field::new(0x1f00000, 20);
        pub const TX_CFG_DRV1_TAP_SEL_OVRD_EN: Field = Field::new(0x2000000, 25);
        pub const TX_CFG_DRV2_EN_GEN1_OVRD_VAL: Field = Field::new(0x3c000000, 26);
        pub const TX_CFG_DRV2_EN_OVRD_EN: Field = Field::new(0x40000000, 30);
    }
    pub mod PB0_TX_GLB_OVRD_REG1 {
        use super::Field;
        pub const TX_CFG_DRV2_TAP_SEL_GEN1_OVRD_VAL: Field = Field::new(0xf, 0);
        pub const TX_CFG_DRV2_TAP_SEL_OVRD_EN: Field = Field::new(0x10, 4);
        pub const TX_CFG_DRVX_EN_GEN1_OVRD_VAL: Field = Field::new(0x20, 5);
        pub const TX_CFG_DRVX_EN_OVRD_EN: Field = Field::new(0x40, 6);
        pub const TX_CFG_DRVX_TAP_SEL_GEN1_OVRD_VAL: Field = Field::new(0x80, 7);
        pub const TX_CFG_DRVX_TAP_SEL_OVRD_EN: Field = Field::new(0x100, 8);
        pub const TX_CFG_PLLCLK_SEL_OVRD_EN: Field = Field::new(0x400, 10);
        pub const TX_CFG_PLLCLK_SEL_OVRD_VAL: Field = Field::new(0x200, 9);
        pub const TX_CFG_TCLK_DIV_OVRD_EN: Field = Field::new(0x1000, 12);
        pub const TX_CFG_TCLK_DIV_OVRD_VAL: Field = Field::new(0x800, 11);
        pub const TX_CMDET_EN_OVRD_EN: Field = Field::new(0x4000, 14);
        pub const TX_CMDET_EN_OVRD_VAL: Field = Field::new(0x2000, 13);
        pub const TX_DATA_IN_OVRD_EN: Field = Field::new(0x2000000, 25);
        pub const TX_DATA_IN_OVRD_VAL: Field = Field::new(0x1ff8000, 15);
        pub const TX_RPTR_RSTN_OVRD_EN: Field = Field::new(0x8000000, 27);
        pub const TX_RPTR_RSTN_OVRD_VAL: Field = Field::new(0x4000000, 26);
        pub const TX_RXDET_EN_OVRD_EN: Field = Field::new(0x20000000, 29);
        pub const TX_RXDET_EN_OVRD_VAL: Field = Field::new(0x10000000, 28);
        pub const TX_WPTR_RSTN_OVRD_EN: Field = Field::new(0x80000000, 31);
        pub const TX_WPTR_RSTN_OVRD_VAL: Field = Field::new(0x40000000, 30);
    }
    pub mod PB0_TX_GLB_OVRD_REG2 {
        use super::Field;
        pub const TX_CFG_DRV0_EN_GEN2_OVRD_VAL: Field = Field::new(0xf000, 12);
        pub const TX_CFG_DRV0_TAP_SEL_GEN2_OVRD_VAL: Field = Field::new(0xf0000, 16);
        pub const TX_CFG_DRV1_EN_GEN2_OVRD_VAL: Field = Field::new(0x1f00000, 20);
        pub const TX_CFG_DRV1_TAP_SEL_GEN2_OVRD_VAL: Field = Field::new(0x3e000000, 25);
        pub const TX_CFG_GROUPX16_EN_OVRD_EN: Field = Field::new(0x800, 11);
        pub const TX_CFG_GROUPX16_EN_OVRD_VAL: Field = Field::new(0x400, 10);
        pub const TX_CFG_GROUPX1_EN_OVRD_EN: Field = Field::new(0x8, 3);
        pub const TX_CFG_GROUPX1_EN_OVRD_VAL: Field = Field::new(0x4, 2);
        pub const TX_CFG_GROUPX2_EN_OVRD_EN: Field = Field::new(0x20, 5);
        pub const TX_CFG_GROUPX2_EN_OVRD_VAL: Field = Field::new(0x10, 4);
        pub const TX_CFG_GROUPX4_EN_OVRD_EN: Field = Field::new(0x80, 7);
        pub const TX_CFG_GROUPX4_EN_OVRD_VAL: Field = Field::new(0x40, 6);
        pub const TX_CFG_GROUPX8_EN_OVRD_EN: Field = Field::new(0x200, 9);
        pub const TX_CFG_GROUPX8_EN_OVRD_VAL: Field = Field::new(0x100, 8);
        pub const TX_WRITE_EN_OVRD_EN: Field = Field::new(0x2, 1);
        pub const TX_WRITE_EN_OVRD_VAL: Field = Field::new(0x1, 0);
    }
    pub mod PB0_TX_GLB_OVRD_REG3 {
        use super::Field;
        pub const TX_CFG_DRV0_EN_GEN3_OVRD_VAL: Field = Field::new(0x3c00, 10);
        pub const TX_CFG_DRV0_TAP_SEL_GEN3_OVRD_VAL: Field = Field::new(0x3c000, 14);
        pub const TX_CFG_DRV1_EN_GEN3_OVRD_VAL: Field = Field::new(0x7c0000, 18);
        pub const TX_CFG_DRV1_TAP_SEL_GEN3_OVRD_VAL: Field = Field::new(0xf800000, 23);
        pub const TX_CFG_DRV2_EN_GEN2_OVRD_VAL: Field = Field::new(0xf, 0);
        pub const TX_CFG_DRV2_EN_GEN3_OVRD_VAL: Field = Field::new(0xf0000000, 28);
        pub const TX_CFG_DRV2_TAP_SEL_GEN2_OVRD_VAL: Field = Field::new(0xf0, 4);
        pub const TX_CFG_DRVX_EN_GEN2_OVRD_VAL: Field = Field::new(0x100, 8);
        pub const TX_CFG_DRVX_TAP_SEL_GEN2_OVRD_VAL: Field = Field::new(0x200, 9);
    }
    pub mod PB0_TX_GLB_OVRD_REG4 {
        use super::Field;
        pub const TX_CFG_DRV2_TAP_SEL_GEN3_OVRD_VAL: Field = Field::new(0xf, 0);
        pub const TX_CFG_DRVX_EN_GEN3_OVRD_VAL: Field = Field::new(0x10, 4);
        pub const TX_CFG_DRVX_TAP_SEL_GEN3_OVRD_VAL: Field = Field::new(0x20, 5);
    }
    pub mod PB0_TX_GLB_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const IGNR_COEFFICIENTID_CBI_UPDT_L0T3: Field = Field::new(0x100, 8);
        pub const IGNR_COEFFICIENTID_CBI_UPDT_L12T15: Field = Field::new(0x800, 11);
        pub const IGNR_COEFFICIENTID_CBI_UPDT_L4T7: Field = Field::new(0x200, 9);
        pub const IGNR_COEFFICIENTID_CBI_UPDT_L8T11: Field = Field::new(0x400, 10);
        pub const IGNR_COEFFICIENT_CBI_UPDT_L0T3: Field = Field::new(0x1000, 12);
        pub const IGNR_COEFFICIENT_CBI_UPDT_L12T15: Field = Field::new(0x8000, 15);
        pub const IGNR_COEFFICIENT_CBI_UPDT_L4T7: Field = Field::new(0x2000, 13);
        pub const IGNR_COEFFICIENT_CBI_UPDT_L8T11: Field = Field::new(0x4000, 14);
        pub const IGNR_TXPWR_CBI_UPDT_L0T3: Field = Field::new(0x1, 0);
        pub const IGNR_TXPWR_CBI_UPDT_L12T15: Field = Field::new(0x8, 3);
        pub const IGNR_TXPWR_CBI_UPDT_L4T7: Field = Field::new(0x2, 1);
        pub const IGNR_TXPWR_CBI_UPDT_L8T11: Field = Field::new(0x4, 2);
    }
    pub mod PB0_TX_LANE0_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_0: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_0: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_0: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_0: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE0_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_0: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_0: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_0: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_0: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_0: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_0: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_0: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_0: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE0_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_0: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_0: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_0: Field = Field::new(0x80, 7);
        pub const TXMARG_0: Field = Field::new(0x70, 4);
        pub const TXPWR_0: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE10_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_10: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_10: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_10: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_10: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE10_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_10: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_10: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_10: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_10: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_10: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_10: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_10: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_10: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE10_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_10: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_10: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_10: Field = Field::new(0x80, 7);
        pub const TXMARG_10: Field = Field::new(0x70, 4);
        pub const TXPWR_10: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE11_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_11: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_11: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_11: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_11: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE11_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_11: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_11: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_11: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_11: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_11: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_11: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_11: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_11: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE11_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_11: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_11: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_11: Field = Field::new(0x80, 7);
        pub const TXMARG_11: Field = Field::new(0x70, 4);
        pub const TXPWR_11: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE12_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_12: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_12: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_12: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_12: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE12_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_12: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_12: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_12: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_12: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_12: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_12: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_12: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_12: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE12_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_12: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_12: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_12: Field = Field::new(0x80, 7);
        pub const TXMARG_12: Field = Field::new(0x70, 4);
        pub const TXPWR_12: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE13_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_13: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_13: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_13: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_13: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE13_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_13: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_13: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_13: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_13: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_13: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_13: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_13: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_13: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE13_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_13: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_13: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_13: Field = Field::new(0x80, 7);
        pub const TXMARG_13: Field = Field::new(0x70, 4);
        pub const TXPWR_13: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE14_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_14: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_14: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_14: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_14: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE14_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_14: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_14: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_14: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_14: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_14: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_14: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_14: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_14: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE14_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_14: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_14: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_14: Field = Field::new(0x80, 7);
        pub const TXMARG_14: Field = Field::new(0x70, 4);
        pub const TXPWR_14: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE15_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_15: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_15: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_15: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_15: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE15_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_15: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_15: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_15: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_15: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_15: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_15: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_15: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_15: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE15_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_15: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_15: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_15: Field = Field::new(0x80, 7);
        pub const TXMARG_15: Field = Field::new(0x70, 4);
        pub const TXPWR_15: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE1_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_1: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_1: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_1: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_1: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE1_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_1: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_1: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_1: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_1: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_1: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_1: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_1: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_1: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE1_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_1: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_1: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_1: Field = Field::new(0x80, 7);
        pub const TXMARG_1: Field = Field::new(0x70, 4);
        pub const TXPWR_1: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE2_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_2: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_2: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_2: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_2: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE2_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_2: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_2: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_2: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_2: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_2: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_2: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_2: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_2: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE2_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_2: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_2: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_2: Field = Field::new(0x80, 7);
        pub const TXMARG_2: Field = Field::new(0x70, 4);
        pub const TXPWR_2: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE3_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_3: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_3: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_3: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_3: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE3_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_3: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_3: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_3: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_3: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_3: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_3: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_3: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_3: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE3_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_3: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_3: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_3: Field = Field::new(0x80, 7);
        pub const TXMARG_3: Field = Field::new(0x70, 4);
        pub const TXPWR_3: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE4_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_4: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_4: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_4: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_4: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE4_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_4: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_4: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_4: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_4: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_4: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_4: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_4: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_4: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE4_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_4: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_4: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_4: Field = Field::new(0x80, 7);
        pub const TXMARG_4: Field = Field::new(0x70, 4);
        pub const TXPWR_4: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE5_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_5: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_5: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_5: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_5: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE5_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_5: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_5: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_5: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_5: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_5: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_5: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_5: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_5: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE5_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_5: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_5: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_5: Field = Field::new(0x80, 7);
        pub const TXMARG_5: Field = Field::new(0x70, 4);
        pub const TXPWR_5: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE6_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_6: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_6: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_6: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_6: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE6_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_6: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_6: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_6: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_6: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_6: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_6: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_6: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_6: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE6_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_6: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_6: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_6: Field = Field::new(0x80, 7);
        pub const TXMARG_6: Field = Field::new(0x70, 4);
        pub const TXPWR_6: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE7_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_7: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_7: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_7: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_7: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE7_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_7: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_7: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_7: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_7: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_7: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_7: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_7: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_7: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE7_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_7: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_7: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_7: Field = Field::new(0x80, 7);
        pub const TXMARG_7: Field = Field::new(0x70, 4);
        pub const TXPWR_7: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE8_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_8: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_8: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_8: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_8: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE8_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_8: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_8: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_8: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_8: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_8: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_8: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_8: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_8: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE8_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_8: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_8: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_8: Field = Field::new(0x80, 7);
        pub const TXMARG_8: Field = Field::new(0x70, 4);
        pub const TXPWR_8: Field = Field::new(0x7, 0);
    }
    pub mod PB0_TX_LANE9_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_9: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_9: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_9: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_9: Field = Field::new(0x8, 3);
    }
    pub mod PB0_TX_LANE9_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_9: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_9: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_9: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_9: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_9: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_9: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_9: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_9: Field = Field::new(0x40, 6);
    }
    pub mod PB0_TX_LANE9_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_9: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_9: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_9: Field = Field::new(0x80, 7);
        pub const TXMARG_9: Field = Field::new(0x70, 4);
        pub const TXPWR_9: Field = Field::new(0x7, 0);
    }
    pub mod PB1_DFT_DEBUG_CTRL_REG0 {
        use super::Field;
        pub const DFT_PHY_DEBUG_EN: Field = Field::new(0x1, 0);
        pub const DFT_PHY_DEBUG_MODE: Field = Field::new(0x3e, 1);
    }
    pub mod PB1_DFT_JIT_INJ_REG0 {
        use super::Field;
        pub const DFT_CLK_PER_STEP: Field = Field::new(0xf00, 8);
        pub const DFT_DECR_SWP_EN: Field = Field::new(0x800000, 23);
        pub const DFT_DISABLE_ERR: Field = Field::new(0x80, 7);
        pub const DFT_EN_RECOVERY: Field = Field::new(0x200000, 21);
        pub const DFT_INCR_SWP_EN: Field = Field::new(0x400000, 22);
        pub const DFT_MODE_CDR_EN: Field = Field::new(0x100000, 20);
        pub const DFT_NUM_STEPS: Field = Field::new(0x3f, 0);
        pub const DFT_RECOVERY_TIME: Field = Field::new(0xff000000, 24);
    }
    pub mod PB1_DFT_JIT_INJ_REG1 {
        use super::Field;
        pub const DFT_BLOCK_EN: Field = Field::new(0x10000, 16);
        pub const DFT_BYPASS_EN: Field = Field::new(0x100, 8);
        pub const DFT_BYPASS_VALUE: Field = Field::new(0xff, 0);
        pub const DFT_CHECK_TIME: Field = Field::new(0xf00000, 20);
        pub const DFT_NUM_OF_TESTS: Field = Field::new(0xe0000, 17);
    }
    pub mod PB1_DFT_JIT_INJ_REG2 {
        use super::Field;
        pub const DFT_LANE_EN: Field = Field::new(0xffff, 0);
    }
    pub mod PB1_DFT_JIT_INJ_STAT_REG0 {
        use super::Field;
        pub const DFT_STAT_DECR: Field = Field::new(0xff, 0);
        pub const DFT_STAT_FINISHED: Field = Field::new(0x10000, 16);
        pub const DFT_STAT_INCR: Field = Field::new(0xff00, 8);
    }
    pub mod PB1_GLB_CTRL_REG0 {
        use super::Field;
        pub const BACKUP: Field = Field::new(0xffff, 0);
        pub const CFG_IDLEDET_TH: Field = Field::new(0x30000, 16);
        pub const DBG_RX2TXBYP_SEL: Field = Field::new(0x700000, 20);
        pub const DBG_RXFEBYP_EN: Field = Field::new(0x800000, 23);
        pub const DBG_RXPRBS_CLR: Field = Field::new(0x1000000, 24);
        pub const DBG_RXTOGGLE_EN: Field = Field::new(0x2000000, 25);
        pub const DBG_TX2RXLBACK_EN: Field = Field::new(0x4000000, 26);
        pub const TXCFG_CMGOOD_RANGE: Field = Field::new(0xc0000000, 30);
    }
    pub mod PB1_GLB_CTRL_REG1 {
        use super::Field;
        pub const PLL_CFG_DISPCLK_DIV: Field = Field::new(0x80000000, 31);
        pub const RXDBG_CDR_FR_BYP_EN: Field = Field::new(0x1, 0);
        pub const RXDBG_CDR_FR_BYP_VAL: Field = Field::new(0x7e, 1);
        pub const RXDBG_CDR_PH_BYP_EN: Field = Field::new(0x80, 7);
        pub const RXDBG_CDR_PH_BYP_VAL: Field = Field::new(0x3f00, 8);
        pub const RXDBG_D0TH_BYP_EN: Field = Field::new(0x4000, 14);
        pub const RXDBG_D0TH_BYP_VAL: Field = Field::new(0x3f8000, 15);
        pub const RXDBG_D1TH_BYP_EN: Field = Field::new(0x400000, 22);
        pub const RXDBG_D1TH_BYP_VAL: Field = Field::new(0x3f800000, 23);
        pub const TST_LOSPDTST_EN: Field = Field::new(0x40000000, 30);
    }
    pub mod PB1_GLB_CTRL_REG2 {
        use super::Field;
        pub const RXDBG_D2TH_BYP_EN: Field = Field::new(0x1, 0);
        pub const RXDBG_D2TH_BYP_VAL: Field = Field::new(0xfe, 1);
        pub const RXDBG_D3TH_BYP_EN: Field = Field::new(0x100, 8);
        pub const RXDBG_D3TH_BYP_VAL: Field = Field::new(0xfe00, 9);
        pub const RXDBG_DXTH_BYP_EN: Field = Field::new(0x10000, 16);
        pub const RXDBG_DXTH_BYP_VAL: Field = Field::new(0xfe0000, 17);
        pub const RXDBG_ETH_BYP_EN: Field = Field::new(0x1000000, 24);
        pub const RXDBG_ETH_BYP_VAL: Field = Field::new(0xfe000000, 25);
    }
    pub mod PB1_GLB_CTRL_REG3 {
        use super::Field;
        pub const BG_CFG_LC_REG_VREF0_SEL: Field = Field::new(0x60, 5);
        pub const BG_CFG_LC_REG_VREF1_SEL: Field = Field::new(0x180, 7);
        pub const BG_CFG_RO_REG_VREF_SEL: Field = Field::new(0x600, 9);
        pub const BG_DBG_ANALOG_SEL: Field = Field::new(0x1c000, 14);
        pub const BG_DBG_IREFBYP_EN: Field = Field::new(0x1000, 12);
        pub const BG_DBG_VREFBYP_EN: Field = Field::new(0x800, 11);
        pub const DBG_DLL_CLK_SEL: Field = Field::new(0x1c0000, 18);
        pub const DBG_RXLEQ_DCATTN_BYP_OVR_DISABLE: Field = Field::new(0x80000000, 31);
        pub const DBG_RXPI_OFFSET_BYP_EN: Field = Field::new(0x400000, 22);
        pub const DBG_RXPI_OFFSET_BYP_VAL: Field = Field::new(0x7800000, 23);
        pub const DBG_RXSWAPDX_BYP_EN: Field = Field::new(0x8000000, 27);
        pub const DBG_RXSWAPDX_BYP_VAL: Field = Field::new(0x70000000, 28);
        pub const PLL_DISPCLK_CMOS_SEL: Field = Field::new(0x200000, 21);
        pub const RXDBG_SEL: Field = Field::new(0x1f, 0);
    }
    pub mod PB1_GLB_CTRL_REG4 {
        use super::Field;
        pub const DBG_RXAPU_EXEC: Field = Field::new(0x3c00000, 22);
        pub const DBG_RXAPU_INST: Field = Field::new(0xffff, 0);
        pub const DBG_RXDFEMUX_BYP_EN: Field = Field::new(0x40000, 18);
        pub const DBG_RXDFEMUX_BYP_VAL: Field = Field::new(0x30000, 16);
        pub const DBG_RXDLL_VREG_REF_SEL: Field = Field::new(0x4000000, 26);
        pub const DBG_RXRDATA_GATING_DISABLE: Field = Field::new(0x10000000, 28);
        pub const PWRGOOD_OVRD: Field = Field::new(0x8000000, 27);
    }
    pub mod PB1_GLB_CTRL_REG5 {
        use super::Field;
        pub const DBG_RXAPU_MODE: Field = Field::new(0xff, 0);
    }
    pub mod PB1_GLB_OVRD_REG0 {
        use super::Field;
        pub const TXPDTERM_VAL_OVRD_VAL: Field = Field::new(0xffff, 0);
        pub const TXPUTERM_VAL_OVRD_VAL: Field = Field::new(0xffff0000, 16);
    }
    pub mod PB1_GLB_OVRD_REG1 {
        use super::Field;
        pub const RXTERM_VAL_OVRD_EN: Field = Field::new(0x8000, 15);
        pub const RXTERM_VAL_OVRD_VAL: Field = Field::new(0xffff0000, 16);
        pub const TST_LOSPDTST_RST_OVRD_EN: Field = Field::new(0x4, 2);
        pub const TST_LOSPDTST_RST_OVRD_VAL: Field = Field::new(0x8, 3);
        pub const TXPDTERM_VAL_OVRD_EN: Field = Field::new(0x1, 0);
        pub const TXPUTERM_VAL_OVRD_EN: Field = Field::new(0x2, 1);
    }
    pub mod PB1_GLB_OVRD_REG2 {
        use super::Field;
        pub const BG_PWRON_OVRD_EN: Field = Field::new(0x1, 0);
        pub const BG_PWRON_OVRD_VAL: Field = Field::new(0x2, 1);
        pub const PLL_DBG_LC_EXT_RESET_OVRD_EN: Field = Field::new(0x4, 2);
        pub const PLL_DBG_LC_EXT_RESET_OVRD_VAL: Field = Field::new(0x8, 3);
        pub const PLL_DBG_RO_EXT_RESET_OVRD_EN: Field = Field::new(0x10, 4);
        pub const PLL_DBG_RO_EXT_RESET_OVRD_VAL: Field = Field::new(0x20, 5);
    }
    pub mod PB1_GLB_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const IGNR_ALL_CBI_UPDT_L0T3: Field = Field::new(0x1, 0);
        pub const IGNR_ALL_CBI_UPDT_L12T15: Field = Field::new(0x8, 3);
        pub const IGNR_ALL_CBI_UPDT_L4T7: Field = Field::new(0x2, 1);
        pub const IGNR_ALL_CBI_UPDT_L8T11: Field = Field::new(0x4, 2);
        pub const IGNR_IMPCAL_ACTIVE_CBI_UPDT: Field = Field::new(0x10, 4);
        pub const IMPCAL_ACTIVE: Field = Field::new(0x100000, 20);
        pub const RXIMP: Field = Field::new(0xf0000, 16);
        pub const TXNIMP: Field = Field::new(0xf00, 8);
        pub const TXPIMP: Field = Field::new(0xf000, 12);
    }
    pub mod PB1_GLB_SCI_STAT_OVRD_REG1 {
        use super::Field;
        pub const DLL_LOCK_0: Field = Field::new(0x1000, 12);
        pub const DLL_LOCK_1: Field = Field::new(0x2000, 13);
        pub const DLL_LOCK_2: Field = Field::new(0x4000, 14);
        pub const DLL_LOCK_3: Field = Field::new(0x8000, 15);
        pub const FREQDIV_0: Field = Field::new(0xc0000, 18);
        pub const FREQDIV_1: Field = Field::new(0xc00000, 22);
        pub const FREQDIV_2: Field = Field::new(0xc000000, 26);
        pub const FREQDIV_3: Field = Field::new(0xc0000000, 30);
        pub const IGNR_DLL_LOCK_CBI_UPDT_L0T3: Field = Field::new(0x4, 2);
        pub const IGNR_FREQDIV_CBI_UPDT_L0T3: Field = Field::new(0x2, 1);
        pub const IGNR_LINKSPEED_CBI_UPDT_L0T3: Field = Field::new(0x1, 0);
        pub const LINKSPEED_0: Field = Field::new(0x30000, 16);
        pub const LINKSPEED_1: Field = Field::new(0x300000, 20);
        pub const LINKSPEED_2: Field = Field::new(0x3000000, 24);
        pub const LINKSPEED_3: Field = Field::new(0x30000000, 28);
    }
    pub mod PB1_GLB_SCI_STAT_OVRD_REG2 {
        use super::Field;
        pub const DLL_LOCK_4: Field = Field::new(0x1000, 12);
        pub const DLL_LOCK_5: Field = Field::new(0x2000, 13);
        pub const DLL_LOCK_6: Field = Field::new(0x4000, 14);
        pub const DLL_LOCK_7: Field = Field::new(0x8000, 15);
        pub const FREQDIV_4: Field = Field::new(0xc0000, 18);
        pub const FREQDIV_5: Field = Field::new(0xc00000, 22);
        pub const FREQDIV_6: Field = Field::new(0xc000000, 26);
        pub const FREQDIV_7: Field = Field::new(0xc0000000, 30);
        pub const IGNR_DLL_LOCK_CBI_UPDT_L4T7: Field = Field::new(0x4, 2);
        pub const IGNR_FREQDIV_CBI_UPDT_L4T7: Field = Field::new(0x2, 1);
        pub const IGNR_LINKSPEED_CBI_UPDT_L4T7: Field = Field::new(0x1, 0);
        pub const LINKSPEED_4: Field = Field::new(0x30000, 16);
        pub const LINKSPEED_5: Field = Field::new(0x300000, 20);
        pub const LINKSPEED_6: Field = Field::new(0x3000000, 24);
        pub const LINKSPEED_7: Field = Field::new(0x30000000, 28);
    }
    pub mod PB1_GLB_SCI_STAT_OVRD_REG3 {
        use super::Field;
        pub const DLL_LOCK_10: Field = Field::new(0x4000, 14);
        pub const DLL_LOCK_11: Field = Field::new(0x8000, 15);
        pub const DLL_LOCK_8: Field = Field::new(0x1000, 12);
        pub const DLL_LOCK_9: Field = Field::new(0x2000, 13);
        pub const FREQDIV_10: Field = Field::new(0xc000000, 26);
        pub const FREQDIV_11: Field = Field::new(0xc0000000, 30);
        pub const FREQDIV_8: Field = Field::new(0xc0000, 18);
        pub const FREQDIV_9: Field = Field::new(0xc00000, 22);
        pub const IGNR_DLL_LOCK_CBI_UPDT_L8T11: Field = Field::new(0x4, 2);
        pub const IGNR_FREQDIV_CBI_UPDT_L8T11: Field = Field::new(0x2, 1);
        pub const IGNR_LINKSPEED_CBI_UPDT_L8T11: Field = Field::new(0x1, 0);
        pub const LINKSPEED_10: Field = Field::new(0x3000000, 24);
        pub const LINKSPEED_11: Field = Field::new(0x30000000, 28);
        pub const LINKSPEED_8: Field = Field::new(0x30000, 16);
        pub const LINKSPEED_9: Field = Field::new(0x300000, 20);
    }
    pub mod PB1_GLB_SCI_STAT_OVRD_REG4 {
        use super::Field;
        pub const DLL_LOCK_12: Field = Field::new(0x1000, 12);
        pub const DLL_LOCK_13: Field = Field::new(0x2000, 13);
        pub const DLL_LOCK_14: Field = Field::new(0x4000, 14);
        pub const DLL_LOCK_15: Field = Field::new(0x8000, 15);
        pub const FREQDIV_12: Field = Field::new(0xc0000, 18);
        pub const FREQDIV_13: Field = Field::new(0xc00000, 22);
        pub const FREQDIV_14: Field = Field::new(0xc000000, 26);
        pub const FREQDIV_15: Field = Field::new(0xc0000000, 30);
        pub const IGNR_DLL_LOCK_CBI_UPDT_L12T15: Field = Field::new(0x4, 2);
        pub const IGNR_FREQDIV_CBI_UPDT_L12T15: Field = Field::new(0x2, 1);
        pub const IGNR_LINKSPEED_CBI_UPDT_L12T15: Field = Field::new(0x1, 0);
        pub const LINKSPEED_12: Field = Field::new(0x30000, 16);
        pub const LINKSPEED_13: Field = Field::new(0x300000, 20);
        pub const LINKSPEED_14: Field = Field::new(0x3000000, 24);
        pub const LINKSPEED_15: Field = Field::new(0x30000000, 28);
    }
    pub mod PB1_HW_DEBUG {
        use super::Field;
        pub const HW_00_DEBUG: Field = Field::new(0x1, 0);
        pub const HW_01_DEBUG: Field = Field::new(0x2, 1);
        pub const HW_02_DEBUG: Field = Field::new(0x4, 2);
        pub const HW_03_DEBUG: Field = Field::new(0x8, 3);
        pub const HW_04_DEBUG: Field = Field::new(0x10, 4);
        pub const HW_05_DEBUG: Field = Field::new(0x20, 5);
        pub const HW_06_DEBUG: Field = Field::new(0x40, 6);
        pub const HW_07_DEBUG: Field = Field::new(0x80, 7);
        pub const HW_08_DEBUG: Field = Field::new(0x100, 8);
        pub const HW_09_DEBUG: Field = Field::new(0x200, 9);
        pub const HW_10_DEBUG: Field = Field::new(0x400, 10);
        pub const HW_11_DEBUG: Field = Field::new(0x800, 11);
        pub const HW_12_DEBUG: Field = Field::new(0x1000, 12);
        pub const HW_13_DEBUG: Field = Field::new(0x2000, 13);
        pub const HW_14_DEBUG: Field = Field::new(0x4000, 14);
        pub const HW_15_DEBUG: Field = Field::new(0x8000, 15);
        pub const HW_16_DEBUG: Field = Field::new(0x10000, 16);
        pub const HW_17_DEBUG: Field = Field::new(0x20000, 17);
        pub const HW_18_DEBUG: Field = Field::new(0x40000, 18);
        pub const HW_19_DEBUG: Field = Field::new(0x80000, 19);
        pub const HW_20_DEBUG: Field = Field::new(0x100000, 20);
        pub const HW_21_DEBUG: Field = Field::new(0x200000, 21);
        pub const HW_22_DEBUG: Field = Field::new(0x400000, 22);
        pub const HW_23_DEBUG: Field = Field::new(0x800000, 23);
        pub const HW_24_DEBUG: Field = Field::new(0x1000000, 24);
        pub const HW_25_DEBUG: Field = Field::new(0x2000000, 25);
        pub const HW_26_DEBUG: Field = Field::new(0x4000000, 26);
        pub const HW_27_DEBUG: Field = Field::new(0x8000000, 27);
        pub const HW_28_DEBUG: Field = Field::new(0x10000000, 28);
        pub const HW_29_DEBUG: Field = Field::new(0x20000000, 29);
        pub const HW_30_DEBUG: Field = Field::new(0x40000000, 30);
        pub const HW_31_DEBUG: Field = Field::new(0x80000000, 31);
    }
    pub mod PB1_PIF_BIF_CMD_STATUS {
        use super::Field;
        pub const BPHY_CORE_RX_RDY_0: Field = Field::new(0x1000000, 24);
        pub const BPHY_CORE_RX_RDY_1: Field = Field::new(0x2000000, 25);
        pub const BPHY_CORE_RX_RDY_2: Field = Field::new(0x4000000, 26);
        pub const BPHY_CORE_RX_RDY_3: Field = Field::new(0x8000000, 27);
        pub const BPHY_CORE_RX_RDY_4: Field = Field::new(0x10000000, 28);
        pub const BPHY_CORE_RX_RDY_5: Field = Field::new(0x20000000, 29);
        pub const BPHY_CORE_RX_RDY_6: Field = Field::new(0x40000000, 30);
        pub const BPHY_CORE_RX_RDY_7: Field = Field::new(0x80000000, 31);
        pub const BPHY_CORE_TX_RDY_0: Field = Field::new(0x10000, 16);
        pub const BPHY_CORE_TX_RDY_1: Field = Field::new(0x20000, 17);
        pub const BPHY_CORE_TX_RDY_2: Field = Field::new(0x40000, 18);
        pub const BPHY_CORE_TX_RDY_3: Field = Field::new(0x80000, 19);
        pub const BPHY_CORE_TX_RDY_4: Field = Field::new(0x100000, 20);
        pub const BPHY_CORE_TX_RDY_5: Field = Field::new(0x200000, 21);
        pub const BPHY_CORE_TX_RDY_6: Field = Field::new(0x400000, 22);
        pub const BPHY_CORE_TX_RDY_7: Field = Field::new(0x800000, 23);
        pub const RXPHYSTATUS_0: Field = Field::new(0x100, 8);
        pub const RXPHYSTATUS_1: Field = Field::new(0x200, 9);
        pub const RXPHYSTATUS_2: Field = Field::new(0x400, 10);
        pub const RXPHYSTATUS_3: Field = Field::new(0x800, 11);
        pub const RXPHYSTATUS_4: Field = Field::new(0x1000, 12);
        pub const RXPHYSTATUS_5: Field = Field::new(0x2000, 13);
        pub const RXPHYSTATUS_6: Field = Field::new(0x4000, 14);
        pub const RXPHYSTATUS_7: Field = Field::new(0x8000, 15);
        pub const TXPHYSTATUS_0: Field = Field::new(0x1, 0);
        pub const TXPHYSTATUS_1: Field = Field::new(0x2, 1);
        pub const TXPHYSTATUS_2: Field = Field::new(0x4, 2);
        pub const TXPHYSTATUS_3: Field = Field::new(0x8, 3);
        pub const TXPHYSTATUS_4: Field = Field::new(0x10, 4);
        pub const TXPHYSTATUS_5: Field = Field::new(0x20, 5);
        pub const TXPHYSTATUS_6: Field = Field::new(0x40, 6);
        pub const TXPHYSTATUS_7: Field = Field::new(0x80, 7);
    }
    pub mod PB1_PIF_CMD_BUS_CTRL {
        use super::Field;
        pub const CMD_BUS_IGNR_PEND_PWR: Field = Field::new(0x80, 7);
        pub const CMD_BUS_IGNR_PWR_NOT_ON: Field = Field::new(0x200, 9);
        pub const CMD_BUS_SCHL_MODE: Field = Field::new(0x3, 0);
        pub const CMD_BUS_SCH_REQ_MODE: Field = Field::new(0x60, 5);
        pub const CMD_BUS_STAG_DIS: Field = Field::new(0x10, 4);
        pub const CMD_BUS_STAG_MODE: Field = Field::new(0xc, 2);
        pub const SEND_GANGED_MODE_UPDATE_FOR_OFFPG_LANES: Field = Field::new(0x100, 8);
    }
    pub mod PB1_PIF_CMD_BUS_GLB_OVRD {
        use super::Field;
        pub const CMD_BUS_LANE_DIS_0: Field = Field::new(0x10000, 16);
        pub const CMD_BUS_LANE_DIS_1: Field = Field::new(0x20000, 17);
        pub const CMD_BUS_LANE_DIS_2: Field = Field::new(0x40000, 18);
        pub const CMD_BUS_LANE_DIS_3: Field = Field::new(0x80000, 19);
        pub const CMD_BUS_LANE_DIS_4: Field = Field::new(0x100000, 20);
        pub const CMD_BUS_LANE_DIS_5: Field = Field::new(0x200000, 21);
        pub const CMD_BUS_LANE_DIS_6: Field = Field::new(0x400000, 22);
        pub const CMD_BUS_LANE_DIS_7: Field = Field::new(0x800000, 23);
        pub const DEEMPH: Field = Field::new(0x40, 6);
        pub const DEEMPH_OVRD_EN: Field = Field::new(0x2, 1);
        pub const PLLFREQ: Field = Field::new(0x180, 7);
        pub const PLLFREQ_OVRD_EN: Field = Field::new(0x4, 2);
        pub const RESPONSEMODE_PIF_OVRD: Field = Field::new(0x200, 9);
        pub const TXMARG: Field = Field::new(0x38, 3);
        pub const TXMARG_OVRD_EN: Field = Field::new(0x1, 0);
    }
    pub mod PB1_PIF_CTRL {
        use super::Field;
        pub const DTM_FORCE_FREQDIV_X1: Field = Field::new(0x2, 1);
        pub const PHY_RST_PWROK_VDD: Field = Field::new(0x10, 4);
        pub const PIF_DEGRADE_PWR_PLL_MODE: Field = Field::new(0x1000, 12);
        pub const PIF_LANEUNUSED_AFFECT_GANG: Field = Field::new(0x2000, 13);
        pub const PIF_PG_ABORT_DISABLE: Field = Field::new(0x4000, 14);
        pub const PIF_PG_EXIT_MODE: Field = Field::new(0x800, 11);
        pub const PIF_PLL_DEGRADE_OFF_VOTE: Field = Field::new(0x100, 8);
        pub const PIF_PLL_DEGRADE_S2_VOTE: Field = Field::new(0x400, 10);
        pub const PIF_PLL_HNDSHK_EARLY_ABORT: Field = Field::new(0x4, 2);
        pub const PIF_PLL_PWRDN_EARLY_EXIT: Field = Field::new(0x8, 3);
        pub const PIF_PLL_PWRDN_EN: Field = Field::new(0x1, 0);
        pub const PIF_PLL_STATUS: Field = Field::new(0xc0, 6);
        pub const PIF_PLL_UNUSED_OFF_VOTE: Field = Field::new(0x200, 9);
    }
    pub mod PB1_PIF_GLB_OVRD {
        use super::Field;
        pub const RXDETECT_OVERRIDE_EN: Field = Field::new(0x10000, 16);
        pub const RXDETECT_OVERRIDE_VAL_0: Field = Field::new(0x1, 0);
        pub const RXDETECT_OVERRIDE_VAL_1: Field = Field::new(0x2, 1);
        pub const RXDETECT_OVERRIDE_VAL_2: Field = Field::new(0x4, 2);
        pub const RXDETECT_OVERRIDE_VAL_3: Field = Field::new(0x8, 3);
        pub const RXDETECT_OVERRIDE_VAL_4: Field = Field::new(0x10, 4);
        pub const RXDETECT_OVERRIDE_VAL_5: Field = Field::new(0x20, 5);
        pub const RXDETECT_OVERRIDE_VAL_6: Field = Field::new(0x40, 6);
        pub const RXDETECT_OVERRIDE_VAL_7: Field = Field::new(0x80, 7);
    }
    pub mod PB1_PIF_GLB_OVRD2 {
        use super::Field;
        pub const X16_LANE_15_0_OVRD: Field = Field::new(0x100000, 20);
        pub const X2_LANE_11_10_OVRD: Field = Field::new(0x20, 5);
        pub const X2_LANE_13_12_OVRD: Field = Field::new(0x40, 6);
        pub const X2_LANE_15_14_OVRD: Field = Field::new(0x80, 7);
        pub const X2_LANE_1_0_OVRD: Field = Field::new(0x1, 0);
        pub const X2_LANE_3_2_OVRD: Field = Field::new(0x2, 1);
        pub const X2_LANE_5_4_OVRD: Field = Field::new(0x4, 2);
        pub const X2_LANE_7_6_OVRD: Field = Field::new(0x8, 3);
        pub const X2_LANE_9_8_OVRD: Field = Field::new(0x10, 4);
        pub const X4_LANE_11_8_OVRD: Field = Field::new(0x400, 10);
        pub const X4_LANE_15_12_OVRD: Field = Field::new(0x800, 11);
        pub const X4_LANE_3_0_OVRD: Field = Field::new(0x100, 8);
        pub const X4_LANE_7_4_OVRD: Field = Field::new(0x200, 9);
        pub const X8_LANE_15_8_OVRD: Field = Field::new(0x20000, 17);
        pub const X8_LANE_7_0_OVRD: Field = Field::new(0x10000, 16);
    }
    pub mod PB1_PIF_HW_DEBUG {
        use super::Field;
        pub const HW_00_DEBUG: Field = Field::new(0x1, 0);
        pub const HW_01_DEBUG: Field = Field::new(0x2, 1);
        pub const HW_02_DEBUG: Field = Field::new(0x4, 2);
        pub const HW_03_DEBUG: Field = Field::new(0x8, 3);
        pub const HW_04_DEBUG: Field = Field::new(0x10, 4);
        pub const HW_05_DEBUG: Field = Field::new(0x20, 5);
        pub const HW_06_DEBUG: Field = Field::new(0x40, 6);
        pub const HW_07_DEBUG: Field = Field::new(0x80, 7);
        pub const HW_08_DEBUG: Field = Field::new(0x100, 8);
        pub const HW_09_DEBUG: Field = Field::new(0x200, 9);
        pub const HW_10_DEBUG: Field = Field::new(0x400, 10);
        pub const HW_11_DEBUG: Field = Field::new(0x800, 11);
        pub const HW_12_DEBUG: Field = Field::new(0x1000, 12);
        pub const HW_13_DEBUG: Field = Field::new(0x2000, 13);
        pub const HW_14_DEBUG: Field = Field::new(0x4000, 14);
        pub const HW_15_DEBUG: Field = Field::new(0x8000, 15);
    }
    pub mod PB1_PIF_LANE0_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_0: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_0: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_0: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_0: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_0: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_0: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_0: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_0: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_0: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_0: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_0: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_0: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_0: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_0: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_0: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_0: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_0: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_0: Field = Field::new(0x10, 4);
    }
    pub mod PB1_PIF_LANE0_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_0: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_0: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_0: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_0: Field = Field::new(0x80000, 19);
        pub const FREQDIV_0: Field = Field::new(0x18, 3);
        pub const GANGMODE_0: Field = Field::new(0x7, 0);
        pub const LINKSPEED_0: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_0: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_0: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_0: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_0: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_0: Field = Field::new(0x30000, 16);
        pub const RXPWR_0: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_0: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_0: Field = Field::new(0x1800, 11);
        pub const TXPWR_0: Field = Field::new(0x700, 8);
    }
    pub mod PB1_PIF_LANE1_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_1: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_1: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_1: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_1: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_1: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_1: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_1: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_1: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_1: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_1: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_1: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_1: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_1: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_1: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_1: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_1: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_1: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_1: Field = Field::new(0x10, 4);
    }
    pub mod PB1_PIF_LANE1_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_1: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_1: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_1: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_1: Field = Field::new(0x80000, 19);
        pub const FREQDIV_1: Field = Field::new(0x18, 3);
        pub const GANGMODE_1: Field = Field::new(0x7, 0);
        pub const LINKSPEED_1: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_1: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_1: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_1: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_1: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_1: Field = Field::new(0x30000, 16);
        pub const RXPWR_1: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_1: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_1: Field = Field::new(0x1800, 11);
        pub const TXPWR_1: Field = Field::new(0x700, 8);
    }
    pub mod PB1_PIF_LANE2_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_2: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_2: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_2: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_2: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_2: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_2: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_2: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_2: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_2: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_2: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_2: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_2: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_2: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_2: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_2: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_2: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_2: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_2: Field = Field::new(0x10, 4);
    }
    pub mod PB1_PIF_LANE2_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_2: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_2: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_2: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_2: Field = Field::new(0x80000, 19);
        pub const FREQDIV_2: Field = Field::new(0x18, 3);
        pub const GANGMODE_2: Field = Field::new(0x7, 0);
        pub const LINKSPEED_2: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_2: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_2: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_2: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_2: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_2: Field = Field::new(0x30000, 16);
        pub const RXPWR_2: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_2: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_2: Field = Field::new(0x1800, 11);
        pub const TXPWR_2: Field = Field::new(0x700, 8);
    }
    pub mod PB1_PIF_LANE3_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_3: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_3: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_3: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_3: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_3: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_3: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_3: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_3: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_3: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_3: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_3: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_3: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_3: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_3: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_3: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_3: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_3: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_3: Field = Field::new(0x10, 4);
    }
    pub mod PB1_PIF_LANE3_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_3: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_3: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_3: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_3: Field = Field::new(0x80000, 19);
        pub const FREQDIV_3: Field = Field::new(0x18, 3);
        pub const GANGMODE_3: Field = Field::new(0x7, 0);
        pub const LINKSPEED_3: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_3: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_3: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_3: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_3: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_3: Field = Field::new(0x30000, 16);
        pub const RXPWR_3: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_3: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_3: Field = Field::new(0x1800, 11);
        pub const TXPWR_3: Field = Field::new(0x700, 8);
    }
    pub mod PB1_PIF_LANE4_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_4: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_4: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_4: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_4: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_4: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_4: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_4: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_4: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_4: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_4: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_4: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_4: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_4: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_4: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_4: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_4: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_4: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_4: Field = Field::new(0x10, 4);
    }
    pub mod PB1_PIF_LANE4_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_4: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_4: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_4: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_4: Field = Field::new(0x80000, 19);
        pub const FREQDIV_4: Field = Field::new(0x18, 3);
        pub const GANGMODE_4: Field = Field::new(0x7, 0);
        pub const LINKSPEED_4: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_4: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_4: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_4: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_4: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_4: Field = Field::new(0x30000, 16);
        pub const RXPWR_4: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_4: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_4: Field = Field::new(0x1800, 11);
        pub const TXPWR_4: Field = Field::new(0x700, 8);
    }
    pub mod PB1_PIF_LANE5_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_5: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_5: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_5: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_5: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_5: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_5: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_5: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_5: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_5: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_5: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_5: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_5: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_5: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_5: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_5: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_5: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_5: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_5: Field = Field::new(0x10, 4);
    }
    pub mod PB1_PIF_LANE5_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_5: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_5: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_5: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_5: Field = Field::new(0x80000, 19);
        pub const FREQDIV_5: Field = Field::new(0x18, 3);
        pub const GANGMODE_5: Field = Field::new(0x7, 0);
        pub const LINKSPEED_5: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_5: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_5: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_5: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_5: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_5: Field = Field::new(0x30000, 16);
        pub const RXPWR_5: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_5: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_5: Field = Field::new(0x1800, 11);
        pub const TXPWR_5: Field = Field::new(0x700, 8);
    }
    pub mod PB1_PIF_LANE6_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_6: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_6: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_6: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_6: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_6: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_6: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_6: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_6: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_6: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_6: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_6: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_6: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_6: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_6: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_6: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_6: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_6: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_6: Field = Field::new(0x10, 4);
    }
    pub mod PB1_PIF_LANE6_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_6: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_6: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_6: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_6: Field = Field::new(0x80000, 19);
        pub const FREQDIV_6: Field = Field::new(0x18, 3);
        pub const GANGMODE_6: Field = Field::new(0x7, 0);
        pub const LINKSPEED_6: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_6: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_6: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_6: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_6: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_6: Field = Field::new(0x30000, 16);
        pub const RXPWR_6: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_6: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_6: Field = Field::new(0x1800, 11);
        pub const TXPWR_6: Field = Field::new(0x700, 8);
    }
    pub mod PB1_PIF_LANE7_OVRD {
        use super::Field;
        pub const CDREN_OVRD_EN_7: Field = Field::new(0x10000, 16);
        pub const CDREN_OVRD_VAL_7: Field = Field::new(0x20000, 17);
        pub const COEFFICIENTID_OVRD_EN_7: Field = Field::new(0x4000, 14);
        pub const COEFFICIENT_OVRD_EN_7: Field = Field::new(0x8000, 15);
        pub const ELECIDLEDETEN_OVRD_EN_7: Field = Field::new(0x100, 8);
        pub const ENABLEFOM_OVRD_EN_7: Field = Field::new(0x200, 9);
        pub const FREQDIV_OVRD_EN_7: Field = Field::new(0x2, 1);
        pub const GANGMODE_OVRD_EN_7: Field = Field::new(0x1, 0);
        pub const LINKSPEED_OVRD_EN_7: Field = Field::new(0x4, 2);
        pub const REQUESTFOM_OVRD_EN_7: Field = Field::new(0x400, 10);
        pub const REQUESTTRK_OVRD_EN_7: Field = Field::new(0x1000, 12);
        pub const REQUESTTRN_OVRD_EN_7: Field = Field::new(0x2000, 13);
        pub const RESPONSEMODE_OVRD_EN_7: Field = Field::new(0x800, 11);
        pub const RXPGENABLE_OVRD_EN_7: Field = Field::new(0x80, 7);
        pub const RXPWR_OVRD_EN_7: Field = Field::new(0x40, 6);
        pub const TWOSYMENABLE_OVRD_EN_7: Field = Field::new(0x8, 3);
        pub const TXPGENABLE_OVRD_EN_7: Field = Field::new(0x20, 5);
        pub const TXPWR_OVRD_EN_7: Field = Field::new(0x10, 4);
    }
    pub mod PB1_PIF_LANE7_OVRD2 {
        use super::Field;
        pub const COEFFICIENTID_7: Field = Field::new(0x3000000, 24);
        pub const COEFFICIENT_7: Field = Field::new(0xfc000000, 26);
        pub const ELECIDLEDETEN_7: Field = Field::new(0x40000, 18);
        pub const ENABLEFOM_7: Field = Field::new(0x80000, 19);
        pub const FREQDIV_7: Field = Field::new(0x18, 3);
        pub const GANGMODE_7: Field = Field::new(0x7, 0);
        pub const LINKSPEED_7: Field = Field::new(0x60, 5);
        pub const REQUESTFOM_7: Field = Field::new(0x100000, 20);
        pub const REQUESTTRK_7: Field = Field::new(0x400000, 22);
        pub const REQUESTTRN_7: Field = Field::new(0x800000, 23);
        pub const RESPONSEMODE_7: Field = Field::new(0x200000, 21);
        pub const RXPGENABLE_7: Field = Field::new(0x30000, 16);
        pub const RXPWR_7: Field = Field::new(0xe000, 13);
        pub const TWOSYMENABLE_7: Field = Field::new(0x80, 7);
        pub const TXPGENABLE_7: Field = Field::new(0x1800, 11);
        pub const TXPWR_7: Field = Field::new(0x700, 8);
    }
    pub mod PB1_PIF_RX_CTRL {
        use super::Field;
        pub const RXPWR_GATING_IN_L1: Field = Field::new(0x800000, 23);
        pub const RXPWR_GATING_IN_UNUSED: Field = Field::new(0x1000000, 24);
        pub const RXPWR_IN_DEGRADE: Field = Field::new(0xe00, 9);
        pub const RXPWR_IN_DEGRADE_MODE: Field = Field::new(0x200000, 21);
        pub const RXPWR_IN_INIT: Field = Field::new(0x38000, 15);
        pub const RXPWR_IN_OFF: Field = Field::new(0x1c0, 6);
        pub const RXPWR_IN_PLL_OFF: Field = Field::new(0x1c0000, 18);
        pub const RXPWR_IN_S2: Field = Field::new(0x7, 0);
        pub const RXPWR_IN_SPDCHNG: Field = Field::new(0x38, 3);
        pub const RXPWR_IN_UNUSED: Field = Field::new(0x7000, 12);
        pub const RXPWR_IN_UNUSED_MODE: Field = Field::new(0x400000, 22);
        pub const RX_EI_DET_IN_PS2_DEGRADE: Field = Field::new(0x4000000, 26);
        pub const RX_HLD_EIE_COUNT: Field = Field::new(0x2000000, 25);
    }
    pub mod PB1_PIF_RX_CTRL2 {
        use super::Field;
        pub const EI_DET_CYCLE_DIS_IN_PS1: Field = Field::new(0x1000000, 24);
        pub const EI_DET_CYCLE_MODE: Field = Field::new(0x60000, 17);
        pub const EI_DET_OFF_TIME: Field = Field::new(0xe00000, 21);
        pub const EI_DET_ON_TIME: Field = Field::new(0x180000, 19);
        pub const FORCE_CDREN_IN_L0S: Field = Field::new(0x10000, 16);
        pub const RXPHYSTATUS_DELAY: Field = Field::new(0x1c0, 6);
        pub const RX_CDR_XTND_MODE: Field = Field::new(0x6000000, 25);
        pub const RX_L0S_TO_L0_DETECT_EI: Field = Field::new(0x8000000, 27);
        pub const RX_L1_PG_PHY_STATUS_MODE: Field = Field::new(0x200, 9);
        pub const RX_OFF_PG_PHY_STATUS_MODE: Field = Field::new(0x400, 10);
        pub const RX_RDY_DASRT_COUNT: Field = Field::new(0x7, 0);
        pub const RX_STATUS_DASRT_COUNT: Field = Field::new(0x38, 3);
    }
    pub mod PB1_PIF_SCRATCH {
        use super::Field;
        pub const PIF_SCRATCH: Field = Field::new(0xffffffff, 0);
    }
    pub mod PB1_PIF_STRAP_0 {
        use super::Field;
        pub const STRAP_FORCE_OWN_MSTR: Field = Field::new(0x20, 5);
        pub const STRAP_PIF_BIT_12: Field = Field::new(0x1000, 12);
        pub const STRAP_PIF_BIT_13: Field = Field::new(0x2000, 13);
        pub const STRAP_PIF_BIT_14: Field = Field::new(0x4000, 14);
        pub const STRAP_PIF_BIT_15: Field = Field::new(0x8000, 15);
        pub const STRAP_PIF_BIT_16: Field = Field::new(0x10000, 16);
        pub const STRAP_PIF_CDR_EN_MODE: Field = Field::new(0xc0, 6);
        pub const STRAP_RX_DIS_HLD_EIE_IN_PS1: Field = Field::new(0x400, 10);
        pub const STRAP_RX_DIS_HLD_EIE_IN_PS2: Field = Field::new(0x800, 11);
        pub const STRAP_RX_EI_FILTER: Field = Field::new(0x300, 8);
        pub const STRAP_RX_RDY_XTND_DIS: Field = Field::new(0x4, 2);
        pub const STRAP_RX_STATUS_XTND_DIS: Field = Field::new(0x10, 4);
        pub const STRAP_TX_RDY_XTND_DIS: Field = Field::new(0x2, 1);
        pub const STRAP_TX_STATUS_XTND_DIS: Field = Field::new(0x8, 3);
    }
    pub mod PB1_PIF_TX_CTRL {
        use super::Field;
        pub const TXPWR_GATING_IN_L1: Field = Field::new(0x800000, 23);
        pub const TXPWR_GATING_IN_UNUSED: Field = Field::new(0x1000000, 24);
        pub const TXPWR_IN_DEGRADE: Field = Field::new(0xe00, 9);
        pub const TXPWR_IN_DEGRADE_MODE: Field = Field::new(0x200000, 21);
        pub const TXPWR_IN_INIT: Field = Field::new(0x38000, 15);
        pub const TXPWR_IN_OFF: Field = Field::new(0x1c0, 6);
        pub const TXPWR_IN_PLL_OFF: Field = Field::new(0x1c0000, 18);
        pub const TXPWR_IN_S2: Field = Field::new(0x7, 0);
        pub const TXPWR_IN_SPDCHNG: Field = Field::new(0x38, 3);
        pub const TXPWR_IN_UNUSED: Field = Field::new(0x7000, 12);
        pub const TXPWR_IN_UNUSED_MODE: Field = Field::new(0x400000, 22);
    }
    pub mod PB1_PIF_TX_CTRL2 {
        use super::Field;
        pub const TXPHYSTATUS_DELAY: Field = Field::new(0x1c0, 6);
        pub const TX_DELAY_FIFO_INIT_IN_S1: Field = Field::new(0x40000000, 30);
        pub const TX_FIFO_INIT_UPCONFIG: Field = Field::new(0x2000000, 25);
        pub const TX_FORCE_DATA_VALID: Field = Field::new(0x200000, 21);
        pub const TX_HIGH_IMP_STAG_MODE: Field = Field::new(0x60000, 17);
        pub const TX_HIGH_IMP_STAG_MP: Field = Field::new(0x10000, 16);
        pub const TX_HIZ_TO_L0_DLY: Field = Field::new(0x1c000000, 26);
        pub const TX_L0_TO_HIZ_DLY: Field = Field::new(0x1c00000, 22);
        pub const TX_L1_PG_PHY_STATUS_MODE: Field = Field::new(0x200, 9);
        pub const TX_LINKSPEED_ACK_IN_S2: Field = Field::new(0x20000000, 29);
        pub const TX_OFF_PG_PHY_STATUS_MODE: Field = Field::new(0x400, 10);
        pub const TX_RDY_DASRT_COUNT: Field = Field::new(0x7, 0);
        pub const TX_STATUS_DASRT_COUNT: Field = Field::new(0x38, 3);
    }
    pub mod PB1_PLL_LC0_CTRL_REG0 {
        use super::Field;
        pub const PLL_DBG_LC_ANALOG_SEL_0: Field = Field::new(0x3, 0);
        pub const PLL_DBG_LC_EXT_RESET_EN_0: Field = Field::new(0x4, 2);
        pub const PLL_DBG_LC_VCTL_ADC_EN_0: Field = Field::new(0x8, 3);
        pub const PLL_TST_LC_USAMPLE_EN_0: Field = Field::new(0x10, 4);
    }
    pub mod PB1_PLL_LC0_OVRD_REG0 {
        use super::Field;
        pub const PLL_CFG_LC_BW_CNTRL_OVRD_EN_0: Field = Field::new(0x8, 3);
        pub const PLL_CFG_LC_BW_CNTRL_OVRD_VAL_0: Field = Field::new(0x7, 0);
        pub const PLL_CFG_LC_CORECLK_DIV_OVRD_EN_0: Field = Field::new(0x80, 7);
        pub const PLL_CFG_LC_CORECLK_DIV_OVRD_VAL_0: Field = Field::new(0x70, 4);
        pub const PLL_CFG_LC_CORECLK_EN_OVRD_EN_0: Field = Field::new(0x200, 9);
        pub const PLL_CFG_LC_CORECLK_EN_OVRD_VAL_0: Field = Field::new(0x100, 8);
        pub const PLL_CFG_LC_FBDIV_OVRD_EN_0: Field = Field::new(0x40000, 18);
        pub const PLL_CFG_LC_FBDIV_OVRD_VAL_0: Field = Field::new(0x3fc00, 10);
        pub const PLL_CFG_LC_LF_CNTRL_OVRD_EN_0: Field = Field::new(0x10000000, 28);
        pub const PLL_CFG_LC_LF_CNTRL_OVRD_VAL_0: Field = Field::new(0xff80000, 19);
        pub const PLL_CFG_LC_REFDIV_OVRD_EN_0: Field = Field::new(0x80000000, 31);
        pub const PLL_CFG_LC_REFDIV_OVRD_VAL_0: Field = Field::new(0x60000000, 29);
    }
    pub mod PB1_PLL_LC0_OVRD_REG1 {
        use super::Field;
        pub const PLL_CFG_LC_REFCLK_SRC_OVRD_EN_0: Field = Field::new(0x8, 3);
        pub const PLL_CFG_LC_REFCLK_SRC_OVRD_VAL_0: Field = Field::new(0x7, 0);
        pub const PLL_CFG_LC_VCO_TUNE_OVRD_EN_0: Field = Field::new(0x40000, 18);
        pub const PLL_CFG_LC_VCO_TUNE_OVRD_VAL_0: Field = Field::new(0x3c000, 14);
        pub const PLL_LC_HSCLK_LEFT_EN_OVRD_EN_0: Field = Field::new(0x20, 5);
        pub const PLL_LC_HSCLK_LEFT_EN_OVRD_VAL_0: Field = Field::new(0x10, 4);
        pub const PLL_LC_HSCLK_RIGHT_EN_OVRD_EN_0: Field = Field::new(0x80, 7);
        pub const PLL_LC_HSCLK_RIGHT_EN_OVRD_VAL_0: Field = Field::new(0x40, 6);
        pub const PLL_LC_PWRON_OVRD_EN_0: Field = Field::new(0x200, 9);
        pub const PLL_LC_PWRON_OVRD_VAL_0: Field = Field::new(0x100, 8);
    }
    pub mod PB1_PLL_LC0_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_LC0_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_LC0_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB1_PLL_LC1_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_LC1_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_LC1_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB1_PLL_LC2_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_LC2_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_LC2_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB1_PLL_LC3_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_LC3_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_LC3_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB1_PLL_RO0_CTRL_REG0 {
        use super::Field;
        pub const PLL_DBG_RO_ANALOG_SEL_0: Field = Field::new(0x3, 0);
        pub const PLL_DBG_RO_EXT_RESET_EN_0: Field = Field::new(0x4, 2);
        pub const PLL_DBG_RO_LF_CNTRL_0: Field = Field::new(0x7f0, 4);
        pub const PLL_DBG_RO_VCTL_ADC_EN_0: Field = Field::new(0x8, 3);
        pub const PLL_TST_RO_USAMPLE_EN_0: Field = Field::new(0x800, 11);
    }
    pub mod PB1_PLL_RO0_OVRD_REG0 {
        use super::Field;
        pub const PLL_CFG_RO_BW_CNTRL_OVRD_EN_0: Field = Field::new(0x100, 8);
        pub const PLL_CFG_RO_BW_CNTRL_OVRD_VAL_0: Field = Field::new(0xff, 0);
        pub const PLL_CFG_RO_CORECLK_DIV_OVRD_EN_0: Field = Field::new(0x1000, 12);
        pub const PLL_CFG_RO_CORECLK_DIV_OVRD_VAL_0: Field = Field::new(0xe00, 9);
        pub const PLL_CFG_RO_CORECLK_EN_OVRD_EN_0: Field = Field::new(0x4000, 14);
        pub const PLL_CFG_RO_CORECLK_EN_OVRD_VAL_0: Field = Field::new(0x2000, 13);
        pub const PLL_CFG_RO_FBDIV_OVRD_EN_0: Field = Field::new(0x10000000, 28);
        pub const PLL_CFG_RO_FBDIV_OVRD_VAL_0: Field = Field::new(0xfff8000, 15);
        pub const PLL_CFG_RO_VTOI_BIAS_CNTRL_OVRD_EN_0: Field = Field::new(0x80000000, 31);
        pub const PLL_CFG_RO_VTOI_BIAS_CNTRL_OVRD_VAL_0: Field = Field::new(0x40000000, 30);
    }
    pub mod PB1_PLL_RO0_OVRD_REG1 {
        use super::Field;
        pub const PLL_CFG_RO_REFCLK_SRC_OVRD_EN_0: Field = Field::new(0x400000, 22);
        pub const PLL_CFG_RO_REFCLK_SRC_OVRD_VAL_0: Field = Field::new(0x380000, 19);
        pub const PLL_CFG_RO_REFDIV_OVRD_EN_0: Field = Field::new(0x20, 5);
        pub const PLL_CFG_RO_REFDIV_OVRD_VAL_0: Field = Field::new(0x1f, 0);
        pub const PLL_CFG_RO_VCO_MODE_OVRD_EN_0: Field = Field::new(0x100, 8);
        pub const PLL_CFG_RO_VCO_MODE_OVRD_VAL_0: Field = Field::new(0xc0, 6);
        pub const PLL_RO_HSCLK_LEFT_EN_OVRD_EN_0: Field = Field::new(0x400, 10);
        pub const PLL_RO_HSCLK_LEFT_EN_OVRD_VAL_0: Field = Field::new(0x200, 9);
        pub const PLL_RO_HSCLK_RIGHT_EN_OVRD_EN_0: Field = Field::new(0x1000, 12);
        pub const PLL_RO_HSCLK_RIGHT_EN_OVRD_VAL_0: Field = Field::new(0x800, 11);
        pub const PLL_RO_PWRON_OVRD_EN_0: Field = Field::new(0x4000, 14);
        pub const PLL_RO_PWRON_OVRD_VAL_0: Field = Field::new(0x2000, 13);
    }
    pub mod PB1_PLL_RO0_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_RO0_IGNR_PLLFREQ_CBI_UPDT: Field = Field::new(0x2, 1);
        pub const PLL_RO0_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_RO0_PLLFREQ: Field = Field::new(0x300, 8);
        pub const PLL_RO0_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB1_PLL_RO1_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_RO1_IGNR_PLLFREQ_CBI_UPDT: Field = Field::new(0x2, 1);
        pub const PLL_RO1_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_RO1_PLLFREQ: Field = Field::new(0x300, 8);
        pub const PLL_RO1_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB1_PLL_RO2_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_RO2_IGNR_PLLFREQ_CBI_UPDT: Field = Field::new(0x2, 1);
        pub const PLL_RO2_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_RO2_PLLFREQ: Field = Field::new(0x300, 8);
        pub const PLL_RO2_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB1_PLL_RO3_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const PLL_RO3_IGNR_PLLFREQ_CBI_UPDT: Field = Field::new(0x2, 1);
        pub const PLL_RO3_IGNR_PLLPWR_CBI_UPDT: Field = Field::new(0x1, 0);
        pub const PLL_RO3_PLLFREQ: Field = Field::new(0x300, 8);
        pub const PLL_RO3_PLLPWR: Field = Field::new(0x70, 4);
    }
    pub mod PB1_PLL_RO_GLB_CTRL_REG0 {
        use super::Field;
        pub const PLL_LC_HSCLK_LEFT_EN_GATING_EN: Field = Field::new(0x20000, 17);
        pub const PLL_LC_HSCLK_LEFT_EN_LUT_ENTRY_LS0: Field = Field::new(0x200, 9);
        pub const PLL_LC_HSCLK_LEFT_EN_LUT_ENTRY_LS1: Field = Field::new(0x400, 10);
        pub const PLL_LC_HSCLK_LEFT_EN_LUT_ENTRY_LS2: Field = Field::new(0x800, 11);
        pub const PLL_LC_HSCLK_RIGHT_EN_GATING_EN: Field = Field::new(0x40000, 18);
        pub const PLL_LC_HSCLK_RIGHT_EN_LUT_ENTRY_LS0: Field = Field::new(0x1000, 12);
        pub const PLL_LC_HSCLK_RIGHT_EN_LUT_ENTRY_LS1: Field = Field::new(0x2000, 13);
        pub const PLL_LC_HSCLK_RIGHT_EN_LUT_ENTRY_LS2: Field = Field::new(0x4000, 14);
        pub const PLL_LC_PWRON_LUT_ENTRY_LS2: Field = Field::new(0x100, 8);
        pub const PLL_RO_HSCLK_LEFT_EN_GATING_EN: Field = Field::new(0x8000, 15);
        pub const PLL_RO_HSCLK_LEFT_EN_LUT_ENTRY_LS0: Field = Field::new(0x2, 1);
        pub const PLL_RO_HSCLK_LEFT_EN_LUT_ENTRY_LS1: Field = Field::new(0x4, 2);
        pub const PLL_RO_HSCLK_LEFT_EN_LUT_ENTRY_LS2: Field = Field::new(0x8, 3);
        pub const PLL_RO_HSCLK_RIGHT_EN_GATING_EN: Field = Field::new(0x10000, 16);
        pub const PLL_RO_HSCLK_RIGHT_EN_LUT_ENTRY_LS0: Field = Field::new(0x10, 4);
        pub const PLL_RO_HSCLK_RIGHT_EN_LUT_ENTRY_LS1: Field = Field::new(0x20, 5);
        pub const PLL_RO_HSCLK_RIGHT_EN_LUT_ENTRY_LS2: Field = Field::new(0x40, 6);
        pub const PLL_RO_PWRON_LUT_ENTRY_LS2: Field = Field::new(0x80, 7);
        pub const PLL_TST_LOSPDTST_SRC: Field = Field::new(0x1, 0);
    }
    pub mod PB1_RX_GLB_CTRL_REG0 {
        use super::Field;
        pub const RX_CFG_ADAPT_MODE_GEN1: Field = Field::new(0x3ff, 0);
        pub const RX_CFG_ADAPT_MODE_GEN2: Field = Field::new(0xffc00, 10);
        pub const RX_CFG_ADAPT_MODE_GEN3: Field = Field::new(0x3ff00000, 20);
    }
    pub mod PB1_RX_GLB_CTRL_REG1 {
        use super::Field;
        pub const RX_ADAPT_HLD_ASRT_TO_DCLK_EN: Field = Field::new(0xc0000000, 30);
        pub const RX_CFG_CDR_FR_GAIN_GEN1: Field = Field::new(0xf, 0);
        pub const RX_CFG_CDR_FR_GAIN_GEN2: Field = Field::new(0xf0, 4);
        pub const RX_CFG_CDR_FR_GAIN_GEN3: Field = Field::new(0xf00, 8);
        pub const RX_CFG_CDR_PH_GAIN_GEN1: Field = Field::new(0xf000, 12);
        pub const RX_CFG_CDR_PH_GAIN_GEN2: Field = Field::new(0xf0000, 16);
        pub const RX_CFG_CDR_PH_GAIN_GEN3: Field = Field::new(0xf00000, 20);
        pub const RX_CFG_CDR_PI_STPSZ_GEN1: Field = Field::new(0x1000000, 24);
        pub const RX_CFG_CDR_PI_STPSZ_GEN2: Field = Field::new(0x2000000, 25);
        pub const RX_CFG_CDR_PI_STPSZ_GEN3: Field = Field::new(0x4000000, 26);
        pub const RX_CFG_LEQ_DCATTN_BYP_EN_GEN1: Field = Field::new(0x8000000, 27);
        pub const RX_CFG_LEQ_DCATTN_BYP_EN_GEN2: Field = Field::new(0x10000000, 28);
        pub const RX_CFG_LEQ_DCATTN_BYP_EN_GEN3: Field = Field::new(0x20000000, 29);
    }
    pub mod PB1_RX_GLB_CTRL_REG2 {
        use super::Field;
        pub const RX_CFG_CDR_TIME_GEN1: Field = Field::new(0xf000, 12);
        pub const RX_CFG_CDR_TIME_GEN2: Field = Field::new(0xf0000, 16);
        pub const RX_CFG_CDR_TIME_GEN3: Field = Field::new(0xf00000, 20);
        pub const RX_CFG_LEQ_LOOP_GAIN_GEN1: Field = Field::new(0x3000000, 24);
        pub const RX_CFG_LEQ_LOOP_GAIN_GEN2: Field = Field::new(0xc000000, 26);
        pub const RX_CFG_LEQ_LOOP_GAIN_GEN3: Field = Field::new(0x30000000, 28);
        pub const RX_DCLK_EN_ASRT_TO_ADAPT_HLD: Field = Field::new(0xc0000000, 30);
    }
    pub mod PB1_RX_GLB_CTRL_REG3 {
        use super::Field;
        pub const RX_ADAPT_RST_MODE_GEN1: Field = Field::new(0x18, 3);
        pub const RX_ADAPT_RST_MODE_GEN2: Field = Field::new(0x60, 5);
        pub const RX_ADAPT_RST_MODE_GEN3: Field = Field::new(0x180, 7);
        pub const RX_ADAPT_RST_SUB_MODE: Field = Field::new(0xe00, 9);
        pub const RX_CFG_CDR_FR_EN_GEN1: Field = Field::new(0x1, 0);
        pub const RX_CFG_CDR_FR_EN_GEN2: Field = Field::new(0x2, 1);
        pub const RX_CFG_CDR_FR_EN_GEN3: Field = Field::new(0x4, 2);
        pub const RX_CFG_DFE_TIME_GEN1: Field = Field::new(0xf00000, 20);
        pub const RX_CFG_DFE_TIME_GEN2: Field = Field::new(0xf000000, 24);
        pub const RX_CFG_DFE_TIME_GEN3: Field = Field::new(0xf0000000, 28);
        pub const RX_L0_ENTRY_MODE_GEN1: Field = Field::new(0x3000, 12);
        pub const RX_L0_ENTRY_MODE_GEN2: Field = Field::new(0xc000, 14);
        pub const RX_L0_ENTRY_MODE_GEN3: Field = Field::new(0x30000, 16);
    }
    pub mod PB1_RX_GLB_CTRL_REG4 {
        use super::Field;
        pub const RX_CFG_FOM_BER_GEN1: Field = Field::new(0x7, 0);
        pub const RX_CFG_FOM_BER_GEN2: Field = Field::new(0x38, 3);
        pub const RX_CFG_FOM_BER_GEN3: Field = Field::new(0x1c0, 6);
        pub const RX_CFG_FOM_TIME_GEN1: Field = Field::new(0xf00000, 20);
        pub const RX_CFG_FOM_TIME_GEN2: Field = Field::new(0xf000000, 24);
        pub const RX_CFG_FOM_TIME_GEN3: Field = Field::new(0xf0000000, 28);
        pub const RX_CFG_LEQ_POLE_BYP_VAL_GEN1: Field = Field::new(0xe00, 9);
        pub const RX_CFG_LEQ_POLE_BYP_VAL_GEN2: Field = Field::new(0x7000, 12);
        pub const RX_CFG_LEQ_POLE_BYP_VAL_GEN3: Field = Field::new(0x38000, 15);
    }
    pub mod PB1_RX_GLB_CTRL_REG5 {
        use super::Field;
        pub const RX_ADAPT_AUX_PWRON_MODE: Field = Field::new(0x80000000, 31);
        pub const RX_CFG_LEQ_DCATTN_BYP_VAL_GEN1: Field = Field::new(0x1f, 0);
        pub const RX_CFG_LEQ_DCATTN_BYP_VAL_GEN2: Field = Field::new(0x3e0, 5);
        pub const RX_CFG_LEQ_DCATTN_BYP_VAL_GEN3: Field = Field::new(0x7c00, 10);
        pub const RX_CFG_LEQ_POLE_BYP_EN_GEN1: Field = Field::new(0x8000, 15);
        pub const RX_CFG_LEQ_POLE_BYP_EN_GEN2: Field = Field::new(0x10000, 16);
        pub const RX_CFG_LEQ_POLE_BYP_EN_GEN3: Field = Field::new(0x20000, 17);
        pub const RX_CFG_LEQ_SHUNT_EN_GEN1: Field = Field::new(0x40000, 18);
        pub const RX_CFG_LEQ_SHUNT_EN_GEN2: Field = Field::new(0x80000, 19);
        pub const RX_CFG_LEQ_SHUNT_EN_GEN3: Field = Field::new(0x100000, 20);
        pub const RX_CFG_TERM_MODE_GEN1: Field = Field::new(0x8000000, 27);
        pub const RX_CFG_TERM_MODE_GEN2: Field = Field::new(0x10000000, 28);
        pub const RX_CFG_TERM_MODE_GEN3: Field = Field::new(0x20000000, 29);
    }
    pub mod PB1_RX_GLB_CTRL_REG6 {
        use super::Field;
        pub const RX_ADAPT_HLD_L0S_EARLY_EXIT_DIS: Field = Field::new(0x10000000, 28);
        pub const RX_ADAPT_HLD_L1_DLL_OFF: Field = Field::new(0x20000000, 29);
        pub const RX_AUX_PWRON_LUT_ENTRY_LS2: Field = Field::new(0x8000000, 27);
        pub const RX_CFG_LEQ_TIME_GEN1: Field = Field::new(0xf, 0);
        pub const RX_CFG_LEQ_TIME_GEN2: Field = Field::new(0xf0, 4);
        pub const RX_CFG_LEQ_TIME_GEN3: Field = Field::new(0xf00, 8);
        pub const RX_CFG_OC_TIME_GEN1: Field = Field::new(0xf000, 12);
        pub const RX_CFG_OC_TIME_GEN2: Field = Field::new(0xf0000, 16);
        pub const RX_CFG_OC_TIME_GEN3: Field = Field::new(0xf00000, 20);
        pub const RX_FRONTEND_PWRON_LUT_ENTRY_LS0_CDR_EN_0: Field = Field::new(0x1000000, 24);
        pub const RX_FRONTEND_PWRON_LUT_ENTRY_LS2: Field = Field::new(0x4000000, 26);
    }
    pub mod PB1_RX_GLB_CTRL_REG7 {
        use super::Field;
        pub const RX_CFG_DLL_CPI_SEL_GEN1: Field = Field::new(0x1c0000, 18);
        pub const RX_CFG_DLL_CPI_SEL_GEN2: Field = Field::new(0xe00000, 21);
        pub const RX_CFG_DLL_CPI_SEL_GEN3: Field = Field::new(0x7000000, 24);
        pub const RX_CFG_DLL_FLOCK_DISABLE_GEN1: Field = Field::new(0x8000000, 27);
        pub const RX_CFG_DLL_FLOCK_DISABLE_GEN2: Field = Field::new(0x10000000, 28);
        pub const RX_CFG_DLL_FLOCK_DISABLE_GEN3: Field = Field::new(0x20000000, 29);
        pub const RX_CFG_TH_LOOP_GAIN_GEN1: Field = Field::new(0xf, 0);
        pub const RX_CFG_TH_LOOP_GAIN_GEN2: Field = Field::new(0xf0, 4);
        pub const RX_CFG_TH_LOOP_GAIN_GEN3: Field = Field::new(0xf00, 8);
        pub const RX_DCLK_EN_AFTER_DLL_LOCK: Field = Field::new(0x4000, 14);
        pub const RX_DCLK_EN_LUT_ENTRY_LS0_CDR_EN_0: Field = Field::new(0x1000, 12);
        pub const RX_DCLK_EN_LUT_ENTRY_LS2: Field = Field::new(0x2000, 13);
        pub const RX_DLL_PWRON_LUT_ENTRY_PS2: Field = Field::new(0x20000, 17);
        pub const RX_DLL_PWRON_LUT_ENTRY_PS3: Field = Field::new(0x10000, 16);
    }
    pub mod PB1_RX_GLB_CTRL_REG8 {
        use super::Field;
        pub const RX_DLL_LOCK_TIME: Field = Field::new(0x3, 0);
        pub const RX_DLL_PWRON_IN_RAMPDOWN: Field = Field::new(0x10, 4);
        pub const RX_DLL_SPEEDCHANGE_RESET_TIME: Field = Field::new(0xc, 2);
        pub const RX_FSM_L0S_IF_RX_RDY: Field = Field::new(0x20, 5);
    }
    pub mod PB1_RX_GLB_OVRD_REG0 {
        use super::Field;
        pub const RX_ADAPT_FOM_OVRD_EN: Field = Field::new(0x80000000, 31);
        pub const RX_ADAPT_FOM_OVRD_VAL: Field = Field::new(0x40000000, 30);
        pub const RX_ADAPT_HLD_OVRD_EN: Field = Field::new(0x2, 1);
        pub const RX_ADAPT_HLD_OVRD_VAL: Field = Field::new(0x1, 0);
        pub const RX_ADAPT_RST_OVRD_EN: Field = Field::new(0x8, 3);
        pub const RX_ADAPT_RST_OVRD_VAL: Field = Field::new(0x4, 2);
        pub const RX_AUX_PWRON_OVRD_EN: Field = Field::new(0x20000000, 29);
        pub const RX_AUX_PWRON_OVRD_VAL: Field = Field::new(0x10000000, 28);
        pub const RX_CFG_DCLK_DIV_OVRD_EN: Field = Field::new(0x100, 8);
        pub const RX_CFG_DCLK_DIV_OVRD_VAL: Field = Field::new(0xc0, 6);
        pub const RX_CFG_DLL_FREQ_MODE_OVRD_EN: Field = Field::new(0x400, 10);
        pub const RX_CFG_DLL_FREQ_MODE_OVRD_VAL: Field = Field::new(0x200, 9);
        pub const RX_CFG_PLLCLK_SEL_OVRD_EN: Field = Field::new(0x1000, 12);
        pub const RX_CFG_PLLCLK_SEL_OVRD_VAL: Field = Field::new(0x800, 11);
        pub const RX_CFG_RCLK_DIV_OVRD_EN: Field = Field::new(0x4000, 14);
        pub const RX_CFG_RCLK_DIV_OVRD_VAL: Field = Field::new(0x2000, 13);
        pub const RX_DCLK_EN_OVRD_EN: Field = Field::new(0x10000, 16);
        pub const RX_DCLK_EN_OVRD_VAL: Field = Field::new(0x8000, 15);
        pub const RX_DLL_PWRON_OVRD_EN: Field = Field::new(0x40000, 18);
        pub const RX_DLL_PWRON_OVRD_VAL: Field = Field::new(0x20000, 17);
        pub const RX_FRONTEND_PWRON_OVRD_EN: Field = Field::new(0x100000, 20);
        pub const RX_FRONTEND_PWRON_OVRD_VAL: Field = Field::new(0x80000, 19);
        pub const RX_IDLEDET_PWRON_OVRD_EN: Field = Field::new(0x400000, 22);
        pub const RX_IDLEDET_PWRON_OVRD_VAL: Field = Field::new(0x200000, 21);
    }
    pub mod PB1_RX_GLB_OVRD_REG1 {
        use super::Field;
        pub const RX_ADAPT_TRK_OVRD_EN: Field = Field::new(0x2, 1);
        pub const RX_ADAPT_TRK_OVRD_VAL: Field = Field::new(0x1, 0);
    }
    pub mod PB1_RX_GLB_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const IGNR_ELECIDLEDETEN_CBI_UPDT_L0T3: Field = Field::new(0x10, 4);
        pub const IGNR_ELECIDLEDETEN_CBI_UPDT_L12T15: Field = Field::new(0x80, 7);
        pub const IGNR_ELECIDLEDETEN_CBI_UPDT_L4T7: Field = Field::new(0x20, 5);
        pub const IGNR_ELECIDLEDETEN_CBI_UPDT_L8T11: Field = Field::new(0x40, 6);
        pub const IGNR_ENABLEFOM_CBI_UPDT_L0T3: Field = Field::new(0x1000, 12);
        pub const IGNR_ENABLEFOM_CBI_UPDT_L12T15: Field = Field::new(0x8000, 15);
        pub const IGNR_ENABLEFOM_CBI_UPDT_L4T7: Field = Field::new(0x2000, 13);
        pub const IGNR_ENABLEFOM_CBI_UPDT_L8T11: Field = Field::new(0x4000, 14);
        pub const IGNR_REQUESTFOM_CBI_UPDT_L0T3: Field = Field::new(0x10000, 16);
        pub const IGNR_REQUESTFOM_CBI_UPDT_L12T15: Field = Field::new(0x80000, 19);
        pub const IGNR_REQUESTFOM_CBI_UPDT_L4T7: Field = Field::new(0x20000, 17);
        pub const IGNR_REQUESTFOM_CBI_UPDT_L8T11: Field = Field::new(0x40000, 18);
        pub const IGNR_REQUESTTRK_CBI_UPDT_L0T3: Field = Field::new(0x100, 8);
        pub const IGNR_REQUESTTRK_CBI_UPDT_L12T15: Field = Field::new(0x800, 11);
        pub const IGNR_REQUESTTRK_CBI_UPDT_L4T7: Field = Field::new(0x200, 9);
        pub const IGNR_REQUESTTRK_CBI_UPDT_L8T11: Field = Field::new(0x400, 10);
        pub const IGNR_RESPONSEMODE_CBI_UPDT_L0T3: Field = Field::new(0x100000, 20);
        pub const IGNR_RESPONSEMODE_CBI_UPDT_L12T15: Field = Field::new(0x800000, 23);
        pub const IGNR_RESPONSEMODE_CBI_UPDT_L4T7: Field = Field::new(0x200000, 21);
        pub const IGNR_RESPONSEMODE_CBI_UPDT_L8T11: Field = Field::new(0x400000, 22);
        pub const IGNR_RXPWR_CBI_UPDT_L0T3: Field = Field::new(0x1, 0);
        pub const IGNR_RXPWR_CBI_UPDT_L12T15: Field = Field::new(0x8, 3);
        pub const IGNR_RXPWR_CBI_UPDT_L4T7: Field = Field::new(0x2, 1);
        pub const IGNR_RXPWR_CBI_UPDT_L8T11: Field = Field::new(0x4, 2);
    }
    pub mod PB1_RX_LANE0_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_0: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_0: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_0: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_0: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_0: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE0_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_0: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_0: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_0: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_0: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_0: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_0: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_0: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE10_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_10: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_10: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_10: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_10: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_10: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE10_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_10: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_10: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_10: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_10: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_10: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_10: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_10: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE11_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_11: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_11: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_11: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_11: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_11: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE11_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_11: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_11: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_11: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_11: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_11: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_11: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_11: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE12_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_12: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_12: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_12: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_12: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_12: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE12_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_12: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_12: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_12: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_12: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_12: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_12: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_12: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE13_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_13: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_13: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_13: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_13: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_13: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE13_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_13: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_13: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_13: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_13: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_13: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_13: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_13: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE14_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_14: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_14: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_14: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_14: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_14: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE14_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_14: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_14: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_14: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_14: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_14: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_14: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_14: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE15_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_15: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_15: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_15: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_15: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_15: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE15_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_15: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_15: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_15: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_15: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_15: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_15: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_15: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE1_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_1: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_1: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_1: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_1: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_1: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE1_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_1: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_1: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_1: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_1: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_1: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_1: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_1: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE2_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_2: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_2: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_2: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_2: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_2: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE2_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_2: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_2: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_2: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_2: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_2: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_2: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_2: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE3_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_3: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_3: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_3: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_3: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_3: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE3_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_3: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_3: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_3: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_3: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_3: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_3: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_3: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE4_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_4: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_4: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_4: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_4: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_4: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE4_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_4: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_4: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_4: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_4: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_4: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_4: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_4: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE5_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_5: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_5: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_5: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_5: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_5: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE5_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_5: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_5: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_5: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_5: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_5: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_5: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_5: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE6_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_6: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_6: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_6: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_6: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_6: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE6_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_6: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_6: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_6: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_6: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_6: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_6: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_6: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE7_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_7: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_7: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_7: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_7: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_7: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE7_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_7: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_7: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_7: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_7: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_7: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_7: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_7: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE8_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_8: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_8: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_8: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_8: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_8: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE8_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_8: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_8: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_8: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_8: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_8: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_8: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_8: Field = Field::new(0x7, 0);
    }
    pub mod PB1_RX_LANE9_CTRL_REG0 {
        use super::Field;
        pub const RX_BACKUP_9: Field = Field::new(0xff, 0);
        pub const RX_CFG_OVR_PWRSF_9: Field = Field::new(0x2000, 13);
        pub const RX_DBG_ANALOG_SEL_9: Field = Field::new(0xc00, 10);
        pub const RX_TERM_EN_9: Field = Field::new(0x4000, 14);
        pub const RX_TST_BSCAN_EN_9: Field = Field::new(0x1000, 12);
    }
    pub mod PB1_RX_LANE9_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const ELECIDLEDETEN_9: Field = Field::new(0x8, 3);
        pub const ENABLEFOM_9: Field = Field::new(0x80, 7);
        pub const REQUESTFOM_9: Field = Field::new(0x100, 8);
        pub const REQUESTTRK_9: Field = Field::new(0x40, 6);
        pub const RESPONSEMODE_9: Field = Field::new(0x200, 9);
        pub const RXEYEFOM_9: Field = Field::new(0x3fc00, 10);
        pub const RXPWR_9: Field = Field::new(0x7, 0);
    }
    pub mod PB1_STRAP_GLB_REG0 {
        use super::Field;
        pub const STRAP_CFG_IDLEDET_TH: Field = Field::new(0x60, 5);
        pub const STRAP_DBG_RXDLL_VREG_REF_SEL: Field = Field::new(0x8000, 15);
        pub const STRAP_DBG_RXPI_OFFSET_BYP_VAL: Field = Field::new(0x1e00000, 21);
        pub const STRAP_DBG_RXRDATA_GATING_DISABLE: Field = Field::new(0x100000, 20);
        pub const STRAP_DFT_CALIB_BYPASS: Field = Field::new(0x8, 3);
        pub const STRAP_DFT_RXBSCAN_EN_VAL: Field = Field::new(0x4, 2);
        pub const STRAP_FORCE_LC_PLL_ON: Field = Field::new(0x10, 4);
        pub const STRAP_PLL_CFG_LC_VCO_TUNE: Field = Field::new(0xf0000, 16);
        pub const STRAP_PWRGOOD_OVRD: Field = Field::new(0x4000, 14);
        pub const STRAP_QUICK_SIM_START: Field = Field::new(0x2, 1);
        pub const STRAP_RX_CFG_LEQ_DCATTN_BYP_VAL: Field = Field::new(0xf80, 7);
        pub const STRAP_RX_CFG_OVR_PWRSF: Field = Field::new(0x1000, 12);
        pub const STRAP_RX_TRK_MODE_0_: Field = Field::new(0x2000, 13);
    }
    pub mod PB1_STRAP_GLB_REG1 {
        use super::Field;
        pub const STRAP_RX_ADAPT_RST_MODE: Field = Field::new(0x6, 1);
        pub const STRAP_RX_ADAPT_RST_SUB_ENTRY: Field = Field::new(0x80, 7);
        pub const STRAP_RX_ADAPT_TIME_OUT: Field = Field::new(0x1800, 11);
        pub const STRAP_RX_DLL_RESET_IN_SPDCHG: Field = Field::new(0x400, 10);
        pub const STRAP_RX_EI_FILTER: Field = Field::new(0x60, 5);
        pub const STRAP_RX_L0_ENTRY_MODE: Field = Field::new(0x18, 3);
        pub const STRAP_RX_PS0_RDY_GEN_MODE: Field = Field::new(0x300, 8);
    }
    pub mod PB1_STRAP_GLB_REG2 {
        use super::Field;
        pub const STRAP_BG_SETTLE_TIME: Field = Field::new(0x180, 7);
        pub const STRAP_BPHYC_PLL_RAMP_UP_TIME: Field = Field::new(0x1c, 2);
        pub const STRAP_B_PCB_DIS0: Field = Field::new(0x10000000, 28);
        pub const STRAP_B_PCB_DIS1: Field = Field::new(0x20000000, 29);
        pub const STRAP_B_PCB_DRV_STR: Field = Field::new(0xc0000000, 30);
        pub const STRAP_IMPCAL_SETTLE_TIME: Field = Field::new(0x60, 5);
        pub const STRAP_TX_CMDET_TIME: Field = Field::new(0x600, 9);
        pub const STRAP_TX_STARTUP_TIME: Field = Field::new(0x1800, 11);
    }
    pub mod PB1_STRAP_PIN_REG0 {
        use super::Field;
        pub const STRAP_TX_DEEMPH_EN: Field = Field::new(0x2, 1);
        pub const STRAP_TX_FULL_SWING: Field = Field::new(0x4, 2);
    }
    pub mod PB1_STRAP_PLL_REG0 {
        use super::Field;
        pub const STRAP_PLL_CFG_LC_BW_CNTRL: Field = Field::new(0xe, 1);
        pub const STRAP_PLL_CFG_LC_LF_CNTRL: Field = Field::new(0x1ff0, 4);
        pub const STRAP_PLL_CFG_RO_BW_CNTRL: Field = Field::new(0xff0000, 16);
        pub const STRAP_PLL_CFG_RO_VTOI_BIAS_CNTRL_DIS: Field = Field::new(0x8000, 15);
        pub const STRAP_PLL_STRAP_SEL: Field = Field::new(0x1000000, 24);
        pub const STRAP_TX_RXDET_X1_SSF: Field = Field::new(0x2000, 13);
    }
    pub mod PB1_STRAP_RX_REG0 {
        use super::Field;
        pub const STRAP_BG_CFG_LC_REG_VREF0_SEL: Field = Field::new(0x300, 8);
        pub const STRAP_BG_CFG_LC_REG_VREF1_SEL: Field = Field::new(0xc00, 10);
        pub const STRAP_DBG_RXPI_OFFSET_BYP_EN: Field = Field::new(0x40, 6);
        pub const STRAP_RX_CFG_CDR_TIME: Field = Field::new(0xf000, 12);
        pub const STRAP_RX_CFG_DLL_FLOCK_DISABLE: Field = Field::new(0x20, 5);
        pub const STRAP_RX_CFG_FOM_TIME: Field = Field::new(0xf0000, 16);
        pub const STRAP_RX_CFG_LEQ_DCATTN_BYP_DIS: Field = Field::new(0x80, 7);
        pub const STRAP_RX_CFG_LEQ_TIME: Field = Field::new(0xf00000, 20);
        pub const STRAP_RX_CFG_OC_TIME: Field = Field::new(0xf000000, 24);
        pub const STRAP_RX_CFG_TERM_MODE: Field = Field::new(0x80000000, 31);
        pub const STRAP_RX_CFG_TH_LOOP_GAIN: Field = Field::new(0x1e, 1);
        pub const STRAP_TX_CFG_RPTR_RST_VAL: Field = Field::new(0x70000000, 28);
    }
    pub mod PB1_STRAP_RX_REG1 {
        use super::Field;
        pub const STRAP_BG_CFG_RO_REG_VREF_SEL: Field = Field::new(0x60, 5);
        pub const STRAP_RX_CFG_ADAPT_MODE: Field = Field::new(0x1ff8000, 15);
        pub const STRAP_RX_CFG_CDR_PH_GAIN: Field = Field::new(0x7800, 11);
        pub const STRAP_RX_CFG_CDR_PI_STPSZ: Field = Field::new(0x2, 1);
        pub const STRAP_RX_CFG_DFE_TIME: Field = Field::new(0x1e000000, 25);
        pub const STRAP_RX_CFG_LEQ_LOOP_GAIN: Field = Field::new(0x60000000, 29);
        pub const STRAP_RX_CFG_LEQ_POLE_BYP_DIS: Field = Field::new(0x80, 7);
        pub const STRAP_RX_CFG_LEQ_POLE_BYP_VAL: Field = Field::new(0x700, 8);
        pub const STRAP_RX_CFG_LEQ_SHUNT_DIS: Field = Field::new(0x80000000, 31);
        pub const STRAP_TX_DEEMPH_PRSHT_STNG: Field = Field::new(0x1c, 2);
    }
    pub mod PB1_STRAP_TX_REG0 {
        use super::Field;
        pub const STRAP_RX_TRK_MODE_1_: Field = Field::new(0x20000000, 29);
        pub const STRAP_TX_CFG_DRV0_EN: Field = Field::new(0x1e, 1);
        pub const STRAP_TX_CFG_DRV0_TAP_SEL: Field = Field::new(0x1e0, 5);
        pub const STRAP_TX_CFG_DRV1_EN: Field = Field::new(0x3e00, 9);
        pub const STRAP_TX_CFG_DRV1_TAP_SEL: Field = Field::new(0x7c000, 14);
        pub const STRAP_TX_CFG_DRV2_EN: Field = Field::new(0x780000, 19);
        pub const STRAP_TX_CFG_DRV2_TAP_SEL: Field = Field::new(0x7800000, 23);
        pub const STRAP_TX_CFG_DRVX_EN: Field = Field::new(0x8000000, 27);
        pub const STRAP_TX_CFG_DRVX_TAP_SEL: Field = Field::new(0x10000000, 28);
        pub const STRAP_TX_CFG_SWING_BOOST_EN: Field = Field::new(0x40000000, 30);
    }
    pub mod PB1_TX_GLB_COEFF_ACCEPT_TABLE_REG0 {
        use super::Field;
        pub const ACCEPT_ENTRY_0: Field = Field::new(0x1, 0);
        pub const ACCEPT_ENTRY_1: Field = Field::new(0x2, 1);
        pub const ACCEPT_ENTRY_10: Field = Field::new(0x400, 10);
        pub const ACCEPT_ENTRY_11: Field = Field::new(0x800, 11);
        pub const ACCEPT_ENTRY_12: Field = Field::new(0x1000, 12);
        pub const ACCEPT_ENTRY_13: Field = Field::new(0x2000, 13);
        pub const ACCEPT_ENTRY_14: Field = Field::new(0x4000, 14);
        pub const ACCEPT_ENTRY_15: Field = Field::new(0x8000, 15);
        pub const ACCEPT_ENTRY_16: Field = Field::new(0x10000, 16);
        pub const ACCEPT_ENTRY_17: Field = Field::new(0x20000, 17);
        pub const ACCEPT_ENTRY_18: Field = Field::new(0x40000, 18);
        pub const ACCEPT_ENTRY_19: Field = Field::new(0x80000, 19);
        pub const ACCEPT_ENTRY_2: Field = Field::new(0x4, 2);
        pub const ACCEPT_ENTRY_20: Field = Field::new(0x100000, 20);
        pub const ACCEPT_ENTRY_21: Field = Field::new(0x200000, 21);
        pub const ACCEPT_ENTRY_22: Field = Field::new(0x400000, 22);
        pub const ACCEPT_ENTRY_23: Field = Field::new(0x800000, 23);
        pub const ACCEPT_ENTRY_24: Field = Field::new(0x1000000, 24);
        pub const ACCEPT_ENTRY_25: Field = Field::new(0x2000000, 25);
        pub const ACCEPT_ENTRY_26: Field = Field::new(0x4000000, 26);
        pub const ACCEPT_ENTRY_27: Field = Field::new(0x8000000, 27);
        pub const ACCEPT_ENTRY_28: Field = Field::new(0x10000000, 28);
        pub const ACCEPT_ENTRY_29: Field = Field::new(0x20000000, 29);
        pub const ACCEPT_ENTRY_3: Field = Field::new(0x8, 3);
        pub const ACCEPT_ENTRY_30: Field = Field::new(0x40000000, 30);
        pub const ACCEPT_ENTRY_31: Field = Field::new(0x80000000, 31);
        pub const ACCEPT_ENTRY_4: Field = Field::new(0x10, 4);
        pub const ACCEPT_ENTRY_5: Field = Field::new(0x20, 5);
        pub const ACCEPT_ENTRY_6: Field = Field::new(0x40, 6);
        pub const ACCEPT_ENTRY_7: Field = Field::new(0x80, 7);
        pub const ACCEPT_ENTRY_8: Field = Field::new(0x100, 8);
        pub const ACCEPT_ENTRY_9: Field = Field::new(0x200, 9);
    }
    pub mod PB1_TX_GLB_COEFF_ACCEPT_TABLE_REG1 {
        use super::Field;
        pub const ACCEPT_ENTRY_32: Field = Field::new(0x1, 0);
        pub const ACCEPT_ENTRY_33: Field = Field::new(0x2, 1);
        pub const ACCEPT_ENTRY_34: Field = Field::new(0x4, 2);
        pub const ACCEPT_ENTRY_35: Field = Field::new(0x8, 3);
        pub const ACCEPT_ENTRY_36: Field = Field::new(0x10, 4);
        pub const ACCEPT_ENTRY_37: Field = Field::new(0x20, 5);
        pub const ACCEPT_ENTRY_38: Field = Field::new(0x40, 6);
        pub const ACCEPT_ENTRY_39: Field = Field::new(0x80, 7);
        pub const ACCEPT_ENTRY_40: Field = Field::new(0x100, 8);
        pub const ACCEPT_ENTRY_41: Field = Field::new(0x200, 9);
        pub const ACCEPT_ENTRY_42: Field = Field::new(0x400, 10);
        pub const ACCEPT_ENTRY_43: Field = Field::new(0x800, 11);
        pub const ACCEPT_ENTRY_44: Field = Field::new(0x1000, 12);
        pub const ACCEPT_ENTRY_45: Field = Field::new(0x2000, 13);
        pub const ACCEPT_ENTRY_46: Field = Field::new(0x4000, 14);
        pub const ACCEPT_ENTRY_47: Field = Field::new(0x8000, 15);
        pub const ACCEPT_ENTRY_48: Field = Field::new(0x10000, 16);
        pub const ACCEPT_ENTRY_49: Field = Field::new(0x20000, 17);
        pub const ACCEPT_ENTRY_50: Field = Field::new(0x40000, 18);
        pub const ACCEPT_ENTRY_51: Field = Field::new(0x80000, 19);
        pub const ACCEPT_ENTRY_52: Field = Field::new(0x100000, 20);
        pub const ACCEPT_ENTRY_53: Field = Field::new(0x200000, 21);
        pub const ACCEPT_ENTRY_54: Field = Field::new(0x400000, 22);
        pub const ACCEPT_ENTRY_55: Field = Field::new(0x800000, 23);
        pub const ACCEPT_ENTRY_56: Field = Field::new(0x1000000, 24);
        pub const ACCEPT_ENTRY_57: Field = Field::new(0x2000000, 25);
        pub const ACCEPT_ENTRY_58: Field = Field::new(0x4000000, 26);
        pub const ACCEPT_ENTRY_59: Field = Field::new(0x8000000, 27);
        pub const ACCEPT_ENTRY_60: Field = Field::new(0x10000000, 28);
        pub const ACCEPT_ENTRY_61: Field = Field::new(0x20000000, 29);
        pub const ACCEPT_ENTRY_62: Field = Field::new(0x40000000, 30);
        pub const ACCEPT_ENTRY_63: Field = Field::new(0x80000000, 31);
    }
    pub mod PB1_TX_GLB_COEFF_ACCEPT_TABLE_REG2 {
        use super::Field;
        pub const ACCEPT_ENTRY_64: Field = Field::new(0x1, 0);
        pub const ACCEPT_ENTRY_65: Field = Field::new(0x2, 1);
        pub const ACCEPT_ENTRY_66: Field = Field::new(0x4, 2);
        pub const ACCEPT_ENTRY_67: Field = Field::new(0x8, 3);
        pub const ACCEPT_ENTRY_68: Field = Field::new(0x10, 4);
        pub const ACCEPT_ENTRY_69: Field = Field::new(0x20, 5);
        pub const ACCEPT_ENTRY_70: Field = Field::new(0x40, 6);
        pub const ACCEPT_ENTRY_71: Field = Field::new(0x80, 7);
        pub const ACCEPT_ENTRY_72: Field = Field::new(0x100, 8);
        pub const ACCEPT_ENTRY_73: Field = Field::new(0x200, 9);
        pub const ACCEPT_ENTRY_74: Field = Field::new(0x400, 10);
        pub const ACCEPT_ENTRY_75: Field = Field::new(0x800, 11);
        pub const ACCEPT_ENTRY_76: Field = Field::new(0x1000, 12);
        pub const ACCEPT_ENTRY_77: Field = Field::new(0x2000, 13);
        pub const ACCEPT_ENTRY_78: Field = Field::new(0x4000, 14);
        pub const ACCEPT_ENTRY_79: Field = Field::new(0x8000, 15);
        pub const ACCEPT_ENTRY_80: Field = Field::new(0x10000, 16);
        pub const ACCEPT_ENTRY_81: Field = Field::new(0x20000, 17);
        pub const ACCEPT_ENTRY_82: Field = Field::new(0x40000, 18);
        pub const ACCEPT_ENTRY_83: Field = Field::new(0x80000, 19);
        pub const ACCEPT_ENTRY_84: Field = Field::new(0x100000, 20);
        pub const ACCEPT_ENTRY_85: Field = Field::new(0x200000, 21);
        pub const ACCEPT_ENTRY_86: Field = Field::new(0x400000, 22);
        pub const ACCEPT_ENTRY_87: Field = Field::new(0x800000, 23);
        pub const ACCEPT_ENTRY_88: Field = Field::new(0x1000000, 24);
        pub const ACCEPT_ENTRY_89: Field = Field::new(0x2000000, 25);
        pub const ACCEPT_ENTRY_90: Field = Field::new(0x4000000, 26);
        pub const ACCEPT_ENTRY_91: Field = Field::new(0x8000000, 27);
        pub const ACCEPT_ENTRY_92: Field = Field::new(0x10000000, 28);
        pub const ACCEPT_ENTRY_93: Field = Field::new(0x20000000, 29);
        pub const ACCEPT_ENTRY_94: Field = Field::new(0x40000000, 30);
        pub const ACCEPT_ENTRY_95: Field = Field::new(0x80000000, 31);
    }
    pub mod PB1_TX_GLB_COEFF_ACCEPT_TABLE_REG3 {
        use super::Field;
        pub const ACCEPT_ENTRY_100: Field = Field::new(0x10, 4);
        pub const ACCEPT_ENTRY_101: Field = Field::new(0x20, 5);
        pub const ACCEPT_ENTRY_102: Field = Field::new(0x40, 6);
        pub const ACCEPT_ENTRY_103: Field = Field::new(0x80, 7);
        pub const ACCEPT_ENTRY_104: Field = Field::new(0x100, 8);
        pub const ACCEPT_ENTRY_105: Field = Field::new(0x200, 9);
        pub const ACCEPT_ENTRY_106: Field = Field::new(0x400, 10);
        pub const ACCEPT_ENTRY_107: Field = Field::new(0x800, 11);
        pub const ACCEPT_ENTRY_108: Field = Field::new(0x1000, 12);
        pub const ACCEPT_ENTRY_109: Field = Field::new(0x2000, 13);
        pub const ACCEPT_ENTRY_96: Field = Field::new(0x1, 0);
        pub const ACCEPT_ENTRY_97: Field = Field::new(0x2, 1);
        pub const ACCEPT_ENTRY_98: Field = Field::new(0x4, 2);
        pub const ACCEPT_ENTRY_99: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_GLB_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_RPTR_RST_VAL_GEN1: Field = Field::new(0x700, 8);
        pub const TX_CFG_RPTR_RST_VAL_GEN2: Field = Field::new(0x3800, 11);
        pub const TX_CFG_RPTR_RST_VAL_GEN3: Field = Field::new(0x1c000, 14);
        pub const TX_COEFF_ROUND_DIR_VER: Field = Field::new(0x400000, 22);
        pub const TX_COEFF_ROUND_EN: Field = Field::new(0x200000, 21);
        pub const TX_DATA_CLK_GATING: Field = Field::new(0x80000, 19);
        pub const TX_DCLK_EN_LSX_ALWAYS_ON: Field = Field::new(0x800000, 23);
        pub const TX_DRV_DATA_ASRT_DLY_VAL: Field = Field::new(0x7, 0);
        pub const TX_DRV_DATA_DSRT_DLY_VAL: Field = Field::new(0x38, 3);
        pub const TX_FRONTEND_PWRON_IN_PS4: Field = Field::new(0x1000000, 24);
        pub const TX_PRESET_TABLE_BYPASS: Field = Field::new(0x100000, 20);
        pub const TX_STAGGER_CTRL: Field = Field::new(0x60000, 17);
    }
    pub mod PB1_TX_GLB_LANE_SKEW_CTRL {
        use super::Field;
        pub const TX_CFG_GROUPX16_EN_L0T15: Field = Field::new(0x40000000, 30);
        pub const TX_CFG_GROUPX1_EN_0: Field = Field::new(0x1, 0);
        pub const TX_CFG_GROUPX1_EN_1: Field = Field::new(0x2, 1);
        pub const TX_CFG_GROUPX1_EN_10: Field = Field::new(0x400, 10);
        pub const TX_CFG_GROUPX1_EN_11: Field = Field::new(0x800, 11);
        pub const TX_CFG_GROUPX1_EN_12: Field = Field::new(0x1000, 12);
        pub const TX_CFG_GROUPX1_EN_13: Field = Field::new(0x2000, 13);
        pub const TX_CFG_GROUPX1_EN_14: Field = Field::new(0x4000, 14);
        pub const TX_CFG_GROUPX1_EN_15: Field = Field::new(0x8000, 15);
        pub const TX_CFG_GROUPX1_EN_2: Field = Field::new(0x4, 2);
        pub const TX_CFG_GROUPX1_EN_3: Field = Field::new(0x8, 3);
        pub const TX_CFG_GROUPX1_EN_4: Field = Field::new(0x10, 4);
        pub const TX_CFG_GROUPX1_EN_5: Field = Field::new(0x20, 5);
        pub const TX_CFG_GROUPX1_EN_6: Field = Field::new(0x40, 6);
        pub const TX_CFG_GROUPX1_EN_7: Field = Field::new(0x80, 7);
        pub const TX_CFG_GROUPX1_EN_8: Field = Field::new(0x100, 8);
        pub const TX_CFG_GROUPX1_EN_9: Field = Field::new(0x200, 9);
        pub const TX_CFG_GROUPX2_EN_L0T1: Field = Field::new(0x10000, 16);
        pub const TX_CFG_GROUPX2_EN_L10T11: Field = Field::new(0x200000, 21);
        pub const TX_CFG_GROUPX2_EN_L12T13: Field = Field::new(0x400000, 22);
        pub const TX_CFG_GROUPX2_EN_L14T15: Field = Field::new(0x800000, 23);
        pub const TX_CFG_GROUPX2_EN_L2T3: Field = Field::new(0x20000, 17);
        pub const TX_CFG_GROUPX2_EN_L4T5: Field = Field::new(0x40000, 18);
        pub const TX_CFG_GROUPX2_EN_L6T7: Field = Field::new(0x80000, 19);
        pub const TX_CFG_GROUPX2_EN_L8T9: Field = Field::new(0x100000, 20);
        pub const TX_CFG_GROUPX4_EN_L0T3: Field = Field::new(0x1000000, 24);
        pub const TX_CFG_GROUPX4_EN_L12T15: Field = Field::new(0x8000000, 27);
        pub const TX_CFG_GROUPX4_EN_L4T7: Field = Field::new(0x2000000, 25);
        pub const TX_CFG_GROUPX4_EN_L8T11: Field = Field::new(0x4000000, 26);
        pub const TX_CFG_GROUPX8_EN_L0T7: Field = Field::new(0x10000000, 28);
        pub const TX_CFG_GROUPX8_EN_L8T15: Field = Field::new(0x20000000, 29);
    }
    pub mod PB1_TX_GLB_OVRD_REG0 {
        use super::Field;
        pub const TX_CFG_DCLK_DIV_OVRD_EN: Field = Field::new(0x8, 3);
        pub const TX_CFG_DCLK_DIV_OVRD_VAL: Field = Field::new(0x7, 0);
        pub const TX_CFG_DRV0_EN_GEN1_OVRD_VAL: Field = Field::new(0xf0, 4);
        pub const TX_CFG_DRV0_EN_OVRD_EN: Field = Field::new(0x100, 8);
        pub const TX_CFG_DRV0_TAP_SEL_GEN1_OVRD_VAL: Field = Field::new(0x1e00, 9);
        pub const TX_CFG_DRV0_TAP_SEL_OVRD_EN: Field = Field::new(0x2000, 13);
        pub const TX_CFG_DRV1_EN_GEN1_OVRD_VAL: Field = Field::new(0x7c000, 14);
        pub const TX_CFG_DRV1_EN_OVRD_EN: Field = Field::new(0x80000, 19);
        pub const TX_CFG_DRV1_TAP_SEL_GEN1_OVRD_VAL: Field = Field::new(0x1f00000, 20);
        pub const TX_CFG_DRV1_TAP_SEL_OVRD_EN: Field = Field::new(0x2000000, 25);
        pub const TX_CFG_DRV2_EN_GEN1_OVRD_VAL: Field = Field::new(0x3c000000, 26);
        pub const TX_CFG_DRV2_EN_OVRD_EN: Field = Field::new(0x40000000, 30);
    }
    pub mod PB1_TX_GLB_OVRD_REG1 {
        use super::Field;
        pub const TX_CFG_DRV2_TAP_SEL_GEN1_OVRD_VAL: Field = Field::new(0xf, 0);
        pub const TX_CFG_DRV2_TAP_SEL_OVRD_EN: Field = Field::new(0x10, 4);
        pub const TX_CFG_DRVX_EN_GEN1_OVRD_VAL: Field = Field::new(0x20, 5);
        pub const TX_CFG_DRVX_EN_OVRD_EN: Field = Field::new(0x40, 6);
        pub const TX_CFG_DRVX_TAP_SEL_GEN1_OVRD_VAL: Field = Field::new(0x80, 7);
        pub const TX_CFG_DRVX_TAP_SEL_OVRD_EN: Field = Field::new(0x100, 8);
        pub const TX_CFG_PLLCLK_SEL_OVRD_EN: Field = Field::new(0x400, 10);
        pub const TX_CFG_PLLCLK_SEL_OVRD_VAL: Field = Field::new(0x200, 9);
        pub const TX_CFG_TCLK_DIV_OVRD_EN: Field = Field::new(0x1000, 12);
        pub const TX_CFG_TCLK_DIV_OVRD_VAL: Field = Field::new(0x800, 11);
        pub const TX_CMDET_EN_OVRD_EN: Field = Field::new(0x4000, 14);
        pub const TX_CMDET_EN_OVRD_VAL: Field = Field::new(0x2000, 13);
        pub const TX_DATA_IN_OVRD_EN: Field = Field::new(0x2000000, 25);
        pub const TX_DATA_IN_OVRD_VAL: Field = Field::new(0x1ff8000, 15);
        pub const TX_RPTR_RSTN_OVRD_EN: Field = Field::new(0x8000000, 27);
        pub const TX_RPTR_RSTN_OVRD_VAL: Field = Field::new(0x4000000, 26);
        pub const TX_RXDET_EN_OVRD_EN: Field = Field::new(0x20000000, 29);
        pub const TX_RXDET_EN_OVRD_VAL: Field = Field::new(0x10000000, 28);
        pub const TX_WPTR_RSTN_OVRD_EN: Field = Field::new(0x80000000, 31);
        pub const TX_WPTR_RSTN_OVRD_VAL: Field = Field::new(0x40000000, 30);
    }
    pub mod PB1_TX_GLB_OVRD_REG2 {
        use super::Field;
        pub const TX_CFG_DRV0_EN_GEN2_OVRD_VAL: Field = Field::new(0xf000, 12);
        pub const TX_CFG_DRV0_TAP_SEL_GEN2_OVRD_VAL: Field = Field::new(0xf0000, 16);
        pub const TX_CFG_DRV1_EN_GEN2_OVRD_VAL: Field = Field::new(0x1f00000, 20);
        pub const TX_CFG_DRV1_TAP_SEL_GEN2_OVRD_VAL: Field = Field::new(0x3e000000, 25);
        pub const TX_CFG_GROUPX16_EN_OVRD_EN: Field = Field::new(0x800, 11);
        pub const TX_CFG_GROUPX16_EN_OVRD_VAL: Field = Field::new(0x400, 10);
        pub const TX_CFG_GROUPX1_EN_OVRD_EN: Field = Field::new(0x8, 3);
        pub const TX_CFG_GROUPX1_EN_OVRD_VAL: Field = Field::new(0x4, 2);
        pub const TX_CFG_GROUPX2_EN_OVRD_EN: Field = Field::new(0x20, 5);
        pub const TX_CFG_GROUPX2_EN_OVRD_VAL: Field = Field::new(0x10, 4);
        pub const TX_CFG_GROUPX4_EN_OVRD_EN: Field = Field::new(0x80, 7);
        pub const TX_CFG_GROUPX4_EN_OVRD_VAL: Field = Field::new(0x40, 6);
        pub const TX_CFG_GROUPX8_EN_OVRD_EN: Field = Field::new(0x200, 9);
        pub const TX_CFG_GROUPX8_EN_OVRD_VAL: Field = Field::new(0x100, 8);
        pub const TX_WRITE_EN_OVRD_EN: Field = Field::new(0x2, 1);
        pub const TX_WRITE_EN_OVRD_VAL: Field = Field::new(0x1, 0);
    }
    pub mod PB1_TX_GLB_OVRD_REG3 {
        use super::Field;
        pub const TX_CFG_DRV0_EN_GEN3_OVRD_VAL: Field = Field::new(0x3c00, 10);
        pub const TX_CFG_DRV0_TAP_SEL_GEN3_OVRD_VAL: Field = Field::new(0x3c000, 14);
        pub const TX_CFG_DRV1_EN_GEN3_OVRD_VAL: Field = Field::new(0x7c0000, 18);
        pub const TX_CFG_DRV1_TAP_SEL_GEN3_OVRD_VAL: Field = Field::new(0xf800000, 23);
        pub const TX_CFG_DRV2_EN_GEN2_OVRD_VAL: Field = Field::new(0xf, 0);
        pub const TX_CFG_DRV2_EN_GEN3_OVRD_VAL: Field = Field::new(0xf0000000, 28);
        pub const TX_CFG_DRV2_TAP_SEL_GEN2_OVRD_VAL: Field = Field::new(0xf0, 4);
        pub const TX_CFG_DRVX_EN_GEN2_OVRD_VAL: Field = Field::new(0x100, 8);
        pub const TX_CFG_DRVX_TAP_SEL_GEN2_OVRD_VAL: Field = Field::new(0x200, 9);
    }
    pub mod PB1_TX_GLB_OVRD_REG4 {
        use super::Field;
        pub const TX_CFG_DRV2_TAP_SEL_GEN3_OVRD_VAL: Field = Field::new(0xf, 0);
        pub const TX_CFG_DRVX_EN_GEN3_OVRD_VAL: Field = Field::new(0x10, 4);
        pub const TX_CFG_DRVX_TAP_SEL_GEN3_OVRD_VAL: Field = Field::new(0x20, 5);
    }
    pub mod PB1_TX_GLB_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const IGNR_COEFFICIENTID_CBI_UPDT_L0T3: Field = Field::new(0x100, 8);
        pub const IGNR_COEFFICIENTID_CBI_UPDT_L12T15: Field = Field::new(0x800, 11);
        pub const IGNR_COEFFICIENTID_CBI_UPDT_L4T7: Field = Field::new(0x200, 9);
        pub const IGNR_COEFFICIENTID_CBI_UPDT_L8T11: Field = Field::new(0x400, 10);
        pub const IGNR_COEFFICIENT_CBI_UPDT_L0T3: Field = Field::new(0x1000, 12);
        pub const IGNR_COEFFICIENT_CBI_UPDT_L12T15: Field = Field::new(0x8000, 15);
        pub const IGNR_COEFFICIENT_CBI_UPDT_L4T7: Field = Field::new(0x2000, 13);
        pub const IGNR_COEFFICIENT_CBI_UPDT_L8T11: Field = Field::new(0x4000, 14);
        pub const IGNR_TXPWR_CBI_UPDT_L0T3: Field = Field::new(0x1, 0);
        pub const IGNR_TXPWR_CBI_UPDT_L12T15: Field = Field::new(0x8, 3);
        pub const IGNR_TXPWR_CBI_UPDT_L4T7: Field = Field::new(0x2, 1);
        pub const IGNR_TXPWR_CBI_UPDT_L8T11: Field = Field::new(0x4, 2);
    }
    pub mod PB1_TX_LANE0_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_0: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_0: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_0: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_0: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE0_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_0: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_0: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_0: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_0: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_0: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_0: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_0: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_0: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE0_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_0: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_0: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_0: Field = Field::new(0x80, 7);
        pub const TXMARG_0: Field = Field::new(0x70, 4);
        pub const TXPWR_0: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE10_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_10: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_10: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_10: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_10: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE10_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_10: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_10: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_10: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_10: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_10: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_10: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_10: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_10: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE10_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_10: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_10: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_10: Field = Field::new(0x80, 7);
        pub const TXMARG_10: Field = Field::new(0x70, 4);
        pub const TXPWR_10: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE11_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_11: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_11: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_11: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_11: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE11_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_11: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_11: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_11: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_11: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_11: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_11: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_11: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_11: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE11_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_11: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_11: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_11: Field = Field::new(0x80, 7);
        pub const TXMARG_11: Field = Field::new(0x70, 4);
        pub const TXPWR_11: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE12_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_12: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_12: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_12: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_12: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE12_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_12: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_12: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_12: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_12: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_12: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_12: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_12: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_12: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE12_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_12: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_12: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_12: Field = Field::new(0x80, 7);
        pub const TXMARG_12: Field = Field::new(0x70, 4);
        pub const TXPWR_12: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE13_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_13: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_13: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_13: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_13: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE13_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_13: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_13: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_13: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_13: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_13: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_13: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_13: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_13: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE13_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_13: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_13: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_13: Field = Field::new(0x80, 7);
        pub const TXMARG_13: Field = Field::new(0x70, 4);
        pub const TXPWR_13: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE14_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_14: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_14: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_14: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_14: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE14_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_14: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_14: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_14: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_14: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_14: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_14: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_14: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_14: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE14_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_14: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_14: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_14: Field = Field::new(0x80, 7);
        pub const TXMARG_14: Field = Field::new(0x70, 4);
        pub const TXPWR_14: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE15_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_15: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_15: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_15: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_15: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE15_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_15: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_15: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_15: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_15: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_15: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_15: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_15: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_15: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE15_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_15: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_15: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_15: Field = Field::new(0x80, 7);
        pub const TXMARG_15: Field = Field::new(0x70, 4);
        pub const TXPWR_15: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE1_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_1: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_1: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_1: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_1: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE1_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_1: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_1: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_1: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_1: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_1: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_1: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_1: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_1: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE1_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_1: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_1: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_1: Field = Field::new(0x80, 7);
        pub const TXMARG_1: Field = Field::new(0x70, 4);
        pub const TXPWR_1: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE2_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_2: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_2: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_2: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_2: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE2_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_2: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_2: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_2: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_2: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_2: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_2: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_2: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_2: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE2_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_2: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_2: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_2: Field = Field::new(0x80, 7);
        pub const TXMARG_2: Field = Field::new(0x70, 4);
        pub const TXPWR_2: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE3_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_3: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_3: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_3: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_3: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE3_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_3: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_3: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_3: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_3: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_3: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_3: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_3: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_3: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE3_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_3: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_3: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_3: Field = Field::new(0x80, 7);
        pub const TXMARG_3: Field = Field::new(0x70, 4);
        pub const TXPWR_3: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE4_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_4: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_4: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_4: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_4: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE4_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_4: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_4: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_4: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_4: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_4: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_4: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_4: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_4: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE4_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_4: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_4: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_4: Field = Field::new(0x80, 7);
        pub const TXMARG_4: Field = Field::new(0x70, 4);
        pub const TXPWR_4: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE5_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_5: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_5: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_5: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_5: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE5_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_5: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_5: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_5: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_5: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_5: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_5: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_5: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_5: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE5_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_5: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_5: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_5: Field = Field::new(0x80, 7);
        pub const TXMARG_5: Field = Field::new(0x70, 4);
        pub const TXPWR_5: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE6_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_6: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_6: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_6: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_6: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE6_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_6: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_6: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_6: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_6: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_6: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_6: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_6: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_6: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE6_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_6: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_6: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_6: Field = Field::new(0x80, 7);
        pub const TXMARG_6: Field = Field::new(0x70, 4);
        pub const TXPWR_6: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE7_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_7: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_7: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_7: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_7: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE7_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_7: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_7: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_7: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_7: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_7: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_7: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_7: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_7: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE7_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_7: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_7: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_7: Field = Field::new(0x80, 7);
        pub const TXMARG_7: Field = Field::new(0x70, 4);
        pub const TXPWR_7: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE8_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_8: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_8: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_8: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_8: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE8_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_8: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_8: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_8: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_8: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_8: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_8: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_8: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_8: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE8_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_8: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_8: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_8: Field = Field::new(0x80, 7);
        pub const TXMARG_8: Field = Field::new(0x70, 4);
        pub const TXPWR_8: Field = Field::new(0x7, 0);
    }
    pub mod PB1_TX_LANE9_CTRL_REG0 {
        use super::Field;
        pub const TX_CFG_DISPCLK_MODE_9: Field = Field::new(0x1, 0);
        pub const TX_CFG_INV_DATA_9: Field = Field::new(0x2, 1);
        pub const TX_CFG_SWING_BOOST_EN_9: Field = Field::new(0x4, 2);
        pub const TX_DBG_PRBS_EN_9: Field = Field::new(0x8, 3);
    }
    pub mod PB1_TX_LANE9_OVRD_REG0 {
        use super::Field;
        pub const TX_DCLK_EN_OVRD_EN_9: Field = Field::new(0x2, 1);
        pub const TX_DCLK_EN_OVRD_VAL_9: Field = Field::new(0x1, 0);
        pub const TX_DRV_DATA_EN_OVRD_EN_9: Field = Field::new(0x8, 3);
        pub const TX_DRV_DATA_EN_OVRD_VAL_9: Field = Field::new(0x4, 2);
        pub const TX_DRV_PWRON_OVRD_EN_9: Field = Field::new(0x20, 5);
        pub const TX_DRV_PWRON_OVRD_VAL_9: Field = Field::new(0x10, 4);
        pub const TX_FRONTEND_PWRON_OVRD_EN_9: Field = Field::new(0x80, 7);
        pub const TX_FRONTEND_PWRON_OVRD_VAL_9: Field = Field::new(0x40, 6);
    }
    pub mod PB1_TX_LANE9_SCI_STAT_OVRD_REG0 {
        use super::Field;
        pub const COEFFICIENTID_9: Field = Field::new(0x300, 8);
        pub const COEFFICIENT_9: Field = Field::new(0xfc00, 10);
        pub const DEEMPH_9: Field = Field::new(0x80, 7);
        pub const TXMARG_9: Field = Field::new(0x70, 4);
        pub const TXPWR_9: Field = Field::new(0x7, 0);
    }
    pub mod PCIEMSIX_PBA {
        use super::Field;
        pub const MSIX_PENDING_BITS: Field = Field::new(0xf, 0);
    }
    pub mod PCIEMSIX_VECT0_ADDR_HI {
        use super::Field;
        pub const MSG_ADDR_HI: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIEMSIX_VECT0_ADDR_LO {
        use super::Field;
        pub const MSG_ADDR_LO: Field = Field::new(0xfffffffc, 2);
    }
    pub mod PCIEMSIX_VECT0_CONTROL {
        use super::Field;
        pub const MASK_BIT: Field = Field::new(0x1, 0);
    }
    pub mod PCIEMSIX_VECT0_MSG_DATA {
        use super::Field;
        pub const MSG_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIEMSIX_VECT1_ADDR_HI {
        use super::Field;
        pub const MSG_ADDR_HI: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIEMSIX_VECT1_ADDR_LO {
        use super::Field;
        pub const MSG_ADDR_LO: Field = Field::new(0xfffffffc, 2);
    }
    pub mod PCIEMSIX_VECT1_CONTROL {
        use super::Field;
        pub const MASK_BIT: Field = Field::new(0x1, 0);
    }
    pub mod PCIEMSIX_VECT1_MSG_DATA {
        use super::Field;
        pub const MSG_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIEMSIX_VECT2_ADDR_HI {
        use super::Field;
        pub const MSG_ADDR_HI: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIEMSIX_VECT2_ADDR_LO {
        use super::Field;
        pub const MSG_ADDR_LO: Field = Field::new(0xfffffffc, 2);
    }
    pub mod PCIEMSIX_VECT2_CONTROL {
        use super::Field;
        pub const MASK_BIT: Field = Field::new(0x1, 0);
    }
    pub mod PCIEMSIX_VECT2_MSG_DATA {
        use super::Field;
        pub const MSG_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIEMSIX_VECT3_ADDR_HI {
        use super::Field;
        pub const MSG_ADDR_HI: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIEMSIX_VECT3_ADDR_LO {
        use super::Field;
        pub const MSG_ADDR_LO: Field = Field::new(0xfffffffc, 2);
    }
    pub mod PCIEMSIX_VECT3_CONTROL {
        use super::Field;
        pub const MASK_BIT: Field = Field::new(0x1, 0);
    }
    pub mod PCIEMSIX_VECT3_MSG_DATA {
        use super::Field;
        pub const MSG_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIEP_BCH_ECC_CNTL {
        use super::Field;
        pub const BCH_ECC_ERROR_STATUS: Field = Field::new(0xffff0000, 16);
        pub const BCH_ECC_ERROR_THRESHOLD: Field = Field::new(0xff00, 8);
        pub const STRAP_BCH_ECC_EN: Field = Field::new(0x1, 0);
    }
    pub mod PCIEP_ERROR_INJECT_PHYSICAL {
        use super::Field;
        pub const ERROR_INJECT_PL_8B10B_DECODE_ERR: Field = Field::new(0x30000, 16);
        pub const ERROR_INJECT_PL_8B10B_DISPARITY_ERR: Field = Field::new(0xc000, 14);
        pub const ERROR_INJECT_PL_BAD_LFSR_IN_SKP: Field = Field::new(0xc0, 6);
        pub const ERROR_INJECT_PL_BAD_PARITY_IN_SKP: Field = Field::new(0x30, 4);
        pub const ERROR_INJECT_PL_BAD_SYNC_HEADER: Field = Field::new(0xc00000, 22);
        pub const ERROR_INJECT_PL_DESKEW_ERR: Field = Field::new(0x3000, 12);
        pub const ERROR_INJECT_PL_FRAMING_ERR: Field = Field::new(0xc, 2);
        pub const ERROR_INJECT_PL_INV_OS_IDENTIFIER: Field = Field::new(0x300000, 20);
        pub const ERROR_INJECT_PL_LANE_ERR: Field = Field::new(0x3, 0);
        pub const ERROR_INJECT_PL_LOOPBACK_OFLOW: Field = Field::new(0xc00, 10);
        pub const ERROR_INJECT_PL_LOOPBACK_UFLOW: Field = Field::new(0x300, 8);
        pub const ERROR_INJECT_PL_SKP_OS_ERROR: Field = Field::new(0xc0000, 18);
    }
    pub mod PCIEP_ERROR_INJECT_TRANSACTION {
        use super::Field;
        pub const ERROR_INJECT_TL_BAD_DLLP: Field = Field::new(0x30, 4);
        pub const ERROR_INJECT_TL_BAD_TLP: Field = Field::new(0xc0, 6);
        pub const ERROR_INJECT_TL_COMPLETER_ABORT: Field = Field::new(0x30000, 16);
        pub const ERROR_INJECT_TL_COMPLETION_TIMEOUT: Field = Field::new(0xc0000, 18);
        pub const ERROR_INJECT_TL_ECRC_ERROR: Field = Field::new(0xc00, 10);
        pub const ERROR_INJECT_TL_FLOW_CTL_ERR: Field = Field::new(0x3, 0);
        pub const ERROR_INJECT_TL_MALFORMED_TLP: Field = Field::new(0x3000, 12);
        pub const ERROR_INJECT_TL_REPLAY_NUM_ROLLOVER: Field = Field::new(0xc, 2);
        pub const ERROR_INJECT_TL_UNEXPECTED_CMPLT: Field = Field::new(0xc000, 14);
        pub const ERROR_INJECT_TL_UNSUPPORTED_REQ: Field = Field::new(0x300, 8);
    }
    pub mod PCIEP_HPGI {
        use super::Field;
        pub const HPGI_REG_ASSERT_TO_SCI_STATUS: Field = Field::new(0x200, 9);
        pub const HPGI_REG_ASSERT_TO_SMI_STATUS: Field = Field::new(0x100, 8);
        pub const HPGI_REG_DEASSERT_TO_SCI_STATUS: Field = Field::new(0x800, 11);
        pub const HPGI_REG_DEASSERT_TO_SMI_STATUS: Field = Field::new(0x400, 10);
        pub const HPGI_REG_PRESENCE_DETECT_STATE_CHANGE_STATUS: Field = Field::new(0x8000, 15);
        pub const REG_HPGI_ASSERT_TO_SCI_EN: Field = Field::new(0x2, 1);
        pub const REG_HPGI_ASSERT_TO_SMI_EN: Field = Field::new(0x1, 0);
        pub const REG_HPGI_DEASSERT_TO_SCI_EN: Field = Field::new(0x8, 3);
        pub const REG_HPGI_DEASSERT_TO_SMI_EN: Field = Field::new(0x4, 2);
        pub const REG_HPGI_HOOK: Field = Field::new(0x80, 7);
        pub const REG_HPGI_PRESENCE_DETECT_STATE_CHANGE_EN: Field = Field::new(0x10000, 16);
    }
    pub mod PCIEP_HPGI_PRIVATE {
        use super::Field;
        pub const PRESENCE_DETECT_CHANGED_PRIVATE: Field = Field::new(0x8, 3);
        pub const PRESENCE_DETECT_STATE_PRIVATE: Field = Field::new(0x40, 6);
    }
    pub mod PCIEP_HW_DEBUG {
        use super::Field;
        pub const HW_00_DEBUG: Field = Field::new(0x1, 0);
        pub const HW_01_DEBUG: Field = Field::new(0x2, 1);
        pub const HW_02_DEBUG: Field = Field::new(0x4, 2);
        pub const HW_03_DEBUG: Field = Field::new(0x8, 3);
        pub const HW_04_DEBUG: Field = Field::new(0x10, 4);
        pub const HW_05_DEBUG: Field = Field::new(0x20, 5);
        pub const HW_06_DEBUG: Field = Field::new(0x40, 6);
        pub const HW_07_DEBUG: Field = Field::new(0x80, 7);
        pub const HW_08_DEBUG: Field = Field::new(0x100, 8);
        pub const HW_09_DEBUG: Field = Field::new(0x200, 9);
        pub const HW_10_DEBUG: Field = Field::new(0x400, 10);
        pub const HW_11_DEBUG: Field = Field::new(0x800, 11);
        pub const HW_12_DEBUG: Field = Field::new(0x1000, 12);
        pub const HW_13_DEBUG: Field = Field::new(0x2000, 13);
        pub const HW_14_DEBUG: Field = Field::new(0x4000, 14);
        pub const HW_15_DEBUG: Field = Field::new(0x8000, 15);
    }
    pub mod PCIEP_PORT_CNTL {
        use super::Field;
        pub const CI_MAX_CPL_PAYLOAD_SIZE_MODE: Field = Field::new(0x30000, 16);
        pub const CI_PRIV_MAX_CPL_PAYLOAD_SIZE: Field = Field::new(0x1c0000, 18);
        pub const CI_SLV_CPL_STATIC_ALLOC_LIMIT_S: Field = Field::new(0x7f00, 8);
        pub const CI_SNOOP_OVERRIDE: Field = Field::new(0x2, 1);
        pub const HOTPLUG_MSG_EN: Field = Field::new(0x4, 2);
        pub const NATIVE_PME_EN: Field = Field::new(0x8, 3);
        pub const PMI_BM_DIS: Field = Field::new(0x20, 5);
        pub const PWR_FAULT_EN: Field = Field::new(0x10, 4);
        pub const SEQNUM_DEBUG_MODE: Field = Field::new(0x40, 6);
        pub const SLV_PORT_REQ_EN: Field = Field::new(0x1, 0);
    }
    pub mod PCIEP_RESERVED {
        use super::Field;
        pub const PCIEP_RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIEP_SCRATCH {
        use super::Field;
        pub const PCIEP_SCRATCH: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIEP_SRIOV_PRIV_CTRL {
        use super::Field;
        pub const RX_SRIOV_VF_MAPPING_MODE: Field = Field::new(0x3, 0);
        pub const SRIOV_SAVE_VFS_ON_VFENABLE_CLR: Field = Field::new(0xc, 2);
    }
    pub mod PCIEP_STRAP_LC {
        use super::Field;
        pub const STRAP_AUTO_RC_SPEED_NEGOTIATION_DIS: Field = Field::new(0x8000, 15);
        pub const STRAP_BYPASS_RCVR_DET: Field = Field::new(0x800, 11);
        pub const STRAP_COMPLIANCE_DIS: Field = Field::new(0x1000, 12);
        pub const STRAP_FORCE_COMPLIANCE: Field = Field::new(0x2000, 13);
        pub const STRAP_FTS_yTSx_COUNT: Field = Field::new(0x3, 0);
        pub const STRAP_LANE_NEGOTIATION: Field = Field::new(0x70000, 16);
        pub const STRAP_LONG_yTSx_COUNT: Field = Field::new(0xc, 2);
        pub const STRAP_MED_yTSx_COUNT: Field = Field::new(0x30, 4);
        pub const STRAP_REVERSE_LC_LANES: Field = Field::new(0x4000, 14);
        pub const STRAP_SHORT_yTSx_COUNT: Field = Field::new(0xc0, 6);
        pub const STRAP_SKIP_INTERVAL: Field = Field::new(0x700, 8);
    }
    pub mod PCIEP_STRAP_MISC {
        use super::Field;
        pub const STRAP_E2E_PREFIX_EN: Field = Field::new(0x2, 1);
        pub const STRAP_EXTENDED_FMT_SUPPORTED: Field = Field::new(0x4, 2);
        pub const STRAP_LTR_SUPPORTED: Field = Field::new(0x20, 5);
        pub const STRAP_OBFF_SUPPORTED: Field = Field::new(0x18, 3);
        pub const STRAP_REVERSE_LANES: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_ACS_CAP {
        use super::Field;
        pub const DIRECT_TRANSLATED_P2P: Field = Field::new(0x40, 6);
        pub const EGRESS_CONTROL_VECTOR_SIZE: Field = Field::new(0xff00, 8);
        pub const P2P_COMPLETION_REDIRECT: Field = Field::new(0x8, 3);
        pub const P2P_EGRESS_CONTROL: Field = Field::new(0x20, 5);
        pub const P2P_REQUEST_REDIRECT: Field = Field::new(0x4, 2);
        pub const SOURCE_VALIDATION: Field = Field::new(0x1, 0);
        pub const TRANSLATION_BLOCKING: Field = Field::new(0x2, 1);
        pub const UPSTREAM_FORWARDING: Field = Field::new(0x10, 4);
    }
    pub mod PCIE_ACS_CNTL {
        use super::Field;
        pub const DIRECT_TRANSLATED_P2P_EN: Field = Field::new(0x40, 6);
        pub const P2P_COMPLETION_REDIRECT_EN: Field = Field::new(0x8, 3);
        pub const P2P_EGRESS_CONTROL_EN: Field = Field::new(0x20, 5);
        pub const P2P_REQUEST_REDIRECT_EN: Field = Field::new(0x4, 2);
        pub const SOURCE_VALIDATION_EN: Field = Field::new(0x1, 0);
        pub const TRANSLATION_BLOCKING_EN: Field = Field::new(0x2, 1);
        pub const UPSTREAM_FORWARDING_EN: Field = Field::new(0x10, 4);
    }
    pub mod PCIE_ACS_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_ADV_ERR_CAP_CNTL {
        use super::Field;
        pub const ECRC_CHECK_CAP: Field = Field::new(0x80, 7);
        pub const ECRC_CHECK_EN: Field = Field::new(0x100, 8);
        pub const ECRC_GEN_CAP: Field = Field::new(0x20, 5);
        pub const ECRC_GEN_EN: Field = Field::new(0x40, 6);
        pub const FIRST_ERR_PTR: Field = Field::new(0x1f, 0);
        pub const MULTI_HDR_RECD_CAP: Field = Field::new(0x200, 9);
        pub const MULTI_HDR_RECD_EN: Field = Field::new(0x400, 10);
        pub const TLP_PREFIX_LOG_PRESENT: Field = Field::new(0x800, 11);
    }
    pub mod PCIE_ADV_ERR_RPT_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_ARI_CAP {
        use super::Field;
        pub const ARI_ACS_FUNC_GROUPS_CAP: Field = Field::new(0x2, 1);
        pub const ARI_MFVC_FUNC_GROUPS_CAP: Field = Field::new(0x1, 0);
        pub const ARI_NEXT_FUNC_NUM: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_ARI_CNTL {
        use super::Field;
        pub const ARI_ACS_FUNC_GROUPS_EN: Field = Field::new(0x2, 1);
        pub const ARI_FUNCTION_GROUP: Field = Field::new(0x70, 4);
        pub const ARI_MFVC_FUNC_GROUPS_EN: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_ARI_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_ATS_CAP {
        use super::Field;
        pub const GLOBAL_INVALIDATE_SUPPORTED: Field = Field::new(0x40, 6);
        pub const INVALIDATE_Q_DEPTH: Field = Field::new(0x1f, 0);
        pub const PAGE_ALIGNED_REQUEST: Field = Field::new(0x20, 5);
    }
    pub mod PCIE_ATS_CNTL {
        use super::Field;
        pub const ATC_ENABLE: Field = Field::new(0x8000, 15);
        pub const STU: Field = Field::new(0x1f, 0);
    }
    pub mod PCIE_ATS_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_BAR1_CAP {
        use super::Field;
        pub const BAR_SIZE_SUPPORTED: Field = Field::new(0xfffff0, 4);
    }
    pub mod PCIE_BAR1_CNTL {
        use super::Field;
        pub const BAR_INDEX: Field = Field::new(0x7, 0);
        pub const BAR_SIZE: Field = Field::new(0x1f00, 8);
        pub const BAR_TOTAL_NUM: Field = Field::new(0xe0, 5);
    }
    pub mod PCIE_BAR2_CAP {
        use super::Field;
        pub const BAR_SIZE_SUPPORTED: Field = Field::new(0xfffff0, 4);
    }
    pub mod PCIE_BAR2_CNTL {
        use super::Field;
        pub const BAR_INDEX: Field = Field::new(0x7, 0);
        pub const BAR_SIZE: Field = Field::new(0x1f00, 8);
        pub const BAR_TOTAL_NUM: Field = Field::new(0xe0, 5);
    }
    pub mod PCIE_BAR3_CAP {
        use super::Field;
        pub const BAR_SIZE_SUPPORTED: Field = Field::new(0xfffff0, 4);
    }
    pub mod PCIE_BAR3_CNTL {
        use super::Field;
        pub const BAR_INDEX: Field = Field::new(0x7, 0);
        pub const BAR_SIZE: Field = Field::new(0x1f00, 8);
        pub const BAR_TOTAL_NUM: Field = Field::new(0xe0, 5);
    }
    pub mod PCIE_BAR4_CAP {
        use super::Field;
        pub const BAR_SIZE_SUPPORTED: Field = Field::new(0xfffff0, 4);
    }
    pub mod PCIE_BAR4_CNTL {
        use super::Field;
        pub const BAR_INDEX: Field = Field::new(0x7, 0);
        pub const BAR_SIZE: Field = Field::new(0x1f00, 8);
        pub const BAR_TOTAL_NUM: Field = Field::new(0xe0, 5);
    }
    pub mod PCIE_BAR5_CAP {
        use super::Field;
        pub const BAR_SIZE_SUPPORTED: Field = Field::new(0xfffff0, 4);
    }
    pub mod PCIE_BAR5_CNTL {
        use super::Field;
        pub const BAR_INDEX: Field = Field::new(0x7, 0);
        pub const BAR_SIZE: Field = Field::new(0x1f00, 8);
        pub const BAR_TOTAL_NUM: Field = Field::new(0xe0, 5);
    }
    pub mod PCIE_BAR6_CAP {
        use super::Field;
        pub const BAR_SIZE_SUPPORTED: Field = Field::new(0xfffff0, 4);
    }
    pub mod PCIE_BAR6_CNTL {
        use super::Field;
        pub const BAR_INDEX: Field = Field::new(0x7, 0);
        pub const BAR_SIZE: Field = Field::new(0x1f00, 8);
        pub const BAR_TOTAL_NUM: Field = Field::new(0xe0, 5);
    }
    pub mod PCIE_BAR_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_BUS_CNTL {
        use super::Field;
        pub const IMMEDIATE_PMI_DIS: Field = Field::new(0x80, 7);
        pub const PMI_INT_DIS: Field = Field::new(0x40, 6);
        pub const TRUE_PM_STATUS_EN: Field = Field::new(0x1000, 12);
    }
    pub mod PCIE_CAP {
        use super::Field;
        pub const DEVICE_TYPE: Field = Field::new(0xf0, 4);
        pub const INT_MESSAGE_NUM: Field = Field::new(0x3e00, 9);
        pub const SLOT_IMPLEMENTED: Field = Field::new(0x100, 8);
        pub const VERSION: Field = Field::new(0xf, 0);
    }
    pub mod PCIE_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xff, 0);
        pub const NEXT_PTR: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_CFG_CNTL {
        use super::Field;
        pub const CFG_EN_DEC_TO_GEN2_HIDDEN_REG: Field = Field::new(0x2, 1);
        pub const CFG_EN_DEC_TO_GEN3_HIDDEN_REG: Field = Field::new(0x4, 2);
        pub const CFG_EN_DEC_TO_HIDDEN_REG: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_CI_CNTL {
        use super::Field;
        pub const CI_MST_ATOMIC_ADDR_HASH: Field = Field::new(0x70000, 16);
        pub const CI_MST_CMPL_DUMMY_DATA: Field = Field::new(0x10, 4);
        pub const CI_MST_IGNORE_PAGE_ALIGNED_REQUEST: Field = Field::new(0x2000, 13);
        pub const CI_RC_ORDERING_DIS: Field = Field::new(0x200, 9);
        pub const CI_SLAVE_GEN_USR_DIS: Field = Field::new(0x8, 3);
        pub const CI_SLAVE_SPLIT_MODE: Field = Field::new(0x4, 2);
        pub const CI_SLV_CPL_ALLOC_DIS: Field = Field::new(0x400, 10);
        pub const CI_SLV_CPL_ALLOC_MODE: Field = Field::new(0x800, 11);
        pub const CI_SLV_CPL_ALLOC_SOR: Field = Field::new(0x1000, 12);
        pub const CI_SLV_ORDERING_DIS: Field = Field::new(0x100, 8);
        pub const CI_SLV_RC_RD_REQ_SIZE: Field = Field::new(0xc0, 6);
    }
    pub mod PCIE_CNTL {
        use super::Field;
        pub const HWINIT_WR_LOCK: Field = Field::new(0x1, 0);
        pub const LC_HOT_PLUG_DELAY_SEL: Field = Field::new(0xe, 1);
        pub const PCIE_HT_NP_MEM_WRITE: Field = Field::new(0x200, 9);
        pub const PCIE_MALFORM_ATOMIC_OPS: Field = Field::new(0x100, 8);
        pub const RX_ATS_TRAN_CPL_SPLIT_DIS: Field = Field::new(0x800000, 23);
        pub const RX_CPL_POSTED_REQ_ORD_EN: Field = Field::new(0x80000000, 31);
        pub const RX_IGNORE_LTR_MSG_UR: Field = Field::new(0x40000000, 30);
        pub const RX_RCB_ATS_UC_DIS: Field = Field::new(0x8000, 15);
        pub const RX_RCB_CPL_TIMEOUT_TEST_MODE: Field = Field::new(0x80000, 19);
        pub const RX_RCB_INVALID_SIZE_DIS: Field = Field::new(0x20000, 17);
        pub const RX_RCB_REORDER_EN: Field = Field::new(0x10000, 16);
        pub const RX_RCB_UNEXP_CPL_DIS: Field = Field::new(0x40000, 18);
        pub const RX_RCB_WRONG_ATTR_DIS: Field = Field::new(0x200000, 21);
        pub const RX_RCB_WRONG_FUNCNUM_DIS: Field = Field::new(0x400000, 22);
        pub const RX_RCB_WRONG_PREFIX_DIS: Field = Field::new(0x100000, 20);
        pub const RX_SB_ADJ_PAYLOAD_SIZE: Field = Field::new(0x1c00, 10);
        pub const TX_CPL_DEBUG: Field = Field::new(0x3f000000, 24);
        pub const UR_ERR_REPORT_DIS: Field = Field::new(0x80, 7);
    }
    pub mod PCIE_CNTL2 {
        use super::Field;
        pub const MST_MEM_DS_EN: Field = Field::new(0x40000000, 30);
        pub const MST_MEM_LS_EN: Field = Field::new(0x40000, 18);
        pub const MST_MEM_SD_EN: Field = Field::new(0x400000, 22);
        pub const REPLAY_MEM_DS_EN: Field = Field::new(0x80000000, 31);
        pub const REPLAY_MEM_LS_EN: Field = Field::new(0x80000, 19);
        pub const REPLAY_MEM_SD_EN: Field = Field::new(0x800000, 23);
        pub const RX_NP_MEM_WRITE_ENCODING: Field = Field::new(0x1f000000, 24);
        pub const SLV_MEM_AGGRESSIVE_LS_EN: Field = Field::new(0x20000, 17);
        pub const SLV_MEM_AGGRESSIVE_SD_EN: Field = Field::new(0x200000, 21);
        pub const SLV_MEM_DS_EN: Field = Field::new(0x20000000, 29);
        pub const SLV_MEM_LS_EN: Field = Field::new(0x10000, 16);
        pub const SLV_MEM_SD_EN: Field = Field::new(0x100000, 20);
        pub const TX_ARB_MST_LIMIT: Field = Field::new(0x7c0, 6);
        pub const TX_ARB_ROUND_ROBIN_EN: Field = Field::new(0x1, 0);
        pub const TX_ARB_SLV_LIMIT: Field = Field::new(0x3e, 1);
        pub const TX_ATOMIC_OPS_DISABLE: Field = Field::new(0x2000, 13);
        pub const TX_ATOMIC_ORDERING_DIS: Field = Field::new(0x4000, 14);
        pub const TX_BLOCK_TLP_ON_PM_DIS: Field = Field::new(0x800, 11);
        pub const TX_NP_MEM_WRITE_SWP_ENCODING: Field = Field::new(0x1000, 12);
    }
    pub mod PCIE_CONFIG_CNTL {
        use super::Field;
        pub const CI_EXTENDED_TAG_EN_OVERRIDE: Field = Field::new(0x6000000, 25);
        pub const CI_MAX_PAYLOAD_SIZE_MODE: Field = Field::new(0x10000, 16);
        pub const CI_MAX_READ_REQUEST_SIZE_MODE: Field = Field::new(0x100000, 20);
        pub const CI_MAX_READ_SAFE_MODE: Field = Field::new(0x1000000, 24);
        pub const CI_PRIV_MAX_PAYLOAD_SIZE: Field = Field::new(0xe0000, 17);
        pub const CI_PRIV_MAX_READ_REQUEST_SIZE: Field = Field::new(0xe00000, 21);
        pub const DYN_CLK_LATENCY: Field = Field::new(0xf, 0);
    }
    pub mod PCIE_CORR_ERR_MASK {
        use super::Field;
        pub const ADVISORY_NONFATAL_ERR_MASK: Field = Field::new(0x2000, 13);
        pub const BAD_DLLP_MASK: Field = Field::new(0x80, 7);
        pub const BAD_TLP_MASK: Field = Field::new(0x40, 6);
        pub const CORR_INT_ERR_MASK: Field = Field::new(0x4000, 14);
        pub const HDR_LOG_OVFL_MASK: Field = Field::new(0x8000, 15);
        pub const RCV_ERR_MASK: Field = Field::new(0x1, 0);
        pub const REPLAY_NUM_ROLLOVER_MASK: Field = Field::new(0x100, 8);
        pub const REPLAY_TIMER_TIMEOUT_MASK: Field = Field::new(0x1000, 12);
    }
    pub mod PCIE_CORR_ERR_STATUS {
        use super::Field;
        pub const ADVISORY_NONFATAL_ERR_STATUS: Field = Field::new(0x2000, 13);
        pub const BAD_DLLP_STATUS: Field = Field::new(0x80, 7);
        pub const BAD_TLP_STATUS: Field = Field::new(0x40, 6);
        pub const CORR_INT_ERR_STATUS: Field = Field::new(0x4000, 14);
        pub const HDR_LOG_OVFL_STATUS: Field = Field::new(0x8000, 15);
        pub const RCV_ERR_STATUS: Field = Field::new(0x1, 0);
        pub const REPLAY_NUM_ROLLOVER_STATUS: Field = Field::new(0x100, 8);
        pub const REPLAY_TIMER_TIMEOUT_STATUS: Field = Field::new(0x1000, 12);
    }
    pub mod PCIE_DATA {
        use super::Field;
        pub const PCIE_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_DATA_2 {
        use super::Field;
        pub const PCIE_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_DEBUG_CNTL {
        use super::Field;
        pub const DEBUG_LANE_EN: Field = Field::new(0xffff0000, 16);
        pub const DEBUG_PORT_EN: Field = Field::new(0xff, 0);
        pub const DEBUG_SELECT: Field = Field::new(0x100, 8);
    }
    pub mod PCIE_DEV_SERIAL_NUM_DW1 {
        use super::Field;
        pub const SERIAL_NUMBER_LO: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_DEV_SERIAL_NUM_DW2 {
        use super::Field;
        pub const SERIAL_NUMBER_HI: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_DEV_SERIAL_NUM_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_DPA_CAP {
        use super::Field;
        pub const PWR_ALLOC_SCALE: Field = Field::new(0x3000, 12);
        pub const SUBSTATE_MAX: Field = Field::new(0x1f, 0);
        pub const TRANS_LAT_UNIT: Field = Field::new(0x300, 8);
        pub const TRANS_LAT_VAL_0: Field = Field::new(0xff0000, 16);
        pub const TRANS_LAT_VAL_1: Field = Field::new(0xff000000, 24);
    }
    pub mod PCIE_DPA_CNTL {
        use super::Field;
        pub const SUBSTATE_CNTL: Field = Field::new(0x1f, 0);
    }
    pub mod PCIE_DPA_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_DPA_LATENCY_INDICATOR {
        use super::Field;
        pub const TRANS_LAT_INDICATOR_BITS: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_DPA_STATUS {
        use super::Field;
        pub const SUBSTATE_CNTL_ENABLED: Field = Field::new(0x100, 8);
        pub const SUBSTATE_STATUS: Field = Field::new(0x1f, 0);
    }
    pub mod PCIE_DPA_SUBSTATE_PWR_ALLOC_0 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_DPA_SUBSTATE_PWR_ALLOC_1 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_DPA_SUBSTATE_PWR_ALLOC_2 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_DPA_SUBSTATE_PWR_ALLOC_3 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_DPA_SUBSTATE_PWR_ALLOC_4 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_DPA_SUBSTATE_PWR_ALLOC_5 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_DPA_SUBSTATE_PWR_ALLOC_6 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_DPA_SUBSTATE_PWR_ALLOC_7 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_EFUSE {
        use super::Field;
        pub const CHIP_BIF_MODE: Field = Field::new(0x8000000, 27);
        pub const ISTRAP_ARBEN0: Field = Field::new(0x40, 6);
        pub const PCIE_EFUSE_VALID: Field = Field::new(0x2, 1);
        pub const PPHY_EFUSE_VALID: Field = Field::new(0x4, 2);
        pub const SPARE_26_7_EFUSE0: Field = Field::new(0x7ffff80, 7);
        pub const SPARE_31_28_EFUSE0: Field = Field::new(0xf0000000, 28);
        pub const SPARE_5_3_EFUSE0: Field = Field::new(0x38, 3);
    }
    pub mod PCIE_EFUSE2 {
        use super::Field;
        pub const SPARE_31_1_EFUSE2: Field = Field::new(0xfffffffe, 1);
    }
    pub mod PCIE_EFUSE3 {
        use super::Field;
        pub const SPARE_14_PCIEFUSE3: Field = Field::new(0xfffc0000, 18);
        pub const STRAP_BIF_KILL_GEN3: Field = Field::new(0x20000, 17);
        pub const STRAP_CEC_ID: Field = Field::new(0x1fffe, 1);
    }
    pub mod PCIE_EFUSE4 {
        use super::Field;
        pub const CC_WRITE_DISABLE: Field = Field::new(0x1, 0);
        pub const SPARE_3_PCIEFUSE4: Field = Field::new(0xe, 1);
        pub const STRAP_BIF_ATI_REV_ID: Field = Field::new(0xf0000000, 28);
        pub const STRAP_BIF_F0_DEVICE_ID: Field = Field::new(0xffff0, 4);
        pub const STRAP_BIF_F0_MAJOR_REV_ID: Field = Field::new(0xf00000, 20);
        pub const STRAP_BIF_F0_MINOR_REV_ID: Field = Field::new(0xf000000, 24);
    }
    pub mod PCIE_EFUSE5 {
        use super::Field;
        pub const SPARE_16_PCIEFUSE5: Field = Field::new(0xfffe0000, 17);
        pub const STRAP_AZALIA_DID: Field = Field::new(0x1fffe, 1);
    }
    pub mod PCIE_EFUSE6 {
        use super::Field;
        pub const SPARE_15_PCIEFUSE6: Field = Field::new(0xfffe0000, 17);
        pub const STRAP_BIF_F0_SUPPORTED_PAGE_SIZES: Field = Field::new(0x1fffe, 1);
    }
    pub mod PCIE_EFUSE7 {
        use super::Field;
        pub const SPARE_15_PCIEFUSE7: Field = Field::new(0xfffe0000, 17);
        pub const STRAP_BIF_F0_SRIOV_VF_DEVICE_ID: Field = Field::new(0x1fffe, 1);
    }
    pub mod PCIE_ERR_CNTL {
        use super::Field;
        pub const AER_HDR_LOG_F0_TIMER_EXPIRED: Field = Field::new(0x800, 11);
        pub const AER_HDR_LOG_F1_TIMER_EXPIRED: Field = Field::new(0x1000, 12);
        pub const AER_HDR_LOG_F2_TIMER_EXPIRED: Field = Field::new(0x2000, 13);
        pub const AER_HDR_LOG_TIMEOUT: Field = Field::new(0x700, 8);
        pub const CI_NP_SLV_BUF_RD_HALT_STATUS: Field = Field::new(0x8000, 15);
        pub const CI_P_SLV_BUF_RD_HALT_STATUS: Field = Field::new(0x4000, 14);
        pub const CI_SLV_BUF_HALT_RESET: Field = Field::new(0x10000, 16);
        pub const ERR_REPORTING_DIS: Field = Field::new(0x1, 0);
        pub const RX_DROP_ECRC_FAILURES: Field = Field::new(0x4, 2);
        pub const RX_GENERATE_ECRC_ERR: Field = Field::new(0x80, 7);
        pub const RX_GENERATE_LCRC_ERR: Field = Field::new(0x20, 5);
        pub const SEND_ERR_MSG_IMMEDIATELY: Field = Field::new(0x20000, 17);
        pub const STRAP_FIRST_RCVD_ERR_LOG: Field = Field::new(0x2, 1);
        pub const STRAP_POISONED_ADVISORY_NONFATAL: Field = Field::new(0x40000, 18);
        pub const TX_GENERATE_ECRC_ERR: Field = Field::new(0x40, 6);
        pub const TX_GENERATE_LCRC_ERR: Field = Field::new(0x10, 4);
    }
    pub mod PCIE_F0_DPA_CAP {
        use super::Field;
        pub const PWR_ALLOC_SCALE: Field = Field::new(0x3000, 12);
        pub const TRANS_LAT_UNIT: Field = Field::new(0x300, 8);
        pub const TRANS_LAT_VAL_0: Field = Field::new(0xff0000, 16);
        pub const TRANS_LAT_VAL_1: Field = Field::new(0xff000000, 24);
    }
    pub mod PCIE_F0_DPA_CNTL {
        use super::Field;
        pub const DPA_COMPLIANCE_MODE: Field = Field::new(0x100, 8);
        pub const SUBSTATE_STATUS: Field = Field::new(0x1f, 0);
    }
    pub mod PCIE_F0_DPA_LATENCY_INDICATOR {
        use super::Field;
        pub const TRANS_LAT_INDICATOR_BITS: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_0 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_1 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_2 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_3 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_4 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_5 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_6 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_F0_DPA_SUBSTATE_PWR_ALLOC_7 {
        use super::Field;
        pub const SUBSTATE_PWR_ALLOC: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_FC_CPL {
        use super::Field;
        pub const CPLD_CREDITS: Field = Field::new(0xff, 0);
        pub const CPLH_CREDITS: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_FC_NP {
        use super::Field;
        pub const NPD_CREDITS: Field = Field::new(0xff, 0);
        pub const NPH_CREDITS: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_FC_P {
        use super::Field;
        pub const PD_CREDITS: Field = Field::new(0xff, 0);
        pub const PH_CREDITS: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_HDR_LOG0 {
        use super::Field;
        pub const TLP_HDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_HDR_LOG1 {
        use super::Field;
        pub const TLP_HDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_HDR_LOG2 {
        use super::Field;
        pub const TLP_HDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_HDR_LOG3 {
        use super::Field;
        pub const TLP_HDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_HOLD_TRAINING_A {
        use super::Field;
        pub const HOLD_TRAINING_A: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_HW_DEBUG {
        use super::Field;
        pub const HW_00_DEBUG: Field = Field::new(0x1, 0);
        pub const HW_01_DEBUG: Field = Field::new(0x2, 1);
        pub const HW_02_DEBUG: Field = Field::new(0x4, 2);
        pub const HW_03_DEBUG: Field = Field::new(0x8, 3);
        pub const HW_04_DEBUG: Field = Field::new(0x10, 4);
        pub const HW_05_DEBUG: Field = Field::new(0x20, 5);
        pub const HW_06_DEBUG: Field = Field::new(0x40, 6);
        pub const HW_07_DEBUG: Field = Field::new(0x80, 7);
        pub const HW_08_DEBUG: Field = Field::new(0x100, 8);
        pub const HW_09_DEBUG: Field = Field::new(0x200, 9);
        pub const HW_10_DEBUG: Field = Field::new(0x400, 10);
        pub const HW_11_DEBUG: Field = Field::new(0x800, 11);
        pub const HW_12_DEBUG: Field = Field::new(0x1000, 12);
        pub const HW_13_DEBUG: Field = Field::new(0x2000, 13);
        pub const HW_14_DEBUG: Field = Field::new(0x4000, 14);
        pub const HW_15_DEBUG: Field = Field::new(0x8000, 15);
    }
    pub mod PCIE_I2C_REG_ADDR_EXPAND {
        use super::Field;
        pub const I2C_REG_ADDR: Field = Field::new(0x1ffff, 0);
    }
    pub mod PCIE_I2C_REG_DATA {
        use super::Field;
        pub const I2C_REG_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_IDLE_STATUS {
        use super::Field;
        pub const PCIE_ALL_IDLE_STATUS: Field = Field::new(0x1, 0);
        pub const TX_CPLBUF_IDLE: Field = Field::new(0x80, 7);
        pub const TX_MSGBUF_IDLE: Field = Field::new(0x100, 8);
        pub const TX_NPBUF_IDLE: Field = Field::new(0x40, 6);
        pub const TX_PBUF_IDLE: Field = Field::new(0x20, 5);
        pub const TX_RBUF_IDLE_STATUS: Field = Field::new(0x4, 2);
        pub const TX_RCVD_FC_CREDITS_IDLE: Field = Field::new(0x8, 3);
        pub const TX_RPL_CREDITS_IDLE: Field = Field::new(0x10, 4);
        pub const TX_TXDL_IDLE_STATUS: Field = Field::new(0x2, 1);
    }
    pub mod PCIE_INDEX {
        use super::Field;
        pub const PCIE_INDEX: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_INDEX_2 {
        use super::Field;
        pub const PCIE_INDEX: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_INT_CNTL {
        use super::Field;
        pub const CORR_ERR_INT_EN: Field = Field::new(0x1, 0);
        pub const FATAL_ERR_INT_EN: Field = Field::new(0x4, 2);
        pub const LINK_BW_INT_EN: Field = Field::new(0x80, 7);
        pub const MISC_ERR_INT_EN: Field = Field::new(0x10, 4);
        pub const NON_FATAL_ERR_INT_EN: Field = Field::new(0x2, 1);
        pub const POWER_STATE_CHG_INT_EN: Field = Field::new(0x40, 6);
        pub const QUIESCE_RCVD_INT_EN: Field = Field::new(0x100, 8);
        pub const USR_DETECTED_INT_EN: Field = Field::new(0x8, 3);
    }
    pub mod PCIE_INT_STATUS {
        use super::Field;
        pub const CORR_ERR_INT_STATUS: Field = Field::new(0x1, 0);
        pub const FATAL_ERR_INT_STATUS: Field = Field::new(0x4, 2);
        pub const LINK_BW_INT_STATUS: Field = Field::new(0x80, 7);
        pub const MISC_ERR_INT_STATUS: Field = Field::new(0x10, 4);
        pub const NON_FATAL_ERR_INT_STATUS: Field = Field::new(0x2, 1);
        pub const POWER_STATE_CHG_INT_STATUS: Field = Field::new(0x40, 6);
        pub const QUIESCE_RCVD_INT_STATUS: Field = Field::new(0x100, 8);
        pub const USR_DETECTED_INT_STATUS: Field = Field::new(0x8, 3);
    }
    pub mod PCIE_LANE_0_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_10_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_11_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_12_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_13_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_14_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_15_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_1_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_2_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_3_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_4_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_5_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_6_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_7_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_8_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_9_EQUALIZATION_CNTL {
        use super::Field;
        pub const DOWNSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x70, 4);
        pub const DOWNSTREAM_PORT_TX_PRESET: Field = Field::new(0xf, 0);
        pub const RESERVED: Field = Field::new(0x8000, 15);
        pub const UPSTREAM_PORT_RX_PRESET_HINT: Field = Field::new(0x7000, 12);
        pub const UPSTREAM_PORT_TX_PRESET: Field = Field::new(0xf00, 8);
    }
    pub mod PCIE_LANE_ERROR_STATUS {
        use super::Field;
        pub const LANE_ERROR_STATUS_BITS: Field = Field::new(0xffff, 0);
        pub const RESERVED: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_LC_BEST_EQ_SETTINGS {
        use super::Field;
        pub const LC_BEST_CURSOR: Field = Field::new(0xfc00, 10);
        pub const LC_BEST_FOM: Field = Field::new(0x3fc00000, 22);
        pub const LC_BEST_POSTCURSOR: Field = Field::new(0x3f0000, 16);
        pub const LC_BEST_PRECURSOR: Field = Field::new(0x3f0, 4);
        pub const LC_BEST_PRESET: Field = Field::new(0xf, 0);
    }
    pub mod PCIE_LC_BW_CHANGE_CNTL {
        use super::Field;
        pub const LC_BW_CHANGE_INT_EN: Field = Field::new(0x1, 0);
        pub const LC_FAILED_SPEED_NEG: Field = Field::new(0x20, 5);
        pub const LC_HW_INIT_SPEED_CHANGE: Field = Field::new(0x2, 1);
        pub const LC_LINK_BW_NOTIFICATION_DETECT_MODE: Field = Field::new(0x400, 10);
        pub const LC_LONG_LW_CHANGE: Field = Field::new(0x40, 6);
        pub const LC_LW_CHANGE_FAILED: Field = Field::new(0x200, 9);
        pub const LC_LW_CHANGE_OTHER: Field = Field::new(0x100, 8);
        pub const LC_OTHER_INIT_SPEED_CHANGE: Field = Field::new(0x8, 3);
        pub const LC_RELIABILITY_SPEED_CHANGE: Field = Field::new(0x10, 4);
        pub const LC_SHORT_LW_CHANGE: Field = Field::new(0x80, 7);
        pub const LC_SW_INIT_SPEED_CHANGE: Field = Field::new(0x4, 2);
    }
    pub mod PCIE_LC_CDR_CNTL {
        use super::Field;
        pub const LC_CDR_SET_TYPE: Field = Field::new(0x3000000, 24);
        pub const LC_CDR_TEST_OFF: Field = Field::new(0xfff, 0);
        pub const LC_CDR_TEST_SETS: Field = Field::new(0xfff000, 12);
    }
    pub mod PCIE_LC_CNTL {
        use super::Field;
        pub const LC_16X_CLEAR_TX_PIPE: Field = Field::new(0xf0, 4);
        pub const LC_ASPM_TO_L1_DIS: Field = Field::new(0x1000000, 24);
        pub const LC_DELAY_COUNT: Field = Field::new(0x6000000, 25);
        pub const LC_DELAY_L0S_EXIT: Field = Field::new(0x8000000, 27);
        pub const LC_DELAY_L1_EXIT: Field = Field::new(0x10000000, 28);
        pub const LC_DONT_ENTER_L23_IN_D0: Field = Field::new(0x2, 1);
        pub const LC_ESCAPE_L1L23_EN: Field = Field::new(0x40000000, 30);
        pub const LC_EXTEND_WAIT_FOR_EL_IDLE: Field = Field::new(0x20000000, 29);
        pub const LC_FACTOR_IN_EXT_SYNC: Field = Field::new(0x100000, 20);
        pub const LC_GATE_RCVR_IDLE: Field = Field::new(0x80000000, 31);
        pub const LC_INC_N_FTS_EN: Field = Field::new(0x20000, 17);
        pub const LC_L0S_INACTIVITY: Field = Field::new(0xf00, 8);
        pub const LC_L1_IMMEDIATE_ACK: Field = Field::new(0x800000, 23);
        pub const LC_L1_INACTIVITY: Field = Field::new(0xf000, 12);
        pub const LC_LOOK_FOR_IDLE_IN_L1L23: Field = Field::new(0xc0000, 18);
        pub const LC_PMI_TO_L1_DIS: Field = Field::new(0x10000, 16);
        pub const LC_RESET_LINK: Field = Field::new(0x8, 3);
        pub const LC_RESET_L_IDLE_COUNT_EN: Field = Field::new(0x4, 2);
        pub const LC_WAIT_FOR_PM_ACK_DIS: Field = Field::new(0x200000, 21);
        pub const LC_WAKE_FROM_L23: Field = Field::new(0x400000, 22);
    }
    pub mod PCIE_LC_CNTL2 {
        use super::Field;
        pub const LC_ALLOW_PDWN_IN_L1: Field = Field::new(0x20000, 17);
        pub const LC_ALLOW_PDWN_IN_L23: Field = Field::new(0x40000, 18);
        pub const LC_ASSERT_INACTIVE_DURING_HOLD: Field = Field::new(0x400000, 22);
        pub const LC_BLOCK_EL_IDLE_IN_L0: Field = Field::new(0x100000, 20);
        pub const LC_DEASSERT_RX_EN_IN_L0S: Field = Field::new(0x80000, 19);
        pub const LC_DISABLE_INFERRED_ELEC_IDLE_DET: Field = Field::new(0x10000, 16);
        pub const LC_DISABLE_LOST_SYM_LOCK_ARCS: Field = Field::new(0x4000000, 26);
        pub const LC_ELEC_IDLE_MODE: Field = Field::new(0xc000, 14);
        pub const LC_ENABLE_INFERRED_ELEC_IDLE_FOR_PI: Field = Field::new(0x80000000, 31);
        pub const LC_ILLEGAL_STATE: Field = Field::new(0x800, 11);
        pub const LC_ILLEGAL_STATE_RESTART_EN: Field = Field::new(0x1000, 12);
        pub const LC_LINK_BW_NOTIFICATION_DIS: Field = Field::new(0x8000000, 27);
        pub const LC_LINK_UP_REVERSAL_EN: Field = Field::new(0x400, 10);
        pub const LC_LOOK_FOR_BW_REDUCTION: Field = Field::new(0x80, 7);
        pub const LC_MORE_TS2_EN: Field = Field::new(0x100, 8);
        pub const LC_PMI_L1_WAIT_FOR_SLV_IDLE: Field = Field::new(0x10000000, 28);
        pub const LC_PWR_DOWN_NEG_OFF_LANES: Field = Field::new(0x2000000, 25);
        pub const LC_RCV_L0_TO_RCV_L0S_DIS: Field = Field::new(0x200000, 21);
        pub const LC_STATE_TIMED_OUT: Field = Field::new(0x40, 6);
        pub const LC_TEST_TIMER_SEL: Field = Field::new(0x60000000, 29);
        pub const LC_TIMED_OUT_STATE: Field = Field::new(0x3f, 0);
        pub const LC_WAIT_FOR_LANES_IN_LW_NEG: Field = Field::new(0x1800000, 23);
        pub const LC_WAIT_FOR_OTHER_LANES_MODE: Field = Field::new(0x2000, 13);
        pub const LC_X12_NEGOTIATION_DIS: Field = Field::new(0x200, 9);
    }
    pub mod PCIE_LC_CNTL3 {
        use super::Field;
        pub const LC_AUTO_DISABLE_SPEED_SUPPORT_EN: Field = Field::new(0x40000, 18);
        pub const LC_AUTO_DISABLE_SPEED_SUPPORT_MAX_FAIL_SEL: Field = Field::new(0x180000, 19);
        pub const LC_AUTO_SPEED_CHANGE_ATTEMPTS_ALLOWED: Field = Field::new(0xc0, 6);
        pub const LC_AUTO_SPEED_CHANGE_ATTEMPT_FAILED: Field = Field::new(0x100, 8);
        pub const LC_CHIP_BIF_USB_IDLE_EN: Field = Field::new(0x10000, 16);
        pub const LC_CLR_FAILED_AUTO_SPD_CHANGE_CNT: Field = Field::new(0x200, 9);
        pub const LC_COMP_TO_DETECT: Field = Field::new(0x10, 4);
        pub const LC_DSC_DONT_ENTER_L23_AFTER_PME_ACK: Field = Field::new(0x800000, 23);
        pub const LC_EHP_RX_PHY_CMD: Field = Field::new(0x3000, 12);
        pub const LC_EHP_TX_PHY_CMD: Field = Field::new(0xc000, 14);
        pub const LC_ENHANCED_HOT_PLUG_EN: Field = Field::new(0x400, 10);
        pub const LC_FAST_L1_ENTRY_EXIT_EN: Field = Field::new(0x200000, 21);
        pub const LC_GO_TO_RECOVERY: Field = Field::new(0x40000000, 30);
        pub const LC_HW_VOLTAGE_IF_CONTROL: Field = Field::new(0x3000000, 24);
        pub const LC_L1_BLOCK_RECONFIG_EN: Field = Field::new(0x20000, 17);
        pub const LC_N_EIE_SEL: Field = Field::new(0x80000000, 31);
        pub const LC_RCVD_DEEMPHASIS: Field = Field::new(0x8, 3);
        pub const LC_RCVR_DET_EN_OVERRIDE: Field = Field::new(0x800, 11);
        pub const LC_RESET_TSX_CNT_IN_RLOCK_EN: Field = Field::new(0x20, 5);
        pub const LC_RXPHYCMD_INACTIVE_EN_MODE: Field = Field::new(0x400000, 22);
        pub const LC_SELECT_DEEMPHASIS: Field = Field::new(0x1, 0);
        pub const LC_SELECT_DEEMPHASIS_CNTL: Field = Field::new(0x6, 1);
        pub const LC_VOLTAGE_TIMER_SEL: Field = Field::new(0x3c000000, 26);
    }
    pub mod PCIE_LC_CNTL4 {
        use super::Field;
        pub const LC_8GT_SKIP_ORDER_EN: Field = Field::new(0x2000000, 25);
        pub const LC_BYPASS_EQ: Field = Field::new(0x10, 4);
        pub const LC_BYPASS_EQ_REQ_PHASE: Field = Field::new(0x10000, 16);
        pub const LC_DIS_ASPM_L1_IN_SPEED_CHANGE: Field = Field::new(0x8, 3);
        pub const LC_DIS_CONTIG_END_SET_CHECK: Field = Field::new(0x4, 2);
        pub const LC_DSC_CHECK_COEFFS_IN_RLOCK: Field = Field::new(0x400, 10);
        pub const LC_EQ_SEARCH_MODE: Field = Field::new(0x300, 8);
        pub const LC_EQ_WAIT_FOR_EVAL_DONE: Field = Field::new(0x1000000, 24);
        pub const LC_EXTEND_EIEOS: Field = Field::new(0x40, 6);
        pub const LC_FORCE_PRESET_IN_EQ_REQ_PHASE: Field = Field::new(0x20000, 17);
        pub const LC_FORCE_PRESET_VALUE: Field = Field::new(0x3c0000, 18);
        pub const LC_IGNORE_PARITY: Field = Field::new(0x80, 7);
        pub const LC_PCIE_TX_FULL_SWING: Field = Field::new(0x800000, 23);
        pub const LC_QUIESCE_RCVD: Field = Field::new(0x4000, 14);
        pub const LC_REDO_EQ: Field = Field::new(0x20, 5);
        pub const LC_SET_QUIESCE: Field = Field::new(0x2000, 13);
        pub const LC_TX_ENABLE_BEHAVIOUR: Field = Field::new(0x3, 0);
        pub const LC_UNEXPECTED_COEFFS_RCVD: Field = Field::new(0x8000, 15);
        pub const LC_USC_DELAY_DLLPS: Field = Field::new(0x400000, 22);
        pub const LC_USC_EQ_NOT_REQD: Field = Field::new(0x800, 11);
        pub const LC_USC_GO_TO_EQ: Field = Field::new(0x1000, 12);
        pub const LC_WAIT_FOR_MORE_TS_IN_RLOCK: Field = Field::new(0xfc000000, 26);
    }
    pub mod PCIE_LC_CNTL5 {
        use super::Field;
        pub const LC_DSC_EQ_FS_LF_INVALID_TO_PRESETS: Field = Field::new(0x1000000, 24);
        pub const LC_EQ_FS_0: Field = Field::new(0x3f, 0);
        pub const LC_EQ_FS_8: Field = Field::new(0xfc0, 6);
        pub const LC_EQ_LF_0: Field = Field::new(0x3f000, 12);
        pub const LC_EQ_LF_8: Field = Field::new(0xfc0000, 18);
    }
    pub mod PCIE_LC_CNTL6 {
        use super::Field;
        pub const LC_SPC_MODE_2P5GT: Field = Field::new(0x1, 0);
        pub const LC_SPC_MODE_5GT: Field = Field::new(0x4, 2);
        pub const LC_SPC_MODE_8GT: Field = Field::new(0x10, 4);
    }
    pub mod PCIE_LC_FORCE_COEFF {
        use super::Field;
        pub const LC_3X3_COEFF_SEARCH_EN: Field = Field::new(0x80000, 19);
        pub const LC_FORCE_COEFF: Field = Field::new(0x1, 0);
        pub const LC_FORCE_CURSOR: Field = Field::new(0x1f80, 7);
        pub const LC_FORCE_POST_CURSOR: Field = Field::new(0x7e000, 13);
        pub const LC_FORCE_PRE_CURSOR: Field = Field::new(0x7e, 1);
        pub const LC_PRESET_10_EN: Field = Field::new(0x100000, 20);
    }
    pub mod PCIE_LC_FORCE_EQ_REQ_COEFF {
        use super::Field;
        pub const LC_FORCE_COEFF_IN_EQ_REQ_PHASE: Field = Field::new(0x1, 0);
        pub const LC_FORCE_CURSOR_REQ: Field = Field::new(0x1f80, 7);
        pub const LC_FORCE_POST_CURSOR_REQ: Field = Field::new(0x7e000, 13);
        pub const LC_FORCE_PRE_CURSOR_REQ: Field = Field::new(0x7e, 1);
        pub const LC_FS_OTHER_END: Field = Field::new(0x1f80000, 19);
        pub const LC_LF_OTHER_END: Field = Field::new(0x7e000000, 25);
    }
    pub mod PCIE_LC_LANE_CNTL {
        use super::Field;
        pub const LC_CORRUPTED_LANES: Field = Field::new(0xffff, 0);
        pub const LC_LANE_DIS: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_LC_LINK_WIDTH_CNTL {
        use super::Field;
        pub const LC_BYPASS_RXL0S_ON_SHORT_EI: Field = Field::new(0x20000000, 29);
        pub const LC_DEASSERT_TX_PDNB: Field = Field::new(0x10000, 16);
        pub const LC_DUAL_END_RECONFIG_EN: Field = Field::new(0x80000, 19);
        pub const LC_DYNLINK_MST_EN: Field = Field::new(0x40000, 18);
        pub const LC_DYN_LANES_PWR_STATE: Field = Field::new(0x600000, 21);
        pub const LC_EQ_REVERSAL_LOGIC_EN: Field = Field::new(0x800000, 23);
        pub const LC_HOLD_EI_FOR_RSPEED_CMD_CHANGE: Field = Field::new(0x10000000, 28);
        pub const LC_L1_RECONFIG_EN: Field = Field::new(0x20000, 17);
        pub const LC_LINK_WIDTH: Field = Field::new(0x7, 0);
        pub const LC_LINK_WIDTH_RD: Field = Field::new(0x70, 4);
        pub const LC_MULT_REVERSE_ATTEMP_EN: Field = Field::new(0x1000000, 24);
        pub const LC_RECONFIG_ARC_MISSING_ESCAPE: Field = Field::new(0x80, 7);
        pub const LC_RECONFIG_NOW: Field = Field::new(0x100, 8);
        pub const LC_RENEGOTIATE_EN: Field = Field::new(0x400, 10);
        pub const LC_RENEGOTIATION_SUPPORT: Field = Field::new(0x200, 9);
        pub const LC_RESET_TSX_CNT_IN_RCONFIG_EN: Field = Field::new(0x2000000, 25);
        pub const LC_SHORT_RECONFIG_EN: Field = Field::new(0x800, 11);
        pub const LC_UPCFG_TIMER_SEL: Field = Field::new(0x8000, 15);
        pub const LC_UPCFG_WAIT_FOR_RCVR_DIS: Field = Field::new(0x4000, 14);
        pub const LC_UPCONFIGURE_CAPABLE: Field = Field::new(0x100000, 20);
        pub const LC_UPCONFIGURE_DIS: Field = Field::new(0x2000, 13);
        pub const LC_UPCONFIGURE_SUPPORT: Field = Field::new(0x1000, 12);
        pub const LC_WAIT_FOR_L_IDLE_IN_R_IDLE: Field = Field::new(0x4000000, 26);
        pub const LC_WAIT_FOR_NON_EI_ON_RXL0S_EXIT: Field = Field::new(0x8000000, 27);
    }
    pub mod PCIE_LC_N_FTS_CNTL {
        use super::Field;
        pub const LC_N_FTS: Field = Field::new(0xff000000, 24);
        pub const LC_XMIT_FTS_BEFORE_RECOVERY: Field = Field::new(0x200, 9);
        pub const LC_XMIT_N_FTS: Field = Field::new(0xff, 0);
        pub const LC_XMIT_N_FTS_LIMIT: Field = Field::new(0xff0000, 16);
        pub const LC_XMIT_N_FTS_OVERRIDE_EN: Field = Field::new(0x100, 8);
    }
    pub mod PCIE_LC_PM_CNTL {
        use super::Field;
        pub const LC_L1_POWER_GATING_EN: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_LC_SPEED_CNTL {
        use super::Field;
        pub const LC_1_OR_MORE_TS2_SPEED_ARC_EN: Field = Field::new(0x20000, 17);
        pub const LC_AUTO_RECOVERY_DIS: Field = Field::new(0x400000, 22);
        pub const LC_CHECK_DATA_RATE: Field = Field::new(0x4000000, 26);
        pub const LC_CLR_FAILED_SPD_CHANGE_CNT: Field = Field::new(0x10000, 16);
        pub const LC_CURRENT_DATA_RATE: Field = Field::new(0x6000, 13);
        pub const LC_DATA_RATE_ADVERTISED: Field = Field::new(0x3000000, 24);
        pub const LC_DELAY_COEFF_UPDATE_DIS: Field = Field::new(0x80000000, 31);
        pub const LC_DONT_CHECK_EQTS_IN_RCFG: Field = Field::new(0x40000000, 30);
        pub const LC_DONT_CLR_TARGET_SPD_CHANGE_STATUS: Field = Field::new(0x8000, 15);
        pub const LC_FORCE_DIS_HW_SPEED_CHANGE: Field = Field::new(0x100, 8);
        pub const LC_FORCE_DIS_SW_SPEED_CHANGE: Field = Field::new(0x40, 6);
        pub const LC_FORCE_EN_HW_SPEED_CHANGE: Field = Field::new(0x80, 7);
        pub const LC_FORCE_EN_SW_SPEED_CHANGE: Field = Field::new(0x20, 5);
        pub const LC_GEN2_EN_STRAP: Field = Field::new(0x1, 0);
        pub const LC_GEN3_EN_STRAP: Field = Field::new(0x2, 1);
        pub const LC_INITIATE_LINK_SPEED_CHANGE: Field = Field::new(0x200, 9);
        pub const LC_INIT_SPEED_NEG_IN_L0s_EN: Field = Field::new(0x10000000, 28);
        pub const LC_INIT_SPEED_NEG_IN_L1_EN: Field = Field::new(0x20000000, 29);
        pub const LC_MULT_UPSTREAM_AUTO_SPD_CHNG_EN: Field = Field::new(0x8000000, 27);
        pub const LC_OTHER_SIDE_EVER_SENT_GEN2: Field = Field::new(0x40000, 18);
        pub const LC_OTHER_SIDE_EVER_SENT_GEN3: Field = Field::new(0x100000, 20);
        pub const LC_OTHER_SIDE_SUPPORTS_GEN2: Field = Field::new(0x80000, 19);
        pub const LC_OTHER_SIDE_SUPPORTS_GEN3: Field = Field::new(0x200000, 21);
        pub const LC_SPEED_CHANGE_ATTEMPTS_ALLOWED: Field = Field::new(0xc00, 10);
        pub const LC_SPEED_CHANGE_ATTEMPT_FAILED: Field = Field::new(0x1000, 12);
        pub const LC_SPEED_CHANGE_STATUS: Field = Field::new(0x800000, 23);
        pub const LC_TARGET_LINK_SPEED_OVERRIDE: Field = Field::new(0x18, 3);
        pub const LC_TARGET_LINK_SPEED_OVERRIDE_EN: Field = Field::new(0x4, 2);
    }
    pub mod PCIE_LC_STATE0 {
        use super::Field;
        pub const LC_CURRENT_STATE: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE1: Field = Field::new(0x3f00, 8);
        pub const LC_PREV_STATE2: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE3: Field = Field::new(0x3f000000, 24);
    }
    pub mod PCIE_LC_STATE1 {
        use super::Field;
        pub const LC_PREV_STATE4: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE5: Field = Field::new(0x3f00, 8);
        pub const LC_PREV_STATE6: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE7: Field = Field::new(0x3f000000, 24);
    }
    pub mod PCIE_LC_STATE10 {
        use super::Field;
        pub const LC_PREV_STATE40: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE41: Field = Field::new(0x3f00, 8);
        pub const LC_PREV_STATE42: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE43: Field = Field::new(0x3f000000, 24);
    }
    pub mod PCIE_LC_STATE11 {
        use super::Field;
        pub const LC_PREV_STATE44: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE45: Field = Field::new(0x3f00, 8);
        pub const LC_PREV_STATE46: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE47: Field = Field::new(0x3f000000, 24);
    }
    pub mod PCIE_LC_STATE2 {
        use super::Field;
        pub const LC_PREV_STATE10: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE11: Field = Field::new(0x3f000000, 24);
        pub const LC_PREV_STATE8: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE9: Field = Field::new(0x3f00, 8);
    }
    pub mod PCIE_LC_STATE3 {
        use super::Field;
        pub const LC_PREV_STATE12: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE13: Field = Field::new(0x3f00, 8);
        pub const LC_PREV_STATE14: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE15: Field = Field::new(0x3f000000, 24);
    }
    pub mod PCIE_LC_STATE4 {
        use super::Field;
        pub const LC_PREV_STATE16: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE17: Field = Field::new(0x3f00, 8);
        pub const LC_PREV_STATE18: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE19: Field = Field::new(0x3f000000, 24);
    }
    pub mod PCIE_LC_STATE5 {
        use super::Field;
        pub const LC_PREV_STATE20: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE21: Field = Field::new(0x3f00, 8);
        pub const LC_PREV_STATE22: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE23: Field = Field::new(0x3f000000, 24);
    }
    pub mod PCIE_LC_STATE6 {
        use super::Field;
        pub const LC_PREV_STATE24: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE25: Field = Field::new(0x3f00, 8);
        pub const LC_PREV_STATE26: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE27: Field = Field::new(0x3f000000, 24);
    }
    pub mod PCIE_LC_STATE7 {
        use super::Field;
        pub const LC_PREV_STATE28: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE29: Field = Field::new(0x3f00, 8);
        pub const LC_PREV_STATE30: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE31: Field = Field::new(0x3f000000, 24);
    }
    pub mod PCIE_LC_STATE8 {
        use super::Field;
        pub const LC_PREV_STATE32: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE33: Field = Field::new(0x3f00, 8);
        pub const LC_PREV_STATE34: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE35: Field = Field::new(0x3f000000, 24);
    }
    pub mod PCIE_LC_STATE9 {
        use super::Field;
        pub const LC_PREV_STATE36: Field = Field::new(0x3f, 0);
        pub const LC_PREV_STATE37: Field = Field::new(0x3f00, 8);
        pub const LC_PREV_STATE38: Field = Field::new(0x3f0000, 16);
        pub const LC_PREV_STATE39: Field = Field::new(0x3f000000, 24);
    }
    pub mod PCIE_LC_STATUS1 {
        use super::Field;
        pub const LC_DETECTED_LINK_WIDTH: Field = Field::new(0xe0, 5);
        pub const LC_OPERATING_LINK_WIDTH: Field = Field::new(0x1c, 2);
        pub const LC_REVERSE_RCVR: Field = Field::new(0x1, 0);
        pub const LC_REVERSE_XMIT: Field = Field::new(0x2, 1);
    }
    pub mod PCIE_LC_STATUS2 {
        use super::Field;
        pub const LC_TOTAL_INACTIVE_LANES: Field = Field::new(0xffff, 0);
        pub const LC_TURN_ON_LANE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_LC_TRAINING_CNTL {
        use super::Field;
        pub const LC_ALLOW_TX_L1_CONTROL: Field = Field::new(0x10000000, 28);
        pub const LC_ASPM_L1_NAK_TIMER_SEL: Field = Field::new(0xc00000, 22);
        pub const LC_AUTONOMOUS_CHANGE_OFF: Field = Field::new(0x20000, 17);
        pub const LC_COMPLIANCE_RECEIVE: Field = Field::new(0x10, 4);
        pub const LC_DISABLE_TRAINING_BIT_ARCH: Field = Field::new(0x2000, 13);
        pub const LC_DONT_DEASSERT_RX_EN_IN_R_SPEED: Field = Field::new(0x1000000, 24);
        pub const LC_DONT_DEASSERT_RX_EN_IN_TEST: Field = Field::new(0x2000000, 25);
        pub const LC_DONT_GO_TO_L0S_IF_L1_ARMED: Field = Field::new(0x800, 11);
        pub const LC_EXTEND_EQ_REQ_TIME: Field = Field::new(0xc0000000, 30);
        pub const LC_EXTEND_WAIT_FOR_SKP: Field = Field::new(0x10000, 16);
        pub const LC_HOT_RESET_QUICK_EXIT_EN: Field = Field::new(0x8000, 15);
        pub const LC_HW_LINK_DIS_EN: Field = Field::new(0x80000, 19);
        pub const LC_INIT_SPD_CHG_WITH_CSR_EN: Field = Field::new(0x1000, 12);
        pub const LC_L0S_L1_TRAINING_CNTL_EN: Field = Field::new(0x40, 6);
        pub const LC_L1_LONG_WAKE_FIX_EN: Field = Field::new(0x80, 7);
        pub const LC_LINK_DIS_BY_HW: Field = Field::new(0x100000, 20);
        pub const LC_LOOK_FOR_MORE_NON_MATCHING_TS1: Field = Field::new(0x20, 5);
        pub const LC_POWER_STATE: Field = Field::new(0x700, 8);
        pub const LC_RESET_ASPM_L1_NAK_TIMER: Field = Field::new(0x4000000, 26);
        pub const LC_SHORT_RCFG_TIMEOUT: Field = Field::new(0x8000000, 27);
        pub const LC_STATIC_TX_PIPE_COUNT_EN: Field = Field::new(0x200000, 21);
        pub const LC_TRAINING_CNTL: Field = Field::new(0xf, 0);
        pub const LC_UPCONFIGURE_CAP_OFF: Field = Field::new(0x40000, 18);
        pub const LC_WAIT_FOR_FOM_VALID_AFTER_TRACK: Field = Field::new(0x20000000, 29);
        pub const LC_WAIT_FOR_SETS_IN_RCFG: Field = Field::new(0x4000, 14);
    }
    pub mod PCIE_LINK_CNTL3 {
        use super::Field;
        pub const LINK_EQUALIZATION_REQ_INT_EN: Field = Field::new(0x2, 1);
        pub const PERFORM_EQUALIZATION: Field = Field::new(0x1, 0);
        pub const RESERVED: Field = Field::new(0xfffffffc, 2);
    }
    pub mod PCIE_LTR_CAP {
        use super::Field;
        pub const LTR_MAX_NS_LATENCY_SCALE: Field = Field::new(0x1c000000, 26);
        pub const LTR_MAX_NS_LATENCY_VALUE: Field = Field::new(0x3ff0000, 16);
        pub const LTR_MAX_S_LATENCY_SCALE: Field = Field::new(0x1c00, 10);
        pub const LTR_MAX_S_LATENCY_VALUE: Field = Field::new(0x3ff, 0);
    }
    pub mod PCIE_LTR_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_MC_ADDR0 {
        use super::Field;
        pub const MC_BASE_ADDR_0: Field = Field::new(0xfffff000, 12);
        pub const MC_INDEX_POS: Field = Field::new(0x3f, 0);
    }
    pub mod PCIE_MC_ADDR1 {
        use super::Field;
        pub const MC_BASE_ADDR_1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_MC_BLOCK_ALL0 {
        use super::Field;
        pub const MC_BLOCK_ALL_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_MC_BLOCK_ALL1 {
        use super::Field;
        pub const MC_BLOCK_ALL_1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_MC_BLOCK_UNTRANSLATED_0 {
        use super::Field;
        pub const MC_BLOCK_UNTRANSLATED_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_MC_BLOCK_UNTRANSLATED_1 {
        use super::Field;
        pub const MC_BLOCK_UNTRANSLATED_1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_MC_CAP {
        use super::Field;
        pub const MC_ECRC_REGEN_SUPP: Field = Field::new(0x8000, 15);
        pub const MC_MAX_GROUP: Field = Field::new(0x3f, 0);
        pub const MC_WIN_SIZE_REQ: Field = Field::new(0x3f00, 8);
    }
    pub mod PCIE_MC_CNTL {
        use super::Field;
        pub const MC_ENABLE: Field = Field::new(0x8000, 15);
        pub const MC_NUM_GROUP: Field = Field::new(0x3f, 0);
    }
    pub mod PCIE_MC_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_MC_RCV0 {
        use super::Field;
        pub const MC_RECEIVE_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_MC_RCV1 {
        use super::Field;
        pub const MC_RECEIVE_1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_OBFF_CNTL {
        use super::Field;
        pub const TX_OBFF_ACCEPT_IN_NOND0: Field = Field::new(0x80000, 19);
        pub const TX_OBFF_ANY_MSG_TO_ACTIVE: Field = Field::new(0x40000, 18);
        pub const TX_OBFF_ERR_TO_ACTIVE: Field = Field::new(0x20000, 17);
        pub const TX_OBFF_HOSTMEM_TO_ACTIVE: Field = Field::new(0x4, 2);
        pub const TX_OBFF_INTR_TO_ACTIVE: Field = Field::new(0x10000, 16);
        pub const TX_OBFF_PENDING_REQ_TO_ACTIVE: Field = Field::new(0xf00000, 20);
        pub const TX_OBFF_PRIV_DISABLE: Field = Field::new(0x1, 0);
        pub const TX_OBFF_SLVCPL_TO_ACTIVE: Field = Field::new(0x8, 3);
        pub const TX_OBFF_WAKE_MAX_PULSE_WIDTH: Field = Field::new(0xf0, 4);
        pub const TX_OBFF_WAKE_MAX_TWO_FALLING_WIDTH: Field = Field::new(0xf00, 8);
        pub const TX_OBFF_WAKE_SAMPLING_PERIOD: Field = Field::new(0xf000, 12);
        pub const TX_OBFF_WAKE_SIMPLE_MODE_EN: Field = Field::new(0x2, 1);
    }
    pub mod PCIE_OUTSTAND_PAGE_REQ_ALLOC {
        use super::Field;
        pub const OUTSTAND_PAGE_REQ_ALLOC: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_OUTSTAND_PAGE_REQ_CAPACITY {
        use super::Field;
        pub const OUTSTAND_PAGE_REQ_CAPACITY: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PAGE_REQ_CNTL {
        use super::Field;
        pub const PRI_ENABLE: Field = Field::new(0x1, 0);
        pub const PRI_RESET: Field = Field::new(0x2, 1);
    }
    pub mod PCIE_PAGE_REQ_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_PAGE_REQ_STATUS {
        use super::Field;
        pub const PRG_RESPONSE_PASID_REQUIRED: Field = Field::new(0x8000, 15);
        pub const RESPONSE_FAILURE: Field = Field::new(0x1, 0);
        pub const STOPPED: Field = Field::new(0x100, 8);
        pub const UNEXPECTED_PAGE_REQ_GRP_INDEX: Field = Field::new(0x2, 1);
    }
    pub mod PCIE_PASID_CAP {
        use super::Field;
        pub const MAX_PASID_WIDTH: Field = Field::new(0x1f00, 8);
        pub const PASID_EXE_PERMISSION_SUPPORTED: Field = Field::new(0x2, 1);
        pub const PASID_PRIV_MODE_SUPPORTED: Field = Field::new(0x4, 2);
    }
    pub mod PCIE_PASID_CNTL {
        use super::Field;
        pub const PASID_ENABLE: Field = Field::new(0x1, 0);
        pub const PASID_EXE_PERMISSION_ENABLE: Field = Field::new(0x2, 1);
        pub const PASID_PRIV_MODE_SUPPORTED_ENABLE: Field = Field::new(0x4, 2);
    }
    pub mod PCIE_PASID_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_PERF_CNTL_EVENT0_PORT_SEL {
        use super::Field;
        pub const PERF0_PORT_SEL_MST_C_CLK: Field = Field::new(0xf00, 8);
        pub const PERF0_PORT_SEL_MST_R_CLK: Field = Field::new(0xf0, 4);
        pub const PERF0_PORT_SEL_SLV_NS_C_CLK: Field = Field::new(0xf00000, 20);
        pub const PERF0_PORT_SEL_SLV_R_CLK: Field = Field::new(0xf000, 12);
        pub const PERF0_PORT_SEL_SLV_S_C_CLK: Field = Field::new(0xf0000, 16);
        pub const PERF0_PORT_SEL_TXCLK: Field = Field::new(0xf, 0);
        pub const PERF0_PORT_SEL_TXCLK2: Field = Field::new(0xf000000, 24);
    }
    pub mod PCIE_PERF_CNTL_EVENT1_PORT_SEL {
        use super::Field;
        pub const PERF1_PORT_SEL_MST_C_CLK: Field = Field::new(0xf00, 8);
        pub const PERF1_PORT_SEL_MST_R_CLK: Field = Field::new(0xf0, 4);
        pub const PERF1_PORT_SEL_SLV_NS_C_CLK: Field = Field::new(0xf00000, 20);
        pub const PERF1_PORT_SEL_SLV_R_CLK: Field = Field::new(0xf000, 12);
        pub const PERF1_PORT_SEL_SLV_S_C_CLK: Field = Field::new(0xf0000, 16);
        pub const PERF1_PORT_SEL_TXCLK: Field = Field::new(0xf, 0);
        pub const PERF1_PORT_SEL_TXCLK2: Field = Field::new(0xf000000, 24);
    }
    pub mod PCIE_PERF_CNTL_MST_C_CLK {
        use super::Field;
        pub const COUNTER0_UPPER: Field = Field::new(0xff0000, 16);
        pub const COUNTER1_UPPER: Field = Field::new(0xff000000, 24);
        pub const EVENT0_SEL: Field = Field::new(0xff, 0);
        pub const EVENT1_SEL: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_PERF_CNTL_MST_R_CLK {
        use super::Field;
        pub const COUNTER0_UPPER: Field = Field::new(0xff0000, 16);
        pub const COUNTER1_UPPER: Field = Field::new(0xff000000, 24);
        pub const EVENT0_SEL: Field = Field::new(0xff, 0);
        pub const EVENT1_SEL: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_PERF_CNTL_SLV_NS_C_CLK {
        use super::Field;
        pub const COUNTER0_UPPER: Field = Field::new(0xff0000, 16);
        pub const COUNTER1_UPPER: Field = Field::new(0xff000000, 24);
        pub const EVENT0_SEL: Field = Field::new(0xff, 0);
        pub const EVENT1_SEL: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_PERF_CNTL_SLV_R_CLK {
        use super::Field;
        pub const COUNTER0_UPPER: Field = Field::new(0xff0000, 16);
        pub const COUNTER1_UPPER: Field = Field::new(0xff000000, 24);
        pub const EVENT0_SEL: Field = Field::new(0xff, 0);
        pub const EVENT1_SEL: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_PERF_CNTL_SLV_S_C_CLK {
        use super::Field;
        pub const COUNTER0_UPPER: Field = Field::new(0xff0000, 16);
        pub const COUNTER1_UPPER: Field = Field::new(0xff000000, 24);
        pub const EVENT0_SEL: Field = Field::new(0xff, 0);
        pub const EVENT1_SEL: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_PERF_CNTL_TXCLK {
        use super::Field;
        pub const COUNTER0_UPPER: Field = Field::new(0xff0000, 16);
        pub const COUNTER1_UPPER: Field = Field::new(0xff000000, 24);
        pub const EVENT0_SEL: Field = Field::new(0xff, 0);
        pub const EVENT1_SEL: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_PERF_CNTL_TXCLK2 {
        use super::Field;
        pub const COUNTER0_UPPER: Field = Field::new(0xff0000, 16);
        pub const COUNTER1_UPPER: Field = Field::new(0xff000000, 24);
        pub const EVENT0_SEL: Field = Field::new(0xff, 0);
        pub const EVENT1_SEL: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_PERF_COUNT0_MST_C_CLK {
        use super::Field;
        pub const COUNTER0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT0_MST_R_CLK {
        use super::Field;
        pub const COUNTER0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT0_SLV_NS_C_CLK {
        use super::Field;
        pub const COUNTER0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT0_SLV_R_CLK {
        use super::Field;
        pub const COUNTER0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT0_SLV_S_C_CLK {
        use super::Field;
        pub const COUNTER0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT0_TXCLK {
        use super::Field;
        pub const COUNTER0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT0_TXCLK2 {
        use super::Field;
        pub const COUNTER0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT1_MST_C_CLK {
        use super::Field;
        pub const COUNTER1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT1_MST_R_CLK {
        use super::Field;
        pub const COUNTER1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT1_SLV_NS_C_CLK {
        use super::Field;
        pub const COUNTER1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT1_SLV_R_CLK {
        use super::Field;
        pub const COUNTER1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT1_SLV_S_C_CLK {
        use super::Field;
        pub const COUNTER1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT1_TXCLK {
        use super::Field;
        pub const COUNTER1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT1_TXCLK2 {
        use super::Field;
        pub const COUNTER1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PERF_COUNT_CNTL {
        use super::Field;
        pub const GLOBAL_COUNT_EN: Field = Field::new(0x1, 0);
        pub const GLOBAL_COUNT_RESET: Field = Field::new(0x4, 2);
        pub const GLOBAL_SHADOW_WR: Field = Field::new(0x2, 1);
    }
    pub mod PCIE_PORT_VC_CAP_REG1 {
        use super::Field;
        pub const EXT_VC_COUNT: Field = Field::new(0x7, 0);
        pub const LOW_PRIORITY_EXT_VC_COUNT: Field = Field::new(0x70, 4);
        pub const PORT_ARB_TABLE_ENTRY_SIZE: Field = Field::new(0xc00, 10);
        pub const REF_CLK: Field = Field::new(0x300, 8);
    }
    pub mod PCIE_PORT_VC_CAP_REG2 {
        use super::Field;
        pub const VC_ARB_CAP: Field = Field::new(0xff, 0);
        pub const VC_ARB_TABLE_OFFSET: Field = Field::new(0xff000000, 24);
    }
    pub mod PCIE_PORT_VC_CNTL {
        use super::Field;
        pub const LOAD_VC_ARB_TABLE: Field = Field::new(0x1, 0);
        pub const VC_ARB_SELECT: Field = Field::new(0xe, 1);
    }
    pub mod PCIE_PORT_VC_STATUS {
        use super::Field;
        pub const VC_ARB_TABLE_STATUS: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_PRBS_CLR {
        use super::Field;
        pub const PRBS_CHECKER_DEBUG_BUS_SELECT: Field = Field::new(0xf0000, 16);
        pub const PRBS_CLR: Field = Field::new(0xffff, 0);
        pub const PRBS_POLARITY_EN: Field = Field::new(0x1000000, 24);
    }
    pub mod PCIE_PRBS_ERRCNT_0 {
        use super::Field;
        pub const PRBS_ERRCNT_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_1 {
        use super::Field;
        pub const PRBS_ERRCNT_1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_10 {
        use super::Field;
        pub const PRBS_ERRCNT_10: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_11 {
        use super::Field;
        pub const PRBS_ERRCNT_11: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_12 {
        use super::Field;
        pub const PRBS_ERRCNT_12: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_13 {
        use super::Field;
        pub const PRBS_ERRCNT_13: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_14 {
        use super::Field;
        pub const PRBS_ERRCNT_14: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_15 {
        use super::Field;
        pub const PRBS_ERRCNT_15: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_2 {
        use super::Field;
        pub const PRBS_ERRCNT_2: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_3 {
        use super::Field;
        pub const PRBS_ERRCNT_3: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_4 {
        use super::Field;
        pub const PRBS_ERRCNT_4: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_5 {
        use super::Field;
        pub const PRBS_ERRCNT_5: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_6 {
        use super::Field;
        pub const PRBS_ERRCNT_6: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_7 {
        use super::Field;
        pub const PRBS_ERRCNT_7: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_8 {
        use super::Field;
        pub const PRBS_ERRCNT_8: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_ERRCNT_9 {
        use super::Field;
        pub const PRBS_ERRCNT_9: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_FREERUN {
        use super::Field;
        pub const PRBS_FREERUN: Field = Field::new(0xffff, 0);
    }
    pub mod PCIE_PRBS_HI_BITCNT {
        use super::Field;
        pub const PRBS_HI_BITCNT: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_PRBS_LO_BITCNT {
        use super::Field;
        pub const PRBS_LO_BITCNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_PRBS_MISC {
        use super::Field;
        pub const PRBS_8BIT_SEL: Field = Field::new(0x20, 5);
        pub const PRBS_CHK_ERR_MASK: Field = Field::new(0xffff0000, 16);
        pub const PRBS_COMMA_NUM: Field = Field::new(0xc0, 6);
        pub const PRBS_DATA_RATE: Field = Field::new(0xc000, 14);
        pub const PRBS_EN: Field = Field::new(0x1, 0);
        pub const PRBS_LOCK_CNT: Field = Field::new(0x1f00, 8);
        pub const PRBS_TEST_MODE: Field = Field::new(0xe, 1);
        pub const PRBS_USER_PATTERN_TOGGLE: Field = Field::new(0x10, 4);
    }
    pub mod PCIE_PRBS_STATUS1 {
        use super::Field;
        pub const PRBS_ERRSTAT: Field = Field::new(0xffff, 0);
        pub const PRBS_LOCKED: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_PRBS_STATUS2 {
        use super::Field;
        pub const PRBS_BITCNT_DONE: Field = Field::new(0xffff, 0);
    }
    pub mod PCIE_PRBS_USER_PATTERN {
        use super::Field;
        pub const PRBS_USER_PATTERN: Field = Field::new(0x3fffffff, 0);
    }
    pub mod PCIE_PWR_BUDGET_CAP {
        use super::Field;
        pub const SYSTEM_ALLOCATED: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_PWR_BUDGET_DATA {
        use super::Field;
        pub const BASE_POWER: Field = Field::new(0xff, 0);
        pub const DATA_SCALE: Field = Field::new(0x300, 8);
        pub const PM_STATE: Field = Field::new(0x6000, 13);
        pub const PM_SUB_STATE: Field = Field::new(0x1c00, 10);
        pub const POWER_RAIL: Field = Field::new(0x1c0000, 18);
        pub const TYPE: Field = Field::new(0x38000, 15);
    }
    pub mod PCIE_PWR_BUDGET_DATA_SELECT {
        use super::Field;
        pub const DATA_SELECT: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_PWR_BUDGET_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_P_BUF_STATUS {
        use super::Field;
        pub const P_OVERFLOW_ERR: Field = Field::new(0xffff, 0);
        pub const P_UNDERFLOW_ERR: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_P_CNTL {
        use super::Field;
        pub const DLP_IGNORE_IN_L1_EN: Field = Field::new(0x10000, 16);
        pub const P_ALWAYS_USE_FAST_TXCLK: Field = Field::new(0x2000, 13);
        pub const P_BLK_LOCK_MODE: Field = Field::new(0x1000, 12);
        pub const P_ELASTDESKEW_HW_DEBUG: Field = Field::new(0x8, 3);
        pub const P_ELEC_IDLE_MODE: Field = Field::new(0xc000, 14);
        pub const P_IGNORE_CRC_ERR: Field = Field::new(0x10, 4);
        pub const P_IGNORE_EDB_ERR: Field = Field::new(0x40, 6);
        pub const P_IGNORE_IDL_ERR: Field = Field::new(0x80, 7);
        pub const P_IGNORE_LEN_ERR: Field = Field::new(0x20, 5);
        pub const P_IGNORE_TOK_ERR: Field = Field::new(0x100, 8);
        pub const P_PWRDN_EN: Field = Field::new(0x1, 0);
        pub const P_SYMALIGN_HW_DEBUG: Field = Field::new(0x4, 2);
        pub const P_SYMALIGN_MODE: Field = Field::new(0x2, 1);
    }
    pub mod PCIE_P_DECODER_STATUS {
        use super::Field;
        pub const P_DECODE_ERR: Field = Field::new(0xffff, 0);
    }
    pub mod PCIE_P_MISC_STATUS {
        use super::Field;
        pub const P_DESKEW_ERR: Field = Field::new(0xff, 0);
        pub const P_SYMUNLOCK_ERR: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_P_PORT_LANE_STATUS {
        use super::Field;
        pub const PHY_LINK_WIDTH: Field = Field::new(0x7e, 1);
        pub const PORT_LANE_REVERSAL: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_P_RCV_L0S_FTS_DET {
        use super::Field;
        pub const P_RCV_L0S_FTS_DET_MAX: Field = Field::new(0xff00, 8);
        pub const P_RCV_L0S_FTS_DET_MIN: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_RESERVED {
        use super::Field;
        pub const PCIE_RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_RXDET_OVERRIDE {
        use super::Field;
        pub const RxDetOvrEn: Field = Field::new(0x10000, 16);
        pub const RxDetOvrVal: Field = Field::new(0xffff, 0);
    }
    pub mod PCIE_RX_CNTL {
        use super::Field;
        pub const RX_FC_INIT_FROM_REG: Field = Field::new(0x8000, 15);
        pub const RX_GEN_ONE_NAK: Field = Field::new(0x4000, 14);
        pub const RX_IGNORE_AT_ERR: Field = Field::new(0x1000, 12);
        pub const RX_IGNORE_BE_ERR: Field = Field::new(0x2, 1);
        pub const RX_IGNORE_CFG_ERR: Field = Field::new(0x10, 4);
        pub const RX_IGNORE_CFG_UR: Field = Field::new(0x400, 10);
        pub const RX_IGNORE_CPLPREFIX_ERR: Field = Field::new(0x800000, 23);
        pub const RX_IGNORE_CPL_ERR: Field = Field::new(0x20, 5);
        pub const RX_IGNORE_CRC_ERR: Field = Field::new(0x8, 3);
        pub const RX_IGNORE_EP_ERR: Field = Field::new(0x40, 6);
        pub const RX_IGNORE_INVALIDPASID_ERR: Field = Field::new(0x1000000, 24);
        pub const RX_IGNORE_IO_ERR: Field = Field::new(0x1, 0);
        pub const RX_IGNORE_IO_UR: Field = Field::new(0x800, 11);
        pub const RX_IGNORE_LEN_MISMATCH_ERR: Field = Field::new(0x80, 7);
        pub const RX_IGNORE_MAXPREFIX_ERR: Field = Field::new(0x400000, 22);
        pub const RX_IGNORE_MAX_PAYLOAD_ERR: Field = Field::new(0x100, 8);
        pub const RX_IGNORE_MSG_ERR: Field = Field::new(0x4, 2);
        pub const RX_IGNORE_NOT_PASID_UR: Field = Field::new(0x2000000, 25);
        pub const RX_IGNORE_SHORTPREFIX_ERR: Field = Field::new(0x200000, 21);
        pub const RX_IGNORE_TC_ERR: Field = Field::new(0x200, 9);
        pub const RX_NAK_IF_FIFO_FULL: Field = Field::new(0x2000, 13);
        pub const RX_PCIE_CPL_TIMEOUT_DIS: Field = Field::new(0x100000, 20);
        pub const RX_RCB_CPL_TIMEOUT: Field = Field::new(0x70000, 16);
        pub const RX_RCB_CPL_TIMEOUT_MODE: Field = Field::new(0x80000, 19);
        pub const RX_RCB_FLR_TIMEOUT_DIS: Field = Field::new(0x8000000, 27);
        pub const RX_TPH_DIS: Field = Field::new(0x4000000, 26);
    }
    pub mod PCIE_RX_CNTL2 {
        use super::Field;
        pub const FLR_EXTEND_MODE: Field = Field::new(0x70000000, 28);
        pub const RX_IGNORE_EP_ATSTRANSREQ_UR: Field = Field::new(0x8, 3);
        pub const RX_IGNORE_EP_INVALIDPASID_UR: Field = Field::new(0x1, 0);
        pub const RX_IGNORE_EP_INVCPL_UR: Field = Field::new(0x20, 5);
        pub const RX_IGNORE_EP_PAGEREQMSG_UR: Field = Field::new(0x10, 4);
        pub const RX_IGNORE_EP_TRANSMRD_UR: Field = Field::new(0x2, 1);
        pub const RX_IGNORE_EP_TRANSMWR_UR: Field = Field::new(0x4, 2);
        pub const RX_RCB_LATENCY_EN: Field = Field::new(0x100, 8);
        pub const RX_RCB_LATENCY_MAX_COUNT: Field = Field::new(0x3ff0000, 16);
        pub const RX_RCB_LATENCY_SCALE: Field = Field::new(0xe00, 9);
        pub const SLVCPL_MEM_DS_EN: Field = Field::new(0x4000, 14);
        pub const SLVCPL_MEM_LS_EN: Field = Field::new(0x1000, 12);
        pub const SLVCPL_MEM_SD_EN: Field = Field::new(0x2000, 13);
    }
    pub mod PCIE_RX_CNTL3 {
        use super::Field;
        pub const RX_IGNORE_RC_INVCPLPASID_UR: Field = Field::new(0x10, 4);
        pub const RX_IGNORE_RC_INVREQ_UR: Field = Field::new(0x8, 3);
        pub const RX_IGNORE_RC_PRGRESPMSG_UR: Field = Field::new(0x4, 2);
        pub const RX_IGNORE_RC_TRANSMRDPASID_UR: Field = Field::new(0x1, 0);
        pub const RX_IGNORE_RC_TRANSMWRPASID_UR: Field = Field::new(0x2, 1);
    }
    pub mod PCIE_RX_CREDITS_ALLOCATED_CPL {
        use super::Field;
        pub const RX_CREDITS_ALLOCATED_CPLD: Field = Field::new(0xfff, 0);
        pub const RX_CREDITS_ALLOCATED_CPLH: Field = Field::new(0xff0000, 16);
    }
    pub mod PCIE_RX_CREDITS_ALLOCATED_NP {
        use super::Field;
        pub const RX_CREDITS_ALLOCATED_NPD: Field = Field::new(0xfff, 0);
        pub const RX_CREDITS_ALLOCATED_NPH: Field = Field::new(0xff0000, 16);
    }
    pub mod PCIE_RX_CREDITS_ALLOCATED_P {
        use super::Field;
        pub const RX_CREDITS_ALLOCATED_PD: Field = Field::new(0xfff, 0);
        pub const RX_CREDITS_ALLOCATED_PH: Field = Field::new(0xff0000, 16);
    }
    pub mod PCIE_RX_EXPECTED_SEQNUM {
        use super::Field;
        pub const RX_EXPECTED_SEQNUM: Field = Field::new(0xfff, 0);
    }
    pub mod PCIE_RX_LAST_TLP0 {
        use super::Field;
        pub const RX_LAST_TLP0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_RX_LAST_TLP1 {
        use super::Field;
        pub const RX_LAST_TLP1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_RX_LAST_TLP2 {
        use super::Field;
        pub const RX_LAST_TLP2: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_RX_LAST_TLP3 {
        use super::Field;
        pub const RX_LAST_TLP3: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_RX_NUM_NAK {
        use super::Field;
        pub const RX_NUM_NAK: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_RX_NUM_NAK_GENERATED {
        use super::Field;
        pub const RX_NUM_NAK_GENERATED: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_RX_VENDOR_SPECIFIC {
        use super::Field;
        pub const RX_VENDOR_DATA: Field = Field::new(0xffffff, 0);
        pub const RX_VENDOR_STATUS: Field = Field::new(0x1000000, 24);
    }
    pub mod PCIE_SCRATCH {
        use super::Field;
        pub const PCIE_SCRATCH: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_SECONDARY_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_SRIOV_CAP {
        use super::Field;
        pub const SRIOV_ARI_CAP_HIERARCHY_PRESERVED: Field = Field::new(0x2, 1);
        pub const SRIOV_VF_MIGRATION_CAP: Field = Field::new(0x1, 0);
        pub const SRIOV_VF_MIGRATION_INTR_MSG_NUM: Field = Field::new(0xffe00000, 21);
    }
    pub mod PCIE_SRIOV_CONTROL {
        use super::Field;
        pub const SRIOV_ARI_CAP_HIERARCHY: Field = Field::new(0x10, 4);
        pub const SRIOV_VF_ENABLE: Field = Field::new(0x1, 0);
        pub const SRIOV_VF_MIGRATION_ENABLE: Field = Field::new(0x2, 1);
        pub const SRIOV_VF_MIGRATION_INTR_ENABLE: Field = Field::new(0x4, 2);
        pub const SRIOV_VF_MSE: Field = Field::new(0x8, 3);
    }
    pub mod PCIE_SRIOV_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_SRIOV_FIRST_VF_OFFSET {
        use super::Field;
        pub const SRIOV_FIRST_VF_OFFSET: Field = Field::new(0xffff, 0);
    }
    pub mod PCIE_SRIOV_FUNC_DEP_LINK {
        use super::Field;
        pub const SRIOV_FUNC_DEP_LINK: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_SRIOV_INITIAL_VFS {
        use super::Field;
        pub const SRIOV_INITIAL_VFS: Field = Field::new(0xffff, 0);
    }
    pub mod PCIE_SRIOV_NUM_VFS {
        use super::Field;
        pub const SRIOV_NUM_VFS: Field = Field::new(0xffff, 0);
    }
    pub mod PCIE_SRIOV_STATUS {
        use super::Field;
        pub const SRIOV_VF_MIGRATION_STATUS: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_SRIOV_SUPPORTED_PAGE_SIZE {
        use super::Field;
        pub const SRIOV_SUPPORTED_PAGE_SIZE: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_SRIOV_SYSTEM_PAGE_SIZE {
        use super::Field;
        pub const SRIOV_SYSTEM_PAGE_SIZE: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_SRIOV_TOTAL_VFS {
        use super::Field;
        pub const SRIOV_TOTAL_VFS: Field = Field::new(0xffff, 0);
    }
    pub mod PCIE_SRIOV_VF_BASE_ADDR_0 {
        use super::Field;
        pub const VF_BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_SRIOV_VF_BASE_ADDR_1 {
        use super::Field;
        pub const VF_BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_SRIOV_VF_BASE_ADDR_2 {
        use super::Field;
        pub const VF_BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_SRIOV_VF_BASE_ADDR_3 {
        use super::Field;
        pub const VF_BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_SRIOV_VF_BASE_ADDR_4 {
        use super::Field;
        pub const VF_BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_SRIOV_VF_BASE_ADDR_5 {
        use super::Field;
        pub const VF_BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_SRIOV_VF_DEVICE_ID {
        use super::Field;
        pub const SRIOV_VF_DEVICE_ID: Field = Field::new(0xffff, 0);
    }
    pub mod PCIE_SRIOV_VF_MIGRATION_STATE_ARRAY_OFFSET {
        use super::Field;
        pub const SRIOV_VF_MIGRATION_STATE_ARRAY_OFFSET: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_SRIOV_VF_STRIDE {
        use super::Field;
        pub const SRIOV_VF_STRIDE: Field = Field::new(0xffff, 0);
    }
    pub mod PCIE_STRAP_F0 {
        use super::Field;
        pub const STRAP_F0_ACS_EN: Field = Field::new(0x40, 6);
        pub const STRAP_F0_AER_EN: Field = Field::new(0x20, 5);
        pub const STRAP_F0_ARI_EN: Field = Field::new(0x20000000, 29);
        pub const STRAP_F0_ATOMIC_64BIT_EN: Field = Field::new(0x80000, 19);
        pub const STRAP_F0_ATOMIC_EN: Field = Field::new(0x40000, 18);
        pub const STRAP_F0_ATOMIC_ROUTING_EN: Field = Field::new(0x100000, 20);
        pub const STRAP_F0_ATS_EN: Field = Field::new(0x400, 10);
        pub const STRAP_F0_BAR_EN: Field = Field::new(0x80, 7);
        pub const STRAP_F0_CPL_ABORT_ERR_EN: Field = Field::new(0x8000, 15);
        pub const STRAP_F0_DPA_EN: Field = Field::new(0x200, 9);
        pub const STRAP_F0_DSN_EN: Field = Field::new(0x10, 4);
        pub const STRAP_F0_ECRC_CHECK_EN: Field = Field::new(0x2000, 13);
        pub const STRAP_F0_ECRC_GEN_EN: Field = Field::new(0x4000, 14);
        pub const STRAP_F0_EN: Field = Field::new(0x1, 0);
        pub const STRAP_F0_LEGACY_DEVICE_TYPE_EN: Field = Field::new(0x2, 1);
        pub const STRAP_F0_MC_EN: Field = Field::new(0x20000, 17);
        pub const STRAP_F0_MSI_EN: Field = Field::new(0x4, 2);
        pub const STRAP_F0_MSI_MULTI_CAP: Field = Field::new(0xe00000, 21);
        pub const STRAP_F0_MSI_PERVECTOR_MASK_CAP: Field = Field::new(0x8000000, 27);
        pub const STRAP_F0_NO_RO_ENABLED_P2P_PASSING: Field = Field::new(0x10000000, 28);
        pub const STRAP_F0_PAGE_REQ_EN: Field = Field::new(0x800, 11);
        pub const STRAP_F0_PASID_EN: Field = Field::new(0x1000, 12);
        pub const STRAP_F0_POISONED_ADVISORY_NONFATAL: Field = Field::new(0x10000, 16);
        pub const STRAP_F0_PWR_EN: Field = Field::new(0x100, 8);
        pub const STRAP_F0_SRIOV_EN: Field = Field::new(0x40000000, 30);
        pub const STRAP_F0_VC_EN: Field = Field::new(0x8, 3);
        pub const STRAP_F0_VFn_MSI_MULTI_CAP: Field = Field::new(0x7000000, 24);
    }
    pub mod PCIE_STRAP_F1 {
        use super::Field;
        pub const STRAP_F1_ACS_EN: Field = Field::new(0x40, 6);
        pub const STRAP_F1_AER_EN: Field = Field::new(0x20, 5);
        pub const STRAP_F1_ATOMIC_64BIT_EN: Field = Field::new(0x80000, 19);
        pub const STRAP_F1_ATOMIC_EN: Field = Field::new(0x40000, 18);
        pub const STRAP_F1_ATOMIC_ROUTING_EN: Field = Field::new(0x100000, 20);
        pub const STRAP_F1_ATS_EN: Field = Field::new(0x400, 10);
        pub const STRAP_F1_BAR_EN: Field = Field::new(0x80, 7);
        pub const STRAP_F1_CPL_ABORT_ERR_EN: Field = Field::new(0x8000, 15);
        pub const STRAP_F1_DPA_EN: Field = Field::new(0x200, 9);
        pub const STRAP_F1_DSN_EN: Field = Field::new(0x10, 4);
        pub const STRAP_F1_ECRC_CHECK_EN: Field = Field::new(0x2000, 13);
        pub const STRAP_F1_ECRC_GEN_EN: Field = Field::new(0x4000, 14);
        pub const STRAP_F1_LEGACY_DEVICE_TYPE_EN: Field = Field::new(0x2, 1);
        pub const STRAP_F1_MSI_EN: Field = Field::new(0x4, 2);
        pub const STRAP_F1_MSI_MULTI_CAP: Field = Field::new(0xe00000, 21);
        pub const STRAP_F1_MSI_PERVECTOR_MASK_CAP: Field = Field::new(0x8000000, 27);
        pub const STRAP_F1_PAGE_REQ_EN: Field = Field::new(0x800, 11);
        pub const STRAP_F1_PASID_EN: Field = Field::new(0x1000, 12);
        pub const STRAP_F1_POISONED_ADVISORY_NONFATAL: Field = Field::new(0x10000, 16);
        pub const STRAP_F1_PWR_EN: Field = Field::new(0x100, 8);
        pub const STRAP_F1_VC_EN: Field = Field::new(0x8, 3);
    }
    pub mod PCIE_STRAP_F2 {
        use super::Field;
        pub const STRAP_F2_ACS_EN: Field = Field::new(0x40, 6);
        pub const STRAP_F2_AER_EN: Field = Field::new(0x20, 5);
        pub const STRAP_F2_ATOMIC_64BIT_EN: Field = Field::new(0x80000, 19);
        pub const STRAP_F2_ATOMIC_EN: Field = Field::new(0x40000, 18);
        pub const STRAP_F2_ATOMIC_ROUTING_EN: Field = Field::new(0x100000, 20);
        pub const STRAP_F2_ATS_EN: Field = Field::new(0x400, 10);
        pub const STRAP_F2_BAR_EN: Field = Field::new(0x80, 7);
        pub const STRAP_F2_CPL_ABORT_ERR_EN: Field = Field::new(0x8000, 15);
        pub const STRAP_F2_DPA_EN: Field = Field::new(0x200, 9);
        pub const STRAP_F2_DSN_EN: Field = Field::new(0x10, 4);
        pub const STRAP_F2_ECRC_CHECK_EN: Field = Field::new(0x2000, 13);
        pub const STRAP_F2_ECRC_GEN_EN: Field = Field::new(0x4000, 14);
        pub const STRAP_F2_LEGACY_DEVICE_TYPE_EN: Field = Field::new(0x2, 1);
        pub const STRAP_F2_MSI_EN: Field = Field::new(0x4, 2);
        pub const STRAP_F2_MSI_MULTI_CAP: Field = Field::new(0xe00000, 21);
        pub const STRAP_F2_MSI_PERVECTOR_MASK_CAP: Field = Field::new(0x8000000, 27);
        pub const STRAP_F2_PAGE_REQ_EN: Field = Field::new(0x800, 11);
        pub const STRAP_F2_PASID_EN: Field = Field::new(0x1000, 12);
        pub const STRAP_F2_POISONED_ADVISORY_NONFATAL: Field = Field::new(0x10000, 16);
        pub const STRAP_F2_PWR_EN: Field = Field::new(0x100, 8);
        pub const STRAP_F2_VC_EN: Field = Field::new(0x8, 3);
    }
    pub mod PCIE_STRAP_F3 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_STRAP_F4 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_STRAP_F5 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_STRAP_F6 {
        use super::Field;
        pub const RESERVED: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_STRAP_I2C_BD {
        use super::Field;
        pub const STRAP_BIF_DBG_I2C_EN: Field = Field::new(0x80, 7);
        pub const STRAP_BIF_I2C_SLV_ADR: Field = Field::new(0x7f, 0);
    }
    pub mod PCIE_STRAP_MISC {
        use super::Field;
        pub const STRAP_CLK_PM_EN: Field = Field::new(0x1000000, 24);
        pub const STRAP_ECN1P1_EN: Field = Field::new(0x2000000, 25);
        pub const STRAP_EXT_VC_COUNT: Field = Field::new(0x4000000, 26);
        pub const STRAP_FLR_EN: Field = Field::new(0x40000000, 30);
        pub const STRAP_INTERNAL_ERR_EN: Field = Field::new(0x80000000, 31);
        pub const STRAP_MAX_PASID_WIDTH: Field = Field::new(0x1f00, 8);
        pub const STRAP_MST_ADR64_EN: Field = Field::new(0x20000000, 29);
        pub const STRAP_PASID_EXE_PERMISSION_SUPPORTED: Field = Field::new(0x2000, 13);
        pub const STRAP_PASID_GLOBAL_INVALIDATE_SUPPORTED: Field = Field::new(0x8000, 15);
        pub const STRAP_PASID_PRIV_MODE_SUPPORTED: Field = Field::new(0x4000, 14);
        pub const STRAP_REVERSE_ALL: Field = Field::new(0x10000000, 28);
        pub const STRAP_TL_ALT_BUF_EN: Field = Field::new(0x10, 4);
    }
    pub mod PCIE_STRAP_MISC2 {
        use super::Field;
        pub const STRAP_GEN2_COMPLIANCE: Field = Field::new(0x2, 1);
        pub const STRAP_GEN3_COMPLIANCE: Field = Field::new(0x8, 3);
        pub const STRAP_MSTCPL_TIMEOUT_EN: Field = Field::new(0x4, 2);
        pub const STRAP_TPH_SUPPORTED: Field = Field::new(0x10, 4);
    }
    pub mod PCIE_STRAP_MSIX {
        use super::Field;
        pub const STRAP_F0_MSIX_EN: Field = Field::new(0x1, 0);
        pub const STRAP_F0_MSIX_TABLE_BIR: Field = Field::new(0xe, 1);
        pub const STRAP_F0_MSIX_TABLE_OFFSET: Field = Field::new(0xfffff000, 12);
    }
    pub mod PCIE_STRAP_PI {
        use super::Field;
        pub const STRAP_QUICKSIM_START: Field = Field::new(0x1, 0);
        pub const STRAP_TEST_TOGGLE_MODE: Field = Field::new(0x20000000, 29);
        pub const STRAP_TEST_TOGGLE_PATTERN: Field = Field::new(0x10000000, 28);
    }
    pub mod PCIE_TLP_PREFIX_LOG0 {
        use super::Field;
        pub const TLP_PREFIX: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_TLP_PREFIX_LOG1 {
        use super::Field;
        pub const TLP_PREFIX: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_TLP_PREFIX_LOG2 {
        use super::Field;
        pub const TLP_PREFIX: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_TLP_PREFIX_LOG3 {
        use super::Field;
        pub const TLP_PREFIX: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_TPH_REQR_CAP {
        use super::Field;
        pub const TPH_REQR_DEV_SPC_MODE_SUPPORTED: Field = Field::new(0x4, 2);
        pub const TPH_REQR_EXTND_TPH_REQR_SUPPORED: Field = Field::new(0x100, 8);
        pub const TPH_REQR_INT_VEC_MODE_SUPPORTED: Field = Field::new(0x2, 1);
        pub const TPH_REQR_NO_ST_MODE_SUPPORTED: Field = Field::new(0x1, 0);
        pub const TPH_REQR_ST_TABLE_LOCATION: Field = Field::new(0x600, 9);
        pub const TPH_REQR_ST_TABLE_SIZE: Field = Field::new(0x7ff0000, 16);
    }
    pub mod PCIE_TPH_REQR_CNTL {
        use super::Field;
        pub const TPH_REQR_EN: Field = Field::new(0x300, 8);
        pub const TPH_REQR_ST_MODE_SEL: Field = Field::new(0x7, 0);
    }
    pub mod PCIE_TPH_REQR_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_TX_ACK_LATENCY_LIMIT {
        use super::Field;
        pub const TX_ACK_LATENCY_LIMIT: Field = Field::new(0xfff, 0);
        pub const TX_ACK_LATENCY_LIMIT_OVERWRITE: Field = Field::new(0x1000, 12);
    }
    pub mod PCIE_TX_CNTL {
        use super::Field;
        pub const TX_CLEAR_EXTRA_PM_REQS: Field = Field::new(0x400000, 22);
        pub const TX_CPL_PASS_P: Field = Field::new(0x100000, 20);
        pub const TX_F0_TPH_DIS: Field = Field::new(0x1000000, 24);
        pub const TX_F1_TPH_DIS: Field = Field::new(0x2000000, 25);
        pub const TX_F2_TPH_DIS: Field = Field::new(0x4000000, 26);
        pub const TX_FC_UPDATE_TIMEOUT_DIS: Field = Field::new(0x800000, 23);
        pub const TX_FLUSH_TLP_DIS: Field = Field::new(0x8000, 15);
        pub const TX_NP_PASS_P: Field = Field::new(0x200000, 21);
        pub const TX_PACK_PACKET_DIS: Field = Field::new(0x4000, 14);
        pub const TX_RO_OVERRIDE: Field = Field::new(0x3000, 12);
        pub const TX_SNR_OVERRIDE: Field = Field::new(0xc00, 10);
    }
    pub mod PCIE_TX_CREDITS_ADVT_CPL {
        use super::Field;
        pub const TX_CREDITS_ADVT_CPLD: Field = Field::new(0xfff, 0);
        pub const TX_CREDITS_ADVT_CPLH: Field = Field::new(0xff0000, 16);
    }
    pub mod PCIE_TX_CREDITS_ADVT_NP {
        use super::Field;
        pub const TX_CREDITS_ADVT_NPD: Field = Field::new(0xfff, 0);
        pub const TX_CREDITS_ADVT_NPH: Field = Field::new(0xff0000, 16);
    }
    pub mod PCIE_TX_CREDITS_ADVT_P {
        use super::Field;
        pub const TX_CREDITS_ADVT_PD: Field = Field::new(0xfff, 0);
        pub const TX_CREDITS_ADVT_PH: Field = Field::new(0xff0000, 16);
    }
    pub mod PCIE_TX_CREDITS_FCU_THRESHOLD {
        use super::Field;
        pub const TX_FCU_THRESHOLD_CPL_VC0: Field = Field::new(0x700, 8);
        pub const TX_FCU_THRESHOLD_CPL_VC1: Field = Field::new(0x7000000, 24);
        pub const TX_FCU_THRESHOLD_NP_VC0: Field = Field::new(0x70, 4);
        pub const TX_FCU_THRESHOLD_NP_VC1: Field = Field::new(0x700000, 20);
        pub const TX_FCU_THRESHOLD_P_VC0: Field = Field::new(0x7, 0);
        pub const TX_FCU_THRESHOLD_P_VC1: Field = Field::new(0x70000, 16);
    }
    pub mod PCIE_TX_CREDITS_INIT_CPL {
        use super::Field;
        pub const TX_CREDITS_INIT_CPLD: Field = Field::new(0xfff, 0);
        pub const TX_CREDITS_INIT_CPLH: Field = Field::new(0xff0000, 16);
    }
    pub mod PCIE_TX_CREDITS_INIT_NP {
        use super::Field;
        pub const TX_CREDITS_INIT_NPD: Field = Field::new(0xfff, 0);
        pub const TX_CREDITS_INIT_NPH: Field = Field::new(0xff0000, 16);
    }
    pub mod PCIE_TX_CREDITS_INIT_P {
        use super::Field;
        pub const TX_CREDITS_INIT_PD: Field = Field::new(0xfff, 0);
        pub const TX_CREDITS_INIT_PH: Field = Field::new(0xff0000, 16);
    }
    pub mod PCIE_TX_CREDITS_STATUS {
        use super::Field;
        pub const TX_CREDITS_CUR_STATUS_CPLD: Field = Field::new(0x100000, 20);
        pub const TX_CREDITS_CUR_STATUS_CPLH: Field = Field::new(0x200000, 21);
        pub const TX_CREDITS_CUR_STATUS_NPD: Field = Field::new(0x40000, 18);
        pub const TX_CREDITS_CUR_STATUS_NPH: Field = Field::new(0x80000, 19);
        pub const TX_CREDITS_CUR_STATUS_PD: Field = Field::new(0x10000, 16);
        pub const TX_CREDITS_CUR_STATUS_PH: Field = Field::new(0x20000, 17);
        pub const TX_CREDITS_ERR_CPLD: Field = Field::new(0x10, 4);
        pub const TX_CREDITS_ERR_CPLH: Field = Field::new(0x20, 5);
        pub const TX_CREDITS_ERR_NPD: Field = Field::new(0x4, 2);
        pub const TX_CREDITS_ERR_NPH: Field = Field::new(0x8, 3);
        pub const TX_CREDITS_ERR_PD: Field = Field::new(0x1, 0);
        pub const TX_CREDITS_ERR_PH: Field = Field::new(0x2, 1);
    }
    pub mod PCIE_TX_F0_ATTR_CNTL {
        use super::Field;
        pub const TX_F0_IDO_OVERRIDE_CPL: Field = Field::new(0x30, 4);
        pub const TX_F0_IDO_OVERRIDE_NP: Field = Field::new(0xc, 2);
        pub const TX_F0_IDO_OVERRIDE_P: Field = Field::new(0x3, 0);
        pub const TX_F0_RO_OVERRIDE_NP: Field = Field::new(0x300, 8);
        pub const TX_F0_RO_OVERRIDE_P: Field = Field::new(0xc0, 6);
        pub const TX_F0_SNR_OVERRIDE_NP: Field = Field::new(0x3000, 12);
        pub const TX_F0_SNR_OVERRIDE_P: Field = Field::new(0xc00, 10);
    }
    pub mod PCIE_TX_F1_F2_ATTR_CNTL {
        use super::Field;
        pub const TX_F1_IDO_OVERRIDE_CPL: Field = Field::new(0x30, 4);
        pub const TX_F1_IDO_OVERRIDE_NP: Field = Field::new(0xc, 2);
        pub const TX_F1_IDO_OVERRIDE_P: Field = Field::new(0x3, 0);
        pub const TX_F1_RO_OVERRIDE_NP: Field = Field::new(0x300, 8);
        pub const TX_F1_RO_OVERRIDE_P: Field = Field::new(0xc0, 6);
        pub const TX_F1_SNR_OVERRIDE_NP: Field = Field::new(0x3000, 12);
        pub const TX_F1_SNR_OVERRIDE_P: Field = Field::new(0xc00, 10);
        pub const TX_F2_IDO_OVERRIDE_CPL: Field = Field::new(0x300000, 20);
        pub const TX_F2_IDO_OVERRIDE_NP: Field = Field::new(0xc0000, 18);
        pub const TX_F2_IDO_OVERRIDE_P: Field = Field::new(0x30000, 16);
        pub const TX_F2_RO_OVERRIDE_NP: Field = Field::new(0x3000000, 24);
        pub const TX_F2_RO_OVERRIDE_P: Field = Field::new(0xc00000, 22);
        pub const TX_F2_SNR_OVERRIDE_NP: Field = Field::new(0x30000000, 28);
        pub const TX_F2_SNR_OVERRIDE_P: Field = Field::new(0xc000000, 26);
    }
    pub mod PCIE_TX_LAST_TLP0 {
        use super::Field;
        pub const TX_LAST_TLP0: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_TX_LAST_TLP1 {
        use super::Field;
        pub const TX_LAST_TLP1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_TX_LAST_TLP2 {
        use super::Field;
        pub const TX_LAST_TLP2: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_TX_LAST_TLP3 {
        use super::Field;
        pub const TX_LAST_TLP3: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_TX_LTR_CNTL {
        use super::Field;
        pub const LTR_PRIV_MSG_DIS_IN_PM_NON_D0: Field = Field::new(0x4000, 14);
        pub const LTR_PRIV_NS_LONG_VALUE: Field = Field::new(0x1c00, 10);
        pub const LTR_PRIV_NS_REQUIREMENT: Field = Field::new(0x2000, 13);
        pub const LTR_PRIV_NS_SHORT_VALUE: Field = Field::new(0x380, 7);
        pub const LTR_PRIV_RST_LTR_IN_DL_DOWN: Field = Field::new(0x8000, 15);
        pub const LTR_PRIV_S_LONG_VALUE: Field = Field::new(0x38, 3);
        pub const LTR_PRIV_S_REQUIREMENT: Field = Field::new(0x40, 6);
        pub const LTR_PRIV_S_SHORT_VALUE: Field = Field::new(0x7, 0);
        pub const TX_CHK_FC_FOR_L1: Field = Field::new(0x10000, 16);
    }
    pub mod PCIE_TX_REPLAY {
        use super::Field;
        pub const TX_REPLAY_NUM: Field = Field::new(0x7, 0);
        pub const TX_REPLAY_TIMER: Field = Field::new(0xffff0000, 16);
        pub const TX_REPLAY_TIMER_OVERWRITE: Field = Field::new(0x8000, 15);
    }
    pub mod PCIE_TX_REQUESTER_ID {
        use super::Field;
        pub const TX_REQUESTER_ID_BUS: Field = Field::new(0xff00, 8);
        pub const TX_REQUESTER_ID_DEVICE: Field = Field::new(0xf8, 3);
        pub const TX_REQUESTER_ID_FUNCTION: Field = Field::new(0x7, 0);
    }
    pub mod PCIE_TX_REQUEST_NUM_CNTL {
        use super::Field;
        pub const TX_NUM_OUTSTANDING_NP: Field = Field::new(0x3f000000, 24);
        pub const TX_NUM_OUTSTANDING_NP_EN: Field = Field::new(0x80000000, 31);
        pub const TX_NUM_OUTSTANDING_NP_VC1_EN: Field = Field::new(0x40000000, 30);
    }
    pub mod PCIE_TX_SEQ {
        use super::Field;
        pub const TX_ACKD_SEQ: Field = Field::new(0xfff0000, 16);
        pub const TX_NEXT_TRANSMIT_SEQ: Field = Field::new(0xfff, 0);
    }
    pub mod PCIE_TX_VENDOR_SPECIFIC {
        use super::Field;
        pub const TX_VENDOR_DATA: Field = Field::new(0xffffff, 0);
    }
    pub mod PCIE_UNCORR_ERR_MASK {
        use super::Field;
        pub const ACS_VIOLATION_MASK: Field = Field::new(0x200000, 21);
        pub const ATOMICOP_EGRESS_BLOCKED_MASK: Field = Field::new(0x1000000, 24);
        pub const CPL_ABORT_ERR_MASK: Field = Field::new(0x8000, 15);
        pub const CPL_TIMEOUT_MASK: Field = Field::new(0x4000, 14);
        pub const DLP_ERR_MASK: Field = Field::new(0x10, 4);
        pub const ECRC_ERR_MASK: Field = Field::new(0x80000, 19);
        pub const FC_ERR_MASK: Field = Field::new(0x2000, 13);
        pub const MAL_TLP_MASK: Field = Field::new(0x40000, 18);
        pub const MC_BLOCKED_TLP_MASK: Field = Field::new(0x800000, 23);
        pub const PSN_ERR_MASK: Field = Field::new(0x1000, 12);
        pub const RCV_OVFL_MASK: Field = Field::new(0x20000, 17);
        pub const SURPDN_ERR_MASK: Field = Field::new(0x20, 5);
        pub const TLP_PREFIX_BLOCKED_ERR_MASK: Field = Field::new(0x2000000, 25);
        pub const UNCORR_INT_ERR_MASK: Field = Field::new(0x400000, 22);
        pub const UNEXP_CPL_MASK: Field = Field::new(0x10000, 16);
        pub const UNSUPP_REQ_ERR_MASK: Field = Field::new(0x100000, 20);
    }
    pub mod PCIE_UNCORR_ERR_SEVERITY {
        use super::Field;
        pub const ACS_VIOLATION_SEVERITY: Field = Field::new(0x200000, 21);
        pub const ATOMICOP_EGRESS_BLOCKED_SEVERITY: Field = Field::new(0x1000000, 24);
        pub const CPL_ABORT_ERR_SEVERITY: Field = Field::new(0x8000, 15);
        pub const CPL_TIMEOUT_SEVERITY: Field = Field::new(0x4000, 14);
        pub const DLP_ERR_SEVERITY: Field = Field::new(0x10, 4);
        pub const ECRC_ERR_SEVERITY: Field = Field::new(0x80000, 19);
        pub const FC_ERR_SEVERITY: Field = Field::new(0x2000, 13);
        pub const MAL_TLP_SEVERITY: Field = Field::new(0x40000, 18);
        pub const MC_BLOCKED_TLP_SEVERITY: Field = Field::new(0x800000, 23);
        pub const PSN_ERR_SEVERITY: Field = Field::new(0x1000, 12);
        pub const RCV_OVFL_SEVERITY: Field = Field::new(0x20000, 17);
        pub const SURPDN_ERR_SEVERITY: Field = Field::new(0x20, 5);
        pub const TLP_PREFIX_BLOCKED_ERR_SEVERITY: Field = Field::new(0x2000000, 25);
        pub const UNCORR_INT_ERR_SEVERITY: Field = Field::new(0x400000, 22);
        pub const UNEXP_CPL_SEVERITY: Field = Field::new(0x10000, 16);
        pub const UNSUPP_REQ_ERR_SEVERITY: Field = Field::new(0x100000, 20);
    }
    pub mod PCIE_UNCORR_ERR_STATUS {
        use super::Field;
        pub const ACS_VIOLATION_STATUS: Field = Field::new(0x200000, 21);
        pub const ATOMICOP_EGRESS_BLOCKED_STATUS: Field = Field::new(0x1000000, 24);
        pub const CPL_ABORT_ERR_STATUS: Field = Field::new(0x8000, 15);
        pub const CPL_TIMEOUT_STATUS: Field = Field::new(0x4000, 14);
        pub const DLP_ERR_STATUS: Field = Field::new(0x10, 4);
        pub const ECRC_ERR_STATUS: Field = Field::new(0x80000, 19);
        pub const FC_ERR_STATUS: Field = Field::new(0x2000, 13);
        pub const MAL_TLP_STATUS: Field = Field::new(0x40000, 18);
        pub const MC_BLOCKED_TLP_STATUS: Field = Field::new(0x800000, 23);
        pub const PSN_ERR_STATUS: Field = Field::new(0x1000, 12);
        pub const RCV_OVFL_STATUS: Field = Field::new(0x20000, 17);
        pub const SURPDN_ERR_STATUS: Field = Field::new(0x20, 5);
        pub const TLP_PREFIX_BLOCKED_ERR_STATUS: Field = Field::new(0x2000000, 25);
        pub const UNCORR_INT_ERR_STATUS: Field = Field::new(0x400000, 22);
        pub const UNEXP_CPL_STATUS: Field = Field::new(0x10000, 16);
        pub const UNSUPP_REQ_ERR_STATUS: Field = Field::new(0x100000, 20);
    }
    pub mod PCIE_VC0_RESOURCE_CAP {
        use super::Field;
        pub const MAX_TIME_SLOTS: Field = Field::new(0x3f0000, 16);
        pub const PORT_ARB_CAP: Field = Field::new(0xff, 0);
        pub const PORT_ARB_TABLE_OFFSET: Field = Field::new(0xff000000, 24);
        pub const REJECT_SNOOP_TRANS: Field = Field::new(0x8000, 15);
    }
    pub mod PCIE_VC0_RESOURCE_CNTL {
        use super::Field;
        pub const LOAD_PORT_ARB_TABLE: Field = Field::new(0x10000, 16);
        pub const PORT_ARB_SELECT: Field = Field::new(0xe0000, 17);
        pub const TC_VC_MAP_TC0: Field = Field::new(0x1, 0);
        pub const TC_VC_MAP_TC1_7: Field = Field::new(0xfe, 1);
        pub const VC_ENABLE: Field = Field::new(0x80000000, 31);
        pub const VC_ID: Field = Field::new(0x7000000, 24);
    }
    pub mod PCIE_VC0_RESOURCE_STATUS {
        use super::Field;
        pub const PORT_ARB_TABLE_STATUS: Field = Field::new(0x1, 0);
        pub const VC_NEGOTIATION_PENDING: Field = Field::new(0x2, 1);
    }
    pub mod PCIE_VC1_RESOURCE_CAP {
        use super::Field;
        pub const MAX_TIME_SLOTS: Field = Field::new(0x3f0000, 16);
        pub const PORT_ARB_CAP: Field = Field::new(0xff, 0);
        pub const PORT_ARB_TABLE_OFFSET: Field = Field::new(0xff000000, 24);
        pub const REJECT_SNOOP_TRANS: Field = Field::new(0x8000, 15);
    }
    pub mod PCIE_VC1_RESOURCE_CNTL {
        use super::Field;
        pub const LOAD_PORT_ARB_TABLE: Field = Field::new(0x10000, 16);
        pub const PORT_ARB_SELECT: Field = Field::new(0xe0000, 17);
        pub const TC_VC_MAP_TC0: Field = Field::new(0x1, 0);
        pub const TC_VC_MAP_TC1_7: Field = Field::new(0xfe, 1);
        pub const VC_ENABLE: Field = Field::new(0x80000000, 31);
        pub const VC_ID: Field = Field::new(0x7000000, 24);
    }
    pub mod PCIE_VC1_RESOURCE_STATUS {
        use super::Field;
        pub const PORT_ARB_TABLE_STATUS: Field = Field::new(0x1, 0);
        pub const VC_NEGOTIATION_PENDING: Field = Field::new(0x2, 1);
    }
    pub mod PCIE_VC_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_VENDOR_SPECIFIC1 {
        use super::Field;
        pub const SCRATCH: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC2 {
        use super::Field;
        pub const SCRATCH: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC_ENH_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_VENDOR_SPECIFIC_ENH_CAP_LIST_GPUIOV {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xffff, 0);
        pub const CAP_VER: Field = Field::new(0xf0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xfff00000, 20);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR {
        use super::Field;
        pub const VSEC_ID: Field = Field::new(0xffff, 0);
        pub const VSEC_LENGTH: Field = Field::new(0xfff00000, 20);
        pub const VSEC_REV: Field = Field::new(0xf0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV {
        use super::Field;
        pub const VSEC_ID: Field = Field::new(0xffff, 0);
        pub const VSEC_LENGTH: Field = Field::new(0xfff00000, 20);
        pub const VSEC_REV: Field = Field::new(0xf0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_CMD_CTRL_N_FUNC {
        use super::Field;
        pub const CMD_CONTROL: Field = Field::new(0xff, 0);
        pub const FCN_ID: Field = Field::new(0xff00, 8);
        pub const NXT_FCN_ID: Field = Field::new(0xff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_CMD_STATUS {
        use super::Field;
        pub const CMD_STATUS: Field = Field::new(0xff, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_CONTEXT {
        use super::Field;
        pub const CNTXT_OFFSET: Field = Field::new(0xfffc0000, 18);
        pub const CNTXT_SIZE: Field = Field::new(0x7f, 0);
        pub const LOC: Field = Field::new(0x80, 7);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_GPU_IDLE_LAT {
        use super::Field;
        pub const GPU_IDLE_LATENCY: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE0 {
        use super::Field;
        pub const LOWER: Field = Field::new(0xffff, 0);
        pub const UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE1 {
        use super::Field;
        pub const LOWER: Field = Field::new(0xffff, 0);
        pub const UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE2 {
        use super::Field;
        pub const LOWER: Field = Field::new(0xffff, 0);
        pub const UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE3 {
        use super::Field;
        pub const LOWER: Field = Field::new(0xffff, 0);
        pub const UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE4 {
        use super::Field;
        pub const LOWER: Field = Field::new(0xffff, 0);
        pub const UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_MMIO_MAP_RANGE5 {
        use super::Field;
        pub const LOWER: Field = Field::new(0xffff, 0);
        pub const UPPER: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_OFFSETS {
        use super::Field;
        pub const AUTO_SCH_OFFSET: Field = Field::new(0xff0000, 16);
        pub const DISP_OFFSET: Field = Field::new(0xff000000, 24);
        pub const GPU_INFO_OFFSET: Field = Field::new(0xff00, 8);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_RESET_CONTROL {
        use super::Field;
        pub const SOFT_PF_FLR: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_RESET_NOTIFICATION {
        use super::Field;
        pub const RESET_NOTIFICATION: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_SCH_0 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_SCH_1 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_SCH_2 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_SCH_3 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_SRIOV_SHADOW {
        use super::Field;
        pub const VF_EN: Field = Field::new(0x1, 0);
        pub const VF_NUM: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_TOTAL_FB {
        use super::Field;
        pub const TOTAL_FB_AVAILABLE: Field = Field::new(0xffff0000, 16);
        pub const TOTAL_FB_CONSUMED: Field = Field::new(0xffff, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF0_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF10_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF11_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF12_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF13_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF14_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF15_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF1_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF2_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF3_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF4_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF5_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF6_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF7_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF8_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VF9_FB {
        use super::Field;
        pub const FB_OFFSET: Field = Field::new(0xffff, 0);
        pub const FB_SIZE: Field = Field::new(0xffff0000, 16);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VM_BUSY_STATUS {
        use super::Field;
        pub const VM_BUSY_STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_VENDOR_SPECIFIC_HDR_GPUIOV_VM_INIT_STATUS {
        use super::Field;
        pub const VM_INIT_STATUS: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_WPR_CNTL {
        use super::Field;
        pub const WPR_RESET_COR_EN: Field = Field::new(0x8, 3);
        pub const WPR_RESET_HOT_RST_EN: Field = Field::new(0x1, 0);
        pub const WPR_RESET_LNK_DIS_EN: Field = Field::new(0x4, 2);
        pub const WPR_RESET_LNK_DWN_EN: Field = Field::new(0x2, 1);
        pub const WPR_RESET_PHY_EN: Field = Field::new(0x40, 6);
        pub const WPR_RESET_REG_EN: Field = Field::new(0x10, 4);
        pub const WPR_RESET_STY_EN: Field = Field::new(0x20, 5);
    }
    pub mod PCIE_WRAP_DTM_MISC {
        use super::Field;
        pub const DTM_BULKPHY_FREQDIV_OVERRIDE: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_WRAP_MISC {
        use super::Field;
        pub const STRAP_BIF_HOLD_TRAINING_STICKY: Field = Field::new(0x2, 1);
        pub const STRAP_BIF_QUICKSIM_START: Field = Field::new(0x4, 2);
    }
    pub mod PCIE_WRAP_PIF_MISC {
        use super::Field;
        pub const DTM_PIF_ATSEL_DI: Field = Field::new(0x100, 8);
        pub const DTM_PIF_ATSEL_FI: Field = Field::new(0x80, 7);
        pub const DTM_PIF_DELAY_DI: Field = Field::new(0x70, 4);
        pub const DTM_PIF_DELAY_FI: Field = Field::new(0x7, 0);
    }
    pub mod PCIE_WRAP_REG_TARG_MISC {
        use super::Field;
        pub const CLKEN_MASK: Field = Field::new(0x1, 0);
    }
    pub mod PCIE_WRAP_SCRATCH1 {
        use super::Field;
        pub const PCIE_WRAP_SCRATCH1: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_WRAP_SCRATCH2 {
        use super::Field;
        pub const PCIE_WRAP_SCRATCH2: Field = Field::new(0xffffffff, 0);
    }
    pub mod PCIE_WRAP_TURNAROUND_DAISYCHAIN {
        use super::Field;
        pub const END_BIFCORE_REGISTER_DAISYCHAIN: Field = Field::new(0x1, 0);
        pub const END_WRAPPER_REGISTER_DAISYCHAIN: Field = Field::new(0x2, 1);
    }
    pub mod PEER0_FB_OFFSET_HI {
        use super::Field;
        pub const PEER0_FB_OFFSET_HI: Field = Field::new(0xfffff, 0);
    }
    pub mod PEER0_FB_OFFSET_LO {
        use super::Field;
        pub const PEER0_FB_EN: Field = Field::new(0x80000000, 31);
        pub const PEER0_FB_OFFSET_LO: Field = Field::new(0xfffff, 0);
    }
    pub mod PEER1_FB_OFFSET_HI {
        use super::Field;
        pub const PEER1_FB_OFFSET_HI: Field = Field::new(0xfffff, 0);
    }
    pub mod PEER1_FB_OFFSET_LO {
        use super::Field;
        pub const PEER1_FB_EN: Field = Field::new(0x80000000, 31);
        pub const PEER1_FB_OFFSET_LO: Field = Field::new(0xfffff, 0);
    }
    pub mod PEER2_FB_OFFSET_HI {
        use super::Field;
        pub const PEER2_FB_OFFSET_HI: Field = Field::new(0xfffff, 0);
    }
    pub mod PEER2_FB_OFFSET_LO {
        use super::Field;
        pub const PEER2_FB_EN: Field = Field::new(0x80000000, 31);
        pub const PEER2_FB_OFFSET_LO: Field = Field::new(0xfffff, 0);
    }
    pub mod PEER3_FB_OFFSET_HI {
        use super::Field;
        pub const PEER3_FB_OFFSET_HI: Field = Field::new(0xfffff, 0);
    }
    pub mod PEER3_FB_OFFSET_LO {
        use super::Field;
        pub const PEER3_FB_EN: Field = Field::new(0x80000000, 31);
        pub const PEER3_FB_OFFSET_LO: Field = Field::new(0xfffff, 0);
    }
    pub mod PEER_REG_RANGE0 {
        use super::Field;
        pub const END_ADDR: Field = Field::new(0xffff0000, 16);
        pub const START_ADDR: Field = Field::new(0xffff, 0);
    }
    pub mod PEER_REG_RANGE1 {
        use super::Field;
        pub const END_ADDR: Field = Field::new(0xffff0000, 16);
        pub const START_ADDR: Field = Field::new(0xffff, 0);
    }
    pub mod PMI_CAP {
        use super::Field;
        pub const AUX_CURRENT: Field = Field::new(0x1c0, 6);
        pub const D1_SUPPORT: Field = Field::new(0x200, 9);
        pub const D2_SUPPORT: Field = Field::new(0x400, 10);
        pub const DEV_SPECIFIC_INIT: Field = Field::new(0x20, 5);
        pub const PME_CLOCK: Field = Field::new(0x8, 3);
        pub const PME_SUPPORT: Field = Field::new(0xf800, 11);
        pub const VERSION: Field = Field::new(0x7, 0);
    }
    pub mod PMI_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xff, 0);
        pub const NEXT_PTR: Field = Field::new(0xff00, 8);
    }
    pub mod PMI_STATUS_CNTL {
        use super::Field;
        pub const B2_B3_SUPPORT: Field = Field::new(0x400000, 22);
        pub const BUS_PWR_EN: Field = Field::new(0x800000, 23);
        pub const DATA_SCALE: Field = Field::new(0x6000, 13);
        pub const DATA_SELECT: Field = Field::new(0x1e00, 9);
        pub const NO_SOFT_RESET: Field = Field::new(0x8, 3);
        pub const PME_EN: Field = Field::new(0x100, 8);
        pub const PME_STATUS: Field = Field::new(0x8000, 15);
        pub const PMI_DATA: Field = Field::new(0xff000000, 24);
        pub const POWER_STATE: Field = Field::new(0x3, 0);
    }
    pub mod PROG_INTERFACE {
        use super::Field;
        pub const PROG_INTERFACE: Field = Field::new(0xff, 0);
    }
    pub mod REG_ADAPT_pciecore0_CONTROL {
        use super::Field;
        pub const ACCESS_MODE_pciecore0: Field = Field::new(0x1, 0);
    }
    pub mod REG_ADAPT_pif0_CONTROL {
        use super::Field;
        pub const ACCESS_MODE_pif0: Field = Field::new(0x1, 0);
    }
    pub mod REG_ADAPT_pwregr_CONTROL {
        use super::Field;
        pub const ACCESS_MODE_pwregr: Field = Field::new(0x1, 0);
    }
    pub mod REG_ADAPT_pwregt_CONTROL {
        use super::Field;
        pub const ACCESS_MODE_pwregt: Field = Field::new(0x1, 0);
    }
    pub mod REMAP_HDP_MEM_FLUSH_CNTL {
        use super::Field;
        pub const ADDRESS: Field = Field::new(0x7fffc, 2);
    }
    pub mod REMAP_HDP_REG_FLUSH_CNTL {
        use super::Field;
        pub const ADDRESS: Field = Field::new(0x7fffc, 2);
    }
    pub mod REVISION_ID {
        use super::Field;
        pub const MAJOR_REV_ID: Field = Field::new(0xf0, 4);
        pub const MINOR_REV_ID: Field = Field::new(0xf, 0);
    }
    pub mod ROM_BASE_ADDR {
        use super::Field;
        pub const BASE_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SLAVE_HANG_ERROR {
        use super::Field;
        pub const AUDIO_HANG_ERROR: Field = Field::new(0x10, 4);
        pub const CEC_HANG_ERROR: Field = Field::new(0x20, 5);
        pub const DOORBELL_HANG_ERROR: Field = Field::new(0x100, 8);
        pub const GARLIC_HANG_ERROR: Field = Field::new(0x200, 9);
        pub const HDP_HANG_ERROR: Field = Field::new(0x2, 1);
        pub const ROM_HANG_ERROR: Field = Field::new(0x8, 3);
        pub const SRBM_HANG_ERROR: Field = Field::new(0x1, 0);
        pub const VGA_HANG_ERROR: Field = Field::new(0x4, 2);
        pub const XDMA_HANG_ERROR: Field = Field::new(0x80, 7);
    }
    pub mod SLAVE_HANG_PROTECTION_CNTL {
        use super::Field;
        pub const HANG_PROTECTION_TIMER_SEL: Field = Field::new(0xe, 1);
    }
    pub mod SLAVE_REQ_CREDIT_CNTL {
        use super::Field;
        pub const BIF_AZ_REQ_CREDIT: Field = Field::new(0x100000, 20);
        pub const BIF_HDP_REQ_CREDIT: Field = Field::new(0x7c00, 10);
        pub const BIF_ROM_REQ_CREDIT: Field = Field::new(0x8000, 15);
        pub const BIF_SRBM_REQ_CREDIT: Field = Field::new(0x1f, 0);
        pub const BIF_VGA_REQ_CREDIT: Field = Field::new(0x1e0, 5);
        pub const BIF_XDMA_REQ_CREDIT: Field = Field::new(0x7e000000, 25);
    }
    pub mod SMU_BIF_VDDGFX_PWR_STATUS {
        use super::Field;
        pub const VDDGFX_GFX_PWR_OFF: Field = Field::new(0x1, 0);
    }
    pub mod STATUS {
        use super::Field;
        pub const CAP_LIST: Field = Field::new(0x10, 4);
        pub const DEVSEL_TIMING: Field = Field::new(0x600, 9);
        pub const FAST_BACK_CAPABLE: Field = Field::new(0x80, 7);
        pub const INT_STATUS: Field = Field::new(0x8, 3);
        pub const MASTER_DATA_PARITY_ERROR: Field = Field::new(0x100, 8);
        pub const PARITY_ERROR_DETECTED: Field = Field::new(0x8000, 15);
        pub const PCI_66_EN: Field = Field::new(0x20, 5);
        pub const RECEIVED_MASTER_ABORT: Field = Field::new(0x2000, 13);
        pub const RECEIVED_TARGET_ABORT: Field = Field::new(0x1000, 12);
        pub const SIGNALED_SYSTEM_ERROR: Field = Field::new(0x4000, 14);
        pub const SIGNAL_TARGET_ABORT: Field = Field::new(0x800, 11);
    }
    pub mod SUB_CLASS {
        use super::Field;
        pub const SUB_CLASS: Field = Field::new(0xff, 0);
    }
    pub mod SWRST_COMMAND_0 {
        use super::Field;
        pub const BIF0_CALIB_RESET: Field = Field::new(0x20000, 17);
        pub const BIF0_CONFIG_RESET: Field = Field::new(0x400000, 22);
        pub const BIF0_CORE_RESET: Field = Field::new(0x40000, 18);
        pub const BIF0_GLOBAL_RESET: Field = Field::new(0x10000, 16);
        pub const BIF0_PHY_RESET: Field = Field::new(0x100000, 20);
        pub const BIF0_REGISTER_RESET: Field = Field::new(0x80000, 19);
        pub const BIF0_STICKY_RESET: Field = Field::new(0x200000, 21);
        pub const BIF_STRAPREG_RESET: Field = Field::new(0x8000, 15);
    }
    pub mod SWRST_COMMAND_1 {
        use super::Field;
        pub const CMDCFGEN: Field = Field::new(0x20000000, 29);
        pub const RESETCPM: Field = Field::new(0x8000, 15);
        pub const RESETHLTR: Field = Field::new(0x4000, 14);
        pub const RESETIMPARB0: Field = Field::new(0x100000, 20);
        pub const RESETIMPARB1: Field = Field::new(0x200000, 21);
        pub const RESETLANEMUX: Field = Field::new(0x4, 2);
        pub const RESETLC: Field = Field::new(0x40, 6);
        pub const RESETMNTR: Field = Field::new(0x2000, 13);
        pub const RESETPCFG: Field = Field::new(0x2, 1);
        pub const RESETPHY0: Field = Field::new(0x1000000, 24);
        pub const RESETPHY1: Field = Field::new(0x2000000, 25);
        pub const RESETPIF0: Field = Field::new(0x10000, 16);
        pub const RESETPIF1: Field = Field::new(0x20000, 17);
        pub const RESETSRBM0: Field = Field::new(0x10, 4);
        pub const RESETSRBM1: Field = Field::new(0x20, 5);
        pub const RESETWRAPREGS: Field = Field::new(0x8, 3);
        pub const SWITCHCLK: Field = Field::new(0x1, 0);
        pub const SYNCIDLEPIF0: Field = Field::new(0x100, 8);
        pub const SYNCIDLEPIF1: Field = Field::new(0x200, 9);
        pub const TOGGLESTRAP: Field = Field::new(0x10000000, 28);
    }
    pub mod SWRST_COMMAND_STATUS {
        use super::Field;
        pub const ATOMIC_RESET: Field = Field::new(0x2, 1);
        pub const RECONFIGURE: Field = Field::new(0x1, 0);
        pub const RESET_COMPLETE: Field = Field::new(0x10000, 16);
        pub const WAIT_STATE: Field = Field::new(0x20000, 17);
    }
    pub mod SWRST_CONTROL_0 {
        use super::Field;
        pub const BIF0_CALIB_RESETRCEN: Field = Field::new(0x20000, 17);
        pub const BIF0_CONFIG_RESETRCEN: Field = Field::new(0x400000, 22);
        pub const BIF0_CORE_RESETRCEN: Field = Field::new(0x40000, 18);
        pub const BIF0_GLOBAL_RESETRCEN: Field = Field::new(0x10000, 16);
        pub const BIF0_PHY_RESETRCEN: Field = Field::new(0x100000, 20);
        pub const BIF0_REGISTER_RESETRCEN: Field = Field::new(0x80000, 19);
        pub const BIF0_STICKY_RESETRCEN: Field = Field::new(0x200000, 21);
        pub const BIF_STRAPREG_RESETRCEN: Field = Field::new(0x8000, 15);
    }
    pub mod SWRST_CONTROL_1 {
        use super::Field;
        pub const CMDCFG_RCEN: Field = Field::new(0x20000000, 29);
        pub const RESETCPM_RCEN: Field = Field::new(0x8000, 15);
        pub const RESETHLTR_RCEN: Field = Field::new(0x4000, 14);
        pub const RESETIMPARB0_RCEN: Field = Field::new(0x100000, 20);
        pub const RESETIMPARB1_RCEN: Field = Field::new(0x200000, 21);
        pub const RESETLANEMUX_RCEN: Field = Field::new(0x4, 2);
        pub const RESETLC_RCEN: Field = Field::new(0x40, 6);
        pub const RESETMNTR_RCEN: Field = Field::new(0x2000, 13);
        pub const RESETPCFG_RCEN: Field = Field::new(0x2, 1);
        pub const RESETPHY0_RCEN: Field = Field::new(0x1000000, 24);
        pub const RESETPHY1_RCEN: Field = Field::new(0x2000000, 25);
        pub const RESETPIF0_RCEN: Field = Field::new(0x10000, 16);
        pub const RESETPIF1_RCEN: Field = Field::new(0x20000, 17);
        pub const RESETSRBM0_RCEN: Field = Field::new(0x10, 4);
        pub const RESETSRBM1_RCEN: Field = Field::new(0x20, 5);
        pub const RESETWRAPREGS_RCEN: Field = Field::new(0x8, 3);
        pub const STRAPVLD_RCEN: Field = Field::new(0x10000000, 28);
        pub const SWITCHCLK_RCEN: Field = Field::new(0x1, 0);
        pub const SYNCIDLEPIF0_RCEN: Field = Field::new(0x100, 8);
        pub const SYNCIDLEPIF1_RCEN: Field = Field::new(0x200, 9);
    }
    pub mod SWRST_CONTROL_2 {
        use super::Field;
        pub const BIF0_CALIB_RESETATEN: Field = Field::new(0x20000, 17);
        pub const BIF0_CONFIG_RESETATEN: Field = Field::new(0x400000, 22);
        pub const BIF0_CORE_RESETATEN: Field = Field::new(0x40000, 18);
        pub const BIF0_GLOBAL_RESETATEN: Field = Field::new(0x10000, 16);
        pub const BIF0_PHY_RESETATEN: Field = Field::new(0x100000, 20);
        pub const BIF0_REGISTER_RESETATEN: Field = Field::new(0x80000, 19);
        pub const BIF0_STICKY_RESETATEN: Field = Field::new(0x200000, 21);
        pub const BIF_STRAPREG_RESETATEN: Field = Field::new(0x8000, 15);
    }
    pub mod SWRST_CONTROL_3 {
        use super::Field;
        pub const CMDCFG_ATEN: Field = Field::new(0x20000000, 29);
        pub const RESETCPM_ATEN: Field = Field::new(0x8000, 15);
        pub const RESETHLTR_ATEN: Field = Field::new(0x4000, 14);
        pub const RESETIMPARB0_ATEN: Field = Field::new(0x100000, 20);
        pub const RESETIMPARB1_ATEN: Field = Field::new(0x200000, 21);
        pub const RESETLANEMUX_ATEN: Field = Field::new(0x4, 2);
        pub const RESETLC_ATEN: Field = Field::new(0x40, 6);
        pub const RESETMNTR_ATEN: Field = Field::new(0x2000, 13);
        pub const RESETPCFG_ATEN: Field = Field::new(0x2, 1);
        pub const RESETPHY0_ATEN: Field = Field::new(0x1000000, 24);
        pub const RESETPHY1_ATEN: Field = Field::new(0x2000000, 25);
        pub const RESETPIF0_ATEN: Field = Field::new(0x10000, 16);
        pub const RESETPIF1_ATEN: Field = Field::new(0x20000, 17);
        pub const RESETSRBM0_ATEN: Field = Field::new(0x10, 4);
        pub const RESETSRBM1_ATEN: Field = Field::new(0x20, 5);
        pub const RESETWRAPREGS_ATEN: Field = Field::new(0x8, 3);
        pub const STRAPVLD_ATEN: Field = Field::new(0x10000000, 28);
        pub const SWITCHCLK_ATEN: Field = Field::new(0x1, 0);
        pub const SYNCIDLEPIF0_ATEN: Field = Field::new(0x100, 8);
        pub const SYNCIDLEPIF1_ATEN: Field = Field::new(0x200, 9);
    }
    pub mod SWRST_CONTROL_4 {
        use super::Field;
        pub const BIF0_CALIB_WRRESETEN: Field = Field::new(0x20000, 17);
        pub const BIF0_CONFIG_WRRESETEN: Field = Field::new(0x400000, 22);
        pub const BIF0_CORE_WRRESETEN: Field = Field::new(0x40000, 18);
        pub const BIF0_GLOBAL_WRRESETEN: Field = Field::new(0x10000, 16);
        pub const BIF0_PHY_WRRESETEN: Field = Field::new(0x100000, 20);
        pub const BIF0_REGISTER_WRRESETEN: Field = Field::new(0x80000, 19);
        pub const BIF0_STICKY_WRRESETEN: Field = Field::new(0x200000, 21);
        pub const BIF_STRAPREG_WRRESETEN: Field = Field::new(0x4000, 14);
    }
    pub mod SWRST_CONTROL_5 {
        use super::Field;
        pub const WRCMDCFG_EN: Field = Field::new(0x20000000, 29);
        pub const WRRESETCPM_EN: Field = Field::new(0x8000, 15);
        pub const WRRESETHLTR_EN: Field = Field::new(0x4000, 14);
        pub const WRRESETIMPARB0_EN: Field = Field::new(0x100000, 20);
        pub const WRRESETIMPARB1_EN: Field = Field::new(0x200000, 21);
        pub const WRRESETLANEMUX_EN: Field = Field::new(0x4, 2);
        pub const WRRESETLC_EN: Field = Field::new(0x40, 6);
        pub const WRRESETMNTR_EN: Field = Field::new(0x2000, 13);
        pub const WRRESETPCFG_EN: Field = Field::new(0x2, 1);
        pub const WRRESETPHY0_EN: Field = Field::new(0x1000000, 24);
        pub const WRRESETPHY1_EN: Field = Field::new(0x2000000, 25);
        pub const WRRESETPIF0_EN: Field = Field::new(0x10000, 16);
        pub const WRRESETPIF1_EN: Field = Field::new(0x20000, 17);
        pub const WRRESETSRBM0_EN: Field = Field::new(0x10, 4);
        pub const WRRESETSRBM1_EN: Field = Field::new(0x20, 5);
        pub const WRRESETWRAPREGS_EN: Field = Field::new(0x8, 3);
        pub const WRSTRAPVLD_EN: Field = Field::new(0x10000000, 28);
        pub const WRSWITCHCLK_EN: Field = Field::new(0x1, 0);
        pub const WRSYNCIDLEPIF0_EN: Field = Field::new(0x100, 8);
        pub const WRSYNCIDLEPIF1_EN: Field = Field::new(0x200, 9);
    }
    pub mod SWRST_CONTROL_6 {
        use super::Field;
        pub const CONNECTWITHWRAPREGS_EN: Field = Field::new(0x100, 8);
        pub const WARMRESET_EN: Field = Field::new(0x1, 0);
    }
    pub mod SWRST_EP_COMMAND_0 {
        use super::Field;
        pub const EP_CFG_RESET_ONLY: Field = Field::new(0x1, 0);
        pub const EP_DRV_RESET: Field = Field::new(0x4, 2);
        pub const EP_FLR0_RESET: Field = Field::new(0x10000, 16);
        pub const EP_FLR1_RESET: Field = Field::new(0x20000, 17);
        pub const EP_FLR2_RESET: Field = Field::new(0x40000, 18);
        pub const EP_HOT_RESET: Field = Field::new(0x100, 8);
        pub const EP_LNKDIS_RESET: Field = Field::new(0x400, 10);
        pub const EP_LNKDWN_RESET: Field = Field::new(0x200, 9);
        pub const EP_SOFT_RESET: Field = Field::new(0x2, 1);
    }
    pub mod SWRST_EP_CONTROL_0 {
        use super::Field;
        pub const EP_CFG_RESET_ONLY_EN: Field = Field::new(0x1, 0);
        pub const EP_CFG_WR_RESET_EN: Field = Field::new(0x80000, 19);
        pub const EP_DRV_RESET_EN: Field = Field::new(0x4, 2);
        pub const EP_FLR0_RESET_EN: Field = Field::new(0x10000, 16);
        pub const EP_FLR1_RESET_EN: Field = Field::new(0x20000, 17);
        pub const EP_FLR2_RESET_EN: Field = Field::new(0x40000, 18);
        pub const EP_FLR_DISABLE_CFG_RST: Field = Field::new(0xf00000, 20);
        pub const EP_HOT_RESET_EN: Field = Field::new(0x100, 8);
        pub const EP_LNKDIS_RESET_EN: Field = Field::new(0x400, 10);
        pub const EP_LNKDWN_RESET_EN: Field = Field::new(0x200, 9);
        pub const EP_SOFT_RESET_EN: Field = Field::new(0x2, 1);
    }
    pub mod SWRST_GENERAL_CONTROL {
        use super::Field;
        pub const ATOMIC_RESET_EN: Field = Field::new(0x2, 1);
        pub const BLOCK_ON_IDLE: Field = Field::new(0x400, 10);
        pub const BYPASS_HOLD: Field = Field::new(0x10000, 16);
        pub const BYPASS_PIF_HOLD: Field = Field::new(0x20000, 17);
        pub const CONFIG_XFER_MODE: Field = Field::new(0x1000, 12);
        pub const EP_COMPLT_CHK_EN: Field = Field::new(0x10000000, 28);
        pub const EP_COMPLT_WAIT_TMR: Field = Field::new(0x60000000, 29);
        pub const FORCE_REGIDLE: Field = Field::new(0x200, 9);
        pub const HLDTRAIN_XFER_MODE: Field = Field::new(0x4000, 14);
        pub const MUXSEL_XFER_MODE: Field = Field::new(0x2000, 13);
        pub const RECONFIGURE_EN: Field = Field::new(0x1, 0);
        pub const RESET_PERIOD: Field = Field::new(0x1c, 2);
        pub const WAIT_LINKUP: Field = Field::new(0x100, 8);
    }
    pub mod VENDOR_CAP_LIST {
        use super::Field;
        pub const CAP_ID: Field = Field::new(0xff, 0);
        pub const LENGTH: Field = Field::new(0xff0000, 16);
        pub const NEXT_PTR: Field = Field::new(0xff00, 8);
    }
    pub mod VENDOR_ID {
        use super::Field;
        pub const VENDOR_ID: Field = Field::new(0xffff, 0);
    }
    pub mod VM_INIT_STATUS {
        use super::Field;
        pub const VM_INIT_STATUS: Field = Field::new(0x1, 0);
    }
}
