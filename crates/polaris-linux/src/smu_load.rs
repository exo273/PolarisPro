// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Carga de los microcódigos GFX/SDMA por el SMU, desde VRAM (fase 3.6, etapa A).
//!
//! Sigue `polaris10_start_smu` y `smu7_request_smu_load_fw` (Linux v6.12):
//!
//! 1. si el SMC no corre (`smu7_is_smc_ram_running`), cargarle su firmware en modo
//!    protegido o no, según `SMU_FIRMWARE.SMU_MODE`;
//! 2. leer `SoftRegisters` de la cabecera del firmware del SMC;
//! 3. copiar a VRAM las imágenes (como `amdgpu_ucode_init_bo`, con la tabla de saltos
//!    del MEC después de su ucode) y la tabla `SMU_DRAMData_TOC`;
//! 4. `SMU_DRAM_ADDR_HI/LO` (búfer de trabajo), `DRV_DRAM_ADDR_HI/LO` (TOC) y
//!    `LoadUcodes`, y esperar `UcodeLoadStatus`.
//!
//! amdgpu pone la TOC y el búfer de trabajo en VRAM (`smu7_init`); el de las imágenes
//! va en GTT salvo `debug_use_vram_fw_buf`. Aquí todo va en VRAM: no hace falta GART.
//! La VRAM se escribe por `MM_INDEX`/`MM_DATA`; las direcciones que recibe el SMU son
//! las del MC (`MC_VM_FB_LOCATION` + desplazamiento).
//!
//! No se hace `polaris10_avfs_event_mgr` (BTC de AVFS): no hace falta para cargar los
//! microcódigos, y sin DPM la tarjeta queda en el nivel de arranque.

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use polaris_atombios::atom::Card;
use polaris_regs::smu_7_1_3::{fields as f, ix, mm as smu_mm};
use polaris_regs::{bif_5_0, gmc_8_1};

use crate::gfx_sdma_firmware::PreparedImage;

pub const PAGE: u64 = 4096;
/// `SMU7_FIRMWARE_HEADER_LOCATION`.
pub const FW_HEADER: u32 = 0x2_0000;
/// `offsetof(SMU74_Firmware_Header, SoftRegisters)` (compilado de `smu74.h`).
pub const FW_HEADER_SOFT_REGISTERS: u32 = 48;
/// `offsetof(SMU74_SoftRegisters, UcodeLoadStatus)`.
pub const SOFT_REGS_UCODE_LOAD_STATUS: u32 = 108;
/// `smu_data->smu_buffer.data_size` en `smu7_init`.
pub const SMU_BUFFER_BYTES: u64 = 200 * 4096;
/// `AMDGPU_MAX_USEC_TIMEOUT`.
pub const TIMEOUT_US: u32 = 100_000;

// smu7_ppsmc.h
pub const MSG_TEST: u16 = 0x100;
pub const MSG_DRV_DRAM_ADDR_HI: u16 = 0x250;
pub const MSG_DRV_DRAM_ADDR_LO: u16 = 0x251;
pub const MSG_SMU_DRAM_ADDR_HI: u16 = 0x252;
pub const MSG_SMU_DRAM_ADDR_LO: u16 = 0x253;
pub const MSG_LOAD_UCODES: u16 = 0x254;

// smu_ucode_xfer_vi.h
pub const UCODE_ID_SDMA0: u16 = 1;
pub const UCODE_ID_SDMA1: u16 = 2;
pub const UCODE_ID_CP_CE: u16 = 3;
pub const UCODE_ID_CP_PFP: u16 = 4;
pub const UCODE_ID_CP_ME: u16 = 5;
pub const UCODE_ID_CP_MEC: u16 = 6;
pub const UCODE_ID_CP_MEC_JT1: u16 = 7;
pub const UCODE_ID_CP_MEC_JT2: u16 = 8;
pub const UCODE_ID_RLC_G: u16 = 10;
/// Lo que pide `smu7_request_smu_load_fw` en chips posteriores a Topaz.
pub const LOAD_MASK: u32 = 0x400 | 0x2 | 0x4 | 0x8 | 0x20 | 0x10 | 0x40;
pub const SMU_MAX_ENTRIES: usize = 12;
/// `sizeof(struct SMU_Entry)`.
pub const ENTRY_BYTES: usize = 28;
pub const TOC_BYTES: usize = 8 + SMU_MAX_ENTRIES * ENTRY_BYTES;

