// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Motor SDMA1 de la RX 580 para el kext de macOS (fase 6, backend de hardware).
//!
//! Generaliza la prueba de `kext/hw-probe` que pasó en la tarjeta el 2026-12-08
//! (SDMA1 escribió en VRAM en 10 µs con VMID 0 tal como lo deja Apple con
//! `-amd_no_dgpu_accel`): mismo orden que `sdma_v3_0_start` + `gfx_resume` para una
//! instancia, sin doorbell, sin sondeo de WPTR y sin TRAP (el IH está apagado).
//!
//! Todo vive en una ventana fija de 1 MiB de VRAM, lejos de las superficies de
//! pantalla: anillo, página de writeback y un área para buffers. La ventana es una
//! ubicación candidata, no una reserva de VRAM. El motor solo escribe
//! los registros de [`WRITABLE`]; los envíos son síncronos (se espera la fence antes de
//! volver), así que el anillo nunca tiene más de un envío en vuelo.

use polaris_pm4::{sdma, Stream};

/// Registros en dwords (`oss_3_0`, `bif_5_0`, `gmc_8_1`, `dce_11_2`). SDMA1 = SDMA0 + 0x200.
pub mod reg {
    pub const MC_VM_FB_LOCATION: u32 = 0x0809;
    pub const HDP_NONSURFACE_BASE: u32 = 0x0b01;
    pub const HDP_DEBUG0: u32 = 0x0bcc;
    pub const CONFIG_MEMSIZE: u32 = 0x150a;
    pub const HDP_MEM_COHERENCY_FLUSH_CNTL: u32 = 0x1520;
    pub const GB_ADDR_CONFIG: u32 = 0x263e;
    pub const UCODE_ADDR: u32 = 0x3600;
    pub const UCODE_DATA: u32 = 0x3601;
    pub const CLK_CTRL: u32 = 0x3603;
    pub const CNTL: u32 = 0x3604;
    pub const CHICKEN_BITS: u32 = 0x3605;
    pub const TILING_CONFIG: u32 = 0x3606;
    pub const SEM_WAIT_FAIL_TIMER_CNTL: u32 = 0x3609;
    pub const STATUS_REG: u32 = 0x360d;
    pub const F32_CNTL: u32 = 0x3612;
    pub const GFX_RB_CNTL: u32 = 0x3680;
    pub const GFX_RB_BASE: u32 = 0x3681;
    pub const GFX_RB_BASE_HI: u32 = 0x3682;
    pub const GFX_RB_RPTR: u32 = 0x3683;
    pub const GFX_RB_WPTR: u32 = 0x3684;
    pub const GFX_RB_WPTR_POLL_CNTL: u32 = 0x3685;
    pub const GFX_RB_WPTR_POLL_ADDR_HI: u32 = 0x3686;
    pub const GFX_RB_WPTR_POLL_ADDR_LO: u32 = 0x3687;
    pub const GFX_RB_RPTR_ADDR_HI: u32 = 0x3688;
    pub const GFX_RB_RPTR_ADDR_LO: u32 = 0x3689;
    pub const GFX_IB_CNTL: u32 = 0x368a;
    pub const GFX_IB_RPTR: u32 = 0x368b;
    pub const GFX_IB_OFFSET: u32 = 0x368c;
    pub const GFX_CONTEXT_STATUS: u32 = 0x3691;
    pub const GFX_DOORBELL: u32 = 0x3692;
    pub const RLC0_IB_CNTL: u32 = 0x370a;
    pub const RLC1_IB_CNTL: u32 = 0x378a;
    /// `DCPn_GRPH_ENABLE` de los seis controladores; `+4` dirección baja, `+7` alta.
    pub const GRPH_ENABLE: [u32; 6] = [0x1a00, 0x1c00, 0x1e00, 0x4000, 0x4200, 0x4400];
    /// `DCPn_CUR_CONTROL`; `+1` dirección baja, `+3` alta.
    pub const CUR_CONTROL: [u32; 6] = [0x1a66, 0x1c66, 0x1e66, 0x4066, 0x4266, 0x4466];
}

/// Únicos registros que el motor escribe.
pub const WRITABLE: [u32; 26] = [
    reg::HDP_DEBUG0,
    reg::HDP_MEM_COHERENCY_FLUSH_CNTL,
    reg::UCODE_ADDR,
    reg::UCODE_DATA,
    reg::CLK_CTRL,
    reg::CNTL,
    reg::CHICKEN_BITS,
    reg::TILING_CONFIG,
    reg::SEM_WAIT_FAIL_TIMER_CNTL,
    reg::F32_CNTL,
    reg::GFX_RB_CNTL,
    reg::GFX_RB_BASE,
    reg::GFX_RB_BASE_HI,
    reg::GFX_RB_RPTR,
    reg::GFX_RB_WPTR,
    reg::GFX_RB_WPTR_POLL_CNTL,
    reg::GFX_RB_WPTR_POLL_ADDR_HI,
    reg::GFX_RB_WPTR_POLL_ADDR_LO,
    reg::GFX_RB_RPTR_ADDR_HI,
    reg::GFX_RB_RPTR_ADDR_LO,
    reg::GFX_IB_CNTL,
    reg::GFX_IB_RPTR,
    reg::GFX_IB_OFFSET,
    reg::GFX_DOORBELL,
    reg::RLC0_IB_CNTL,
    reg::RLC1_IB_CNTL,
];

/// Desplazamiento de la ventana dentro de BAR0 (y de la VRAM): el último MiB de los
/// primeros 256 MiB, el mismo sitio que usó la prueba del paso 3.
pub const WINDOW_OFFSET: u64 = 0x0ff0_0000;
pub const WINDOW_BYTES: u64 = 1 << 20;
const RING: u64 = 0;
const RING_DW: u32 = 1024;
const WB: u64 = 0x1000;
const WB_RPTR: u64 = WB;
const WB_FENCE: u64 = WB + 16;
const WB_POLL: u64 = WB + 48;
/// Área de buffers del cliente: el resto de la ventana.
pub const POOL_OFFSET: u64 = 0x2000;
pub const POOL_BYTES: u64 = WINDOW_BYTES - POOL_OFFSET;
/// Ninguna superficie de pantalla (ni el cursor) puede estar a menos de esto.
pub const SCANOUT_GUARD: u64 = 32 << 20;
/// Dwords por envío: relleno a 16 como `amdgpu_ring_commit` (align_mask 0xf).
const ALIGN_DW: u32 = 16;

/// Registros MMIO (índices en dwords). El adaptador garantiza accesos volátiles.
pub trait Regs {
    fn read(&self, reg: u32) -> u32;
    fn write(&self, reg: u32, value: u32);
}

/// La ventana de VRAM vista desde la CPU (desplazamientos dentro de la ventana).
pub trait Window {
    fn read32(&self, offset: u64) -> u32;
    fn write32(&self, offset: u64, value: u32);
    /// Ordena las escrituras de la CPU antes de avisar a la GPU (`sfence` con WC).
    fn store_fence(&self);
}

/// Reloj para los sondeos (el kext usa `IODelay`).
pub trait Delay {
    fn delay_us(&self, us: u32);
}

/// Admisión de un solo uso por dispositivo durante el arranque de laboratorio.
/// No hay API de reset: salir del cliente no demuestra que haya cesado el DMA.
///
/// ```compile_fail
/// use polaris_pro_core::sdma1::Admission;
/// use core::sync::atomic::Ordering;
/// let gate = Admission::default();
/// gate.taken.store(false, Ordering::Release);
/// ```
#[derive(Default)]
pub struct Admission {
    taken: core::sync::atomic::AtomicBool,
}

impl Admission {
    pub const fn new() -> Self {
        Self {
            taken: core::sync::atomic::AtomicBool::new(false),
        }
    }

    fn take(&self) -> bool {
        !self.taken.swap(true, core::sync::atomic::Ordering::AcqRel)
    }
}

