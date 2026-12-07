// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! GPU simulada para las pruebas de las etapas GFX/SDMA: registros, SRAM del SMC por
//! `SMC_IND_INDEX_11`/`DATA_11`, VRAM por `MM_INDEX`/`MM_DATA`, un SMC que responde
//! mensajes y lee la TOC de la VRAM, SDMA0/1 y el CP que ejecutan su anillo al mover
//! WPTR (escrituras, fences, TRAP/EOP) y un IH que anota las interrupciones.
#![cfg(test)]

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use polaris_atombios::atom::Card;
use polaris_regs::{bif_5_0, gfx_8_0, gmc_8_1, oss_3_0, smu_7_1_3};

use crate::smu_load::*;

#[derive(Default)]
pub struct FakeGpu {
    pub regs: BTreeMap<u32, u32>,
    pub smc: BTreeMap<u32, u32>,
    pub vram: BTreeMap<u64, u32>,
    pub messages: Vec<(u16, u32)>,
    /// Si el SMC marca los microcódigos al recibir `LoadUcodes`.
    pub smc_loads: bool,
    /// Si los motores ejecutan sus anillos.
    pub engines_run: bool,
    pub toc_seen: Option<Vec<u8>>,
    /// Si el IH escribe entradas cuando un motor pide interrupción.
    pub ih_works: bool,
    /// Memoria del host por dirección de bus (lo que el IH escribe por PCIe).
    pub host: Rc<RefCell<BTreeMap<u64, u32>>>,
    /// Puertas BAR2, compartidas con el objeto de prueba.
    pub doorbell_values: Rc<RefCell<BTreeMap<u32, u32>>>,
    pub pending_doorbells: Rc<RefCell<Vec<(u32, u32)>>>,
    /// Bytes copiados por COPY_LINEAR del SDMA (para medir carga en pruebas).
    pub sdma_copied: u64,
    /// Traducciones ya usadas: un remap no las cambia hasta VM_INVALIDATE_REQUEST.
    pub tlb: BTreeMap<(u32, u64), (u64, u64)>,
    /// Control negativo de pruebas: conservar traducciones aunque se pida invalidar.
    pub ignore_tlb_invalidate: bool,
    /// Control negativo: indexar la TLB solo por VA, como si perdiera el VMID.
    pub tlb_ignores_vmid: bool,
    /// Control negativo: consumir COPY_LINEAR y dar los fences sin copiar datos.
    pub sdma_skips_copies: Rc<Cell<bool>>,
    /// Lecturas de RPTR/WPTR: el camino sin fence no debe hacer ninguna.
    pub sdma_status_reads: usize,
    /// Lo que responde el SMC a `API_GetSclkFrequency` (10 kHz).
    pub sclk_reply: u32,
    smu_dram: u64,
    drv_dram: u64,
    /// Una wave de bucle corriendo (PC), visible por `SQ_IND_INDEX` hasta `SQ_CMD`.
    pub loop_wave: Option<u64>,
    /// El shader de carga corre (fence normal) pero no guarda: un fallo que el host
    /// debe detectar comparando resultados, no solo fences.
    pub shader_skips_store: bool,
    /// Control negativo: CNTL2.CLEAR_PROTECTION_FAULT_STATUS_ADDR no limpia.
    pub fault_clear_ignored: bool,
    /// Control negativo: el SDMA se detiene tras un fallo de VM (sin fence).
    pub sdma_stops_on_fault: bool,
    /// La TLB también guarda traducciones inválidas (`L1_TLB_STORE_INVALID_ENTRIES`):
    /// sin invalidación, una página hecha residente sigue fallando.
    pub tlb_stores_invalid: bool,
    /// SDMA0/SDMA1 detenidos en un `POLL_REGMEM` que no se cumple. Mientras dure,
    /// el motor no toma más trabajo aunque se reprograme el anillo: solo
    /// `SRBM_SOFT_RESET` lo libera (`sdma_v3_0_soft_reset`).
    pub sdma_hung: [bool; 2],
    /// Control negativo: `POLL_REGMEM` no espera (como si se agotaran los reintentos).
    pub sdma_poll_ignored: bool,
    /// Control negativo: `SRBM_SOFT_RESET` no libera el SDMA.
    pub soft_reset_ignored: bool,
    /// CP detenido en WAIT_REG_MEM. Reprogramar el anillo no libera el motor.
    pub gfx_hung: bool,
    pub gfx_poll_ignored: bool,
    pub gfx_wait_prefetch: bool,
    pub gfx_soft_reset_ignored: bool,
}

pub const MC_BASE: u64 = 0xF4_0000_0000;
pub const SOFT_REGS: u32 = 0x3_fa24;

impl FakeGpu {
    pub fn new() -> Self {
        let mut g = Self {
            smc_loads: true,
            engines_run: true,
            ..Default::default()
        };
        g.regs.insert(gmc_8_1::mm::MC_VM_FB_LOCATION, 0xf5ff_f400);
        g.regs.insert(gfx_8_0::mm::GB_ADDR_CONFIG, 0x2201_1003);
        g.regs.insert(smu_7_1_3::mm::SMC_RESP_0, 1);
        // SMC corriendo (como tras el POST).
        g.smc.insert(smu_7_1_3::ix::SMC_PC_C, 0x2_0400);
        g.smc
            .insert(FW_HEADER + FW_HEADER_SOFT_REGISTERS, SOFT_REGS);
        // SDMA y CP detenidos.
        g.regs.insert(oss_3_0::mm::SDMA0_F32_CNTL, 1);
        g.regs.insert(oss_3_0::mm::SDMA1_F32_CNTL, 1);
        g.regs.insert(gfx_8_0::mm::CP_ME_CNTL, 0x1500_0000);
        g.ih_works = true;
        g
    }