/// `struct SMU_Entry` (orden de campos de un host little-endian).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SmuEntry {
    pub id: u16,
    pub version: u16,
    pub image_addr: u64,
    pub data_size_byte: u32,
    pub flags: u16,
}

/// Dónde va cada cosa en VRAM (desplazamientos desde el inicio de la VRAM).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct VramPlan {
    pub toc: u64,
    pub smu_buffer: u64,
    /// (rol, desplazamiento, bytes a copiar).
    pub blobs: Vec<(&'static str, u64, Vec<u8>)>,
    pub entries: Vec<SmuEntry>,
    /// Primer desplazamiento libre, alineado a página.
    pub end: u64,
}

fn align(v: u64) -> u64 {
    v.div_ceil(PAGE) * PAGE
}

fn image<'a>(images: &'a [PreparedImage], role: &str) -> Result<&'a PreparedImage, String> {
    images
        .iter()
        .find(|i| i.role == role)
        .ok_or_else(|| format!("falta la imagen {role}"))
}

/// Arma la TOC y la disposición en VRAM a partir de `base` (desplazamiento en VRAM) y
/// `mc_base` (dirección MC del inicio de la VRAM). Es cálculo puro.
pub fn plan_vram(images: &[PreparedImage], base: u64, mc_base: u64) -> Result<VramPlan, String> {
    if !base.is_multiple_of(PAGE) {
        return Err("la base en VRAM debe ir alineada a página".into());
    }
    let mut p = VramPlan {
        toc: base,
        smu_buffer: base + PAGE,
        ..Default::default()
    };
    let mut at = p.smu_buffer + SMU_BUFFER_BYTES;
    let mut placed = std::collections::BTreeMap::new();
    // Orden de AMDGPU_UCODE_ID: SDMA0, SDMA1, CE, PFP, ME, MEC1 (+ JT), RLC_G.
    for role in ["sdma0", "sdma1", "ce", "pfp", "me", "mec", "rlc"] {
        let img = image(images, role)?;
        p.blobs.push((img.role, at, img.ucode.clone()));
        placed.insert(role, at);
        let mut size = align(img.ucode.len() as u64);
        if role == "mec" {
            // amdgpu_ucode_patch_jt: la JT va después del ucode alineado a página.
            let start = img.jt_offset as usize * 4;
            let end = start + img.jt_size as usize * 4;
            let jt = img
                .ucode
                .get(start..end)
                .ok_or("la tabla de saltos del MEC cae fuera del ucode")?
                .to_vec();
            p.blobs.push(("mec-jt", at + size, jt));
            size += align(u64::from(img.jt_size) * 4);
        }
        at += size;
    }
    p.end = at;
    let mc = |off: u64| mc_base + off;
    let ver = |role| image(images, role).map(|i| i.version as u16);
    let entry = |id, role: &'static str, flags| -> Result<SmuEntry, String> {
        let img = image(images, role)?;
        Ok(SmuEntry {
            id,
            version: img.version as u16,
            image_addr: mc(placed[role]),
            data_size_byte: img.versioned_size,
            flags,
        })
    };
    let mec = image(images, "mec")?;
    let mec_jt = SmuEntry {
        id: UCODE_ID_CP_MEC_JT1,
        version: ver("mec")?,
        image_addr: mc(placed["mec"] + align(u64::from(mec.versioned_size))),
        data_size_byte: mec.jt_size << 2,
        flags: 0,
    };
    // Orden de smu7_request_smu_load_fw.
    p.entries = vec![
        entry(UCODE_ID_RLC_G, "rlc", 1)?,
        entry(UCODE_ID_CP_CE, "ce", 0)?,
        entry(UCODE_ID_CP_PFP, "pfp", 0)?,
        entry(UCODE_ID_CP_ME, "me", 0)?,
        SmuEntry {
            data_size_byte: mec.jt_offset << 2,
            ..entry(UCODE_ID_CP_MEC, "mec", 1)?
        },
        mec_jt,
        SmuEntry {
            id: UCODE_ID_CP_MEC_JT2,
            ..mec_jt
        },
        entry(UCODE_ID_SDMA0, "sdma0", 0)?,
        entry(UCODE_ID_SDMA1, "sdma1", 0)?,
    ];
    Ok(p)
}

