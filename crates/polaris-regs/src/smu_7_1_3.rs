// @generated por regs-gen; no editar a mano.
// Fuente: linux 0810bd27d7bb, drivers/gpu/drm/amd/include/asic_reg/smu/smu_7_1_3_{d,sh_mask}.h
// Aviso de la fuente original (MIT), que debe acompañar a este archivo:
//
//
// SMU_7_1_3 Register documentation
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

//! Registros de `smu_7_1_3`: offsets, índices y campos.
#![allow(non_upper_case_globals, non_snake_case, clippy::all)]

use crate::Field;

/// Offsets MMIO en dwords (`mm*` en Linux).
pub mod mm {
    pub const CG_FPS_CNT: u32 = 0x1b6;
    pub const GCK0_GCK_SMC_IND_DATA: u32 = 0x81;
    pub const GCK0_GCK_SMC_IND_INDEX: u32 = 0x80;
    pub const GCK1_GCK_SMC_IND_DATA: u32 = 0x83;
    pub const GCK1_GCK_SMC_IND_INDEX: u32 = 0x82;
    pub const GCK2_GCK_SMC_IND_DATA: u32 = 0x85;
    pub const GCK2_GCK_SMC_IND_INDEX: u32 = 0x84;
    pub const GCK3_GCK_SMC_IND_DATA: u32 = 0x87;
    pub const GCK3_GCK_SMC_IND_INDEX: u32 = 0x86;
    pub const GCK_SMC_IND_DATA: u32 = 0x81;
    pub const GCK_SMC_IND_INDEX: u32 = 0x80;
    pub const GC_CAC_CGTT_CLK_CTRL: u32 = 0x3292;
    pub const GC_CAC_LKG_AGGR_LOWER: u32 = 0x3296;
    pub const GC_CAC_LKG_AGGR_UPPER: u32 = 0x3297;
    pub const GPIOPAD_A: u32 = 0x183;
    pub const GPIOPAD_EN: u32 = 0x184;
    pub const GPIOPAD_EXTERN_TRIG_CNTL: u32 = 0x18d;
    pub const GPIOPAD_INT_EN: u32 = 0x18a;
    pub const GPIOPAD_INT_POLARITY: u32 = 0x18c;
    pub const GPIOPAD_INT_STAT: u32 = 0x188;
    pub const GPIOPAD_INT_STAT_AK: u32 = 0x189;
    pub const GPIOPAD_INT_STAT_EN: u32 = 0x187;
    pub const GPIOPAD_INT_TYPE: u32 = 0x18b;
    pub const GPIOPAD_MASK: u32 = 0x182;
    pub const GPIOPAD_PD_EN: u32 = 0x193;
    pub const GPIOPAD_PINSTRAPS: u32 = 0x186;
    pub const GPIOPAD_PU_EN: u32 = 0x192;
    pub const GPIOPAD_RCVR_SEL: u32 = 0x191;
    pub const GPIOPAD_STRENGTH: u32 = 0x181;
    pub const GPIOPAD_SW_INT_STAT: u32 = 0x180;
    pub const GPIOPAD_Y: u32 = 0x185;
    pub const ROM0_ROM_SMC_IND_DATA: u32 = 0x81;
    pub const ROM0_ROM_SMC_IND_INDEX: u32 = 0x80;
    pub const ROM1_ROM_SMC_IND_DATA: u32 = 0x83;
    pub const ROM1_ROM_SMC_IND_INDEX: u32 = 0x82;
    pub const ROM2_ROM_SMC_IND_DATA: u32 = 0x85;
    pub const ROM2_ROM_SMC_IND_INDEX: u32 = 0x84;
    pub const ROM3_ROM_SMC_IND_DATA: u32 = 0x87;
    pub const ROM3_ROM_SMC_IND_INDEX: u32 = 0x86;
    pub const ROM_SMC_IND_DATA: u32 = 0x81;
    pub const ROM_SMC_IND_INDEX: u32 = 0x80;
    pub const SE_CAC_CGTT_CLK_CTRL: u32 = 0x3293;
    pub const SMC0_SMC_IND_DATA: u32 = 0x81;
    pub const SMC0_SMC_IND_INDEX: u32 = 0x80;
    pub const SMC1_SMC_IND_DATA: u32 = 0x83;
    pub const SMC1_SMC_IND_INDEX: u32 = 0x82;
    pub const SMC2_SMC_IND_DATA: u32 = 0x85;
    pub const SMC2_SMC_IND_INDEX: u32 = 0x84;
    pub const SMC3_SMC_IND_DATA: u32 = 0x87;
    pub const SMC3_SMC_IND_INDEX: u32 = 0x86;
    pub const SMC_IND_ACCESS_CNTL: u32 = 0x92;
    pub const SMC_IND_DATA: u32 = 0x81;
    pub const SMC_IND_DATA_0: u32 = 0x81;
    pub const SMC_IND_DATA_1: u32 = 0x83;
    pub const SMC_IND_DATA_11: u32 = 0x1ad;
    pub const SMC_IND_DATA_2: u32 = 0x85;
    pub const SMC_IND_DATA_3: u32 = 0x87;
    pub const SMC_IND_DATA_4: u32 = 0x89;
    pub const SMC_IND_DATA_5: u32 = 0x8b;
    pub const SMC_IND_DATA_6: u32 = 0x8d;
    pub const SMC_IND_DATA_7: u32 = 0x8f;
    pub const SMC_IND_INDEX: u32 = 0x80;
    pub const SMC_IND_INDEX_0: u32 = 0x80;
    pub const SMC_IND_INDEX_1: u32 = 0x82;
    pub const SMC_IND_INDEX_11: u32 = 0x1ac;
    pub const SMC_IND_INDEX_2: u32 = 0x84;
    pub const SMC_IND_INDEX_3: u32 = 0x86;
    pub const SMC_IND_INDEX_4: u32 = 0x88;
    pub const SMC_IND_INDEX_5: u32 = 0x8a;
    pub const SMC_IND_INDEX_6: u32 = 0x8c;
    pub const SMC_IND_INDEX_7: u32 = 0x8e;
    pub const SMC_MESSAGE_0: u32 = 0x94;
    pub const SMC_MESSAGE_1: u32 = 0x96;
    pub const SMC_MESSAGE_10: u32 = 0xb9;
    pub const SMC_MESSAGE_11: u32 = 0xbb;
    pub const SMC_MESSAGE_2: u32 = 0x98;
    pub const SMC_MESSAGE_3: u32 = 0x9a;
    pub const SMC_MESSAGE_4: u32 = 0x9c;
    pub const SMC_MESSAGE_5: u32 = 0x9e;
    pub const SMC_MESSAGE_6: u32 = 0xa0;
    pub const SMC_MESSAGE_7: u32 = 0xa2;
    pub const SMC_MESSAGE_8: u32 = 0xb5;
    pub const SMC_MESSAGE_9: u32 = 0xb7;
    pub const SMC_MSG_ARG_0: u32 = 0xa4;
    pub const SMC_MSG_ARG_1: u32 = 0xa5;
    pub const SMC_MSG_ARG_10: u32 = 0xbf;
    pub const SMC_MSG_ARG_11: u32 = 0x93;
    pub const SMC_MSG_ARG_2: u32 = 0xa6;
    pub const SMC_MSG_ARG_3: u32 = 0xa7;
    pub const SMC_MSG_ARG_4: u32 = 0xa8;
    pub const SMC_MSG_ARG_5: u32 = 0xa9;
    pub const SMC_MSG_ARG_6: u32 = 0xaa;
    pub const SMC_MSG_ARG_7: u32 = 0xab;
    pub const SMC_MSG_ARG_8: u32 = 0xbd;
    pub const SMC_MSG_ARG_9: u32 = 0xbe;
    pub const SMC_RESP_0: u32 = 0x95;
    pub const SMC_RESP_1: u32 = 0x97;
    pub const SMC_RESP_10: u32 = 0xba;
    pub const SMC_RESP_11: u32 = 0xbc;
    pub const SMC_RESP_2: u32 = 0x99;
    pub const SMC_RESP_3: u32 = 0x9b;
    pub const SMC_RESP_4: u32 = 0x9d;
    pub const SMC_RESP_5: u32 = 0x9f;
    pub const SMC_RESP_6: u32 = 0xa1;
    pub const SMC_RESP_7: u32 = 0xa3;
    pub const SMC_RESP_8: u32 = 0xb6;
    pub const SMC_RESP_9: u32 = 0xb8;
    pub const SMU0_SMU_SMC_IND_DATA: u32 = 0x81;
    pub const SMU0_SMU_SMC_IND_INDEX: u32 = 0x80;
    pub const SMU1_SMU_SMC_IND_DATA: u32 = 0x83;
    pub const SMU1_SMU_SMC_IND_INDEX: u32 = 0x82;
    pub const SMU2_SMU_SMC_IND_DATA: u32 = 0x85;
    pub const SMU2_SMU_SMC_IND_INDEX: u32 = 0x84;
    pub const SMU3_SMU_SMC_IND_DATA: u32 = 0x87;
    pub const SMU3_SMU_SMC_IND_INDEX: u32 = 0x86;
    pub const SMU_IND_DATA_0: u32 = 0x1a7;
    pub const SMU_IND_DATA_1: u32 = 0x1a9;
    pub const SMU_IND_DATA_2: u32 = 0x1ab;
    pub const SMU_IND_DATA_3: u32 = 0x1ad;
    pub const SMU_IND_DATA_4: u32 = 0x1af;
    pub const SMU_IND_DATA_5: u32 = 0x1b1;
    pub const SMU_IND_DATA_6: u32 = 0x1b3;
    pub const SMU_IND_DATA_7: u32 = 0x1b5;
    pub const SMU_IND_INDEX_0: u32 = 0x1a6;
    pub const SMU_IND_INDEX_1: u32 = 0x1a8;
    pub const SMU_IND_INDEX_2: u32 = 0x1aa;
    pub const SMU_IND_INDEX_3: u32 = 0x1ac;
    pub const SMU_IND_INDEX_4: u32 = 0x1ae;
    pub const SMU_IND_INDEX_5: u32 = 0x1b0;
    pub const SMU_IND_INDEX_6: u32 = 0x1b2;
    pub const SMU_IND_INDEX_7: u32 = 0x1b4;
    pub const SMU_SMC_IND_DATA: u32 = 0x81;
    pub const SMU_SMC_IND_INDEX: u32 = 0x80;
}

