// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Intérprete de las tablas de comandos de AtomBIOS (fase 3.4).
//!
//! Sigue `drivers/gpu/drm/amd/amdgpu/atom.c` de Linux (MIT, Copyright 2008 Advanced
//! Micro Devices, Inc.; autor Stanislaw Skowronek) instrucción por instrucción, incluidas
//! sus rarezas, para que el hardware vea lo mismo que con amdgpu. Diferencias:
//!
//! - toda lectura de la ROM comprueba límites y da [`ExecError`] en vez de leer fuera;
//! - un bucle sin fin se corta por cantidad de instrucciones ([`Interpreter::max_ops`])
//!   en vez de por tiempo;
//! - `no_std` y sin `alloc`: el espacio de trabajo (WS) vive en la pila, 256 dwords.
//!
//! El acceso al hardware lo da quien llama, con [`Card`].

pub mod decode;
mod exec;

use crate::{Error, Rom};

/// Lo que el intérprete necesita del hardware. Los índices de registro son en dwords.
pub trait Card {
    fn reg_read(&mut self, reg: u32) -> u32;
    fn reg_write(&mut self, reg: u32, value: u32);
    /// amdgpu no implementa PLL ni MC indirectos en VI: lee 0 (`cail_pll_read`).
    fn pll_read(&mut self, _reg: u32) -> u32 {
        0
    }
    fn pll_write(&mut self, _reg: u32, _value: u32) {}
    fn mc_read(&mut self, _reg: u32) -> u32 {
        0
    }
    fn mc_write(&mut self, _reg: u32, _value: u32) {}
    fn delay_us(&mut self, us: u32);
}

// Constantes de atom.h.
const ATOM_ROM_TABLE_PTR: usize = 0x48;
const ATOM_ROM_CMD_PTR: usize = 0x1e;
const ATOM_ROM_DATA_PTR: usize = 0x20;
const ATOM_DATA_IIO_PTR: usize = 0x32;
const ATOM_DATA_FWI_PTR: usize = 0xc;
const ATOM_FWI_DEFSCLK_PTR: usize = 8;
const ATOM_FWI_DEFMCLK_PTR: usize = 0xc;
/// Índice de ASIC_Init en la lista de tablas de comandos.
pub const ATOM_CMD_INIT: u8 = 0;
pub(crate) const ATOM_CT_SIZE_PTR: usize = 0;
pub(crate) const ATOM_CT_WS_PTR: usize = 4;
pub(crate) const ATOM_CT_PS_PTR: usize = 5;
pub(crate) const ATOM_CT_PS_MASK: u8 = 0x7f;
pub(crate) const ATOM_CT_CODE_PTR: usize = 6;
pub(crate) const ATOM_CASE_MAGIC: u8 = 0x63;
pub(crate) const ATOM_CASE_END: u16 = 0x5a5a;
const ATOM_EXECUTE_MAX_DEPTH: u32 = 32;
/// Tablas de comandos en la lista maestra (`ATOM_MASTER_LIST_OF_COMMAND_TABLES`).
pub const COMMAND_TABLES: u8 = 81;

pub(crate) const ARG_REG: u8 = 0;
pub(crate) const ARG_PS: u8 = 1;
pub(crate) const ARG_WS: u8 = 2;
pub(crate) const ARG_FB: u8 = 3;
pub(crate) const ARG_ID: u8 = 4;
pub(crate) const ARG_IMM: u8 = 5;
pub(crate) const ARG_PLL: u8 = 6;
pub(crate) const ARG_MC: u8 = 7;

pub(crate) const SRC_DWORD: u8 = 0;

pub(crate) const ARG_MASK: [u32; 8] = [
    0xffff_ffff,
    0xffff,
    0xff_ff00,
    0xffff_0000,
    0xff,
    0xff00,
    0xff_0000,
    0xff00_0000,
];
pub(crate) const ARG_SHIFT: [u32; 8] = [0, 0, 8, 16, 0, 8, 16, 24];
pub(crate) const DST_TO_SRC: [[u8; 4]; 8] = [
    [0, 0, 0, 0],
    [1, 2, 3, 0],
    [1, 2, 3, 0],
    [1, 2, 3, 0],
    [4, 5, 6, 7],
    [4, 5, 6, 7],
    [4, 5, 6, 7],
    [4, 5, 6, 7],
];
pub(crate) const DEF_DST: [u8; 8] = [0, 0, 1, 2, 0, 1, 2, 3];