/// Bytes de `struct SMU_DRAMData_TOC` (versión 1).
pub fn toc_bytes(entries: &[SmuEntry]) -> Vec<u8> {
    let mut b = Vec::with_capacity(TOC_BYTES);
    b.extend(1u32.to_le_bytes());
    b.extend((entries.len() as u32).to_le_bytes());
    for e in entries.iter().take(SMU_MAX_ENTRIES) {
        b.extend(e.id.to_le_bytes());
        b.extend(e.version.to_le_bytes());
        b.extend(((e.image_addr >> 32) as u32).to_le_bytes());
        b.extend((e.image_addr as u32).to_le_bytes());
        b.extend([0u8; 8]); // meta_data_addr
        b.extend(e.data_size_byte.to_le_bytes());
        b.extend(e.flags.to_le_bytes());
        b.extend(0u16.to_le_bytes()); // num_register_entries
    }
    b.resize(TOC_BYTES, 0);
    b
}

// ---- Acceso al hardware ---------------------------------------------------------

pub fn smc_read(c: &mut dyn Card, addr: u32) -> u32 {
    c.reg_write(smu_mm::SMC_IND_INDEX_11, addr);
    c.reg_read(smu_mm::SMC_IND_DATA_11)
}

pub fn smc_write(c: &mut dyn Card, addr: u32, value: u32) {
    c.reg_write(smu_mm::SMC_IND_INDEX_11, addr);
    c.reg_write(smu_mm::SMC_IND_DATA_11, value);
}

fn smc_field_write(c: &mut dyn Card, addr: u32, field: polaris_regs::Field, v: u32) {
    let old = smc_read(c, addr);
    smc_write(c, addr, field.set(old, v));
}

/// Espera hasta `timeout_us` de reloj a que `cond` se cumpla. Devuelve los µs
/// esperados. El plazo no depende del coste de `cond`: una lectura MMIO lenta no
/// puede estirar el límite como cuando se contaban iteraciones.
pub fn wait_for(
    c: &mut dyn Card,
    timeout_us: u32,
    mut cond: impl FnMut(&mut dyn Card) -> bool,
) -> Option<u32> {
    const STEP: u32 = 10;
    let start = Instant::now();
    let limit = Duration::from_micros(u64::from(timeout_us));
    let elapsed_us = || u32::try_from(start.elapsed().as_micros()).unwrap_or(u32::MAX);
    loop {
        if cond(c) {
            return Some(elapsed_us());
        }
        if start.elapsed() >= limit {
            return None;
        }
        c.delay_us(STEP);
    }
}

/// `smu7_send_msg_to_smc[_with_parameter]`. Devuelve `SMC_RESP_0` (1 = bien,
/// 0xfe = mensaje no soportado).
pub fn send_msg(c: &mut dyn Card, msg: u16, arg: Option<u32>) -> Result<u32, String> {
    let resp = |c: &mut dyn Card| f::SMC_RESP_0::SMC_RESP.get(c.reg_read(smu_mm::SMC_RESP_0));
    wait_for(c, TIMEOUT_US, |c| resp(c) != 0)
        .ok_or_else(|| format!("mensaje {msg:#x}: el SMC no estaba libre"))?;
    if let Some(a) = arg {
        c.reg_write(smu_mm::SMC_MSG_ARG_0, a);
    }
    c.reg_write(smu_mm::SMC_RESP_0, 0);
    c.reg_write(smu_mm::SMC_MESSAGE_0, u32::from(msg));
    wait_for(c, TIMEOUT_US, |c| resp(c) != 0)
        .ok_or_else(|| format!("mensaje {msg:#x}: sin respuesta del SMC"))?;
    Ok(resp(c))
}

