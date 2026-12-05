// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Memoria virtual por proceso de GMC8 (Polaris): tabla de dos niveles para un VMID
//! 1-15, como `amdgpu_vm` con los parámetros que amdgpu eligió en la RX 580
//! (`vm size is 128 GB, 2 levels, block size is 10-bit`).
//!
//! - Dirección virtual de 37 bits (128 GiB), páginas de 4 KiB.
//! - Directorio (PD): [`PD_ENTRIES`] (32768) entradas de 8 bytes, 256 KiB; cada una
//!   apunta a una tabla.
//! - Tabla (PT): [`PT_ENTRIES`] entradas de 8 bytes (8 KiB): cubre 4 MiB.
//! - `VM_CONTEXT1_CNTL.PAGE_TABLE_DEPTH = 1`, `PAGE_TABLE_BLOCK_SIZE = 10 - 9`.
//!
//! El módulo no toca el hardware: calcula índices, entradas y la lista de escrituras
//! (dirección física de la tabla, valor de 64 bits) que hay que hacer, para que las
//! aplique quien tenga acceso a la memoria (CPU por BAR/MM_INDEX, o SDMA).

/// Bits de dirección virtual (`amdgpu_vm_adjust_size(.., 40)` con 128 GiB de VM).
pub const VA_BITS: u32 = 37;
/// Bits por tabla (`block_size`).
pub const BLOCK_BITS: u32 = 10;
pub const PAGE_SHIFT: u32 = 12;
pub const PAGE: u64 = 1 << PAGE_SHIFT;
pub const PT_ENTRIES: u64 = 1 << BLOCK_BITS;
pub const PD_ENTRIES: u64 = 1 << (VA_BITS - PAGE_SHIFT - BLOCK_BITS);
/// Bytes que cubre una tabla.
pub const PT_SPAN: u64 = PT_ENTRIES * PAGE;
pub const PD_BYTES: u64 = PD_ENTRIES * 8;
pub const PT_BYTES: u64 = PT_ENTRIES * 8;
/// Último número de página (`max_pfn - 1` en `VM_CONTEXT1_PAGE_TABLE_END_ADDR`).
pub const MAX_PFN: u64 = 1 << (VA_BITS - PAGE_SHIFT);
/// amdgpu reserva los primeros 64 KiB de cada VM (`AMDGPU_VA_RESERVED_BOTTOM`).
pub const VA_RESERVED_BOTTOM: u64 = 1 << 16;
/// Máscara de dirección física de una entrada (`pte_addr_mask`, 40 bits).
pub const ADDR_MASK: u64 = 0x0000_00ff_ffff_f000;

/// Bits de una PTE (`amdgpu_vm.h`).
pub mod pte {
    pub const VALID: u64 = 1 << 0;
    pub const SYSTEM: u64 = 1 << 1;
    pub const SNOOPED: u64 = 1 << 2;
    pub const EXECUTABLE: u64 = 1 << 4;
    pub const READABLE: u64 = 1 << 5;
    pub const WRITEABLE: u64 = 1 << 6;
    /// `AMDGPU_PTE_FRAG(x)`: el bloque contiguo alineado mide `4 KiB << x`.
    pub const fn frag(x: u64) -> u64 {
        (x & 0x1f) << 7
    }
    // Bit 51 PRT está reservado en VI/GMC8: no se usa para páginas sparse.
}

/// Dónde vive la memoria que se mapea.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Backing {
    /// VRAM: dirección MC (`fb_base + desplazamiento`), como `amdgpu_vm_bo_update`
    /// con `vram_base_offset = 0` en dGPU.
    Vram { mc: u64 },
    /// Memoria del host por su dirección de bus (IOVA de la IOMMU).
    System { bus: u64 },
}

/// Permisos de un mapeo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Access {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
}