/// Garantías del adaptador, no deducibles leyendo registros ni desde el ABI de usuario.
///
/// # Safety
/// Una respuesta positiva garantiza propiedad exclusiva de SDMA1 o una reserva real
/// del rango MC solicitado, respectivamente. Registros y ventana deben pertenecer
/// a ese mismo dispositivo. Todos sus alias deben devolver la misma admisión,
/// persistente durante el arranque: no se puede sustituir al cerrar un cliente.
/// Ambas garantías deben durar mientras pueda operar un `Engine`; la reserva
/// debe mantenerse además hasta confirmar el cese de DMA.
pub unsafe trait HardwareClaim: Regs + Window {
    fn admission(&self) -> &Admission;
    fn owns_sdma1(&self) -> bool;
    fn reserves_vram(&self, mc_base: u64, bytes: u64) -> bool;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum EngineError {
    /// Discriminantes desde 1: la interfaz C usa 0 para "sin error".
    OwnershipRequired = 1,
    ReservationRequired,
    /// BAR0 no empieza en la base de la VRAM (`HDP_NONSURFACE_BASE`).
    Bar0NotAtVram,
    /// BAR0 o la VRAM no alcanzan para la ventana.
    WindowOutOfRange,
    /// Una superficie de pantalla o el cursor están a menos de [`SCANOUT_GUARD`].
    NearScanout,
    /// SDMA1 ya tiene un anillo activo (otro driver lo usa).
    InUse,
    /// Firmware vacío, desalineado o mayor que la RAM de microcódigo.
    BadFirmware,
    /// El motor no está arrancado.
    Stopped,
    /// Argumentos fuera de rango (dirección, tamaño o alineación).
    BadArgument,
    /// La fence no llegó a tiempo; el motor queda detenido.
    Timeout,
}

/// Lo que se comprobó antes de tocar nada.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Topology {
    /// Dirección MC del inicio de la VRAM.
    pub fb_mc: u64,
    pub vram_bytes: u64,
    /// Dirección MC del inicio de la ventana.
    pub window_mc: u64,
}

fn overlaps(a: u64, a_len: u64, b: u64, b_len: u64) -> bool {
    a < b.saturating_add(b_len) && b < a.saturating_add(a_len)
}

/// Descarta conflictos visibles sin escribir registros. No reserva VRAM ni
/// demuestra propiedad exclusiva de SDMA1; el adaptador debe garantizar ambas.
pub fn check(r: &dyn Regs, bar0_bytes: u64) -> Result<Topology, EngineError> {
    check_with_console(r, bar0_bytes, None)
}

/// Como [`check`], y además rechaza la ventana si la consola de arranque de XNU
/// (`PE_state.video`, en el BAR0) queda a menos de [`SCANOUT_GUARD`]. `console` es
/// `(inicio MC, bytes)` ya traducido desde la dirección física.
pub fn check_with_console(
    r: &dyn Regs,
    bar0_bytes: u64,
    console: Option<(u64, u64)>,
) -> Result<Topology, EngineError> {
    let fb_mc = u64::from(r.read(reg::MC_VM_FB_LOCATION) & 0xffff) << 24;
    let vram_bytes = u64::from(r.read(reg::CONFIG_MEMSIZE)) << 20;
    if r.read(reg::HDP_NONSURFACE_BASE) != (fb_mc >> 8) as u32 {
        return Err(EngineError::Bar0NotAtVram);
    }
    let end = WINDOW_OFFSET + WINDOW_BYTES;
    if bar0_bytes < end || vram_bytes < end {
        return Err(EngineError::WindowOutOfRange);
    }
    let window_mc = fb_mc + WINDOW_OFFSET;
    let lo = window_mc.saturating_sub(SCANOUT_GUARD);
    let guard = WINDOW_BYTES + 2 * SCANOUT_GUARD;
    for base in reg::GRPH_ENABLE {
        if r.read(base) & 1 != 0 {
            for (low, high) in [(4, 7), (5, 8)] {
                let s =
                    (u64::from(r.read(base + high)) << 32) | u64::from(r.read(base + low) & !0xff);
                if overlaps(s, 1, lo, guard) {
                    return Err(EngineError::NearScanout);
                }
            }
        }
    }
    for base in reg::CUR_CONTROL {
        if r.read(base) & 1 != 0 {
            let s = (u64::from(r.read(base + 3)) << 32) | u64::from(r.read(base + 1) & !0xfff);
            if overlaps(s, 1, lo, guard) {
                return Err(EngineError::NearScanout);
            }
        }
    }
    if console.is_some_and(|(c, len)| overlaps(c, len.max(1), lo, guard)) {
        return Err(EngineError::NearScanout);
    }
    if r.read(reg::GFX_RB_CNTL) & 1 != 0 {
        return Err(EngineError::InUse);
    }
    Ok(Topology {
        fb_mc,
        vram_bytes,
        window_mc,
    })
}

/// Escrituras de registro solo dentro de [`WRITABLE`]. Una escritura fuera de la lista es
/// un error de programación: se ignora y se cuenta.
struct Guarded<'a> {
    r: &'a dyn Regs,
    rejected: core::cell::Cell<u32>,
}

impl Guarded<'_> {
    fn read(&self, reg: u32) -> u32 {
        self.r.read(reg)
    }
    fn write(&self, reg: u32, v: u32) {
        if WRITABLE.contains(&reg) {
            self.r.write(reg, v);
        } else {
            self.rejected.set(self.rejected.get() + 1);
        }
    }
    fn rmw(&self, reg: u32, clear: u32, set: u32) {
        self.write(reg, (self.read(reg) & !clear) | set);
    }
}

#[derive(Clone, Copy)]
enum Transfer {
    Fill(u32),
    Copy(u64),
    Control(u32),
}

/// Estado del motor. Vive en el kext mientras el servicio esté activo.
pub struct Engine<'a> {
    device: &'a dyn HardwareClaim,
    topo: Topology,
    running: bool,
    timed_out: bool,
    started: bool,
    /// Próxima posición de escritura en el anillo (dwords).
    wptr: u32,
    seq: u32,
    sample: [u32; 5], // espera, señal observada/esperada, RPTR observado/esperado
    /// Escrituras de registro rechazadas por la lista blanca (debe quedar en 0).
    pub rejected: u32,
}

impl<'a> Engine<'a> {
    /// Admite el motor sin realizar escrituras en MMIO ni VRAM.
    /// `start` y `fill` no aceptan un segundo adaptador.
    ///
    /// ```compile_fail
    /// use polaris_pro_core::sdma1::{Engine, HardwareClaim};
    /// fn swap_device(engine: &mut Engine<'_>, other: &dyn HardwareClaim) {
    ///     let _ = engine.start(other, other, &[1, 0, 0, 0], 0x3a);
    /// }
    /// ```
    pub fn attach(claim: &'a dyn HardwareClaim, bar0_bytes: u64) -> Result<Self, EngineError> {
        if !claim.owns_sdma1() {
            return Err(EngineError::OwnershipRequired);
        }
        // Serializa antes de leer MMIO. Un preflight fallido consume igualmente
        // el intento de laboratorio: no hay reapertura ni reset desde el cliente.
        if !claim.admission().take() {
            return Err(EngineError::InUse);
        }
        let topo = check(claim, bar0_bytes)?;
        if !claim.reserves_vram(topo.window_mc, WINDOW_BYTES) {
            return Err(EngineError::ReservationRequired);
        }
        Ok(Self {
            device: claim,
            topo,
            running: false,
            timed_out: false,
            started: false,
            wptr: 0,
            seq: 0,
            sample: [0; 5],
            rejected: 0,
        })
    }

    /// Starting the engine obliges the caller to retain its window until a verified reset or isolation.
    pub(crate) fn dma_unconfirmed(&self) -> bool {
        self.started
    }

    pub fn topology(&self) -> Topology {
        self.topo
    }

    pub fn running(&self) -> bool {
        self.running
    }

    /// Dirección MC de un desplazamiento del área de buffers.
    pub fn pool_mc(&self, offset: u64) -> u64 {
        self.topo.window_mc + POOL_OFFSET + offset
    }

    fn halt(g: &Guarded) {
        g.rmw(reg::GFX_RB_CNTL, 1, 0);
        g.rmw(reg::GFX_IB_CNTL, 1, 0);
        g.rmw(reg::F32_CNTL, 0, 1);
    }

    fn flush_hdp(g: &Guarded) {
        g.write(reg::HDP_MEM_COHERENCY_FLUSH_CNTL, 1);
        let _ = g.read(reg::HDP_MEM_COHERENCY_FLUSH_CNTL);
    }

    fn invalidate_hdp(g: &Guarded) {
        g.write(reg::HDP_DEBUG0, 1);
        // No posted-write readback from BAR5 while SDMA1 may be stalled.
    }

