// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! ABI del `IOUserClient` (estilo amdgpu: INFO, GEM, VM, CS/fence), sin `alloc`.
//!
//! Este módulo es el estado de un cliente y la validación de cada llamada; el
//! kext C++ solo traduce `externalMethod` a [`Client::call`] y aporta la memoria.
//! Todo se prueba en el host con `cargo test`.
//!
//! Backend de esta versión: **software**. Los buffers son memoria del host que
//! asigna el kext; la "dirección de dispositivo" de un buffer es su lugar en una
//! apertura GTT (como los BO de sistema de amdgpu, que la GPU ve por GART), y
//! cada mapeo se valida con el mismo `Vm::map` GMC8 que ya pasó en hardware por
//! VFIO; `VmQuery` devuelve la PTE que se escribiría. El relleno lo ejecuta la CPU en lugar del SDMA. El kext no
//! toca la GPU: reclamarla desde macOS sigue prohibido hasta tener recuperación.

use crate::buffer::{BufferPool, Error as PoolError, Handle};
use crate::vm::{pte_value, Access, Backing, Vm, VmError, Write, PAGE, PD_BYTES, PT_ENTRIES};

pub const ABI_VERSION: u32 = 2;
const MAX_OBJECTS: usize = 32;
/// `INFO.backend`: 0 = software (sin GPU).
pub const BACKEND_SOFTWARE: u64 = 0;

/// Apertura GTT de los buffers: misma base que el GART de VMID0 en VFIO.
pub const GTT_BASE: u64 = 0xff_0000_0000;
pub const GTT_BYTES: u64 = 256 << 20;
/// Ventana virtual del cliente: VMID de usuario, 4 tablas de 4 MiB.
pub const VA_START: u64 = 0x1_0000_0000;
pub const VA_TABLES: u64 = 4;
pub const VA_BYTES: u64 = VA_TABLES * PT_ENTRIES * PAGE;
pub const MAX_BOS: usize = 32;
pub const MAX_MAPPINGS: usize = 32;
/// Un BO no puede pasar de 16 MiB en esta versión.
pub const MAX_BO_BYTES: u64 = 16 << 20;
/// VMID que tendrá el cliente cuando haya backend GPU (8..15 son de usuario).
pub const CLIENT_VMID: u32 = 8;
/// Dirección MC ficticia del directorio (no existe en la tarjeta; solo valida).
const SHADOW_PD: u64 = 0x80_0000_0000;
/// PTE escritas por tanda: acota la pila del kernel (16 KiB en x86_64).
const MAP_CHUNK: usize = 64;

/// Selectores de `IOConnectCallScalarMethod`.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Selector {
    /// → [abi, backend, va_start, va_bytes, gtt_bytes, max_bo_bytes]
    Info = 0,
    /// [bytes] → [handle, device_addr, bytes_redondeados]
    BoCreate = 1,
    /// [handle] → []
    BoFree = 2,
    /// [handle, bo_offset, va, bytes, flags] → [ptes]
    VmMap = 3,
    /// [va, bytes] → [ptes]
    VmUnmap = 4,
    /// [va] → [device_addr, pte_flags]
    VmQuery = 5,
    /// [handle, offset, bytes, value] → [fence]; el kext ejecuta el relleno
    Fill = 6,
    /// [fence] → [completado]
    FenceWait = 7,
    CtxCreate = 8,
    CtxDestroy = 9,
    SyncCreate = 10,
    SyncDestroy = 11,
    SyncQuery = 12,
    SyncSignal = 13,
    SyncPoll = 14,
    SubmitFill = 15,
}

impl Selector {
    pub fn from_u32(v: u32) -> Option<Self> {
        Some(match v {
            0 => Self::Info,
            1 => Self::BoCreate,
            2 => Self::BoFree,
            3 => Self::VmMap,
            4 => Self::VmUnmap,
            5 => Self::VmQuery,
            6 => Self::Fill,
            7 => Self::FenceWait,
            8 => Self::CtxCreate,
            9 => Self::CtxDestroy,
            10 => Self::SyncCreate,
            11 => Self::SyncDestroy,
            12 => Self::SyncQuery,
            13 => Self::SyncSignal,
            14 => Self::SyncPoll,
            15 => Self::SubmitFill,
            _ => return None,
        })
    }