    fn vram_pos(&self) -> u64 {
        let lo = u64::from(self.reg(bif_5_0::mm::MM_INDEX) & 0x7fff_ffff);
        lo | (u64::from(self.reg(bif_5_0::mm::MM_INDEX_HI)) << 31)
    }

    pub fn reg(&self, r: u32) -> u32 {
        self.regs.get(&r).copied().unwrap_or(0)
    }

    pub fn vram_bytes(&self, pos: u64, len: usize) -> Vec<u8> {
        (0..len.div_ceil(4) as u64)
            .flat_map(|i| {
                self.vram
                    .get(&(pos + 4 * i))
                    .copied()
                    .unwrap_or(0)
                    .to_le_bytes()
            })
            .take(len)
            .collect()
    }

    fn mc_to_vram(addr: u64) -> u64 {
        addr - MC_BASE
    }

    fn smc_message(&mut self, msg: u16) {
        let arg = self.reg(smu_7_1_3::mm::SMC_MSG_ARG_0);
        self.messages.push((msg, arg));
        match msg {
            MSG_SMU_DRAM_ADDR_HI => self.smu_dram = u64::from(arg) << 32,
            MSG_SMU_DRAM_ADDR_LO => self.smu_dram |= u64::from(arg),
            MSG_DRV_DRAM_ADDR_HI => self.drv_dram = u64::from(arg) << 32,
            MSG_DRV_DRAM_ADDR_LO => self.drv_dram |= u64::from(arg),
            MSG_LOAD_UCODES => {
                self.toc_seen = Some(self.vram_bytes(Self::mc_to_vram(self.drv_dram), TOC_BYTES));
                if self.smc_loads {
                    self.smc
                        .insert(SOFT_REGS + SOFT_REGS_UCODE_LOAD_STATUS, arg);
                }
            }
            // SCLK/MCLKDPM_SetEnabledMask: el SMC salta al nivel más alto permitido.
            0x145 | 0x146 if arg != 0 => {
                let level = 31 - arg.leading_zeros();
                let (shift, mask) = if msg == 0x145 { (16, 0x1f) } else { (8, 0xf) };
                let i = smu_7_1_3::ix::TARGET_AND_CURRENT_PROFILE_INDEX;
                let v = self.smc.get(&i).copied().unwrap_or(0) & !(mask << shift);
                self.smc.insert(i, v | (level << shift));
            }
            0x200 => {
                let r = self.sclk_reply;
                self.regs.insert(smu_7_1_3::mm::SMC_MSG_ARG_0, r);
            }
            _ => {}
        }
        self.regs.insert(smu_7_1_3::mm::SMC_RESP_0, 1);
    }

    fn mc_write(&mut self, addr: u64, value: u32) {
        if (MC_BASE..MC_BASE + (8 << 30)).contains(&addr) {
            self.vram.insert(Self::mc_to_vram(addr), value);
        } else {
            use gmc_8_1::mm as m;
            let start = u64::from(self.reg(m::VM_CONTEXT0_PAGE_TABLE_START_ADDR)) << 12;
            let end = (u64::from(self.reg(m::VM_CONTEXT0_PAGE_TABLE_END_ADDR)) + 1) << 12;
            if addr >= start && addr < end {
                let table = u64::from(self.reg(m::VM_CONTEXT0_PAGE_TABLE_BASE_ADDR)) << 12;
                let idx = (addr - start) / 4096;
                let t = Self::mc_to_vram(table) + idx * 8;
                let lo = u64::from(self.vram.get(&t).copied().unwrap_or(0));
                let hi = u64::from(self.vram.get(&(t + 4)).copied().unwrap_or(0));
                let pte = lo | (hi << 32);
                if pte & 0x43 == 0x43 {
                    self.host
                        .borrow_mut()
                        .insert((pte & !0xfff) + (addr & 0xfff), value);
                }
            }
        }
    }

    fn mc_read0(&mut self, addr: u64) -> Option<u32> {
        if (MC_BASE..MC_BASE + (8 << 30)).contains(&addr) {
            return self.vram.get(&Self::mc_to_vram(addr)).copied();
        }
        use gmc_8_1::mm as m;
        let start = u64::from(self.reg(m::VM_CONTEXT0_PAGE_TABLE_START_ADDR)) << 12;
        let end = (u64::from(self.reg(m::VM_CONTEXT0_PAGE_TABLE_END_ADDR)) + 1) << 12;
        if !(start..end).contains(&addr) {
            return None;
        }
        let table = u64::from(self.reg(m::VM_CONTEXT0_PAGE_TABLE_BASE_ADDR)) << 12;
        let idx = (addr - start) / PAGE;
        let at = Self::mc_to_vram(table) + idx * 8;
        let pte = u64::from(self.vram.get(&at).copied().unwrap_or(0))
            | u64::from(self.vram.get(&(at + 4)).copied().unwrap_or(0)) << 32;
        if pte & 0x45 != 0x45 {
            return None;
        }
        self.host
            .borrow()
            .get(&((pte & !0xfff) + (addr & 0xfff)))
            .copied()
    }