    /// Carga el microcódigo (`ucode` en dwords little-endian) y deja el anillo listo.
    /// El adaptador debe poseer SDMA1 en exclusiva y reservar la ventana antes de llamar.
    /// Un timeout no autoriza liberar la ventana: primero debe confirmar el cese de DMA.
    pub fn start(&mut self, ucode: &[u8], version: u32) -> Result<(), EngineError> {
        if self.timed_out {
            return Err(EngineError::Timeout);
        }
        if self.running {
            return Err(EngineError::InUse);
        }
        if self.started {
            return Err(EngineError::Stopped);
        }
        // No aceptar una carga mayor que el microcódigo validado de Polaris10.
        if ucode.is_empty() || !ucode.len().is_multiple_of(4) || ucode.len() > 12_436 {
            return Err(EngineError::BadFirmware);
        }
        let g = Guarded {
            r: self.device,
            rejected: core::cell::Cell::new(0),
        };
        let t = self.topo;
        let w = self.device;
        self.started = true;
        // sdma_v3_0_hw_init: golden; start: sin cambio de contexto, motor detenido.
        Self::halt(&g);
        g.rmw(reg::CHICKEN_BITS, 0xfc91_0007, 0x0081_0007);
        g.rmw(reg::CLK_CTRL, 0xff00_0fff, 0);
        for ib in [reg::GFX_IB_CNTL, reg::RLC0_IB_CNTL, reg::RLC1_IB_CNTL] {
            g.rmw(ib, 0x800f_0111, 0x100);
        }
        // AUTO_CTXSW 0, TRAP 0, ATC_L1 1.
        g.rmw(reg::CNTL, (1 << 18) | 1, 1 << 1);
        // sdma_v3_0_load_microcode.
        g.write(reg::UCODE_ADDR, 0);
        for &word in ucode.as_chunks::<4>().0 {
            g.write(reg::UCODE_DATA, u32::from_le_bytes(word));
        }
        g.write(reg::UCODE_ADDR, version);
        // Anillo de NOP y writeback a cero.
        for i in 0..u64::from(RING_DW) {
            w.write32(RING + 4 * i, sdma::RING_NOP);
        }
        for off in [WB_RPTR, WB_FENCE, WB_FENCE + 4, WB_POLL] {
            w.write32(off, 0);
        }
        w.store_fence();
        // sdma_v3_0_gfx_resume para SDMA1.
        g.write(reg::TILING_CONFIG, g.read(reg::GB_ADDR_CONFIG) & 0x70);
        g.write(reg::SEM_WAIT_FAIL_TIMER_CNTL, 0);
        let mut rb = g.read(reg::GFX_RB_CNTL);
        rb = (rb & !0x3e & !0x0f00_0000) | (RING_DW.trailing_zeros() << 1);
        g.write(reg::GFX_RB_CNTL, rb);
        g.write(reg::GFX_RB_RPTR, 0);
        g.write(reg::GFX_RB_WPTR, 0);
        g.write(reg::GFX_IB_RPTR, 0);
        g.write(reg::GFX_IB_OFFSET, 0);
        let rptr = t.window_mc + WB_RPTR;
        g.write(reg::GFX_RB_RPTR_ADDR_HI, (rptr >> 32) as u32);
        g.write(reg::GFX_RB_RPTR_ADDR_LO, rptr as u32 & !3);
        rb |= 1 << 12; // RPTR_WRITEBACK_ENABLE
        let ring = t.window_mc + RING;
        g.write(reg::GFX_RB_BASE, (ring >> 8) as u32);
        g.write(reg::GFX_RB_BASE_HI, (ring >> 40) as u32);
        g.rmw(reg::GFX_DOORBELL, 1 << 28, 0);
        let poll = t.window_mc + WB_POLL;
        g.write(reg::GFX_RB_WPTR_POLL_ADDR_LO, poll as u32);
        g.write(reg::GFX_RB_WPTR_POLL_ADDR_HI, (poll >> 32) as u32);
        g.rmw(reg::GFX_RB_WPTR_POLL_CNTL, 1, 0);
        g.write(reg::GFX_RB_CNTL, rb | 1);
        g.rmw(reg::GFX_IB_CNTL, 0, 1);
        Self::flush_hdp(&g);
        g.rmw(reg::F32_CNTL, 1, 0);
        self.rejected += g.rejected.get();
        self.wptr = 0;
        self.running = true;
        Ok(())
    }

    /// Solicita detener SDMA1 sin permitir rearmarlo. No confirma el cese de DMA.
    pub fn stop(&mut self) {
        if !self.running {
            return;
        }
        let g = Guarded {
            r: self.device,
            rejected: core::cell::Cell::new(0),
        };
        Self::halt(&g);
        self.rejected += g.rejected.get();
        self.running = false;
    }

    /// Rellena `bytes` en la dirección MC `dst` y espera la fence. `dst` debe estar
    /// dentro del área de buffers de la ventana.
    pub fn fill(
        &mut self,
        d: &dyn Delay,
        dst: u64,
        value: u32,
        bytes: u64,
        timeout_us: u32,
    ) -> Result<u32, EngineError> {
        self.submit(d, dst, bytes, timeout_us, Transfer::Fill(value))
    }

    /// Copia entre rangos disjuntos del pool, sin acceso a memoria del host.
    pub fn copy(
        &mut self,
        d: &dyn Delay,
        src: u64,
        dst: u64,
        bytes: u64,
        timeout_us: u32,
    ) -> Result<u32, EngineError> {
        self.submit(d, dst, bytes, timeout_us, Transfer::Copy(src))
    }

    fn valid_range(&self, start: u64, bytes: u64) -> bool {
        let pool = self.pool_mc(0);
        bytes != 0
            && start.is_multiple_of(4)
            && bytes.is_multiple_of(4)
            && start >= pool
            && start
                .checked_add(bytes)
                .is_some_and(|end| end <= pool + POOL_BYTES)
    }

    fn submit(
        &mut self,
        d: &dyn Delay,
        dst: u64,
        bytes: u64,
        timeout_us: u32,
        transfer: Transfer,
    ) -> Result<u32, EngineError> {
        if !self.running {
            return Err(EngineError::Stopped);
        }
        let w = self.device;
        if !self.valid_range(dst, bytes) {
            return Err(EngineError::BadArgument);
        }
        if let Transfer::Copy(src) = transfer {
            if !self.valid_range(src, bytes) || overlaps(src, bytes, dst, bytes) {
                return Err(EngineError::BadArgument);
            }
        }
        let mut buf = [sdma::RING_NOP; 32];
        let seq = self.seq.wrapping_add(1).max(1);
        let len = {
            let mut s = Stream::new(&mut buf);
            match transfer {
                Transfer::Control(value) if bytes == 4 => sdma::write_linear(&mut s, dst, &[value]),
                Transfer::Control(_) => return Err(EngineError::BadArgument),
                Transfer::Fill(value) => sdma::constant_fill(&mut s, dst, value, bytes as u32),
                Transfer::Copy(src) => sdma::copy_linear(&mut s, src, dst, bytes as u32),
            }
            .map_err(|_| EngineError::BadArgument)?;
            if !matches!(transfer, Transfer::Control(_)) {
                let f = self.topo.window_mc + WB_FENCE;
                // Linux c343a27ed908: NOP previo a FENCE para evitar cuelgues de SDMA 3.x.
                s.emit(&[
                    sdma::RING_NOP,
                    sdma::header(sdma::OP_FENCE, 0),
                    f as u32,
                    (f >> 32) as u32,
                    seq,
                ])
                .map_err(|_| EngineError::BadArgument)?;
            }
            s.len() as u32
        };
        let len = len.div_ceil(ALIGN_DW) * ALIGN_DW;
        let g = Guarded {
            r: self.device,
            rejected: core::cell::Cell::new(0),
        };
        // Si no cabe hasta el final del anillo, se rellena con NOP y se vuelve a 0.
        let mut start = self.wptr;
        if start + len > RING_DW {
            for i in start..RING_DW {
                w.write32(RING + 4 * u64::from(i), sdma::RING_NOP);
            }
            start = 0;
        }
        for i in 0..len {
            w.write32(RING + 4 * u64::from(start + i), buf[i as usize]);
        }
        w.store_fence();
        Self::flush_hdp(&g);
        let wptr = (start + len) % RING_DW;
        // Con el salto, el motor consume primero los NOP hasta el final del anillo.
        let stop = [
            (reg::GFX_RB_CNTL, g.read(reg::GFX_RB_CNTL) & !1),
            (reg::GFX_IB_CNTL, g.read(reg::GFX_IB_CNTL) & !1),
            (reg::F32_CNTL, g.read(reg::F32_CNTL) | 1),
        ];
        g.write(reg::GFX_RB_WPTR, wptr * 4);
        self.wptr = wptr;
        self.seq = seq;
        let mut waited = 0;
        loop {
            Self::invalidate_hdp(&g);
            let (signal, expected) = if let Transfer::Control(value) = transfer {
                (w.read32(dst - self.topo.window_mc), value)
            } else {
                (w.read32(WB_FENCE), seq)
            };
            let rptr = w.read32(WB_RPTR);
            self.sample = [waited, signal, expected, rptr, wptr * 4];
            if signal == expected && rptr == wptr * 4 {
                break;
            }
            if waited == timeout_us {
                for (reg, value) in stop {
                    g.write(reg, value);
                }
                self.running = false;
                self.timed_out = true;
                self.rejected += g.rejected.get();
                return Err(EngineError::Timeout);
            }
            let step = (timeout_us - waited).min(10);
            d.delay_us(step);
            waited += step;
        }
        self.rejected += g.rejected.get();
        Ok(waited)
    }

