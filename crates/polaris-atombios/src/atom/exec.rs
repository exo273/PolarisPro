// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Operandos e instrucciones del intérprete: `atom_get_src_int`, `atom_put_dst` y los
//! `atom_op_*` de atom.c, en el mismo orden y con las mismas rarezas.

use super::*;

pub(crate) const IO_MM: u8 = 0;
const IO_PCI: u8 = 1;
const IO_SYSIO: u8 = 2;
const IO_IIO: u8 = 0x80;

const WS_QUOTIENT: u8 = 0x40;
const WS_REMAINDER: u8 = 0x41;
const WS_DATAPTR: u8 = 0x42;
const WS_SHIFT: u8 = 0x43;
const WS_OR_MASK: u8 = 0x44;
const WS_AND_MASK: u8 = 0x45;
const WS_FB_WINDOW: u8 = 0x46;
const WS_ATTRIBUTES: u8 = 0x47;
const WS_REGPTR: u8 = 0x48;

const IIO_NOP: u8 = 0;
const IIO_READ: u8 = 2;
const IIO_WRITE: u8 = 3;
const IIO_CLEAR: u8 = 4;
const IIO_SET: u8 = 5;
const IIO_MOVE_INDEX: u8 = 6;
const IIO_MOVE_ATTR: u8 = 7;
const IIO_MOVE_DATA: u8 = 8;
const IIO_END: u8 = 9;

/// Valor que atom.c usa para "sin leer".
const UNSET: u32 = 0xcdcd_cdcd;

/// `0xFFFFFFFF >> (32 - bits)`; con bits = 0 en C es comportamiento indefinido.
fn bits_mask(bits: u8) -> u32 {
    if bits == 0 || bits > 32 {
        0
    } else {
        u32::MAX >> (32 - u32::from(bits))
    }
}

