// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Reserva física de VRAM para buffers (sin `alloc`, apta para el kext).

pub const BLOCK: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Handle {
    pub slot: usize,
    pub generation: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Buffer {
    pub start: u64,
    pub bytes: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Alignment,
    Range,
    NoSpace,
    NoSlots,
    StaleHandle,
    InFlight,
    NotInFlight,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Slot {
    buffer: Option<Buffer>,
    generation: u64,
    in_flight: u32,
}

impl Slot {
    const EMPTY: Self = Self {
        buffer: None,
        generation: 0,
        in_flight: 0,
    };
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BufferPool<const N: usize> {
    start: u64,
    end: u64,
    slots: [Slot; N],
}

impl<const N: usize> BufferPool<N> {
    pub fn new(start: u64, bytes: u64) -> Result<Self, Error> {
        if !start.is_multiple_of(BLOCK) || !bytes.is_multiple_of(BLOCK) {
            return Err(Error::Alignment);
        }
        if bytes == 0 || start.checked_add(bytes).is_none_or(|end| end > (1 << 40)) {
            return Err(Error::Range);
        }
        Ok(Self {
            start,
            end: start + bytes,
            slots: [Slot::EMPTY; N],
        })
    }

    pub fn allocate(&mut self, bytes: u64) -> Result<Handle, Error> {
        if bytes == 0 {
            return Err(Error::Range);
        }
        let rounded = bytes.checked_add(BLOCK - 1).ok_or(Error::Range)? / BLOCK * BLOCK;
        let (slot_idx, slot) = self
            .slots
            .iter()
            .enumerate()
            .find(|(_, s)| s.buffer.is_none())
            .ok_or(Error::NoSlots)?;
        let mut at = self.start;
        for _ in 0..=N {
            let end = at.checked_add(rounded).ok_or(Error::Range)?;
            if end > self.end {
                return Err(Error::NoSpace);
            }
            if let Some(overlap) = self
                .slots
                .iter()
                .filter_map(|s| s.buffer)
                .find(|b| at < b.start + b.bytes && b.start < end)
            {
                at = overlap.start + overlap.bytes;
            } else {
                let new_generation = slot.generation.wrapping_add(1);
                self.slots[slot_idx] = Slot {
                    buffer: Some(Buffer {
                        start: at,
                        bytes: rounded,
                    }),
                    generation: new_generation,
                    in_flight: 0,
                };
                return Ok(Handle {
                    slot: slot_idx,
                    generation: new_generation,
                });
            }
        }
        Err(Error::NoSpace)
    }

    fn slot(&self, h: Handle) -> Result<&Slot, Error> {
        let slot = self.slots.get(h.slot).ok_or(Error::StaleHandle)?;
        if slot.buffer.is_none() || slot.generation != h.generation {
            return Err(Error::StaleHandle);
        }
        Ok(slot)
    }
    fn slot_mut(&mut self, h: Handle) -> Result<&mut Slot, Error> {
        let slot = self.slots.get_mut(h.slot).ok_or(Error::StaleHandle)?;
        if slot.buffer.is_none() || slot.generation != h.generation {
            return Err(Error::StaleHandle);
        }
        Ok(slot)
    }
    /// Generación actual de un slot ocupado (para validar handles del ABI).
    pub fn generation(&self, slot: usize) -> Option<u64> {
        self.slots
            .get(slot)
            .filter(|s| s.buffer.is_some())
            .map(|s| s.generation)
    }
    pub fn get(&self, h: Handle) -> Result<Buffer, Error> {
        self.slot(h)?.buffer.ok_or(Error::StaleHandle)
    }
    pub fn retain(&mut self, h: Handle) -> Result<(), Error> {
        let slot = self.slot_mut(h)?;
        slot.in_flight = slot.in_flight.checked_add(1).ok_or(Error::InFlight)?;
        Ok(())
    }
    pub fn release(&mut self, h: Handle) -> Result<(), Error> {
        let slot = self.slot_mut(h)?;
        if slot.in_flight == 0 {
            return Err(Error::NotInFlight);
        }
        slot.in_flight -= 1;
        Ok(())
    }
    pub fn free(&mut self, h: Handle) -> Result<(), Error> {
        let slot = self.slot_mut(h)?;
        if slot.in_flight != 0 {
            return Err(Error::InFlight);
        }
        slot.buffer = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: u64 = 0x2000_0000;

    #[test]
    fn maps_sparse_64k_and_remaps_after_unmap() {
        use crate::vm::{translate, Access, Backing, Vm, Write, PAGE, PD_BYTES};
        const FB: u64 = 0xf4_0000_0000;
        let mut pool = BufferPool::<2>::new(0x2000_0000, 2 * BLOCK).unwrap();
        let first = pool.allocate(BLOCK).unwrap();
        let vm = Vm::with_tables(
            1,
            FB + 0x1100_0000,
            FB + 0x1100_0000 + PD_BYTES,
            0x1_0000_0000,
            1,
        )
        .unwrap();
        let va = vm.window().0 + BLOCK;
        let mut writes = [Write { at_mc: 0, value: 0 }; (BLOCK / PAGE) as usize];
        let mut directory = [Write { at_mc: 0, value: 0 }; 1];
        vm.init_directory(&mut directory).unwrap();
        let mut entries = std::collections::BTreeMap::new();
        entries.insert(directory[0].at_mc, directory[0].value);
        let initial = vm
            .map(
                va,
                BLOCK,
                Backing::Vram {
                    mc: FB + pool.get(first).unwrap().start,
                },
                Access::RW,
                &mut writes,
            )
            .unwrap();
        assert_eq!(initial, 16);
        for w in &writes[..initial] {
            entries.insert(w.at_mc, w.value);
        }
        let mut read = |a| entries.get(&a).copied().unwrap_or(0);
        assert_eq!(
            translate(vm.pd_mc, va, &mut read).unwrap().0,
            FB + 0x2000_0000
        );
        pool.retain(first).unwrap();
        assert_eq!(pool.free(first), Err(Error::InFlight));
        let removed = vm.unmap(va, BLOCK, false, &mut writes).unwrap();
        assert_eq!(removed, 16);
        for w in &writes[..removed] {
            entries.insert(w.at_mc, w.value);
        }
        let mut read = |a| entries.get(&a).copied().unwrap_or(0);
        assert_eq!(translate(vm.pd_mc, va, &mut read), None);
        pool.release(first).unwrap();
        pool.free(first).unwrap();
        let second = pool.allocate(BLOCK).unwrap();
        assert_ne!(first, second);
        let mapped = vm
            .map(
                va,
                BLOCK,
                Backing::Vram {
                    mc: FB + pool.get(second).unwrap().start,
                },
                Access::RW,
                &mut writes,
            )
            .unwrap();
        for w in &writes[..mapped] {
            entries.insert(w.at_mc, w.value);
        }
        let mut read = |a| entries.get(&a).copied().unwrap_or(0);
        assert_eq!(
            translate(vm.pd_mc, va + BLOCK - PAGE, &mut read).unwrap().0,
            FB + 0x2000_0000 + BLOCK - PAGE
        );
        assert_eq!(translate(vm.pd_mc, va + BLOCK, &mut read), None);
    }

    #[test]
    fn first_fit_is_independent_of_slot_order() {
        let mut pool = BufferPool::<4>::new(BASE, 6 * BLOCK).unwrap();
        let a = pool.allocate(BLOCK).unwrap();
        let b = pool.allocate(BLOCK).unwrap();
        let c = pool.allocate(BLOCK).unwrap();
        pool.free(a).unwrap();
        let high = pool.allocate(3 * BLOCK).unwrap();
        assert_eq!(pool.get(high).unwrap().start, BASE + 3 * BLOCK);
        pool.free(b).unwrap();
        pool.free(c).unwrap();
        let low = pool.allocate(2 * BLOCK).unwrap();
        assert_eq!(pool.get(low).unwrap().start, BASE);
    }

    #[test]
    fn fragmented_region_reuses_first_fitting_hole() {
        let mut pool = BufferPool::<4>::new(BASE, 4 * BLOCK).unwrap();
        let a = pool.allocate(BLOCK).unwrap();
        let b = pool.allocate(BLOCK).unwrap();
        let c = pool.allocate(BLOCK).unwrap();
        pool.free(b).unwrap();
        assert_eq!(pool.allocate(2 * BLOCK), Err(Error::NoSpace));
        assert_eq!(pool.get(a).unwrap().start, BASE);
        assert_eq!(pool.get(c).unwrap().start, BASE + 2 * BLOCK);
        let d = pool.allocate(BLOCK).unwrap();
        assert_eq!(pool.get(d).unwrap().start, BASE + BLOCK);
        pool.free(a).unwrap();
        pool.free(d).unwrap();
        let e = pool.allocate(2 * BLOCK).unwrap();
        assert_eq!(pool.get(e).unwrap().start, BASE);
    }

    #[test]
    fn reserves_aligned_ranges_and_reuses_holes() {
        let mut pool = BufferPool::<4>::new(BASE, 4 * BLOCK).unwrap();
        let a = pool.allocate(1).unwrap();
        let b = pool.allocate(BLOCK + 1).unwrap();
        assert_eq!(pool.get(a).unwrap().start, BASE);
        assert_eq!(pool.get(a).unwrap().bytes, BLOCK);
        assert_eq!(pool.get(b).unwrap().start, BASE + BLOCK);
        assert_eq!(pool.get(b).unwrap().bytes, 2 * BLOCK);
        pool.free(a).unwrap();
        let c = pool.allocate(BLOCK).unwrap();
        assert_eq!(pool.get(c).unwrap().start, BASE);
        assert_eq!(pool.get(a), Err(Error::StaleHandle));
        assert_eq!(pool.get(b).unwrap().start, BASE + BLOCK);
    }

    #[test]
    fn never_recycles_inflight_buffer() {
        let mut pool = BufferPool::<2>::new(BASE, BLOCK).unwrap();
        let a = pool.allocate(BLOCK).unwrap();
        pool.retain(a).unwrap();
        assert_eq!(pool.free(a), Err(Error::InFlight));
        assert_eq!(pool.allocate(BLOCK), Err(Error::NoSpace));
        pool.release(a).unwrap();
        pool.free(a).unwrap();
        assert_eq!(pool.allocate(BLOCK).unwrap().slot, a.slot);
    }

    #[test]
    fn rejects_overflow_and_full_capacity_without_partial_allocation() {
        assert_eq!(
            BufferPool::<2>::new(u64::MAX - BLOCK + 1, 2 * BLOCK),
            Err(Error::Range)
        );
        assert_eq!(BufferPool::<2>::new(BASE + 1, BLOCK), Err(Error::Alignment));
        let mut pool = BufferPool::<1>::new(BASE, 4 * BLOCK).unwrap();
        assert_eq!(pool.allocate(0), Err(Error::Range));
        assert_eq!(pool.allocate(u64::MAX), Err(Error::Range));
        let a = pool.allocate(BLOCK).unwrap();
        assert_eq!(pool.allocate(BLOCK), Err(Error::NoSlots));
        assert_eq!(pool.get(a).unwrap().bytes, BLOCK);
        assert_eq!(pool.release(a), Err(Error::NotInFlight));
    }

    #[test]
    fn stale_generation_cannot_free_reused_slot() {
        let mut pool = BufferPool::<1>::new(BASE, BLOCK).unwrap();
        let a = pool.allocate(BLOCK).unwrap();
        pool.free(a).unwrap();
        let b = pool.allocate(BLOCK).unwrap();
        assert_ne!(a, b);
        assert_eq!(pool.free(a), Err(Error::StaleHandle));
        assert_eq!(pool.get(b).unwrap().start, BASE);
    }
}