    /// Agrega una entrada al anillo IH si está habilitado.
    fn ih_push(&mut self, src_id: u32, ring_id: u32) {
        use oss_3_0::mm as o;
        let cntl = self.reg(o::IH_RB_CNTL);
        if !self.ih_works || cntl & 1 == 0 {
            return;
        }
        // Como el hardware: el IH escribe por el bus, no por el MC.
        let base = u64::from(self.reg(o::IH_RB_BASE)) << 8;
        let size = 4u64 << ((cntl >> 1) & 0x1f);
        let wptr = u64::from(self.reg(o::IH_RB_WPTR) & !0xf);
        let mut host = self.host.borrow_mut();
        for (i, v) in [src_id, 0, ring_id, 0].into_iter().enumerate() {
            host.insert(base + (wptr + 4 * i as u64) % size, v);
        }
        let new = ((wptr + 16) % size) as u32;
        self.regs.insert(o::IH_RB_WPTR, new);
        let wb = (u64::from(self.reg(o::IH_RB_WPTR_ADDR_HI)) << 32)
            | u64::from(self.reg(o::IH_RB_WPTR_ADDR_LO));
        host.insert(wb, new);
    }

    /// Fallo de VM como GMC8: el primero queda registrado (STATUS con VMID,
    /// lectura/escritura y PROTECTIONS; ADDR con la página) hasta que se limpia por
    /// `VM_CONTEXT1_CNTL2`, y con los bits `*_ENABLE_INTERRUPT` deja una IV
    /// `GFX_PAGE_INV_FAULT` (no residente) o `GFX_MEM_PROT_FAULT` (permiso).
    fn vm_access_fault(&mut self, vmid: u32, addr: u64, protections: u32, write: bool) {
        use gmc_8_1::mm as m;
        if self.reg(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS) == 0 {
            let status = (vmid & 0xf) << 25 | u32::from(write) << 24 | protections & 0xff;
            self.regs
                .insert(m::VM_CONTEXT1_PROTECTION_FAULT_STATUS, status);
            self.regs
                .insert(m::VM_CONTEXT1_PROTECTION_FAULT_ADDR, (addr >> 12) as u32);
        }
        if self.reg(m::VM_CONTEXT1_CNTL) & crate::faults::interrupt_bits() != 0 {
            let src = if protections & 0x7 != 0 {
                crate::faults::SRCID_GFX_PAGE_INV_FAULT
            } else {
                crate::faults::SRCID_GFX_MEM_PROT_FAULT
            };
            self.ih_push(src, 0);
        }
    }

    /// Traduce una VA del VMID usando el directorio real del fake. Los fallos
    /// quedan en los registros que ve `polaris-post`, como en hardware.
    fn vm_translate(&mut self, vmid: u32, addr: u64) -> Option<(u64, u64)> {
        use gmc_8_1::mm as m;
        use polaris_pro_core::vm::translate;
        let page = addr & !0xfff;
        // Clave reservada: usar 0 haría que la invalidación GART de VMID0
        // borrara también la entrada compartida y ocultara la contaminación.
        let key = if self.tlb_ignores_vmid {
            u32::MAX
        } else {
            vmid
        };
        if let Some((phys, flags)) = self.tlb.get(&(key, page)).copied() {
            if flags == 0 {
                self.vm_access_fault(vmid, addr, 0x4, false);
                return None;
            }
            return Some((phys + (addr & 0xfff), flags));
        }
        let base = if vmid < 8 {
            m::VM_CONTEXT0_PAGE_TABLE_BASE_ADDR + vmid
        } else {
            m::VM_CONTEXT8_PAGE_TABLE_BASE_ADDR + vmid - 8
        };
        let pd = u64::from(self.reg(base)) << 12;
        if self.reg(m::VM_CONTEXT1_CNTL) & 1 == 0 {
            return None;
        }
        let mut read = |mc: u64| {
            let off = Self::mc_to_vram(mc);
            u64::from(self.vram.get(&off).copied().unwrap_or(0))
                | u64::from(self.vram.get(&(off + 4)).copied().unwrap_or(0)) << 32
        };
        match translate(pd, addr, &mut read) {
            Some((phys, flags)) => {
                self.tlb.insert((key, page), (phys & !0xfff, flags));
                Some((phys, flags))
            }
            None => {
                if self.tlb_stores_invalid {
                    self.tlb.insert((key, page), (0, 0));
                }
                self.vm_access_fault(vmid, addr, 0x4, false);
                None
            }
        }
    }

    fn mc_read_vmid(&mut self, vmid: u32, addr: u64) -> Option<u32> {
        use polaris_pro_core::vm::pte;
        if vmid == 0 {
            let off = Self::mc_to_vram(addr);
            return Some(self.vram.get(&off).copied().unwrap_or(0));
        }
        let (phys, flags) = self.vm_translate(vmid, addr)?;
        if flags & (pte::VALID | pte::READABLE) != (pte::VALID | pte::READABLE) {
            self.vm_access_fault(vmid, addr, 0x8, false);
            return None;
        }
        if flags & pte::SYSTEM != 0 {
            Some(self.host.borrow().get(&phys).copied().unwrap_or(0))
        } else {
            let off = Self::mc_to_vram(phys);
            Some(self.vram.get(&off).copied().unwrap_or(0))
        }
    }