/// Escribe y lee VRAM por `MM_INDEX`/`MM_INDEX_HI`/`MM_DATA`
/// (`amdgpu_device_mm_access`), sin reescribir `MM_INDEX_HI` si no cambia.
pub struct Vram {
    hi: Option<u32>,
}

impl Default for Vram {
    fn default() -> Self {
        Self::new()
    }
}

impl Vram {
    pub fn new() -> Self {
        Self { hi: None }
    }

    fn select(&mut self, c: &mut dyn Card, pos: u64) {
        c.reg_write(bif_5_0::mm::MM_INDEX, (pos as u32) | 0x8000_0000);
        let hi = (pos >> 31) as u32;
        if self.hi != Some(hi) {
            c.reg_write(bif_5_0::mm::MM_INDEX_HI, hi);
            self.hi = Some(hi);
        }
    }

    pub fn write32(&mut self, c: &mut dyn Card, pos: u64, v: u32) {
        self.select(c, pos);
        c.reg_write(bif_5_0::mm::MM_DATA, v);
    }

    pub fn read32(&mut self, c: &mut dyn Card, pos: u64) -> u32 {
        self.select(c, pos);
        c.reg_read(bif_5_0::mm::MM_DATA)
    }

    /// Copia `bytes` (se completa con ceros hasta el dword).
    pub fn write_bytes(&mut self, c: &mut dyn Card, pos: u64, bytes: &[u8]) {
        for (i, ch) in bytes.chunks(4).enumerate() {
            let mut w = [0u8; 4];
            w[..ch.len()].copy_from_slice(ch);
            self.write32(c, pos + 4 * i as u64, u32::from_le_bytes(w));
        }
    }

    /// Cuántos dwords de `bytes` no coinciden al releer (muestra de `step` en `step`).
    pub fn verify(&mut self, c: &mut dyn Card, pos: u64, bytes: &[u8], step: usize) -> usize {
        let n = bytes.len().div_ceil(4);
        let mut idx: Vec<usize> = (0..n).step_by(step.max(1)).collect();
        if n > 0 && idx.last() != Some(&(n - 1)) {
            idx.push(n - 1);
        }
        idx.into_iter()
            .filter(|&i| {
                let mut w = [0u8; 4];
                let ch = &bytes[4 * i..(4 * i + 4).min(bytes.len())];
                w[..ch.len()].copy_from_slice(ch);
                self.read32(c, pos + 4 * i as u64) != u32::from_le_bytes(w)
            })
            .count()
    }
}

/// `vi_flush_hdp`: que lo escrito por el host llegue a la VRAM antes que la GPU lo lea.
pub fn flush_hdp(c: &mut dyn Card) {
    c.reg_write(bif_5_0::mm::HDP_MEM_COHERENCY_FLUSH_CNTL, 1);
    c.reg_read(bif_5_0::mm::HDP_MEM_COHERENCY_FLUSH_CNTL);
}

/// `vi_invalidate_hdp`: antes de leer lo que escribió la GPU.
pub fn invalidate_hdp(c: &mut dyn Card) {
    c.reg_write(polaris_regs::oss_3_0::mm::HDP_DEBUG0, 1);
    c.reg_read(polaris_regs::oss_3_0::mm::HDP_DEBUG0);
}

/// Dirección MC del inicio de la VRAM (`gmc_v8_0_vram_gtt_location`).
pub fn vram_mc_base(c: &mut dyn Card) -> u64 {
    u64::from(c.reg_read(gmc_8_1::mm::MC_VM_FB_LOCATION) & 0xffff) << 24
}

/// Estado del SMC antes de tocarlo.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SmcState {
    pub clock_cntl_0: u32,
    pub pc: u32,
    pub smu_firmware: u32,
    pub firmware_flags: u32,
    pub running: bool,
    pub protected_mode: bool,
    pub security_hard_key: bool,
}

