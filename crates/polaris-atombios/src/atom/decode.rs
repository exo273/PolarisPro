// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Decodificación lineal de una tabla de comandos, sin ejecutarla.
//!
//! Recorre la tabla instrucción por instrucción con las mismas longitudes que usa el
//! intérprete. Sirve para comprobar, sin hardware, que el decodificador entiende toda
//! una ROM: si una longitud estuviera mal, el recorrido se saldría de la tabla.

use super::*;

/// Una instrucción decodificada.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Insn {
    /// Offset en la ROM.
    pub at: usize,
    pub code: u8,
    pub op: Option<Op>,
    pub len: usize,
}

/// Cabecera de una tabla de comandos.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TableInfo {
    pub base: usize,
    /// `usStructureSize`: bytes de la tabla, cabecera incluida.
    pub size: usize,
    pub ws: u8,
    pub ps: u8,
}

pub fn table_info(rom: Rom<'_>, base: usize) -> Result<TableInfo, Error> {
    Ok(TableInfo {
        base,
        size: usize::from(rom.u16(base + ATOM_CT_SIZE_PTR)?),
        ws: rom.u8(base + ATOM_CT_WS_PTR)?,
        ps: rom.u8(base + ATOM_CT_PS_PTR)? & ATOM_CT_PS_MASK,
    })
}

/// Longitud de la instrucción en `at` (opcode incluido).
pub fn insn_len(rom: Rom<'_>, at: usize) -> Result<Insn, Error> {
    let code = rom.u8(at)?;
    let op = op(code);
    let p = at + 1;
    let attr = || rom.u8(p);
    let src = |a: u8| src_len(a & 7, (a >> 3) & 7);
    let dst = |arg: u8, a: u8| src_len(arg, dst_align(a));
    let len = 1 + match op {
        None | Some(Op::Eot | Op::Nop | Op::Beep | Op::Repeat | Op::SaveReg | Op::RestoreReg) => 0,
        Some(
            Op::Move(arg)
            | Op::And(arg)
            | Op::Or(arg)
            | Op::Xor(arg)
            | Op::Add(arg)
            | Op::Sub(arg)
            | Op::Mul(arg)
            | Op::Div(arg)
            | Op::Mul32(arg)
            | Op::Div32(arg)
            | Op::Compare(arg)
            | Op::Test(arg)
            | Op::Shl(arg)
            | Op::Shr(arg),
        ) => {
            let a = attr()?;
            1 + dst(arg, a) + src(a)
        }
        Some(Op::Mask(arg)) => {
            let a = attr()?;
            1 + dst(arg, a) + src_len(ARG_IMM, (a >> 3) & 7) + src(a)
        }
        Some(Op::ShiftLeft(arg) | Op::ShiftRight(arg)) => {
            let a = attr()? & 0x38;
            let a = a | (DEF_DST[usize::from(a >> 3)] << 6);
            1 + dst(arg, a) + 1
        }
        Some(Op::Clear(arg)) => {
            let a = attr()? & 0x38;
            let a = a | (DEF_DST[usize::from(a >> 3)] << 6);
            1 + dst(arg, a)
        }
        Some(Op::SetPort(0)) => 2,
        Some(Op::SetPort(_)) => 1,
        Some(Op::SetRegBlock | Op::Jump(_)) => 2,
        Some(Op::SetFbBase) => 1 + src(attr()?),
        Some(
            Op::DelayMs | Op::DelayUs | Op::CallTable | Op::PostCard | Op::Debug | Op::SetDataBlock,
        ) => 1,
        Some(Op::ProcessDs) => 2 + usize::from(rom.u16(p)?),
        Some(Op::Switch) => {
            let a = attr()?;
            let mut q = p + 1 + src(a);
            let case = src_len(ARG_IMM, (a >> 3) & 7);
            loop {
                if rom.u16(q)? == ATOM_CASE_END {
                    q += 2;
                    break;
                }
                if rom.u8(q)? != ATOM_CASE_MAGIC {
                    // atom.c dice "Bad case" y sigue desde aquí.
                    break;
                }
                q += 1 + case + 2;
            }
            q - p
        }
    };
    Ok(Insn { at, code, op, len })
}

/// Resultado de recorrer una tabla entera.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Walk {
    pub insns: usize,
    /// EOT (y opcode 0) encontrados: el código puede seguir después, alcanzado por saltos.
    pub eots: usize,
    /// Destinos de salto que caen fuera de la tabla o no empiezan una instrucción.
    pub bad_jumps: usize,
    /// Opcodes que el intérprete trata como "no implementado".
    pub unimplemented: usize,
    /// Tablas a las que llama (CALL_TABLE), como máscara de bits por índice.
    pub calls: u128,
    /// Opcodes usados, como máscara de bits.
    pub opcodes: u128,
}

/// Recorre la tabla en orden de principio a fin, sin seguir saltos. Falla si una
/// instrucción se pasa del final de la tabla: eso indicaría una longitud mal calculada.
pub fn walk(rom: Rom<'_>, base: usize) -> Result<Walk, Error> {
    let info = table_info(rom, base)?;
    let code = base + ATOM_CT_CODE_PTR;
    let end = base + info.size;
    let mut at = code;
    let mut w = Walk::default();
    // Inicio de cada instrucción, para validar los destinos de salto (tablas < 64 KiB).
    let mut starts = [0u64; 1024];
    let mut targets = [0u16; 512];
    let mut ntargets = 0;
    while at < end {
        let i = insn_len(rom, at)?;
        let rel = at - base;
        if rel / 64 < starts.len() {
            starts[rel / 64] |= 1 << (rel % 64);
        }
        w.insns += 1;
        w.opcodes |= 1u128 << (i.code & 127);
        match i.op {
            None | Some(Op::Eot) => w.eots += 1,
            Some(Op::Jump(_)) => {
                let t = rom.u16(at + 1)?;
                if ntargets < targets.len() {
                    targets[ntargets] = t;
                    ntargets += 1;
                }
            }
            Some(Op::CallTable) => w.calls |= 1u128 << (rom.u8(at + 1)? & 127),
            Some(Op::Repeat | Op::SaveReg | Op::RestoreReg) => w.unimplemented += 1,
            _ => {}
        }
        at += i.len;
    }
    if at != end {
        return Err(Error::OutOfBounds(at));
    }
    for &t in &targets[..ntargets] {
        let t = usize::from(t);
        let ok = t >= ATOM_CT_CODE_PTR && t < info.size && starts[t / 64] & (1 << (t % 64)) != 0;
        w.bad_jumps += usize::from(!ok);
    }
    Ok(w)
}