impl Access {
    pub const RW: Self = Self {
        read: true,
        write: true,
        execute: false,
    };
    pub const RO: Self = Self {
        read: true,
        write: false,
        execute: false,
    };
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VmError {
    /// Dirección o tamaño no alineados a 4 KiB.
    Alignment,
    /// Fuera de los 128 GiB o dentro de los 64 KiB reservados.
    Range,
    /// Dirección física de más de 40 bits.
    PhysicalAddress,
    /// No hay tabla para esa región ([`Vm::with_tables`] no la reservó).
    NoTable,
}

/// Entrada de tabla para una página.
pub fn pte_value(b: Backing, a: Access) -> Result<u64, VmError> {
    let (addr, mut flags) = match b {
        Backing::Vram { mc } => (mc, pte::VALID),
        // amdgpu_ttm_tt_pte_flags: SYSTEM | SNOOPED para memoria cacheable del host.
        Backing::System { bus } => (bus, pte::VALID | pte::SYSTEM | pte::SNOOPED),
    };
    if !addr.is_multiple_of(PAGE) {
        return Err(VmError::Alignment);
    }
    if addr & !ADDR_MASK != 0 {
        return Err(VmError::PhysicalAddress);
    }
    if a.read {
        flags |= pte::READABLE;
    }
    if a.write {
        flags |= pte::WRITEABLE;
    }
    if a.execute {
        flags |= pte::EXECUTABLE;
    }
    Ok(addr | flags)
}

/// Entrada del directorio: la dirección de la tabla con VALID
/// (`amdgpu_gmc_get_pde_for_bo` + `gmc_v8_0_get_vm_pde`, que no añade nada).
pub fn pde_value(table_mc: u64) -> Result<u64, VmError> {
    if !table_mc.is_multiple_of(PAGE) {
        return Err(VmError::Alignment);
    }
    if table_mc & !ADDR_MASK != 0 {
        return Err(VmError::PhysicalAddress);
    }
    Ok(table_mc | pte::VALID)
}

/// Índices de una dirección virtual: (entrada del directorio, entrada de la tabla).
pub fn split(va: u64) -> (u64, u64) {
    let pfn = va >> PAGE_SHIFT;
    (pfn >> BLOCK_BITS, pfn & (PT_ENTRIES - 1))
}

/// Una escritura de 64 bits en una tabla: dirección MC de la entrada y valor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Write {
    pub at_mc: u64,
    pub value: u64,
}

/// VM de un proceso: directorio en `pd_mc` y `N` tablas consecutivas a partir de
/// `pt_mc`, que cubren las regiones `first_pde..first_pde + N` del espacio.
/// Sin asignador: las tablas se reservan de antemano y cubren una ventana contigua.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Vm {
    pub vmid: u32,
    pub pd_mc: u64,
    pub pt_mc: u64,
    pub first_pde: u64,
    pub tables: u64,
}

impl Vm {
    pub fn with_tables(
        vmid: u32,
        pd_mc: u64,
        pt_mc: u64,
        va_start: u64,
        tables: u64,
    ) -> Result<Self, VmError> {
        if !(1..16).contains(&vmid) {
            return Err(VmError::Range);
        }
        if !pd_mc.is_multiple_of(PAGE) || !pt_mc.is_multiple_of(PAGE) {
            return Err(VmError::Alignment);
        }
        if !va_start.is_multiple_of(PT_SPAN) {
            return Err(VmError::Alignment);
        }
        let first_pde = va_start / PT_SPAN;
        if tables == 0
            || first_pde
                .checked_add(tables)
                .is_none_or(|end| end > PD_ENTRIES)
        {
            return Err(VmError::Range);
        }
        let pd_end = pd_mc
            .checked_add(PD_BYTES)
            .ok_or(VmError::PhysicalAddress)?;
        let pt_bytes = tables
            .checked_mul(PT_BYTES)
            .ok_or(VmError::PhysicalAddress)?;
        let pt_end = pt_mc
            .checked_add(pt_bytes)
            .ok_or(VmError::PhysicalAddress)?;
        if pd_end > 1 << 40 || pt_end > 1 << 40 {
            return Err(VmError::PhysicalAddress);
        }
        if pt_mc < pd_end && pd_mc < pt_end {
            return Err(VmError::Range);
        }
        Ok(Self {
            vmid,
            pd_mc,
            pt_mc,
            first_pde,
            tables,
        })
    }