    fn mc_write_vmid(&mut self, vmid: u32, addr: u64, value: u32) {
        use polaris_pro_core::vm::pte;
        if vmid == 0 {
            self.mc_write(addr, value);
            return;
        }
        let Some((phys, flags)) = self.vm_translate(vmid, addr) else {
            // vm_translate anotó el fallo como lectura: es una escritura. Como la
            // RX 580 (20261207-160502): STATUS 0x070b7014, PROTECTIONS 0x14 = no
            // presente (0x4) + escritura (0x10); la escritura desviada se descarta
            // (la página dummy siguió en 0).
            let status = gmc_8_1::mm::VM_CONTEXT1_PROTECTION_FAULT_STATUS;
            if let Some(v) = self.regs.get_mut(&status) {
                *v |= 1 << 24 | 0x10;
            }
            return;
        };
        if flags & (pte::VALID | pte::WRITEABLE) == (pte::VALID | pte::WRITEABLE) {
            if flags & pte::SYSTEM != 0 {
                self.host.borrow_mut().insert(phys, value);
            } else {
                self.mc_write(phys, value);
            }
        } else {
            self.vm_access_fault(vmid, addr, 0x10, true);
        }
    }

    /// SDMA0/1: ejecuta WRITE_LINEAR, FENCE, COPY_LINEAR e INDIRECT entre RPTR y WPTR.
    fn run_sdma(&mut self, off: u32) {
        use oss_3_0::mm as o;
        let r = |x: u32| x + off;
        let halted = self.reg(r(o::SDMA0_F32_CNTL)) & 1 == 1;
        let enabled = self.reg(r(o::SDMA0_GFX_RB_CNTL)) & 1 == 1;
        let inst = (off / 0x200) as usize;
        if !self.engines_run || halted || !enabled || self.sdma_hung[inst] {
            return;
        }
        let base = (u64::from(self.reg(r(o::SDMA0_GFX_RB_BASE))) << 8)
            | (u64::from(self.reg(r(o::SDMA0_GFX_RB_BASE_HI))) << 40);
        let size_dw = 1u64 << ((self.reg(r(o::SDMA0_GFX_RB_CNTL)) >> 1) & 0x1f);
        let mut rptr = u64::from(self.reg(r(o::SDMA0_GFX_RB_RPTR)) >> 2);
        let wptr = u64::from(self.reg(r(o::SDMA0_GFX_RB_WPTR)) >> 2);
        let ring = Self::mc_to_vram(base);
        let dw = |g: &Self, i: u64| {
            g.vram
                .get(&(ring + 4 * (i % size_dw)))
                .copied()
                .unwrap_or(0)
        };
        while rptr % size_dw != wptr % size_dw {
            if self.sdma_stops_on_fault
                && self.reg(gmc_8_1::mm::VM_CONTEXT1_PROTECTION_FAULT_STATUS) != 0
            {
                break;
            }
            rptr %= size_dw;
            let h = dw(self, rptr);
            let addr = |g: &Self| u64::from(dw(g, rptr + 1)) | (u64::from(dw(g, rptr + 2)) << 32);
            match h & 0xff {
                1 => {
                    let n = u64::from(dw(self, rptr + 1)) / 4;
                    let src = u64::from(dw(self, rptr + 3)) | u64::from(dw(self, rptr + 4)) << 32;
                    let dst = u64::from(dw(self, rptr + 5)) | u64::from(dw(self, rptr + 6)) << 32;
                    if !self.sdma_skips_copies.get() {
                        let src_vram = (MC_BASE..MC_BASE + (8 << 30)).contains(&src);
                        let dst_vram = (MC_BASE..MC_BASE + (8 << 30)).contains(&dst);
                        if src_vram && dst_vram {
                            // La carga llena solo marcas dispersas de bloques de
                            // 1 MiB. Conservar la copia por rango evita recorrer
                            // miles de millones de huecos que la VRAM lee como 0.
                            let (s0, d0) = (Self::mc_to_vram(src), Self::mc_to_vram(dst));
                            let words: Vec<(u64, u32)> = self
                                .vram
                                .range(s0..s0 + 4 * n)
                                .map(|(&a, &v)| (a - s0, v))
                                .collect();
                            for (k, v) in words {
                                self.vram.insert(d0 + k, v);
                            }
                        } else {
                            for k in 0..n {
                                let Some(value) = self.mc_read0(src + 4 * k) else {
                                    break;
                                };
                                self.mc_write(dst + 4 * k, value);
                            }
                        }
                        self.sdma_copied += 4 * n;
                    }
                    rptr += 7;
                }
                2 => {
                    let a = addr(self);
                    let n = u64::from(dw(self, rptr + 3));
                    for k in 0..n {
                        let v = dw(self, rptr + 4 + k);
                        self.mc_write(a + 4 * k, v);
                    }
                    rptr += 4 + n;
                }
                4 => {
                    let vmid = (h >> 16) & 0xf;
                    let ib = u64::from(dw(self, rptr + 1)) | u64::from(dw(self, rptr + 2)) << 32;
                    let len = u64::from(dw(self, rptr + 3));
                    let rd = |g: &mut Self, i: u64| g.mc_read_vmid(vmid, ib + 4 * i);
                    let mut pos = 0;
                    while pos < len {
                        let Some(op) = rd(self, pos) else { break };
                        match op & 0xff {
                            1 if pos + 7 <= len => {
                                let (Some(n), Some(s0), Some(s1), Some(d0), Some(d1)) = (
                                    rd(self, pos + 1),
                                    rd(self, pos + 3),
                                    rd(self, pos + 4),
                                    rd(self, pos + 5),
                                    rd(self, pos + 6),
                                ) else {
                                    break;
                                };
                                let src = u64::from(s0) | u64::from(s1) << 32;
                                let dst = u64::from(d0) | u64::from(d1) << 32;
                                if !self.sdma_skips_copies.get() {
                                    for k in 0..n / 4 {
                                        let Some(value) =
                                            self.mc_read_vmid(vmid, src + u64::from(k) * 4)
                                        else {
                                            break;
                                        };
                                        self.mc_write_vmid(vmid, dst + u64::from(k) * 4, value);
                                    }
                                    self.sdma_copied += u64::from(n);
                                }
                                pos += 7;
                            }
                            2 if pos + 4 <= len => {
                                let (Some(d0), Some(d1), Some(count)) =
                                    (rd(self, pos + 1), rd(self, pos + 2), rd(self, pos + 3))
                                else {
                                    break;
                                };
                                let dest = u64::from(d0) | u64::from(d1) << 32;
                                for k in 0..count.min((len - pos - 4) as u32) {
                                    let Some(value) = rd(self, pos + 4 + u64::from(k)) else {
                                        break;
                                    };
                                    self.mc_write_vmid(vmid, dest + u64::from(k) * 4, value);
                                }
                                pos += 4 + u64::from(count);
                            }
                            0 => pos += 1,
                            _ => break,
                        }
                    }
                    rptr += 6;
                }
                5 => {
                    let a = addr(self);
                    let v = dw(self, rptr + 3);
                    self.mc_write(a, v);
                    rptr += 4;
                }
                // POLL_REGMEM con MEM_POLL: espera a que (*addr & mask) == valor.
                8 if h >> 31 == 1 => {
                    let a = addr(self);
                    let (value, mask) = (dw(self, rptr + 3), dw(self, rptr + 4));
                    let now = self.mc_read0(a).unwrap_or(0);
                    if now & mask != value && !self.sdma_poll_ignored {
                        self.sdma_hung[inst] = true;
                        break;
                    }
                    rptr += 6;
                }
                6 => {
                    if self.reg(r(o::SDMA0_CNTL)) & 1 == 1 {
                        self.ih_push(0xe0, off / 0x200);
                    }
                    rptr += 2;
                }
                _ => rptr += 1,
            }
        }
        self.regs
            .insert(r(o::SDMA0_GFX_RB_RPTR), (rptr << 2) as u32);
        let wb = (u64::from(self.reg(r(o::SDMA0_GFX_RB_RPTR_ADDR_HI))) << 32)
            | u64::from(self.reg(r(o::SDMA0_GFX_RB_RPTR_ADDR_LO)));
        self.vram.insert(Self::mc_to_vram(wb), (rptr << 2) as u32);
    }