    /// (escalares de entrada, de salida), como `IOExternalMethodDispatch`.
    pub const fn arity(self) -> (usize, usize) {
        match self {
            Self::Info => (0, 6),
            Self::BoCreate => (1, 3),
            Self::BoFree => (1, 0),
            Self::VmMap => (5, 1),
            Self::VmUnmap => (2, 1),
            Self::VmQuery => (1, 2),
            Self::Fill => (4, 1),
            Self::FenceWait | Self::SyncCreate | Self::SyncQuery => (1, 1),
            Self::CtxCreate => (0, 1),
            Self::CtxDestroy | Self::SyncDestroy => (1, 0),
            Self::SyncSignal | Self::SyncPoll => (2, 0),
            Self::SubmitFill => (9, 1),
        }
    }
}

/// Resultado de una llamada; el kext lo traduce a `IOReturn`.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Ok = 0,
    BadArgument = 1,
    NoSpace = 2,
    BadHandle = 3,
    Busy = 4,
    NotMapped = 5,
    Unsupported = 6,
    /// Fence todavía no señalado.
    NotReady = 7,
}

/// `VmMap.flags`
pub const MAP_WRITE: u64 = 1 << 0;
pub const MAP_EXECUTE: u64 = 1 << 1;

/// Handle opaco del ABI: generación (24 bits) y slot (8 bits). Cabe en el `type`
/// de 32 bits de `clientMemoryForType`, que es como el usuario mapea un BO.
pub fn encode(h: Handle) -> u32 {
    ((h.generation as u32 & 0x00ff_ffff) << 8) | (h.slot as u32 & 0xff)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
struct Mapping {
    va: u64,
    bytes: u64,
    offset: u64,
    flags: u64,
    slot: u8,
    used: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Pending {
    seq: u64,
    handle: Handle,
}

/// Un relleno aceptado que el kext debe ejecutar y luego señalar.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FillCommand {
    pub slot: u8,
    pub offset: u64,
    pub bytes: u64,
    pub value: u32,
    pub seq: u64,
}

#[derive(Clone, Copy, Default)]
struct Timeline {
    id: u64,
    point: u64,
}

#[derive(Clone, Copy)]
struct Completion {
    ctx: u64,
    signal: u64,
    point: u64,
}

/// Estado de una conexión al servicio.
pub struct Client {
    pool: BufferPool<MAX_BOS>,
    mappings: [Mapping; MAX_MAPPINGS],
    vm: Vm,
    next_seq: u64,
    done_seq: u64,
    pending: Option<Pending>,
    contexts: [u64; MAX_OBJECTS],
    timelines: [Timeline; MAX_OBJECTS],
    next_object: u64,
    completion: Option<Completion>,
    /// Relleno aceptado en la última llamada `Fill`, a la espera del kext.
    pub fill: Option<FillCommand>,
}

impl Client {
    pub fn new() -> Self {
        let vm = Vm::with_tables(
            CLIENT_VMID,
            SHADOW_PD,
            SHADOW_PD + PD_BYTES,
            VA_START,
            VA_TABLES,
        )
        .expect("ventana del cliente fija y válida");
        Self {
            pool: BufferPool::new(GTT_BASE, GTT_BYTES).expect("apertura GTT fija y válida"),
            mappings: [Mapping::default(); MAX_MAPPINGS],
            vm,
            next_seq: 1,
            done_seq: 0,
            pending: None,
            contexts: [0; MAX_OBJECTS],
            timelines: [Timeline::default(); MAX_OBJECTS],
            next_object: 1,
            completion: None,
            fill: None,
        }
    }

    /// Recupera el `Handle` interno de uno del ABI.
    pub fn handle(&self, raw: u64) -> Result<Handle, Status> {
        if raw > u64::from(u32::MAX) {
            return Err(Status::BadHandle);
        }
        let slot = (raw & 0xff) as usize;
        let generation = raw >> 8;
        if slot >= MAX_BOS {
            return Err(Status::BadHandle);
        }
        // La generación del pool es u64; el ABI lleva sus 24 bits bajos.
        let current = self.pool.generation(slot).ok_or(Status::BadHandle)?;
        if current & 0x00ff_ffff != generation {
            return Err(Status::BadHandle);
        }
        let h = Handle {
            slot,
            generation: current,
        };
        self.pool.get(h).map_err(|_| Status::BadHandle)?;
        Ok(h)
    }

    /// Dirección de dispositivo y tamaño de un BO (para `clientMemoryForType`).
    pub fn bo(&self, raw: u64) -> Result<(u64, u64), Status> {
        let b = self
            .pool
            .get(self.handle(raw)?)
            .map_err(|_| Status::BadHandle)?;
        Ok((b.start, b.bytes))
    }

    pub fn call(&mut self, selector: u32, input: &[u64], output: &mut [u64]) -> Status {
        let Some(sel) = Selector::from_u32(selector) else {
            return Status::Unsupported;
        };
        let (n_in, n_out) = sel.arity();
        if input.len() != n_in || output.len() != n_out {
            return Status::BadArgument;
        }
        let r = match sel {
            Selector::Info => {
                output.copy_from_slice(&[
                    u64::from(ABI_VERSION),
                    BACKEND_SOFTWARE,
                    VA_START,
                    VA_BYTES,
                    GTT_BYTES,
                    MAX_BO_BYTES,
                ]);
                Ok(())
            }
            Selector::BoCreate => self.bo_create(input[0], output),
            Selector::BoFree => self.bo_free(input[0]),
            Selector::VmMap => self.vm_map(input, output),
            Selector::VmUnmap => self.vm_unmap(input[0], input[1], output),
            Selector::VmQuery => self.vm_query(input[0], output),
            Selector::Fill => self.fill(input, output),
            Selector::FenceWait => self.fence_wait(input[0], output),
            Selector::CtxCreate => self.ctx_create(output),
            Selector::CtxDestroy => self.ctx_destroy(input[0]),
            Selector::SyncCreate => self.sync_create(input[0], output),
            Selector::SyncDestroy => self.sync_destroy(input[0]),
            Selector::SyncQuery => self.sync_query(input[0], output),
            Selector::SyncSignal => self.sync_signal(input[0], input[1]),
            Selector::SyncPoll => self.sync_poll(input[0], input[1]),
            Selector::SubmitFill => self.submit_fill(input, output),
        };
        match r {
            Ok(()) => Status::Ok,
            Err(s) => s,
        }
    }

    fn new_object_id(&mut self) -> Result<u64, Status> {
        let id = self.next_object;
        self.next_object = id.checked_add(1).ok_or(Status::NoSpace)?;
        Ok(id)
    }

    fn ctx_create(&mut self, out: &mut [u64]) -> Result<(), Status> {
        let slot = self
            .contexts
            .iter()
            .position(|&id| id == 0)
            .ok_or(Status::NoSpace)?;
        let id = self.new_object_id()?;
        self.contexts[slot] = id;
        out[0] = id;
        Ok(())
    }

    fn context(&self, id: u64) -> Result<usize, Status> {
        self.contexts
            .iter()
            .position(|&x| id != 0 && x == id)
            .ok_or(Status::BadHandle)
    }

    fn ctx_destroy(&mut self, id: u64) -> Result<(), Status> {
        let slot = self.context(id)?;
        if self.completion.is_some_and(|c| c.ctx == id) {
            return Err(Status::Busy);
        }
        self.contexts[slot] = 0;
        Ok(())
    }

    fn sync_create(&mut self, point: u64, out: &mut [u64]) -> Result<(), Status> {
        let slot = self
            .timelines
            .iter()
            .position(|t| t.id == 0)
            .ok_or(Status::NoSpace)?;
        let id = self.new_object_id()?;
        self.timelines[slot] = Timeline { id, point };
        out[0] = id;
        Ok(())
    }

    fn timeline(&self, id: u64) -> Result<usize, Status> {
        self.timelines
            .iter()
            .position(|t| id != 0 && t.id == id)
            .ok_or(Status::BadHandle)
    }

    fn sync_destroy(&mut self, id: u64) -> Result<(), Status> {
        let slot = self.timeline(id)?;
        if self.completion.is_some_and(|c| c.signal == id) {
            return Err(Status::Busy);
        }
        self.timelines[slot] = Timeline::default();
        Ok(())
    }

    fn sync_query(&self, id: u64, out: &mut [u64]) -> Result<(), Status> {
        out[0] = self.timelines[self.timeline(id)?].point;
        Ok(())
    }

    fn sync_signal(&mut self, id: u64, point: u64) -> Result<(), Status> {
        let slot = self.timeline(id)?;
        if self.completion.is_some_and(|c| c.signal == id) {
            return Err(Status::Busy);
        }
        if point < self.timelines[slot].point {
            return Err(Status::BadArgument);
        }
        self.timelines[slot].point = point;
        Ok(())
    }

    fn sync_poll(&self, id: u64, point: u64) -> Result<(), Status> {
        if self.timelines[self.timeline(id)?].point < point {
            return Err(Status::NotReady);
        }
        Ok(())
    }

    fn submit_fill(&mut self, input: &[u64], out: &mut [u64]) -> Result<(), Status> {
        let [ctx, _, _, _, _, wait, wait_point, signal, point] = *input else {
            return Err(Status::BadArgument);
        };
        self.context(ctx)?;
        if wait != 0 {
            self.sync_poll(wait, wait_point)?;
        } else if wait_point != 0 {
            return Err(Status::BadArgument);
        }
        if signal != 0 {
            if point <= self.timelines[self.timeline(signal)?].point {
                return Err(Status::BadArgument);
            }
        } else if point != 0 {
            return Err(Status::BadArgument);
        }
        self.fill(&input[1..5], out)?;
        self.completion = Some(Completion { ctx, signal, point });
        Ok(())
    }

    fn bo_create(&mut self, bytes: u64, out: &mut [u64]) -> Result<(), Status> {
        if bytes == 0 || bytes > MAX_BO_BYTES {
            return Err(Status::BadArgument);
        }
        let h = self.pool.allocate(bytes).map_err(|e| match e {
            PoolError::NoSpace | PoolError::NoSlots => Status::NoSpace,
            _ => Status::BadArgument,
        })?;
        let b = self.pool.get(h).map_err(|_| Status::BadHandle)?;
        out.copy_from_slice(&[u64::from(encode(h)), b.start, b.bytes]);
        Ok(())
    }

    fn bo_free(&mut self, raw: u64) -> Result<(), Status> {
        let h = self.handle(raw)?;
        if self
            .mappings
            .iter()
            .any(|m| m.used && usize::from(m.slot) == h.slot)
        {
            return Err(Status::Busy);
        }
        self.pool.free(h).map_err(|e| match e {
            PoolError::InFlight => Status::Busy,
            _ => Status::BadHandle,
        })
    }

    fn vm_map(&mut self, input: &[u64], out: &mut [u64]) -> Result<(), Status> {
        let [raw, offset, va, bytes, flags] = [input[0], input[1], input[2], input[3], input[4]];
        if flags & !(MAP_WRITE | MAP_EXECUTE) != 0 {
            return Err(Status::BadArgument);
        }
        let h = self.handle(raw)?;
        let b = self.pool.get(h).map_err(|_| Status::BadHandle)?;
        if bytes == 0
            || !offset.is_multiple_of(PAGE)
            || !bytes.is_multiple_of(PAGE)
            || offset.checked_add(bytes).is_none_or(|end| end > b.bytes)
        {
            return Err(Status::BadArgument);
        }
        let (lo, hi) = self.vm.window();
        if !va.is_multiple_of(PAGE) || va < lo || va.checked_add(bytes).is_none_or(|end| end > hi) {
            return Err(Status::BadArgument);
        }
        if self
            .mappings
            .iter()
            .any(|m| m.used && va < m.va + m.bytes && m.va < va + bytes)
        {
            return Err(Status::Busy);
        }
        let free = self
            .mappings
            .iter()
            .position(|m| !m.used)
            .ok_or(Status::NoSpace)?;
        let access = Access {
            read: true,
            write: flags & MAP_WRITE != 0,
            execute: flags & MAP_EXECUTE != 0,
        };
        let mut done = 0u64;
        let mut ptes = 0u64;
        while done < bytes {
            let chunk = (bytes - done).min(MAP_CHUNK as u64 * PAGE);
            let mut w = [Write { at_mc: 0, value: 0 }; MAP_CHUNK];
            let n = self
                .vm
                .map(
                    va + done,
                    chunk,
                    Backing::System {
                        bus: b.start + offset + done,
                    },
                    access,
                    &mut w,
                )
                .map_err(vm_status)?;
            ptes += n as u64;
            done += chunk;
        }
        self.mappings[free] = Mapping {
            va,
            bytes,
            offset,
            flags,
            slot: h.slot as u8,
            used: true,
        };
        out[0] = ptes;
        Ok(())
    }

    fn vm_unmap(&mut self, va: u64, bytes: u64, out: &mut [u64]) -> Result<(), Status> {
        let i = self
            .mappings
            .iter()
            .position(|m| m.used && m.va == va && m.bytes == bytes)
            .ok_or(Status::NotMapped)?;
        let mut done = 0u64;
        while done < bytes {
            let chunk = (bytes - done).min(MAP_CHUNK as u64 * PAGE);
            let mut w = [Write { at_mc: 0, value: 0 }; MAP_CHUNK];
            self.vm
                .unmap(va + done, chunk, false, &mut w)
                .map_err(vm_status)?;
            done += chunk;
        }
        self.mappings[i] = Mapping::default();
        out[0] = bytes / PAGE;
        Ok(())
    }

    fn vm_query(&self, va: u64, out: &mut [u64]) -> Result<(), Status> {
        let m = self
            .mappings
            .iter()
            .find(|m| m.used && va >= m.va && va < m.va + m.bytes)
            .ok_or(Status::NotMapped)?;
        let raw = self
            .pool
            .generation(usize::from(m.slot))
            .ok_or(Status::BadHandle)?;
        let h = Handle {
            slot: usize::from(m.slot),
            generation: raw,
        };
        let b = self.pool.get(h).map_err(|_| Status::BadHandle)?;
        let page = (va - m.va) & !(PAGE - 1);
        let pte = pte_value(
            Backing::System {
                bus: b.start + m.offset + page,
            },
            Access {
                read: true,
                write: m.flags & MAP_WRITE != 0,
                execute: m.flags & MAP_EXECUTE != 0,
            },
        )
        .map_err(vm_status)?;
        out.copy_from_slice(&[b.start + m.offset + (va - m.va), pte & 0xfff]);
        Ok(())
    }

    fn fill(&mut self, input: &[u64], out: &mut [u64]) -> Result<(), Status> {
        let [raw, offset, bytes, value] = [input[0], input[1], input[2], input[3]];
        if self.pending.is_some() {
            return Err(Status::Busy);
        }
        let h = self.handle(raw)?;
        let b = self.pool.get(h).map_err(|_| Status::BadHandle)?;
        if bytes == 0
            || !offset.is_multiple_of(4)
            || !bytes.is_multiple_of(4)
            || offset.checked_add(bytes).is_none_or(|end| end > b.bytes)
            || value > u64::from(u32::MAX)
        {
            return Err(Status::BadArgument);
        }
        let seq = self.next_seq;
        let next = seq.checked_add(1).ok_or(Status::NoSpace)?;
        self.pool.retain(h).map_err(|_| Status::BadHandle)?;
        self.next_seq = next;
        self.pending = Some(Pending { seq, handle: h });
        self.fill = Some(FillCommand {
            slot: h.slot as u8,
            offset,
            bytes,
            value: value as u32,
            seq,
        });
        out[0] = seq;
        Ok(())
    }

    /// El kext ejecutó el relleno `seq`: libera el BO y avanza el fence.
    pub fn signal(&mut self, seq: u64) -> Status {
        match self.pending {
            Some(p) if p.seq == seq => {
                let _ = self.pool.release(p.handle);
                self.pending = None;
                self.fill = None;
                if let Some(c) = self.completion.take() {
                    if let Ok(slot) = self.timeline(c.signal) {
                        self.timelines[slot].point = c.point;
                    }
                }
                self.done_seq = seq;
                Status::Ok
            }
            _ => Status::BadArgument,
        }
    }

    fn fence_wait(&self, seq: u64, out: &mut [u64]) -> Result<(), Status> {
        if seq == 0 || seq >= self.next_seq {
            return Err(Status::BadArgument);
        }
        out[0] = self.done_seq;
        if self.done_seq >= seq {
            Ok(())
        } else {
            Err(Status::NotReady)
        }
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

fn vm_status(e: VmError) -> Status {
    match e {
        VmError::Range | VmError::NoTable => Status::BadArgument,
        VmError::Alignment | VmError::PhysicalAddress => Status::BadArgument,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::pte;

    fn create(c: &mut Client, bytes: u64) -> (u64, u64) {
        let mut out = [0; 3];
        assert_eq!(c.call(1, &[bytes], &mut out), Status::Ok);
        (out[0], out[1])
    }

    #[test]
    fn info_reports_abi_and_software_backend() {
        let mut c = Client::new();
        let mut out = [0; 6];
        assert_eq!(c.call(0, &[], &mut out), Status::Ok);
        assert_eq!(out, [2, 0, VA_START, 16 << 20, GTT_BYTES, MAX_BO_BYTES]);
    }

    #[test]
    fn wrong_arity_and_unknown_selector_are_rejected() {
        let mut c = Client::new();
        assert_eq!(c.call(0, &[1], &mut [0; 6]), Status::BadArgument);
        assert_eq!(c.call(1, &[4096], &mut [0; 2]), Status::BadArgument);
        assert_eq!(c.call(99, &[], &mut []), Status::Unsupported);
    }

    #[test]
    fn bo_create_rounds_to_64k_inside_gtt_and_handles_go_stale_after_free() {
        let mut c = Client::new();
        let mut out = [0; 3];
        assert_eq!(c.call(1, &[5000], &mut out), Status::Ok);
        let (h, addr, bytes) = (out[0], out[1], out[2]);
        assert_eq!((addr, bytes), (GTT_BASE, 64 << 10));
        assert_eq!(c.bo(h), Ok((GTT_BASE, 64 << 10)));
        assert_eq!(c.call(2, &[h], &mut []), Status::Ok);
        assert_eq!(c.call(2, &[h], &mut []), Status::BadHandle, "doble free");
        let (h2, addr2) = create(&mut c, 4096);
        assert_eq!(addr2, GTT_BASE, "el espacio se reutiliza");
        assert_ne!(h, h2, "pero con otra generación");
        assert_eq!(c.bo(h), Err(Status::BadHandle));
        assert_eq!(c.call(1, &[0], &mut out), Status::BadArgument);
        assert_eq!(
            c.call(1, &[MAX_BO_BYTES + 1], &mut out),
            Status::BadArgument
        );
        assert_eq!(c.handle(u64::MAX), Err(Status::BadHandle));
    }

    #[test]
    fn map_query_unmap_round_trip_with_gmc8_flags() {
        let mut c = Client::new();
        let (h, addr) = create(&mut c, 3 << 16);
        let va = VA_START + (1 << 20);
        let mut out = [0; 1];
        assert_eq!(
            c.call(3, &[h, 0x1_0000, va, 0x2_0000, MAP_WRITE], &mut out),
            Status::Ok
        );
        assert_eq!(out[0], 32);
        let mut q = [0; 2];
        assert_eq!(c.call(5, &[va + 0x1234], &mut q), Status::Ok);
        assert_eq!(q[0], addr + 0x1_0000 + 0x1234);
        let want = pte::VALID | pte::SYSTEM | pte::SNOOPED | pte::READABLE | pte::WRITEABLE;
        assert_eq!(q[1] & 0x7f, want);
        assert_eq!(c.call(5, &[va + 0x2_0000], &mut q), Status::NotMapped);
        assert_eq!(c.call(2, &[h], &mut []), Status::Busy, "BO mapeado");
        assert_eq!(
            c.call(4, &[va, 0x1000], &mut out),
            Status::NotMapped,
            "parcial"
        );
        assert_eq!(c.call(4, &[va, 0x2_0000], &mut out), Status::Ok);
        assert_eq!(c.call(5, &[va], &mut q), Status::NotMapped);
        assert_eq!(c.call(2, &[h], &mut []), Status::Ok);
    }

    #[test]
    fn map_rejects_overlap_out_of_window_and_outside_the_bo() {
        let mut c = Client::new();
        let (h, _) = create(&mut c, 1 << 16);
        let mut out = [0; 1];
        assert_eq!(
            c.call(3, &[h, 0, VA_START, 0x1000, 0], &mut out),
            Status::Ok
        );
        assert_eq!(
            c.call(3, &[h, 0, VA_START, 0x1000, 0], &mut out),
            Status::Busy
        );
        assert_eq!(
            c.call(3, &[h, 0, VA_START + VA_BYTES, 0x1000, 0], &mut out),
            Status::BadArgument
        );
        assert_eq!(
            c.call(3, &[h, 0xf000, VA_START + 0x10000, 0x2000, 0], &mut out),
            Status::BadArgument
        );
        assert_eq!(
            c.call(3, &[h, 0, VA_START + 0x10000, 0x1000, 0x8], &mut out),
            Status::BadArgument
        );
        assert_eq!(
            c.call(3, &[h, 0, VA_START + 0x10800, 0x1000, 0], &mut out),
            Status::BadArgument
        );
    }

    #[test]
    fn a_16_mib_bo_maps_in_chunks_and_read_only_has_no_write_bit() {
        let mut c = Client::new();
        let (h, addr) = create(&mut c, MAX_BO_BYTES);
        let mut out = [0; 1];
        assert_eq!(
            c.call(3, &[h, 0, VA_START, MAX_BO_BYTES, 0], &mut out),
            Status::Ok
        );
        assert_eq!(out[0], MAX_BO_BYTES / PAGE);
        let mut q = [0; 2];
        let last = VA_START + MAX_BO_BYTES - 4;
        assert_eq!(c.call(5, &[last], &mut q), Status::Ok);
        assert_eq!(q[0], addr + MAX_BO_BYTES - 4);
        assert_eq!(q[1] & pte::WRITEABLE, 0);
    }

    #[test]
    fn fill_retains_the_bo_until_signalled_and_fences_advance() {
        let mut c = Client::new();
        let (h, _) = create(&mut c, 1 << 16);
        let mut out = [0; 1];
        assert_eq!(
            c.call(6, &[h, 0, 0x1000, 0xdead_beef], &mut out),
            Status::Ok
        );
        let seq = out[0];
        assert_eq!(seq, 1);
        let cmd = c.fill.unwrap();
        assert_eq!((cmd.bytes, cmd.value, cmd.seq), (0x1000, 0xdead_beef, 1));
        assert_eq!(c.call(7, &[seq], &mut out), Status::NotReady);
        assert_eq!(c.call(2, &[h], &mut []), Status::Busy, "en vuelo");
        assert_eq!(
            c.call(6, &[h, 0, 4, 1], &mut out),
            Status::Busy,
            "uno a la vez"
        );
        assert_eq!(c.signal(2), Status::BadArgument);
        assert_eq!(c.signal(seq), Status::Ok);
        assert_eq!(c.call(7, &[seq], &mut out), Status::Ok);
        assert_eq!(out[0], 1);
        assert_eq!(
            c.call(7, &[5], &mut out),
            Status::BadArgument,
            "fence futuro"
        );
        assert_eq!(c.call(2, &[h], &mut []), Status::Ok);
    }

    #[test]
    fn fill_validates_range_alignment_and_value() {
        let mut c = Client::new();
        let (h, _) = create(&mut c, 1 << 16);
        let mut out = [0; 1];
        for args in [
            [h, 0, 0, 1],
            [h, 2, 4, 1],
            [h, 0, 6, 1],
            [h, 0xfffc, 8, 1],
            [h, 0, 4, 1 << 32],
            [h + 1, 0, 4, 1],
        ] {
            assert_ne!(c.call(6, &args, &mut out), Status::Ok, "{args:x?}");
        }
        assert!(c.fill.is_none());
    }

    #[test]
    fn client_state_fits_a_kernel_allocation() {
        // Se construye en la pila del kernel (16 KiB) antes de copiarse a IOMalloc.
        assert!(
            core::mem::size_of::<Client>() < 4 << 10,
            "{}",
            core::mem::size_of::<Client>()
        );
    }
}

/// Interfaz C para el kext (`kext/user-client`). Sin `alloc`: el kext reserva
/// [`ffi::polaris_uc_state_size`] bytes con `IOMalloc` y Rust construye ahí el
/// estado del cliente.
pub mod ffi {
    use super::{Client, Status, MAX_BOS};

    /// Relleno pendiente tal como lo ve C (`PolarisUcFill` en el `.cpp`).
    #[repr(C)]
    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct UcFill {
        pub slot: u32,
        pub value: u32,
        pub offset: u64,
        pub bytes: u64,
        pub seq: u64,
    }

    #[no_mangle]
    pub extern "C" fn polaris_uc_state_size() -> usize {
        core::mem::size_of::<Client>()
    }

    #[no_mangle]
    pub extern "C" fn polaris_uc_max_bos() -> u32 {
        MAX_BOS as u32
    }

    /// # Safety
    /// `mem` apunta a `len` bytes escribibles, alineados a 16, que no se usan
    /// para otra cosa mientras viva el cliente.
    #[no_mangle]
    pub unsafe extern "C" fn polaris_uc_init(mem: *mut u8, len: usize) -> u32 {
        if mem.is_null()
            || len < core::mem::size_of::<Client>()
            || !(mem as usize).is_multiple_of(core::mem::align_of::<Client>())
        {
            return Status::BadArgument as u32;
        }
        // SAFETY: tamaño y alineación comprobados; el kext es el único dueño.
        unsafe { (mem as *mut Client).write(Client::new()) };
        Status::Ok as u32
    }

    /// # Safety
    /// `state` viene de [`polaris_uc_init`]; `input`/`output` apuntan a
    /// `n_in`/`n_out` escalares (pueden ser nulos si la cuenta es 0).
    #[no_mangle]
    pub unsafe extern "C" fn polaris_uc_call(
        state: *mut u8,
        selector: u32,
        input: *const u64,
        n_in: u32,
        output: *mut u64,
        n_out: u32,
    ) -> u32 {
        if state.is_null()
            || (input.is_null() && n_in != 0)
            || (output.is_null() && n_out != 0)
            || n_in > 16
            || n_out > 16
        {
            return Status::BadArgument as u32;
        }
        // SAFETY: contrato del llamador; las cuentas están acotadas por IOKit (16).
        let client = unsafe { &mut *(state as *mut Client) };
        let input: &[u64] = if n_in == 0 {
            &[]
        } else {
            unsafe { core::slice::from_raw_parts(input, n_in as usize) }
        };
        let output: &mut [u64] = if n_out == 0 {
            &mut []
        } else {
            unsafe { core::slice::from_raw_parts_mut(output, n_out as usize) }
        };
        client.call(selector, input, output) as u32
    }

    /// # Safety
    /// `state` viene de [`polaris_uc_init`]; `out` es escribible.
    #[no_mangle]
    pub unsafe extern "C" fn polaris_uc_pending_fill(state: *mut u8, out: *mut UcFill) -> bool {
        if state.is_null() || out.is_null() {
            return false;
        }
        let client = unsafe { &*(state as *const Client) };
        match client.fill {
            Some(f) => {
                unsafe {
                    out.write(UcFill {
                        slot: u32::from(f.slot),
                        value: f.value,
                        offset: f.offset,
                        bytes: f.bytes,
                        seq: f.seq,
                    })
                };
                true
            }
            None => false,
        }
    }

    /// # Safety
    /// `state` viene de [`polaris_uc_init`].
    #[no_mangle]
    pub unsafe extern "C" fn polaris_uc_signal(state: *mut u8, seq: u64) -> u32 {
        if state.is_null() {
            return Status::BadArgument as u32;
        }
        unsafe { &mut *(state as *mut Client) }.signal(seq) as u32
    }

    /// Slot y tamaño de un BO vivo, para `clientMemoryForType(type = handle)`.
    ///
    /// # Safety
    /// `state` viene de [`polaris_uc_init`]; `slot`/`bytes` son escribibles.
    #[no_mangle]
    pub unsafe extern "C" fn polaris_uc_bo(
        state: *mut u8,
        handle: u64,
        slot: *mut u32,
        bytes: *mut u64,
    ) -> u32 {
        if state.is_null() || slot.is_null() || bytes.is_null() {
            return Status::BadArgument as u32;
        }
        let client = unsafe { &*(state as *const Client) };
        match client.bo(handle) {
            Ok((_, size)) => {
                unsafe {
                    slot.write((handle & 0xff) as u32);
                    bytes.write(size);
                }
                Status::Ok as u32
            }
            Err(s) => s as u32,
        }
    }

    /// Destruye el estado (no libera la memoria: es del kext).
    ///
    /// # Safety
    /// `state` viene de [`polaris_uc_init`] y no se usa después.
    #[no_mangle]
    pub unsafe extern "C" fn polaris_uc_fini(state: *mut u8) {
        if !state.is_null() {
            unsafe { core::ptr::drop_in_place(state as *mut Client) };
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[repr(C, align(16))]
        struct Mem([u8; 8192]);

        #[test]
        fn c_interface_round_trip() {
            let mut mem = Mem([0; 8192]);
            let st = mem.0.as_mut_ptr();
            assert!(polaris_uc_state_size() <= 8192);
            assert_eq!(polaris_uc_max_bos(), 32);
            unsafe {
                assert_eq!(polaris_uc_init(st, 16), Status::BadArgument as u32);
                assert_eq!(polaris_uc_init(st.add(1), 8000), Status::BadArgument as u32);
                assert_eq!(polaris_uc_init(st, 8192), 0);
                let mut out = [0u64; 3];
                assert_eq!(
                    polaris_uc_call(st, 1, [8192u64].as_ptr(), 1, out.as_mut_ptr(), 3),
                    0
                );
                let h = out[0];
                let (mut slot, mut bytes) = (99u32, 0u64);
                assert_eq!(polaris_uc_bo(st, h, &mut slot, &mut bytes), 0);
                assert_eq!((slot, bytes), (0, 64 << 10));
                assert_eq!(
                    polaris_uc_bo(st, h + 1, &mut slot, &mut bytes),
                    Status::BadHandle as u32
                );
                let mut f = UcFill::default();
                assert!(!polaris_uc_pending_fill(st, &mut f));
                let mut seq = [0u64; 1];
                assert_eq!(
                    polaris_uc_call(st, 6, [h, 0, 16, 7].as_ptr(), 4, seq.as_mut_ptr(), 1),
                    0
                );
                assert!(polaris_uc_pending_fill(st, &mut f));
                assert_eq!(
                    f,
                    UcFill {
                        slot: 0,
                        value: 7,
                        offset: 0,
                        bytes: 16,
                        seq: 1
                    }
                );
                assert_eq!(polaris_uc_signal(st, 1), 0);
                assert!(!polaris_uc_pending_fill(st, &mut f));
                assert_eq!(
                    polaris_uc_call(st, 0, core::ptr::null(), 0, out.as_mut_ptr(), 3),
                    Status::BadArgument as u32
                );
                assert_eq!(
                    polaris_uc_call(st, 0, core::ptr::null(), 0, core::ptr::null_mut(), 1),
                    Status::BadArgument as u32
                );
                polaris_uc_fini(st);
            }
        }
    }
}