    /// Primera y última dirección virtual que cubren las tablas reservadas.
    pub fn window(&self) -> (u64, u64) {
        let start = self.first_pde * PT_SPAN;
        (start, start + self.tables * PT_SPAN)
    }

    pub fn table_mc(&self, pde: u64) -> Result<u64, VmError> {
        if pde < self.first_pde || pde >= self.first_pde + self.tables {
            return Err(VmError::NoTable);
        }
        Ok(self.pt_mc + (pde - self.first_pde) * PT_BYTES)
    }

    /// Escrituras iniciales: directorio en cero salvo las entradas que apuntan a las
    /// tablas reservadas, y tablas en cero (todas las páginas inválidas).
    /// Devuelve las escrituras del directorio; las tablas se ponen a cero aparte
    /// ([`Vm::table_bytes`]).
    pub fn init_directory(&self, out: &mut [Write]) -> Result<usize, VmError> {
        if self.tables > out.len() as u64 {
            return Err(VmError::Range);
        }
        let mut n = 0;
        for pde in self.first_pde..self.first_pde + self.tables {
            out[n] = Write {
                at_mc: self.pd_mc + pde * 8,
                value: pde_value(self.table_mc(pde)?)?,
            };
            n += 1;
        }
        Ok(n)
    }

    /// Bytes de todas las tablas (para ponerlas a cero).
    pub fn table_bytes(&self) -> u64 {
        self.tables * PT_BYTES
    }

    /// Mapea `bytes` desde `va` sobre memoria contigua que empieza en `backing`.
    /// Usa el fragmento más grande que permite la alineación común de `va` y la
    /// dirección física (`amdgpu_vm_pte_fragment`), hasta 2 MiB.
    pub fn map(
        &self,
        va: u64,
        bytes: u64,
        backing: Backing,
        access: Access,
        out: &mut [Write],
    ) -> Result<usize, VmError> {
        self.check(va, bytes)?;
        let base = match backing {
            Backing::Vram { mc } => mc,
            Backing::System { bus } => bus,
        };
        let pages = bytes / PAGE;
        if pages > out.len() as u64 {
            return Err(VmError::Range);
        }
        if !base.is_multiple_of(PAGE) {
            return Err(VmError::Alignment);
        }
        let end = base.checked_add(bytes).ok_or(VmError::PhysicalAddress)?;
        if end > 1 << 40 {
            return Err(VmError::PhysicalAddress);
        }
        let (last_pde, _) = split(va + bytes - 1);
        self.table_mc(split(va).0)?;
        self.table_mc(last_pde)?;
        let mut n = 0;
        let mut off = 0;
        while off < bytes {
            let v = va + off;
            let p = base + off;
            let frag = fragment(v, p, bytes - off);
            let page = match backing {
                Backing::Vram { .. } => Backing::Vram { mc: p },
                Backing::System { .. } => Backing::System { bus: p },
            };
            let value = pte_value(page, access)? | pte::frag(frag);
            for k in 0..(1u64 << frag) {
                if n == out.len() {
                    return Err(VmError::Range);
                }
                out[n] = Write {
                    at_mc: self.pte_mc(v + k * PAGE)?,
                    value: value + k * PAGE,
                };
                n += 1;
            }
            off += PAGE << frag;
        }
        Ok(n)
    }

    /// Desmapea: las entradas pasan a 0 (inválidas). En GMC8 el bit PRT está
    /// reservado; por eso `prt=true` se rechaza hasta implementar sparse real.
    /// El llamador debe invalidar la TLB antes de reutilizar páginas físicas.
    pub fn unmap(
        &self,
        va: u64,
        bytes: u64,
        prt: bool,
        out: &mut [Write],
    ) -> Result<usize, VmError> {
        self.check(va, bytes)?;
        if prt {
            return Err(VmError::Range);
        }
        if bytes / PAGE > out.len() as u64 {
            return Err(VmError::Range);
        }
        self.table_mc(split(va).0)?;
        self.table_mc(split(va + bytes - 1).0)?;
        let mut n = 0;
        for k in 0..bytes / PAGE {
            out[n] = Write {
                at_mc: self.pte_mc(va + k * PAGE)?,
                value: 0,
            };
            n += 1;
        }
        Ok(n)
    }