    /// CP: ejecuta SET_UCONFIG_REG entre RPTR y el nuevo WPTR (en dwords).
    fn run_cp(&mut self) {
        use gfx_8_0::mm as g;
        let halted = self.reg(g::CP_ME_CNTL) & 0x1500_0000 != 0;
        if !self.engines_run || halted || self.gfx_hung || self.reg(g::RLC_CNTL) & 1 == 0 {
            return;
        }
        let base = (u64::from(self.reg(g::CP_RB0_BASE)) << 8)
            | (u64::from(self.reg(g::CP_RB0_BASE_HI)) << 40);
        // gfx_v8_0_cp_gfx_resume: RB_BUFSZ = log2(bytes / 8), es decir 2 * 2^n dwords.
        let size_dw = 2u64 << (self.reg(g::CP_RB0_CNTL) & 0x3f);
        let ring = Self::mc_to_vram(base);
        let mut rptr = u64::from(self.reg(g::CP_RB0_RPTR));
        let wptr = u64::from(self.reg(g::CP_RB0_WPTR)) % size_dw;
        self.regs.insert(g::CP_RB0_WPTR, wptr as u32);
        let dw = |s: &Self, i: u64| {
            s.vram
                .get(&(ring + 4 * (i % size_dw)))
                .copied()
                .unwrap_or(0)
        };
        while rptr != wptr {
            let h = dw(self, rptr);
            let count = u64::from((h >> 16) & 0x3fff);
            let op = (h >> 8) & 0xff;
            if h >> 30 == 3 && op == 0x76 {
                let reg = dw(self, rptr + 1) + 0x2c00;
                for i in 0..count {
                    self.regs.insert(reg + i as u32, dw(self, rptr + 2 + i));
                }
            }
            if h >> 30 == 3 && op == 0x15 {
                // `20261204-224700`: con la máscara de CU ya en 0xffffffff, ninguna
                // ruta (FLAT, MUBUF, SMEM) escribió. Hipótesis modelada: sin el golden
                // de GFX (SQ_CONFIG y compañía) el SPI no lanza waves; el CP sigue.
                let golden = self.reg(g::SQ_CONFIG) & 0x07f8_0000 == 0x0718_0000;
                let code = (u64::from(self.reg(g::COMPUTE_PGM_LO))
                    | (u64::from(self.reg(g::COMPUTE_PGM_HI)) << 32))
                    << 8;
                let out = u64::from(self.reg(g::COMPUTE_USER_DATA_0))
                    | (u64::from(self.reg(g::COMPUTE_USER_DATA_1)) << 32);
                let at = Self::mc_to_vram(code);
                let matches = |s: &Self, isa: &[u8]| {
                    isa.chunks(4).enumerate().all(|(i, w)| {
                        let w = u32::from_le_bytes(w.try_into().unwrap());
                        s.vram.get(&(at + 4 * i as u64)) == Some(&w)
                    })
                };
                use crate::rings as r;
                let launch = dw(self, rptr + 4) & 1 != 0 && golden;
                if launch && matches(self, &r::SHADER_PROBE_LOOP[..]) {
                    self.loop_wave = Some(code);
                } else if launch && matches(self, &crate::load_gfx::SHADER_LOAD[..]) {
                    // out[gid] = lcg^iters(gid ^ sal) para cada hilo (s2 sal, s3 vueltas).
                    let groups = u64::from(dw(self, rptr + 1));
                    let threads = u64::from(self.reg(g::COMPUTE_NUM_THREAD_X));
                    let salt = self.reg(g::COMPUTE_USER_DATA_0 + 2);
                    let iters = self.reg(g::COMPUTE_USER_DATA_0 + 3);
                    if !self.shader_skips_store {
                        for gid in 0..(groups * threads).min(1 << 20) {
                            let v = crate::load_gfx::expected(gid as u32, salt, iters);
                            self.mc_write(out + 4 * gid, v);
                        }
                    }
                } else if launch {
                    let signature = [
                        (&r::SHADER_PROBE[..], r::SHADER_SIGNATURE),
                        (&r::SHADER_PROBE_MUBUF[..], r::SHADER_SIGNATURE_MUBUF),
                        (&r::SHADER_PROBE_SMEM[..], r::SHADER_SIGNATURE_SMEM),
                    ]
                    .into_iter()
                    .find(|(isa, _)| matches(self, isa))
                    .map(|(_, sig)| sig);
                    if let Some(sig) = signature {
                        self.mc_write(out, sig);
                    }
                }
            }
            if h >> 30 == 3 && op == 0x37 && dw(self, rptr + 1) & 0x300 == 0x100 {
                let a = u64::from(dw(self, rptr + 2)) | u64::from(dw(self, rptr + 3)) << 32;
                self.mc_write(a, dw(self, rptr + 4));
            }
            if h >> 30 == 3 && op == 0x3c && dw(self, rptr + 1) & 0x13 == 0x13 {
                let a = u64::from(dw(self, rptr + 2)) | u64::from(dw(self, rptr + 3)) << 32;
                let reference = dw(self, rptr + 4);
                let mask = dw(self, rptr + 5);
                if self.mc_read0(a).unwrap_or(0) & mask != reference && !self.gfx_poll_ignored {
                    self.gfx_hung = true;
                    if self.gfx_wait_prefetch {
                        rptr = wptr;
                    }
                    break;
                }
            }
            // CS_PARTIAL_FLUSH espera a que terminen las waves de cómputo.
            if h >> 30 == 3 && op == 0x46 && self.loop_wave.is_some() {
                break;
            }
            if h >> 30 == 3 && op == 0x79 {
                let reg = dw(self, rptr + 1) + 0xc000;
                let v = dw(self, rptr + 2);
                self.regs.insert(reg, v);
            }
            if h >> 30 == 3 && op == 0x47 {
                let a =
                    u64::from(dw(self, rptr + 2)) | (u64::from(dw(self, rptr + 3) & 0xffff) << 32);
                let v = dw(self, rptr + 4);
                self.vram.insert(Self::mc_to_vram(a), v);
                let int_sel = (dw(self, rptr + 3) >> 24) & 7;
                if int_sel == 2 && self.reg(g::CP_INT_CNTL_RING0) & (1 << 26) != 0 {
                    self.ih_push(0xb5, 0);
                }
            }
            rptr += if h == polaris_pm4::gfx::RING_NOP {
                1
            } else {
                count + 2
            };
            // El RPTR del CP da la vuelta al anillo.
            rptr %= size_dw;
        }
        self.regs.insert(g::CP_RB0_RPTR, rptr as u32);
    }
}

