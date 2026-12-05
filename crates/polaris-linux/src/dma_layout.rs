// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Plan de direcciones IOVA para firmware, anillos y writeback.
//!
//! Reserva rangos alineados; no hace `VFIO_IOMMU_MAP_DMA` ni configura GART.
//! Esas operaciones necesitan conocer los tamaños de página y rangos admitidos
//! por la IOMMU del equipo antes de escoger una base real.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Region {
    pub name: &'static str,
    pub iova: u64,
    pub size: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutError {
    BadPageSize,
    Empty,
    NoSpace,
    Duplicate,
}

#[derive(Debug)]
pub struct DmaLayout {
    next: u64,
    end: u64,
    page: u64,
    regions: Vec<Region>,
}

fn align_up(value: u64, page: u64) -> Option<u64> {
    value.checked_add(page - 1).map(|v| v & !(page - 1))
}

impl DmaLayout {
    /// Límites `start..end` exclusivos, aún sin asignar a un dispositivo.
    pub fn new(start: u64, end: u64, page: u64) -> Result<Self, LayoutError> {
        if !page.is_power_of_two() || page < 4096 {
            return Err(LayoutError::BadPageSize);
        }
        let next = align_up(start, page).ok_or(LayoutError::NoSpace)?;
        if next >= end {
            return Err(LayoutError::NoSpace);
        }
        Ok(Self {
            next,
            end,
            page,
            regions: Vec::new(),
        })
    }

    pub fn reserve(&mut self, name: &'static str, bytes: u64) -> Result<Region, LayoutError> {
        if bytes == 0 {
            return Err(LayoutError::Empty);
        }
        if self.regions.iter().any(|r| r.name == name) {
            return Err(LayoutError::Duplicate);
        }
        let size = align_up(bytes, self.page).ok_or(LayoutError::NoSpace)?;
        let next = self.next.checked_add(size).ok_or(LayoutError::NoSpace)?;
        if next > self.end {
            return Err(LayoutError::NoSpace);
        }
        let region = Region {
            name,
            iova: self.next,
            size,
        };
        self.next = next;
        self.regions.push(region.clone());
        Ok(region)
    }

    pub fn regions(&self) -> &[Region] {
        &self.regions
    }
}