    /// `STATUS_REG`, `RPTR`, `CONTEXT_STATUS` y `F32_CNTL` para diagnóstico.
    pub fn status(r: &dyn Regs) -> [u32; 4] {
        [
            r.read(reg::STATUS_REG),
            r.read(reg::GFX_RB_RPTR),
            r.read(reg::GFX_CONTEXT_STATUS),
            r.read(reg::F32_CNTL),
        ]
    }
}

/// Prueba de humo del motor en el kernel: arranca SDMA1, rellena un rango del pool
/// rodeado de centinelas escritos por la CPU, comprueba datos y centinelas, y deja
/// SDMA1 detenido pase lo que pase.
pub const SELFTEST_OFFSET: u64 = 0x1000;
pub const SELFTEST_BYTES: u64 = 0x1000;
pub const SELFTEST_VALUE: u32 = 0x504f_4c41; // "POLA"
pub const SELFTEST_SENTINEL: u32 = 0x5a5a_a5a5;
const SELFTEST_TIMEOUT_US: u32 = 200_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum SelftestStage {
    Start = 1,
    Fill = 2,
    Verify = 3,
    Done = 4,
    Control = 6,
    Copy = 7,
    VerifyCopy = 8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SelftestReport {
    /// Última etapa alcanzada (`Done` si todo pasó).
    pub stage: SelftestStage,
    pub error: Option<EngineError>,
    pub waited_us: u32,
    /// Primer y último dword del rango tras el relleno.
    pub seen: u32,
    pub seen_last: u32,
    /// Centinelas intactos (0..=2).
    pub sentinels_ok: u32,
    /// STATUS_REG, RPTR, CONTEXT_STATUS y F32_CNTL antes de detener el motor.
    pub status: [u32; 4],
    pub sample: [u32; 5],
    pub fills_verified: u32,
    pub copies_verified: u32,
}

pub fn selftest(e: &mut Engine<'_>, d: &dyn Delay, ucode: &[u8], version: u32) -> SelftestReport {
    run_fill_test(e, d, ucode, version, None)
}

pub(crate) fn run_fill_test(
    e: &mut Engine<'_>,
    d: &dyn Delay,
    ucode: &[u8],
    version: u32,
    requested: Option<u32>,
) -> SelftestReport {
    run_transfer_test(e, d, ucode, version, requested, false)
}

pub(crate) fn copy_selftest(
    e: &mut Engine<'_>,
    d: &dyn Delay,
    ucode: &[u8],
    version: u32,
) -> SelftestReport {
    run_transfer_test(e, d, ucode, version, None, true)
}

fn run_transfer_test(
    e: &mut Engine<'_>,
    d: &dyn Delay,
    ucode: &[u8],
    version: u32,
    requested: Option<u32>,
    copy: bool,
) -> SelftestReport {
    let w = e.device;
    let bytes = if requested.is_some() {
        4
    } else {
        SELFTEST_BYTES
    };
    let base = POOL_OFFSET + SELFTEST_OFFSET;
    let mut rep = SelftestReport {
        stage: SelftestStage::Start,
        error: None,
        waited_us: 0,
        seen: 0,
        seen_last: 0,
        sentinels_ok: 0,
        status: [0; 4],
        sample: [0; 5],
        fills_verified: 0,
        copies_verified: 0,
    };
    if let Err(err) = e.start(ucode, version) {
        rep.error = Some(err);
        e.stop();
        return rep;
    }
    w.write32(base - 4, SELFTEST_SENTINEL);
    let pattern = requested.unwrap_or(SELFTEST_VALUE);
    w.write32(base + bytes, SELFTEST_SENTINEL);
    for i in 0..bytes / 4 {
        w.write32(base + 4 * i, !SELFTEST_VALUE);
    }
    w.store_fence();
    let dst = e.pool_mc(SELFTEST_OFFSET);
    rep.stage = SelftestStage::Control;
    if let Err(err) = e.submit(
        d,
        dst,
        4,
        SELFTEST_TIMEOUT_US,
        Transfer::Control(SELFTEST_VALUE),
    ) {
        rep.sample = e.sample;
        rep.waited_us = e.sample[0];
        rep.error = Some(err);
        e.stop();
        return rep;
    }
    if copy {
        let dst_offset = SELFTEST_OFFSET + 2 * SELFTEST_BYTES;
        let dst_base = POOL_OFFSET + dst_offset;
        let word = |i: u64| SELFTEST_VALUE ^ i as u32;
        w.write32(dst_base - 4, SELFTEST_SENTINEL);
        w.write32(dst_base + bytes, SELFTEST_SENTINEL);
        for i in 0..bytes / 4 {
            w.write32(base + 4 * i, word(i));
            w.write32(dst_base + 4 * i, !word(i));
        }
        w.store_fence();
        rep.stage = SelftestStage::Copy;
        let result = e.copy(d, dst, e.pool_mc(dst_offset), bytes, SELFTEST_TIMEOUT_US);
        rep.sample = e.sample;
        rep.waited_us = e.sample[0];
        match result {
            Ok(us) => {
                rep.waited_us = us;
                rep.stage = SelftestStage::VerifyCopy;
                rep.seen = w.read32(dst_base);
                rep.seen_last = w.read32(dst_base + bytes - 4);
                rep.sentinels_ok = [base - 4, base + bytes, dst_base - 4, dst_base + bytes]
                    .into_iter()
                    .filter(|&off| w.read32(off) == SELFTEST_SENTINEL)
                    .count() as u32;
                let all = (0..bytes / 4).all(|i| {
                    w.read32(base + 4 * i) == word(i) && w.read32(dst_base + 4 * i) == word(i)
                });
                if all && rep.sentinels_ok == 4 && e.rejected == 0 {
                    rep.copies_verified = 1;
                    rep.status = Engine::status(w);
                    rep.stage = SelftestStage::Done;
                }
            }
            Err(err) => rep.error = Some(err),
        }
        e.stop();
        return rep;
    }
    // Cambiar el patrón entre envíos evita validar un relleno omitido.
    for i in 0..if requested.is_some() { 1 } else { 65 } {
        let value = if i % 2 == 0 { pattern } else { !pattern };
        if requested.is_some() {
            w.write32(base, !pattern);
            w.store_fence();
        }
        rep.stage = SelftestStage::Fill;
        let result = e.fill(d, dst, value, bytes, SELFTEST_TIMEOUT_US);
        rep.sample = e.sample;
        match result {
            Ok(us) => rep.waited_us = us,
            Err(err) => {
                rep.error = Some(err);
                rep.waited_us = e.sample[0];
                e.stop();
                return rep;
            }
        }
        rep.stage = SelftestStage::Verify;
        rep.seen = w.read32(base);
        rep.seen_last = w.read32(base + bytes - 4);
        let all = (0..bytes / 4).all(|i| w.read32(base + 4 * i) == value);
        rep.sentinels_ok = u32::from(w.read32(base - 4) == SELFTEST_SENTINEL)
            + u32::from(w.read32(base + bytes) == SELFTEST_SENTINEL);
        if !all || rep.sentinels_ok != 2 || e.rejected != 0 {
            e.stop();
            return rep;
        }
        rep.fills_verified += 1;
    }
    rep.status = Engine::status(w);
    e.stop();
    rep.stage = SelftestStage::Done;
    rep
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::{Cell, RefCell};
    use std::collections::BTreeMap;

    const FB: u64 = 0xf4_0000_0000;
    // OSS 3.0: SRBM_SOFT_RESET.SOFT_RESET_SDMA1 and SRBM_STATUS2.
    const RESET: u32 = 0x398;
    const STATUS2: u32 = 0x393;
    const RESET_SDMA1: u32 = 0x40;
    const SDMA1_ACTIVE: u32 = 0x44;

    #[derive(Debug, PartialEq)]
    enum ResetError {
        NotStopped,
        Unconfirmed,
    }

    // Offline only: successful register checks do not certify DMA handoff.
    fn probe_local_reset(e: &Engine<'_>, d: &dyn Delay) -> Result<(), ResetError> {
        if !e.started || e.running() {
            return Err(ResetError::NotStopped);
        }
        let regs = e.device;
        let baseline = regs.read(RESET);
        if baseline == u32::MAX || baseline & RESET_SDMA1 != 0 {
            return Err(ResetError::Unconfirmed);
        }
        regs.write(RESET, baseline | RESET_SDMA1);
        let asserted = regs.read(RESET);
        d.delay_us(50);
        regs.write(RESET, baseline);
        let released = regs.read(RESET);
        d.delay_us(50);
        let status = regs.read(STATUS2);
        if asserted != (baseline | RESET_SDMA1)
            || released != baseline
            || status & SDMA1_ACTIVE != 0
        {
            return Err(ResetError::Unconfirmed);
        }
        Ok(())
    }

    /// GPU de juguete: registros, VRAM y un SDMA1 que ejecuta NOP, CONST_FILL y FENCE
    /// cuando se publica WPTR con el motor en marcha.
    struct Gpu {
        regs: RefCell<BTreeMap<u32, u32>>,
        vram: RefCell<BTreeMap<u64, u32>>,
        writes: RefCell<Vec<u32>>,
        ucode: RefCell<Vec<u32>>,
        hang: Cell<bool>,
        admission: Admission,
        claim: TestClaim,
        skip_rptr_wb: Cell<bool>,
        skip_fill: Cell<bool>,
        skip_copy: Cell<bool>,
        reset_writes: RefCell<Vec<u32>>,
        ignore_reset: Cell<bool>,
        reject_reads_after_stop: Cell<bool>,
        stop_requested: Cell<bool>,
    }

    impl Gpu {
        fn new() -> Self {
            let g = Self {
                regs: RefCell::new(BTreeMap::new()),
                vram: RefCell::new(BTreeMap::new()),
                writes: RefCell::new(Vec::new()),
                ucode: RefCell::new(Vec::new()),
                hang: Cell::new(false),
                admission: Default::default(),
                claim: CLAIM,
                skip_rptr_wb: Cell::new(false),
                skip_fill: Cell::new(false),
                skip_copy: Cell::new(false),
                reset_writes: RefCell::new(Vec::new()),
                ignore_reset: Cell::new(false),
                reject_reads_after_stop: Cell::new(false),
                stop_requested: Cell::new(false),
            };
            let mut r = g.regs.borrow_mut();
            r.insert(reg::MC_VM_FB_LOCATION, 0xf5ff_f400);
            r.insert(reg::HDP_NONSURFACE_BASE, (FB >> 8) as u32);
            r.insert(reg::CONFIG_MEMSIZE, 8192);
            r.insert(reg::F32_CNTL, 1);
            // Pantalla 1080p al inicio de la VRAM, como la deja el firmware.
            r.insert(reg::GRPH_ENABLE[0], 1);
            r.insert(reg::GRPH_ENABLE[0] + 4, FB as u32);
            r.insert(reg::GRPH_ENABLE[0] + 7, (FB >> 32) as u32);
            drop(r);
            g
        }
        fn reg(&self, r: u32) -> u32 {
            self.regs.borrow().get(&r).copied().unwrap_or(0)
        }
        fn mc(&self, a: u64) -> u32 {
            self.vram.borrow().get(&(a - FB)).copied().unwrap_or(0)
        }
        fn run(&self) {
            if self.reg(reg::F32_CNTL) & 1 != 0
                || self.reg(reg::GFX_RB_CNTL) & 1 == 0
                || self.hang.get()
            {
                return;
            }
            let base = (u64::from(self.reg(reg::GFX_RB_BASE)) << 8)
                | (u64::from(self.reg(reg::GFX_RB_BASE_HI)) << 40);
            let size = 1u32 << ((self.reg(reg::GFX_RB_CNTL) >> 1) & 0x1f);
            let mut rptr = self.reg(reg::GFX_RB_RPTR) / 4;
            let wptr = self.reg(reg::GFX_RB_WPTR) / 4;
            let dw = |i: u32| self.mc(base + 4 * u64::from(i % size));
            while rptr != wptr {
                let h = dw(rptr);
                let addr = u64::from(dw(rptr + 1)) | (u64::from(dw(rptr + 2)) << 32);
                match h & 0xff {
                    0 => rptr += 1,
                    1 => {
                        let bytes = u64::from(dw(rptr + 1));
                        assert_eq!(dw(rptr + 2), 0);
                        let src = u64::from(dw(rptr + 3)) | (u64::from(dw(rptr + 4)) << 32);
                        let dst = u64::from(dw(rptr + 5)) | (u64::from(dw(rptr + 6)) << 32);
                        if !self.skip_copy.get() {
                            for off in (0..bytes).step_by(4) {
                                let value = self.mc(src + off);
                                self.vram.borrow_mut().insert(dst - FB + off, value);
                            }
                        }
                        rptr += 7;
                    }
                    2 => {
                        assert_eq!(dw(rptr + 3), 1);
                        let value = dw(rptr + 4);
                        self.vram.borrow_mut().insert(addr - FB, value);
                        rptr += 5;
                    }
                    5 => {
                        assert_eq!(dw((rptr + size - 1) % size), 0, "NOP previo a FENCE");
                        let seq = dw(rptr + 3);
                        self.vram.borrow_mut().insert(addr - FB, seq);
                        rptr += 4;
                    }
                    11 => {
                        assert_eq!(h >> 30, 2, "FILLSIZE en dwords");
                        let (v, n) = (dw(rptr + 3), dw(rptr + 4));
                        if !self.skip_fill.get() {
                            for k in 0..u64::from(n / 4) {
                                self.vram.borrow_mut().insert(addr - FB + 4 * k, v);
                            }
                        }
                        rptr += 5;
                    }
                    8 => {
                        assert_eq!(h, 0xb000_0008);
                        let value = dw(rptr + 3);
                        let mask = dw(rptr + 4);
                        if self.mc(addr) & mask != value & mask {
                            break;
                        }
                        rptr += 6;
                    }
                    op => panic!("paquete inesperado {op}"),
                }
                rptr %= size;
            }
            self.regs.borrow_mut().insert(reg::GFX_RB_RPTR, rptr * 4);
            if self.reg(reg::GFX_RB_CNTL) & (1 << 12) != 0 && !self.skip_rptr_wb.get() {
                let addr = (u64::from(self.reg(reg::GFX_RB_RPTR_ADDR_HI)) << 32)
                    | u64::from(self.reg(reg::GFX_RB_RPTR_ADDR_LO));
                self.vram.borrow_mut().insert(addr - FB, rptr * 4);
            }
        }
    }

    impl Regs for Gpu {
        fn read(&self, r: u32) -> u32 {
            assert!(
                !self.stop_requested.get(),
                "BAR5 read after timeout teardown began"
            );
            assert!(
                !self.hang.get() || r != reg::HDP_DEBUG0,
                "MMIO read while polling stalled SDMA1"
            );
            self.reg(r)
        }
        fn write(&self, r: u32, v: u32) {
            self.writes.borrow_mut().push(r);
            if self.reject_reads_after_stop.get() && r == reg::GFX_RB_CNTL && v & 1 == 0 {
                self.stop_requested.set(true);
            }
            if r == RESET {
                self.reset_writes.borrow_mut().push(v);
                if self.ignore_reset.get() {
                    return;
                }
                if self.reg(RESET) & RESET_SDMA1 != 0 && v & RESET_SDMA1 == 0 {
                    // Discard pending packets rather than running them on unhalt.
                    self.regs.borrow_mut().insert(reg::GFX_RB_RPTR, 0);
                    self.regs.borrow_mut().insert(reg::GFX_RB_WPTR, 0);
                }
            }
            if r == reg::UCODE_DATA {
                self.ucode.borrow_mut().push(v);
            }
            self.regs.borrow_mut().insert(r, v);
            if r == reg::GFX_RB_WPTR || r == reg::F32_CNTL {
                self.run();
            }
        }
    }

    impl Window for Gpu {
        fn read32(&self, o: u64) -> u32 {
            assert!(
                !self.stop_requested.get(),
                "BAR0 read after timeout teardown began"
            );
            self.vram
                .borrow()
                .get(&(WINDOW_OFFSET + o))
                .copied()
                .unwrap_or(0)
        }
        fn write32(&self, o: u64, v: u32) {
            self.vram.borrow_mut().insert(WINDOW_OFFSET + o, v);
        }
        fn store_fence(&self) {}
    }

    struct NoDelay;
    impl Delay for NoDelay {
        fn delay_us(&self, _: u32) {}
    }

    struct TestClaim {
        exclusive: bool,
        reserved: u64,
        base: u64,
    }

    // The fake GPU has no external register or VRAM users.
    unsafe impl HardwareClaim for Gpu {
        fn admission(&self) -> &Admission {
            &self.admission
        }
        fn owns_sdma1(&self) -> bool {
            self.claim.exclusive
        }
        fn reserves_vram(&self, mc_base: u64, bytes: u64) -> bool {
            self.claim.base == mc_base && self.claim.reserved >= bytes
        }
    }

    const CLAIM: TestClaim = TestClaim {
        exclusive: true,
        reserved: WINDOW_BYTES,
        base: FB + WINDOW_OFFSET,
    };

    fn started(g: &Gpu) -> Engine<'_> {
        let mut e = Engine::attach(g, 256 << 20).unwrap();
        e.start(&[1, 0, 0, 0, 2, 0, 0, 0], 0x3a).unwrap();
        e
    }

    #[test]
    fn admission_requires_both_engine_ownership_and_the_entire_window() {
        let g = Gpu::new();
        let t = check(&g, 256 << 20).unwrap();
        for (exclusive, reserved, base, expected) in [
            (
                false,
                WINDOW_BYTES,
                t.window_mc,
                EngineError::OwnershipRequired,
            ),
            (
                true,
                WINDOW_BYTES - 4,
                t.window_mc,
                EngineError::ReservationRequired,
            ),
            (
                true,
                WINDOW_BYTES,
                t.window_mc + 4,
                EngineError::ReservationRequired,
            ),
        ] {
            let mut g = Gpu::new();
            g.claim = TestClaim {
                exclusive,
                reserved,
                base,
            };
            assert!(matches!(Engine::attach(&g, 256 << 20), Err(e) if e == expected));
            assert!(g.writes.borrow().is_empty());
            assert!(g.vram.borrow().is_empty());
        }
    }

    #[test]
    fn admission_cannot_be_reused_even_before_start_or_after_drop() {
        let g = Gpu::new();
        {
            let _first = Engine::attach(&g, 256 << 20).unwrap();
            assert!(matches!(
                Engine::attach(&g, 256 << 20),
                Err(EngineError::InUse)
            ));
        }
        assert!(matches!(
            Engine::attach(&g, 256 << 20),
            Err(EngineError::InUse)
        ));
        assert!(g.writes.borrow().is_empty());
    }

    #[test]
    fn check_finds_window_and_rejects_unsafe_layouts() {
        let g = Gpu::new();
        let t = check(&g, 256 << 20).unwrap();
        assert_eq!(t.fb_mc, FB);
        assert_eq!(t.window_mc, FB + WINDOW_OFFSET);
        assert_eq!(t.vram_bytes, 8 << 30);
        assert_eq!(check(&g, 128 << 20), Err(EngineError::WindowOutOfRange));
        // Superficie cerca de la ventana.
        g.regs.borrow_mut().insert(reg::GRPH_ENABLE[3], 1);
        g.regs
            .borrow_mut()
            .insert(reg::GRPH_ENABLE[3] + 4, (FB + 0x0e00_0000) as u32);
        g.regs
            .borrow_mut()
            .insert(reg::GRPH_ENABLE[3] + 7, (FB >> 32) as u32);
        assert_eq!(check(&g, 256 << 20), Err(EngineError::NearScanout));
        g.regs.borrow_mut().insert(reg::GRPH_ENABLE[3], 0);
        // Cursor dentro de la ventana.
        g.regs.borrow_mut().insert(reg::CUR_CONTROL[1], 1);
        g.regs
            .borrow_mut()
            .insert(reg::CUR_CONTROL[1] + 1, (FB + WINDOW_OFFSET) as u32);
        g.regs
            .borrow_mut()
            .insert(reg::CUR_CONTROL[1] + 3, (FB >> 32) as u32);
        assert_eq!(check(&g, 256 << 20), Err(EngineError::NearScanout));
        g.regs.borrow_mut().insert(reg::CUR_CONTROL[1], 0);
        g.regs.borrow_mut().insert(reg::GFX_RB_CNTL, 1);
        assert_eq!(check(&g, 256 << 20), Err(EngineError::InUse));
        g.regs.borrow_mut().insert(reg::GFX_RB_CNTL, 0);
        g.regs.borrow_mut().insert(reg::HDP_NONSURFACE_BASE, 0);
        assert_eq!(check(&g, 256 << 20), Err(EngineError::Bar0NotAtVram));
    }

    #[test]
    fn start_loads_ucode_and_writes_only_whitelisted_registers() {
        let g = Gpu::new();
        let e = started(&g);
        assert!(e.running());
        assert_eq!(e.rejected, 0);
        assert_eq!(*g.ucode.borrow(), [1, 2]);
        assert_eq!(g.reg(reg::UCODE_ADDR), 0x3a);
        assert_eq!(g.reg(reg::F32_CNTL) & 1, 0);
        assert_eq!(g.reg(reg::GFX_RB_CNTL) & 1, 1);
        assert_eq!(g.reg(reg::CNTL) & 1, 0, "sin TRAP");
        for r in g.writes.borrow().iter() {
            assert!(WRITABLE.contains(r), "escritura fuera de la lista: {r:#x}");
        }
        assert_eq!(
            {
                let idle = Gpu::new();
                Engine::attach(&idle, 256 << 20)
                    .unwrap()
                    .start(&[1, 2, 3], 0)
            },
            Err(EngineError::BadFirmware)
        );
    }

    #[test]
    fn fills_wait_for_the_fence_and_wrap_the_ring() {
        let g = Gpu::new();
        let mut e = started(&g);
        let dst = e.pool_mc(0x100);
        // Vecinos para comprobar que el relleno no se sale de su rango.
        g.vram.borrow_mut().insert(dst - FB - 4, 0x5555_5555);
        g.vram.borrow_mut().insert(dst - FB + 64, 0xaaaa_aaaa);
        for i in 0..200u32 {
            e.fill(&NoDelay, dst, i, 64, 1000).unwrap();
            assert_eq!(g.mc(dst), i);
            assert_eq!(g.mc(dst + 60), i);
        }
        assert_eq!(g.mc(dst - 4), 0x5555_5555);
        assert_eq!(g.mc(dst + 64), 0xaaaa_aaaa);
        // 200 envíos de 16 dwords dieron varias vueltas al anillo de 1024.
        assert_eq!(e.seq, 200);
        assert_eq!(e.rejected, 0);
    }

    #[test]
    fn fill_rejects_addresses_outside_the_pool_and_halts_on_timeout() {
        let g = Gpu::new();
        let mut e = started(&g);
        let pool = e.pool_mc(0);
        for (dst, n) in [
            (pool - 4, 4),
            (pool + 2, 4),
            (pool, 6),
            (pool, 0),
            (pool + POOL_BYTES - 4, 8),
        ] {
            assert_eq!(
                e.fill(&NoDelay, dst, 1, n, 1000),
                Err(EngineError::BadArgument)
            );
        }
        g.hang.set(true);
        assert_eq!(e.fill(&NoDelay, pool, 1, 4, 100), Err(EngineError::Timeout));
        assert!(!e.running());
        assert_eq!(g.reg(reg::F32_CNTL) & 1, 1);
        let writes = g.writes.borrow().len();
        assert_eq!(e.start(&[1, 0, 0, 0], 0x3a), Err(EngineError::Timeout));
        assert_eq!(g.writes.borrow().len(), writes);
        assert_eq!(e.fill(&NoDelay, pool, 1, 4, 100), Err(EngineError::Stopped));
    }

    #[test]
    fn fence_without_rptr_writeback_does_not_complete_submission() {
        let g = Gpu::new();
        let mut e = started(&g);
        let dst = e.pool_mc(0);
        g.skip_rptr_wb.set(true);
        assert_eq!(e.fill(&NoDelay, dst, 7, 4, 15), Err(EngineError::Timeout));
        assert_eq!(g.mc(dst), 7);
        assert_eq!(g.read32(WB_FENCE), 1);
        assert!(!e.running());
    }

    #[test]
    fn copies_between_vram_buffers_across_ring_wrap() {
        let g = Gpu::new();
        let mut e = started(&g);
        let src = e.pool_mc(0x1000);
        let dst = e.pool_mc(0x3000);
        let bytes = 4096;
        g.write32(POOL_OFFSET + 0x3000 - 4, 11);
        g.write32(POOL_OFFSET + 0x3000 + bytes, 12);
        for i in 0..65 {
            e.fill(&NoDelay, src, i, bytes, 100).unwrap();
            e.copy(&NoDelay, src, dst, bytes, 100).unwrap();
            assert!((0..bytes).step_by(4).all(|off| g.mc(dst + off) == i));
        }
        assert_eq!(g.mc(dst - 4), 11);
        assert_eq!(g.mc(dst + bytes), 12);
        assert_eq!(e.seq, 130);
    }

    #[test]
    fn copy_fence_without_rptr_writeback_does_not_complete() {
        let g = Gpu::new();
        let mut e = started(&g);
        let src = e.pool_mc(0);
        let dst = e.pool_mc(4);
        g.write32(POOL_OFFSET, 0x1122_3344);
        g.skip_rptr_wb.set(true);
        assert_eq!(e.copy(&NoDelay, src, dst, 4, 15), Err(EngineError::Timeout));
        assert_eq!(g.mc(dst), 0x1122_3344);
        assert_eq!(g.read32(WB_FENCE), 1);
        assert!(!e.running());
        assert_eq!(g.reg(reg::GFX_RB_CNTL) & 1, 0);
        assert_eq!(g.reg(reg::F32_CNTL) & 1, 1);
    }

    #[test]
    fn copy_rejects_overlap_and_out_of_pool_without_writes() {
        let g = Gpu::new();
        let mut e = started(&g);
        let pool = e.pool_mc(0);
        let writes = g.writes.borrow().len();
        let before = g.vram.borrow().clone();
        for (src, dst, bytes) in [
            (pool, pool + 4, 8),
            (pool + 4, pool, 8),
            (pool, pool, 4),
            (pool - 4, pool + 4, 4),
            (pool, pool + POOL_BYTES - 4, 8),
            (pool, pool + 6, 4),
            (pool, pool + 8, 0),
            (pool, pool + 8, u64::MAX - 3),
        ] {
            assert_eq!(
                e.copy(&NoDelay, src, dst, bytes, 100),
                Err(EngineError::BadArgument)
            );
        }
        assert_eq!(g.writes.borrow().len(), writes);
        assert_eq!(*g.vram.borrow(), before);
    }

    #[test]
    fn fill_covers_entire_pool() {
        let g = Gpu::new();
        let mut e = started(&g);
        let dst = e.pool_mc(0);
        e.fill(&NoDelay, dst, 7, POOL_BYTES, 1000).unwrap();
        assert_eq!(g.mc(dst), 7);
        assert_eq!(g.mc(dst + POOL_BYTES - 4), 7);
        e.stop();
        let writes = g.writes.borrow().len();
        assert_eq!(e.start(&[1, 0, 0, 0], 0x3a), Err(EngineError::Stopped));
        assert_eq!(g.writes.borrow().len(), writes);
        assert_eq!(g.reg(reg::F32_CNTL) & 1, 1);
        assert_eq!(g.reg(reg::GFX_RB_CNTL) & 1, 0);
    }

    #[test]
    fn boot_console_near_the_window_is_rejected() {
        let g = Gpu::new();
        let console = FB + WINDOW_OFFSET + WINDOW_BYTES + 8;
        assert_eq!(
            check_with_console(&g, 256 << 20, Some((console, 4))),
            Err(EngineError::NearScanout)
        );
        // Una consola 4K de 33 MB que empieza en 0 y llega cerca de la ventana.
        assert_eq!(
            check_with_console(&g, 256 << 20, Some((FB, WINDOW_OFFSET - (16 << 20)))),
            Err(EngineError::NearScanout)
        );
        assert!(check_with_console(&g, 256 << 20, Some((FB, 3840 * 2160 * 4))).is_ok());
        assert!(check_with_console(&g, 256 << 20, None).is_ok());
    }

    #[test]
    fn reset_only_pulses_sdma1_and_never_reopens_admission() {
        let g = Gpu::new();
        let mut e = started(&g);
        e.stop();
        g.regs.borrow_mut().insert(0x398, 1 << 20);
        assert_eq!(probe_local_reset(&e, &NoDelay), Ok(()));
        assert_eq!(*g.reset_writes.borrow(), [0x100040, 0x100000]);
        assert_eq!(g.reg(0x398), 1 << 20);
        assert!(e.dma_unconfirmed());
        assert_eq!(e.start(&[1, 0, 0, 0], 0x3a), Err(EngineError::Stopped));
    }

    #[test]
    fn timeout_reports_last_sample_and_does_not_read_after_stop_request() {
        let g = Gpu::new();
        let mut e = started(&g);
        g.hang.set(true);
        g.reject_reads_after_stop.set(true);
        let dst = e.pool_mc(0);
        assert_eq!(e.fill(&NoDelay, dst, 7, 4, 15), Err(EngineError::Timeout));
        e.stop();
        assert_eq!(e.sample, [15, 0, 1, 0, 64]);
        assert!(g.stop_requested.get());
        assert!(e.dma_unconfirmed());
    }

    // All targets are fixed words in the reserved VRAM window. No host-memory DMA.
    const PROBE_BEFORE: u32 = 0x5052_4501;
    const PROBE_AFTER: u32 = 0x504f_5302;
    const PROBE_FENCE: u32 = 0xd15c_0001;

    fn queue_discard_probe(g: &Gpu, e: &Engine<'_>) {
        let mut words = [sdma::RING_NOP; 32];
        let mut stream = Stream::new(&mut words);
        let dst = e.pool_mc(0);
        sdma::write_linear(&mut stream, dst, &[PROBE_BEFORE]).unwrap();
        sdma::poll_mem_eq(&mut stream, dst + 4, 1, u32::MAX, sdma::POLL_RETRY_MAX, 4).unwrap();
        sdma::write_linear(&mut stream, dst + 8, &[PROBE_AFTER]).unwrap();
        stream.emit(&[sdma::RING_NOP]).unwrap();
        let fence = e.topo.window_mc + WB_FENCE;
        stream
            .emit(&[
                sdma::header(sdma::OP_FENCE, 0),
                fence as u32,
                (fence >> 32) as u32,
                PROBE_FENCE,
            ])
            .unwrap();
        for (i, word) in words.into_iter().enumerate() {
            g.write32(RING + 4 * i as u64, word);
        }
        g.write(reg::GFX_RB_WPTR, 128);
        assert_eq!(g.mc(dst), PROBE_BEFORE);
        assert_eq!(g.mc(dst + 8), 0);
        assert_eq!(g.read32(WB_FENCE), 0);
        assert_eq!(g.read32(WB_RPTR), 20); // Stops at POLL_REGMEM.
    }

    #[test]
    fn vram_poll_discards_only_on_reset_in_the_model() {
        for reset in [false, true] {
            let g = Gpu::new();
            let mut e = started(&g);
            let dst = e.pool_mc(0);
            g.write32(POOL_OFFSET + 12, SELFTEST_SENTINEL);
            queue_discard_probe(&g, &e);
            e.stop();
            if reset {
                probe_local_reset(&e, &NoDelay).unwrap();
            }
            g.write32(POOL_OFFSET + 4, 1);
            // Probe stale work before replacing the old ring.
            g.write(reg::GFX_RB_CNTL, g.reg(reg::GFX_RB_CNTL) | 1);
            g.write(reg::F32_CNTL, g.reg(reg::F32_CNTL) & !1);
            assert_eq!(g.mc(dst), PROBE_BEFORE);
            assert_eq!(g.mc(dst + 8), if reset { 0 } else { PROBE_AFTER });
            assert_eq!(g.read32(WB_FENCE), if reset { 0 } else { PROBE_FENCE });
            assert_eq!(g.mc(dst + 12), SELFTEST_SENTINEL);
            if reset {
                // This reinitialization is local to the simulator.
                let mut fresh = Engine {
                    started: false,
                    ..e
                };
                fresh.start(&[1, 0, 0, 0], 0x3a).unwrap();
                fresh.fill(&NoDelay, dst + 16, 0x1234, 4, 10).unwrap();
                assert_eq!(g.mc(dst + 16), 0x1234);
                assert_eq!(g.read32(WB_FENCE), 1);
                assert_eq!(g.mc(dst + 8), 0);
                assert_eq!(g.mc(dst + 12), SELFTEST_SENTINEL);
                assert!(fresh.dma_unconfirmed());
            }
        }
    }

    #[test]
    fn reset_discards_queued_work_in_the_model() {
        let g = Gpu::new();
        let mut e = started(&g);
        let dst = e.pool_mc(0);
        g.hang.set(true);
        assert_eq!(
            e.fill(&NoDelay, dst, 0x1234, 4, 10),
            Err(EngineError::Timeout)
        );
        assert_ne!(g.reg(reg::GFX_RB_WPTR), 0);
        assert_eq!(probe_local_reset(&e, &NoDelay), Ok(()));
        g.hang.set(false);
        g.write(reg::GFX_RB_CNTL, g.reg(reg::GFX_RB_CNTL) | 1);
        g.write(reg::F32_CNTL, g.reg(reg::F32_CNTL) & !1);
        assert_eq!(g.mc(dst), 0);
        assert_eq!(g.read32(WB_FENCE), 0);
        assert_eq!(g.reg(reg::GFX_RB_WPTR), 0);

        // Only the fake test can build a fresh engine without the admission gate.
        let mut fresh = Engine {
            started: false,
            timed_out: false,
            ..e
        };
        fresh.start(&[1, 0, 0, 0], 0x3a).unwrap();
        fresh.fill(&NoDelay, dst + 4, 0x5678, 4, 10).unwrap();
        assert_eq!(g.mc(dst), 0);
        assert_eq!(g.mc(dst + 4), 0x5678);
        assert_eq!(g.read32(WB_FENCE), 2);
    }

    #[test]
    fn without_reset_reenabling_the_simulated_ring_executes_stale_work() {
        let g = Gpu::new();
        let mut e = started(&g);
        let dst = e.pool_mc(0);
        g.hang.set(true);
        assert_eq!(
            e.fill(&NoDelay, dst, 0x1234, 4, 10),
            Err(EngineError::Timeout)
        );
        assert_eq!(g.mc(dst), 0);
        assert_eq!(g.read32(WB_FENCE), 0);

        g.hang.set(false);
        g.write(reg::GFX_RB_CNTL, g.reg(reg::GFX_RB_CNTL) | 1);
        g.write(reg::F32_CNTL, g.reg(reg::F32_CNTL) & !1);
        assert_eq!(g.mc(dst), 0x1234);
        assert_eq!(g.read32(WB_FENCE), 1);
    }

    #[test]
    fn reset_without_readback_is_unconfirmed() {
        let g = Gpu::new();
        let mut e = started(&g);
        assert_eq!(probe_local_reset(&e, &NoDelay), Err(ResetError::NotStopped));
        assert!(g.reset_writes.borrow().is_empty());
        e.stop();
        g.ignore_reset.set(true);
        assert_eq!(
            probe_local_reset(&e, &NoDelay),
            Err(ResetError::Unconfirmed)
        );
    }

    #[test]
    fn reset_with_pending_dma_does_not_report_success() {
        let g = Gpu::new();
        let mut e = started(&g);
        e.stop();
        g.regs.borrow_mut().insert(0x393, 4);
        assert_eq!(
            probe_local_reset(&e, &NoDelay),
            Err(ResetError::Unconfirmed)
        );
        assert!(e.dma_unconfirmed());
    }

    #[test]
    fn even_a_drained_ring_and_stop_do_not_prove_dma_handoff_safe() {
        let g = Gpu::new();
        let mut e = Engine::attach(&g, 256 << 20).unwrap();
        assert!(!e.dma_unconfirmed());
        let report = selftest(&mut e, &NoDelay, &[1, 0, 0, 0], 0x3a);
        assert_eq!(report.stage, SelftestStage::Done);
        assert_eq!(report.sample[3], report.sample[4]);
        assert!(!e.running());
        assert!(e.dma_unconfirmed());
    }

    #[test]
    fn selftest_fills_verifies_sentinels_and_halts() {
        let g = Gpu::new();
        let mut e = Engine::attach(&g, 256 << 20).unwrap();
        let r = selftest(&mut e, &NoDelay, &[1, 0, 0, 0], 0x3a);
        assert_eq!(r.stage, SelftestStage::Done, "{r:?}");
        assert_eq!(r.seen, SELFTEST_VALUE);
        assert_eq!(r.sentinels_ok, 2);
        assert_eq!(r.fills_verified, 65);
        assert_eq!(r.sample[4], 128);
        assert!(!e.running());
        assert_eq!(g.reg(reg::F32_CNTL) & 1, 1);
        // El rango se rellenó entero y los centinelas siguen intactos.
        let dst = e.pool_mc(SELFTEST_OFFSET);
        assert_eq!(g.mc(dst + SELFTEST_BYTES - 4), SELFTEST_VALUE);
        assert_eq!(g.mc(dst - 4), SELFTEST_SENTINEL);
        assert_eq!(g.mc(dst + SELFTEST_BYTES), SELFTEST_SENTINEL);
    }

    #[test]
    fn copy_probe_checks_every_word_and_both_buffer_guards() {
        let g = Gpu::new();
        let mut e = Engine::attach(&g, 256 << 20).unwrap();
        let r = copy_selftest(&mut e, &NoDelay, &[1, 0, 0, 0], 0x3a);
        assert_eq!(r.stage, SelftestStage::Done, "{r:?}");
        assert_eq!(r.copies_verified, 1);
        assert_eq!(r.sentinels_ok, 4);
        assert_eq!(r.sample[1..], [2, 2, 128, 128]);
        assert!(!e.running());
    }

    #[test]
    fn copy_probe_rejects_omitted_copy_even_with_a_completed_fence() {
        let g = Gpu::new();
        g.skip_copy.set(true);
        let mut e = Engine::attach(&g, 256 << 20).unwrap();
        let r = copy_selftest(&mut e, &NoDelay, &[1, 0, 0, 0], 0x3a);
        assert_eq!(r.stage, SelftestStage::VerifyCopy);
        assert_eq!(r.copies_verified, 0);
        assert_eq!(r.sample[1..], [2, 2, 128, 128]);
        assert!(!e.running());
    }

    #[test]
    fn batch_stops_on_bad_data_even_with_a_completed_fence() {
        let g = Gpu::new();
        g.skip_fill.set(true);
        let mut e = Engine::attach(&g, 256 << 20).unwrap();
        let r = selftest(&mut e, &NoDelay, &[1, 0, 0, 0], 0x3a);
        assert_eq!(r.stage, SelftestStage::Verify);
        assert_eq!(r.fills_verified, 0);
        assert_eq!(r.sample, [0, 2, 2, 128, 128]);
        assert!(!e.running());
    }

    #[test]
    fn requested_pattern_is_read_back_from_sdma_and_has_guards() {
        let g = Gpu::new();
        let mut e = Engine::attach(&g, 256 << 20).unwrap();
        let r = run_fill_test(&mut e, &NoDelay, &[1, 0, 0, 0], 0x3a, Some(0xdeadbeef));
        assert_eq!(
            (r.stage, r.seen, r.sentinels_ok, r.fills_verified),
            (SelftestStage::Done, 0xdeadbeef, 2, 1)
        );
    }

    #[test]
    fn requested_pattern_is_not_accepted_if_only_the_control_wrote_it() {
        let g = Gpu::new();
        g.skip_fill.set(true);
        let mut e = Engine::attach(&g, 256 << 20).unwrap();
        let r = run_fill_test(&mut e, &NoDelay, &[1, 0, 0, 0], 0x3a, Some(SELFTEST_VALUE));
        assert_eq!(r.stage, SelftestStage::Verify);
        assert_eq!(r.fills_verified, 0);
        assert_eq!(r.seen, !SELFTEST_VALUE);
        assert_eq!(r.sentinels_ok, 2);
    }

    #[test]
    fn selftest_reports_where_it_failed() {
        let g = Gpu::new();
        g.hang.set(true);
        let mut e = Engine::attach(&g, 256 << 20).unwrap();
        let r = selftest(&mut e, &NoDelay, &[1, 0, 0, 0], 0x3a);
        assert_eq!(r.stage, SelftestStage::Control);
        assert_eq!(r.fills_verified, 0);
        assert_eq!(r.sample[4], 64);
        assert_eq!(r.error, Some(EngineError::Timeout));
        assert_eq!(r.waited_us, SELFTEST_TIMEOUT_US);
        assert!(!e.running());
        let g = Gpu::new();
        let mut e = Engine::attach(&g, 256 << 20).unwrap();
        let r = selftest(&mut e, &NoDelay, &[1, 2, 3], 0x3a);
        assert_eq!(r.stage, SelftestStage::Start);
        assert_eq!(r.error, Some(EngineError::BadFirmware));
    }
}