pub struct FakeDoorbell {
    values: Rc<RefCell<BTreeMap<u32, u32>>>,
    pending: Rc<RefCell<Vec<(u32, u32)>>>,
}

impl FakeDoorbell {
    pub fn get(&self, index: u32) -> u32 {
        self.values.borrow().get(&index).copied().unwrap_or(0)
    }
}

impl crate::doorbell::DoorbellBar for FakeDoorbell {
    fn len(&self) -> usize {
        2 * 1024 * 1024
    }
    fn write32(&self, offset: usize, value: u32) {
        let index = (offset / 4) as u32;
        self.values.borrow_mut().insert(index, value);
        self.pending.borrow_mut().push((index, value));
    }
}

impl FakeGpu {
    pub fn doorbells(&self) -> FakeDoorbell {
        FakeDoorbell {
            values: self.doorbell_values.clone(),
            pending: self.pending_doorbells.clone(),
        }
    }
    pub fn flush_doorbells(&mut self) {
        let pending: Vec<_> = self.pending_doorbells.borrow_mut().drain(..).collect();
        for (index, value) in pending {
            match index {
                0x1e0 => {
                    self.regs.insert(oss_3_0::mm::SDMA0_GFX_RB_WPTR, value);
                    self.run_sdma(0);
                }
                0x1e1 => {
                    self.regs.insert(oss_3_0::mm::SDMA1_GFX_RB_WPTR, value);
                    self.run_sdma(0x200);
                }
                0x20 if self.reg(gfx_8_0::mm::CP_RB_DOORBELL_CONTROL) & (1 << 30) != 0 => {
                    // El hardware marca DOORBELL_HIT y lo deja así (`20261204-184116`).
                    let ctl = self.reg(gfx_8_0::mm::CP_RB_DOORBELL_CONTROL);
                    self.regs
                        .insert(gfx_8_0::mm::CP_RB_DOORBELL_CONTROL, ctl | 1 << 31);
                    self.regs.insert(gfx_8_0::mm::CP_RB0_WPTR, value);
                    self.run_cp();
                }
                _ => {}
            }
        }
    }
}