/// Alineación del destino codificada como alineación de fuente (`atom_dst_to_src`).
pub(crate) fn dst_align(attr: u8) -> u8 {
    DST_TO_SRC[usize::from((attr >> 3) & 7)][usize::from((attr >> 6) & 3)]
}

/// Bytes que ocupa un operando de fuente con este `arg` y esta alineación.
pub(crate) fn src_len(arg: u8, align: u8) -> usize {
    match arg {
        ARG_REG | ARG_ID => 2,
        ARG_PS | ARG_WS | ARG_FB | ARG_PLL | ARG_MC => 1,
        _ => match align {
            SRC_DWORD => 4,
            1..=3 => 2,
            _ => 1,
        },
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cond {
    Always,
    Equal,
    Below,
    Above,
    BelowOrEqual,
    AboveOrEqual,
    NotEqual,
}

/// Qué hace cada opcode (`opcode_table` de atom.c). El número es el `arg` de destino.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op {
    Move(u8),
    And(u8),
    Or(u8),
    ShiftLeft(u8),
    ShiftRight(u8),
    Mul(u8),
    Div(u8),
    Add(u8),
    Sub(u8),
    /// 0 = puerto ATI, 1 = PCI, 2 = SYSIO.
    SetPort(u8),
    SetRegBlock,
    SetFbBase,
    Compare(u8),
    Switch,
    Jump(Cond),
    Test(u8),
    DelayMs,
    DelayUs,
    CallTable,
    Repeat,
    Clear(u8),
    Nop,
    Eot,
    Mask(u8),
    PostCard,
    Beep,
    SaveReg,
    RestoreReg,
    SetDataBlock,
    Xor(u8),
    Shl(u8),
    Shr(u8),
    Debug,
    ProcessDs,
    Mul32(u8),
    Div32(u8),
}

/// Opcode 1..=126 a su operación. 0 y 127 o más terminan la tabla, como en atom.c.
pub fn op(code: u8) -> Option<Op> {
    // Los grupos de 6 opcodes usan estos destinos, en este orden.
    const SIX: [u8; 6] = [ARG_REG, ARG_PS, ARG_WS, ARG_FB, ARG_PLL, ARG_MC];
    let six = |base: u8| SIX[usize::from(code - base)];
    Some(match code {
        1..=6 => Op::Move(six(1)),
        7..=12 => Op::And(six(7)),
        13..=18 => Op::Or(six(13)),
        19..=24 => Op::ShiftLeft(six(19)),
        25..=30 => Op::ShiftRight(six(25)),
        31..=36 => Op::Mul(six(31)),
        37..=42 => Op::Div(six(37)),
        43..=48 => Op::Add(six(43)),
        49..=54 => Op::Sub(six(49)),
        55 => Op::SetPort(0),
        56 => Op::SetPort(1),
        57 => Op::SetPort(2),
        58 => Op::SetRegBlock,
        59 => Op::SetFbBase,
        60..=65 => Op::Compare(six(60)),
        66 => Op::Switch,
        67 => Op::Jump(Cond::Always),
        68 => Op::Jump(Cond::Equal),
        69 => Op::Jump(Cond::Below),
        70 => Op::Jump(Cond::Above),
        71 => Op::Jump(Cond::BelowOrEqual),
        72 => Op::Jump(Cond::AboveOrEqual),
        73 => Op::Jump(Cond::NotEqual),
        74..=79 => Op::Test(six(74)),
        80 => Op::DelayMs,
        81 => Op::DelayUs,
        82 => Op::CallTable,
        83 => Op::Repeat,
        84..=89 => Op::Clear(six(84)),
        90 => Op::Nop,
        91 => Op::Eot,
        92..=97 => Op::Mask(six(92)),
        98 => Op::PostCard,
        99 => Op::Beep,
        100 => Op::SaveReg,
        101 => Op::RestoreReg,
        102 => Op::SetDataBlock,
        103..=108 => Op::Xor(six(103)),
        109..=114 => Op::Shl(six(109)),
        115..=120 => Op::Shr(six(115)),
        121 => Op::Debug,
        122 => Op::ProcessDs,
        123 => Op::Mul32(ARG_PS),
        124 => Op::Mul32(ARG_WS),
        125 => Op::Div32(ARG_PS),
        126 => Op::Div32(ARG_WS),
        _ => return None,
    })
}

/// Cosas que Linux solo anota en el log antes de seguir. Se cuentan para revisarlas.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Warnings {
    pub ps_out_of_range: u32,
    pub ws_out_of_range: u32,
    pub fb_out_of_range: u32,
    pub unimplemented_io: u32,
    pub undefined_iio: u32,
    pub unimplemented_op: u32,
    pub bad_case: u32,
}