/// Índices de registros indirectos (`ix*` en Linux).
pub mod ix {
    pub const CC_FCTRL_FUSES: u32 = 0xc00c0024;
    pub const CC_GIO_IOCCFG_FUSES: u32 = 0xc00c000c;
    pub const CC_GIO_IOC_FUSES: u32 = 0xc00c0010;
    pub const CC_HARVEST_FUSES: u32 = 0xc00c0028;
    pub const CC_RCU_FUSES: u32 = 0xc00c0000;
    pub const CC_SCLK_VID_FUSES: u32 = 0xc00c0008;
    pub const CC_SMU_MISC_FUSES: u32 = 0xc00c0004;
    pub const CC_SMU_TST_EFUSE1_MISC: u32 = 0xc00c001c;
    pub const CC_THM_STRAPS0: u32 = 0xc0300080;
    pub const CC_TST_ID_STRAPS: u32 = 0xc00c0020;
    pub const CGTT_ROM_CLK_CTRL0: u32 = 0xc060000c;
    pub const CG_ACLK_CNTL: u32 = 0xc05000dc;
    pub const CG_ACPI_CNTL: u32 = 0xc0200064;
    pub const CG_CLKPIN_CNTL: u32 = 0xc05001a0;
    pub const CG_CLKPIN_CNTL_2: u32 = 0xc05001a4;
    pub const CG_CLKPIN_CNTL_DC: u32 = 0xc0500204;
    pub const CG_DCLK_CNTL: u32 = 0xc050009c;
    pub const CG_DCLK_STATUS: u32 = 0xc05000a0;
    pub const CG_DISPLAY_GAP_CNTL: u32 = 0xc0200060;
    pub const CG_DISPLAY_GAP_CNTL2: u32 = 0xc0200230;
    pub const CG_ECLK_CNTL: u32 = 0xc05000ac;
    pub const CG_ECLK_STATUS: u32 = 0xc05000b0;
    pub const CG_FDO_CTRL0: u32 = 0xc0300064;
    pub const CG_FDO_CTRL1: u32 = 0xc0300068;
    pub const CG_FDO_CTRL2: u32 = 0xc030006c;
    pub const CG_FREQ_TRAN_VOTING_0: u32 = 0xc02001a8;
    pub const CG_FREQ_TRAN_VOTING_1: u32 = 0xc02001ac;
    pub const CG_FREQ_TRAN_VOTING_2: u32 = 0xc02001b0;
    pub const CG_FREQ_TRAN_VOTING_3: u32 = 0xc02001b4;
    pub const CG_FREQ_TRAN_VOTING_4: u32 = 0xc02001b8;
    pub const CG_FREQ_TRAN_VOTING_5: u32 = 0xc02001bc;
    pub const CG_FREQ_TRAN_VOTING_6: u32 = 0xc02001c0;
    pub const CG_FREQ_TRAN_VOTING_7: u32 = 0xc02001c4;
    pub const CG_MCLK_CNTL: u32 = 0xc0500120;
    pub const CG_MCLK_STATUS: u32 = 0xc0500124;
    pub const CG_MULT_THERMAL_CTRL: u32 = 0xc0300010;
    pub const CG_MULT_THERMAL_STATUS: u32 = 0xc0300014;
    pub const CG_SPLL_FUNC_CNTL: u32 = 0xc0500140;
    pub const CG_SPLL_FUNC_CNTL_2: u32 = 0xc0500144;
    pub const CG_SPLL_FUNC_CNTL_3: u32 = 0xc0500148;
    pub const CG_SPLL_FUNC_CNTL_4: u32 = 0xc050014c;
    pub const CG_SPLL_FUNC_CNTL_5: u32 = 0xc0500150;
    pub const CG_SPLL_FUNC_CNTL_6: u32 = 0xc0500154;
    pub const CG_SPLL_FUNC_CNTL_7: u32 = 0xc0500158;
    pub const CG_SPLL_SPREAD_SPECTRUM: u32 = 0xc0500164;
    pub const CG_SPLL_SPREAD_SPECTRUM_2: u32 = 0xc0500168;
    pub const CG_SPLL_STATUS: u32 = 0xc050015c;
    pub const CG_STATIC_SCREEN_PARAMETER: u32 = 0xc0200044;
    pub const CG_TACH_CTRL: u32 = 0xc0300070;
    pub const CG_TACH_STATUS: u32 = 0xc0300074;
    pub const CG_THERMAL_CTRL: u32 = 0xc0300004;
    pub const CG_THERMAL_INT: u32 = 0xc030000c;
    pub const CG_THERMAL_INT_CTRL: u32 = 0xc2100028;
    pub const CG_THERMAL_INT_ENA: u32 = 0xc2100024;
    pub const CG_THERMAL_INT_STATUS: u32 = 0xc210002c;
    pub const CG_THERMAL_STATUS: u32 = 0xc0300008;
    pub const CG_ULV_PARAMETER: u32 = 0xc020015c;
    pub const CG_VCLK_CNTL: u32 = 0xc05000a4;
    pub const CG_VCLK_STATUS: u32 = 0xc05000a8;
    pub const CNB_PWRMGT_CNTL: u32 = 0xc0200004;
    pub const CURRENT_PG_STATUS: u32 = 0xc020029c;
    pub const CURRENT_PG_STATUS_APU: u32 = 0xd020029c;
    pub const DPM_TABLE_1: u32 = 0x3f198;
    pub const DPM_TABLE_10: u32 = 0x3f1bc;
    pub const DPM_TABLE_100: u32 = 0x3f324;
    pub const DPM_TABLE_101: u32 = 0x3f328;
    pub const DPM_TABLE_102: u32 = 0x3f32c;
    pub const DPM_TABLE_103: u32 = 0x3f330;
    pub const DPM_TABLE_104: u32 = 0x3f334;
    pub const DPM_TABLE_105: u32 = 0x3f338;
    pub const DPM_TABLE_106: u32 = 0x3f33c;
    pub const DPM_TABLE_107: u32 = 0x3f340;
    pub const DPM_TABLE_108: u32 = 0x3f344;
    pub const DPM_TABLE_109: u32 = 0x3f348;
    pub const DPM_TABLE_11: u32 = 0x3f1c0;
    pub const DPM_TABLE_110: u32 = 0x3f34c;
    pub const DPM_TABLE_111: u32 = 0x3f350;
    pub const DPM_TABLE_112: u32 = 0x3f354;
    pub const DPM_TABLE_113: u32 = 0x3f358;
    pub const DPM_TABLE_114: u32 = 0x3f35c;
    pub const DPM_TABLE_115: u32 = 0x3f360;
    pub const DPM_TABLE_116: u32 = 0x3f364;
    pub const DPM_TABLE_117: u32 = 0x3f368;
    pub const DPM_TABLE_118: u32 = 0x3f36c;
    pub const DPM_TABLE_119: u32 = 0x3f370;
    pub const DPM_TABLE_12: u32 = 0x3f1c4;
    pub const DPM_TABLE_120: u32 = 0x3f374;
    pub const DPM_TABLE_121: u32 = 0x3f378;
    pub const DPM_TABLE_122: u32 = 0x3f37c;
    pub const DPM_TABLE_123: u32 = 0x3f380;
    pub const DPM_TABLE_124: u32 = 0x3f384;
    pub const DPM_TABLE_125: u32 = 0x3f388;
    pub const DPM_TABLE_126: u32 = 0x3f38c;
    pub const DPM_TABLE_127: u32 = 0x3f390;
    pub const DPM_TABLE_128: u32 = 0x3f394;
    pub const DPM_TABLE_129: u32 = 0x3f398;
    pub const DPM_TABLE_13: u32 = 0x3f1c8;
    pub const DPM_TABLE_130: u32 = 0x3f39c;
    pub const DPM_TABLE_131: u32 = 0x3f3a0;
    pub const DPM_TABLE_132: u32 = 0x3f3a4;
    pub const DPM_TABLE_133: u32 = 0x3f3a8;
    pub const DPM_TABLE_134: u32 = 0x3f3ac;
    pub const DPM_TABLE_135: u32 = 0x3f3b0;
    pub const DPM_TABLE_136: u32 = 0x3f3b4;
    pub const DPM_TABLE_137: u32 = 0x3f3b8;
    pub const DPM_TABLE_138: u32 = 0x3f3bc;
    pub const DPM_TABLE_139: u32 = 0x3f3c0;
    pub const DPM_TABLE_14: u32 = 0x3f1cc;
    pub const DPM_TABLE_140: u32 = 0x3f3c4;
    pub const DPM_TABLE_141: u32 = 0x3f3c8;
    pub const DPM_TABLE_142: u32 = 0x3f3cc;
    pub const DPM_TABLE_143: u32 = 0x3f3d0;
    pub const DPM_TABLE_144: u32 = 0x3f3d4;
    pub const DPM_TABLE_145: u32 = 0x3f3d8;
    pub const DPM_TABLE_146: u32 = 0x3f3dc;
    pub const DPM_TABLE_147: u32 = 0x3f3e0;
    pub const DPM_TABLE_148: u32 = 0x3f3e4;
    pub const DPM_TABLE_149: u32 = 0x3f3e8;
    pub const DPM_TABLE_15: u32 = 0x3f1d0;
    pub const DPM_TABLE_150: u32 = 0x3f3ec;
    pub const DPM_TABLE_151: u32 = 0x3f3f0;
    pub const DPM_TABLE_152: u32 = 0x3f3f4;
    pub const DPM_TABLE_153: u32 = 0x3f3f8;
    pub const DPM_TABLE_154: u32 = 0x3f3fc;
    pub const DPM_TABLE_155: u32 = 0x3f400;
    pub const DPM_TABLE_156: u32 = 0x3f404;
    pub const DPM_TABLE_157: u32 = 0x3f408;
    pub const DPM_TABLE_158: u32 = 0x3f40c;
    pub const DPM_TABLE_159: u32 = 0x3f410;
    pub const DPM_TABLE_16: u32 = 0x3f1d4;
    pub const DPM_TABLE_160: u32 = 0x3f414;
    pub const DPM_TABLE_161: u32 = 0x3f418;
    pub const DPM_TABLE_162: u32 = 0x3f41c;
    pub const DPM_TABLE_163: u32 = 0x3f420;
    pub const DPM_TABLE_164: u32 = 0x3f424;
    pub const DPM_TABLE_165: u32 = 0x3f428;
    pub const DPM_TABLE_166: u32 = 0x3f42c;
    pub const DPM_TABLE_167: u32 = 0x3f430;
    pub const DPM_TABLE_168: u32 = 0x3f434;
    pub const DPM_TABLE_169: u32 = 0x3f438;
    pub const DPM_TABLE_17: u32 = 0x3f1d8;
    pub const DPM_TABLE_170: u32 = 0x3f43c;
    pub const DPM_TABLE_171: u32 = 0x3f440;
    pub const DPM_TABLE_172: u32 = 0x3f444;
    pub const DPM_TABLE_173: u32 = 0x3f448;
    pub const DPM_TABLE_174: u32 = 0x3f44c;
    pub const DPM_TABLE_175: u32 = 0x3f450;
    pub const DPM_TABLE_176: u32 = 0x3f454;
    pub const DPM_TABLE_177: u32 = 0x3f458;
    pub const DPM_TABLE_178: u32 = 0x3f45c;
    pub const DPM_TABLE_179: u32 = 0x3f460;
    pub const DPM_TABLE_18: u32 = 0x3f1dc;
    pub const DPM_TABLE_180: u32 = 0x3f464;
    pub const DPM_TABLE_181: u32 = 0x3f468;
    pub const DPM_TABLE_182: u32 = 0x3f46c;
    pub const DPM_TABLE_183: u32 = 0x3f470;
    pub const DPM_TABLE_184: u32 = 0x3f474;
    pub const DPM_TABLE_185: u32 = 0x3f478;
    pub const DPM_TABLE_186: u32 = 0x3f47c;
    pub const DPM_TABLE_187: u32 = 0x3f480;
    pub const DPM_TABLE_188: u32 = 0x3f484;
    pub const DPM_TABLE_189: u32 = 0x3f488;
    pub const DPM_TABLE_19: u32 = 0x3f1e0;
    pub const DPM_TABLE_190: u32 = 0x3f48c;
    pub const DPM_TABLE_191: u32 = 0x3f490;
    pub const DPM_TABLE_192: u32 = 0x3f494;
    pub const DPM_TABLE_193: u32 = 0x3f498;
    pub const DPM_TABLE_194: u32 = 0x3f49c;
    pub const DPM_TABLE_195: u32 = 0x3f4a0;
    pub const DPM_TABLE_196: u32 = 0x3f4a4;
    pub const DPM_TABLE_197: u32 = 0x3f4a8;
    pub const DPM_TABLE_198: u32 = 0x3f4ac;
    pub const DPM_TABLE_199: u32 = 0x3f4b0;
    pub const DPM_TABLE_2: u32 = 0x3f19c;
    pub const DPM_TABLE_20: u32 = 0x3f1e4;
    pub const DPM_TABLE_200: u32 = 0x3f4b4;
    pub const DPM_TABLE_201: u32 = 0x3f4b8;
    pub const DPM_TABLE_202: u32 = 0x3f4bc;
    pub const DPM_TABLE_203: u32 = 0x3f4c0;
    pub const DPM_TABLE_204: u32 = 0x3f4c4;
    pub const DPM_TABLE_205: u32 = 0x3f4c8;
    pub const DPM_TABLE_206: u32 = 0x3f4cc;
    pub const DPM_TABLE_207: u32 = 0x3f4d0;
    pub const DPM_TABLE_208: u32 = 0x3f4d4;
    pub const DPM_TABLE_209: u32 = 0x3f4d8;
    pub const DPM_TABLE_21: u32 = 0x3f1e8;
    pub const DPM_TABLE_210: u32 = 0x3f4dc;
    pub const DPM_TABLE_211: u32 = 0x3f4e0;
    pub const DPM_TABLE_212: u32 = 0x3f4e4;
    pub const DPM_TABLE_213: u32 = 0x3f4e8;
    pub const DPM_TABLE_214: u32 = 0x3f4ec;
    pub const DPM_TABLE_215: u32 = 0x3f4f0;
    pub const DPM_TABLE_216: u32 = 0x3f4f4;
    pub const DPM_TABLE_217: u32 = 0x3f4f8;
    pub const DPM_TABLE_218: u32 = 0x3f4fc;
    pub const DPM_TABLE_219: u32 = 0x3f500;
    pub const DPM_TABLE_22: u32 = 0x3f1ec;
    pub const DPM_TABLE_220: u32 = 0x3f504;
    pub const DPM_TABLE_221: u32 = 0x3f508;
    pub const DPM_TABLE_222: u32 = 0x3f50c;
    pub const DPM_TABLE_223: u32 = 0x3f510;
    pub const DPM_TABLE_224: u32 = 0x3f514;
    pub const DPM_TABLE_225: u32 = 0x3f518;
    pub const DPM_TABLE_226: u32 = 0x3f51c;
    pub const DPM_TABLE_227: u32 = 0x3f520;
    pub const DPM_TABLE_228: u32 = 0x3f524;
    pub const DPM_TABLE_229: u32 = 0x3f528;
    pub const DPM_TABLE_23: u32 = 0x3f1f0;
    pub const DPM_TABLE_230: u32 = 0x3f52c;
    pub const DPM_TABLE_231: u32 = 0x3f530;
    pub const DPM_TABLE_232: u32 = 0x3f534;
    pub const DPM_TABLE_233: u32 = 0x3f538;
    pub const DPM_TABLE_234: u32 = 0x3f53c;
    pub const DPM_TABLE_235: u32 = 0x3f540;
    pub const DPM_TABLE_236: u32 = 0x3f544;
    pub const DPM_TABLE_237: u32 = 0x3f548;
    pub const DPM_TABLE_238: u32 = 0x3f54c;
    pub const DPM_TABLE_239: u32 = 0x3f550;
    pub const DPM_TABLE_24: u32 = 0x3f1f4;
    pub const DPM_TABLE_240: u32 = 0x3f554;
    pub const DPM_TABLE_241: u32 = 0x3f558;
    pub const DPM_TABLE_242: u32 = 0x3f55c;
    pub const DPM_TABLE_243: u32 = 0x3f560;
    pub const DPM_TABLE_244: u32 = 0x3f564;
    pub const DPM_TABLE_245: u32 = 0x3f568;
    pub const DPM_TABLE_246: u32 = 0x3f56c;
    pub const DPM_TABLE_247: u32 = 0x3f570;
    pub const DPM_TABLE_248: u32 = 0x3f574;
    pub const DPM_TABLE_249: u32 = 0x3f578;
    pub const DPM_TABLE_25: u32 = 0x3f1f8;
    pub const DPM_TABLE_250: u32 = 0x3f57c;
    pub const DPM_TABLE_251: u32 = 0x3f580;
    pub const DPM_TABLE_252: u32 = 0x3f584;
    pub const DPM_TABLE_253: u32 = 0x3f588;
    pub const DPM_TABLE_254: u32 = 0x3f58c;
    pub const DPM_TABLE_255: u32 = 0x3f590;
    pub const DPM_TABLE_256: u32 = 0x3f594;
    pub const DPM_TABLE_257: u32 = 0x3f598;
    pub const DPM_TABLE_258: u32 = 0x3f59c;
    pub const DPM_TABLE_259: u32 = 0x3f5a0;
    pub const DPM_TABLE_26: u32 = 0x3f1fc;
    pub const DPM_TABLE_260: u32 = 0x3f5a4;
    pub const DPM_TABLE_261: u32 = 0x3f5a8;
    pub const DPM_TABLE_262: u32 = 0x3f5ac;
    pub const DPM_TABLE_263: u32 = 0x3f5b0;
    pub const DPM_TABLE_264: u32 = 0x3f5b4;
    pub const DPM_TABLE_265: u32 = 0x3f5b8;
    pub const DPM_TABLE_266: u32 = 0x3f5bc;
    pub const DPM_TABLE_267: u32 = 0x3f5c0;
    pub const DPM_TABLE_268: u32 = 0x3f5c4;
    pub const DPM_TABLE_269: u32 = 0x3f5c8;
    pub const DPM_TABLE_27: u32 = 0x3f200;
    pub const DPM_TABLE_270: u32 = 0x3f5cc;
    pub const DPM_TABLE_271: u32 = 0x3f5d0;
    pub const DPM_TABLE_272: u32 = 0x3f5d4;
    pub const DPM_TABLE_273: u32 = 0x3f5d8;
    pub const DPM_TABLE_274: u32 = 0x3f5dc;
    pub const DPM_TABLE_275: u32 = 0x3f5e0;
    pub const DPM_TABLE_276: u32 = 0x3f5e4;
    pub const DPM_TABLE_277: u32 = 0x3f5e8;
    pub const DPM_TABLE_278: u32 = 0x3f5ec;
    pub const DPM_TABLE_279: u32 = 0x3f5f0;
    pub const DPM_TABLE_28: u32 = 0x3f204;
    pub const DPM_TABLE_280: u32 = 0x3f5f4;
    pub const DPM_TABLE_281: u32 = 0x3f5f8;
    pub const DPM_TABLE_282: u32 = 0x3f5fc;
    pub const DPM_TABLE_283: u32 = 0x3f600;
    pub const DPM_TABLE_284: u32 = 0x3f604;
    pub const DPM_TABLE_285: u32 = 0x3f608;
    pub const DPM_TABLE_286: u32 = 0x3f60c;
    pub const DPM_TABLE_287: u32 = 0x3f610;
    pub const DPM_TABLE_288: u32 = 0x3f614;
    pub const DPM_TABLE_289: u32 = 0x3f618;
    pub const DPM_TABLE_29: u32 = 0x3f208;
    pub const DPM_TABLE_290: u32 = 0x3f61c;
    pub const DPM_TABLE_291: u32 = 0x3f620;
    pub const DPM_TABLE_292: u32 = 0x3f624;
    pub const DPM_TABLE_293: u32 = 0x3f628;
    pub const DPM_TABLE_294: u32 = 0x3f62c;
    pub const DPM_TABLE_295: u32 = 0x3f630;
    pub const DPM_TABLE_296: u32 = 0x3f634;
    pub const DPM_TABLE_297: u32 = 0x3f638;
    pub const DPM_TABLE_298: u32 = 0x3f63c;
    pub const DPM_TABLE_299: u32 = 0x3f640;
    pub const DPM_TABLE_3: u32 = 0x3f1a0;
    pub const DPM_TABLE_30: u32 = 0x3f20c;
    pub const DPM_TABLE_300: u32 = 0x3f644;
    pub const DPM_TABLE_301: u32 = 0x3f648;
    pub const DPM_TABLE_302: u32 = 0x3f64c;
    pub const DPM_TABLE_303: u32 = 0x3f650;
    pub const DPM_TABLE_304: u32 = 0x3f654;
    pub const DPM_TABLE_305: u32 = 0x3f658;
    pub const DPM_TABLE_306: u32 = 0x3f65c;
    pub const DPM_TABLE_307: u32 = 0x3f660;
    pub const DPM_TABLE_308: u32 = 0x3f664;
    pub const DPM_TABLE_309: u32 = 0x3f668;
    pub const DPM_TABLE_31: u32 = 0x3f210;
    pub const DPM_TABLE_310: u32 = 0x3f66c;
    pub const DPM_TABLE_311: u32 = 0x3f670;
    pub const DPM_TABLE_312: u32 = 0x3f674;
    pub const DPM_TABLE_313: u32 = 0x3f678;
    pub const DPM_TABLE_314: u32 = 0x3f67c;
    pub const DPM_TABLE_315: u32 = 0x3f680;
    pub const DPM_TABLE_316: u32 = 0x3f684;
    pub const DPM_TABLE_317: u32 = 0x3f688;
    pub const DPM_TABLE_318: u32 = 0x3f68c;
    pub const DPM_TABLE_319: u32 = 0x3f690;
    pub const DPM_TABLE_32: u32 = 0x3f214;
    pub const DPM_TABLE_320: u32 = 0x3f694;
    pub const DPM_TABLE_321: u32 = 0x3f698;
    pub const DPM_TABLE_322: u32 = 0x3f69c;
    pub const DPM_TABLE_323: u32 = 0x3f6a0;
    pub const DPM_TABLE_324: u32 = 0x3f6a4;
    pub const DPM_TABLE_325: u32 = 0x3f6a8;
    pub const DPM_TABLE_326: u32 = 0x3f6ac;
    pub const DPM_TABLE_327: u32 = 0x3f6b0;
    pub const DPM_TABLE_328: u32 = 0x3f6b4;
    pub const DPM_TABLE_329: u32 = 0x3f6b8;
    pub const DPM_TABLE_33: u32 = 0x3f218;
    pub const DPM_TABLE_330: u32 = 0x3f6bc;
    pub const DPM_TABLE_331: u32 = 0x3f6c0;
    pub const DPM_TABLE_332: u32 = 0x3f6c4;
    pub const DPM_TABLE_333: u32 = 0x3f6c8;
    pub const DPM_TABLE_334: u32 = 0x3f6cc;
    pub const DPM_TABLE_335: u32 = 0x3f6d0;
    pub const DPM_TABLE_336: u32 = 0x3f6d4;
    pub const DPM_TABLE_337: u32 = 0x3f6d8;
    pub const DPM_TABLE_338: u32 = 0x3f6dc;
    pub const DPM_TABLE_339: u32 = 0x3f6e0;
    pub const DPM_TABLE_34: u32 = 0x3f21c;
    pub const DPM_TABLE_340: u32 = 0x3f6e4;
    pub const DPM_TABLE_341: u32 = 0x3f6e8;
    pub const DPM_TABLE_342: u32 = 0x3f6ec;
    pub const DPM_TABLE_343: u32 = 0x3f6f0;
    pub const DPM_TABLE_344: u32 = 0x3f6f4;
    pub const DPM_TABLE_345: u32 = 0x3f6f8;
    pub const DPM_TABLE_346: u32 = 0x3f6fc;
    pub const DPM_TABLE_347: u32 = 0x3f700;
    pub const DPM_TABLE_348: u32 = 0x3f704;
    pub const DPM_TABLE_349: u32 = 0x3f708;
    pub const DPM_TABLE_35: u32 = 0x3f220;
    pub const DPM_TABLE_350: u32 = 0x3f70c;
    pub const DPM_TABLE_351: u32 = 0x3f710;
    pub const DPM_TABLE_352: u32 = 0x3f714;
    pub const DPM_TABLE_353: u32 = 0x3f718;
    pub const DPM_TABLE_354: u32 = 0x3f71c;
    pub const DPM_TABLE_355: u32 = 0x3f720;
    pub const DPM_TABLE_356: u32 = 0x3f724;
    pub const DPM_TABLE_357: u32 = 0x3f728;
    pub const DPM_TABLE_358: u32 = 0x3f72c;
    pub const DPM_TABLE_359: u32 = 0x3f730;
    pub const DPM_TABLE_36: u32 = 0x3f224;
    pub const DPM_TABLE_360: u32 = 0x3f734;
    pub const DPM_TABLE_361: u32 = 0x3f738;
    pub const DPM_TABLE_362: u32 = 0x3f73c;
    pub const DPM_TABLE_363: u32 = 0x3f740;
    pub const DPM_TABLE_364: u32 = 0x3f744;
    pub const DPM_TABLE_365: u32 = 0x3f748;
    pub const DPM_TABLE_366: u32 = 0x3f74c;
    pub const DPM_TABLE_367: u32 = 0x3f750;
    pub const DPM_TABLE_368: u32 = 0x3f754;
    pub const DPM_TABLE_369: u32 = 0x3f758;
    pub const DPM_TABLE_37: u32 = 0x3f228;
    pub const DPM_TABLE_370: u32 = 0x3f75c;
    pub const DPM_TABLE_371: u32 = 0x3f760;
    pub const DPM_TABLE_372: u32 = 0x3f764;
    pub const DPM_TABLE_373: u32 = 0x3f768;
    pub const DPM_TABLE_374: u32 = 0x3f76c;
    pub const DPM_TABLE_375: u32 = 0x3f770;
    pub const DPM_TABLE_376: u32 = 0x3f774;
    pub const DPM_TABLE_377: u32 = 0x3f778;
    pub const DPM_TABLE_378: u32 = 0x3f77c;
    pub const DPM_TABLE_379: u32 = 0x3f780;
    pub const DPM_TABLE_38: u32 = 0x3f22c;
    pub const DPM_TABLE_380: u32 = 0x3f784;
    pub const DPM_TABLE_381: u32 = 0x3f788;
    pub const DPM_TABLE_382: u32 = 0x3f78c;
    pub const DPM_TABLE_383: u32 = 0x3f790;
    pub const DPM_TABLE_384: u32 = 0x3f794;
    pub const DPM_TABLE_385: u32 = 0x3f798;
    pub const DPM_TABLE_386: u32 = 0x3f79c;
    pub const DPM_TABLE_387: u32 = 0x3f7a0;
    pub const DPM_TABLE_388: u32 = 0x3f7a4;
    pub const DPM_TABLE_389: u32 = 0x3f7a8;
    pub const DPM_TABLE_39: u32 = 0x3f230;
    pub const DPM_TABLE_390: u32 = 0x3f7ac;
    pub const DPM_TABLE_391: u32 = 0x3f7b0;
    pub const DPM_TABLE_392: u32 = 0x3f7b4;
    pub const DPM_TABLE_393: u32 = 0x3f7b8;
    pub const DPM_TABLE_394: u32 = 0x3f7bc;
    pub const DPM_TABLE_395: u32 = 0x3f7c0;
    pub const DPM_TABLE_396: u32 = 0x3f7c4;
    pub const DPM_TABLE_397: u32 = 0x3f7c8;
    pub const DPM_TABLE_398: u32 = 0x3f7cc;
    pub const DPM_TABLE_399: u32 = 0x3f7d0;
    pub const DPM_TABLE_4: u32 = 0x3f1a4;
    pub const DPM_TABLE_40: u32 = 0x3f234;
    pub const DPM_TABLE_400: u32 = 0x3f7d4;
    pub const DPM_TABLE_401: u32 = 0x3f7d8;
    pub const DPM_TABLE_402: u32 = 0x3f7dc;
    pub const DPM_TABLE_403: u32 = 0x3f7e0;
    pub const DPM_TABLE_404: u32 = 0x3f7e4;
    pub const DPM_TABLE_405: u32 = 0x3f7e8;
    pub const DPM_TABLE_406: u32 = 0x3f7ec;
    pub const DPM_TABLE_407: u32 = 0x3f7f0;
    pub const DPM_TABLE_408: u32 = 0x3f7f4;
    pub const DPM_TABLE_409: u32 = 0x3f7f8;
    pub const DPM_TABLE_41: u32 = 0x3f238;
    pub const DPM_TABLE_410: u32 = 0x3f7fc;
    pub const DPM_TABLE_411: u32 = 0x3f800;
    pub const DPM_TABLE_412: u32 = 0x3f804;
    pub const DPM_TABLE_413: u32 = 0x3f808;
    pub const DPM_TABLE_414: u32 = 0x3f80c;
    pub const DPM_TABLE_415: u32 = 0x3f810;
    pub const DPM_TABLE_416: u32 = 0x3f814;
    pub const DPM_TABLE_417: u32 = 0x3f818;
    pub const DPM_TABLE_418: u32 = 0x3f81c;
    pub const DPM_TABLE_419: u32 = 0x3f820;
    pub const DPM_TABLE_42: u32 = 0x3f23c;
    pub const DPM_TABLE_420: u32 = 0x3f824;
    pub const DPM_TABLE_421: u32 = 0x3f828;
    pub const DPM_TABLE_422: u32 = 0x3f82c;
    pub const DPM_TABLE_423: u32 = 0x3f830;
    pub const DPM_TABLE_424: u32 = 0x3f834;
    pub const DPM_TABLE_425: u32 = 0x3f838;
    pub const DPM_TABLE_426: u32 = 0x3f83c;
    pub const DPM_TABLE_427: u32 = 0x3f840;
    pub const DPM_TABLE_428: u32 = 0x3f844;
    pub const DPM_TABLE_429: u32 = 0x3f848;
    pub const DPM_TABLE_43: u32 = 0x3f240;
    pub const DPM_TABLE_430: u32 = 0x3f84c;
    pub const DPM_TABLE_431: u32 = 0x3f850;
    pub const DPM_TABLE_432: u32 = 0x3f854;
    pub const DPM_TABLE_433: u32 = 0x3f858;
    pub const DPM_TABLE_434: u32 = 0x3f85c;
    pub const DPM_TABLE_435: u32 = 0x3f860;
    pub const DPM_TABLE_436: u32 = 0x3f864;
    pub const DPM_TABLE_437: u32 = 0x3f868;
    pub const DPM_TABLE_438: u32 = 0x3f86c;
    pub const DPM_TABLE_439: u32 = 0x3f870;
    pub const DPM_TABLE_44: u32 = 0x3f244;
    pub const DPM_TABLE_440: u32 = 0x3f874;
    pub const DPM_TABLE_45: u32 = 0x3f248;
    pub const DPM_TABLE_46: u32 = 0x3f24c;
    pub const DPM_TABLE_47: u32 = 0x3f250;
    pub const DPM_TABLE_48: u32 = 0x3f254;
    pub const DPM_TABLE_49: u32 = 0x3f258;
    pub const DPM_TABLE_5: u32 = 0x3f1a8;
    pub const DPM_TABLE_50: u32 = 0x3f25c;
    pub const DPM_TABLE_51: u32 = 0x3f260;
    pub const DPM_TABLE_52: u32 = 0x3f264;
    pub const DPM_TABLE_53: u32 = 0x3f268;
    pub const DPM_TABLE_54: u32 = 0x3f26c;
    pub const DPM_TABLE_55: u32 = 0x3f270;
    pub const DPM_TABLE_56: u32 = 0x3f274;
    pub const DPM_TABLE_57: u32 = 0x3f278;
    pub const DPM_TABLE_58: u32 = 0x3f27c;
    pub const DPM_TABLE_59: u32 = 0x3f280;
    pub const DPM_TABLE_6: u32 = 0x3f1ac;
    pub const DPM_TABLE_60: u32 = 0x3f284;
    pub const DPM_TABLE_61: u32 = 0x3f288;
    pub const DPM_TABLE_62: u32 = 0x3f28c;
    pub const DPM_TABLE_63: u32 = 0x3f290;
    pub const DPM_TABLE_64: u32 = 0x3f294;
    pub const DPM_TABLE_65: u32 = 0x3f298;
    pub const DPM_TABLE_66: u32 = 0x3f29c;
    pub const DPM_TABLE_67: u32 = 0x3f2a0;
    pub const DPM_TABLE_68: u32 = 0x3f2a4;
    pub const DPM_TABLE_69: u32 = 0x3f2a8;
    pub const DPM_TABLE_7: u32 = 0x3f1b0;
    pub const DPM_TABLE_70: u32 = 0x3f2ac;
    pub const DPM_TABLE_71: u32 = 0x3f2b0;
    pub const DPM_TABLE_72: u32 = 0x3f2b4;
    pub const DPM_TABLE_73: u32 = 0x3f2b8;
    pub const DPM_TABLE_74: u32 = 0x3f2bc;
    pub const DPM_TABLE_75: u32 = 0x3f2c0;
    pub const DPM_TABLE_76: u32 = 0x3f2c4;
    pub const DPM_TABLE_77: u32 = 0x3f2c8;
    pub const DPM_TABLE_78: u32 = 0x3f2cc;
    pub const DPM_TABLE_79: u32 = 0x3f2d0;
    pub const DPM_TABLE_8: u32 = 0x3f1b4;
    pub const DPM_TABLE_80: u32 = 0x3f2d4;
    pub const DPM_TABLE_81: u32 = 0x3f2d8;
    pub const DPM_TABLE_82: u32 = 0x3f2dc;
    pub const DPM_TABLE_83: u32 = 0x3f2e0;
    pub const DPM_TABLE_84: u32 = 0x3f2e4;
    pub const DPM_TABLE_85: u32 = 0x3f2e8;
    pub const DPM_TABLE_86: u32 = 0x3f2ec;
    pub const DPM_TABLE_87: u32 = 0x3f2f0;
    pub const DPM_TABLE_88: u32 = 0x3f2f4;
    pub const DPM_TABLE_89: u32 = 0x3f2f8;
    pub const DPM_TABLE_9: u32 = 0x3f1b8;
    pub const DPM_TABLE_90: u32 = 0x3f2fc;
    pub const DPM_TABLE_91: u32 = 0x3f300;
    pub const DPM_TABLE_92: u32 = 0x3f304;
    pub const DPM_TABLE_93: u32 = 0x3f308;
    pub const DPM_TABLE_94: u32 = 0x3f30c;
    pub const DPM_TABLE_95: u32 = 0x3f310;
    pub const DPM_TABLE_96: u32 = 0x3f314;
    pub const DPM_TABLE_97: u32 = 0x3f318;
    pub const DPM_TABLE_98: u32 = 0x3f31c;
    pub const DPM_TABLE_99: u32 = 0x3f320;
    pub const ENTITY_TEMPERATURES_1: u32 = 0x3f014;
    pub const FEATURE_STATUS: u32 = 0x3f010;
    pub const FIRMWARE_FLAGS: u32 = 0x3f000;
    pub const GCK_ADFS_CLK_BYPASS_CNTL1: u32 = 0xc05001c8;
    pub const GCK_DFS_BYPASS_CNTL: u32 = 0xc0500118;
    pub const GCK_MCLK_FUSES: u32 = 0xc0500008;
    pub const GCK_PLL_TEST_CNTL: u32 = 0xc05001c0;
    pub const GCK_PLL_TEST_CNTL_2: u32 = 0xc05001c4;
    pub const GC_CAC_ACC_CU0: u32 = 0xba;
    pub const GC_CAC_ACC_CU1: u32 = 0xbb;
    pub const GC_CAC_ACC_CU10: u32 = 0xc4;
    pub const GC_CAC_ACC_CU11: u32 = 0xc5;
    pub const GC_CAC_ACC_CU12: u32 = 0xc6;
    pub const GC_CAC_ACC_CU13: u32 = 0xc7;
    pub const GC_CAC_ACC_CU14: u32 = 0xc8;
    pub const GC_CAC_ACC_CU15: u32 = 0xc9;
    pub const GC_CAC_ACC_CU2: u32 = 0xbc;
    pub const GC_CAC_ACC_CU3: u32 = 0xbd;
    pub const GC_CAC_ACC_CU4: u32 = 0xbe;
    pub const GC_CAC_ACC_CU5: u32 = 0xbf;
    pub const GC_CAC_ACC_CU6: u32 = 0xc0;
    pub const GC_CAC_ACC_CU7: u32 = 0xc1;
    pub const GC_CAC_ACC_CU8: u32 = 0xc2;
    pub const GC_CAC_ACC_CU9: u32 = 0xc3;
    pub const GC_CAC_OVRD_CU: u32 = 0xe7;
    pub const GC_CAC_WEIGHT_CU_0: u32 = 0x32;
    pub const GC_CAC_WEIGHT_CU_1: u32 = 0x33;
    pub const GC_CAC_WEIGHT_CU_2: u32 = 0x34;
    pub const GC_CAC_WEIGHT_CU_3: u32 = 0x35;
    pub const GC_CAC_WEIGHT_CU_4: u32 = 0x36;
    pub const GC_CAC_WEIGHT_CU_5: u32 = 0x37;
    pub const GC_CAC_WEIGHT_CU_6: u32 = 0x38;
    pub const GC_CAC_WEIGHT_CU_7: u32 = 0x39;
    pub const GENERAL_PWRMGT: u32 = 0xc0200000;
    pub const LCAC_CPL_CNTL: u32 = 0xc0400160;
    pub const LCAC_CPL_OVR_SEL: u32 = 0xc0400164;
    pub const LCAC_CPL_OVR_VAL: u32 = 0xc0400168;
    pub const LCAC_MC0_CNTL: u32 = 0xc0400130;
    pub const LCAC_MC0_OVR_SEL: u32 = 0xc0400134;
    pub const LCAC_MC0_OVR_VAL: u32 = 0xc0400138;
    pub const LCAC_MC1_CNTL: u32 = 0xc040013c;
    pub const LCAC_MC1_OVR_SEL: u32 = 0xc0400140;
    pub const LCAC_MC1_OVR_VAL: u32 = 0xc0400144;
    pub const LCAC_MC2_CNTL: u32 = 0xc0400148;
    pub const LCAC_MC2_OVR_SEL: u32 = 0xc040014c;
    pub const LCAC_MC2_OVR_VAL: u32 = 0xc0400150;
    pub const LCAC_MC3_CNTL: u32 = 0xc0400154;
    pub const LCAC_MC3_OVR_SEL: u32 = 0xc0400158;
    pub const LCAC_MC3_OVR_VAL: u32 = 0xc040015c;
    pub const LCAC_MC4_CNTL: u32 = 0xc0400d60;
    pub const LCAC_MC4_OVR_SEL: u32 = 0xc0400d64;
    pub const LCAC_MC4_OVR_VAL: u32 = 0xc0400d68;
    pub const LCAC_MC5_CNTL: u32 = 0xc0400d6c;
    pub const LCAC_MC5_OVR_SEL: u32 = 0xc0400d70;
    pub const LCAC_MC5_OVR_VAL: u32 = 0xc0400d74;
    pub const LCAC_MC6_CNTL: u32 = 0xc0400d78;
    pub const LCAC_MC6_OVR_SEL: u32 = 0xc0400d7c;
    pub const LCAC_MC6_OVR_VAL: u32 = 0xc0400d80;
    pub const LCAC_MC7_CNTL: u32 = 0xc0400d84;
    pub const LCAC_MC7_OVR_SEL: u32 = 0xc0400d88;
    pub const LCAC_MC7_OVR_VAL: u32 = 0xc0400d8c;
    pub const LCLK_DEEP_SLEEP_CNTL: u32 = 0xc020008c;
    pub const LCLK_DEEP_SLEEP_CNTL2: u32 = 0xc0200310;
    pub const MCARB_DRAM_TIMING_TABLE_1: u32 = 0x3f018;
    pub const MCARB_DRAM_TIMING_TABLE_10: u32 = 0x3f03c;
    pub const MCARB_DRAM_TIMING_TABLE_11: u32 = 0x3f040;
    pub const MCARB_DRAM_TIMING_TABLE_12: u32 = 0x3f044;
    pub const MCARB_DRAM_TIMING_TABLE_13: u32 = 0x3f048;
    pub const MCARB_DRAM_TIMING_TABLE_14: u32 = 0x3f04c;
    pub const MCARB_DRAM_TIMING_TABLE_15: u32 = 0x3f050;
    pub const MCARB_DRAM_TIMING_TABLE_16: u32 = 0x3f054;
    pub const MCARB_DRAM_TIMING_TABLE_17: u32 = 0x3f058;
    pub const MCARB_DRAM_TIMING_TABLE_18: u32 = 0x3f05c;
    pub const MCARB_DRAM_TIMING_TABLE_19: u32 = 0x3f060;
    pub const MCARB_DRAM_TIMING_TABLE_2: u32 = 0x3f01c;
    pub const MCARB_DRAM_TIMING_TABLE_20: u32 = 0x3f064;
    pub const MCARB_DRAM_TIMING_TABLE_21: u32 = 0x3f068;
    pub const MCARB_DRAM_TIMING_TABLE_22: u32 = 0x3f06c;
    pub const MCARB_DRAM_TIMING_TABLE_23: u32 = 0x3f070;
    pub const MCARB_DRAM_TIMING_TABLE_24: u32 = 0x3f074;
    pub const MCARB_DRAM_TIMING_TABLE_25: u32 = 0x3f078;
    pub const MCARB_DRAM_TIMING_TABLE_26: u32 = 0x3f07c;
    pub const MCARB_DRAM_TIMING_TABLE_27: u32 = 0x3f080;
    pub const MCARB_DRAM_TIMING_TABLE_28: u32 = 0x3f084;
    pub const MCARB_DRAM_TIMING_TABLE_29: u32 = 0x3f088;
    pub const MCARB_DRAM_TIMING_TABLE_3: u32 = 0x3f020;
    pub const MCARB_DRAM_TIMING_TABLE_30: u32 = 0x3f08c;
    pub const MCARB_DRAM_TIMING_TABLE_31: u32 = 0x3f090;
    pub const MCARB_DRAM_TIMING_TABLE_32: u32 = 0x3f094;
    pub const MCARB_DRAM_TIMING_TABLE_33: u32 = 0x3f098;
    pub const MCARB_DRAM_TIMING_TABLE_34: u32 = 0x3f09c;
    pub const MCARB_DRAM_TIMING_TABLE_35: u32 = 0x3f0a0;
    pub const MCARB_DRAM_TIMING_TABLE_36: u32 = 0x3f0a4;
    pub const MCARB_DRAM_TIMING_TABLE_37: u32 = 0x3f0a8;
    pub const MCARB_DRAM_TIMING_TABLE_38: u32 = 0x3f0ac;
    pub const MCARB_DRAM_TIMING_TABLE_39: u32 = 0x3f0b0;
    pub const MCARB_DRAM_TIMING_TABLE_4: u32 = 0x3f024;
    pub const MCARB_DRAM_TIMING_TABLE_40: u32 = 0x3f0b4;
    pub const MCARB_DRAM_TIMING_TABLE_41: u32 = 0x3f0b8;
    pub const MCARB_DRAM_TIMING_TABLE_42: u32 = 0x3f0bc;
    pub const MCARB_DRAM_TIMING_TABLE_43: u32 = 0x3f0c0;
    pub const MCARB_DRAM_TIMING_TABLE_44: u32 = 0x3f0c4;
    pub const MCARB_DRAM_TIMING_TABLE_45: u32 = 0x3f0c8;
    pub const MCARB_DRAM_TIMING_TABLE_46: u32 = 0x3f0cc;
    pub const MCARB_DRAM_TIMING_TABLE_47: u32 = 0x3f0d0;
    pub const MCARB_DRAM_TIMING_TABLE_48: u32 = 0x3f0d4;
    pub const MCARB_DRAM_TIMING_TABLE_49: u32 = 0x3f0d8;
    pub const MCARB_DRAM_TIMING_TABLE_5: u32 = 0x3f028;
    pub const MCARB_DRAM_TIMING_TABLE_50: u32 = 0x3f0dc;
    pub const MCARB_DRAM_TIMING_TABLE_51: u32 = 0x3f0e0;
    pub const MCARB_DRAM_TIMING_TABLE_52: u32 = 0x3f0e4;
    pub const MCARB_DRAM_TIMING_TABLE_53: u32 = 0x3f0e8;
    pub const MCARB_DRAM_TIMING_TABLE_54: u32 = 0x3f0ec;
    pub const MCARB_DRAM_TIMING_TABLE_55: u32 = 0x3f0f0;
    pub const MCARB_DRAM_TIMING_TABLE_56: u32 = 0x3f0f4;
    pub const MCARB_DRAM_TIMING_TABLE_57: u32 = 0x3f0f8;
    pub const MCARB_DRAM_TIMING_TABLE_58: u32 = 0x3f0fc;
    pub const MCARB_DRAM_TIMING_TABLE_59: u32 = 0x3f100;
    pub const MCARB_DRAM_TIMING_TABLE_6: u32 = 0x3f02c;
    pub const MCARB_DRAM_TIMING_TABLE_60: u32 = 0x3f104;
    pub const MCARB_DRAM_TIMING_TABLE_61: u32 = 0x3f108;
    pub const MCARB_DRAM_TIMING_TABLE_62: u32 = 0x3f10c;
    pub const MCARB_DRAM_TIMING_TABLE_63: u32 = 0x3f110;
    pub const MCARB_DRAM_TIMING_TABLE_64: u32 = 0x3f114;
    pub const MCARB_DRAM_TIMING_TABLE_65: u32 = 0x3f118;
    pub const MCARB_DRAM_TIMING_TABLE_66: u32 = 0x3f11c;
    pub const MCARB_DRAM_TIMING_TABLE_67: u32 = 0x3f120;
    pub const MCARB_DRAM_TIMING_TABLE_68: u32 = 0x3f124;
    pub const MCARB_DRAM_TIMING_TABLE_69: u32 = 0x3f128;
    pub const MCARB_DRAM_TIMING_TABLE_7: u32 = 0x3f030;
    pub const MCARB_DRAM_TIMING_TABLE_70: u32 = 0x3f12c;
    pub const MCARB_DRAM_TIMING_TABLE_71: u32 = 0x3f130;
    pub const MCARB_DRAM_TIMING_TABLE_72: u32 = 0x3f134;
    pub const MCARB_DRAM_TIMING_TABLE_73: u32 = 0x3f138;
    pub const MCARB_DRAM_TIMING_TABLE_74: u32 = 0x3f13c;
    pub const MCARB_DRAM_TIMING_TABLE_75: u32 = 0x3f140;
    pub const MCARB_DRAM_TIMING_TABLE_76: u32 = 0x3f144;
    pub const MCARB_DRAM_TIMING_TABLE_77: u32 = 0x3f148;
    pub const MCARB_DRAM_TIMING_TABLE_78: u32 = 0x3f14c;
    pub const MCARB_DRAM_TIMING_TABLE_79: u32 = 0x3f150;
    pub const MCARB_DRAM_TIMING_TABLE_8: u32 = 0x3f034;
    pub const MCARB_DRAM_TIMING_TABLE_80: u32 = 0x3f154;
    pub const MCARB_DRAM_TIMING_TABLE_81: u32 = 0x3f158;
    pub const MCARB_DRAM_TIMING_TABLE_82: u32 = 0x3f15c;
    pub const MCARB_DRAM_TIMING_TABLE_83: u32 = 0x3f160;
    pub const MCARB_DRAM_TIMING_TABLE_84: u32 = 0x3f164;
    pub const MCARB_DRAM_TIMING_TABLE_85: u32 = 0x3f168;
    pub const MCARB_DRAM_TIMING_TABLE_86: u32 = 0x3f16c;
    pub const MCARB_DRAM_TIMING_TABLE_87: u32 = 0x3f170;
    pub const MCARB_DRAM_TIMING_TABLE_88: u32 = 0x3f174;
    pub const MCARB_DRAM_TIMING_TABLE_89: u32 = 0x3f178;
    pub const MCARB_DRAM_TIMING_TABLE_9: u32 = 0x3f038;
    pub const MCARB_DRAM_TIMING_TABLE_90: u32 = 0x3f17c;
    pub const MCARB_DRAM_TIMING_TABLE_91: u32 = 0x3f180;
    pub const MCARB_DRAM_TIMING_TABLE_92: u32 = 0x3f184;
    pub const MCARB_DRAM_TIMING_TABLE_93: u32 = 0x3f188;
    pub const MCARB_DRAM_TIMING_TABLE_94: u32 = 0x3f18c;
    pub const MCARB_DRAM_TIMING_TABLE_95: u32 = 0x3f190;
    pub const MCARB_DRAM_TIMING_TABLE_96: u32 = 0x3f194;
    pub const MISC_CLK_CTRL: u32 = 0xc05001ac;
    pub const MPLL_BYPASSCLK_SEL: u32 = 0xc050019c;
    pub const PAGE_MIRROR_CNTL: u32 = 0xc0600004;
    pub const PLL_TEST_CNTL: u32 = 0xc020003c;
    pub const PM_FUSES_1: u32 = 0x3f914;
    pub const PM_FUSES_10: u32 = 0x3f938;
    pub const PM_FUSES_11: u32 = 0x3f93c;
    pub const PM_FUSES_12: u32 = 0x3f940;
    pub const PM_FUSES_13: u32 = 0x3f944;
    pub const PM_FUSES_14: u32 = 0x3f948;
    pub const PM_FUSES_15: u32 = 0x3f94c;
    pub const PM_FUSES_2: u32 = 0x3f918;
    pub const PM_FUSES_3: u32 = 0x3f91c;
    pub const PM_FUSES_4: u32 = 0x3f920;
    pub const PM_FUSES_5: u32 = 0x3f924;
    pub const PM_FUSES_6: u32 = 0x3f928;
    pub const PM_FUSES_7: u32 = 0x3f92c;
    pub const PM_FUSES_8: u32 = 0x3f930;
    pub const PM_FUSES_9: u32 = 0x3f934;
    pub const PWR_AVFS0_CNTL_STATUS: u32 = 0xc0200400;
    pub const PWR_AVFS10_CNTL_STATUS: u32 = 0xc0200428;
    pub const PWR_AVFS11_CNTL_STATUS: u32 = 0xc020042c;
    pub const PWR_AVFS12_CNTL_STATUS: u32 = 0xc0200430;
    pub const PWR_AVFS13_CNTL_STATUS: u32 = 0xc0200434;
    pub const PWR_AVFS14_CNTL_STATUS: u32 = 0xc0200438;
    pub const PWR_AVFS15_CNTL_STATUS: u32 = 0xc020043c;
    pub const PWR_AVFS16_CNTL_STATUS: u32 = 0xc0200440;
    pub const PWR_AVFS17_CNTL_STATUS: u32 = 0xc0200444;
    pub const PWR_AVFS18_CNTL_STATUS: u32 = 0xc0200448;
    pub const PWR_AVFS19_CNTL_STATUS: u32 = 0xc020044c;
    pub const PWR_AVFS1_CNTL_STATUS: u32 = 0xc0200404;
    pub const PWR_AVFS20_CNTL_STATUS: u32 = 0xc0200450;
    pub const PWR_AVFS21_CNTL_STATUS: u32 = 0xc0200454;
    pub const PWR_AVFS22_CNTL_STATUS: u32 = 0xc0200458;
    pub const PWR_AVFS23_CNTL_STATUS: u32 = 0xc020045c;
    pub const PWR_AVFS24_CNTL_STATUS: u32 = 0xc0200460;
    pub const PWR_AVFS25_CNTL_STATUS: u32 = 0xc0200464;
    pub const PWR_AVFS26_CNTL_STATUS: u32 = 0xc0200468;
    pub const PWR_AVFS27_CNTL_STATUS: u32 = 0xc020046c;
    pub const PWR_AVFS2_CNTL_STATUS: u32 = 0xc0200408;
    pub const PWR_AVFS3_CNTL_STATUS: u32 = 0xc020040c;
    pub const PWR_AVFS4_CNTL_STATUS: u32 = 0xc0200410;
    pub const PWR_AVFS5_CNTL_STATUS: u32 = 0xc0200414;
    pub const PWR_AVFS6_CNTL_STATUS: u32 = 0xc0200418;
    pub const PWR_AVFS7_CNTL_STATUS: u32 = 0xc020041c;
    pub const PWR_AVFS8_CNTL_STATUS: u32 = 0xc0200420;
    pub const PWR_AVFS9_CNTL_STATUS: u32 = 0xc0200424;
    pub const PWR_AVFS_CNTL: u32 = 0xc0200388;
    pub const PWR_AVFS_SEL: u32 = 0xc0200384;
    pub const PWR_CKS_CNTL: u32 = 0xc0200350;
    pub const PWR_CKS_ENABLE: u32 = 0xc020034c;
    pub const PWR_DISP_TIMER2_CONTROL: u32 = 0xc02003c8;
    pub const PWR_DISP_TIMER2_DEBUG: u32 = 0xc02003cc;
    pub const PWR_DISP_TIMER_CONTROL: u32 = 0xc02003c0;
    pub const PWR_DISP_TIMER_CONTROL2: u32 = 0xc0200378;
    pub const PWR_DISP_TIMER_DEBUG: u32 = 0xc02003c4;
    pub const PWR_PCC_CONTROL: u32 = 0xc0200018;
    pub const PWR_PCC_GPIO_SELECT: u32 = 0xc020001c;
    pub const PWR_SVI2_STATUS: u32 = 0xc0200294;
    pub const RCU_MISC_CTRL: u32 = 0xc0000010;
    pub const RCU_UC_EVENTS: u32 = 0xc0000004;
    pub const RCU_VIRT_RESET_REQ: u32 = 0xc0000024;
    pub const ROM_CNTL: u32 = 0xc0600000;
    pub const ROM_DATA: u32 = 0xc0600014;
    pub const ROM_INDEX: u32 = 0xc0600010;
    pub const ROM_START: u32 = 0xc0600018;
    pub const ROM_STATUS: u32 = 0xc0600008;
    pub const ROM_SW_CNTL: u32 = 0xc060001c;
    pub const ROM_SW_COMMAND: u32 = 0xc0600024;
    pub const ROM_SW_DATA_1: u32 = 0xc0600028;
    pub const ROM_SW_DATA_10: u32 = 0xc060004c;
    pub const ROM_SW_DATA_11: u32 = 0xc0600050;
    pub const ROM_SW_DATA_12: u32 = 0xc0600054;
    pub const ROM_SW_DATA_13: u32 = 0xc0600058;
    pub const ROM_SW_DATA_14: u32 = 0xc060005c;
    pub const ROM_SW_DATA_15: u32 = 0xc0600060;
    pub const ROM_SW_DATA_16: u32 = 0xc0600064;
    pub const ROM_SW_DATA_17: u32 = 0xc0600068;
    pub const ROM_SW_DATA_18: u32 = 0xc060006c;
    pub const ROM_SW_DATA_19: u32 = 0xc0600070;
    pub const ROM_SW_DATA_2: u32 = 0xc060002c;
    pub const ROM_SW_DATA_20: u32 = 0xc0600074;
    pub const ROM_SW_DATA_21: u32 = 0xc0600078;
    pub const ROM_SW_DATA_22: u32 = 0xc060007c;
    pub const ROM_SW_DATA_23: u32 = 0xc0600080;
    pub const ROM_SW_DATA_24: u32 = 0xc0600084;
    pub const ROM_SW_DATA_25: u32 = 0xc0600088;
    pub const ROM_SW_DATA_26: u32 = 0xc060008c;
    pub const ROM_SW_DATA_27: u32 = 0xc0600090;
    pub const ROM_SW_DATA_28: u32 = 0xc0600094;
    pub const ROM_SW_DATA_29: u32 = 0xc0600098;
    pub const ROM_SW_DATA_3: u32 = 0xc0600030;
    pub const ROM_SW_DATA_30: u32 = 0xc060009c;
    pub const ROM_SW_DATA_31: u32 = 0xc06000a0;
    pub const ROM_SW_DATA_32: u32 = 0xc06000a4;
    pub const ROM_SW_DATA_33: u32 = 0xc06000a8;
    pub const ROM_SW_DATA_34: u32 = 0xc06000ac;
    pub const ROM_SW_DATA_35: u32 = 0xc06000b0;
    pub const ROM_SW_DATA_36: u32 = 0xc06000b4;
    pub const ROM_SW_DATA_37: u32 = 0xc06000b8;
    pub const ROM_SW_DATA_38: u32 = 0xc06000bc;
    pub const ROM_SW_DATA_39: u32 = 0xc06000c0;
    pub const ROM_SW_DATA_4: u32 = 0xc0600034;
    pub const ROM_SW_DATA_40: u32 = 0xc06000c4;
    pub const ROM_SW_DATA_41: u32 = 0xc06000c8;
    pub const ROM_SW_DATA_42: u32 = 0xc06000cc;
    pub const ROM_SW_DATA_43: u32 = 0xc06000d0;
    pub const ROM_SW_DATA_44: u32 = 0xc06000d4;
    pub const ROM_SW_DATA_45: u32 = 0xc06000d8;
    pub const ROM_SW_DATA_46: u32 = 0xc06000dc;
    pub const ROM_SW_DATA_47: u32 = 0xc06000e0;
    pub const ROM_SW_DATA_48: u32 = 0xc06000e4;
    pub const ROM_SW_DATA_49: u32 = 0xc06000e8;
    pub const ROM_SW_DATA_5: u32 = 0xc0600038;
    pub const ROM_SW_DATA_50: u32 = 0xc06000ec;
    pub const ROM_SW_DATA_51: u32 = 0xc06000f0;
    pub const ROM_SW_DATA_52: u32 = 0xc06000f4;
    pub const ROM_SW_DATA_53: u32 = 0xc06000f8;
    pub const ROM_SW_DATA_54: u32 = 0xc06000fc;
    pub const ROM_SW_DATA_55: u32 = 0xc0600100;
    pub const ROM_SW_DATA_56: u32 = 0xc0600104;
    pub const ROM_SW_DATA_57: u32 = 0xc0600108;
    pub const ROM_SW_DATA_58: u32 = 0xc060010c;
    pub const ROM_SW_DATA_59: u32 = 0xc0600110;
    pub const ROM_SW_DATA_6: u32 = 0xc060003c;
    pub const ROM_SW_DATA_60: u32 = 0xc0600114;
    pub const ROM_SW_DATA_61: u32 = 0xc0600118;
    pub const ROM_SW_DATA_62: u32 = 0xc060011c;
    pub const ROM_SW_DATA_63: u32 = 0xc0600120;
    pub const ROM_SW_DATA_64: u32 = 0xc0600124;
    pub const ROM_SW_DATA_7: u32 = 0xc0600040;
    pub const ROM_SW_DATA_8: u32 = 0xc0600044;
    pub const ROM_SW_DATA_9: u32 = 0xc0600048;
    pub const ROM_SW_STATUS: u32 = 0xc0600020;
    pub const SCLK_DEEP_SLEEP_CNTL: u32 = 0xc0200080;
    pub const SCLK_DEEP_SLEEP_CNTL2: u32 = 0xc0200084;
    pub const SCLK_DEEP_SLEEP_CNTL3: u32 = 0xc020009c;
    pub const SCLK_DEEP_SLEEP_MISC_CNTL: u32 = 0xc0200088;
    pub const SCLK_MIN_DIV: u32 = 0xc02003ac;
    pub const SCLK_PWRMGT_CNTL: u32 = 0xc0200008;
    pub const SMC_PC_C: u32 = 0x80000370;
    pub const SMC_SCRATCH9: u32 = 0x80000424;
    pub const SMC_SYSCON_CLOCK_CNTL_0: u32 = 0x80000004;
    pub const SMC_SYSCON_CLOCK_CNTL_1: u32 = 0x80000008;
    pub const SMC_SYSCON_CLOCK_CNTL_2: u32 = 0x8000000c;
    pub const SMC_SYSCON_MISC_CNTL: u32 = 0x80000010;
    pub const SMC_SYSCON_MSG_ARG_0: u32 = 0x80000068;
    pub const SMC_SYSCON_RESET_CNTL: u32 = 0x80000000;
    pub const SMU_EFUSE_0: u32 = 0xc0100000;
    pub const SMU_FIRMWARE: u32 = 0xe00030a4;
    pub const SMU_INPUT_DATA: u32 = 0xe00030b8;
    pub const SMU_MAIN_PLL_OP_FREQ: u32 = 0xe0003020;
    pub const SMU_PM_STATUS_0: u32 = 0x3fe00;
    pub const SMU_PM_STATUS_1: u32 = 0x3fe04;
    pub const SMU_PM_STATUS_10: u32 = 0x3fe28;
    pub const SMU_PM_STATUS_100: u32 = 0x3ff90;
    pub const SMU_PM_STATUS_101: u32 = 0x3ff94;
    pub const SMU_PM_STATUS_102: u32 = 0x3ff98;
    pub const SMU_PM_STATUS_103: u32 = 0x3ff9c;
    pub const SMU_PM_STATUS_104: u32 = 0x3ffa0;
    pub const SMU_PM_STATUS_105: u32 = 0x3ffa4;
    pub const SMU_PM_STATUS_106: u32 = 0x3ffa8;
    pub const SMU_PM_STATUS_107: u32 = 0x3ffac;
    pub const SMU_PM_STATUS_108: u32 = 0x3ffb0;
    pub const SMU_PM_STATUS_109: u32 = 0x3ffb4;
    pub const SMU_PM_STATUS_11: u32 = 0x3fe2c;
    pub const SMU_PM_STATUS_110: u32 = 0x3ffb8;
    pub const SMU_PM_STATUS_111: u32 = 0x3ffbc;
    pub const SMU_PM_STATUS_112: u32 = 0x3ffc0;
    pub const SMU_PM_STATUS_113: u32 = 0x3ffc4;
    pub const SMU_PM_STATUS_114: u32 = 0x3ffc8;
    pub const SMU_PM_STATUS_115: u32 = 0x3ffcc;
    pub const SMU_PM_STATUS_116: u32 = 0x3ffd0;
    pub const SMU_PM_STATUS_117: u32 = 0x3ffd4;
    pub const SMU_PM_STATUS_118: u32 = 0x3ffd8;
    pub const SMU_PM_STATUS_119: u32 = 0x3ffdc;
    pub const SMU_PM_STATUS_12: u32 = 0x3fe30;
    pub const SMU_PM_STATUS_120: u32 = 0x3ffe0;
    pub const SMU_PM_STATUS_121: u32 = 0x3ffe4;
    pub const SMU_PM_STATUS_122: u32 = 0x3ffe8;
    pub const SMU_PM_STATUS_123: u32 = 0x3ffec;
    pub const SMU_PM_STATUS_124: u32 = 0x3fff0;
    pub const SMU_PM_STATUS_125: u32 = 0x3fff4;
    pub const SMU_PM_STATUS_126: u32 = 0x3fff8;
    pub const SMU_PM_STATUS_127: u32 = 0x3fffc;
    pub const SMU_PM_STATUS_13: u32 = 0x3fe34;
    pub const SMU_PM_STATUS_14: u32 = 0x3fe38;
    pub const SMU_PM_STATUS_15: u32 = 0x3fe3c;
    pub const SMU_PM_STATUS_16: u32 = 0x3fe40;
    pub const SMU_PM_STATUS_17: u32 = 0x3fe44;
    pub const SMU_PM_STATUS_18: u32 = 0x3fe48;
    pub const SMU_PM_STATUS_19: u32 = 0x3fe4c;
    pub const SMU_PM_STATUS_2: u32 = 0x3fe08;
    pub const SMU_PM_STATUS_20: u32 = 0x3fe50;
    pub const SMU_PM_STATUS_21: u32 = 0x3fe54;
    pub const SMU_PM_STATUS_22: u32 = 0x3fe58;
    pub const SMU_PM_STATUS_23: u32 = 0x3fe5c;
    pub const SMU_PM_STATUS_24: u32 = 0x3fe60;
    pub const SMU_PM_STATUS_25: u32 = 0x3fe64;
    pub const SMU_PM_STATUS_26: u32 = 0x3fe68;
    pub const SMU_PM_STATUS_27: u32 = 0x3fe6c;
    pub const SMU_PM_STATUS_28: u32 = 0x3fe70;
    pub const SMU_PM_STATUS_29: u32 = 0x3fe74;
    pub const SMU_PM_STATUS_3: u32 = 0x3fe0c;
    pub const SMU_PM_STATUS_30: u32 = 0x3fe78;
    pub const SMU_PM_STATUS_31: u32 = 0x3fe7c;
    pub const SMU_PM_STATUS_32: u32 = 0x3fe80;
    pub const SMU_PM_STATUS_33: u32 = 0x3fe84;
    pub const SMU_PM_STATUS_34: u32 = 0x3fe88;
    pub const SMU_PM_STATUS_35: u32 = 0x3fe8c;
    pub const SMU_PM_STATUS_36: u32 = 0x3fe90;
    pub const SMU_PM_STATUS_37: u32 = 0x3fe94;
    pub const SMU_PM_STATUS_38: u32 = 0x3fe98;
    pub const SMU_PM_STATUS_39: u32 = 0x3fe9c;
    pub const SMU_PM_STATUS_4: u32 = 0x3fe10;
    pub const SMU_PM_STATUS_40: u32 = 0x3fea0;
    pub const SMU_PM_STATUS_41: u32 = 0x3fea4;
    pub const SMU_PM_STATUS_42: u32 = 0x3fea8;
    pub const SMU_PM_STATUS_43: u32 = 0x3feac;
    pub const SMU_PM_STATUS_44: u32 = 0x3feb0;
    pub const SMU_PM_STATUS_45: u32 = 0x3feb4;
    pub const SMU_PM_STATUS_46: u32 = 0x3feb8;
    pub const SMU_PM_STATUS_47: u32 = 0x3febc;
    pub const SMU_PM_STATUS_48: u32 = 0x3fec0;
    pub const SMU_PM_STATUS_49: u32 = 0x3fec4;
    pub const SMU_PM_STATUS_5: u32 = 0x3fe14;
    pub const SMU_PM_STATUS_50: u32 = 0x3fec8;
    pub const SMU_PM_STATUS_51: u32 = 0x3fecc;
    pub const SMU_PM_STATUS_52: u32 = 0x3fed0;
    pub const SMU_PM_STATUS_53: u32 = 0x3fed4;
    pub const SMU_PM_STATUS_54: u32 = 0x3fed8;
    pub const SMU_PM_STATUS_55: u32 = 0x3fedc;
    pub const SMU_PM_STATUS_56: u32 = 0x3fee0;
    pub const SMU_PM_STATUS_57: u32 = 0x3fee4;
    pub const SMU_PM_STATUS_58: u32 = 0x3fee8;
    pub const SMU_PM_STATUS_59: u32 = 0x3feec;
    pub const SMU_PM_STATUS_6: u32 = 0x3fe18;
    pub const SMU_PM_STATUS_60: u32 = 0x3fef0;
    pub const SMU_PM_STATUS_61: u32 = 0x3fef4;
    pub const SMU_PM_STATUS_62: u32 = 0x3fef8;
    pub const SMU_PM_STATUS_63: u32 = 0x3fefc;
    pub const SMU_PM_STATUS_64: u32 = 0x3ff00;
    pub const SMU_PM_STATUS_65: u32 = 0x3ff04;
    pub const SMU_PM_STATUS_66: u32 = 0x3ff08;
    pub const SMU_PM_STATUS_67: u32 = 0x3ff0c;
    pub const SMU_PM_STATUS_68: u32 = 0x3ff10;
    pub const SMU_PM_STATUS_69: u32 = 0x3ff14;
    pub const SMU_PM_STATUS_7: u32 = 0x3fe1c;
    pub const SMU_PM_STATUS_70: u32 = 0x3ff18;
    pub const SMU_PM_STATUS_71: u32 = 0x3ff1c;
    pub const SMU_PM_STATUS_72: u32 = 0x3ff20;
    pub const SMU_PM_STATUS_73: u32 = 0x3ff24;
    pub const SMU_PM_STATUS_74: u32 = 0x3ff28;
    pub const SMU_PM_STATUS_75: u32 = 0x3ff2c;
    pub const SMU_PM_STATUS_76: u32 = 0x3ff30;
    pub const SMU_PM_STATUS_77: u32 = 0x3ff34;
    pub const SMU_PM_STATUS_78: u32 = 0x3ff38;
    pub const SMU_PM_STATUS_79: u32 = 0x3ff3c;
    pub const SMU_PM_STATUS_8: u32 = 0x3fe20;
    pub const SMU_PM_STATUS_80: u32 = 0x3ff40;
    pub const SMU_PM_STATUS_81: u32 = 0x3ff44;
    pub const SMU_PM_STATUS_82: u32 = 0x3ff48;
    pub const SMU_PM_STATUS_83: u32 = 0x3ff4c;
    pub const SMU_PM_STATUS_84: u32 = 0x3ff50;
    pub const SMU_PM_STATUS_85: u32 = 0x3ff54;
    pub const SMU_PM_STATUS_86: u32 = 0x3ff58;
    pub const SMU_PM_STATUS_87: u32 = 0x3ff5c;
    pub const SMU_PM_STATUS_88: u32 = 0x3ff60;
    pub const SMU_PM_STATUS_89: u32 = 0x3ff64;
    pub const SMU_PM_STATUS_9: u32 = 0x3fe24;
    pub const SMU_PM_STATUS_90: u32 = 0x3ff68;
    pub const SMU_PM_STATUS_91: u32 = 0x3ff6c;
    pub const SMU_PM_STATUS_92: u32 = 0x3ff70;
    pub const SMU_PM_STATUS_93: u32 = 0x3ff74;
    pub const SMU_PM_STATUS_94: u32 = 0x3ff78;
    pub const SMU_PM_STATUS_95: u32 = 0x3ff7c;
    pub const SMU_PM_STATUS_96: u32 = 0x3ff80;
    pub const SMU_PM_STATUS_97: u32 = 0x3ff84;
    pub const SMU_PM_STATUS_98: u32 = 0x3ff88;
    pub const SMU_PM_STATUS_99: u32 = 0x3ff8c;
    pub const SMU_STATUS: u32 = 0xe0003088;
    pub const SOFT_REGISTERS_TABLE_1: u32 = 0x3f89c;
    pub const SOFT_REGISTERS_TABLE_10: u32 = 0x3f8c0;
    pub const SOFT_REGISTERS_TABLE_11: u32 = 0x3f8c4;
    pub const SOFT_REGISTERS_TABLE_12: u32 = 0x3f8c8;
    pub const SOFT_REGISTERS_TABLE_13: u32 = 0x3f8cc;
    pub const SOFT_REGISTERS_TABLE_14: u32 = 0x3f8d0;
    pub const SOFT_REGISTERS_TABLE_15: u32 = 0x3f8d4;
    pub const SOFT_REGISTERS_TABLE_16: u32 = 0x3f8d8;
    pub const SOFT_REGISTERS_TABLE_17: u32 = 0x3f8dc;
    pub const SOFT_REGISTERS_TABLE_18: u32 = 0x3f8e0;
    pub const SOFT_REGISTERS_TABLE_19: u32 = 0x3f8e4;
    pub const SOFT_REGISTERS_TABLE_2: u32 = 0x3f8a0;
    pub const SOFT_REGISTERS_TABLE_20: u32 = 0x3f8e8;
    pub const SOFT_REGISTERS_TABLE_21: u32 = 0x3f8ec;
    pub const SOFT_REGISTERS_TABLE_22: u32 = 0x3f8f0;
    pub const SOFT_REGISTERS_TABLE_23: u32 = 0x3f8f4;
    pub const SOFT_REGISTERS_TABLE_24: u32 = 0x3f8f8;
    pub const SOFT_REGISTERS_TABLE_25: u32 = 0x3f8fc;
    pub const SOFT_REGISTERS_TABLE_26: u32 = 0x3f900;
    pub const SOFT_REGISTERS_TABLE_27: u32 = 0x3f904;
    pub const SOFT_REGISTERS_TABLE_28: u32 = 0x3f888;
    pub const SOFT_REGISTERS_TABLE_29: u32 = 0x3f90c;
    pub const SOFT_REGISTERS_TABLE_3: u32 = 0x3f8a4;
    pub const SOFT_REGISTERS_TABLE_30: u32 = 0x3f910;
    pub const SOFT_REGISTERS_TABLE_4: u32 = 0x3f8a8;
    pub const SOFT_REGISTERS_TABLE_5: u32 = 0x3f8ac;
    pub const SOFT_REGISTERS_TABLE_6: u32 = 0x3f8b0;
    pub const SOFT_REGISTERS_TABLE_7: u32 = 0x3f8b4;
    pub const SOFT_REGISTERS_TABLE_8: u32 = 0x3f8b8;
    pub const SOFT_REGISTERS_TABLE_9: u32 = 0x3f8bc;
    pub const SPLL_CNTL_MODE: u32 = 0xc0500160;
    pub const TARGET_AND_CURRENT_PROFILE_INDEX: u32 = 0xc0200014;
    pub const TARGET_AND_CURRENT_PROFILE_INDEX_1: u32 = 0xc02000f0;
    pub const TDC_MV_AVERAGE: u32 = 0x3f008;
    pub const TDC_STATUS: u32 = 0x3f004;
    pub const TDC_VRM_LIMIT: u32 = 0x3f00c;
    pub const THM_CLK_CNTL: u32 = 0xc05001a8;
    pub const THM_TMON0_DEBUG: u32 = 0xc0300310;
    pub const THM_TMON0_INT_DATA: u32 = 0xc0300300;
    pub const THM_TMON0_RDIL0_DATA: u32 = 0xc0300100;
    pub const THM_TMON0_RDIL10_DATA: u32 = 0xc0300128;
    pub const THM_TMON0_RDIL11_DATA: u32 = 0xc030012c;
    pub const THM_TMON0_RDIL12_DATA: u32 = 0xc0300130;
    pub const THM_TMON0_RDIL13_DATA: u32 = 0xc0300134;
    pub const THM_TMON0_RDIL14_DATA: u32 = 0xc0300138;
    pub const THM_TMON0_RDIL15_DATA: u32 = 0xc030013c;
    pub const THM_TMON0_RDIL1_DATA: u32 = 0xc0300104;
    pub const THM_TMON0_RDIL2_DATA: u32 = 0xc0300108;
    pub const THM_TMON0_RDIL3_DATA: u32 = 0xc030010c;
    pub const THM_TMON0_RDIL4_DATA: u32 = 0xc0300110;
    pub const THM_TMON0_RDIL5_DATA: u32 = 0xc0300114;
    pub const THM_TMON0_RDIL6_DATA: u32 = 0xc0300118;
    pub const THM_TMON0_RDIL7_DATA: u32 = 0xc030011c;
    pub const THM_TMON0_RDIL8_DATA: u32 = 0xc0300120;
    pub const THM_TMON0_RDIL9_DATA: u32 = 0xc0300124;
    pub const THM_TMON0_RDIR0_DATA: u32 = 0xc0300140;
    pub const THM_TMON0_RDIR10_DATA: u32 = 0xc0300168;
    pub const THM_TMON0_RDIR11_DATA: u32 = 0xc030016c;
    pub const THM_TMON0_RDIR12_DATA: u32 = 0xc0300170;
    pub const THM_TMON0_RDIR13_DATA: u32 = 0xc0300174;
    pub const THM_TMON0_RDIR14_DATA: u32 = 0xc0300178;
    pub const THM_TMON0_RDIR15_DATA: u32 = 0xc030017c;
    pub const THM_TMON0_RDIR1_DATA: u32 = 0xc0300144;
    pub const THM_TMON0_RDIR2_DATA: u32 = 0xc0300148;
    pub const THM_TMON0_RDIR3_DATA: u32 = 0xc030014c;
    pub const THM_TMON0_RDIR4_DATA: u32 = 0xc0300150;
    pub const THM_TMON0_RDIR5_DATA: u32 = 0xc0300154;
    pub const THM_TMON0_RDIR6_DATA: u32 = 0xc0300158;
    pub const THM_TMON0_RDIR7_DATA: u32 = 0xc030015c;
    pub const THM_TMON0_RDIR8_DATA: u32 = 0xc0300160;
    pub const THM_TMON0_RDIR9_DATA: u32 = 0xc0300164;
    pub const THM_TMON0_STATUS: u32 = 0xc0300320;
    pub const THM_TMON1_DEBUG: u32 = 0xc0300314;
    pub const THM_TMON1_INT_DATA: u32 = 0xc0300304;
    pub const THM_TMON1_RDIL0_DATA: u32 = 0xc0300180;
    pub const THM_TMON1_RDIL10_DATA: u32 = 0xc03001a8;
    pub const THM_TMON1_RDIL11_DATA: u32 = 0xc03001ac;
    pub const THM_TMON1_RDIL12_DATA: u32 = 0xc03001b0;
    pub const THM_TMON1_RDIL13_DATA: u32 = 0xc03001b4;
    pub const THM_TMON1_RDIL14_DATA: u32 = 0xc03001b8;
    pub const THM_TMON1_RDIL15_DATA: u32 = 0xc03001bc;
    pub const THM_TMON1_RDIL1_DATA: u32 = 0xc0300184;
    pub const THM_TMON1_RDIL2_DATA: u32 = 0xc0300188;
    pub const THM_TMON1_RDIL3_DATA: u32 = 0xc030018c;
    pub const THM_TMON1_RDIL4_DATA: u32 = 0xc0300190;
    pub const THM_TMON1_RDIL5_DATA: u32 = 0xc0300194;
    pub const THM_TMON1_RDIL6_DATA: u32 = 0xc0300198;
    pub const THM_TMON1_RDIL7_DATA: u32 = 0xc030019c;
    pub const THM_TMON1_RDIL8_DATA: u32 = 0xc03001a0;
    pub const THM_TMON1_RDIL9_DATA: u32 = 0xc03001a4;
    pub const THM_TMON1_RDIR0_DATA: u32 = 0xc03001c0;
    pub const THM_TMON1_RDIR10_DATA: u32 = 0xc03001e8;
    pub const THM_TMON1_RDIR11_DATA: u32 = 0xc03001ec;
    pub const THM_TMON1_RDIR12_DATA: u32 = 0xc03001f0;
    pub const THM_TMON1_RDIR13_DATA: u32 = 0xc03001f4;
    pub const THM_TMON1_RDIR14_DATA: u32 = 0xc03001f8;
    pub const THM_TMON1_RDIR15_DATA: u32 = 0xc03001fc;
    pub const THM_TMON1_RDIR1_DATA: u32 = 0xc03001c4;
    pub const THM_TMON1_RDIR2_DATA: u32 = 0xc03001c8;
    pub const THM_TMON1_RDIR3_DATA: u32 = 0xc03001cc;
    pub const THM_TMON1_RDIR4_DATA: u32 = 0xc03001d0;
    pub const THM_TMON1_RDIR5_DATA: u32 = 0xc03001d4;
    pub const THM_TMON1_RDIR6_DATA: u32 = 0xc03001d8;
    pub const THM_TMON1_RDIR7_DATA: u32 = 0xc03001dc;
    pub const THM_TMON1_RDIR8_DATA: u32 = 0xc03001e0;
    pub const THM_TMON1_RDIR9_DATA: u32 = 0xc03001e4;
    pub const THM_TMON1_STATUS: u32 = 0xc0300324;
    pub const THM_TMON2_CSR_RD: u32 = 0xc0300058;
    pub const THM_TMON2_CSR_WR: u32 = 0xc0300054;
    pub const THM_TMON2_CTRL: u32 = 0xc0300034;
    pub const THM_TMON2_CTRL2: u32 = 0xc0300038;
    pub const THM_TMON2_DEBUG: u32 = 0xc0300318;
    pub const THM_TMON2_INT_DATA: u32 = 0xc0300308;
    pub const THM_TMON2_RDIL0_DATA: u32 = 0xc0300200;
    pub const THM_TMON2_RDIL10_DATA: u32 = 0xc0300228;
    pub const THM_TMON2_RDIL11_DATA: u32 = 0xc030022c;
    pub const THM_TMON2_RDIL12_DATA: u32 = 0xc0300230;
    pub const THM_TMON2_RDIL13_DATA: u32 = 0xc0300234;
    pub const THM_TMON2_RDIL14_DATA: u32 = 0xc0300238;
    pub const THM_TMON2_RDIL15_DATA: u32 = 0xc030023c;
    pub const THM_TMON2_RDIL1_DATA: u32 = 0xc0300204;
    pub const THM_TMON2_RDIL2_DATA: u32 = 0xc0300208;
    pub const THM_TMON2_RDIL3_DATA: u32 = 0xc030020c;
    pub const THM_TMON2_RDIL4_DATA: u32 = 0xc0300210;
    pub const THM_TMON2_RDIL5_DATA: u32 = 0xc0300214;
    pub const THM_TMON2_RDIL6_DATA: u32 = 0xc0300218;
    pub const THM_TMON2_RDIL7_DATA: u32 = 0xc030021c;
    pub const THM_TMON2_RDIL8_DATA: u32 = 0xc0300220;
    pub const THM_TMON2_RDIL9_DATA: u32 = 0xc0300224;
    pub const THM_TMON2_RDIR0_DATA: u32 = 0xc0300240;
    pub const THM_TMON2_RDIR10_DATA: u32 = 0xc0300268;
    pub const THM_TMON2_RDIR11_DATA: u32 = 0xc030026c;
    pub const THM_TMON2_RDIR12_DATA: u32 = 0xc0300270;
    pub const THM_TMON2_RDIR13_DATA: u32 = 0xc0300274;
    pub const THM_TMON2_RDIR14_DATA: u32 = 0xc0300278;
    pub const THM_TMON2_RDIR15_DATA: u32 = 0xc030027c;
    pub const THM_TMON2_RDIR1_DATA: u32 = 0xc0300244;
    pub const THM_TMON2_RDIR2_DATA: u32 = 0xc0300248;
    pub const THM_TMON2_RDIR3_DATA: u32 = 0xc030024c;
    pub const THM_TMON2_RDIR4_DATA: u32 = 0xc0300250;
    pub const THM_TMON2_RDIR5_DATA: u32 = 0xc0300254;
    pub const THM_TMON2_RDIR6_DATA: u32 = 0xc0300258;
    pub const THM_TMON2_RDIR7_DATA: u32 = 0xc030025c;
    pub const THM_TMON2_RDIR8_DATA: u32 = 0xc0300260;
    pub const THM_TMON2_RDIR9_DATA: u32 = 0xc0300264;
    pub const THM_TMON2_STATUS: u32 = 0xc0300328;
    pub const VDDGFX_IDLE_CONTROL: u32 = 0xc0200370;
    pub const VDDGFX_IDLE_EXIT: u32 = 0xc0200374;
    pub const VDDGFX_IDLE_PARAMETER: u32 = 0xc020036c;
}