/// Memoria del host simulada, compartida con [`FakeGpu::host`].
pub struct FakeHost {
    map: Rc<RefCell<BTreeMap<u64, u32>>>,
    bus: u64,
    len: usize,
}

impl crate::rings::HostMem for FakeHost {
    fn bus_addr(&self) -> u64 {
        self.bus
    }
    fn len(&self) -> usize {
        self.len
    }
    fn read32(&self, off: usize) -> u32 {
        self.map
            .borrow()
            .get(&(self.bus + off as u64))
            .copied()
            .unwrap_or(0)
    }
    fn write32(&self, off: usize, v: u32) {
        self.map.borrow_mut().insert(self.bus + off as u64, v);
    }
}

impl FakeGpu {
    pub fn host_mem(&self, bus: u64, len: usize) -> FakeHost {
        FakeHost {
            map: self.host.clone(),
            bus,
            len,
        }
    }
}

impl Card for FakeGpu {
    fn reg_read(&mut self, reg: u32) -> u32 {
        // Las escrituras a BAR2 llegan asincrónicamente al motor antes del sondeo.
        if !self.pending_doorbells.borrow().is_empty() {
            self.flush_doorbells();
        }
        use oss_3_0::mm as o;
        if [
            o::SDMA0_GFX_RB_RPTR,
            o::SDMA0_GFX_RB_WPTR,
            o::SDMA1_GFX_RB_RPTR,
            o::SDMA1_GFX_RB_WPTR,
        ]
        .contains(&reg)
        {
            self.sdma_status_reads += 1;
        }
        if reg == bif_5_0::mm::MM_DATA {
            return self.vram.get(&self.vram_pos()).copied().unwrap_or(0);
        }
        if reg == o::SRBM_STATUS2 {
            use oss_3_0::fields::SRBM_STATUS2 as s;
            let mut v = self.reg(reg);
            v = s::SDMA_BUSY.set(v, u32::from(self.sdma_hung[0]));
            return s::SDMA1_BUSY.set(v, u32::from(self.sdma_hung[1]));
        }
        if reg == gfx_8_0::mm::SQ_IND_DATA {
            // Una sola wave, en SE0/CU0/SIMD0/wave0.
            let idx = self.reg(gfx_8_0::mm::SQ_IND_INDEX);
            let sel = self.reg(gfx_8_0::mm::GRBM_GFX_INDEX);
            let here = sel & 0x00ff_00ff == 0 && idx & 0x3f == 0;
            return match (self.loop_wave, here, idx >> 16) {
                (Some(_), true, 0x12) => 0x0001_0000,
                (Some(pc), true, 0x18) => pc as u32,
                (Some(pc), true, 0x19) => (pc >> 32) as u32,
                (Some(_), true, 0x14) => 0x0670_0120,
                _ => 0,
            };
        }
        if reg == smu_7_1_3::mm::SMC_IND_DATA_11 {
            let a = self.reg(smu_7_1_3::mm::SMC_IND_INDEX_11);
            return self.smc.get(&a).copied().unwrap_or(0);
        }
        self.reg(reg)
    }