/// Fallos que detienen la ejecución.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExecError {
    Rom(Error),
    /// La tabla no existe en la ROM.
    MissingTable(u8),
    /// Más de 32 llamadas anidadas (`ATOM_EXECUTE_MAX_DEPTH`).
    TooDeep,
    /// Se llegó a `max_ops` instrucciones, probablemente un bucle que espera al
    /// hardware. Trae el offset en la ROM de la instrucción.
    TooManyOps(usize),
}

impl From<Error> for ExecError {
    fn from(e: Error) -> Self {
        ExecError::Rom(e)
    }
}

/// Estado global del intérprete (`struct atom_context`).
pub struct Interpreter<'a> {
    rom: Rom<'a>,
    cmd_table: usize,
    data_table: usize,
    iio: [u16; 256],
    scratch: &'a mut [u32],
    data_block: u16,
    fb_base: u32,
    divmul: [u32; 2],
    io_attr: u16,
    reg_block: u16,
    shift: u8,
    io_mode: u8,
    cs_equal: bool,
    cs_above: bool,
    depth: u32,
    ops: u64,
    /// Límite de instrucciones por `execute_table`, contando las tablas anidadas.
    pub max_ops: u64,
    pub warnings: Warnings,
}

/// Una tabla en ejecución (`atom_exec_context`).
pub(crate) struct Frame<'p> {
    pub(crate) ps: &'p mut [u32],
    pub(crate) ps_shift: usize,
    pub(crate) ws: [u32; 256],
    pub(crate) ws_size: usize,
    pub(crate) start: usize,
}

impl<'a> Interpreter<'a> {
    /// `amdgpu_atom_parse`. `scratch` es la memoria "FB" de la VBIOS: amdgpu reserva lo
    /// que pide `VRAM_UsageByFirmware`, o 20 KiB.
    pub fn new(image: &'a [u8], scratch: &'a mut [u32]) -> Result<Self, Error> {
        let rom = crate::AtomBios::new(image)?.rom();
        let base = usize::from(rom.u16(ATOM_ROM_TABLE_PTR)?);
        let cmd_table = usize::from(rom.u16(base + ATOM_ROM_CMD_PTR)?);
        let data_table = usize::from(rom.u16(base + ATOM_ROM_DATA_PTR)?);
        let mut it = Self {
            rom,
            cmd_table,
            data_table,
            iio: [0; 256],
            scratch,
            data_block: 0,
            fb_base: 0,
            divmul: [0; 2],
            io_attr: 0,
            reg_block: 0,
            shift: 0,
            io_mode: exec::IO_MM,
            cs_equal: false,
            cs_above: false,
            depth: 0,
            ops: 0,
            max_ops: 50_000_000,
            warnings: Warnings::default(),
        };
        let iio = usize::from(rom.u16(data_table + ATOM_DATA_IIO_PTR)?) + 4;
        it.index_iio(iio);
        Ok(it)
    }

