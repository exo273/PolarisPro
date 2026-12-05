// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
use super::*;

/// Tarjeta de prueba: registros en un arreglo y registro de las escrituras.
struct Mem {
    regs: [u32; 64],
    writes: [(u32, u32); 32],
    n: usize,
    delay: u32,
}

impl Card for Mem {
    fn reg_read(&mut self, reg: u32) -> u32 {
        self.regs[reg as usize % 64]
    }
    fn reg_write(&mut self, reg: u32, v: u32) {
        self.regs[reg as usize % 64] = v;
        if self.n < 32 {
            self.writes[self.n] = (reg, v);
            self.n += 1;
        }
    }
    fn delay_us(&mut self, us: u32) {
        self.delay += us;
    }
}

/// ROM mínima con una tabla de comandos 0 que contiene `code`.
fn rom_with(code: &[u8]) -> [u8; 0x400] {
    let mut r = [0u8; 0x400];
    r[0..2].copy_from_slice(&[0x55, 0xaa]);
    r[0x48..0x4a].copy_from_slice(&0x100u16.to_le_bytes());
    r[0x104..0x108].copy_from_slice(b"ATOM");
    r[0x100 + 0x1e..0x100 + 0x20].copy_from_slice(&0x180u16.to_le_bytes()); // cmd
    r[0x100 + 0x20..0x100 + 0x22].copy_from_slice(&0x1c0u16.to_le_bytes()); // data
    r[0x180 + 4..0x180 + 6].copy_from_slice(&0x200u16.to_le_bytes()); // tabla 0
    let size = (6 + code.len()) as u16;
    r[0x200..0x202].copy_from_slice(&size.to_le_bytes());
    r[0x204] = 4; // WS: 4 dwords
    r[0x205] = 0; // PS
    r[0x206..0x206 + code.len()].copy_from_slice(code);
    r
}

fn mem() -> Mem {
    Mem {
        regs: [0; 64],
        writes: [(0, 0); 32],
        n: 0,
        delay: 0,
    }
}

#[test]
fn move_or_and_registers() {
    // MOVE REG[5] <- IMM 0x12345678 ; OR REG[5].[7:0] |= 0x0f ; AND REG[5] &= 0xffff00ff
    let code = [
        1, 0x05, 0x05, 0x00, 0x78, 0x56, 0x34, 0x12, // move reg, attr: arg IMM, align DWORD
        13, 0x25, 0x05, 0x00, 0x0f, // or reg, attr: IMM, align BYTE0 (4<<3 | 5)
        7, 0x05, 0x05, 0x00, 0xff, 0x00, 0xff, 0xff, // and reg dword imm
        91,   // EOT
    ];
    let rom = rom_with(&code);
    let mut scratch = [0u32; 16];
    let mut it = Interpreter::new(&rom, &mut scratch).unwrap();
    let mut c = mem();
    it.execute_table(&mut c, 0, &mut []).unwrap();
    assert_eq!(c.regs[5], 0x1234_007f);
    assert_eq!(c.n, 3);
}

#[test]
fn loop_with_compare_and_jump() {
    // WS[0] = 0; loop: WS[0] += 1; COMPARE WS[0], 5; JUMP_BELOW loop; MOVE REG[1] <- WS[0]
    let code = [
        3, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, // move ws[0] <- imm dword 0       @6
        45, 0x25, 0x00, 0x01, //                  add ws[0] += imm byte 1        @13
        62, 0x25, 0x00, 0x05, //                  compare ws[0], imm byte 5      @17
        69, 13, 0, //                             jump below -> 13               @21
        1, 0x02, 0x01, 0x00, 0x00, //             move reg[1] <- ws[0] (dword)   @24
        91,
    ];
    let rom = rom_with(&code);
    let mut scratch = [0u32; 16];
    let mut it = Interpreter::new(&rom, &mut scratch).unwrap();
    let mut c = mem();
    it.execute_table(&mut c, 0, &mut []).unwrap();
    assert_eq!(c.regs[1], 5);
}

#[test]
fn endless_loop_is_cut() {
    let code = [67, 6, 0]; // jump always -> 6 (a sí misma)
    let rom = rom_with(&code);
    let mut scratch = [0u32; 16];
    let mut it = Interpreter::new(&rom, &mut scratch).unwrap();
    it.max_ops = 1000;
    let mut c = mem();
    assert_eq!(
        it.execute_table(&mut c, 0, &mut []),
        Err(ExecError::TooManyOps(0x206))
    );
}

#[test]
fn params_delay_and_divide() {
    // PS[0] / PS[1] -> divmul ; MOVE PS[2] <- WS_QUOTIENT ; DELAY_MS 3
    let code = [
        38, 0x01, 0x00, 0x01, // div ps[0], ps[1]   (attr: arg PS, dword)
        2, 0x02, 0x02, 0x40, // move ps[2] <- ws[QUOTIENT]
        80, 3, // delay 3 ms
        91,
    ];
    let rom = rom_with(&code);
    let mut scratch = [0u32; 16];
    let mut it = Interpreter::new(&rom, &mut scratch).unwrap();
    let mut c = mem();
    let mut ps = [100, 7, 0];
    it.execute_table(&mut c, 0, &mut ps).unwrap();
    assert_eq!(ps[2], 14);
    assert_eq!(c.delay, 3000);
}

#[test]
fn decoder_matches_interpreter_lengths() {
    let code = [
        1, 0x05, 0x05, 0x00, 0x78, 0x56, 0x34, 0x12, 13, 0x25, 0x05, 0x00, 0x0f, 7, 0x05, 0x05,
        0x00, 0xff, 0x00, 0xff, 0xff, 91,
    ];
    let rom = rom_with(&code);
    let w = decode::walk(crate::AtomBios::new(&rom).unwrap().rom(), 0x200).unwrap();
    assert_eq!((w.insns, w.eots, w.bad_jumps), (4, 1, 0));
}