pub fn smc_state(c: &mut dyn Card) -> SmcState {
    let clock_cntl_0 = smc_read(c, ix::SMC_SYSCON_CLOCK_CNTL_0);
    let pc = smc_read(c, ix::SMC_PC_C);
    let smu_firmware = smc_read(c, ix::SMU_FIRMWARE);
    SmcState {
        clock_cntl_0,
        pc,
        smu_firmware,
        firmware_flags: smc_read(c, ix::FIRMWARE_FLAGS),
        // smu7_is_smc_ram_running
        running: f::SMC_SYSCON_CLOCK_CNTL_0::ck_disable.get(clock_cntl_0) == 0 && pc >= 0x20100,
        protected_mode: f::SMU_FIRMWARE::SMU_MODE.get(smu_firmware) != 0,
        security_hard_key: f::SMU_FIRMWARE::SMU_SEL.get(smu_firmware) != 0,
    }
}

/// `smu7_upload_smc_firmware_data`: el ucode del SMC desde 0x20000, autoincremento.
fn upload_smc(c: &mut dyn Card, ucode: &[u8]) -> Result<(), String> {
    if !ucode.len().is_multiple_of(4) || ucode.len() > 0x2_0000 {
        return Err(format!("firmware del SMC de {} bytes", ucode.len()));
    }
    let cntl = smu_mm::SMC_IND_ACCESS_CNTL;
    let auto = f::SMC_IND_ACCESS_CNTL::AUTO_INCREMENT_IND_11;
    c.reg_write(smu_mm::SMC_IND_INDEX_11, FW_HEADER);
    let v = c.reg_read(cntl);
    c.reg_write(cntl, auto.set(v, 1));
    for ch in ucode.chunks(4) {
        c.reg_write(
            smu_mm::SMC_IND_DATA_11,
            u32::from_le_bytes([ch[0], ch[1], ch[2], ch[3]]),
        );
    }
    let v = c.reg_read(cntl);
    c.reg_write(cntl, auto.set(v, 0));
    Ok(())
}