impl Interpreter<'_> {
    fn iio_execute(
        &mut self,
        card: &mut dyn Card,
        mut base: usize,
        index: u32,
        data: u32,
    ) -> Result<u32, Error> {
        let rom = self.rom;
        let mut temp = UNSET;
        while base + 3 < rom.len() {
            match rom.u8(base)? {
                IIO_NOP => base += 1,
                IIO_READ => {
                    temp = card.reg_read(u32::from(rom.u16(base + 1)?));
                    base += 3;
                }
                IIO_WRITE => {
                    card.reg_write(u32::from(rom.u16(base + 1)?), temp);
                    base += 3;
                }
                IIO_CLEAR => {
                    temp &=
                        !(bits_mask(rom.u8(base + 1)?).wrapping_shl(u32::from(rom.u8(base + 2)?)));
                    base += 3;
                }
                IIO_SET => {
                    temp |= bits_mask(rom.u8(base + 1)?).wrapping_shl(u32::from(rom.u8(base + 2)?));
                    base += 3;
                }
                op @ (IIO_MOVE_INDEX | IIO_MOVE_ATTR | IIO_MOVE_DATA) => {
                    let m = bits_mask(rom.u8(base + 1)?);
                    let from = u32::from(rom.u8(base + 2)?);
                    let to = u32::from(rom.u8(base + 3)?);
                    let src = match op {
                        IIO_MOVE_INDEX => index,
                        IIO_MOVE_DATA => data,
                        _ => u32::from(self.io_attr),
                    };
                    temp &= !m.wrapping_shl(to);
                    temp |= (src.wrapping_shr(from) & m).wrapping_shl(to);
                    base += 4;
                }
                IIO_END => return Ok(temp),
                _ => {
                    self.warnings.undefined_iio += 1;
                    return Ok(0);
                }
            }
        }
        self.warnings.undefined_iio += 1;
        Ok(0)
    }

    /// `atom_get_src_int`: (valor alineado, valor completo para `saved`).
    fn get_src_int(
        &mut self,
        card: &mut dyn Card,
        f: &Frame,
        attr: u8,
        ptr: &mut usize,
    ) -> Result<(u32, u32), Error> {
        let rom = self.rom;
        let arg = attr & 7;
        let align = usize::from((attr >> 3) & 7);
        let mut val = UNSET;
        match arg {
            ARG_REG => {
                let idx = u32::from(rom.u16(*ptr)?) + u32::from(self.reg_block);
                *ptr += 2;
                match self.io_mode {
                    IO_MM => val = card.reg_read(idx),
                    IO_PCI | IO_SYSIO => {
                        self.warnings.unimplemented_io += 1;
                        return Ok((0, 0));
                    }
                    m if m & IO_IIO == 0 => {
                        self.warnings.unimplemented_io += 1;
                        return Ok((0, 0));
                    }
                    m => {
                        let start = self.iio[usize::from(m & 0x7f)];
                        if start == 0 {
                            self.warnings.undefined_iio += 1;
                            return Ok((0, 0));
                        }
                        val = self.iio_execute(card, usize::from(start), idx, 0)?;
                    }
                }
            }
            ARG_PS => {
                let idx = usize::from(rom.u8(*ptr)?);
                *ptr += 1;
                match f.ps.get(idx) {
                    Some(&v) => val = v,
                    None => self.warnings.ps_out_of_range += 1,
                }
            }
            ARG_WS => {
                let idx = rom.u8(*ptr)?;
                *ptr += 1;
                val = match idx {
                    WS_QUOTIENT => self.divmul[0],
                    WS_REMAINDER => self.divmul[1],
                    WS_DATAPTR => u32::from(self.data_block),
                    WS_SHIFT => u32::from(self.shift),
                    WS_OR_MASK => 1u32.wrapping_shl(u32::from(self.shift)),
                    WS_AND_MASK => !1u32.wrapping_shl(u32::from(self.shift)),
                    WS_FB_WINDOW => self.fb_base,
                    WS_ATTRIBUTES => u32::from(self.io_attr),
                    WS_REGPTR => u32::from(self.reg_block),
                    i if usize::from(i) < f.ws_size => f.ws[usize::from(i)],
                    _ => {
                        self.warnings.ws_out_of_range += 1;
                        UNSET
                    }
                };
            }
            ARG_ID => {
                let idx = usize::from(rom.u16(*ptr)?);
                *ptr += 2;
                val = rom.u32(idx + usize::from(self.data_block))?;
            }
            ARG_FB => {
                let idx = usize::from(rom.u8(*ptr)?);
                *ptr += 1;
                val = match self.scratch.get(self.fb_base as usize / 4 + idx) {
                    Some(&v) => v,
                    None => {
                        self.warnings.fb_out_of_range += 1;
                        0
                    }
                };
            }
            ARG_IMM => {
                let v = match align as u8 {
                    SRC_DWORD => u32::from_le_bytes(rom.bytes(*ptr, 4)?.try_into().unwrap()),
                    1..=3 => u32::from(rom.u16(*ptr)?),
                    _ => u32::from(rom.u8(*ptr)?),
                };
                *ptr += src_len(ARG_IMM, align as u8);
                // atom.c devuelve el inmediato tal cual: sin máscara y sin "saved".
                return Ok((v, UNSET));
            }
            ARG_PLL => {
                let idx = u32::from(rom.u8(*ptr)?);
                *ptr += 1;
                val = card.pll_read(idx);
            }
            _ => {
                // ARG_MC
                let idx = u32::from(rom.u8(*ptr)?);
                *ptr += 1;
                val = card.mc_read(idx);
            }
        }
        let saved = val;
        Ok(((val & ARG_MASK[align]) >> ARG_SHIFT[align], saved))
    }

    fn get_src(
        &mut self,
        card: &mut dyn Card,
        f: &Frame,
        attr: u8,
        ptr: &mut usize,
    ) -> Result<u32, Error> {
        Ok(self.get_src_int(card, f, attr, ptr)?.0)
    }

    /// `atom_get_src_direct`: inmediato sin `arg`, solo con la alineación.
    fn get_src_direct(&self, align: u8, ptr: &mut usize) -> Result<u32, Error> {
        let v = match align {
            SRC_DWORD => self.rom.u32(*ptr)?,
            1..=3 => u32::from(self.rom.u16(*ptr)?),
            _ => u32::from(self.rom.u8(*ptr)?),
        };
        *ptr += src_len(ARG_IMM, align);
        Ok(v)
    }

    /// `atom_get_dst`: (valor alineado, valor completo).
    fn get_dst(
        &mut self,
        card: &mut dyn Card,
        f: &Frame,
        arg: u8,
        attr: u8,
        ptr: &mut usize,
    ) -> Result<(u32, u32), Error> {
        self.get_src_int(card, f, arg | (dst_align(attr) << 3), ptr)
    }

    fn skip_dst(&self, arg: u8, attr: u8, ptr: &mut usize) {
        *ptr += src_len(arg, dst_align(attr));
    }

    /// `atom_put_dst`.
    #[allow(clippy::too_many_arguments)]
    fn put_dst(
        &mut self,
        card: &mut dyn Card,
        f: &mut Frame,
        arg: u8,
        attr: u8,
        ptr: &mut usize,
        val: u32,
        saved: u32,
    ) -> Result<(), Error> {
        let rom = self.rom;
        let align = usize::from(dst_align(attr));
        let val =
            (val.wrapping_shl(ARG_SHIFT[align]) & ARG_MASK[align]) | (saved & !ARG_MASK[align]);
        match arg {
            ARG_REG => {
                let idx = u32::from(rom.u16(*ptr)?) + u32::from(self.reg_block);
                *ptr += 2;
                match self.io_mode {
                    // El registro 0 (MM_INDEX) se escribe en bytes: atom.c lo desplaza.
                    IO_MM => card.reg_write(idx, if idx == 0 { val << 2 } else { val }),
                    IO_PCI | IO_SYSIO => self.warnings.unimplemented_io += 1,
                    m if m & IO_IIO == 0 => self.warnings.unimplemented_io += 1,
                    m => {
                        // atom.c indexa con `io_mode & 0xFF` al escribir (y `& 0x7F` al
                        // leer): con el bit 0x80 puesto no encuentra el método. Se copia.
                        let start = self.iio[usize::from(m)];
                        if start == 0 {
                            self.warnings.undefined_iio += 1;
                        } else {
                            self.iio_execute(card, usize::from(start), idx, val)?;
                        }
                    }
                }
            }
            ARG_PS => {
                let idx = usize::from(rom.u8(*ptr)?);
                *ptr += 1;
                match f.ps.get_mut(idx) {
                    Some(p) => *p = val,
                    None => self.warnings.ps_out_of_range += 1,
                }
            }
            ARG_WS => {
                let idx = rom.u8(*ptr)?;
                *ptr += 1;
                match idx {
                    WS_QUOTIENT => self.divmul[0] = val,
                    WS_REMAINDER => self.divmul[1] = val,
                    WS_DATAPTR => self.data_block = val as u16,
                    WS_SHIFT => self.shift = val as u8,
                    WS_OR_MASK | WS_AND_MASK => {}
                    WS_FB_WINDOW => self.fb_base = val,
                    WS_ATTRIBUTES => self.io_attr = val as u16,
                    WS_REGPTR => self.reg_block = val as u16,
                    i if usize::from(i) < f.ws_size => f.ws[usize::from(i)] = val,
                    _ => self.warnings.ws_out_of_range += 1,
                }
            }
            ARG_FB => {
                let idx = usize::from(rom.u8(*ptr)?);
                *ptr += 1;
                match self.scratch.get_mut(self.fb_base as usize / 4 + idx) {
                    Some(s) => *s = val,
                    None => self.warnings.fb_out_of_range += 1,
                }
            }
            ARG_PLL => {
                let idx = u32::from(rom.u8(*ptr)?);
                *ptr += 1;
                card.pll_write(idx, val);
            }
            _ => {
                let idx = u32::from(rom.u8(*ptr)?);
                *ptr += 1;
                card.mc_write(idx, val);
            }
        }
        Ok(())
    }

    /// dst = op(dst, src), para las operaciones de dos operandos que escriben el destino.
    fn binary(
        &mut self,
        card: &mut dyn Card,
        f: &mut Frame,
        arg: u8,
        ptr: &mut usize,
        op: fn(u32, u32) -> u32,
    ) -> Result<(), Error> {
        let attr = self.rom.u8(*ptr)?;
        *ptr += 1;
        let mut dptr = *ptr;
        let (dst, saved) = self.get_dst(card, f, arg, attr, ptr)?;
        let src = self.get_src(card, f, attr, ptr)?;
        self.put_dst(card, f, arg, attr, &mut dptr, op(dst, src), saved)
    }

    /// Lee (dst, src) sin escribir nada: compare, test, mul, div.
    fn two_sources(
        &mut self,
        card: &mut dyn Card,
        f: &Frame,
        arg: u8,
        ptr: &mut usize,
    ) -> Result<(u32, u32), Error> {
        let attr = self.rom.u8(*ptr)?;
        *ptr += 1;
        let (dst, _) = self.get_dst(card, f, arg, attr, ptr)?;
        let src = self.get_src(card, f, attr, ptr)?;
        Ok((dst, src))
    }

    pub(crate) fn step(
        &mut self,
        card: &mut dyn Card,
        f: &mut Frame,
        op: Op,
        ptr: &mut usize,
    ) -> Result<(), ExecError> {
        let rom = self.rom;
        match op {
            Op::Move(arg) => {
                let attr = rom.u8(*ptr)?;
                *ptr += 1;
                let mut dptr = *ptr;
                let saved = if (attr >> 3) & 7 != SRC_DWORD {
                    self.get_dst(card, f, arg, attr, ptr)?.1
                } else {
                    self.skip_dst(arg, attr, ptr);
                    UNSET
                };
                let src = self.get_src(card, f, attr, ptr)?;
                self.put_dst(card, f, arg, attr, &mut dptr, src, saved)?;
            }
            Op::And(arg) => self.binary(card, f, arg, ptr, |d, s| d & s)?,
            Op::Or(arg) => self.binary(card, f, arg, ptr, |d, s| d | s)?,
            Op::Xor(arg) => self.binary(card, f, arg, ptr, |d, s| d ^ s)?,
            Op::Add(arg) => self.binary(card, f, arg, ptr, u32::wrapping_add)?,
            Op::Sub(arg) => self.binary(card, f, arg, ptr, u32::wrapping_sub)?,
            Op::ShiftLeft(arg) | Op::ShiftRight(arg) => {
                let mut attr = rom.u8(*ptr)?;
                *ptr += 1;
                let mut dptr = *ptr;
                attr &= 0x38;
                attr |= DEF_DST[usize::from(attr >> 3)] << 6;
                let (dst, saved) = self.get_dst(card, f, arg, attr, ptr)?;
                let shift = u32::from(rom.u8(*ptr)?);
                *ptr += 1;
                let v = if matches!(op, Op::ShiftLeft(_)) {
                    dst.wrapping_shl(shift)
                } else {
                    dst.wrapping_shr(shift)
                };
                self.put_dst(card, f, arg, attr, &mut dptr, v, saved)?;
            }
            Op::Shl(arg) | Op::Shr(arg) => {
                let attr = rom.u8(*ptr)?;
                *ptr += 1;
                let mut dptr = *ptr;
                let align = usize::from(dst_align(attr));
                let (_, saved) = self.get_dst(card, f, arg, attr, ptr)?;
                // atom.c opera sobre el valor completo del destino.
                let shift = self.get_src(card, f, attr, ptr)? as u8;
                let v = if matches!(op, Op::Shl(_)) {
                    saved.wrapping_shl(u32::from(shift))
                } else {
                    saved.wrapping_shr(u32::from(shift))
                };
                let v = (v & ARG_MASK[align]) >> ARG_SHIFT[align];
                self.put_dst(card, f, arg, attr, &mut dptr, v, saved)?;
            }
            Op::Mul(arg) => {
                let (d, s) = self.two_sources(card, f, arg, ptr)?;
                self.divmul[0] = d.wrapping_mul(s);
            }
            Op::Div(arg) => {
                let (d, s) = self.two_sources(card, f, arg, ptr)?;
                self.divmul = d.checked_div(s).map_or([0, 0], |q| [q, d % s]);
            }
            Op::Mul32(arg) => {
                let (d, s) = self.two_sources(card, f, arg, ptr)?;
                let v = u64::from(d) * u64::from(s);
                self.divmul = [v as u32, (v >> 32) as u32];
            }
            Op::Div32(arg) => {
                let (d, s) = self.two_sources(card, f, arg, ptr)?;
                self.divmul = if s != 0 {
                    let v = (u64::from(d) | (u64::from(self.divmul[1]) << 32)) / u64::from(s);
                    [v as u32, (v >> 32) as u32]
                } else {
                    [0, 0]
                };
            }
            Op::Compare(arg) => {
                let (d, s) = self.two_sources(card, f, arg, ptr)?;
                self.cs_equal = d == s;
                self.cs_above = d > s;
            }
            Op::Test(arg) => {
                let (d, s) = self.two_sources(card, f, arg, ptr)?;
                self.cs_equal = d & s == 0;
            }
            Op::Mask(arg) => {
                let attr = rom.u8(*ptr)?;
                *ptr += 1;
                let mut dptr = *ptr;
                let (dst, saved) = self.get_dst(card, f, arg, attr, ptr)?;
                let mask = self.get_src_direct((attr >> 3) & 7, ptr)?;
                let src = self.get_src(card, f, attr, ptr)?;
                self.put_dst(card, f, arg, attr, &mut dptr, (dst & mask) | src, saved)?;
            }
            Op::Clear(arg) => {
                let mut attr = rom.u8(*ptr)?;
                *ptr += 1;
                let mut dptr = *ptr;
                attr &= 0x38;
                attr |= DEF_DST[usize::from(attr >> 3)] << 6;
                let (_, saved) = self.get_dst(card, f, arg, attr, ptr)?;
                self.put_dst(card, f, arg, attr, &mut dptr, 0, saved)?;
            }
            Op::SetPort(kind) => match kind {
                0 => {
                    let port = rom.u16(*ptr)?;
                    self.io_mode = if port == 0 {
                        IO_MM
                    } else {
                        IO_IIO | port as u8
                    };
                    *ptr += 2;
                }
                1 => {
                    self.io_mode = IO_PCI;
                    *ptr += 1;
                }
                _ => {
                    self.io_mode = IO_SYSIO;
                    *ptr += 1;
                }
            },
            Op::SetRegBlock => {
                self.reg_block = rom.u16(*ptr)?;
                *ptr += 2;
            }
            Op::SetFbBase => {
                let attr = rom.u8(*ptr)?;
                *ptr += 1;
                self.fb_base = self.get_src(card, f, attr, ptr)?;
            }
            Op::SetDataBlock => {
                let idx = rom.u8(*ptr)?;
                *ptr += 1;
                self.data_block = match idx {
                    0 => 0,
                    255 => f.start as u16,
                    i => rom.u16(self.data_table + 4 + 2 * usize::from(i))?,
                };
            }
            Op::Switch => {
                let attr = rom.u8(*ptr)?;
                *ptr += 1;
                let src = self.get_src(card, f, attr, ptr)?;
                loop {
                    if rom.u16(*ptr)? == ATOM_CASE_END {
                        *ptr += 2;
                        break;
                    }
                    if rom.u8(*ptr)? != ATOM_CASE_MAGIC {
                        self.warnings.bad_case += 1;
                        break;
                    }
                    *ptr += 1;
                    let val = self.get_src(card, f, (attr & 0x38) | ARG_IMM, ptr)?;
                    let target = usize::from(rom.u16(*ptr)?);
                    if val == src {
                        *ptr = f.start + target;
                        break;
                    }
                    *ptr += 2;
                }
            }
            Op::Jump(cond) => {
                let target = usize::from(rom.u16(*ptr)?);
                *ptr += 2;
                let take = match cond {
                    Cond::Above => self.cs_above,
                    Cond::AboveOrEqual => self.cs_above || self.cs_equal,
                    Cond::Always => true,
                    Cond::Below => !(self.cs_above || self.cs_equal),
                    Cond::BelowOrEqual => !self.cs_above,
                    Cond::Equal => self.cs_equal,
                    Cond::NotEqual => !self.cs_equal,
                };
                if take {
                    *ptr = f.start + target;
                }
            }
            Op::DelayMs | Op::DelayUs => {
                let count = u32::from(rom.u8(*ptr)?);
                *ptr += 1;
                card.delay_us(if op == Op::DelayMs {
                    count * 1000
                } else {
                    count
                });
            }
            Op::CallTable => {
                let idx = rom.u8(*ptr)?;
                *ptr += 1;
                if self.table_offset(idx)? != 0 {
                    let shift = f.ps_shift.min(f.ps.len());
                    // Linux marca abort y la tabla que llamó falla en su siguiente paso.
                    self.execute_locked(card, idx, &mut f.ps[shift..])?;
                }
            }
            Op::Repeat | Op::SaveReg | Op::RestoreReg => {
                // atom.c: "unimplemented!" y no avanza el puntero.
                self.warnings.unimplemented_op += 1;
            }
            Op::Nop | Op::Beep | Op::Eot => {}
            Op::PostCard | Op::Debug => *ptr += 1,
            Op::ProcessDs => {
                let len = usize::from(rom.u16(*ptr)?);
                *ptr += len + 2;
            }
        }
        Ok(())
    }
}