    /// Dirección MC de la PTE de `va`.
    pub fn pte_mc(&self, va: u64) -> Result<u64, VmError> {
        let (pde, i) = split(va);
        Ok(self.table_mc(pde)? + i * 8)
    }

    fn check(&self, va: u64, bytes: u64) -> Result<(), VmError> {
        if !va.is_multiple_of(PAGE) || !bytes.is_multiple_of(PAGE) || bytes == 0 {
            return Err(VmError::Alignment);
        }
        let end = va.checked_add(bytes).ok_or(VmError::Range)?;
        if va < VA_RESERVED_BOTTOM || end > MAX_PFN * PAGE {
            return Err(VmError::Range);
        }
        Ok(())
    }
}

/// Mayor fragmento (log2 de páginas, hasta 9 = 2 MiB) que empieza en `va`/`pa`
/// con la misma alineación y cabe en `left` bytes.
pub fn fragment(va: u64, pa: u64, left: u64) -> u64 {
    let mut f = 0;
    while f < 9 {
        let next = PAGE << (f + 1);
        if !va.is_multiple_of(next) || !pa.is_multiple_of(next) || left < next {
            break;
        }
        f += 1;
    }
    f
}

/// Traducción de software (lo que hace el hardware): para pruebas y para el modelo.
/// `read64` lee una entrada de 64 bits por su dirección MC.
pub fn translate(pd_mc: u64, va: u64, read64: &mut dyn FnMut(u64) -> u64) -> Option<(u64, u64)> {
    let (pde, i) = split(va);
    if pde >= PD_ENTRIES {
        return None;
    }
    let d = read64(pd_mc + pde * 8);
    if d & pte::VALID == 0 {
        return None;
    }
    let p = read64((d & ADDR_MASK) + i * 8);
    if p & pte::VALID == 0 {
        return None;
    }
    Some(((p & ADDR_MASK) + (va & (PAGE - 1)), p))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FB: u64 = 0xf4_0000_0000;

    const PD: u64 = FB + 0x1100_0000;

    fn vm() -> Vm {
        Vm::with_tables(1, PD, PD + PD_BYTES, 0x1_0000_0000, 4).unwrap()
    }

    #[test]
    fn geometry_matches_amdgpu_on_this_card() {
        // 128 GiB, 2 niveles, block size 10: PD de 32768 entradas, PT de 8 KiB.
        assert_eq!(PD_ENTRIES, 32768);
        assert_eq!(PD_BYTES, 256 << 10);
        assert_eq!(PT_BYTES, 8192);
        assert_eq!(PT_SPAN, 4 << 20);
        assert_eq!(MAX_PFN * PAGE, 128 << 30);
        assert_eq!(split(0x1_0040_3123), (0x401, 3));
    }

    #[test]
    fn pte_bits_like_amdgpu() {
        let v = pte_value(Backing::Vram { mc: FB + 0x2000 }, Access::RW).unwrap();
        assert_eq!(v, (FB + 0x2000) | 0x61);
        let s = pte_value(Backing::System { bus: 0x4010_0000 }, Access::RO).unwrap();
        assert_eq!(s, 0x4010_0000 | 0x27);
        assert_eq!(
            pte_value(Backing::Vram { mc: 1 << 40 }, Access::RW),
            Err(VmError::PhysicalAddress)
        );
        assert_eq!(pte::frag(9), 9 << 7);
    }

    #[test]
    fn directory_rejects_short_output_without_partial_writes() {
        let v = vm();
        let sentinel = Write {
            at_mc: 0xdead,
            value: 0xbeef,
        };
        let mut out = [sentinel; 2];
        assert_eq!(v.init_directory(&mut out), Err(VmError::Range));
        assert_eq!(out, [sentinel; 2]);
    }

    #[test]
    fn directory_points_to_each_reserved_table() {
        let v = vm();
        let mut w = [Write { at_mc: 0, value: 0 }; 8];
        let n = v.init_directory(&mut w).unwrap();
        assert_eq!(n, 4);
        assert_eq!(
            w[0].at_mc,
            v.pd_mc + 1024 * 8,
            "VA 4 GiB es la entrada 1024"
        );
        assert_eq!(w[1].value, (v.pt_mc + PT_BYTES) | 1);
    }

    #[test]
    fn map_uses_fragments_and_translates_back() {
        let v = vm();
        let va = 0x1_0020_0000; // alineada a 2 MiB
        let pa = FB + 0x2000_0000;
        let mut w = vec![Write { at_mc: 0, value: 0 }; 1024];
        let n = v
            .map(va, 3 << 20, Backing::Vram { mc: pa }, Access::RW, &mut w)
            .unwrap();
        assert_eq!(n, 768);
        assert_eq!(w[0].value >> 7 & 0x1f, 9, "2 MiB alineados: fragmento 9");
        assert_eq!(w[600].value >> 7 & 0x1f, 8, "el resto, 1 MiB: fragmento 8");
        // Modelo de memoria con el directorio y las tablas.
        let mut mem = std::collections::BTreeMap::new();
        let mut d = [Write { at_mc: 0, value: 0 }; 4];
        let k = v.init_directory(&mut d).unwrap();
        for x in d[..k].iter().chain(&w[..n]) {
            mem.insert(x.at_mc, x.value);
        }
        let mut rd = |a: u64| mem.get(&a).copied().unwrap_or(0);
        let (got, _) = translate(v.pd_mc, va + 0x12_3456, &mut rd).unwrap();
        assert_eq!(got, pa + 0x12_3456);
        assert_eq!(translate(v.pd_mc, va + (3 << 20), &mut rd), None);
    }

    #[test]
    fn unmap_makes_pages_invalid_and_rejects_prt_on_vi() {
        let v = vm();
        let mut w = [Write { at_mc: 0, value: 0 }; 16];
        assert_eq!(v.unmap(0x1_0000_0000, 2 * PAGE, false, &mut w), Ok(2));
        assert_eq!(w[1].value, 0);
        assert_eq!(
            v.unmap(0x1_0000_0000, PAGE, true, &mut w),
            Err(VmError::Range)
        );
    }

    #[test]
    fn map_rejects_overflow_without_writing_partial_entries() {
        let v = vm();
        let sentinel = Write {
            at_mc: 0xdead,
            value: 0xbeef,
        };
        let mut out = [sentinel; 2];
        assert_eq!(
            v.map(
                u64::MAX - PAGE + 1,
                PAGE,
                Backing::Vram { mc: FB },
                Access::RW,
                &mut out
            ),
            Err(VmError::Range)
        );
        assert_eq!(
            v.map(
                0x1_0000_0000,
                3 * PAGE,
                Backing::Vram { mc: FB },
                Access::RW,
                &mut out
            ),
            Err(VmError::Range)
        );
        assert_eq!(out, [sentinel; 2]);
        assert_eq!(
            v.map(
                0x1_0000_0000,
                2 * PAGE,
                Backing::Vram {
                    mc: (1 << 40) - PAGE
                },
                Access::RW,
                &mut out
            ),
            Err(VmError::PhysicalAddress)
        );
        assert_eq!(out, [sentinel; 2]);
        assert_eq!(
            v.map(
                0x1_0000_0000,
                PAGE,
                Backing::Vram {
                    mc: u64::MAX - PAGE + 1
                },
                Access::RW,
                &mut out
            ),
            Err(VmError::PhysicalAddress)
        );
    }

    #[test]
    fn constructor_rejects_unaddressable_or_overflowing_tables() {
        assert_eq!(
            Vm::with_tables(1, 1 << 40, PD + PD_BYTES, 0, 1),
            Err(VmError::PhysicalAddress)
        );
        assert_eq!(
            Vm::with_tables(1, PD, (1 << 40) - PAGE, 0, 2),
            Err(VmError::PhysicalAddress)
        );
        assert_eq!(
            Vm::with_tables(1, PD, u64::MAX - PAGE + 1, 0, 2),
            Err(VmError::PhysicalAddress)
        );
    }

    #[test]
    fn sparse_unmap_invalidates_whole_64k_region() {
        let v = vm();
        let sentinel = Write {
            at_mc: 0xdead,
            value: 0xbeef,
        };
        let mut out = [sentinel; 16];
        assert_eq!(v.unmap(0x1_0001_0000, 64 * 1024, false, &mut out), Ok(16));
        assert!(out.iter().all(|w| w.value == 0));
        assert_eq!(
            v.unmap(0x1_0001_0000, 64 * 1024, true, &mut out),
            Err(VmError::Range)
        );
    }

    #[test]
    fn two_vmid_directories_isolate_same_virtual_address() {
        let a = vm();
        let b = Vm::with_tables(
            2,
            PD + 0x10_0000,
            PD + 0x10_0000 + PD_BYTES,
            0x1_0000_0000,
            4,
        )
        .unwrap();
        let va = 0x1_0001_0000;
        let mut ma = [Write { at_mc: 0, value: 0 }; 1];
        let mut mb = ma;
        a.map(
            va,
            PAGE,
            Backing::Vram { mc: FB + 0x4000 },
            Access::RW,
            &mut ma,
        )
        .unwrap();
        b.map(
            va,
            PAGE,
            Backing::Vram { mc: FB + 0x8000 },
            Access::RO,
            &mut mb,
        )
        .unwrap();
        let mut mem = std::collections::BTreeMap::new();
        let mut pd = [Write { at_mc: 0, value: 0 }; 4];
        for v in [a, b] {
            let n = v.init_directory(&mut pd).unwrap();
            for w in &pd[..n] {
                mem.insert(w.at_mc, w.value);
            }
        }
        for w in ma.into_iter().chain(mb) {
            mem.insert(w.at_mc, w.value);
        }
        let mut read = |addr| mem.get(&addr).copied().unwrap_or(0);
        assert_eq!(translate(a.pd_mc, va, &mut read).unwrap().0, FB + 0x4000);
        assert_eq!(translate(b.pd_mc, va, &mut read).unwrap().0, FB + 0x8000);
        assert_eq!(translate(a.pd_mc, va + PAGE, &mut read), None);
        let u = a.unmap(va, PAGE, false, &mut ma).unwrap();
        for w in &ma[..u] {
            mem.insert(w.at_mc, w.value);
        }
        let mut read = |addr| mem.get(&addr).copied().unwrap_or(0);
        assert_eq!(translate(a.pd_mc, va, &mut read), None);
        assert_eq!(translate(b.pd_mc, va, &mut read).unwrap().0, FB + 0x8000);
    }

    #[test]
    fn crossing_into_reserved_window_does_not_partially_change_tables() {
        let v = vm();
        let start = v.window().0 - PAGE;
        let sentinel = Write {
            at_mc: 0xdead,
            value: 0xbeef,
        };
        let mut out = [sentinel; 2];
        assert_eq!(
            v.map(
                start,
                2 * PAGE,
                Backing::Vram { mc: FB },
                Access::RW,
                &mut out
            ),
            Err(VmError::NoTable)
        );
        assert_eq!(out, [sentinel; 2]);
        assert_eq!(
            v.unmap(start, 2 * PAGE, false, &mut out),
            Err(VmError::NoTable)
        );
        assert_eq!(out, [sentinel; 2]);
    }

    #[test]
    fn rejects_bad_ranges() {
        let v = vm();
        let mut w = [Write { at_mc: 0, value: 0 }; 4];
        let b = Backing::Vram { mc: FB };
        assert_eq!(
            v.map(0x1000, PAGE, b, Access::RW, &mut w),
            Err(VmError::Range)
        );
        assert_eq!(
            v.map(0x1_0000_0800, PAGE, b, Access::RW, &mut w),
            Err(VmError::Alignment)
        );
        assert_eq!(
            v.map(0x2_0000_0000, PAGE, b, Access::RW, &mut w),
            Err(VmError::NoTable)
        );
        assert_eq!(
            Vm::with_tables(0, FB, FB + PD_BYTES, 0, 1),
            Err(VmError::Range),
            "VMID 0 es la GART del kernel"
        );
        assert_eq!(
            Vm::with_tables(1, PD, PD + PAGE, 0, 1),
            Err(VmError::Range),
            "tabla dentro del directorio"
        );
    }
}