/// `polaris10_start_smu_in_protection_mode` / `..._non_protection_mode`.
pub fn start_smc(
    c: &mut dyn Card,
    st: &SmcState,
    smc_ucode: &[u8],
    log: &mut String,
) -> Result<(), String> {
    let rst = f::SMC_SYSCON_RESET_CNTL::rst_reg;
    let ck = f::SMC_SYSCON_CLOCK_CNTL_0::ck_disable;
    let fw_irq = |c: &mut dyn Card| {
        f::FIRMWARE_FLAGS::INTERRUPTS_ENABLED.get(smc_read(c, ix::FIRMWARE_FLAGS)) == 1
    };
    if st.protected_mode {
        let _ = writeln!(log, "SMC: arranque en modo protegido");
        smc_field_write(c, ix::SMC_SYSCON_RESET_CNTL, rst, 1);
        upload_smc(c, smc_ucode)?;
        smc_write(c, ix::SMU_STATUS, 0);
        smc_field_write(c, ix::SMC_SYSCON_CLOCK_CNTL_0, ck, 0);
        smc_field_write(c, ix::SMC_SYSCON_RESET_CNTL, rst, 0);
        wait_for(c, TIMEOUT_US, |c| {
            f::RCU_UC_EVENTS::INTERRUPTS_ENABLED.get(smc_read(c, ix::RCU_UC_EVENTS)) == 1
        })
        .ok_or("SMC: RCU_UC_EVENTS.INTERRUPTS_ENABLED no llegó")?;
        let r = send_msg(c, MSG_TEST, Some(FW_HEADER))?;
        let _ = writeln!(log, "SMC: Test(0x20000) -> {r:#x}");
        wait_for(c, TIMEOUT_US, |c| {
            f::SMU_STATUS::SMU_DONE.get(smc_read(c, ix::SMU_STATUS)) != 0
        })
        .ok_or("SMC: SMU_STATUS.SMU_DONE no llegó")?;
        let status = smc_read(c, ix::SMU_STATUS);
        if f::SMU_STATUS::SMU_PASS.get(status) != 1 {
            return Err(format!(
                "SMC: el firmware no pasó la verificación (SMU_STATUS {status:#x})"
            ));
        }
        smc_write(c, ix::FIRMWARE_FLAGS, 0);
        smc_field_write(c, ix::SMC_SYSCON_RESET_CNTL, rst, 1);
        smc_field_write(c, ix::SMC_SYSCON_RESET_CNTL, rst, 0);
    } else {
        let _ = writeln!(log, "SMC: arranque sin protección");
        wait_for(c, TIMEOUT_US, |c| {
            f::RCU_UC_EVENTS::boot_seq_done.get(smc_read(c, ix::RCU_UC_EVENTS)) != 0
        })
        .ok_or("SMC: boot_seq_done no llegó")?;
        smc_write(c, ix::FIRMWARE_FLAGS, 0);
        smc_field_write(c, ix::SMC_SYSCON_RESET_CNTL, rst, 1);
        upload_smc(c, smc_ucode)?;
        // smu7_program_jump_on_start: bytes E0 00 80 40 en la dirección 0.
        smc_write(c, 0, 0xE000_8040);
        smc_field_write(c, ix::SMC_SYSCON_CLOCK_CNTL_0, ck, 0);
        smc_field_write(c, ix::SMC_SYSCON_RESET_CNTL, rst, 0);
    }
    wait_for(c, TIMEOUT_US, fw_irq).ok_or("SMC: FIRMWARE_FLAGS.INTERRUPTS_ENABLED no llegó")?;
    Ok(())
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SmuLoadReport {
    pub state: SmcState,
    pub started_smc: bool,
    pub soft_regs: u32,
    pub mc_base: u64,
    pub copied_bytes: usize,
    pub readback_bad: usize,
    pub responses: Vec<(u16, u32)>,
    pub status: u32,
    pub loaded: bool,
    pub waited_us: Option<u32>,
}

/// Etapa A completa. `smc_ucode` hace falta solo si el SMC no corre.
pub fn load_ucodes(
    c: &mut dyn Card,
    images: &[PreparedImage],
    smc_ucode: impl FnOnce(bool) -> Result<Vec<u8>, String>,
    vram_base: u64,
    log: &mut String,
) -> Result<(SmuLoadReport, VramPlan), String> {
    let mut r = SmuLoadReport {
        state: smc_state(c),
        ..Default::default()
    };
    let st = r.state;
    let _ = writeln!(
        log,
        "SMC: CLOCK_CNTL_0 {:#x}, PC {:#x}, SMU_FIRMWARE {:#x}, FIRMWARE_FLAGS {:#x}: {}{}{}",
        st.clock_cntl_0,
        st.pc,
        st.smu_firmware,
        st.firmware_flags,
        if st.running { "corre" } else { "detenido" },
        if st.protected_mode {
            ", modo protegido"
        } else {
            ""
        },
        if st.security_hard_key {
            ", clave dura"
        } else {
            ""
        },
    );
    if !st.running {
        let ucode = smc_ucode(st.security_hard_key)?;
        start_smc(c, &st, &ucode, log)?;
        r.started_smc = true;
        let now = smc_state(c);
        let _ = writeln!(
            log,
            "SMC: tras arrancar PC {:#x}, corre: {}",
            now.pc, now.running
        );
    }
    r.soft_regs = smc_read(c, FW_HEADER + FW_HEADER_SOFT_REGISTERS);
    if r.soft_regs == 0 || r.soft_regs >= 0x4_0000 || !r.soft_regs.is_multiple_of(4) {
        return Err(format!(
            "SoftRegisters {:#x} fuera de la SRAM del SMC",
            r.soft_regs
        ));
    }
    let status_addr = r.soft_regs + SOFT_REGS_UCODE_LOAD_STATUS;
    let _ = writeln!(
        log,
        "SoftRegisters {:#x}; UcodeLoadStatus antes {:#x}",
        r.soft_regs,
        smc_read(c, status_addr)
    );

    r.mc_base = vram_mc_base(c);
    let plan = plan_vram(images, vram_base, r.mc_base)?;
    let toc = toc_bytes(&plan.entries);
    let mut vram = Vram::new();
    for (role, off, bytes) in &plan.blobs {
        vram.write_bytes(c, *off, bytes);
        r.copied_bytes += bytes.len();
        let bad = vram.verify(c, *off, bytes, 97);
        r.readback_bad += bad;
        let _ = writeln!(
            log,
            "VRAM {off:#x} (MC {:#x}): {role}, {} bytes{}",
            r.mc_base + off,
            bytes.len(),
            if bad == 0 {
                String::new()
            } else {
                format!(", {bad} dwords distintos al releer")
            }
        );
    }
    vram.write_bytes(c, plan.toc, &toc);
    r.readback_bad += vram.verify(c, plan.toc, &toc, 1);
    flush_hdp(c);
    for e in &plan.entries {
        let _ = writeln!(
            log,
            "TOC id {:2} v{:#06x} MC {:#x} {} bytes flags {}",
            e.id, e.version, e.image_addr, e.data_size_byte, e.flags
        );
    }
    if r.readback_bad != 0 {
        return Err(format!(
            "VRAM: {} dwords no se releen igual",
            r.readback_bad
        ));
    }

    smc_write(c, status_addr, 0);
    let smu_buf = r.mc_base + plan.smu_buffer;
    let toc_mc = r.mc_base + plan.toc;
    for (msg, arg) in [
        (MSG_SMU_DRAM_ADDR_HI, (smu_buf >> 32) as u32),
        (MSG_SMU_DRAM_ADDR_LO, smu_buf as u32),
        (MSG_DRV_DRAM_ADDR_HI, (toc_mc >> 32) as u32),
        (MSG_DRV_DRAM_ADDR_LO, toc_mc as u32),
        (MSG_LOAD_UCODES, LOAD_MASK),
    ] {
        let resp = send_msg(c, msg, Some(arg))?;
        r.responses.push((msg, resp));
        let _ = writeln!(log, "mensaje {msg:#x}({arg:#x}) -> {resp:#x}");
    }
    // smu7_check_fw_load_finish
    r.waited_us = wait_for(c, TIMEOUT_US, |c| {
        smc_read(c, status_addr) & LOAD_MASK == LOAD_MASK
    });
    r.status = smc_read(c, status_addr);
    r.loaded = r.waited_us.is_some();
    let _ = writeln!(
        log,
        "UcodeLoadStatus {:#x} (se espera {LOAD_MASK:#x}){}",
        r.status,
        match r.waited_us {
            Some(us) => format!(", {us} us"),
            None => format!(", faltan {:#x}", LOAD_MASK & !r.status),
        }
    );
    Ok((r, plan))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(role: &'static str, version: u32, bytes: usize, jt: (u32, u32)) -> PreparedImage {
        PreparedImage {
            role,
            file_name: format!("{role}.bin"),
            version,
            versioned_size: bytes as u32,
            jt_offset: jt.0,
            jt_size: jt.1,
            ucode: (0..bytes).map(|i| i as u8).collect(),
        }
    }

    pub(crate) fn polaris_like() -> Vec<PreparedImage> {
        vec![
            img("pfp", 0xfe, 16788, (4096, 96)),
            img("me", 0xa7, 16788, (4096, 96)),
            img("ce", 0x8c, 8596, (2048, 96)),
            img("rlc", 0x11e, 16404, (0, 0)),
            img("mec", 0x2da, 262568, (65541, 101)),
            img("mec2", 0x2da, 262568, (65541, 101)),
            img("sdma0", 0x3a, 12436, (0, 0)),
            img("sdma1", 0x3a, 12436, (0, 0)),
        ]
    }

    #[test]
    fn toc_matches_smu7_request_smu_load_fw() {
        let mc = 0xF4_0000_0000;
        let p = plan_vram(&polaris_like(), 0x400_0000, mc).unwrap();
        let ids: Vec<u16> = p.entries.iter().map(|e| e.id).collect();
        assert_eq!(ids, [10, 3, 4, 5, 6, 7, 8, 1, 2]);
        // Las imágenes empiezan tras TOC (1 página) y búfer del SMU (200 páginas).
        let first = 0x400_0000 + PAGE + SMU_BUFFER_BYTES;
        assert_eq!(
            p.blobs[0],
            ("sdma0", first, polaris_like()[6].ucode.clone())
        );
        let mec = p.entries[4];
        assert_eq!((mec.flags, mec.data_size_byte), (1, 65541 * 4));
        // JT1 y JT2: misma dirección, justo después del ucode del MEC alineado.
        assert_eq!(p.entries[5].image_addr, mec.image_addr + align(262568));
        assert_eq!(p.entries[6].image_addr, p.entries[5].image_addr);
        assert_eq!(p.entries[5].data_size_byte, 101 * 4);
        assert_eq!(p.entries[0].flags, 1); // RLC_G
        assert!(p
            .entries
            .iter()
            .all(|e| e.image_addr % PAGE == 0 && e.image_addr >= mc));
        // La JT copiada sale de jt_offset*4 del ucode.
        let jt = p.blobs.iter().find(|b| b.0 == "mec-jt").unwrap();
        assert_eq!(jt.2.len(), 404);
        assert_eq!(jt.2[0], ((65541 * 4) % 256) as u8);
        assert_eq!(p.end % PAGE, 0);
    }

    #[test]
    fn toc_bytes_layout() {
        let e = SmuEntry {
            id: 10,
            version: 0x11e,
            image_addr: 0xF4_0400_1000,
            data_size_byte: 16404,
            flags: 1,
        };
        let b = toc_bytes(&[e]);
        assert_eq!(b.len(), 344);
        assert_eq!(&b[0..8], &[1, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(&b[8..12], &[10, 0, 0x1e, 1]);
        assert_eq!(&b[12..20], &[0xf4, 0, 0, 0, 0x00, 0x10, 0x00, 0x04]);
        assert_eq!(u32::from_le_bytes(b[28..32].try_into().unwrap()), 16404);
        assert_eq!(&b[32..36], &[1, 0, 0, 0]);
    }

    #[test]
    fn missing_image_or_unaligned_base_is_an_error() {
        let mut v = polaris_like();
        v.retain(|i| i.role != "rlc");
        assert!(plan_vram(&v, 0, 0).is_err());
        assert!(plan_vram(&polaris_like(), 12, 0).is_err());
    }

    #[test]
    fn load_ucodes_on_fake_gpu() {
        use crate::fake_gpu::{FakeGpu, MC_BASE, SOFT_REGS};
        let mut g = FakeGpu::new();
        let mut log = String::new();
        let (r, plan) = load_ucodes(
            &mut g,
            &polaris_like(),
            |_| panic!("el SMC ya corre: no debe pedir su firmware"),
            0x400_0000,
            &mut log,
        )
        .unwrap();
        assert!(r.loaded && !r.started_smc, "{log}");
        assert_eq!(
            (r.mc_base, r.soft_regs, r.readback_bad),
            (MC_BASE, SOFT_REGS, 0)
        );
        let msgs: Vec<u16> = g.messages.iter().map(|m| m.0).collect();
        assert_eq!(msgs, [0x252, 0x253, 0x250, 0x251, 0x254]);
        assert_eq!(g.messages[3].1, (MC_BASE + 0x400_0000) as u32);
        assert_eq!(g.messages[4].1, 0x47e);
        // El SMC leyó de la VRAM exactamente la TOC armada.
        assert_eq!(g.toc_seen.clone().unwrap(), toc_bytes(&plan.entries));
        // Y el ucode del MEC está donde dice la TOC.
        let mec = plan.entries[4];
        let off = mec.image_addr - MC_BASE;
        assert_eq!(g.vram_bytes(off, 64), polaris_like()[4].ucode[..64]);
    }

    #[test]
    fn load_ucodes_reports_missing_bits() {
        use crate::fake_gpu::FakeGpu;
        let mut g = FakeGpu::new();
        g.smc_loads = false;
        let mut log = String::new();
        let (r, _) = load_ucodes(
            &mut g,
            &polaris_like(),
            |_| unreachable!(),
            0x400_0000,
            &mut log,
        )
        .unwrap();
        assert!(!r.loaded);
        assert!(log.contains("faltan 0x47e"), "{log}");
    }

    #[test]
    fn stopped_smc_asks_for_its_firmware() {
        use crate::fake_gpu::FakeGpu;
        let mut g = FakeGpu::new();
        g.smc.insert(ix::SMC_PC_C, 0); // detenido
        let mut log = String::new();
        let r = load_ucodes(
            &mut g,
            &polaris_like(),
            |_| Err("sin firmware SMC".into()),
            0,
            &mut log,
        );
        assert_eq!(r.unwrap_err(), "sin firmware SMC");
        assert!(log.contains("detenido"));
    }
}