/// Campos por registro (`REG__CAMPO_MASK` / `__SHIFT` en Linux).
// Sin __SHIFT en Linux; derivado de la máscara: CURRENT_PG_STATUS__UVD_PG_STATUS
// Sin __SHIFT en Linux; derivado de la máscara: CURRENT_PG_STATUS__VCE_PG_STATUS
pub mod fields {
    use super::Field;
    pub mod CC_FCTRL_FUSES {
        use super::Field;
        pub const EXT_EFUSE_MACRO_PRESENT: Field = Field::new(0x2, 1);
    }
    pub mod CC_GIO_IOCCFG_FUSES {
        use super::Field;
        pub const NB_REV_ID: Field = Field::new(0x7fe, 1);
    }
    pub mod CC_GIO_IOC_FUSES {
        use super::Field;
        pub const IOC_FUSES: Field = Field::new(0x3e, 1);
    }
    pub mod CC_HARVEST_FUSES {
        use super::Field;
        pub const ACP_DISABLE: Field = Field::new(0x40, 6);
        pub const DC_DISABLE: Field = Field::new(0x3f00, 8);
        pub const UVD_DISABLE: Field = Field::new(0x10, 4);
        pub const VCE_DISABLE: Field = Field::new(0x6, 1);
    }
    pub mod CC_RCU_FUSES {
        use super::Field;
        pub const BIF_RST_POLLING_DISABLE: Field = Field::new(0x80000, 19);
        pub const CG_RST_GLB_REQ_DIS: Field = Field::new(0x20, 5);
        pub const DEBUG_DISABLE: Field = Field::new(0x4, 2);
        pub const DRV_RST_MODE: Field = Field::new(0x40, 6);
        pub const DSMU_DISABLE: Field = Field::new(0x800000, 23);
        pub const EFUSE_RD_DISABLE: Field = Field::new(0x10, 4);
        pub const FCH_LOCKOUT_ENABLE: Field = Field::new(0x8000, 15);
        pub const FCH_XFIRE_FILTER_ENABLE: Field = Field::new(0x10000, 16);
        pub const GPU_DIS: Field = Field::new(0x2, 1);
        pub const JPC_REP_DISABLE: Field = Field::new(0x100, 8);
        pub const MEM_HARDREP_EN: Field = Field::new(0x200000, 21);
        pub const PCIE_INIT_DISABLE: Field = Field::new(0x400000, 22);
        pub const PHY_FUSE_VALID: Field = Field::new(0x2000000, 25);
        pub const RCU_BREAK_POINT1: Field = Field::new(0x200, 9);
        pub const RCU_BREAK_POINT2: Field = Field::new(0x400, 10);
        pub const RCU_SPARE: Field = Field::new(0xfc000000, 26);
        pub const ROM_DIS: Field = Field::new(0x80, 7);
        pub const SAMU_FUSE_DISABLE: Field = Field::new(0x40000, 18);
        pub const SMU_IOC_MST_DISABLE: Field = Field::new(0x4000, 14);
        pub const WRP_FUSE_VALID: Field = Field::new(0x1000000, 24);
        pub const XFIRE_DISABLE: Field = Field::new(0x20000, 17);
    }
    pub mod CC_SCLK_VID_FUSES {
        use super::Field;
        pub const SClkVid0: Field = Field::new(0xff, 0);
        pub const SClkVid1: Field = Field::new(0xff00, 8);
        pub const SClkVid2: Field = Field::new(0xff0000, 16);
        pub const SClkVid3: Field = Field::new(0xff000000, 24);
    }
    pub mod CC_SMU_MISC_FUSES {
        use super::Field;
        pub const GNB_SPARE: Field = Field::new(0x60000000, 29);
        pub const IOC_IOMMU_DISABLE: Field = Field::new(0x10000000, 28);
        pub const IOMMU_V2_DISABLE: Field = Field::new(0x2, 1);
        pub const L2IMU_tn2_dtc_half: Field = Field::new(0x40000, 18);
        pub const L2IMU_tn2_itc_dis: Field = Field::new(0x800000, 23);
        pub const L2IMU_tn2_itc_half: Field = Field::new(0x100000, 20);
        pub const L2IMU_tn2_pdc_half: Field = Field::new(0x200000, 21);
        pub const L2IMU_tn2_ptc_dis: Field = Field::new(0x400000, 22);
        pub const L2IMU_tn2_ptc_half: Field = Field::new(0x80000, 19);
        pub const MISC_SPARE: Field = Field::new(0x600, 9);
        pub const MinSClkDid: Field = Field::new(0x1fc, 2);
        pub const PostResetGnbClkDid: Field = Field::new(0x3f800, 11);
        pub const VCE_DISABLE: Field = Field::new(0x8000000, 27);
    }
    pub mod CC_SMU_TST_EFUSE1_MISC {
        use super::Field;
        pub const CRBBMP1500_DISA: Field = Field::new(0x1000, 12);
        pub const CRBBMP1500_DISB: Field = Field::new(0x2000, 13);
        pub const DCE_SCAN_DISABLE: Field = Field::new(0x4000000, 26);
        pub const DFT_SPARE1: Field = Field::new(0x400000, 22);
        pub const DFT_SPARE2: Field = Field::new(0x800000, 23);
        pub const DFT_SPARE3: Field = Field::new(0x1000000, 24);
        pub const GPU_DIS: Field = Field::new(0x400, 10);
        pub const HARD_REPAIR_DISABLE: Field = Field::new(0x100, 8);
        pub const MBIST_DISABLE: Field = Field::new(0x80, 7);
        pub const RF_RM_6_2: Field = Field::new(0x3e, 1);
        pub const RME: Field = Field::new(0x40, 6);
        pub const RM_RF8: Field = Field::new(0x4000, 14);
        pub const SMS_PWRDWN_DISABLE: Field = Field::new(0x800, 11);
        pub const SOFT_REPAIR_DISABLE: Field = Field::new(0x200, 9);
        pub const VCE_DISABLE: Field = Field::new(0x2000000, 25);
    }
    pub mod CC_THM_STRAPS0 {
        use super::Field;
        pub const CTF_DISABLE: Field = Field::new(0x2000000, 25);
        pub const NUM_ACQ: Field = Field::new(0x1c0000, 18);
        pub const TMON0_BGADJ: Field = Field::new(0x1fe, 1);
        pub const TMON0_DISABLE: Field = Field::new(0x4000000, 26);
        pub const TMON1_BGADJ: Field = Field::new(0x1fe00, 9);
        pub const TMON1_DISABLE: Field = Field::new(0x8000000, 27);
        pub const TMON2_DISABLE: Field = Field::new(0x10000000, 28);
        pub const TMON3_DISABLE: Field = Field::new(0x20000000, 29);
        pub const TMON_CLK_SEL: Field = Field::new(0xe00000, 21);
        pub const TMON_CMON_FUSE_SEL: Field = Field::new(0x20000, 17);
        pub const TMON_CONFIG_SOURCE: Field = Field::new(0x1000000, 24);
        pub const UNUSED: Field = Field::new(0x80000000, 31);
    }
    pub mod CC_TST_ID_STRAPS {
        use super::Field;
        pub const ATI_REV_ID: Field = Field::new(0xf0000000, 28);
        pub const DEVICE_ID: Field = Field::new(0xffff0, 4);
        pub const MAJOR_REV_ID: Field = Field::new(0xf00000, 20);
        pub const MINOR_REV_ID: Field = Field::new(0xf000000, 24);
    }
    pub mod CGTT_ROM_CLK_CTRL0 {
        use super::Field;
        pub const OFF_HYSTERESIS: Field = Field::new(0xff0, 4);
        pub const ON_DELAY: Field = Field::new(0xf, 0);
        pub const SOFT_OVERRIDE0: Field = Field::new(0x80000000, 31);
        pub const SOFT_OVERRIDE1: Field = Field::new(0x40000000, 30);
    }
    pub mod CG_ACLK_CNTL {
        use super::Field;
        pub const ACLK_DIR_CNTL_DIVIDER: Field = Field::new(0x1fc00, 10);
        pub const ACLK_DIR_CNTL_EN: Field = Field::new(0x100, 8);
        pub const ACLK_DIR_CNTL_TOG: Field = Field::new(0x200, 9);
        pub const ACLK_DIVIDER: Field = Field::new(0x7f, 0);
    }
    pub mod CG_ACPI_CNTL {
        use super::Field;
        pub const SCLK_ACPI_DIV: Field = Field::new(0x7f, 0);
        pub const SCLK_CHANGE_SKIP: Field = Field::new(0x80, 7);
    }
    pub mod CG_CLKPIN_CNTL {
        use super::Field;
        pub const BCLK_AS_XCLK: Field = Field::new(0x4, 2);
        pub const XTALIN_DIVIDE: Field = Field::new(0x2, 1);
    }
    pub mod CG_CLKPIN_CNTL_2 {
        use super::Field;
        pub const CLK_SPARE: Field = Field::new(0xff000000, 24);
        pub const CML_CTRL: Field = Field::new(0xc00000, 22);
        pub const ENABLE_XCLK: Field = Field::new(0x1, 0);
        pub const FORCE_BIF_REFCLK_EN: Field = Field::new(0x8, 3);
        pub const MUX_TCLK_TO_XCLK: Field = Field::new(0x100, 8);
        pub const XO_IN2_BIDIR_CML_OE: Field = Field::new(0x200000, 21);
        pub const XO_IN2_CML_RXEN: Field = Field::new(0x100000, 20);
        pub const XO_IN2_ICORE_CLK_OE: Field = Field::new(0x80000, 19);
        pub const XO_IN2_OSCIN_EN: Field = Field::new(0x40000, 18);
        pub const XO_IN_BIDIR_CML_OE: Field = Field::new(0x20000, 17);
        pub const XO_IN_CML_RXEN: Field = Field::new(0x10000, 16);
        pub const XO_IN_ICORE_CLK_OE: Field = Field::new(0x8000, 15);
        pub const XO_IN_OSCIN_EN: Field = Field::new(0x4000, 14);
    }
    pub mod CG_CLKPIN_CNTL_DC {
        use super::Field;
        pub const OSC_EN: Field = Field::new(0x1, 0);
        pub const XTALIN_SEL: Field = Field::new(0x1c00, 10);
        pub const XTL_LOW_GAIN: Field = Field::new(0x6, 1);
        pub const XTL_XOCLK_DRV_R_EN: Field = Field::new(0x200, 9);
    }
    pub mod CG_DCLK_CNTL {
        use super::Field;
        pub const DCLK_DIR_CNTL_DIVIDER: Field = Field::new(0x1fc00, 10);
        pub const DCLK_DIR_CNTL_EN: Field = Field::new(0x100, 8);
        pub const DCLK_DIR_CNTL_TOG: Field = Field::new(0x200, 9);
        pub const DCLK_DIVIDER: Field = Field::new(0x7f, 0);
    }
    pub mod CG_DCLK_STATUS {
        use super::Field;
        pub const DCLK_DIR_CNTL_DONETOG: Field = Field::new(0x2, 1);
        pub const DCLK_STATUS: Field = Field::new(0x1, 0);
    }
    pub mod CG_DISPLAY_GAP_CNTL {
        use super::Field;
        pub const DISP_GAP: Field = Field::new(0x3, 0);
        pub const DISP_GAP_MCHG: Field = Field::new(0x3000000, 24);
        pub const VBI_TIMER_COUNT: Field = Field::new(0x3fff0, 4);
        pub const VBI_TIMER_DISABLE: Field = Field::new(0x10000000, 28);
        pub const VBI_TIMER_UNIT: Field = Field::new(0x700000, 20);
    }
    pub mod CG_DISPLAY_GAP_CNTL2 {
        use super::Field;
        pub const VBI_PREDICTION: Field = Field::new(0xffffffff, 0);
    }
    pub mod CG_ECLK_CNTL {
        use super::Field;
        pub const ECLK_DIR_CNTL_DIVIDER: Field = Field::new(0x1fc00, 10);
        pub const ECLK_DIR_CNTL_EN: Field = Field::new(0x100, 8);
        pub const ECLK_DIR_CNTL_TOG: Field = Field::new(0x200, 9);
        pub const ECLK_DIVIDER: Field = Field::new(0x7f, 0);
    }
    pub mod CG_ECLK_STATUS {
        use super::Field;
        pub const ECLK_DIR_CNTL_DONETOG: Field = Field::new(0x2, 1);
        pub const ECLK_STATUS: Field = Field::new(0x1, 0);
    }
    pub mod CG_FDO_CTRL0 {
        use super::Field;
        pub const FAN_SPINUP_DUTY: Field = Field::new(0xff00, 8);
        pub const FDO_PWM_HYSTER: Field = Field::new(0x7e0000, 17);
        pub const FDO_PWM_MANUAL: Field = Field::new(0x10000, 16);
        pub const FDO_PWM_RAMP: Field = Field::new(0xff000000, 24);
        pub const FDO_PWM_RAMP_EN: Field = Field::new(0x800000, 23);
        pub const FDO_STATIC_DUTY: Field = Field::new(0xff, 0);
    }
    pub mod CG_FDO_CTRL1 {
        use super::Field;
        pub const FDO_PWRDNB: Field = Field::new(0x40000000, 30);
        pub const FMAX_DUTY100: Field = Field::new(0xff, 0);
        pub const FMIN_DUTY: Field = Field::new(0xff00, 8);
        pub const M: Field = Field::new(0xff0000, 16);
        pub const RESERVED: Field = Field::new(0x3f000000, 24);
    }
    pub mod CG_FDO_CTRL2 {
        use super::Field;
        pub const FAN_SPINUP_TIME: Field = Field::new(0x700, 8);
        pub const FDO_PWM_MODE: Field = Field::new(0x3800, 11);
        pub const TACH_PWM_RESP_RATE: Field = Field::new(0xfe000000, 25);
        pub const TMAX: Field = Field::new(0x1fe0000, 17);
        pub const TMIN: Field = Field::new(0xff, 0);
        pub const TMIN_HYSTER: Field = Field::new(0x1c000, 14);
    }
    pub mod CG_FPS_CNT {
        use super::Field;
        pub const FPS_CNT: Field = Field::new(0xffffffff, 0);
    }
    pub mod CG_FREQ_TRAN_VOTING_0 {
        use super::Field;
        pub const ACP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80, 7);
        pub const AVP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000, 13);
        pub const BIF_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1, 0);
        pub const DC_AZ_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800, 11);
        pub const DRM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20, 5);
        pub const GRBM_0_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000, 14);
        pub const GRBM_10_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000000, 24);
        pub const GRBM_11_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000000, 25);
        pub const GRBM_12_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000000, 26);
        pub const GRBM_13_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000000, 27);
        pub const GRBM_14_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000000, 28);
        pub const GRBM_15_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000000, 29);
        pub const GRBM_1_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000, 15);
        pub const GRBM_2_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000, 16);
        pub const GRBM_3_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000, 17);
        pub const GRBM_4_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000, 18);
        pub const GRBM_5_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80000, 19);
        pub const GRBM_6_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100000, 20);
        pub const GRBM_7_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200000, 21);
        pub const GRBM_8_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400000, 22);
        pub const GRBM_9_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800000, 23);
        pub const HDP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2, 1);
        pub const IDCT_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40, 6);
        pub const IH_SEM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8, 3);
        pub const PDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10, 4);
        pub const RLC_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000000, 30);
        pub const ROM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4, 2);
        pub const SAM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000, 12);
        pub const SDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100, 8);
        pub const UVD_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200, 9);
        pub const VCE_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400, 10);
    }
    pub mod CG_FREQ_TRAN_VOTING_1 {
        use super::Field;
        pub const ACP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80, 7);
        pub const AVP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000, 13);
        pub const BIF_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1, 0);
        pub const DC_AZ_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800, 11);
        pub const DRM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20, 5);
        pub const GRBM_0_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000, 14);
        pub const GRBM_10_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000000, 24);
        pub const GRBM_11_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000000, 25);
        pub const GRBM_12_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000000, 26);
        pub const GRBM_13_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000000, 27);
        pub const GRBM_14_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000000, 28);
        pub const GRBM_15_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000000, 29);
        pub const GRBM_1_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000, 15);
        pub const GRBM_2_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000, 16);
        pub const GRBM_3_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000, 17);
        pub const GRBM_4_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000, 18);
        pub const GRBM_5_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80000, 19);
        pub const GRBM_6_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100000, 20);
        pub const GRBM_7_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200000, 21);
        pub const GRBM_8_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400000, 22);
        pub const GRBM_9_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800000, 23);
        pub const HDP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2, 1);
        pub const IDCT_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40, 6);
        pub const IH_SEM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8, 3);
        pub const PDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10, 4);
        pub const RLC_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000000, 30);
        pub const ROM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4, 2);
        pub const SAM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000, 12);
        pub const SDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100, 8);
        pub const UVD_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200, 9);
        pub const VCE_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400, 10);
    }
    pub mod CG_FREQ_TRAN_VOTING_2 {
        use super::Field;
        pub const ACP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80, 7);
        pub const AVP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000, 13);
        pub const BIF_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1, 0);
        pub const DC_AZ_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800, 11);
        pub const DRM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20, 5);
        pub const GRBM_0_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000, 14);
        pub const GRBM_10_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000000, 24);
        pub const GRBM_11_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000000, 25);
        pub const GRBM_12_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000000, 26);
        pub const GRBM_13_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000000, 27);
        pub const GRBM_14_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000000, 28);
        pub const GRBM_15_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000000, 29);
        pub const GRBM_1_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000, 15);
        pub const GRBM_2_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000, 16);
        pub const GRBM_3_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000, 17);
        pub const GRBM_4_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000, 18);
        pub const GRBM_5_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80000, 19);
        pub const GRBM_6_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100000, 20);
        pub const GRBM_7_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200000, 21);
        pub const GRBM_8_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400000, 22);
        pub const GRBM_9_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800000, 23);
        pub const HDP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2, 1);
        pub const IDCT_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40, 6);
        pub const IH_SEM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8, 3);
        pub const PDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10, 4);
        pub const RLC_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000000, 30);
        pub const ROM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4, 2);
        pub const SAM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000, 12);
        pub const SDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100, 8);
        pub const UVD_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200, 9);
        pub const VCE_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400, 10);
    }
    pub mod CG_FREQ_TRAN_VOTING_3 {
        use super::Field;
        pub const ACP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80, 7);
        pub const AVP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000, 13);
        pub const BIF_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1, 0);
        pub const DC_AZ_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800, 11);
        pub const DRM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20, 5);
        pub const GRBM_0_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000, 14);
        pub const GRBM_10_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000000, 24);
        pub const GRBM_11_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000000, 25);
        pub const GRBM_12_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000000, 26);
        pub const GRBM_13_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000000, 27);
        pub const GRBM_14_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000000, 28);
        pub const GRBM_15_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000000, 29);
        pub const GRBM_1_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000, 15);
        pub const GRBM_2_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000, 16);
        pub const GRBM_3_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000, 17);
        pub const GRBM_4_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000, 18);
        pub const GRBM_5_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80000, 19);
        pub const GRBM_6_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100000, 20);
        pub const GRBM_7_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200000, 21);
        pub const GRBM_8_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400000, 22);
        pub const GRBM_9_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800000, 23);
        pub const HDP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2, 1);
        pub const IDCT_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40, 6);
        pub const IH_SEM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8, 3);
        pub const PDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10, 4);
        pub const RLC_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000000, 30);
        pub const ROM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4, 2);
        pub const SAM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000, 12);
        pub const SDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100, 8);
        pub const UVD_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200, 9);
        pub const VCE_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400, 10);
    }
    pub mod CG_FREQ_TRAN_VOTING_4 {
        use super::Field;
        pub const ACP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80, 7);
        pub const AVP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000, 13);
        pub const BIF_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1, 0);
        pub const DC_AZ_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800, 11);
        pub const DRM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20, 5);
        pub const GRBM_0_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000, 14);
        pub const GRBM_10_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000000, 24);
        pub const GRBM_11_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000000, 25);
        pub const GRBM_12_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000000, 26);
        pub const GRBM_13_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000000, 27);
        pub const GRBM_14_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000000, 28);
        pub const GRBM_15_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000000, 29);
        pub const GRBM_1_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000, 15);
        pub const GRBM_2_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000, 16);
        pub const GRBM_3_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000, 17);
        pub const GRBM_4_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000, 18);
        pub const GRBM_5_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80000, 19);
        pub const GRBM_6_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100000, 20);
        pub const GRBM_7_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200000, 21);
        pub const GRBM_8_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400000, 22);
        pub const GRBM_9_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800000, 23);
        pub const HDP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2, 1);
        pub const IDCT_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40, 6);
        pub const IH_SEM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8, 3);
        pub const PDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10, 4);
        pub const RLC_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000000, 30);
        pub const ROM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4, 2);
        pub const SAM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000, 12);
        pub const SDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100, 8);
        pub const UVD_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200, 9);
        pub const VCE_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400, 10);
    }
    pub mod CG_FREQ_TRAN_VOTING_5 {
        use super::Field;
        pub const ACP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80, 7);
        pub const AVP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000, 13);
        pub const BIF_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1, 0);
        pub const DC_AZ_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800, 11);
        pub const DRM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20, 5);
        pub const GRBM_0_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000, 14);
        pub const GRBM_10_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000000, 24);
        pub const GRBM_11_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000000, 25);
        pub const GRBM_12_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000000, 26);
        pub const GRBM_13_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000000, 27);
        pub const GRBM_14_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000000, 28);
        pub const GRBM_15_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000000, 29);
        pub const GRBM_1_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000, 15);
        pub const GRBM_2_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000, 16);
        pub const GRBM_3_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000, 17);
        pub const GRBM_4_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000, 18);
        pub const GRBM_5_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80000, 19);
        pub const GRBM_6_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100000, 20);
        pub const GRBM_7_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200000, 21);
        pub const GRBM_8_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400000, 22);
        pub const GRBM_9_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800000, 23);
        pub const HDP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2, 1);
        pub const IDCT_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40, 6);
        pub const IH_SEM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8, 3);
        pub const PDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10, 4);
        pub const RLC_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000000, 30);
        pub const ROM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4, 2);
        pub const SAM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000, 12);
        pub const SDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100, 8);
        pub const UVD_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200, 9);
        pub const VCE_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400, 10);
    }
    pub mod CG_FREQ_TRAN_VOTING_6 {
        use super::Field;
        pub const ACP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80, 7);
        pub const AVP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000, 13);
        pub const BIF_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1, 0);
        pub const DC_AZ_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800, 11);
        pub const DRM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20, 5);
        pub const GRBM_0_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000, 14);
        pub const GRBM_10_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000000, 24);
        pub const GRBM_11_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000000, 25);
        pub const GRBM_12_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000000, 26);
        pub const GRBM_13_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000000, 27);
        pub const GRBM_14_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000000, 28);
        pub const GRBM_15_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000000, 29);
        pub const GRBM_1_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000, 15);
        pub const GRBM_2_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000, 16);
        pub const GRBM_3_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000, 17);
        pub const GRBM_4_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000, 18);
        pub const GRBM_5_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80000, 19);
        pub const GRBM_6_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100000, 20);
        pub const GRBM_7_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200000, 21);
        pub const GRBM_8_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400000, 22);
        pub const GRBM_9_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800000, 23);
        pub const HDP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2, 1);
        pub const IDCT_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40, 6);
        pub const IH_SEM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8, 3);
        pub const PDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10, 4);
        pub const RLC_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000000, 30);
        pub const ROM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4, 2);
        pub const SAM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000, 12);
        pub const SDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100, 8);
        pub const UVD_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200, 9);
        pub const VCE_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400, 10);
    }
    pub mod CG_FREQ_TRAN_VOTING_7 {
        use super::Field;
        pub const ACP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80, 7);
        pub const AVP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000, 13);
        pub const BIF_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1, 0);
        pub const DC_AZ_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800, 11);
        pub const DRM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20, 5);
        pub const GRBM_0_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000, 14);
        pub const GRBM_10_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000000, 24);
        pub const GRBM_11_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2000000, 25);
        pub const GRBM_12_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4000000, 26);
        pub const GRBM_13_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000000, 27);
        pub const GRBM_14_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000000, 28);
        pub const GRBM_15_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000000, 29);
        pub const GRBM_1_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8000, 15);
        pub const GRBM_2_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10000, 16);
        pub const GRBM_3_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x20000, 17);
        pub const GRBM_4_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000, 18);
        pub const GRBM_5_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x80000, 19);
        pub const GRBM_6_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100000, 20);
        pub const GRBM_7_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200000, 21);
        pub const GRBM_8_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400000, 22);
        pub const GRBM_9_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x800000, 23);
        pub const HDP_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x2, 1);
        pub const IDCT_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40, 6);
        pub const IH_SEM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x8, 3);
        pub const PDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x10, 4);
        pub const RLC_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x40000000, 30);
        pub const ROM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x4, 2);
        pub const SAM_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x1000, 12);
        pub const SDMA_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x100, 8);
        pub const UVD_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x200, 9);
        pub const VCE_FREQ_THROTTLING_VOTE_EN: Field = Field::new(0x400, 10);
    }
    pub mod CG_MCLK_CNTL {
        use super::Field;
        pub const MCLK_DIR_CNTL_DIVIDER: Field = Field::new(0x1fc00, 10);
        pub const MCLK_DIR_CNTL_EN: Field = Field::new(0x100, 8);
        pub const MCLK_DIR_CNTL_TOG: Field = Field::new(0x200, 9);
        pub const MCLK_DIVIDER: Field = Field::new(0x7f, 0);
    }
    pub mod CG_MCLK_STATUS {
        use super::Field;
        pub const MCLK_DIR_CNTL_DONETOG: Field = Field::new(0x2, 1);
        pub const MCLK_STATUS: Field = Field::new(0x1, 0);
    }
    pub mod CG_MULT_THERMAL_CTRL {
        use super::Field;
        pub const TEMP_SEL: Field = Field::new(0xff00000, 20);
        pub const THERMAL_RANGE_RST: Field = Field::new(0x200, 9);
        pub const THM_READY_CLEAR: Field = Field::new(0x10000000, 28);
        pub const TS_FILTER: Field = Field::new(0xf, 0);
        pub const UNUSED: Field = Field::new(0x1f0, 4);
    }
    pub mod CG_MULT_THERMAL_STATUS {
        use super::Field;
        pub const ASIC_MAX_TEMP: Field = Field::new(0x1ff, 0);
        pub const CTF_TEMP: Field = Field::new(0x3fe00, 9);
    }
    pub mod CG_SPLL_FUNC_CNTL {
        use super::Field;
        pub const SPLL_BYPASS_EN: Field = Field::new(0x8, 3);
        pub const SPLL_BYPASS_THRU_DFS: Field = Field::new(0x10, 4);
        pub const SPLL_DIVA_ACK: Field = Field::new(0x8000000, 27);
        pub const SPLL_DIVEN: Field = Field::new(0x4, 2);
        pub const SPLL_OTEST_LOCK_EN: Field = Field::new(0x10000000, 28);
        pub const SPLL_PDIV_A: Field = Field::new(0x7f00000, 20);
        pub const SPLL_PDIV_A_EN: Field = Field::new(0x1000, 12);
        pub const SPLL_PDIV_A_UPDATE: Field = Field::new(0x800, 11);
        pub const SPLL_PWRON: Field = Field::new(0x2, 1);
        pub const SPLL_REF_DIV: Field = Field::new(0x7e0, 5);
        pub const SPLL_RESET: Field = Field::new(0x1, 0);
    }
    pub mod CG_SPLL_FUNC_CNTL_2 {
        use super::Field;
        pub const SCLK_MUX_SEL: Field = Field::new(0x1ff, 0);
        pub const SCLK_MUX_UPDATE: Field = Field::new(0x4000000, 26);
        pub const SPLL_BABY_STEP_CHG: Field = Field::new(0x2000000, 25);
        pub const SPLL_BYPASS_CHG: Field = Field::new(0x400000, 22);
        pub const SPLL_CLKF_UPDATE: Field = Field::new(0x10000000, 28);
        pub const SPLL_CTLREQ: Field = Field::new(0x800, 11);
        pub const SPLL_CTLREQ_CHG: Field = Field::new(0x800000, 23);
        pub const SPLL_RESET_CHG: Field = Field::new(0x1000000, 24);
        pub const SPLL_TEST_UNLOCK_CLR: Field = Field::new(0x40000000, 30);
        pub const SPLL_UNLOCK_CLEAR: Field = Field::new(0x8000000, 27);
    }
    pub mod CG_SPLL_FUNC_CNTL_3 {
        use super::Field;
        pub const SPLL_DITHEN: Field = Field::new(0x10000000, 28);
        pub const SPLL_FB_DIV: Field = Field::new(0x3ffffff, 0);
    }
    pub mod CG_SPLL_FUNC_CNTL_4 {
        use super::Field;
        pub const PCC_INC_DIV: Field = Field::new(0x7f000, 12);
        pub const SPLL_FBCLK_SEL: Field = Field::new(0x1000000, 24);
        pub const SPLL_ILOCK: Field = Field::new(0x800000, 23);
        pub const SPLL_SCLK_EN: Field = Field::new(0x180, 7);
        pub const SPLL_SCLK_EXT: Field = Field::new(0xc000000, 26);
        pub const SPLL_SCLK_EXT_SEL: Field = Field::new(0x60, 5);
        pub const SPLL_SCLK_TEST_SEL: Field = Field::new(0xf, 0);
        pub const SPLL_SPARE: Field = Field::new(0xe00, 9);
        pub const SPLL_SPARE_EXT: Field = Field::new(0x70000000, 28);
        pub const SPLL_VCTRLADC_EN: Field = Field::new(0x2000000, 25);
        pub const SPLL_VTOI_BIAS_CNTL: Field = Field::new(0x80000000, 31);
        pub const TEST_FRAC_BYPASS: Field = Field::new(0x200000, 21);
    }
    pub mod CG_SPLL_FUNC_CNTL_5 {
        use super::Field;
        pub const FAST_LOCK_CNTRL: Field = Field::new(0xc0, 6);
        pub const FAST_LOCK_EN: Field = Field::new(0x100, 8);
        pub const FBDIV_SSC_BYPASS: Field = Field::new(0x1, 0);
        pub const PFD_RESET_CNTRL: Field = Field::new(0xc, 2);
        pub const RESET_ANTI_MUX: Field = Field::new(0x200, 9);
        pub const RESET_TIMER: Field = Field::new(0x30, 4);
        pub const RISEFBVCO_EN: Field = Field::new(0x2, 1);
    }
    pub mod CG_SPLL_FUNC_CNTL_6 {
        use super::Field;
        pub const SCLKMUX0_CLKOFF_CNT: Field = Field::new(0xff, 0);
        pub const SCLKMUX1_CLKOFF_CNT: Field = Field::new(0xff00, 8);
        pub const SPLL_LF_CNTR: Field = Field::new(0xfe000000, 25);
        pub const SPLL_VCTL_CNTRL_IN: Field = Field::new(0x1e0000, 17);
        pub const SPLL_VCTL_CNTRL_OUT: Field = Field::new(0x1e00000, 21);
        pub const SPLL_VCTL_EN: Field = Field::new(0x10000, 16);
    }
    pub mod CG_SPLL_FUNC_CNTL_7 {
        use super::Field;
        pub const SPLL_BW_CNTRL: Field = Field::new(0xfff, 0);
    }
    pub mod CG_SPLL_SPREAD_SPECTRUM {
        use super::Field;
        pub const CLKS: Field = Field::new(0xfff0, 4);
        pub const SSEN: Field = Field::new(0x1, 0);
    }
    pub mod CG_SPLL_SPREAD_SPECTRUM_2 {
        use super::Field;
        pub const CLKV: Field = Field::new(0x3ffffff, 0);
    }
    pub mod CG_SPLL_STATUS {
        use super::Field;
        pub const SPLL_CHG_STATUS: Field = Field::new(0x2, 1);
    }
    pub mod CG_STATIC_SCREEN_PARAMETER {
        use super::Field;
        pub const STATIC_SCREEN_THRESHOLD: Field = Field::new(0xffff, 0);
        pub const STATIC_SCREEN_THRESHOLD_UNIT: Field = Field::new(0xf0000, 16);
    }
    pub mod CG_TACH_CTRL {
        use super::Field;
        pub const EDGE_PER_REV: Field = Field::new(0x7, 0);
        pub const TARGET_PERIOD: Field = Field::new(0xfffffff8, 3);
    }
    pub mod CG_TACH_STATUS {
        use super::Field;
        pub const TACH_PERIOD: Field = Field::new(0xffffffff, 0);
    }
    pub mod CG_THERMAL_CTRL {
        use super::Field;
        pub const CTF_PAD_EN: Field = Field::new(0x4000000, 26);
        pub const CTF_PAD_POLARITY: Field = Field::new(0x2000000, 25);
        pub const DIG_THERM_DPM: Field = Field::new(0x3fc000, 14);
        pub const DPM_EVENT_SRC: Field = Field::new(0x7, 0);
        pub const RESERVED: Field = Field::new(0x1c00000, 22);
        pub const SPARE: Field = Field::new(0x3ff0, 4);
        pub const THERM_INC_CLK: Field = Field::new(0x8, 3);
    }
    pub mod CG_THERMAL_INT {
        use super::Field;
        pub const DIG_THERM_CTF: Field = Field::new(0xff, 0);
        pub const DIG_THERM_INTH: Field = Field::new(0xff00, 8);
        pub const DIG_THERM_INTL: Field = Field::new(0xff0000, 16);
        pub const THERM_INT_MASK: Field = Field::new(0xf000000, 24);
    }
    pub mod CG_THERMAL_INT_CTRL {
        use super::Field;
        pub const DIG_THERM_INTH: Field = Field::new(0xff, 0);
        pub const DIG_THERM_INTL: Field = Field::new(0xff00, 8);
        pub const GNB_TEMP_THRESHOLD: Field = Field::new(0xff0000, 16);
        pub const THERM_GNB_HW_ENA: Field = Field::new(0x10000000, 28);
        pub const THERM_INTH_MASK: Field = Field::new(0x1000000, 24);
        pub const THERM_INTL_MASK: Field = Field::new(0x2000000, 25);
        pub const THERM_TRIGGER_CNB_MASK: Field = Field::new(0x8000000, 27);
        pub const THERM_TRIGGER_MASK: Field = Field::new(0x4000000, 26);
    }
    pub mod CG_THERMAL_INT_ENA {
        use super::Field;
        pub const THERM_INTH_CLR: Field = Field::new(0x8, 3);
        pub const THERM_INTH_SET: Field = Field::new(0x1, 0);
        pub const THERM_INTL_CLR: Field = Field::new(0x10, 4);
        pub const THERM_INTL_SET: Field = Field::new(0x2, 1);
        pub const THERM_TRIGGER_CLR: Field = Field::new(0x20, 5);
        pub const THERM_TRIGGER_SET: Field = Field::new(0x4, 2);
    }
    pub mod CG_THERMAL_INT_STATUS {
        use super::Field;
        pub const THERM_INTH_DETECT: Field = Field::new(0x1, 0);
        pub const THERM_INTL_DETECT: Field = Field::new(0x2, 1);
        pub const THERM_TRIGGER_CNB_DETECT: Field = Field::new(0x8, 3);
        pub const THERM_TRIGGER_DETECT: Field = Field::new(0x4, 2);
    }
    pub mod CG_THERMAL_STATUS {
        use super::Field;
        pub const FDO_PWM_DUTY: Field = Field::new(0x1fe00, 9);
        pub const GEN_STATUS: Field = Field::new(0x3c0000, 18);
        pub const SPARE: Field = Field::new(0x1ff, 0);
        pub const THERM_ALERT: Field = Field::new(0x20000, 17);
    }
    pub mod CG_ULV_PARAMETER {
        use super::Field;
        pub const ULV_THRESHOLD: Field = Field::new(0xffff, 0);
        pub const ULV_THRESHOLD_UNIT: Field = Field::new(0xf0000, 16);
    }
    pub mod CG_VCLK_CNTL {
        use super::Field;
        pub const VCLK_DIR_CNTL_DIVIDER: Field = Field::new(0x1fc00, 10);
        pub const VCLK_DIR_CNTL_EN: Field = Field::new(0x100, 8);
        pub const VCLK_DIR_CNTL_TOG: Field = Field::new(0x200, 9);
        pub const VCLK_DIVIDER: Field = Field::new(0x7f, 0);
    }
    pub mod CG_VCLK_STATUS {
        use super::Field;
        pub const VCLK_DIR_CNTL_DONETOG: Field = Field::new(0x2, 1);
        pub const VCLK_STATUS: Field = Field::new(0x1, 0);
    }
    pub mod CNB_PWRMGT_CNTL {
        use super::Field;
        pub const DPM_ENABLED: Field = Field::new(0x10, 4);
        pub const FORCE_NB_PS1: Field = Field::new(0x8, 3);
        pub const GNB_SLOW: Field = Field::new(0x4, 2);
        pub const GNB_SLOW_MODE: Field = Field::new(0x3, 0);
        pub const SPARE: Field = Field::new(0xffffffe0, 5);
    }
    pub mod CURRENT_PG_STATUS {
        use super::Field;
        pub const UVD_PG_STATUS: Field = Field::new(0x4, 2);
        pub const VCE_PG_STATUS: Field = Field::new(0x2, 1);
    }
    pub mod DPM_TABLE_1 {
        use super::Field;
        pub const GraphicsPIDController_Ki: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_10 {
        use super::Field;
        pub const MemoryPIDController_Ki: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_100 {
        use super::Field;
        pub const GraphicsLevel_0_SpllSpreadSpectrum: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_101 {
        use super::Field;
        pub const GraphicsLevel_0_SpllSpreadSpectrum2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_102 {
        use super::Field;
        pub const GraphicsLevel_0_CcPwrDynRm: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_103 {
        use super::Field;
        pub const GraphicsLevel_0_CcPwrDynRm1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_104 {
        use super::Field;
        pub const GraphicsLevel_0_DisplayWatermark: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_0_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_0_EnabledForThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_0_SclkDid: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_105 {
        use super::Field;
        pub const GraphicsLevel_0_DownHyst: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_0_PowerThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_0_UpHyst: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_0_VoltageDownHyst: Field = Field::new(0xff00, 8);
    }
    pub mod DPM_TABLE_106 {
        use super::Field;
        pub const GraphicsLevel_1_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_1_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_1_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_1_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_107 {
        use super::Field;
        pub const GraphicsLevel_1_SclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_108 {
        use super::Field;
        pub const GraphicsLevel_1_ActivityLevel: Field = Field::new(0xffff, 0);
        pub const GraphicsLevel_1_DeepSleepDivId: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_1_pcieDpmLevel: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_109 {
        use super::Field;
        pub const GraphicsLevel_1_CgSpllFuncCntl3: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_11 {
        use super::Field;
        pub const MemoryPIDController_LFWindupUpperLim: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_110 {
        use super::Field;
        pub const GraphicsLevel_1_CgSpllFuncCntl4: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_111 {
        use super::Field;
        pub const GraphicsLevel_1_SpllSpreadSpectrum: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_112 {
        use super::Field;
        pub const GraphicsLevel_1_SpllSpreadSpectrum2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_113 {
        use super::Field;
        pub const GraphicsLevel_1_CcPwrDynRm: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_114 {
        use super::Field;
        pub const GraphicsLevel_1_CcPwrDynRm1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_115 {
        use super::Field;
        pub const GraphicsLevel_1_DisplayWatermark: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_1_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_1_EnabledForThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_1_SclkDid: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_116 {
        use super::Field;
        pub const GraphicsLevel_1_DownHyst: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_1_PowerThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_1_UpHyst: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_1_VoltageDownHyst: Field = Field::new(0xff00, 8);
    }
    pub mod DPM_TABLE_117 {
        use super::Field;
        pub const GraphicsLevel_2_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_2_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_2_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_2_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_118 {
        use super::Field;
        pub const GraphicsLevel_2_SclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_119 {
        use super::Field;
        pub const GraphicsLevel_2_ActivityLevel: Field = Field::new(0xffff, 0);
        pub const GraphicsLevel_2_DeepSleepDivId: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_2_pcieDpmLevel: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_12 {
        use super::Field;
        pub const MemoryPIDController_LFWindupLowerLim: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_120 {
        use super::Field;
        pub const GraphicsLevel_2_CgSpllFuncCntl3: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_121 {
        use super::Field;
        pub const GraphicsLevel_2_CgSpllFuncCntl4: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_122 {
        use super::Field;
        pub const GraphicsLevel_2_SpllSpreadSpectrum: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_123 {
        use super::Field;
        pub const GraphicsLevel_2_SpllSpreadSpectrum2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_124 {
        use super::Field;
        pub const GraphicsLevel_2_CcPwrDynRm: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_125 {
        use super::Field;
        pub const GraphicsLevel_2_CcPwrDynRm1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_126 {
        use super::Field;
        pub const GraphicsLevel_2_DisplayWatermark: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_2_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_2_EnabledForThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_2_SclkDid: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_127 {
        use super::Field;
        pub const GraphicsLevel_2_DownHyst: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_2_PowerThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_2_UpHyst: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_2_VoltageDownHyst: Field = Field::new(0xff00, 8);
    }
    pub mod DPM_TABLE_128 {
        use super::Field;
        pub const GraphicsLevel_3_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_3_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_3_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_3_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_129 {
        use super::Field;
        pub const GraphicsLevel_3_SclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_13 {
        use super::Field;
        pub const MemoryPIDController_StatePrecision: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_130 {
        use super::Field;
        pub const GraphicsLevel_3_ActivityLevel: Field = Field::new(0xffff, 0);
        pub const GraphicsLevel_3_DeepSleepDivId: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_3_pcieDpmLevel: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_131 {
        use super::Field;
        pub const GraphicsLevel_3_CgSpllFuncCntl3: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_132 {
        use super::Field;
        pub const GraphicsLevel_3_CgSpllFuncCntl4: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_133 {
        use super::Field;
        pub const GraphicsLevel_3_SpllSpreadSpectrum: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_134 {
        use super::Field;
        pub const GraphicsLevel_3_SpllSpreadSpectrum2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_135 {
        use super::Field;
        pub const GraphicsLevel_3_CcPwrDynRm: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_136 {
        use super::Field;
        pub const GraphicsLevel_3_CcPwrDynRm1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_137 {
        use super::Field;
        pub const GraphicsLevel_3_DisplayWatermark: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_3_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_3_EnabledForThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_3_SclkDid: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_138 {
        use super::Field;
        pub const GraphicsLevel_3_DownHyst: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_3_PowerThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_3_UpHyst: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_3_VoltageDownHyst: Field = Field::new(0xff00, 8);
    }
    pub mod DPM_TABLE_139 {
        use super::Field;
        pub const GraphicsLevel_4_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_4_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_4_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_4_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_14 {
        use super::Field;
        pub const MemoryPIDController_LfPrecision: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_140 {
        use super::Field;
        pub const GraphicsLevel_4_SclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_141 {
        use super::Field;
        pub const GraphicsLevel_4_ActivityLevel: Field = Field::new(0xffff, 0);
        pub const GraphicsLevel_4_DeepSleepDivId: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_4_pcieDpmLevel: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_142 {
        use super::Field;
        pub const GraphicsLevel_4_CgSpllFuncCntl3: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_143 {
        use super::Field;
        pub const GraphicsLevel_4_CgSpllFuncCntl4: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_144 {
        use super::Field;
        pub const GraphicsLevel_4_SpllSpreadSpectrum: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_145 {
        use super::Field;
        pub const GraphicsLevel_4_SpllSpreadSpectrum2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_146 {
        use super::Field;
        pub const GraphicsLevel_4_CcPwrDynRm: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_147 {
        use super::Field;
        pub const GraphicsLevel_4_CcPwrDynRm1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_148 {
        use super::Field;
        pub const GraphicsLevel_4_DisplayWatermark: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_4_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_4_EnabledForThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_4_SclkDid: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_149 {
        use super::Field;
        pub const GraphicsLevel_4_DownHyst: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_4_PowerThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_4_UpHyst: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_4_VoltageDownHyst: Field = Field::new(0xff00, 8);
    }
    pub mod DPM_TABLE_15 {
        use super::Field;
        pub const MemoryPIDController_LfOffset: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_150 {
        use super::Field;
        pub const GraphicsLevel_5_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_5_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_5_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_5_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_151 {
        use super::Field;
        pub const GraphicsLevel_5_SclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_152 {
        use super::Field;
        pub const GraphicsLevel_5_ActivityLevel: Field = Field::new(0xffff, 0);
        pub const GraphicsLevel_5_DeepSleepDivId: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_5_pcieDpmLevel: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_153 {
        use super::Field;
        pub const GraphicsLevel_5_CgSpllFuncCntl3: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_154 {
        use super::Field;
        pub const GraphicsLevel_5_CgSpllFuncCntl4: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_155 {
        use super::Field;
        pub const GraphicsLevel_5_SpllSpreadSpectrum: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_156 {
        use super::Field;
        pub const GraphicsLevel_5_SpllSpreadSpectrum2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_157 {
        use super::Field;
        pub const GraphicsLevel_5_CcPwrDynRm: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_158 {
        use super::Field;
        pub const GraphicsLevel_5_CcPwrDynRm1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_159 {
        use super::Field;
        pub const GraphicsLevel_5_DisplayWatermark: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_5_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_5_EnabledForThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_5_SclkDid: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_16 {
        use super::Field;
        pub const MemoryPIDController_MaxState: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_160 {
        use super::Field;
        pub const GraphicsLevel_5_DownHyst: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_5_PowerThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_5_UpHyst: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_5_VoltageDownHyst: Field = Field::new(0xff00, 8);
    }
    pub mod DPM_TABLE_161 {
        use super::Field;
        pub const GraphicsLevel_6_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_6_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_6_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_6_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_162 {
        use super::Field;
        pub const GraphicsLevel_6_SclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_163 {
        use super::Field;
        pub const GraphicsLevel_6_ActivityLevel: Field = Field::new(0xffff, 0);
        pub const GraphicsLevel_6_DeepSleepDivId: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_6_pcieDpmLevel: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_164 {
        use super::Field;
        pub const GraphicsLevel_6_CgSpllFuncCntl3: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_165 {
        use super::Field;
        pub const GraphicsLevel_6_CgSpllFuncCntl4: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_166 {
        use super::Field;
        pub const GraphicsLevel_6_SpllSpreadSpectrum: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_167 {
        use super::Field;
        pub const GraphicsLevel_6_SpllSpreadSpectrum2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_168 {
        use super::Field;
        pub const GraphicsLevel_6_CcPwrDynRm: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_169 {
        use super::Field;
        pub const GraphicsLevel_6_CcPwrDynRm1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_17 {
        use super::Field;
        pub const MemoryPIDController_MaxLfFraction: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_170 {
        use super::Field;
        pub const GraphicsLevel_6_DisplayWatermark: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_6_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_6_EnabledForThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_6_SclkDid: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_171 {
        use super::Field;
        pub const GraphicsLevel_6_DownHyst: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_6_PowerThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_6_UpHyst: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_6_VoltageDownHyst: Field = Field::new(0xff00, 8);
    }
    pub mod DPM_TABLE_172 {
        use super::Field;
        pub const GraphicsLevel_7_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_7_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_7_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_7_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_173 {
        use super::Field;
        pub const GraphicsLevel_7_SclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_174 {
        use super::Field;
        pub const GraphicsLevel_7_ActivityLevel: Field = Field::new(0xffff, 0);
        pub const GraphicsLevel_7_DeepSleepDivId: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_7_pcieDpmLevel: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_175 {
        use super::Field;
        pub const GraphicsLevel_7_CgSpllFuncCntl3: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_176 {
        use super::Field;
        pub const GraphicsLevel_7_CgSpllFuncCntl4: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_177 {
        use super::Field;
        pub const GraphicsLevel_7_SpllSpreadSpectrum: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_178 {
        use super::Field;
        pub const GraphicsLevel_7_SpllSpreadSpectrum2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_179 {
        use super::Field;
        pub const GraphicsLevel_7_CcPwrDynRm: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_18 {
        use super::Field;
        pub const MemoryPIDController_StateShift: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_180 {
        use super::Field;
        pub const GraphicsLevel_7_CcPwrDynRm1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_181 {
        use super::Field;
        pub const GraphicsLevel_7_DisplayWatermark: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_7_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_7_EnabledForThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_7_SclkDid: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_182 {
        use super::Field;
        pub const GraphicsLevel_7_DownHyst: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_7_PowerThrottle: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_7_UpHyst: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_7_VoltageDownHyst: Field = Field::new(0xff00, 8);
    }
    pub mod DPM_TABLE_183 {
        use super::Field;
        pub const MemoryACPILevel_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const MemoryACPILevel_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const MemoryACPILevel_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const MemoryACPILevel_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_184 {
        use super::Field;
        pub const MemoryACPILevel_MinMvdd: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_185 {
        use super::Field;
        pub const MemoryACPILevel_MclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_186 {
        use super::Field;
        pub const MemoryACPILevel_EnabledForActivity: Field = Field::new(0xff, 0);
        pub const MemoryACPILevel_EnabledForThrottle: Field = Field::new(0xff00, 8);
        pub const MemoryACPILevel_FreqRange: Field = Field::new(0xff0000, 16);
        pub const MemoryACPILevel_StutterEnable: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_187 {
        use super::Field;
        pub const MemoryACPILevel_DownHyst: Field = Field::new(0xff0000, 16);
        pub const MemoryACPILevel_UpHyst: Field = Field::new(0xff000000, 24);
        pub const MemoryACPILevel_VoltageDownHyst: Field = Field::new(0xff00, 8);
        pub const MemoryACPILevel_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_188 {
        use super::Field;
        pub const MemoryACPILevel_ActivityLevel: Field = Field::new(0xffff0000, 16);
        pub const MemoryACPILevel_DisplayWatermark: Field = Field::new(0xff00, 8);
        pub const MemoryACPILevel_MclkDivider: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_189 {
        use super::Field;
        pub const MemoryLevel_0_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const MemoryLevel_0_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_0_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const MemoryLevel_0_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_19 {
        use super::Field;
        pub const LinkPIDController_Ki: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_190 {
        use super::Field;
        pub const MemoryLevel_0_MinMvdd: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_191 {
        use super::Field;
        pub const MemoryLevel_0_MclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_192 {
        use super::Field;
        pub const MemoryLevel_0_EnabledForActivity: Field = Field::new(0xff, 0);
        pub const MemoryLevel_0_EnabledForThrottle: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_0_FreqRange: Field = Field::new(0xff0000, 16);
        pub const MemoryLevel_0_StutterEnable: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_193 {
        use super::Field;
        pub const MemoryLevel_0_DownHyst: Field = Field::new(0xff0000, 16);
        pub const MemoryLevel_0_UpHyst: Field = Field::new(0xff000000, 24);
        pub const MemoryLevel_0_VoltageDownHyst: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_0_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_194 {
        use super::Field;
        pub const MemoryLevel_0_ActivityLevel: Field = Field::new(0xffff0000, 16);
        pub const MemoryLevel_0_DisplayWatermark: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_0_MclkDivider: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_195 {
        use super::Field;
        pub const MemoryLevel_1_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const MemoryLevel_1_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_1_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const MemoryLevel_1_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_196 {
        use super::Field;
        pub const MemoryLevel_1_MinMvdd: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_197 {
        use super::Field;
        pub const MemoryLevel_1_MclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_198 {
        use super::Field;
        pub const MemoryLevel_1_EnabledForActivity: Field = Field::new(0xff, 0);
        pub const MemoryLevel_1_EnabledForThrottle: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_1_FreqRange: Field = Field::new(0xff0000, 16);
        pub const MemoryLevel_1_StutterEnable: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_199 {
        use super::Field;
        pub const MemoryLevel_1_DownHyst: Field = Field::new(0xff0000, 16);
        pub const MemoryLevel_1_UpHyst: Field = Field::new(0xff000000, 24);
        pub const MemoryLevel_1_VoltageDownHyst: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_1_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_2 {
        use super::Field;
        pub const GraphicsPIDController_LFWindupUpperLim: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_20 {
        use super::Field;
        pub const LinkPIDController_LFWindupUpperLim: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_200 {
        use super::Field;
        pub const MemoryLevel_1_ActivityLevel: Field = Field::new(0xffff0000, 16);
        pub const MemoryLevel_1_DisplayWatermark: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_1_MclkDivider: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_201 {
        use super::Field;
        pub const MemoryLevel_2_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const MemoryLevel_2_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_2_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const MemoryLevel_2_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_202 {
        use super::Field;
        pub const MemoryLevel_2_MinMvdd: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_203 {
        use super::Field;
        pub const MemoryLevel_2_MclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_204 {
        use super::Field;
        pub const MemoryLevel_2_EnabledForActivity: Field = Field::new(0xff, 0);
        pub const MemoryLevel_2_EnabledForThrottle: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_2_FreqRange: Field = Field::new(0xff0000, 16);
        pub const MemoryLevel_2_StutterEnable: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_205 {
        use super::Field;
        pub const MemoryLevel_2_DownHyst: Field = Field::new(0xff0000, 16);
        pub const MemoryLevel_2_UpHyst: Field = Field::new(0xff000000, 24);
        pub const MemoryLevel_2_VoltageDownHyst: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_2_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_206 {
        use super::Field;
        pub const MemoryLevel_2_ActivityLevel: Field = Field::new(0xffff0000, 16);
        pub const MemoryLevel_2_DisplayWatermark: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_2_MclkDivider: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_207 {
        use super::Field;
        pub const MemoryLevel_3_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const MemoryLevel_3_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_3_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const MemoryLevel_3_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_208 {
        use super::Field;
        pub const MemoryLevel_3_MinMvdd: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_209 {
        use super::Field;
        pub const MemoryLevel_3_MclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_21 {
        use super::Field;
        pub const LinkPIDController_LFWindupLowerLim: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_210 {
        use super::Field;
        pub const MemoryLevel_3_EnabledForActivity: Field = Field::new(0xff, 0);
        pub const MemoryLevel_3_EnabledForThrottle: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_3_FreqRange: Field = Field::new(0xff0000, 16);
        pub const MemoryLevel_3_StutterEnable: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_211 {
        use super::Field;
        pub const MemoryLevel_3_DownHyst: Field = Field::new(0xff0000, 16);
        pub const MemoryLevel_3_UpHyst: Field = Field::new(0xff000000, 24);
        pub const MemoryLevel_3_VoltageDownHyst: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_3_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_212 {
        use super::Field;
        pub const MemoryLevel_3_ActivityLevel: Field = Field::new(0xffff0000, 16);
        pub const MemoryLevel_3_DisplayWatermark: Field = Field::new(0xff00, 8);
        pub const MemoryLevel_3_MclkDivider: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_213 {
        use super::Field;
        pub const LinkLevel_0_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const LinkLevel_0_PcieGenSpeed: Field = Field::new(0xff000000, 24);
        pub const LinkLevel_0_PcieLaneCount: Field = Field::new(0xff0000, 16);
        pub const LinkLevel_0_SPC: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_214 {
        use super::Field;
        pub const LinkLevel_0_DownThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_215 {
        use super::Field;
        pub const LinkLevel_0_UpThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_216 {
        use super::Field;
        pub const LinkLevel_0_Reserved: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_217 {
        use super::Field;
        pub const LinkLevel_1_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const LinkLevel_1_PcieGenSpeed: Field = Field::new(0xff000000, 24);
        pub const LinkLevel_1_PcieLaneCount: Field = Field::new(0xff0000, 16);
        pub const LinkLevel_1_SPC: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_218 {
        use super::Field;
        pub const LinkLevel_1_DownThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_219 {
        use super::Field;
        pub const LinkLevel_1_UpThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_22 {
        use super::Field;
        pub const LinkPIDController_StatePrecision: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_220 {
        use super::Field;
        pub const LinkLevel_1_Reserved: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_221 {
        use super::Field;
        pub const LinkLevel_2_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const LinkLevel_2_PcieGenSpeed: Field = Field::new(0xff000000, 24);
        pub const LinkLevel_2_PcieLaneCount: Field = Field::new(0xff0000, 16);
        pub const LinkLevel_2_SPC: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_222 {
        use super::Field;
        pub const LinkLevel_2_DownThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_223 {
        use super::Field;
        pub const LinkLevel_2_UpThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_224 {
        use super::Field;
        pub const LinkLevel_2_Reserved: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_225 {
        use super::Field;
        pub const LinkLevel_3_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const LinkLevel_3_PcieGenSpeed: Field = Field::new(0xff000000, 24);
        pub const LinkLevel_3_PcieLaneCount: Field = Field::new(0xff0000, 16);
        pub const LinkLevel_3_SPC: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_226 {
        use super::Field;
        pub const LinkLevel_3_DownThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_227 {
        use super::Field;
        pub const LinkLevel_3_UpThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_228 {
        use super::Field;
        pub const LinkLevel_3_Reserved: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_229 {
        use super::Field;
        pub const LinkLevel_4_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const LinkLevel_4_PcieGenSpeed: Field = Field::new(0xff000000, 24);
        pub const LinkLevel_4_PcieLaneCount: Field = Field::new(0xff0000, 16);
        pub const LinkLevel_4_SPC: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_23 {
        use super::Field;
        pub const LinkPIDController_LfPrecision: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_230 {
        use super::Field;
        pub const LinkLevel_4_DownThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_231 {
        use super::Field;
        pub const LinkLevel_4_UpThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_232 {
        use super::Field;
        pub const LinkLevel_4_Reserved: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_233 {
        use super::Field;
        pub const LinkLevel_5_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const LinkLevel_5_PcieGenSpeed: Field = Field::new(0xff000000, 24);
        pub const LinkLevel_5_PcieLaneCount: Field = Field::new(0xff0000, 16);
        pub const LinkLevel_5_SPC: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_234 {
        use super::Field;
        pub const LinkLevel_5_DownThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_235 {
        use super::Field;
        pub const LinkLevel_5_UpThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_236 {
        use super::Field;
        pub const LinkLevel_5_Reserved: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_237 {
        use super::Field;
        pub const LinkLevel_6_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const LinkLevel_6_PcieGenSpeed: Field = Field::new(0xff000000, 24);
        pub const LinkLevel_6_PcieLaneCount: Field = Field::new(0xff0000, 16);
        pub const LinkLevel_6_SPC: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_238 {
        use super::Field;
        pub const LinkLevel_6_DownThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_239 {
        use super::Field;
        pub const LinkLevel_6_UpThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_24 {
        use super::Field;
        pub const LinkPIDController_LfOffset: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_240 {
        use super::Field;
        pub const LinkLevel_6_Reserved: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_241 {
        use super::Field;
        pub const LinkLevel_7_EnabledForActivity: Field = Field::new(0xff00, 8);
        pub const LinkLevel_7_PcieGenSpeed: Field = Field::new(0xff000000, 24);
        pub const LinkLevel_7_PcieLaneCount: Field = Field::new(0xff0000, 16);
        pub const LinkLevel_7_SPC: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_242 {
        use super::Field;
        pub const LinkLevel_7_DownThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_243 {
        use super::Field;
        pub const LinkLevel_7_UpThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_244 {
        use super::Field;
        pub const LinkLevel_7_Reserved: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_245 {
        use super::Field;
        pub const ACPILevel_Flags: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_246 {
        use super::Field;
        pub const ACPILevel_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const ACPILevel_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const ACPILevel_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const ACPILevel_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_247 {
        use super::Field;
        pub const ACPILevel_SclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_248 {
        use super::Field;
        pub const ACPILevel_DeepSleepDivId: Field = Field::new(0xff00, 8);
        pub const ACPILevel_DisplayWatermark: Field = Field::new(0xff0000, 16);
        pub const ACPILevel_SclkDid: Field = Field::new(0xff000000, 24);
        pub const ACPILevel_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_249 {
        use super::Field;
        pub const ACPILevel_CgSpllFuncCntl: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_25 {
        use super::Field;
        pub const LinkPIDController_MaxState: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_250 {
        use super::Field;
        pub const ACPILevel_CgSpllFuncCntl2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_251 {
        use super::Field;
        pub const ACPILevel_CgSpllFuncCntl3: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_252 {
        use super::Field;
        pub const ACPILevel_CgSpllFuncCntl4: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_253 {
        use super::Field;
        pub const ACPILevel_SpllSpreadSpectrum: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_254 {
        use super::Field;
        pub const ACPILevel_SpllSpreadSpectrum2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_255 {
        use super::Field;
        pub const ACPILevel_CcPwrDynRm: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_256 {
        use super::Field;
        pub const ACPILevel_CcPwrDynRm1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_257 {
        use super::Field;
        pub const UvdLevel_0_VclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_258 {
        use super::Field;
        pub const UvdLevel_0_DclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_259 {
        use super::Field;
        pub const UvdLevel_0_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const UvdLevel_0_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const UvdLevel_0_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_0_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_26 {
        use super::Field;
        pub const LinkPIDController_MaxLfFraction: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_260 {
        use super::Field;
        pub const UvdLevel_0_DclkDivider: Field = Field::new(0xff0000, 16);
        pub const UvdLevel_0_VclkDivider: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_0_padding_0: Field = Field::new(0xff00, 8);
        pub const UvdLevel_0_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_261 {
        use super::Field;
        pub const UvdLevel_1_VclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_262 {
        use super::Field;
        pub const UvdLevel_1_DclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_263 {
        use super::Field;
        pub const UvdLevel_1_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const UvdLevel_1_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const UvdLevel_1_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_1_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_264 {
        use super::Field;
        pub const UvdLevel_1_DclkDivider: Field = Field::new(0xff0000, 16);
        pub const UvdLevel_1_VclkDivider: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_1_padding_0: Field = Field::new(0xff00, 8);
        pub const UvdLevel_1_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_265 {
        use super::Field;
        pub const UvdLevel_2_VclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_266 {
        use super::Field;
        pub const UvdLevel_2_DclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_267 {
        use super::Field;
        pub const UvdLevel_2_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const UvdLevel_2_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const UvdLevel_2_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_2_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_268 {
        use super::Field;
        pub const UvdLevel_2_DclkDivider: Field = Field::new(0xff0000, 16);
        pub const UvdLevel_2_VclkDivider: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_2_padding_0: Field = Field::new(0xff00, 8);
        pub const UvdLevel_2_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_269 {
        use super::Field;
        pub const UvdLevel_3_VclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_27 {
        use super::Field;
        pub const LinkPIDController_StateShift: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_270 {
        use super::Field;
        pub const UvdLevel_3_DclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_271 {
        use super::Field;
        pub const UvdLevel_3_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const UvdLevel_3_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const UvdLevel_3_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_3_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_272 {
        use super::Field;
        pub const UvdLevel_3_DclkDivider: Field = Field::new(0xff0000, 16);
        pub const UvdLevel_3_VclkDivider: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_3_padding_0: Field = Field::new(0xff00, 8);
        pub const UvdLevel_3_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_273 {
        use super::Field;
        pub const UvdLevel_4_VclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_274 {
        use super::Field;
        pub const UvdLevel_4_DclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_275 {
        use super::Field;
        pub const UvdLevel_4_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const UvdLevel_4_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const UvdLevel_4_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_4_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_276 {
        use super::Field;
        pub const UvdLevel_4_DclkDivider: Field = Field::new(0xff0000, 16);
        pub const UvdLevel_4_VclkDivider: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_4_padding_0: Field = Field::new(0xff00, 8);
        pub const UvdLevel_4_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_277 {
        use super::Field;
        pub const UvdLevel_5_VclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_278 {
        use super::Field;
        pub const UvdLevel_5_DclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_279 {
        use super::Field;
        pub const UvdLevel_5_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const UvdLevel_5_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const UvdLevel_5_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_5_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_28 {
        use super::Field;
        pub const SystemFlags: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_280 {
        use super::Field;
        pub const UvdLevel_5_DclkDivider: Field = Field::new(0xff0000, 16);
        pub const UvdLevel_5_VclkDivider: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_5_padding_0: Field = Field::new(0xff00, 8);
        pub const UvdLevel_5_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_281 {
        use super::Field;
        pub const UvdLevel_6_VclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_282 {
        use super::Field;
        pub const UvdLevel_6_DclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_283 {
        use super::Field;
        pub const UvdLevel_6_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const UvdLevel_6_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const UvdLevel_6_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_6_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_284 {
        use super::Field;
        pub const UvdLevel_6_DclkDivider: Field = Field::new(0xff0000, 16);
        pub const UvdLevel_6_VclkDivider: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_6_padding_0: Field = Field::new(0xff00, 8);
        pub const UvdLevel_6_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_285 {
        use super::Field;
        pub const UvdLevel_7_VclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_286 {
        use super::Field;
        pub const UvdLevel_7_DclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_287 {
        use super::Field;
        pub const UvdLevel_7_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const UvdLevel_7_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const UvdLevel_7_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_7_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_288 {
        use super::Field;
        pub const UvdLevel_7_DclkDivider: Field = Field::new(0xff0000, 16);
        pub const UvdLevel_7_VclkDivider: Field = Field::new(0xff000000, 24);
        pub const UvdLevel_7_padding_0: Field = Field::new(0xff00, 8);
        pub const UvdLevel_7_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_289 {
        use super::Field;
        pub const VceLevel_0_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_29 {
        use super::Field;
        pub const VRConfig: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_290 {
        use super::Field;
        pub const VceLevel_0_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const VceLevel_0_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const VceLevel_0_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const VceLevel_0_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_291 {
        use super::Field;
        pub const VceLevel_0_Divider: Field = Field::new(0xff000000, 24);
        pub const VceLevel_0_padding_0: Field = Field::new(0xff0000, 16);
        pub const VceLevel_0_padding_1: Field = Field::new(0xff00, 8);
        pub const VceLevel_0_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_292 {
        use super::Field;
        pub const VceLevel_1_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_293 {
        use super::Field;
        pub const VceLevel_1_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const VceLevel_1_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const VceLevel_1_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const VceLevel_1_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_294 {
        use super::Field;
        pub const VceLevel_1_Divider: Field = Field::new(0xff000000, 24);
        pub const VceLevel_1_padding_0: Field = Field::new(0xff0000, 16);
        pub const VceLevel_1_padding_1: Field = Field::new(0xff00, 8);
        pub const VceLevel_1_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_295 {
        use super::Field;
        pub const VceLevel_2_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_296 {
        use super::Field;
        pub const VceLevel_2_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const VceLevel_2_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const VceLevel_2_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const VceLevel_2_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_297 {
        use super::Field;
        pub const VceLevel_2_Divider: Field = Field::new(0xff000000, 24);
        pub const VceLevel_2_padding_0: Field = Field::new(0xff0000, 16);
        pub const VceLevel_2_padding_1: Field = Field::new(0xff00, 8);
        pub const VceLevel_2_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_298 {
        use super::Field;
        pub const VceLevel_3_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_299 {
        use super::Field;
        pub const VceLevel_3_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const VceLevel_3_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const VceLevel_3_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const VceLevel_3_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_3 {
        use super::Field;
        pub const GraphicsPIDController_LFWindupLowerLim: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_30 {
        use super::Field;
        pub const SmioMask1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_300 {
        use super::Field;
        pub const VceLevel_3_Divider: Field = Field::new(0xff000000, 24);
        pub const VceLevel_3_padding_0: Field = Field::new(0xff0000, 16);
        pub const VceLevel_3_padding_1: Field = Field::new(0xff00, 8);
        pub const VceLevel_3_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_301 {
        use super::Field;
        pub const VceLevel_4_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_302 {
        use super::Field;
        pub const VceLevel_4_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const VceLevel_4_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const VceLevel_4_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const VceLevel_4_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_303 {
        use super::Field;
        pub const VceLevel_4_Divider: Field = Field::new(0xff000000, 24);
        pub const VceLevel_4_padding_0: Field = Field::new(0xff0000, 16);
        pub const VceLevel_4_padding_1: Field = Field::new(0xff00, 8);
        pub const VceLevel_4_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_304 {
        use super::Field;
        pub const VceLevel_5_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_305 {
        use super::Field;
        pub const VceLevel_5_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const VceLevel_5_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const VceLevel_5_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const VceLevel_5_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_306 {
        use super::Field;
        pub const VceLevel_5_Divider: Field = Field::new(0xff000000, 24);
        pub const VceLevel_5_padding_0: Field = Field::new(0xff0000, 16);
        pub const VceLevel_5_padding_1: Field = Field::new(0xff00, 8);
        pub const VceLevel_5_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_307 {
        use super::Field;
        pub const VceLevel_6_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_308 {
        use super::Field;
        pub const VceLevel_6_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const VceLevel_6_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const VceLevel_6_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const VceLevel_6_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_309 {
        use super::Field;
        pub const VceLevel_6_Divider: Field = Field::new(0xff000000, 24);
        pub const VceLevel_6_padding_0: Field = Field::new(0xff0000, 16);
        pub const VceLevel_6_padding_1: Field = Field::new(0xff00, 8);
        pub const VceLevel_6_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_31 {
        use super::Field;
        pub const SmioMask2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_310 {
        use super::Field;
        pub const VceLevel_7_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_311 {
        use super::Field;
        pub const VceLevel_7_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const VceLevel_7_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const VceLevel_7_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const VceLevel_7_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_312 {
        use super::Field;
        pub const VceLevel_7_Divider: Field = Field::new(0xff000000, 24);
        pub const VceLevel_7_padding_0: Field = Field::new(0xff0000, 16);
        pub const VceLevel_7_padding_1: Field = Field::new(0xff00, 8);
        pub const VceLevel_7_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_313 {
        use super::Field;
        pub const AcpLevel_0_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_314 {
        use super::Field;
        pub const AcpLevel_0_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const AcpLevel_0_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const AcpLevel_0_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_0_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_315 {
        use super::Field;
        pub const AcpLevel_0_Divider: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_0_padding_0: Field = Field::new(0xff0000, 16);
        pub const AcpLevel_0_padding_1: Field = Field::new(0xff00, 8);
        pub const AcpLevel_0_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_316 {
        use super::Field;
        pub const AcpLevel_1_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_317 {
        use super::Field;
        pub const AcpLevel_1_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const AcpLevel_1_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const AcpLevel_1_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_1_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_318 {
        use super::Field;
        pub const AcpLevel_1_Divider: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_1_padding_0: Field = Field::new(0xff0000, 16);
        pub const AcpLevel_1_padding_1: Field = Field::new(0xff00, 8);
        pub const AcpLevel_1_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_319 {
        use super::Field;
        pub const AcpLevel_2_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_32 {
        use super::Field;
        pub const SmioTable1_Pattern_0_Smio: Field = Field::new(0xff00, 8);
        pub const SmioTable1_Pattern_0_Voltage: Field = Field::new(0xffff0000, 16);
        pub const SmioTable1_Pattern_0_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_320 {
        use super::Field;
        pub const AcpLevel_2_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const AcpLevel_2_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const AcpLevel_2_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_2_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_321 {
        use super::Field;
        pub const AcpLevel_2_Divider: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_2_padding_0: Field = Field::new(0xff0000, 16);
        pub const AcpLevel_2_padding_1: Field = Field::new(0xff00, 8);
        pub const AcpLevel_2_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_322 {
        use super::Field;
        pub const AcpLevel_3_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_323 {
        use super::Field;
        pub const AcpLevel_3_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const AcpLevel_3_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const AcpLevel_3_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_3_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_324 {
        use super::Field;
        pub const AcpLevel_3_Divider: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_3_padding_0: Field = Field::new(0xff0000, 16);
        pub const AcpLevel_3_padding_1: Field = Field::new(0xff00, 8);
        pub const AcpLevel_3_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_325 {
        use super::Field;
        pub const AcpLevel_4_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_326 {
        use super::Field;
        pub const AcpLevel_4_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const AcpLevel_4_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const AcpLevel_4_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_4_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_327 {
        use super::Field;
        pub const AcpLevel_4_Divider: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_4_padding_0: Field = Field::new(0xff0000, 16);
        pub const AcpLevel_4_padding_1: Field = Field::new(0xff00, 8);
        pub const AcpLevel_4_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_328 {
        use super::Field;
        pub const AcpLevel_5_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_329 {
        use super::Field;
        pub const AcpLevel_5_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const AcpLevel_5_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const AcpLevel_5_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_5_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_33 {
        use super::Field;
        pub const SmioTable1_Pattern_1_Smio: Field = Field::new(0xff00, 8);
        pub const SmioTable1_Pattern_1_Voltage: Field = Field::new(0xffff0000, 16);
        pub const SmioTable1_Pattern_1_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_330 {
        use super::Field;
        pub const AcpLevel_5_Divider: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_5_padding_0: Field = Field::new(0xff0000, 16);
        pub const AcpLevel_5_padding_1: Field = Field::new(0xff00, 8);
        pub const AcpLevel_5_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_331 {
        use super::Field;
        pub const AcpLevel_6_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_332 {
        use super::Field;
        pub const AcpLevel_6_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const AcpLevel_6_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const AcpLevel_6_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_6_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_333 {
        use super::Field;
        pub const AcpLevel_6_Divider: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_6_padding_0: Field = Field::new(0xff0000, 16);
        pub const AcpLevel_6_padding_1: Field = Field::new(0xff00, 8);
        pub const AcpLevel_6_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_334 {
        use super::Field;
        pub const AcpLevel_7_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_335 {
        use super::Field;
        pub const AcpLevel_7_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const AcpLevel_7_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const AcpLevel_7_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_7_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_336 {
        use super::Field;
        pub const AcpLevel_7_Divider: Field = Field::new(0xff000000, 24);
        pub const AcpLevel_7_padding_0: Field = Field::new(0xff0000, 16);
        pub const AcpLevel_7_padding_1: Field = Field::new(0xff00, 8);
        pub const AcpLevel_7_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_337 {
        use super::Field;
        pub const SamuLevel_0_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_338 {
        use super::Field;
        pub const SamuLevel_0_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const SamuLevel_0_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const SamuLevel_0_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_0_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_339 {
        use super::Field;
        pub const SamuLevel_0_Divider: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_0_padding_0: Field = Field::new(0xff0000, 16);
        pub const SamuLevel_0_padding_1: Field = Field::new(0xff00, 8);
        pub const SamuLevel_0_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_34 {
        use super::Field;
        pub const SmioTable1_Pattern_2_Smio: Field = Field::new(0xff00, 8);
        pub const SmioTable1_Pattern_2_Voltage: Field = Field::new(0xffff0000, 16);
        pub const SmioTable1_Pattern_2_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_340 {
        use super::Field;
        pub const SamuLevel_1_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_341 {
        use super::Field;
        pub const SamuLevel_1_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const SamuLevel_1_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const SamuLevel_1_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_1_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_342 {
        use super::Field;
        pub const SamuLevel_1_Divider: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_1_padding_0: Field = Field::new(0xff0000, 16);
        pub const SamuLevel_1_padding_1: Field = Field::new(0xff00, 8);
        pub const SamuLevel_1_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_343 {
        use super::Field;
        pub const SamuLevel_2_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_344 {
        use super::Field;
        pub const SamuLevel_2_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const SamuLevel_2_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const SamuLevel_2_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_2_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_345 {
        use super::Field;
        pub const SamuLevel_2_Divider: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_2_padding_0: Field = Field::new(0xff0000, 16);
        pub const SamuLevel_2_padding_1: Field = Field::new(0xff00, 8);
        pub const SamuLevel_2_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_346 {
        use super::Field;
        pub const SamuLevel_3_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_347 {
        use super::Field;
        pub const SamuLevel_3_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const SamuLevel_3_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const SamuLevel_3_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_3_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_348 {
        use super::Field;
        pub const SamuLevel_3_Divider: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_3_padding_0: Field = Field::new(0xff0000, 16);
        pub const SamuLevel_3_padding_1: Field = Field::new(0xff00, 8);
        pub const SamuLevel_3_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_349 {
        use super::Field;
        pub const SamuLevel_4_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_35 {
        use super::Field;
        pub const SmioTable1_Pattern_3_Smio: Field = Field::new(0xff00, 8);
        pub const SmioTable1_Pattern_3_Voltage: Field = Field::new(0xffff0000, 16);
        pub const SmioTable1_Pattern_3_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_350 {
        use super::Field;
        pub const SamuLevel_4_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const SamuLevel_4_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const SamuLevel_4_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_4_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_351 {
        use super::Field;
        pub const SamuLevel_4_Divider: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_4_padding_0: Field = Field::new(0xff0000, 16);
        pub const SamuLevel_4_padding_1: Field = Field::new(0xff00, 8);
        pub const SamuLevel_4_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_352 {
        use super::Field;
        pub const SamuLevel_5_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_353 {
        use super::Field;
        pub const SamuLevel_5_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const SamuLevel_5_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const SamuLevel_5_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_5_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_354 {
        use super::Field;
        pub const SamuLevel_5_Divider: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_5_padding_0: Field = Field::new(0xff0000, 16);
        pub const SamuLevel_5_padding_1: Field = Field::new(0xff00, 8);
        pub const SamuLevel_5_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_355 {
        use super::Field;
        pub const SamuLevel_6_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_356 {
        use super::Field;
        pub const SamuLevel_6_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const SamuLevel_6_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const SamuLevel_6_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_6_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_357 {
        use super::Field;
        pub const SamuLevel_6_Divider: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_6_padding_0: Field = Field::new(0xff0000, 16);
        pub const SamuLevel_6_padding_1: Field = Field::new(0xff00, 8);
        pub const SamuLevel_6_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_358 {
        use super::Field;
        pub const SamuLevel_7_Frequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_359 {
        use super::Field;
        pub const SamuLevel_7_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const SamuLevel_7_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const SamuLevel_7_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_7_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_36 {
        use super::Field;
        pub const SmioTable2_Pattern_0_Smio: Field = Field::new(0xff00, 8);
        pub const SmioTable2_Pattern_0_Voltage: Field = Field::new(0xffff0000, 16);
        pub const SmioTable2_Pattern_0_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_360 {
        use super::Field;
        pub const SamuLevel_7_Divider: Field = Field::new(0xff000000, 24);
        pub const SamuLevel_7_padding_0: Field = Field::new(0xff0000, 16);
        pub const SamuLevel_7_padding_1: Field = Field::new(0xff00, 8);
        pub const SamuLevel_7_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_361 {
        use super::Field;
        pub const Ulv_CcPwrDynRm: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_362 {
        use super::Field;
        pub const Ulv_CcPwrDynRm1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_363 {
        use super::Field;
        pub const Ulv_VddcOffset: Field = Field::new(0xffff0000, 16);
        pub const Ulv_VddcOffsetVid: Field = Field::new(0xff00, 8);
        pub const Ulv_VddcPhase: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_364 {
        use super::Field;
        pub const Ulv_Reserved: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_365 {
        use super::Field;
        pub const SclkStepSize: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_366 {
        use super::Field;
        pub const Smio_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_367 {
        use super::Field;
        pub const Smio_1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_368 {
        use super::Field;
        pub const Smio_2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_369 {
        use super::Field;
        pub const Smio_3: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_37 {
        use super::Field;
        pub const SmioTable2_Pattern_1_Smio: Field = Field::new(0xff00, 8);
        pub const SmioTable2_Pattern_1_Voltage: Field = Field::new(0xffff0000, 16);
        pub const SmioTable2_Pattern_1_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_370 {
        use super::Field;
        pub const Smio_4: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_371 {
        use super::Field;
        pub const Smio_5: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_372 {
        use super::Field;
        pub const Smio_6: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_373 {
        use super::Field;
        pub const Smio_7: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_374 {
        use super::Field;
        pub const Smio_8: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_375 {
        use super::Field;
        pub const Smio_9: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_376 {
        use super::Field;
        pub const Smio_10: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_377 {
        use super::Field;
        pub const Smio_11: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_378 {
        use super::Field;
        pub const Smio_12: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_379 {
        use super::Field;
        pub const Smio_13: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_38 {
        use super::Field;
        pub const SmioTable2_Pattern_2_Smio: Field = Field::new(0xff00, 8);
        pub const SmioTable2_Pattern_2_Voltage: Field = Field::new(0xffff0000, 16);
        pub const SmioTable2_Pattern_2_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_380 {
        use super::Field;
        pub const Smio_14: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_381 {
        use super::Field;
        pub const Smio_15: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_382 {
        use super::Field;
        pub const Smio_16: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_383 {
        use super::Field;
        pub const Smio_17: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_384 {
        use super::Field;
        pub const Smio_18: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_385 {
        use super::Field;
        pub const Smio_19: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_386 {
        use super::Field;
        pub const Smio_20: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_387 {
        use super::Field;
        pub const Smio_21: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_388 {
        use super::Field;
        pub const Smio_22: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_389 {
        use super::Field;
        pub const Smio_23: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_39 {
        use super::Field;
        pub const SmioTable2_Pattern_3_Smio: Field = Field::new(0xff00, 8);
        pub const SmioTable2_Pattern_3_Voltage: Field = Field::new(0xffff0000, 16);
        pub const SmioTable2_Pattern_3_padding: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_390 {
        use super::Field;
        pub const Smio_24: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_391 {
        use super::Field;
        pub const Smio_25: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_392 {
        use super::Field;
        pub const Smio_26: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_393 {
        use super::Field;
        pub const Smio_27: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_394 {
        use super::Field;
        pub const Smio_28: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_395 {
        use super::Field;
        pub const Smio_29: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_396 {
        use super::Field;
        pub const Smio_30: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_397 {
        use super::Field;
        pub const Smio_31: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_398 {
        use super::Field;
        pub const AcpBootLevel: Field = Field::new(0xff00, 8);
        pub const SamuBootLevel: Field = Field::new(0xff, 0);
        pub const UvdBootLevel: Field = Field::new(0xff000000, 24);
        pub const VceBootLevel: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_399 {
        use super::Field;
        pub const GraphicsBootLevel: Field = Field::new(0xff000000, 24);
        pub const GraphicsInterval: Field = Field::new(0xff, 0);
        pub const GraphicsThermThrottleEnable: Field = Field::new(0xff00, 8);
        pub const GraphicsVoltageChangeEnable: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_4 {
        use super::Field;
        pub const GraphicsPIDController_StatePrecision: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_40 {
        use super::Field;
        pub const VddcLevelCount: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_400 {
        use super::Field;
        pub const TemperatureLimitHigh: Field = Field::new(0xffff, 0);
        pub const ThermalInterval: Field = Field::new(0xff0000, 16);
        pub const VoltageInterval: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_401 {
        use super::Field;
        pub const MemoryBootLevel: Field = Field::new(0xff00, 8);
        pub const MemoryVoltageChangeEnable: Field = Field::new(0xff, 0);
        pub const TemperatureLimitLow: Field = Field::new(0xffff0000, 16);
    }
    pub mod DPM_TABLE_402 {
        use super::Field;
        pub const BootMVdd: Field = Field::new(0xffff0000, 16);
        pub const MemoryInterval: Field = Field::new(0xff00, 8);
        pub const MemoryThermThrottleEnable: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_403 {
        use super::Field;
        pub const PhaseResponseTime: Field = Field::new(0xffff, 0);
        pub const VoltageResponseTime: Field = Field::new(0xffff0000, 16);
    }
    pub mod DPM_TABLE_404 {
        use super::Field;
        pub const DTEInterval: Field = Field::new(0xff00, 8);
        pub const DTEMode: Field = Field::new(0xff, 0);
        pub const PCIeBootLinkLevel: Field = Field::new(0xff000000, 24);
        pub const PCIeGenInterval: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_405 {
        use super::Field;
        pub const AcDcGpio: Field = Field::new(0xff00, 8);
        pub const SVI2Enable: Field = Field::new(0xff000000, 24);
        pub const ThermGpio: Field = Field::new(0xff, 0);
        pub const VRHotGpio: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_406 {
        use super::Field;
        pub const PPM_PkgPwrLimit: Field = Field::new(0xffff0000, 16);
        pub const PPM_TemperatureLimit: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_407 {
        use super::Field;
        pub const DefaultTdp: Field = Field::new(0xffff0000, 16);
        pub const TargetTdp: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_408 {
        use super::Field;
        pub const FpsHighThreshold: Field = Field::new(0xffff0000, 16);
        pub const FpsLowThreshold: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_409 {
        use super::Field;
        pub const BAPMTI_R_0_0_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_R_0_1_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_41 {
        use super::Field;
        pub const VddciLevelCount: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_410 {
        use super::Field;
        pub const BAPMTI_R_0_2_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_R_1_0_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_411 {
        use super::Field;
        pub const BAPMTI_R_1_1_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_R_1_2_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_412 {
        use super::Field;
        pub const BAPMTI_R_2_0_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_R_2_1_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_413 {
        use super::Field;
        pub const BAPMTI_R_2_2_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_R_3_0_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_414 {
        use super::Field;
        pub const BAPMTI_R_3_1_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_R_3_2_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_415 {
        use super::Field;
        pub const BAPMTI_R_4_0_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_R_4_1_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_416 {
        use super::Field;
        pub const BAPMTI_RC_0_0_0: Field = Field::new(0xffff, 0);
        pub const BAPMTI_R_4_2_0: Field = Field::new(0xffff0000, 16);
    }
    pub mod DPM_TABLE_417 {
        use super::Field;
        pub const BAPMTI_RC_0_1_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_RC_0_2_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_418 {
        use super::Field;
        pub const BAPMTI_RC_1_0_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_RC_1_1_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_419 {
        use super::Field;
        pub const BAPMTI_RC_1_2_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_RC_2_0_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_42 {
        use super::Field;
        pub const VddGfxLevelCount: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_420 {
        use super::Field;
        pub const BAPMTI_RC_2_1_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_RC_2_2_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_421 {
        use super::Field;
        pub const BAPMTI_RC_3_0_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_RC_3_1_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_422 {
        use super::Field;
        pub const BAPMTI_RC_3_2_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_RC_4_0_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_423 {
        use super::Field;
        pub const BAPMTI_RC_4_1_0: Field = Field::new(0xffff0000, 16);
        pub const BAPMTI_RC_4_2_0: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_424 {
        use super::Field;
        pub const DTEAmbientTempBase: Field = Field::new(0xff000000, 24);
        pub const DTETjOffset: Field = Field::new(0xff0000, 16);
        pub const GpuTjHyst: Field = Field::new(0xff, 0);
        pub const GpuTjMax: Field = Field::new(0xff00, 8);
    }
    pub mod DPM_TABLE_425 {
        use super::Field;
        pub const BootVoltage_Phases: Field = Field::new(0xff, 0);
        pub const BootVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const BootVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const BootVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_426 {
        use super::Field;
        pub const BAPM_TEMP_GRADIENT: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_427 {
        use super::Field;
        pub const LowSclkInterruptThreshold: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_428 {
        use super::Field;
        pub const VddGfxReChkWait: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_429 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_maxVID: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_minVID: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_padding_0: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_43 {
        use super::Field;
        pub const MvddLevelCount: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_430 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_setting_0: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_setting_1: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_setting_2: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_setting_3: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_431 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_setting_4: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_setting_5: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_setting_6: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_0_setting_7: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_432 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_maxVID: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_minVID: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_padding_0: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_433 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_setting_0: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_setting_1: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_setting_2: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_setting_3: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_434 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_setting_4: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_setting_5: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_setting_6: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_1_setting_7: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_435 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_maxVID: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_minVID: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_padding_0: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_436 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_setting_0: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_setting_1: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_setting_2: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_setting_3: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_437 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_setting_4: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_setting_5: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_setting_6: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_2_setting_7: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_438 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_maxVID: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_minVID: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_padding_0: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_padding_1: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_439 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_setting_0: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_setting_1: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_setting_2: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_setting_3: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_44 {
        use super::Field;
        pub const VddcTable_0: Field = Field::new(0xffff0000, 16);
        pub const VddcTable_1: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_440 {
        use super::Field;
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_setting_4: Field = Field::new(0xff000000, 24);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_setting_5: Field = Field::new(0xff0000, 16);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_setting_6: Field = Field::new(0xff00, 8);
        pub const ClockStretcherDataTable_ClockStretcherDataTableEntry_3_setting_7: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_45 {
        use super::Field;
        pub const VddcTable_2: Field = Field::new(0xffff0000, 16);
        pub const VddcTable_3: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_46 {
        use super::Field;
        pub const VddcTable_4: Field = Field::new(0xffff0000, 16);
        pub const VddcTable_5: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_47 {
        use super::Field;
        pub const VddcTable_6: Field = Field::new(0xffff0000, 16);
        pub const VddcTable_7: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_48 {
        use super::Field;
        pub const VddcTable_8: Field = Field::new(0xffff0000, 16);
        pub const VddcTable_9: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_49 {
        use super::Field;
        pub const VddcTable_10: Field = Field::new(0xffff0000, 16);
        pub const VddcTable_11: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_5 {
        use super::Field;
        pub const GraphicsPIDController_LfPrecision: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_50 {
        use super::Field;
        pub const VddcTable_12: Field = Field::new(0xffff0000, 16);
        pub const VddcTable_13: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_51 {
        use super::Field;
        pub const VddcTable_14: Field = Field::new(0xffff0000, 16);
        pub const VddcTable_15: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_52 {
        use super::Field;
        pub const VddGfxTable_0: Field = Field::new(0xffff0000, 16);
        pub const VddGfxTable_1: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_53 {
        use super::Field;
        pub const VddGfxTable_2: Field = Field::new(0xffff0000, 16);
        pub const VddGfxTable_3: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_54 {
        use super::Field;
        pub const VddGfxTable_4: Field = Field::new(0xffff0000, 16);
        pub const VddGfxTable_5: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_55 {
        use super::Field;
        pub const VddGfxTable_6: Field = Field::new(0xffff0000, 16);
        pub const VddGfxTable_7: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_56 {
        use super::Field;
        pub const VddGfxTable_8: Field = Field::new(0xffff0000, 16);
        pub const VddGfxTable_9: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_57 {
        use super::Field;
        pub const VddGfxTable_10: Field = Field::new(0xffff0000, 16);
        pub const VddGfxTable_11: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_58 {
        use super::Field;
        pub const VddGfxTable_12: Field = Field::new(0xffff0000, 16);
        pub const VddGfxTable_13: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_59 {
        use super::Field;
        pub const VddGfxTable_14: Field = Field::new(0xffff0000, 16);
        pub const VddGfxTable_15: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_6 {
        use super::Field;
        pub const GraphicsPIDController_LfOffset: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_60 {
        use super::Field;
        pub const VddciTable_0: Field = Field::new(0xffff0000, 16);
        pub const VddciTable_1: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_61 {
        use super::Field;
        pub const VddciTable_2: Field = Field::new(0xffff0000, 16);
        pub const VddciTable_3: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_62 {
        use super::Field;
        pub const VddciTable_4: Field = Field::new(0xffff0000, 16);
        pub const VddciTable_5: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_63 {
        use super::Field;
        pub const VddciTable_6: Field = Field::new(0xffff0000, 16);
        pub const VddciTable_7: Field = Field::new(0xffff, 0);
    }
    pub mod DPM_TABLE_64 {
        use super::Field;
        pub const BapmVddGfxVidHiSidd_0: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidHiSidd_1: Field = Field::new(0xff0000, 16);
        pub const BapmVddGfxVidHiSidd_2: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidHiSidd_3: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_65 {
        use super::Field;
        pub const BapmVddGfxVidHiSidd_4: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidHiSidd_5: Field = Field::new(0xff0000, 16);
        pub const BapmVddGfxVidHiSidd_6: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidHiSidd_7: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_66 {
        use super::Field;
        pub const BapmVddGfxVidHiSidd_10: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidHiSidd_11: Field = Field::new(0xff, 0);
        pub const BapmVddGfxVidHiSidd_8: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidHiSidd_9: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_67 {
        use super::Field;
        pub const BapmVddGfxVidHiSidd_12: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidHiSidd_13: Field = Field::new(0xff0000, 16);
        pub const BapmVddGfxVidHiSidd_14: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidHiSidd_15: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_68 {
        use super::Field;
        pub const BapmVddGfxVidLoSidd_0: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidLoSidd_1: Field = Field::new(0xff0000, 16);
        pub const BapmVddGfxVidLoSidd_2: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidLoSidd_3: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_69 {
        use super::Field;
        pub const BapmVddGfxVidLoSidd_4: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidLoSidd_5: Field = Field::new(0xff0000, 16);
        pub const BapmVddGfxVidLoSidd_6: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidLoSidd_7: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_7 {
        use super::Field;
        pub const GraphicsPIDController_MaxState: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_70 {
        use super::Field;
        pub const BapmVddGfxVidLoSidd_10: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidLoSidd_11: Field = Field::new(0xff, 0);
        pub const BapmVddGfxVidLoSidd_8: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidLoSidd_9: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_71 {
        use super::Field;
        pub const BapmVddGfxVidLoSidd_12: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidLoSidd_13: Field = Field::new(0xff0000, 16);
        pub const BapmVddGfxVidLoSidd_14: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidLoSidd_15: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_72 {
        use super::Field;
        pub const BapmVddGfxVidHiSidd2_0: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidHiSidd2_1: Field = Field::new(0xff0000, 16);
        pub const BapmVddGfxVidHiSidd2_2: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidHiSidd2_3: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_73 {
        use super::Field;
        pub const BapmVddGfxVidHiSidd2_4: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidHiSidd2_5: Field = Field::new(0xff0000, 16);
        pub const BapmVddGfxVidHiSidd2_6: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidHiSidd2_7: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_74 {
        use super::Field;
        pub const BapmVddGfxVidHiSidd2_10: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidHiSidd2_11: Field = Field::new(0xff, 0);
        pub const BapmVddGfxVidHiSidd2_8: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidHiSidd2_9: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_75 {
        use super::Field;
        pub const BapmVddGfxVidHiSidd2_12: Field = Field::new(0xff000000, 24);
        pub const BapmVddGfxVidHiSidd2_13: Field = Field::new(0xff0000, 16);
        pub const BapmVddGfxVidHiSidd2_14: Field = Field::new(0xff00, 8);
        pub const BapmVddGfxVidHiSidd2_15: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_76 {
        use super::Field;
        pub const BapmVddcVidHiSidd_0: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidHiSidd_1: Field = Field::new(0xff0000, 16);
        pub const BapmVddcVidHiSidd_2: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidHiSidd_3: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_77 {
        use super::Field;
        pub const BapmVddcVidHiSidd_4: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidHiSidd_5: Field = Field::new(0xff0000, 16);
        pub const BapmVddcVidHiSidd_6: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidHiSidd_7: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_78 {
        use super::Field;
        pub const BapmVddcVidHiSidd_10: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidHiSidd_11: Field = Field::new(0xff, 0);
        pub const BapmVddcVidHiSidd_8: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidHiSidd_9: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_79 {
        use super::Field;
        pub const BapmVddcVidHiSidd_12: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidHiSidd_13: Field = Field::new(0xff0000, 16);
        pub const BapmVddcVidHiSidd_14: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidHiSidd_15: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_8 {
        use super::Field;
        pub const GraphicsPIDController_MaxLfFraction: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_80 {
        use super::Field;
        pub const BapmVddcVidLoSidd_0: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidLoSidd_1: Field = Field::new(0xff0000, 16);
        pub const BapmVddcVidLoSidd_2: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidLoSidd_3: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_81 {
        use super::Field;
        pub const BapmVddcVidLoSidd_4: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidLoSidd_5: Field = Field::new(0xff0000, 16);
        pub const BapmVddcVidLoSidd_6: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidLoSidd_7: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_82 {
        use super::Field;
        pub const BapmVddcVidLoSidd_10: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidLoSidd_11: Field = Field::new(0xff, 0);
        pub const BapmVddcVidLoSidd_8: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidLoSidd_9: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_83 {
        use super::Field;
        pub const BapmVddcVidLoSidd_12: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidLoSidd_13: Field = Field::new(0xff0000, 16);
        pub const BapmVddcVidLoSidd_14: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidLoSidd_15: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_84 {
        use super::Field;
        pub const BapmVddcVidHiSidd2_0: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidHiSidd2_1: Field = Field::new(0xff0000, 16);
        pub const BapmVddcVidHiSidd2_2: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidHiSidd2_3: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_85 {
        use super::Field;
        pub const BapmVddcVidHiSidd2_4: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidHiSidd2_5: Field = Field::new(0xff0000, 16);
        pub const BapmVddcVidHiSidd2_6: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidHiSidd2_7: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_86 {
        use super::Field;
        pub const BapmVddcVidHiSidd2_10: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidHiSidd2_11: Field = Field::new(0xff, 0);
        pub const BapmVddcVidHiSidd2_8: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidHiSidd2_9: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_87 {
        use super::Field;
        pub const BapmVddcVidHiSidd2_12: Field = Field::new(0xff000000, 24);
        pub const BapmVddcVidHiSidd2_13: Field = Field::new(0xff0000, 16);
        pub const BapmVddcVidHiSidd2_14: Field = Field::new(0xff00, 8);
        pub const BapmVddcVidHiSidd2_15: Field = Field::new(0xff, 0);
    }
    pub mod DPM_TABLE_88 {
        use super::Field;
        pub const GraphicsDpmLevelCount: Field = Field::new(0xff000000, 24);
        pub const LinkLevelCount: Field = Field::new(0xff00, 8);
        pub const MasterDeepSleepControl: Field = Field::new(0xff, 0);
        pub const MemoryDpmLevelCount: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_89 {
        use super::Field;
        pub const AcpLevelCount: Field = Field::new(0xff00, 8);
        pub const SamuLevelCount: Field = Field::new(0xff, 0);
        pub const UvdLevelCount: Field = Field::new(0xff000000, 24);
        pub const VceLevelCount: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_9 {
        use super::Field;
        pub const GraphicsPIDController_StateShift: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_90 {
        use super::Field;
        pub const Reserved_0: Field = Field::new(0xff, 0);
        pub const ThermOutGpio: Field = Field::new(0xff000000, 24);
        pub const ThermOutMode: Field = Field::new(0xff00, 8);
        pub const ThermOutPolarity: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_91 {
        use super::Field;
        pub const Reserved_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_92 {
        use super::Field;
        pub const Reserved_1: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_93 {
        use super::Field;
        pub const Reserved_2: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_94 {
        use super::Field;
        pub const Reserved_3: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_95 {
        use super::Field;
        pub const GraphicsLevel_0_MinVoltage_Phases: Field = Field::new(0xff, 0);
        pub const GraphicsLevel_0_MinVoltage_VddGfx: Field = Field::new(0xff00, 8);
        pub const GraphicsLevel_0_MinVoltage_Vddc: Field = Field::new(0xff000000, 24);
        pub const GraphicsLevel_0_MinVoltage_Vddci: Field = Field::new(0xff0000, 16);
    }
    pub mod DPM_TABLE_96 {
        use super::Field;
        pub const GraphicsLevel_0_SclkFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_97 {
        use super::Field;
        pub const GraphicsLevel_0_ActivityLevel: Field = Field::new(0xffff, 0);
        pub const GraphicsLevel_0_DeepSleepDivId: Field = Field::new(0xff0000, 16);
        pub const GraphicsLevel_0_pcieDpmLevel: Field = Field::new(0xff000000, 24);
    }
    pub mod DPM_TABLE_98 {
        use super::Field;
        pub const GraphicsLevel_0_CgSpllFuncCntl3: Field = Field::new(0xffffffff, 0);
    }
    pub mod DPM_TABLE_99 {
        use super::Field;
        pub const GraphicsLevel_0_CgSpllFuncCntl4: Field = Field::new(0xffffffff, 0);
    }
    pub mod ENTITY_TEMPERATURES_1 {
        use super::Field;
        pub const GPU: Field = Field::new(0xffffffff, 0);
    }
    pub mod FEATURE_STATUS {
        use super::Field;
        pub const ACP_DPM_ON: Field = Field::new(0x40, 6);
        pub const AVS_ON: Field = Field::new(0x10000, 16);
        pub const BAPM_ON: Field = Field::new(0x100, 8);
        pub const GPU_CAC_ON: Field = Field::new(0x8000, 15);
        pub const LCLK_DPM_FORCED: Field = Field::new(0x100000, 20);
        pub const LCLK_DPM_ON: Field = Field::new(0x4, 2);
        pub const LHTC_ON: Field = Field::new(0x800, 11);
        pub const LPMX_ON: Field = Field::new(0x200, 9);
        pub const MCLK_DPM_FORCED: Field = Field::new(0x80000, 19);
        pub const MCLK_DPM_ON: Field = Field::new(0x2, 1);
        pub const NBDPM_ON: Field = Field::new(0x400, 10);
        pub const PCIE_DPM_FORCED: Field = Field::new(0x200000, 21);
        pub const PCIE_DPM_ON: Field = Field::new(0x80, 7);
        pub const RESERVED: Field = Field::new(0xffc00000, 22);
        pub const SAMU_DPM_ON: Field = Field::new(0x20, 5);
        pub const SCLK_DPM_FORCED: Field = Field::new(0x40000, 18);
        pub const SCLK_DPM_ON: Field = Field::new(0x1, 0);
        pub const SPMI_ON: Field = Field::new(0x20000, 17);
        pub const TDC_LIMIT_ON: Field = Field::new(0x4000, 14);
        pub const UVD_DPM_ON: Field = Field::new(0x8, 3);
        pub const VCE_DPM_ON: Field = Field::new(0x10, 4);
        pub const VOLTAGE_CONTROLLER_ON: Field = Field::new(0x2000, 13);
        pub const VPC_ON: Field = Field::new(0x1000, 12);
    }
    pub mod FIRMWARE_FLAGS {
        use super::Field;
        pub const INTERRUPTS_ENABLED: Field = Field::new(0x1, 0);
        pub const RESERVED: Field = Field::new(0xfffffe, 1);
        pub const TEST_COUNT: Field = Field::new(0xff000000, 24);
    }
    pub mod GCK_ADFS_CLK_BYPASS_CNTL1 {
        use super::Field;
        pub const ACLK_BYPASS_CNTL: Field = Field::new(0xe00000, 21);
        pub const ACLK_DIV_BYPASS_CNTL: Field = Field::new(0x38000000, 27);
        pub const DCLK_BYPASS_CNTL: Field = Field::new(0xe00, 9);
        pub const DISPCLK_BYPASS_CNTL: Field = Field::new(0x38000, 15);
        pub const DRREFCLK_BYPASS_CNTL: Field = Field::new(0x1c0000, 18);
        pub const ECLK_BYPASS_CNTL: Field = Field::new(0x7, 0);
        pub const LCLK_BYPASS_CNTL: Field = Field::new(0x1c0, 6);
        pub const SAMCLK_BYPASS_CNTL: Field = Field::new(0x7000000, 24);
        pub const SCLK_BYPASS_CNTL: Field = Field::new(0x38, 3);
        pub const VCLK_BYPASS_CNTL: Field = Field::new(0x7000, 12);
    }
    pub mod GCK_DFS_BYPASS_CNTL {
        use super::Field;
        pub const BYPASSACLK: Field = Field::new(0x80, 7);
        pub const BYPASSADIVCLK: Field = Field::new(0x100, 8);
        pub const BYPASSDCLK: Field = Field::new(0x8, 3);
        pub const BYPASSDISPCLK: Field = Field::new(0x20, 5);
        pub const BYPASSDPREFCLK: Field = Field::new(0x40, 6);
        pub const BYPASSECLK: Field = Field::new(0x1, 0);
        pub const BYPASSEVCLK: Field = Field::new(0x4, 2);
        pub const BYPASSLCLK: Field = Field::new(0x2, 1);
        pub const BYPASSMCLK: Field = Field::new(0x2000, 13);
        pub const BYPASSPSPCLK: Field = Field::new(0x200, 9);
        pub const BYPASSSAMCLK: Field = Field::new(0x400, 10);
        pub const BYPASSSCLK: Field = Field::new(0x800, 11);
        pub const BYPASSVCLK: Field = Field::new(0x10, 4);
        pub const USE_SPLL_BYPASS_EN: Field = Field::new(0x1000, 12);
    }
    pub mod GCK_MCLK_FUSES {
        use super::Field;
        pub const MClkADCA: Field = Field::new(0x780, 7);
        pub const MClkDDCA: Field = Field::new(0x1800, 11);
        pub const MClkDiDtFloor: Field = Field::new(0x30000, 16);
        pub const MClkDiDtWait: Field = Field::new(0xe000, 13);
        pub const StartupMClkDid: Field = Field::new(0x7f, 0);
    }
    pub mod GCK_PLL_TEST_CNTL {
        use super::Field;
        pub const REF_TEST_COUNT: Field = Field::new(0x1fc00, 10);
        pub const TST_CLK_SEL_MODE: Field = Field::new(0x40000, 18);
        pub const TST_REF_SEL: Field = Field::new(0x3e0, 5);
        pub const TST_RESET: Field = Field::new(0x20000, 17);
        pub const TST_SRC_SEL: Field = Field::new(0x1f, 0);
    }
    pub mod GCK_PLL_TEST_CNTL_2 {
        use super::Field;
        pub const TEST_COUNT: Field = Field::new(0xfffe0000, 17);
    }
    pub mod GCK_SMC_IND_DATA {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod GCK_SMC_IND_INDEX {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU0 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU1 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU10 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU11 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU12 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU13 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU14 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU15 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU2 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU3 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU4 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU5 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU6 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU7 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU8 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_ACC_CU9 {
        use super::Field;
        pub const ACCUMULATOR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_CGTT_CLK_CTRL {
        use super::Field;
        pub const OFF_HYSTERESIS: Field = Field::new(0xff0, 4);
        pub const ON_DELAY: Field = Field::new(0xf, 0);
        pub const SOFT_OVERRIDE_DYN: Field = Field::new(0x40000000, 30);
        pub const SOFT_OVERRIDE_REG: Field = Field::new(0x80000000, 31);
    }
    pub mod GC_CAC_LKG_AGGR_LOWER {
        use super::Field;
        pub const LKG_AGGR_31_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_LKG_AGGR_UPPER {
        use super::Field;
        pub const LKG_AGGR_63_32: Field = Field::new(0xffffffff, 0);
    }
    pub mod GC_CAC_OVRD_CU {
        use super::Field;
        pub const OVRRD_SELECT: Field = Field::new(0xffff, 0);
        pub const OVRRD_VALUE: Field = Field::new(0xffff0000, 16);
    }
    pub mod GC_CAC_WEIGHT_CU_0 {
        use super::Field;
        pub const WEIGHT_CU_SIG0: Field = Field::new(0xffff, 0);
        pub const WEIGHT_CU_SIG1: Field = Field::new(0xffff0000, 16);
    }
    pub mod GC_CAC_WEIGHT_CU_1 {
        use super::Field;
        pub const WEIGHT_CU_SIG2: Field = Field::new(0xffff, 0);
        pub const WEIGHT_CU_SIG3: Field = Field::new(0xffff0000, 16);
    }
    pub mod GC_CAC_WEIGHT_CU_2 {
        use super::Field;
        pub const WEIGHT_CU_SIG4: Field = Field::new(0xffff, 0);
        pub const WEIGHT_CU_SIG5: Field = Field::new(0xffff0000, 16);
    }
    pub mod GC_CAC_WEIGHT_CU_3 {
        use super::Field;
        pub const WEIGHT_CU_SIG6: Field = Field::new(0xffff, 0);
        pub const WEIGHT_CU_SIG7: Field = Field::new(0xffff0000, 16);
    }
    pub mod GC_CAC_WEIGHT_CU_4 {
        use super::Field;
        pub const WEIGHT_CU_SIG8: Field = Field::new(0xffff, 0);
        pub const WEIGHT_CU_SIG9: Field = Field::new(0xffff0000, 16);
    }
    pub mod GC_CAC_WEIGHT_CU_5 {
        use super::Field;
        pub const WEIGHT_CU_SIG10: Field = Field::new(0xffff, 0);
        pub const WEIGHT_CU_SIG11: Field = Field::new(0xffff0000, 16);
    }
    pub mod GC_CAC_WEIGHT_CU_6 {
        use super::Field;
        pub const WEIGHT_CU_SIG12: Field = Field::new(0xffff, 0);
        pub const WEIGHT_CU_SIG13: Field = Field::new(0xffff0000, 16);
    }
    pub mod GC_CAC_WEIGHT_CU_7 {
        use super::Field;
        pub const WEIGHT_CU_SIG14: Field = Field::new(0xffff, 0);
        pub const WEIGHT_CU_SIG15: Field = Field::new(0xffff0000, 16);
    }
    pub mod GENERAL_PWRMGT {
        use super::Field;
        pub const ACPI_D3_VID: Field = Field::new(0x180000, 19);
        pub const DYN_SPREAD_SPECTRUM_EN: Field = Field::new(0x800000, 23);
        pub const GLOBAL_PWRMGT_EN: Field = Field::new(0x1, 0);
        pub const GPU_COUNTER_ACPI: Field = Field::new(0x4000, 14);
        pub const GPU_COUNTER_CLK: Field = Field::new(0x8000, 15);
        pub const GPU_COUNTER_INTF_OFF: Field = Field::new(0x20000, 17);
        pub const GPU_COUNTER_OFF: Field = Field::new(0x10000, 16);
        pub const LOW_VOLT_D2_ACPI: Field = Field::new(0x100, 8);
        pub const LOW_VOLT_D3_ACPI: Field = Field::new(0x200, 9);
        pub const SPARE: Field = Field::new(0xf0000000, 28);
        pub const SPARE11: Field = Field::new(0x800, 11);
        pub const SPARE18: Field = Field::new(0x40000, 18);
        pub const SPARE27: Field = Field::new(0x8000000, 27);
        pub const STATIC_PM_EN: Field = Field::new(0x2, 1);
        pub const SW_SMIO_INDEX: Field = Field::new(0x40, 6);
        pub const THERMAL_PROTECTION_DIS: Field = Field::new(0x4, 2);
        pub const THERMAL_PROTECTION_TYPE: Field = Field::new(0x8, 3);
        pub const VOLT_PWRMGT_EN: Field = Field::new(0x400, 10);
    }
    pub mod GPIOPAD_A {
        use super::Field;
        pub const GPIO_A: Field = Field::new(0x7fffffff, 0);
    }
    pub mod GPIOPAD_EN {
        use super::Field;
        pub const GPIO_EN: Field = Field::new(0x7fffffff, 0);
    }
    pub mod GPIOPAD_EXTERN_TRIG_CNTL {
        use super::Field;
        pub const EXTERN_TRIG_CLR: Field = Field::new(0x20, 5);
        pub const EXTERN_TRIG_READ: Field = Field::new(0x40, 6);
        pub const EXTERN_TRIG_SEL: Field = Field::new(0x1f, 0);
    }
    pub mod GPIOPAD_INT_EN {
        use super::Field;
        pub const GPIO_INT_EN: Field = Field::new(0x1fffffff, 0);
        pub const SW_INITIATED_INT_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod GPIOPAD_INT_POLARITY {
        use super::Field;
        pub const GPIO_INT_POLARITY: Field = Field::new(0x1fffffff, 0);
        pub const SW_INITIATED_INT_POLARITY: Field = Field::new(0x80000000, 31);
    }
    pub mod GPIOPAD_INT_STAT {
        use super::Field;
        pub const GPIO_INT_STAT: Field = Field::new(0x1fffffff, 0);
        pub const SW_INITIATED_INT_STAT: Field = Field::new(0x80000000, 31);
    }
    pub mod GPIOPAD_INT_STAT_AK {
        use super::Field;
        pub const GPIO_INT_STAT_AK_0: Field = Field::new(0x1, 0);
        pub const GPIO_INT_STAT_AK_1: Field = Field::new(0x2, 1);
        pub const GPIO_INT_STAT_AK_10: Field = Field::new(0x400, 10);
        pub const GPIO_INT_STAT_AK_11: Field = Field::new(0x800, 11);
        pub const GPIO_INT_STAT_AK_12: Field = Field::new(0x1000, 12);
        pub const GPIO_INT_STAT_AK_13: Field = Field::new(0x2000, 13);
        pub const GPIO_INT_STAT_AK_14: Field = Field::new(0x4000, 14);
        pub const GPIO_INT_STAT_AK_15: Field = Field::new(0x8000, 15);
        pub const GPIO_INT_STAT_AK_16: Field = Field::new(0x10000, 16);
        pub const GPIO_INT_STAT_AK_17: Field = Field::new(0x20000, 17);
        pub const GPIO_INT_STAT_AK_18: Field = Field::new(0x40000, 18);
        pub const GPIO_INT_STAT_AK_19: Field = Field::new(0x80000, 19);
        pub const GPIO_INT_STAT_AK_2: Field = Field::new(0x4, 2);
        pub const GPIO_INT_STAT_AK_20: Field = Field::new(0x100000, 20);
        pub const GPIO_INT_STAT_AK_21: Field = Field::new(0x200000, 21);
        pub const GPIO_INT_STAT_AK_22: Field = Field::new(0x400000, 22);
        pub const GPIO_INT_STAT_AK_23: Field = Field::new(0x800000, 23);
        pub const GPIO_INT_STAT_AK_24: Field = Field::new(0x1000000, 24);
        pub const GPIO_INT_STAT_AK_25: Field = Field::new(0x2000000, 25);
        pub const GPIO_INT_STAT_AK_26: Field = Field::new(0x4000000, 26);
        pub const GPIO_INT_STAT_AK_27: Field = Field::new(0x8000000, 27);
        pub const GPIO_INT_STAT_AK_28: Field = Field::new(0x10000000, 28);
        pub const GPIO_INT_STAT_AK_3: Field = Field::new(0x8, 3);
        pub const GPIO_INT_STAT_AK_4: Field = Field::new(0x10, 4);
        pub const GPIO_INT_STAT_AK_5: Field = Field::new(0x20, 5);
        pub const GPIO_INT_STAT_AK_6: Field = Field::new(0x40, 6);
        pub const GPIO_INT_STAT_AK_7: Field = Field::new(0x80, 7);
        pub const GPIO_INT_STAT_AK_8: Field = Field::new(0x100, 8);
        pub const GPIO_INT_STAT_AK_9: Field = Field::new(0x200, 9);
        pub const SW_INITIATED_INT_STAT_AK: Field = Field::new(0x80000000, 31);
    }
    pub mod GPIOPAD_INT_STAT_EN {
        use super::Field;
        pub const GPIO_INT_STAT_EN: Field = Field::new(0x1fffffff, 0);
        pub const SW_INITIATED_INT_STAT_EN: Field = Field::new(0x80000000, 31);
    }
    pub mod GPIOPAD_INT_TYPE {
        use super::Field;
        pub const GPIO_INT_TYPE: Field = Field::new(0x1fffffff, 0);
        pub const SW_INITIATED_INT_TYPE: Field = Field::new(0x80000000, 31);
    }
    pub mod GPIOPAD_MASK {
        use super::Field;
        pub const GPIO_MASK: Field = Field::new(0x7fffffff, 0);
    }
    pub mod GPIOPAD_PD_EN {
        use super::Field;
        pub const GPIO_PD_EN: Field = Field::new(0x7fffffff, 0);
    }
    pub mod GPIOPAD_PINSTRAPS {
        use super::Field;
        pub const GPIO_PINSTRAP_0: Field = Field::new(0x1, 0);
        pub const GPIO_PINSTRAP_1: Field = Field::new(0x2, 1);
        pub const GPIO_PINSTRAP_10: Field = Field::new(0x400, 10);
        pub const GPIO_PINSTRAP_11: Field = Field::new(0x800, 11);
        pub const GPIO_PINSTRAP_12: Field = Field::new(0x1000, 12);
        pub const GPIO_PINSTRAP_13: Field = Field::new(0x2000, 13);
        pub const GPIO_PINSTRAP_14: Field = Field::new(0x4000, 14);
        pub const GPIO_PINSTRAP_15: Field = Field::new(0x8000, 15);
        pub const GPIO_PINSTRAP_16: Field = Field::new(0x10000, 16);
        pub const GPIO_PINSTRAP_17: Field = Field::new(0x20000, 17);
        pub const GPIO_PINSTRAP_18: Field = Field::new(0x40000, 18);
        pub const GPIO_PINSTRAP_19: Field = Field::new(0x80000, 19);
        pub const GPIO_PINSTRAP_2: Field = Field::new(0x4, 2);
        pub const GPIO_PINSTRAP_20: Field = Field::new(0x100000, 20);
        pub const GPIO_PINSTRAP_21: Field = Field::new(0x200000, 21);
        pub const GPIO_PINSTRAP_22: Field = Field::new(0x400000, 22);
        pub const GPIO_PINSTRAP_23: Field = Field::new(0x800000, 23);
        pub const GPIO_PINSTRAP_24: Field = Field::new(0x1000000, 24);
        pub const GPIO_PINSTRAP_25: Field = Field::new(0x2000000, 25);
        pub const GPIO_PINSTRAP_26: Field = Field::new(0x4000000, 26);
        pub const GPIO_PINSTRAP_27: Field = Field::new(0x8000000, 27);
        pub const GPIO_PINSTRAP_28: Field = Field::new(0x10000000, 28);
        pub const GPIO_PINSTRAP_29: Field = Field::new(0x20000000, 29);
        pub const GPIO_PINSTRAP_3: Field = Field::new(0x8, 3);
        pub const GPIO_PINSTRAP_30: Field = Field::new(0x40000000, 30);
        pub const GPIO_PINSTRAP_4: Field = Field::new(0x10, 4);
        pub const GPIO_PINSTRAP_5: Field = Field::new(0x20, 5);
        pub const GPIO_PINSTRAP_6: Field = Field::new(0x40, 6);
        pub const GPIO_PINSTRAP_7: Field = Field::new(0x80, 7);
        pub const GPIO_PINSTRAP_8: Field = Field::new(0x100, 8);
        pub const GPIO_PINSTRAP_9: Field = Field::new(0x200, 9);
    }
    pub mod GPIOPAD_PU_EN {
        use super::Field;
        pub const GPIO_PU_EN: Field = Field::new(0x7fffffff, 0);
    }
    pub mod GPIOPAD_RCVR_SEL {
        use super::Field;
        pub const GPIO_RCVR_SEL: Field = Field::new(0x7fffffff, 0);
    }
    pub mod GPIOPAD_STRENGTH {
        use super::Field;
        pub const GPIO_STRENGTH_SN: Field = Field::new(0xf, 0);
        pub const GPIO_STRENGTH_SP: Field = Field::new(0xf0, 4);
    }
    pub mod GPIOPAD_SW_INT_STAT {
        use super::Field;
        pub const SW_INT_STAT: Field = Field::new(0x1, 0);
    }
    pub mod GPIOPAD_Y {
        use super::Field;
        pub const GPIO_Y: Field = Field::new(0x7fffffff, 0);
    }
    pub mod LCAC_CPL_CNTL {
        use super::Field;
        pub const CPL_BLOCK_ID: Field = Field::new(0x3e0000, 17);
        pub const CPL_ENABLE: Field = Field::new(0x1, 0);
        pub const CPL_SIGNAL_ID: Field = Field::new(0x3fc00000, 22);
        pub const CPL_THRESHOLD: Field = Field::new(0x1fffe, 1);
    }
    pub mod LCAC_CPL_OVR_SEL {
        use super::Field;
        pub const CPL_OVR_SEL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_CPL_OVR_VAL {
        use super::Field;
        pub const CPL_OVR_VAL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC0_CNTL {
        use super::Field;
        pub const MC0_BLOCK_ID: Field = Field::new(0x3e0000, 17);
        pub const MC0_ENABLE: Field = Field::new(0x1, 0);
        pub const MC0_SIGNAL_ID: Field = Field::new(0x3fc00000, 22);
        pub const MC0_THRESHOLD: Field = Field::new(0x1fffe, 1);
    }
    pub mod LCAC_MC0_OVR_SEL {
        use super::Field;
        pub const MC0_OVR_SEL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC0_OVR_VAL {
        use super::Field;
        pub const MC0_OVR_VAL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC1_CNTL {
        use super::Field;
        pub const MC1_BLOCK_ID: Field = Field::new(0x3e0000, 17);
        pub const MC1_ENABLE: Field = Field::new(0x1, 0);
        pub const MC1_SIGNAL_ID: Field = Field::new(0x3fc00000, 22);
        pub const MC1_THRESHOLD: Field = Field::new(0x1fffe, 1);
    }
    pub mod LCAC_MC1_OVR_SEL {
        use super::Field;
        pub const MC1_OVR_SEL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC1_OVR_VAL {
        use super::Field;
        pub const MC1_OVR_VAL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC2_CNTL {
        use super::Field;
        pub const MC2_BLOCK_ID: Field = Field::new(0x3e0000, 17);
        pub const MC2_ENABLE: Field = Field::new(0x1, 0);
        pub const MC2_SIGNAL_ID: Field = Field::new(0x3fc00000, 22);
        pub const MC2_THRESHOLD: Field = Field::new(0x1fffe, 1);
    }
    pub mod LCAC_MC2_OVR_SEL {
        use super::Field;
        pub const MC2_OVR_SEL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC2_OVR_VAL {
        use super::Field;
        pub const MC2_OVR_VAL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC3_CNTL {
        use super::Field;
        pub const MC3_BLOCK_ID: Field = Field::new(0x3e0000, 17);
        pub const MC3_ENABLE: Field = Field::new(0x1, 0);
        pub const MC3_SIGNAL_ID: Field = Field::new(0x3fc00000, 22);
        pub const MC3_THRESHOLD: Field = Field::new(0x1fffe, 1);
    }
    pub mod LCAC_MC3_OVR_SEL {
        use super::Field;
        pub const MC3_OVR_SEL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC3_OVR_VAL {
        use super::Field;
        pub const MC3_OVR_VAL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC4_CNTL {
        use super::Field;
        pub const MC4_BLOCK_ID: Field = Field::new(0x3e0000, 17);
        pub const MC4_ENABLE: Field = Field::new(0x1, 0);
        pub const MC4_SIGNAL_ID: Field = Field::new(0x3fc00000, 22);
        pub const MC4_THRESHOLD: Field = Field::new(0x1fffe, 1);
    }
    pub mod LCAC_MC4_OVR_SEL {
        use super::Field;
        pub const MC4_OVR_SEL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC4_OVR_VAL {
        use super::Field;
        pub const MC4_OVR_VAL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC5_CNTL {
        use super::Field;
        pub const MC5_BLOCK_ID: Field = Field::new(0x3e0000, 17);
        pub const MC5_ENABLE: Field = Field::new(0x1, 0);
        pub const MC5_SIGNAL_ID: Field = Field::new(0x3fc00000, 22);
        pub const MC5_THRESHOLD: Field = Field::new(0x1fffe, 1);
    }
    pub mod LCAC_MC5_OVR_SEL {
        use super::Field;
        pub const MC5_OVR_SEL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC5_OVR_VAL {
        use super::Field;
        pub const MC5_OVR_VAL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC6_CNTL {
        use super::Field;
        pub const MC6_BLOCK_ID: Field = Field::new(0x3e0000, 17);
        pub const MC6_ENABLE: Field = Field::new(0x1, 0);
        pub const MC6_SIGNAL_ID: Field = Field::new(0x3fc00000, 22);
        pub const MC6_THRESHOLD: Field = Field::new(0x1fffe, 1);
    }
    pub mod LCAC_MC6_OVR_SEL {
        use super::Field;
        pub const MC6_OVR_SEL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC6_OVR_VAL {
        use super::Field;
        pub const MC6_OVR_VAL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC7_CNTL {
        use super::Field;
        pub const MC7_BLOCK_ID: Field = Field::new(0x3e0000, 17);
        pub const MC7_ENABLE: Field = Field::new(0x1, 0);
        pub const MC7_SIGNAL_ID: Field = Field::new(0x3fc00000, 22);
        pub const MC7_THRESHOLD: Field = Field::new(0x1fffe, 1);
    }
    pub mod LCAC_MC7_OVR_SEL {
        use super::Field;
        pub const MC7_OVR_SEL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCAC_MC7_OVR_VAL {
        use super::Field;
        pub const MC7_OVR_VAL: Field = Field::new(0xffffffff, 0);
    }
    pub mod LCLK_DEEP_SLEEP_CNTL {
        use super::Field;
        pub const DIV_ID: Field = Field::new(0x7, 0);
        pub const ENABLE_DS: Field = Field::new(0x80000000, 31);
        pub const HYSTERESIS: Field = Field::new(0xfff0, 4);
        pub const RAMP_DIS: Field = Field::new(0x8, 3);
        pub const RESERVED: Field = Field::new(0x7fff0000, 16);
    }
    pub mod LCLK_DEEP_SLEEP_CNTL2 {
        use super::Field;
        pub const BIF_CG_LCLK_BUSY_MASK: Field = Field::new(0x2, 1);
        pub const DMAACTIVE_MASK: Field = Field::new(0x100000, 20);
        pub const L1IMUBIF_IDLE_MASK: Field = Field::new(0x1000, 12);
        pub const L1IMUGPPSB_IDLE_MASK: Field = Field::new(0x800, 11);
        pub const L1IMUGPP_IDLE_MASK: Field = Field::new(0x400, 10);
        pub const L1IMUINTGEN_IDLE_MASK: Field = Field::new(0x2000, 13);
        pub const L1IMU_SMU_IDLE_MASK: Field = Field::new(0x4, 2);
        pub const L2IMU_IDLE_MASK: Field = Field::new(0x4000, 14);
        pub const ON_INB_WAKE_ACK_MASK: Field = Field::new(0x20000, 17);
        pub const ON_INB_WAKE_MASK: Field = Field::new(0x10000, 16);
        pub const ON_OUTB_WAKE_ACK_MASK: Field = Field::new(0x80000, 19);
        pub const ON_OUTB_WAKE_MASK: Field = Field::new(0x40000, 18);
        pub const ORB_IDLE_MASK: Field = Field::new(0x8000, 15);
        pub const PCIE_LCLK_IDLE1_MASK: Field = Field::new(0x40, 6);
        pub const PCIE_LCLK_IDLE2_MASK: Field = Field::new(0x80, 7);
        pub const PCIE_LCLK_IDLE3_MASK: Field = Field::new(0x100, 8);
        pub const PCIE_LCLK_IDLE4_MASK: Field = Field::new(0x200, 9);
        pub const RESERVED: Field = Field::new(0xffc00000, 22);
        pub const RESERVED_BIT3: Field = Field::new(0x8, 3);
        pub const RFE_BUSY_MASK: Field = Field::new(0x1, 0);
        pub const RLC_SMU_GFXCLK_OFF_MASK: Field = Field::new(0x200000, 21);
        pub const SCLK_RUNNING_MASK: Field = Field::new(0x10, 4);
        pub const SMU_BUSY_MASK: Field = Field::new(0x20, 5);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_1 {
        use super::Field;
        pub const entries_0_0_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_10 {
        use super::Field;
        pub const entries_0_3_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_11 {
        use super::Field;
        pub const entries_0_3_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_12 {
        use super::Field;
        pub const entries_0_3_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_0_3_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_0_3_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_0_3_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_13 {
        use super::Field;
        pub const entries_1_0_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_14 {
        use super::Field;
        pub const entries_1_0_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_15 {
        use super::Field;
        pub const entries_1_0_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_1_0_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_1_0_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_1_0_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_16 {
        use super::Field;
        pub const entries_1_1_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_17 {
        use super::Field;
        pub const entries_1_1_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_18 {
        use super::Field;
        pub const entries_1_1_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_1_1_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_1_1_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_1_1_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_19 {
        use super::Field;
        pub const entries_1_2_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_2 {
        use super::Field;
        pub const entries_0_0_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_20 {
        use super::Field;
        pub const entries_1_2_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_21 {
        use super::Field;
        pub const entries_1_2_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_1_2_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_1_2_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_1_2_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_22 {
        use super::Field;
        pub const entries_1_3_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_23 {
        use super::Field;
        pub const entries_1_3_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_24 {
        use super::Field;
        pub const entries_1_3_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_1_3_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_1_3_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_1_3_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_25 {
        use super::Field;
        pub const entries_2_0_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_26 {
        use super::Field;
        pub const entries_2_0_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_27 {
        use super::Field;
        pub const entries_2_0_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_2_0_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_2_0_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_2_0_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_28 {
        use super::Field;
        pub const entries_2_1_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_29 {
        use super::Field;
        pub const entries_2_1_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_3 {
        use super::Field;
        pub const entries_0_0_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_0_0_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_0_0_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_0_0_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_30 {
        use super::Field;
        pub const entries_2_1_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_2_1_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_2_1_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_2_1_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_31 {
        use super::Field;
        pub const entries_2_2_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_32 {
        use super::Field;
        pub const entries_2_2_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_33 {
        use super::Field;
        pub const entries_2_2_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_2_2_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_2_2_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_2_2_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_34 {
        use super::Field;
        pub const entries_2_3_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_35 {
        use super::Field;
        pub const entries_2_3_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_36 {
        use super::Field;
        pub const entries_2_3_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_2_3_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_2_3_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_2_3_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_37 {
        use super::Field;
        pub const entries_3_0_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_38 {
        use super::Field;
        pub const entries_3_0_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_39 {
        use super::Field;
        pub const entries_3_0_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_3_0_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_3_0_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_3_0_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_4 {
        use super::Field;
        pub const entries_0_1_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_40 {
        use super::Field;
        pub const entries_3_1_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_41 {
        use super::Field;
        pub const entries_3_1_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_42 {
        use super::Field;
        pub const entries_3_1_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_3_1_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_3_1_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_3_1_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_43 {
        use super::Field;
        pub const entries_3_2_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_44 {
        use super::Field;
        pub const entries_3_2_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_45 {
        use super::Field;
        pub const entries_3_2_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_3_2_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_3_2_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_3_2_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_46 {
        use super::Field;
        pub const entries_3_3_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_47 {
        use super::Field;
        pub const entries_3_3_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_48 {
        use super::Field;
        pub const entries_3_3_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_3_3_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_3_3_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_3_3_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_49 {
        use super::Field;
        pub const entries_4_0_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_5 {
        use super::Field;
        pub const entries_0_1_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_50 {
        use super::Field;
        pub const entries_4_0_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_51 {
        use super::Field;
        pub const entries_4_0_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_4_0_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_4_0_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_4_0_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_52 {
        use super::Field;
        pub const entries_4_1_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_53 {
        use super::Field;
        pub const entries_4_1_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_54 {
        use super::Field;
        pub const entries_4_1_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_4_1_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_4_1_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_4_1_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_55 {
        use super::Field;
        pub const entries_4_2_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_56 {
        use super::Field;
        pub const entries_4_2_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_57 {
        use super::Field;
        pub const entries_4_2_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_4_2_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_4_2_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_4_2_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_58 {
        use super::Field;
        pub const entries_4_3_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_59 {
        use super::Field;
        pub const entries_4_3_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_6 {
        use super::Field;
        pub const entries_0_1_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_0_1_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_0_1_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_0_1_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_60 {
        use super::Field;
        pub const entries_4_3_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_4_3_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_4_3_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_4_3_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_61 {
        use super::Field;
        pub const entries_5_0_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_62 {
        use super::Field;
        pub const entries_5_0_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_63 {
        use super::Field;
        pub const entries_5_0_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_5_0_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_5_0_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_5_0_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_64 {
        use super::Field;
        pub const entries_5_1_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_65 {
        use super::Field;
        pub const entries_5_1_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_66 {
        use super::Field;
        pub const entries_5_1_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_5_1_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_5_1_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_5_1_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_67 {
        use super::Field;
        pub const entries_5_2_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_68 {
        use super::Field;
        pub const entries_5_2_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_69 {
        use super::Field;
        pub const entries_5_2_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_5_2_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_5_2_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_5_2_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_7 {
        use super::Field;
        pub const entries_0_2_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_70 {
        use super::Field;
        pub const entries_5_3_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_71 {
        use super::Field;
        pub const entries_5_3_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_72 {
        use super::Field;
        pub const entries_5_3_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_5_3_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_5_3_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_5_3_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_73 {
        use super::Field;
        pub const entries_6_0_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_74 {
        use super::Field;
        pub const entries_6_0_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_75 {
        use super::Field;
        pub const entries_6_0_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_6_0_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_6_0_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_6_0_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_76 {
        use super::Field;
        pub const entries_6_1_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_77 {
        use super::Field;
        pub const entries_6_1_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_78 {
        use super::Field;
        pub const entries_6_1_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_6_1_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_6_1_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_6_1_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_79 {
        use super::Field;
        pub const entries_6_2_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_8 {
        use super::Field;
        pub const entries_0_2_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_80 {
        use super::Field;
        pub const entries_6_2_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_81 {
        use super::Field;
        pub const entries_6_2_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_6_2_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_6_2_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_6_2_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_82 {
        use super::Field;
        pub const entries_6_3_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_83 {
        use super::Field;
        pub const entries_6_3_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_84 {
        use super::Field;
        pub const entries_6_3_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_6_3_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_6_3_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_6_3_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_85 {
        use super::Field;
        pub const entries_7_0_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_86 {
        use super::Field;
        pub const entries_7_0_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_87 {
        use super::Field;
        pub const entries_7_0_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_7_0_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_7_0_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_7_0_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_88 {
        use super::Field;
        pub const entries_7_1_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_89 {
        use super::Field;
        pub const entries_7_1_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_9 {
        use super::Field;
        pub const entries_0_2_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_0_2_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_0_2_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_0_2_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_90 {
        use super::Field;
        pub const entries_7_1_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_7_1_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_7_1_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_7_1_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_91 {
        use super::Field;
        pub const entries_7_2_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_92 {
        use super::Field;
        pub const entries_7_2_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_93 {
        use super::Field;
        pub const entries_7_2_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_7_2_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_7_2_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_7_2_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_94 {
        use super::Field;
        pub const entries_7_3_McArbDramTiming: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_95 {
        use super::Field;
        pub const entries_7_3_McArbDramTiming2: Field = Field::new(0xffffffff, 0);
    }
    pub mod MCARB_DRAM_TIMING_TABLE_96 {
        use super::Field;
        pub const entries_7_3_McArbBurstTime: Field = Field::new(0xff000000, 24);
        pub const entries_7_3_padding_0: Field = Field::new(0xff0000, 16);
        pub const entries_7_3_padding_1: Field = Field::new(0xff00, 8);
        pub const entries_7_3_padding_2: Field = Field::new(0xff, 0);
    }
    pub mod MISC_CLK_CTRL {
        use super::Field;
        pub const DEEP_SLEEP_CLK_SEL: Field = Field::new(0xff, 0);
        pub const DFT_SMS_PG_CLK_SEL: Field = Field::new(0xff0000, 16);
        pub const ZCLK_SEL: Field = Field::new(0xff00, 8);
    }
    pub mod MPLL_BYPASSCLK_SEL {
        use super::Field;
        pub const MPLL_CLKOUT_SEL: Field = Field::new(0xff00, 8);
    }
    pub mod PAGE_MIRROR_CNTL {
        use super::Field;
        pub const PAGE_MIRROR_BASE_ADDR: Field = Field::new(0xffffff, 0);
        pub const PAGE_MIRROR_ENABLE: Field = Field::new(0x2000000, 25);
        pub const PAGE_MIRROR_INVALIDATE: Field = Field::new(0x1000000, 24);
        pub const PAGE_MIRROR_USAGE: Field = Field::new(0xc000000, 26);
    }
    pub mod PLL_TEST_CNTL {
        use super::Field;
        pub const REF_TEST_COUNT: Field = Field::new(0x7f00, 8);
        pub const TEST_COUNT: Field = Field::new(0xfffe0000, 17);
        pub const TST_REF_SEL: Field = Field::new(0xf0, 4);
        pub const TST_RESET: Field = Field::new(0x8000, 15);
        pub const TST_SRC_SEL: Field = Field::new(0xf, 0);
    }
    pub mod PM_FUSES_1 {
        use super::Field;
        pub const SviLoadLineEn: Field = Field::new(0xff000000, 24);
        pub const SviLoadLineOffsetVddC: Field = Field::new(0xff, 0);
        pub const SviLoadLineTrimVddC: Field = Field::new(0xff00, 8);
        pub const SviLoadLineVddC: Field = Field::new(0xff0000, 16);
    }
    pub mod PM_FUSES_10 {
        use super::Field;
        pub const GnbLPML_0: Field = Field::new(0xff000000, 24);
        pub const GnbLPML_1: Field = Field::new(0xff0000, 16);
        pub const GnbLPML_2: Field = Field::new(0xff00, 8);
        pub const GnbLPML_3: Field = Field::new(0xff, 0);
    }
    pub mod PM_FUSES_11 {
        use super::Field;
        pub const GnbLPML_4: Field = Field::new(0xff000000, 24);
        pub const GnbLPML_5: Field = Field::new(0xff0000, 16);
        pub const GnbLPML_6: Field = Field::new(0xff00, 8);
        pub const GnbLPML_7: Field = Field::new(0xff, 0);
    }
    pub mod PM_FUSES_12 {
        use super::Field;
        pub const GnbLPML_10: Field = Field::new(0xff00, 8);
        pub const GnbLPML_11: Field = Field::new(0xff, 0);
        pub const GnbLPML_8: Field = Field::new(0xff000000, 24);
        pub const GnbLPML_9: Field = Field::new(0xff0000, 16);
    }
    pub mod PM_FUSES_13 {
        use super::Field;
        pub const GnbLPML_12: Field = Field::new(0xff000000, 24);
        pub const GnbLPML_13: Field = Field::new(0xff0000, 16);
        pub const GnbLPML_14: Field = Field::new(0xff00, 8);
        pub const GnbLPML_15: Field = Field::new(0xff, 0);
    }
    pub mod PM_FUSES_14 {
        use super::Field;
        pub const GnbLPMLMaxVid: Field = Field::new(0xff000000, 24);
        pub const GnbLPMLMinVid: Field = Field::new(0xff0000, 16);
        pub const Reserved1_0: Field = Field::new(0xff00, 8);
        pub const Reserved1_1: Field = Field::new(0xff, 0);
    }
    pub mod PM_FUSES_15 {
        use super::Field;
        pub const BapmVddCBaseLeakageHiSidd: Field = Field::new(0xffff0000, 16);
        pub const BapmVddCBaseLeakageLoSidd: Field = Field::new(0xffff, 0);
    }
    pub mod PM_FUSES_2 {
        use super::Field;
        pub const TDC_MAWt: Field = Field::new(0xff, 0);
        pub const TDC_VDDC_PkgLimit: Field = Field::new(0xffff0000, 16);
        pub const TDC_VDDC_ThrottleReleaseLimitPerc: Field = Field::new(0xff00, 8);
    }
    pub mod PM_FUSES_3 {
        use super::Field;
        pub const LPMLTemperatureMax: Field = Field::new(0xff00, 8);
        pub const LPMLTemperatureMin: Field = Field::new(0xff0000, 16);
        pub const Reserved: Field = Field::new(0xff, 0);
        pub const TdcWaterfallCtl: Field = Field::new(0xff000000, 24);
    }
    pub mod PM_FUSES_4 {
        use super::Field;
        pub const LPMLTemperatureScaler_0: Field = Field::new(0xff000000, 24);
        pub const LPMLTemperatureScaler_1: Field = Field::new(0xff0000, 16);
        pub const LPMLTemperatureScaler_2: Field = Field::new(0xff00, 8);
        pub const LPMLTemperatureScaler_3: Field = Field::new(0xff, 0);
    }
    pub mod PM_FUSES_5 {
        use super::Field;
        pub const LPMLTemperatureScaler_4: Field = Field::new(0xff000000, 24);
        pub const LPMLTemperatureScaler_5: Field = Field::new(0xff0000, 16);
        pub const LPMLTemperatureScaler_6: Field = Field::new(0xff00, 8);
        pub const LPMLTemperatureScaler_7: Field = Field::new(0xff, 0);
    }
    pub mod PM_FUSES_6 {
        use super::Field;
        pub const LPMLTemperatureScaler_10: Field = Field::new(0xff00, 8);
        pub const LPMLTemperatureScaler_11: Field = Field::new(0xff, 0);
        pub const LPMLTemperatureScaler_8: Field = Field::new(0xff000000, 24);
        pub const LPMLTemperatureScaler_9: Field = Field::new(0xff0000, 16);
    }
    pub mod PM_FUSES_7 {
        use super::Field;
        pub const LPMLTemperatureScaler_12: Field = Field::new(0xff000000, 24);
        pub const LPMLTemperatureScaler_13: Field = Field::new(0xff0000, 16);
        pub const LPMLTemperatureScaler_14: Field = Field::new(0xff00, 8);
        pub const LPMLTemperatureScaler_15: Field = Field::new(0xff, 0);
    }
    pub mod PM_FUSES_8 {
        use super::Field;
        pub const FuzzyFan_ErrorRateSetDelta: Field = Field::new(0xffff, 0);
        pub const FuzzyFan_ErrorSetDelta: Field = Field::new(0xffff0000, 16);
    }
    pub mod PM_FUSES_9 {
        use super::Field;
        pub const FuzzyFan_PwmSetDelta: Field = Field::new(0xffff0000, 16);
        pub const Reserved6: Field = Field::new(0xffff, 0);
    }
    pub mod PWR_AVFS0_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS10_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS11_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS12_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS13_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS14_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS15_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS16_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS17_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS18_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS19_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS1_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS20_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS21_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS22_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS23_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS24_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS25_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS26_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS27_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS2_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS3_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS4_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS5_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS6_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS7_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS8_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS9_CNTL_STATUS {
        use super::Field;
        pub const AlarmFlag: Field = Field::new(0x200, 9);
        pub const MmDatOut: Field = Field::new(0xff, 0);
        pub const PsmTdo: Field = Field::new(0x100, 8);
    }
    pub mod PWR_AVFS_CNTL {
        use super::Field;
        pub const AvfsRst: Field = Field::new(0x1000000, 24);
        pub const DeepSleepIsolateEn: Field = Field::new(0x4000000, 26);
        pub const Isolate: Field = Field::new(0x800000, 23);
        pub const MmBusIn: Field = Field::new(0xff, 0);
        pub const MmLclRdEn: Field = Field::new(0x100, 8);
        pub const MmLclSz: Field = Field::new(0xc00, 10);
        pub const MmLclWrEn: Field = Field::new(0x200, 9);
        pub const MmState: Field = Field::new(0x3f000, 12);
        pub const PccIsolateEn: Field = Field::new(0x2000000, 25);
        pub const PsmEn: Field = Field::new(0x200000, 21);
        pub const PsmGater: Field = Field::new(0x80000, 19);
        pub const PsmScanMode: Field = Field::new(0x40000, 18);
        pub const PsmTrst: Field = Field::new(0x100000, 20);
        pub const SkipPhaseEn: Field = Field::new(0x400000, 22);
    }
    pub mod PWR_AVFS_SEL {
        use super::Field;
        pub const AvfsSel: Field = Field::new(0xfffffff, 0);
    }
    pub mod PWR_CKS_CNTL {
        use super::Field;
        pub const CKS_BYPASS: Field = Field::new(0x1, 0);
        pub const CKS_FSM_WAIT_CYCLES: Field = Field::new(0xf000, 12);
        pub const CKS_LDO_READY_COUNT_VAL: Field = Field::new(0x7f800000, 23);
        pub const CKS_LDO_REFSEL: Field = Field::new(0x3c0000, 18);
        pub const CKS_NO_EXTRA_COARSE_STEP: Field = Field::new(0x20000, 17);
        pub const CKS_PCCEnable: Field = Field::new(0x2, 1);
        pub const CKS_SAMPLE_SIZE: Field = Field::new(0xf00, 8);
        pub const CKS_SKIP_PHASE_BYPASS: Field = Field::new(0x80, 7);
        pub const CKS_STRETCH_AMOUNT: Field = Field::new(0x78, 3);
        pub const CKS_TEMP_COMP: Field = Field::new(0x4, 2);
        pub const CKS_USE_FOR_LOW_FREQ: Field = Field::new(0x10000, 16);
        pub const DDT_DEBUS_SEL: Field = Field::new(0x400000, 22);
    }
    pub mod PWR_CKS_ENABLE {
        use super::Field;
        pub const DS_HAND_SHAKE_EN: Field = Field::new(0x80, 7);
        pub const IGNORE_DROOP_DETECT: Field = Field::new(0x8, 3);
        pub const MET_CTRL_SEL: Field = Field::new(0x60, 5);
        pub const PCC_HAND_SHAKE_EN: Field = Field::new(0x10, 4);
        pub const STRETCH_ENABLE: Field = Field::new(0x1, 0);
        pub const masterReset: Field = Field::new(0x2, 1);
        pub const staticEnable: Field = Field::new(0x4, 2);
    }
    pub mod PWR_DISP_TIMER2_CONTROL {
        use super::Field;
        pub const DISP_TIMER_INT_COUNT: Field = Field::new(0x1ffffff, 0);
        pub const DISP_TIMER_INT_DISABLE: Field = Field::new(0x4000000, 26);
        pub const DISP_TIMER_INT_ENABLE: Field = Field::new(0x2000000, 25);
        pub const DISP_TIMER_INT_MASK: Field = Field::new(0x8000000, 27);
        pub const DISP_TIMER_INT_MODE: Field = Field::new(0x40000000, 30);
        pub const DISP_TIMER_INT_STAT_AK: Field = Field::new(0x10000000, 28);
        pub const DISP_TIMER_INT_TYPE: Field = Field::new(0x20000000, 29);
    }
    pub mod PWR_DISP_TIMER2_DEBUG {
        use super::Field;
        pub const DISP_TIMER_INT: Field = Field::new(0x4, 2);
        pub const DISP_TIMER_INT_RUNNING: Field = Field::new(0x1, 0);
        pub const DISP_TIMER_INT_STAT: Field = Field::new(0x2, 1);
        pub const DISP_TIMER_RUN_VAL: Field = Field::new(0xffffff80, 7);
    }
    pub mod PWR_DISP_TIMER_CONTROL {
        use super::Field;
        pub const DISP_TIMER_INT_COUNT: Field = Field::new(0x1ffffff, 0);
        pub const DISP_TIMER_INT_DISABLE: Field = Field::new(0x4000000, 26);
        pub const DISP_TIMER_INT_ENABLE: Field = Field::new(0x2000000, 25);
        pub const DISP_TIMER_INT_MASK: Field = Field::new(0x8000000, 27);
        pub const DISP_TIMER_INT_MODE: Field = Field::new(0x40000000, 30);
        pub const DISP_TIMER_INT_STAT_AK: Field = Field::new(0x10000000, 28);
        pub const DISP_TIMER_INT_TYPE: Field = Field::new(0x20000000, 29);
    }
    pub mod PWR_DISP_TIMER_CONTROL2 {
        use super::Field;
        pub const DISP_TIMER_PULSE_WIDTH: Field = Field::new(0x3ff, 0);
    }
    pub mod PWR_DISP_TIMER_DEBUG {
        use super::Field;
        pub const DISP_TIMER_INT: Field = Field::new(0x4, 2);
        pub const DISP_TIMER_INT_RUNNING: Field = Field::new(0x1, 0);
        pub const DISP_TIMER_INT_STAT: Field = Field::new(0x2, 1);
        pub const DISP_TIMER_RUN_VAL: Field = Field::new(0xffffff80, 7);
    }
    pub mod PWR_PCC_CONTROL {
        use super::Field;
        pub const PCC_POLARITY: Field = Field::new(0x1, 0);
    }
    pub mod PWR_PCC_GPIO_SELECT {
        use super::Field;
        pub const GPIO: Field = Field::new(0xffffffff, 0);
    }
    pub mod PWR_SVI2_STATUS {
        use super::Field;
        pub const PLANE1_VID: Field = Field::new(0xff, 0);
        pub const PLANE2_VID: Field = Field::new(0xff00, 8);
    }
    pub mod RCU_MISC_CTRL {
        use super::Field;
        pub const BREAK_PT1_DONE: Field = Field::new(0x10000, 16);
        pub const BREAK_PT2_DONE: Field = Field::new(0x20000, 17);
        pub const REG_CC_FUSE_DISABLE: Field = Field::new(0x10, 4);
        pub const REG_CC_SRBM_RD_DISABLE: Field = Field::new(0x100, 8);
        pub const REG_DRV_RST_MODE: Field = Field::new(0x2, 1);
        pub const REG_RCU_MEMREP_DIS: Field = Field::new(0x8, 3);
        pub const REG_SAMU_FUSE_DISABLE: Field = Field::new(0x20, 5);
        pub const RST_PULSE_WIDTH: Field = Field::new(0xff800000, 23);
        pub const SAMU_START: Field = Field::new(0x400000, 22);
    }
    pub mod RCU_UC_EVENTS {
        use super::Field;
        pub const BREAK_PT1_ACTIVE: Field = Field::new(0x200, 9);
        pub const BREAK_PT2_ACTIVE: Field = Field::new(0x400, 10);
        pub const FCH_HALT: Field = Field::new(0x800, 11);
        pub const INTERRUPTS_ENABLED: Field = Field::new(0x10000, 16);
        pub const RCU_DtmCnt0_Done: Field = Field::new(0x20000, 17);
        pub const RCU_DtmCnt1_Done: Field = Field::new(0x40000, 18);
        pub const RCU_DtmCnt2_Done: Field = Field::new(0x80000, 19);
        pub const RCU_GIO_fch_lockdown: Field = Field::new(0x2000, 13);
        pub const RCU_TST_jpc_rep_req: Field = Field::new(0x1, 0);
        pub const SMU_DC_efuse_status_invalid: Field = Field::new(0x8, 3);
        pub const TP_Tester: Field = Field::new(0x40, 6);
        pub const TST_RCU_jpc_rep_done: Field = Field::new(0x2, 1);
        pub const boot_seq_done: Field = Field::new(0x80, 7);
        pub const drv_rst_mode: Field = Field::new(0x4, 2);
        pub const irq31_sel: Field = Field::new(0x3000000, 24);
        pub const sclk_deep_sleep_exit: Field = Field::new(0x100, 8);
    }
    pub mod RCU_VIRT_RESET_REQ {
        use super::Field;
        pub const PF: Field = Field::new(0x80000000, 31);
        pub const VF: Field = Field::new(0xffff, 0);
    }
    pub mod ROM_CNTL {
        use super::Field;
        pub const CLOCK_GATING_EN: Field = Field::new(0x4, 2);
        pub const CSB_ACTIVE_TO_SCK_HOLD_TIME: Field = Field::new(0xff0000, 16);
        pub const CSB_ACTIVE_TO_SCK_SETUP_TIME: Field = Field::new(0xff00, 8);
        pub const SCK_OVERWRITE: Field = Field::new(0x2, 1);
        pub const SCK_PRESCALE_CRYSTAL_CLK: Field = Field::new(0xf0000000, 28);
        pub const SCK_PRESCALE_REFCLK: Field = Field::new(0xf000000, 24);
    }
    pub mod ROM_DATA {
        use super::Field;
        pub const ROM_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_INDEX {
        use super::Field;
        pub const ROM_INDEX: Field = Field::new(0xffffff, 0);
    }
    pub mod ROM_SMC_IND_DATA {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SMC_IND_INDEX {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_START {
        use super::Field;
        pub const ROM_START: Field = Field::new(0xffffff, 0);
    }
    pub mod ROM_STATUS {
        use super::Field;
        pub const ROM_BUSY: Field = Field::new(0x1, 0);
    }
    pub mod ROM_SW_CNTL {
        use super::Field;
        pub const COMMAND_SIZE: Field = Field::new(0x30000, 16);
        pub const DATA_SIZE: Field = Field::new(0xffff, 0);
        pub const ROM_SW_RETURN_DATA_ENABLE: Field = Field::new(0x40000, 18);
    }
    pub mod ROM_SW_COMMAND {
        use super::Field;
        pub const ROM_SW_ADDRESS: Field = Field::new(0xffffff00, 8);
        pub const ROM_SW_INSTRUCTION: Field = Field::new(0xff, 0);
    }
    pub mod ROM_SW_DATA_1 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_10 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_11 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_12 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_13 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_14 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_15 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_16 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_17 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_18 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_19 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_2 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_20 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_21 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_22 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_23 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_24 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_25 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_26 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_27 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_28 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_29 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_3 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_30 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_31 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_32 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_33 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_34 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_35 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_36 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_37 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_38 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_39 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_4 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_40 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_41 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_42 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_43 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_44 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_45 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_46 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_47 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_48 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_49 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_5 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_50 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_51 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_52 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_53 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_54 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_55 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_56 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_57 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_58 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_59 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_6 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_60 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_61 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_62 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_63 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_64 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_7 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_8 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_DATA_9 {
        use super::Field;
        pub const ROM_SW_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod ROM_SW_STATUS {
        use super::Field;
        pub const ROM_SW_DONE: Field = Field::new(0x1, 0);
    }
    pub mod SCLK_DEEP_SLEEP_CNTL {
        use super::Field;
        pub const ALLOW_NBPSTATE_MASK: Field = Field::new(0x40000, 18);
        pub const AZ_BUSY_MASK: Field = Field::new(0x40000000, 30);
        pub const BIF_BUSY_MASK: Field = Field::new(0x80000, 19);
        pub const DEEP_SLEEP_ENTRY_MODE: Field = Field::new(0x8000000, 27);
        pub const DIV_ID: Field = Field::new(0x7, 0);
        pub const ENABLE_DS: Field = Field::new(0x80000000, 31);
        pub const FAST_EXIT_REQ_NBPSTATE: Field = Field::new(0x4000000, 26);
        pub const HYSTERESIS: Field = Field::new(0xfff0, 4);
        pub const MBUS2_ACTIVE_MASK: Field = Field::new(0x10000000, 28);
        pub const MC0SRBM_BUSY_MASK: Field = Field::new(0x200000, 21);
        pub const MC1SRBM_BUSY_MASK: Field = Field::new(0x400000, 22);
        pub const MC_ALLOW_MASK: Field = Field::new(0x800000, 23);
        pub const RAMP_DIS: Field = Field::new(0x8, 3);
        pub const SCLK_RUNNING_MASK: Field = Field::new(0x10000, 16);
        pub const SELF_REFRESH_MASK: Field = Field::new(0x20000, 17);
        pub const SELF_REFRESH_NLC_MASK: Field = Field::new(0x2000000, 25);
        pub const SMU_BUSY_MASK: Field = Field::new(0x1000000, 24);
        pub const UVD_BUSY_MASK: Field = Field::new(0x100000, 20);
        pub const VCE_BUSY_MASK: Field = Field::new(0x20000000, 29);
    }
    pub mod SCLK_DEEP_SLEEP_CNTL2 {
        use super::Field;
        pub const ACP_SMU_ALLOW_DSLEEP_STUTTER_MASK: Field = Field::new(0x200, 9);
        pub const DC_AZ_BUSY_MASK: Field = Field::new(0x100, 8);
        pub const HDP_BUSY_MASK: Field = Field::new(0x2, 1);
        pub const IDCT_BUSY_MASK: Field = Field::new(0x40, 6);
        pub const IH_SEM_BUSY_MASK: Field = Field::new(0x8, 3);
        pub const INOUT_CUSHION: Field = Field::new(0xff000000, 24);
        pub const PDMA_BUSY_MASK: Field = Field::new(0x10, 4);
        pub const RLC_BUSY_MASK: Field = Field::new(0x1, 0);
        pub const RLC_SMU_GFXCLK_OFF_MASK: Field = Field::new(0x4000, 14);
        pub const ROM_BUSY_MASK: Field = Field::new(0x4, 2);
        pub const SAM_CG_MC_STAT_BUSY_MASK: Field = Field::new(0x1000, 12);
        pub const SAM_CG_STATUS_BUSY_MASK: Field = Field::new(0x2000, 13);
        pub const SDMA_BUSY_MASK: Field = Field::new(0x80, 7);
        pub const SHALLOW_DIV_ID: Field = Field::new(0xe00000, 21);
        pub const UVD_CG_MC_STAT_BUSY_MASK: Field = Field::new(0x400, 10);
        pub const VCE_CG_MC_STAT_BUSY_MASK: Field = Field::new(0x800, 11);
    }
    pub mod SCLK_DEEP_SLEEP_CNTL3 {
        use super::Field;
        pub const GRBM_0_SMU_BUSY_MASK: Field = Field::new(0x1, 0);
        pub const GRBM_10_SMU_BUSY_MASK: Field = Field::new(0x400, 10);
        pub const GRBM_11_SMU_BUSY_MASK: Field = Field::new(0x800, 11);
        pub const GRBM_12_SMU_BUSY_MASK: Field = Field::new(0x1000, 12);
        pub const GRBM_13_SMU_BUSY_MASK: Field = Field::new(0x2000, 13);
        pub const GRBM_14_SMU_BUSY_MASK: Field = Field::new(0x4000, 14);
        pub const GRBM_15_SMU_BUSY_MASK: Field = Field::new(0x8000, 15);
        pub const GRBM_1_SMU_BUSY_MASK: Field = Field::new(0x2, 1);
        pub const GRBM_2_SMU_BUSY_MASK: Field = Field::new(0x4, 2);
        pub const GRBM_3_SMU_BUSY_MASK: Field = Field::new(0x8, 3);
        pub const GRBM_4_SMU_BUSY_MASK: Field = Field::new(0x10, 4);
        pub const GRBM_5_SMU_BUSY_MASK: Field = Field::new(0x20, 5);
        pub const GRBM_6_SMU_BUSY_MASK: Field = Field::new(0x40, 6);
        pub const GRBM_7_SMU_BUSY_MASK: Field = Field::new(0x80, 7);
        pub const GRBM_8_SMU_BUSY_MASK: Field = Field::new(0x100, 8);
        pub const GRBM_9_SMU_BUSY_MASK: Field = Field::new(0x200, 9);
    }
    pub mod SCLK_DEEP_SLEEP_MISC_CNTL {
        use super::Field;
        pub const DPM_DS_DIV_ID: Field = Field::new(0x7, 0);
        pub const DPM_SS_DIV_ID: Field = Field::new(0x38, 3);
        pub const OCP_DS_DIV_ID: Field = Field::new(0xe0000, 17);
        pub const OCP_ENABLE: Field = Field::new(0x10000, 16);
        pub const OCP_SS_DIV_ID: Field = Field::new(0x700000, 20);
    }
    pub mod SCLK_MIN_DIV {
        use super::Field;
        pub const FRACV: Field = Field::new(0xfff, 0);
        pub const INTV: Field = Field::new(0x7f000, 12);
    }
    pub mod SCLK_PWRMGT_CNTL {
        use super::Field;
        pub const AUTO_SCLK_PULSE_SKIP: Field = Field::new(0x8000, 15);
        pub const DYNAMIC_PM_EN: Field = Field::new(0x200000, 21);
        pub const DYN_LIGHT_SLEEP_EN: Field = Field::new(0x4000, 14);
        pub const LIGHT_SLEEP_COUNTER: Field = Field::new(0x1f0000, 16);
        pub const RESET_BUSY_CNT: Field = Field::new(0x10, 4);
        pub const RESET_SCLK_CNT: Field = Field::new(0x20, 5);
        pub const SCLK_PWRMGT_OFF: Field = Field::new(0x1, 0);
    }
    pub mod SE_CAC_CGTT_CLK_CTRL {
        use super::Field;
        pub const OFF_HYSTERESIS: Field = Field::new(0xff0, 4);
        pub const ON_DELAY: Field = Field::new(0xf, 0);
        pub const SOFT_OVERRIDE_DYN: Field = Field::new(0x40000000, 30);
        pub const SOFT_OVERRIDE_REG: Field = Field::new(0x80000000, 31);
    }
    pub mod SMC_IND_ACCESS_CNTL {
        use super::Field;
        pub const AUTO_INCREMENT_IND_0: Field = Field::new(0x1, 0);
        pub const AUTO_INCREMENT_IND_1: Field = Field::new(0x2, 1);
        pub const AUTO_INCREMENT_IND_10: Field = Field::new(0x400, 10);
        pub const AUTO_INCREMENT_IND_11: Field = Field::new(0x800, 11);
        pub const AUTO_INCREMENT_IND_12: Field = Field::new(0x1000, 12);
        pub const AUTO_INCREMENT_IND_13: Field = Field::new(0x2000, 13);
        pub const AUTO_INCREMENT_IND_14: Field = Field::new(0x4000, 14);
        pub const AUTO_INCREMENT_IND_15: Field = Field::new(0x8000, 15);
        pub const AUTO_INCREMENT_IND_2: Field = Field::new(0x4, 2);
        pub const AUTO_INCREMENT_IND_3: Field = Field::new(0x8, 3);
        pub const AUTO_INCREMENT_IND_4: Field = Field::new(0x10, 4);
        pub const AUTO_INCREMENT_IND_5: Field = Field::new(0x20, 5);
        pub const AUTO_INCREMENT_IND_6: Field = Field::new(0x40, 6);
        pub const AUTO_INCREMENT_IND_7: Field = Field::new(0x80, 7);
        pub const AUTO_INCREMENT_IND_8: Field = Field::new(0x100, 8);
        pub const AUTO_INCREMENT_IND_9: Field = Field::new(0x200, 9);
    }
    pub mod SMC_IND_DATA {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_DATA_0 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_DATA_1 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_DATA_2 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_DATA_3 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_DATA_4 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_DATA_5 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_DATA_6 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_DATA_7 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_INDEX {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_INDEX_0 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_INDEX_1 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_INDEX_2 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_INDEX_3 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_INDEX_4 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_INDEX_5 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_INDEX_6 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_IND_INDEX_7 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MESSAGE_0 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MESSAGE_1 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MESSAGE_10 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MESSAGE_11 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MESSAGE_2 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MESSAGE_3 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MESSAGE_4 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MESSAGE_5 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MESSAGE_6 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MESSAGE_7 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MESSAGE_8 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MESSAGE_9 {
        use super::Field;
        pub const SMC_MSG: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_MSG_ARG_0 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MSG_ARG_1 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MSG_ARG_10 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MSG_ARG_11 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MSG_ARG_2 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MSG_ARG_3 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MSG_ARG_4 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MSG_ARG_5 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MSG_ARG_6 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MSG_ARG_7 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MSG_ARG_8 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_MSG_ARG_9 {
        use super::Field;
        pub const SMC_MSG_ARG: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_PC_C {
        use super::Field;
        pub const smc_pc_c: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_RESP_0 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_RESP_1 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_RESP_10 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_RESP_11 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_RESP_2 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_RESP_3 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_RESP_4 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_RESP_5 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_RESP_6 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_RESP_7 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_RESP_8 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_RESP_9 {
        use super::Field;
        pub const SMC_RESP: Field = Field::new(0xffff, 0);
    }
    pub mod SMC_SCRATCH9 {
        use super::Field;
        pub const SCRATCH_VALUE: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_SYSCON_CLOCK_CNTL_0 {
        use super::Field;
        pub const auto_cg_en: Field = Field::new(0x2, 1);
        pub const auto_cg_timeout: Field = Field::new(0xffff00, 8);
        pub const ck_disable: Field = Field::new(0x1, 0);
        pub const cken: Field = Field::new(0x1000000, 24);
    }
    pub mod SMC_SYSCON_CLOCK_CNTL_1 {
        use super::Field;
        pub const auto_ck_disable: Field = Field::new(0x1, 0);
    }
    pub mod SMC_SYSCON_CLOCK_CNTL_2 {
        use super::Field;
        pub const wake_on_irq: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_SYSCON_MISC_CNTL {
        use super::Field;
        pub const dma_no_outstanding: Field = Field::new(0x2, 1);
    }
    pub mod SMC_SYSCON_MSG_ARG_0 {
        use super::Field;
        pub const smc_msg_arg: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMC_SYSCON_RESET_CNTL {
        use super::Field;
        pub const RegReset: Field = Field::new(0x40000000, 30);
        pub const rst_reg: Field = Field::new(0x1, 0);
        pub const srbm_soft_rst_override: Field = Field::new(0x2, 1);
    }
    pub mod SMU_EFUSE_0 {
        use super::Field;
        pub const EFUSE_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_FIRMWARE {
        use super::Field;
        pub const SMU_IN_PROG: Field = Field::new(0x1, 0);
        pub const SMU_MODE: Field = Field::new(0x10000, 16);
        pub const SMU_RD_DONE: Field = Field::new(0x6, 1);
        pub const SMU_SEL: Field = Field::new(0x20000, 17);
        pub const SMU_SRAM_RD_BLOCK_EN: Field = Field::new(0x8, 3);
        pub const SMU_SRAM_WR_BLOCK_EN: Field = Field::new(0x10, 4);
        pub const SMU_counter: Field = Field::new(0xf00, 8);
    }
    pub mod SMU_IND_DATA_0 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_DATA_1 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_DATA_2 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_DATA_3 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_DATA_4 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_DATA_5 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_DATA_6 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_DATA_7 {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_INDEX_0 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_INDEX_1 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_INDEX_2 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_INDEX_3 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_INDEX_4 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_INDEX_5 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_INDEX_6 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_IND_INDEX_7 {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_INPUT_DATA {
        use super::Field;
        pub const AUTO_START: Field = Field::new(0x80000000, 31);
        pub const START_ADDR: Field = Field::new(0x7fffffff, 0);
    }
    pub mod SMU_MAIN_PLL_OP_FREQ {
        use super::Field;
        pub const PLL_OP_FREQ: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_0 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_1 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_10 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_100 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_101 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_102 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_103 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_104 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_105 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_106 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_107 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_108 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_109 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_11 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_110 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_111 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_112 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_113 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_114 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_115 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_116 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_117 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_118 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_119 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_12 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_120 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_121 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_122 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_123 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_124 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_125 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_126 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_127 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_13 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_14 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_15 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_16 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_17 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_18 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_19 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_2 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_20 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_21 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_22 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_23 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_24 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_25 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_26 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_27 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_28 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_29 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_3 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_30 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_31 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_32 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_33 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_34 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_35 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_36 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_37 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_38 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_39 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_4 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_40 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_41 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_42 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_43 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_44 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_45 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_46 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_47 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_48 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_49 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_5 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_50 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_51 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_52 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_53 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_54 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_55 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_56 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_57 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_58 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_59 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_6 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_60 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_61 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_62 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_63 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_64 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_65 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_66 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_67 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_68 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_69 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_7 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_70 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_71 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_72 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_73 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_74 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_75 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_76 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_77 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_78 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_79 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_8 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_80 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_81 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_82 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_83 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_84 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_85 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_86 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_87 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_88 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_89 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_9 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_90 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_91 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_92 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_93 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_94 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_95 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_96 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_97 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_98 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_PM_STATUS_99 {
        use super::Field;
        pub const DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_SMC_IND_DATA {
        use super::Field;
        pub const SMC_IND_DATA: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_SMC_IND_INDEX {
        use super::Field;
        pub const SMC_IND_ADDR: Field = Field::new(0xffffffff, 0);
    }
    pub mod SMU_STATUS {
        use super::Field;
        pub const SMU_DONE: Field = Field::new(0x1, 0);
        pub const SMU_PASS: Field = Field::new(0x2, 1);
    }
    pub mod SOFT_REGISTERS_TABLE_1 {
        use super::Field;
        pub const RefClockFrequency: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_10 {
        use super::Field;
        pub const G5TrainTime: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_11 {
        use super::Field;
        pub const DelayMpllPwron: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_12 {
        use super::Field;
        pub const VoltageChangeTimeout: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_13 {
        use super::Field;
        pub const HandshakeDisables: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_14 {
        use super::Field;
        pub const DisplayPhy1Config: Field = Field::new(0xff000000, 24);
        pub const DisplayPhy2Config: Field = Field::new(0xff0000, 16);
        pub const DisplayPhy3Config: Field = Field::new(0xff00, 8);
        pub const DisplayPhy4Config: Field = Field::new(0xff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_15 {
        use super::Field;
        pub const DisplayPhy5Config: Field = Field::new(0xff000000, 24);
        pub const DisplayPhy6Config: Field = Field::new(0xff0000, 16);
        pub const DisplayPhy7Config: Field = Field::new(0xff00, 8);
        pub const DisplayPhy8Config: Field = Field::new(0xff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_16 {
        use super::Field;
        pub const AverageGraphicsActivity: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_17 {
        use super::Field;
        pub const AverageMemoryActivity: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_18 {
        use super::Field;
        pub const AverageGioActivity: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_19 {
        use super::Field;
        pub const LClkDpmEnabledLevels: Field = Field::new(0xff00, 8);
        pub const MClkDpmEnabledLevels: Field = Field::new(0xff0000, 16);
        pub const PCIeDpmEnabledLevels: Field = Field::new(0xff, 0);
        pub const SClkDpmEnabledLevels: Field = Field::new(0xff000000, 24);
    }
    pub mod SOFT_REGISTERS_TABLE_2 {
        use super::Field;
        pub const PmTimerPeriod: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_20 {
        use super::Field;
        pub const ACPDpmEnabledLevels: Field = Field::new(0xff00, 8);
        pub const SAMUDpmEnabledLevels: Field = Field::new(0xff0000, 16);
        pub const UVDDpmEnabledLevels: Field = Field::new(0xff000000, 24);
        pub const VCEDpmEnabledLevels: Field = Field::new(0xff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_21 {
        use super::Field;
        pub const DRAM_LOG_ADDR_H: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_22 {
        use super::Field;
        pub const DRAM_LOG_ADDR_L: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_23 {
        use super::Field;
        pub const DRAM_LOG_PHY_ADDR_H: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_24 {
        use super::Field;
        pub const DRAM_LOG_PHY_ADDR_L: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_25 {
        use super::Field;
        pub const DRAM_LOG_BUFF_SIZE: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_26 {
        use super::Field;
        pub const UlvEnterCount: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_27 {
        use super::Field;
        pub const UlvTime: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_28 {
        use super::Field;
        pub const UcodeLoadStatus: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_29 {
        use super::Field;
        pub const Reserved_0: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_3 {
        use super::Field;
        pub const FeatureEnables: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_30 {
        use super::Field;
        pub const Reserved_1: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_4 {
        use super::Field;
        pub const PreVBlankGap: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_5 {
        use super::Field;
        pub const VBlankTimeout: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_6 {
        use super::Field;
        pub const TrainTimeGap: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_7 {
        use super::Field;
        pub const MvddSwitchTime: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_8 {
        use super::Field;
        pub const LongestAcpiTrainTime: Field = Field::new(0xffffffff, 0);
    }
    pub mod SOFT_REGISTERS_TABLE_9 {
        use super::Field;
        pub const AcpiDelay: Field = Field::new(0xffffffff, 0);
    }
    pub mod SPLL_CNTL_MODE {
        use super::Field;
        pub const SPLL_CTLREQ_DLY_CNT: Field = Field::new(0xff000, 12);
        pub const SPLL_ENSAT: Field = Field::new(0x10, 4);
        pub const SPLL_FASTEN: Field = Field::new(0x8, 3);
        pub const SPLL_LEGACY_PDIV: Field = Field::new(0x2, 1);
        pub const SPLL_RESET_EN: Field = Field::new(0x10000000, 28);
        pub const SPLL_SW_DIR_CONTROL: Field = Field::new(0x1, 0);
        pub const SPLL_TEST: Field = Field::new(0x4, 2);
        pub const SPLL_TEST_CLK_EXT_DIV: Field = Field::new(0xc00, 10);
        pub const SPLL_VCO_MODE: Field = Field::new(0x60000000, 29);
    }
    pub mod TARGET_AND_CURRENT_PROFILE_INDEX {
        use super::Field;
        pub const CURRENT_STATE: Field = Field::new(0xf0, 4);
        pub const CURR_LCLK_INDEX: Field = Field::new(0x1c000000, 26);
        pub const CURR_MCLK_INDEX: Field = Field::new(0xf00, 8);
        pub const CURR_SCLK_INDEX: Field = Field::new(0x1f0000, 16);
        pub const TARGET_STATE: Field = Field::new(0xf, 0);
        pub const TARG_LCLK_INDEX: Field = Field::new(0xe0000000, 29);
        pub const TARG_MCLK_INDEX: Field = Field::new(0xf000, 12);
        pub const TARG_SCLK_INDEX: Field = Field::new(0x3e00000, 21);
    }
    pub mod TARGET_AND_CURRENT_PROFILE_INDEX_1 {
        use super::Field;
        pub const CURR_MVDD_INDEX: Field = Field::new(0xf00, 8);
        pub const CURR_PCIE_INDEX: Field = Field::new(0xf000000, 24);
        pub const CURR_VDDCI_INDEX: Field = Field::new(0xf, 0);
        pub const CURR_VDDC_INDEX: Field = Field::new(0xf0000, 16);
        pub const TARG_MVDD_INDEX: Field = Field::new(0xf000, 12);
        pub const TARG_PCIE_INDEX: Field = Field::new(0xf0000000, 28);
        pub const TARG_VDDCI_INDEX: Field = Field::new(0xf0, 4);
        pub const TARG_VDDC_INDEX: Field = Field::new(0xf00000, 20);
    }
    pub mod TDC_MV_AVERAGE {
        use super::Field;
        pub const IDD: Field = Field::new(0xffff, 0);
        pub const IDDC: Field = Field::new(0xffff0000, 16);
    }
    pub mod TDC_STATUS {
        use super::Field;
        pub const VDDC_Boost: Field = Field::new(0xff0000, 16);
        pub const VDDC_Throttle: Field = Field::new(0xff000000, 24);
        pub const VDD_Boost: Field = Field::new(0xff, 0);
        pub const VDD_Throttle: Field = Field::new(0xff00, 8);
    }
    pub mod TDC_VRM_LIMIT {
        use super::Field;
        pub const IDD: Field = Field::new(0xffff, 0);
        pub const IDDC: Field = Field::new(0xffff0000, 16);
    }
    pub mod THM_CLK_CNTL {
        use super::Field;
        pub const CMON_CLK_SEL: Field = Field::new(0xff, 0);
        pub const CTF_CLK_SHUTOFF_EN: Field = Field::new(0x10000, 16);
        pub const TMON_CLK_SEL: Field = Field::new(0xff00, 8);
    }
    pub mod THM_TMON0_DEBUG {
        use super::Field;
        pub const DEBUG_RDI: Field = Field::new(0x1f, 0);
        pub const DEBUG_Z: Field = Field::new(0xffe0, 5);
    }
    pub mod THM_TMON0_INT_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL0_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL10_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL11_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL12_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL13_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL14_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL15_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL1_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL2_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL3_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL4_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL5_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL6_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL7_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL8_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIL9_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR0_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR10_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR11_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR12_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR13_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR14_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR15_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR1_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR2_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR3_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR4_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR5_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR6_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR7_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR8_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_RDIR9_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON0_STATUS {
        use super::Field;
        pub const CURRENT_RDI: Field = Field::new(0x1f, 0);
        pub const MEAS_DONE: Field = Field::new(0x20, 5);
    }
    pub mod THM_TMON1_DEBUG {
        use super::Field;
        pub const DEBUG_RDI: Field = Field::new(0x1f, 0);
        pub const DEBUG_Z: Field = Field::new(0xffe0, 5);
    }
    pub mod THM_TMON1_INT_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL0_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL10_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL11_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL12_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL13_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL14_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL15_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL1_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL2_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL3_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL4_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL5_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL6_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL7_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL8_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIL9_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR0_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR10_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR11_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR12_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR13_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR14_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR15_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR1_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR2_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR3_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR4_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR5_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR6_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR7_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR8_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_RDIR9_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON1_STATUS {
        use super::Field;
        pub const CURRENT_RDI: Field = Field::new(0x1f, 0);
        pub const MEAS_DONE: Field = Field::new(0x20, 5);
    }
    pub mod THM_TMON2_CSR_RD {
        use super::Field;
        pub const READ_DATA: Field = Field::new(0xfff, 0);
    }
    pub mod THM_TMON2_CSR_WR {
        use super::Field;
        pub const CSR_ADDR: Field = Field::new(0xffc, 2);
        pub const CSR_READ: Field = Field::new(0x2, 1);
        pub const CSR_WRITE: Field = Field::new(0x1, 0);
        pub const SPARE: Field = Field::new(0x1000000, 24);
        pub const WRITE_DATA: Field = Field::new(0xfff000, 12);
    }
    pub mod THM_TMON2_CTRL {
        use super::Field;
        pub const BGADJ: Field = Field::new(0x1fe, 1);
        pub const BGADJ_MODE: Field = Field::new(0x200, 9);
        pub const DEBUG_MODE: Field = Field::new(0x1000, 12);
        pub const EN_CFG_SERDES: Field = Field::new(0x2000, 13);
        pub const INT_MEAS_EN: Field = Field::new(0x800, 11);
        pub const POWER_DOWN: Field = Field::new(0x1, 0);
        pub const TMON_PAUSE: Field = Field::new(0x400, 10);
    }
    pub mod THM_TMON2_CTRL2 {
        use super::Field;
        pub const RDIL_PRESENT: Field = Field::new(0xffff, 0);
        pub const RDIR_PRESENT: Field = Field::new(0xffff0000, 16);
    }
    pub mod THM_TMON2_DEBUG {
        use super::Field;
        pub const DEBUG_RDI: Field = Field::new(0x1f, 0);
        pub const DEBUG_Z: Field = Field::new(0xffe0, 5);
    }
    pub mod THM_TMON2_INT_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL0_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL10_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL11_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL12_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL13_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL14_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL15_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL1_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL2_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL3_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL4_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL5_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL6_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL7_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL8_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIL9_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR0_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR10_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR11_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR12_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR13_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR14_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR15_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR1_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR2_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR3_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR4_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR5_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR6_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR7_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR8_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_RDIR9_DATA {
        use super::Field;
        pub const TEMP: Field = Field::new(0xfff000, 12);
        pub const VALID: Field = Field::new(0x800, 11);
        pub const Z: Field = Field::new(0x7ff, 0);
    }
    pub mod THM_TMON2_STATUS {
        use super::Field;
        pub const CURRENT_RDI: Field = Field::new(0x1f, 0);
        pub const MEAS_DONE: Field = Field::new(0x20, 5);
    }
    pub mod VDDGFX_IDLE_CONTROL {
        use super::Field;
        pub const FORCE_VDDGFX_IDLE_EXIT: Field = Field::new(0x4, 2);
        pub const SMC_VDDGFX_IDLE_STATE: Field = Field::new(0x8, 3);
        pub const VDDGFX_IDLE_DETECT: Field = Field::new(0x2, 1);
        pub const VDDGFX_IDLE_EN: Field = Field::new(0x1, 0);
    }
    pub mod VDDGFX_IDLE_EXIT {
        use super::Field;
        pub const BIF_EXIT_REQ: Field = Field::new(0x1, 0);
    }
    pub mod VDDGFX_IDLE_PARAMETER {
        use super::Field;
        pub const VDDGFX_IDLE_THRESHOLD: Field = Field::new(0xffff, 0);
        pub const VDDGFX_IDLE_THRESHOLD_UNIT: Field = Field::new(0xf0000, 16);
    }
}