    fn reg_write(&mut self, reg: u32, value: u32) {
        if reg == bif_5_0::mm::MM_DATA {
            let p = self.vram_pos();
            self.vram.insert(p, value);
            return;
        }
        if reg == smu_7_1_3::mm::SMC_IND_DATA_11 {
            let a = self.reg(smu_7_1_3::mm::SMC_IND_INDEX_11);
            self.smc.insert(a, value);
            return;
        }
        if reg == gfx_8_0::mm::GRBM_SOFT_RESET
            && value & gfx_8_0::fields::GRBM_SOFT_RESET::SOFT_RESET_CP.mask != 0
            && !self.gfx_soft_reset_ignored
        {
            self.gfx_hung = false;
            self.regs.insert(gfx_8_0::mm::CP_RB0_RPTR, 0);
            self.regs.insert(gfx_8_0::mm::CP_RB_DOORBELL_CONTROL, 0);
        }
        // DOORBELL_HIT es pegajoso salvo que el CP haya recibido un soft reset.
        let value = if reg == gfx_8_0::mm::CP_RB_DOORBELL_CONTROL {
            (value & !(1 << 31)) | (self.reg(reg) & 1 << 31)
        } else {
            value
        };
        self.regs.insert(reg, value);
        if reg == gmc_8_1::mm::VM_CONTEXT1_CNTL2 && value & 1 == 1 && !self.fault_clear_ignored {
            self.regs
                .insert(gmc_8_1::mm::VM_CONTEXT1_PROTECTION_FAULT_STATUS, 0);
            self.regs
                .insert(gmc_8_1::mm::VM_CONTEXT1_PROTECTION_FAULT_ADDR, 0);
        }
        if reg == gmc_8_1::mm::VM_INVALIDATE_REQUEST && !self.ignore_tlb_invalidate {
            self.tlb
                .retain(|&(vmid, _), _| vmid == u32::MAX || value & (1 << vmid) == 0);
        }
        if reg == oss_3_0::mm::SRBM_SOFT_RESET && !self.soft_reset_ignored {
            use oss_3_0::{fields::SRBM_SOFT_RESET as sr, mm as o};
            for (inst, bit, off) in [
                (0, sr::SOFT_RESET_SDMA, 0),
                (1, sr::SOFT_RESET_SDMA1, 0x200),
            ] {
                if bit.get(value) == 1 {
                    self.sdma_hung[inst] = false;
                    self.regs.insert(o::SDMA0_GFX_RB_RPTR + off, 0);
                    self.regs.insert(o::SDMA0_F32_CNTL + off, 1);
                }
            }
        }
        match reg {
            r if r == smu_7_1_3::mm::SMC_MESSAGE_0 => self.smc_message(value as u16),
            r if r == oss_3_0::mm::SDMA0_GFX_RB_WPTR => self.run_sdma(0),
            r if r == oss_3_0::mm::SDMA1_GFX_RB_WPTR => self.run_sdma(0x200),
            // Con RB_RPTR_WR_ENA, escribir WPTR también fija RPTR (cp_gfx_resume).
            r if r == gfx_8_0::mm::CP_RB0_WPTR
                && self.reg(gfx_8_0::mm::CP_RB0_CNTL) & (1 << 31) != 0 =>
            {
                self.regs.insert(gfx_8_0::mm::CP_RB0_RPTR, value);
            }
            // Con DOORBELL_HIT en 1 el CP no toma el WPTR por registro: se relee 0
            // (`20261204-184116`, control MMIO tras H).
            r if r == gfx_8_0::mm::CP_RB0_WPTR
                && self.reg(gfx_8_0::mm::CP_RB_DOORBELL_CONTROL) & (1 << 31) != 0 =>
            {
                self.regs.insert(gfx_8_0::mm::CP_RB0_WPTR, 0);
            }
            r if r == gfx_8_0::mm::CP_RB0_WPTR => self.run_cp(),
            // SQ_CMD CMD=3 (kill): la wave termina y el CP sigue tras el flush.
            // `20261204-233315`: la wave reportó HW_ID.VM_ID 7 y un kill con
            // CHECK_VMID=1, VM_ID=0 no la mató. Solo mata si no filtra o si coincide.
            r if r == gfx_8_0::mm::SQ_CMD
                && value & 7 == 3
                && (value & 0x80 == 0 || value >> 28 == 7)
                && self.loop_wave.is_some() =>
            {
                self.loop_wave = None;
                self.run_cp();
            }
            _ => {}
        }
    }

    fn delay_us(&mut self, _us: u32) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use polaris_pro_core::vm::{pde_value, pte_value, Access, Backing};
    use polaris_regs::gmc_8_1::mm as gmc;

    const IB_VA: u64 = 0x1_0000_0000;
    const PD_MC: u64 = MC_BASE + 0x20_0000;
    const PT_MC: u64 = MC_BASE + 0x20_1000;
    const IB_MC: u64 = MC_BASE + 0x21_0000;

    fn put64(g: &mut FakeGpu, mc: u64, value: u64) {
        let off = FakeGpu::mc_to_vram(mc);
        g.vram.insert(off, value as u32);
        g.vram.insert(off + 4, (value >> 32) as u32);
    }

    #[test]
    fn indirect_ib_read_is_translated_by_vmid() {
        let mut g = FakeGpu::new();
        g.regs.insert(
            gmc::VM_CONTEXT0_PAGE_TABLE_BASE_ADDR + 1,
            (PD_MC >> 12) as u32,
        );
        g.regs.insert(gmc::VM_CONTEXT1_CNTL, 1);
        put64(&mut g, PD_MC + (IB_VA >> 22) * 8, pde_value(PT_MC).unwrap());
        put64(
            &mut g,
            PT_MC,
            pte_value(
                Backing::Vram { mc: IB_MC },
                Access {
                    read: true,
                    write: false,
                    execute: true,
                },
            )
            .unwrap(),
        );
        g.mc_write(IB_MC, 0xdead_beef);

        // VA mapeada: el IB se puede buscar por la VM.
        assert_eq!(g.mc_read_vmid(1, IB_VA), Some(0xdead_beef));
        // Si se pasa la dirección MC física como VA, la lectura debe fallar.
        assert_eq!(g.mc_read_vmid(1, IB_MC), None);
        // VMID1, lectura, página no presente.
        assert_eq!(
            g.reg(gmc::VM_CONTEXT1_PROTECTION_FAULT_STATUS),
            1 << 25 | 0x4
        );
        assert_eq!(
            g.reg(gmc::VM_CONTEXT1_PROTECTION_FAULT_ADDR),
            (IB_MC >> 12) as u32
        );
    }
}