    /// `atom_index_iio`: dónde empieza cada método de E/S indirecta.
    fn index_iio(&mut self, mut base: usize) {
        const IIO_START: u8 = 1;
        const IIO_END: u8 = 9;
        const IIO_LEN: [usize; 10] = [1, 2, 3, 3, 3, 3, 4, 4, 4, 3];
        while base + 1 < self.rom.len() && self.rom.u8(base).ok() == Some(IIO_START) {
            let index = usize::from(self.rom.u8(base + 1).unwrap_or(0));
            let start = base + 2;
            base += 2;
            loop {
                match self.rom.u8(base) {
                    Ok(IIO_END) => break,
                    Ok(op) if usize::from(op) < IIO_LEN.len() => base += IIO_LEN[usize::from(op)],
                    _ => return,
                }
            }
            self.iio[index] = start as u16;
            base += 3;
        }
    }

    pub fn rom(&self) -> Rom<'a> {
        self.rom
    }

    /// Instrucciones ejecutadas en la última llamada a [`Interpreter::execute_table`].
    pub fn ops(&self) -> u64 {
        self.ops
    }

    /// Offset en la ROM de la tabla de comandos `index`, o 0 si no existe.
    pub fn table_offset(&self, index: u8) -> Result<usize, Error> {
        Ok(usize::from(
            self.rom.u16(self.cmd_table + 4 + 2 * usize::from(index))?,
        ))
    }

    /// `amdgpu_atom_asic_init`: ASIC_Init con los relojes por defecto de FirmwareInfo.
    pub fn asic_init(&mut self, card: &mut dyn Card) -> Result<(), ExecError> {
        let hwi = usize::from(self.rom.u16(self.data_table + ATOM_DATA_FWI_PTR)?);
        let mut ps = [0u32; 16];
        ps[0] = self.rom.u32(hwi + ATOM_FWI_DEFSCLK_PTR)?;
        ps[1] = self.rom.u32(hwi + ATOM_FWI_DEFMCLK_PTR)?;
        if ps[0] == 0 || ps[1] == 0 {
            return Err(ExecError::Rom(Error::OutOfBounds(hwi)));
        }
        self.execute_table(card, ATOM_CMD_INIT, &mut ps)
    }

    /// `amdgpu_atom_execute_table`: reinicia el estado y ejecuta la tabla `index`.
    pub fn execute_table(
        &mut self,
        card: &mut dyn Card,
        index: u8,
        params: &mut [u32],
    ) -> Result<(), ExecError> {
        self.data_block = 0;
        self.reg_block = 0;
        self.fb_base = 0;
        self.io_mode = exec::IO_MM;
        self.divmul = [0; 2];
        self.ops = 0;
        self.execute_locked(card, index, params)
    }

    pub(crate) fn execute_locked(
        &mut self,
        card: &mut dyn Card,
        index: u8,
        params: &mut [u32],
    ) -> Result<(), ExecError> {
        let base = self.table_offset(index)?;
        if base == 0 {
            return Err(ExecError::MissingTable(index));
        }
        if self.depth >= ATOM_EXECUTE_MAX_DEPTH {
            return Err(ExecError::TooDeep);
        }
        self.depth += 1;
        let r = self.run(card, base, params);
        self.depth -= 1;
        r
    }

    fn run(
        &mut self,
        card: &mut dyn Card,
        base: usize,
        params: &mut [u32],
    ) -> Result<(), ExecError> {
        let rom = self.rom;
        let ws = usize::from(rom.u8(base + ATOM_CT_WS_PTR)?);
        let ps = rom.u8(base + ATOM_CT_PS_PTR)? & ATOM_CT_PS_MASK;
        let mut f = Frame {
            ps: params,
            ps_shift: usize::from(ps) / 4,
            ws: [0; 256],
            ws_size: ws,
            start: base,
        };
        let mut ptr = base + ATOM_CT_CODE_PTR;
        loop {
            let at = ptr;
            let code = rom.u8(ptr)?;
            ptr += 1;
            let Some(op) = op(code) else { return Ok(()) };
            self.ops += 1;
            if self.ops > self.max_ops {
                return Err(ExecError::TooManyOps(at));
            }
            if op == Op::Eot {
                return Ok(());
            }
            self.step(card, &mut f, op, &mut ptr)?;
        }
    }
}

#[cfg(test)]
mod tests;
