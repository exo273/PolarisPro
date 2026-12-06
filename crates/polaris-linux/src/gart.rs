// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! GART VMID 0 de GMC8: tabla de PTE en VRAM, páginas del host por IOVA.

use polaris_atombios::atom::Card;
use polaris_regs::gmc_8_1::{fields as f, mm as m};

use crate::{
    rings::{HostMem, RingLayout, RING_BYTES},
    smu_load::{flush_hdp, invalidate_hdp, wait_for, Vram, PAGE, TIMEOUT_US},
};

/// Ventana de 2 MiB en el último GiB bajo el límite de 40 bits, fuera de VRAM.
/// `amdgpu_gmc_gart_location(BEST_FIT)` sitúa la apertura de Polaris10 aquí.
pub const GART_START: u64 = 0xff_0000_0000;
pub const GART_BYTES: u64 = 2 * 1024 * 1024;
pub const TABLE_BYTES: u64 = GART_BYTES / PAGE * 8;
/// VRAM reservada: PTE más una página dummy para fallos (nunca se desmapea en la corrida).
pub const TABLE_RESERVE: u64 = TABLE_BYTES + PAGE;
/// amdgpu_ttm_tt_pte_flags: VALID|SYSTEM|SNOOPED|EXECUTABLE|READABLE|WRITEABLE.
pub const PTE_SYSTEM_RW: u64 = 0x77;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GartError {
    Alignment,
    PhysicalAddress,
}

/// Tabla en VRAM, ventana GART en dirección GPU y página del host por IOVA.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GartLayout {
    pub table_mc: u64,
    pub gpu_page: u64,
    pub iova: u64,
    pub pte_index: u64,
}

impl GartLayout {
    pub fn new(table_vram: u64, fb_mc_base: u64, iova: u64) -> Result<Self, GartError> {
        if !table_vram.is_multiple_of(PAGE)
            || !fb_mc_base.is_multiple_of(PAGE)
            || !iova.is_multiple_of(PAGE)
        {
            return Err(GartError::Alignment);
        }
        if iova >= (1 << 40) {
            return Err(GartError::PhysicalAddress);
        }
        let gpu_page = GART_START;
        Ok(Self {
            table_mc: fb_mc_base + table_vram,
            gpu_page,
            iova,
            pte_index: 0,
        })
    }
    pub fn pte_value(&self) -> u64 {
        self.iova | PTE_SYSTEM_RW
    }
    pub fn table_entry_offset(&self) -> u64 {
        self.pte_index * 8
    }
}

/// Guarda la tabla en VRAM y configura VMID0 siguiendo `gmc_v8_0_gart_enable`.
/// La IOVA debe permanecer mapeada por VFIO mientras la GART esté habilitada.
pub fn enable(c: &mut dyn Card, g: &GartLayout) -> Result<(), GartError> {
    if g.iova >= (1 << 40) || !g.iova.is_multiple_of(PAGE) || !g.table_mc.is_multiple_of(PAGE) {
        return Err(GartError::Alignment);
    }
    let fb = crate::smu_load::vram_mc_base(c);
    if g.table_mc < fb || g.table_mc + TABLE_BYTES + PAGE > fb + (8 << 30) {
        return Err(GartError::PhysicalAddress);
    }
    let mut vram = Vram::new();
    let base = g.table_mc - fb;
    // Página de fallo real, distinta de la tabla: las entradas inválidas no pueden
    // apuntar por defecto al primer PTE del mismo buffer.
    vram.write32(c, base + TABLE_BYTES, 0);
    for off in (0..TABLE_BYTES).step_by(4) {
        vram.write32(c, base + off, 0);
    }
    vram.write32(c, base + g.table_entry_offset(), g.pte_value() as u32);
    vram.write32(
        c,
        base + g.table_entry_offset() + 4,
        (g.pte_value() >> 32) as u32,
    );
    flush_hdp(c);
    let l1 = c.reg_read(m::MC_VM_MX_L1_TLB_CNTL);
    let l1 = f::MC_VM_MX_L1_TLB_CNTL::ENABLE_L1_TLB.set(l1, 1);
    let l1 = f::MC_VM_MX_L1_TLB_CNTL::ENABLE_L1_FRAGMENT_PROCESSING.set(l1, 1);
    let l1 = f::MC_VM_MX_L1_TLB_CNTL::SYSTEM_ACCESS_MODE.set(l1, 3);
    let l1 = f::MC_VM_MX_L1_TLB_CNTL::ENABLE_ADVANCED_DRIVER_MODEL.set(l1, 1);
    c.reg_write(
        m::MC_VM_MX_L1_TLB_CNTL,
        f::MC_VM_MX_L1_TLB_CNTL::SYSTEM_APERTURE_UNMAPPED_ACCESS.set(l1, 0),
    );
    let l2 = c.reg_read(m::VM_L2_CNTL);
    let l2 = f::VM_L2_CNTL::ENABLE_L2_CACHE.set(l2, 1);
    let l2 = f::VM_L2_CNTL::ENABLE_L2_FRAGMENT_PROCESSING.set(l2, 1);
    let l2 = f::VM_L2_CNTL::ENABLE_L2_PTE_CACHE_LRU_UPDATE_BY_WRITE.set(l2, 1);
    let l2 = f::VM_L2_CNTL::ENABLE_L2_PDE0_CACHE_LRU_UPDATE_BY_WRITE.set(l2, 1);
    let l2 = f::VM_L2_CNTL::EFFECTIVE_L2_QUEUE_SIZE.set(l2, 7);
    let l2 = f::VM_L2_CNTL::CONTEXT1_IDENTITY_ACCESS_MODE.set(l2, 1);
    c.reg_write(
        m::VM_L2_CNTL,
        f::VM_L2_CNTL::ENABLE_DEFAULT_PAGE_OUT_TO_SYSTEM_MEMORY.set(l2, 1),
    );
    let l2b = c.reg_read(m::VM_L2_CNTL2);
    let l2b = f::VM_L2_CNTL2::INVALIDATE_ALL_L1_TLBS.set(l2b, 1);
    c.reg_write(
        m::VM_L2_CNTL2,
        f::VM_L2_CNTL2::INVALIDATE_L2_CACHE.set(l2b, 1),
    );
    c.reg_write(
        m::VM_CONTEXT0_PAGE_TABLE_START_ADDR,
        (GART_START >> 12) as u32,
    );
    c.reg_write(
        m::VM_CONTEXT0_PAGE_TABLE_END_ADDR,
        ((GART_START + GART_BYTES - 1) >> 12) as u32,
    );
    c.reg_write(
        m::VM_CONTEXT0_PAGE_TABLE_BASE_ADDR,
        (g.table_mc >> 12) as u32,
    );
    c.reg_write(
        m::VM_CONTEXT0_PROTECTION_FAULT_DEFAULT_ADDR,
        ((g.table_mc + TABLE_BYTES) >> 12) as u32,
    );
    c.reg_write(m::VM_CONTEXT0_CNTL2, 0);
    let ctrl = c.reg_read(m::VM_CONTEXT0_CNTL);
    let ctrl = f::VM_CONTEXT0_CNTL::PAGE_TABLE_DEPTH.set(ctrl, 0);
    let ctrl = f::VM_CONTEXT0_CNTL::RANGE_PROTECTION_FAULT_ENABLE_DEFAULT.set(ctrl, 1);
    c.reg_write(
        m::VM_CONTEXT0_CNTL,
        f::VM_CONTEXT0_CNTL::ENABLE_CONTEXT.set(ctrl, 1),
    );
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1);
    Ok(())
}

/// Publica otra página host dentro de la misma ventana GART. La GART debe estar
/// habilitada y la IOVA debe seguir mapeada hasta después de `disable`.
pub fn map_host_page(
    c: &mut dyn Card,
    g: &GartLayout,
    pte_index: u64,
    iova: u64,
) -> Result<(), GartError> {
    if pte_index >= GART_BYTES / PAGE || !iova.is_multiple_of(PAGE) {
        return Err(GartError::Alignment);
    }
    if iova >= (1 << 40) {
        return Err(GartError::PhysicalAddress);
    }
    let fb = crate::smu_load::vram_mc_base(c);
    if g.table_mc < fb || g.table_mc + TABLE_BYTES + PAGE > fb + (8 << 30) {
        return Err(GartError::PhysicalAddress);
    }
    let pte = iova | PTE_SYSTEM_RW;
    let at = g.table_mc - fb + pte_index * 8;
    let mut vram = Vram::new();
    vram.write32(c, at, pte as u32);
    vram.write32(c, at + 4, (pte >> 32) as u32);
    flush_hdp(c);
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1);
    Ok(())
}

/// Lee exactamente `bytes` desde una dirección GART mediante SDMA0 y los
/// compara con el respaldo host. Es un control previo a RUN_LIST: probar los
/// mismos dwords que el MEC debe buscar, sin afirmar que el MEC ya los leyó.
/// SDMA y su RPTR reportado viven en VRAM; el sondeo no depende de MMIO del MEC.
#[allow(clippy::too_many_arguments)]
pub fn readback_matches(
    c: &mut dyn Card,
    l: &RingLayout,
    gpu_addr: u64,
    host: &dyn HostMem,
    host_offset: usize,
    bytes: usize,
    scratch_vram: u64,
    step: &mut dyn FnMut(&str),
) -> Result<(), String> {
    use polaris_pm4::{sdma, Stream};
    use polaris_regs::oss_3_0::{fields as sf, mm as o};

    if bytes == 0
        || !bytes.is_multiple_of(4)
        || bytes > PAGE as usize
        || gpu_addr & 3 != 0
        || host_offset & 3 != 0
        || host_offset
            .checked_add(bytes)
            .is_none_or(|end| end > host.len())
        || !scratch_vram.is_multiple_of(PAGE)
        || scratch_vram < l.end
        || scratch_vram + bytes as u64 > 8 << 30
        || !(GART_START..GART_START + GART_BYTES).contains(&gpu_addr)
        || gpu_addr + bytes as u64 > GART_START + GART_BYTES
    {
        return Err("layout del control de lectura GART inválido".into());
    }
    step("GART readback: SDMA lee la dirección GART y escribe RPTR en VRAM");
    let fb = l.mc_base;
    let mut vram = Vram::new();
    let nop_bytes: Vec<u8> = (0..RING_BYTES / 4)
        .flat_map(|_| sdma::RING_NOP.to_le_bytes())
        .collect();
    vram.write_bytes(c, l.sdma_ring, &nop_bytes);
    for i in 0..bytes / 4 {
        // Si SDMA no copia, el destino no puede coincidir por accidente con
        // el respaldo esperado. Un fence sin el side effect queda detectado.
        let sentinel = !host.read32(host_offset + i * 4);
        vram.write32(c, scratch_vram + i as u64 * 4, sentinel);
    }
    vram.write32(c, l.wb, 0);
    let mut ring = [sdma::RING_NOP; 16];
    let mut stream = Stream::new(&mut ring);
    sdma::copy_linear(&mut stream, gpu_addr, fb + scratch_vram, bytes as u32)
        .map_err(|_| "COPY_LINEAR del control GART no cabe".to_string())?;
    sdma::fence(&mut stream, fb + l.wb + 16, 0x4741_5254, false)
        .map_err(|_| "fence del control GART no cabe".to_string())?;
    let packet: Vec<u8> = ring.iter().flat_map(|w| w.to_le_bytes()).collect();
    vram.write_bytes(c, l.sdma_ring, &packet);
    flush_hdp(c);
    crate::rings::sdma_start(c, l, 0, false, false, step);
    let f32 = c.reg_read(o::SDMA0_F32_CNTL);
    c.reg_write(o::SDMA0_F32_CNTL, sf::SDMA0_F32_CNTL::HALT.set(f32, 0));
    c.reg_write(o::SDMA0_GFX_RB_WPTR, ring.len() as u32 * 4);
    let elapsed = wait_for(c, TIMEOUT_US, |c| {
        invalidate_hdp(c);
        Vram::new().read32(c, l.wb + 16) == 0x4741_5254
    });
    if elapsed.is_none() {
        crate::rings::sdma_halt_write_only(c);
        return Err("SDMA no confirmó la lectura GART del IB".into());
    }
    crate::rings::sdma_halt(c);
    invalidate_hdp(c);
    for i in 0..bytes / 4 {
        let observed = Vram::new().read32(c, scratch_vram + i as u64 * 4);
        let expected = host.read32(host_offset + i * 4);
        if observed != expected {
            return Err(format!(
                "readback GART/host distinto en dword {i}: GPU {observed:#x}, host {expected:#x}"
            ));
        }
    }
    Ok(())
}

/// Apaga VM_CONTEXT0 e invalida la TLB: hay que llamarlo antes de desmapear de la
/// IOMMU la página a la que apunta la PTE.
pub fn disable(c: &mut dyn Card) {
    // Sólo escrituras: si un motor dejó la GPU en mal estado, una lectura MMIO
    // de read-modify-write podría no completarse y bloquear la corrida.
    c.reg_write(m::VM_CONTEXT0_CNTL, 0);
    c.reg_write(m::VM_INVALIDATE_REQUEST, 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_gpu::{FakeGpu, MC_BASE};

    #[test]
    fn readback_translates_the_ib_gart_address_before_runlist() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let host = g.host_mem(0x4000_0000, 0x4000);
        let layout = GartLayout::new(0x1280_0000, MC_BASE, host.bus_addr()).unwrap();
        enable(&mut g, &layout).unwrap();
        map_host_page(&mut g, &layout, 1, host.bus_addr() + PAGE).unwrap();
        let words = [0x4b49_5121, 0x524c_494e, 0xc001_0006];
        for (i, word) in words.iter().enumerate() {
            host.write32(PAGE as usize + i * 4, *word);
        }
        readback_matches(
            &mut g,
            &l,
            GART_START + PAGE,
            &host,
            PAGE as usize,
            words.len() * 4,
            l.end,
            &mut |_| {},
        )
        .unwrap();
        for (i, word) in words.iter().enumerate() {
            assert_eq!(g.vram_bytes(l.end + i as u64 * 4, 4), word.to_le_bytes());
        }
    }

    #[test]
    fn readback_does_not_accept_another_page_or_stale_destination_data() {
        let mut g = FakeGpu::new();
        let l = RingLayout::new(0x800_0000, MC_BASE);
        let host = g.host_mem(0x4000_0000, 0x4000);
        let layout = GartLayout::new(0x1280_0000, MC_BASE, host.bus_addr()).unwrap();
        enable(&mut g, &layout).unwrap();
        map_host_page(&mut g, &layout, 1, host.bus_addr() + PAGE).unwrap();
        host.write32(PAGE as usize, 0x4b49_5121);
        g.sdma_skips_copies.set(true);
        let error = readback_matches(
            &mut g,
            &l,
            GART_START + PAGE,
            &host,
            PAGE as usize,
            4,
            l.end,
            &mut |_| {},
        )
        .unwrap_err();
        assert!(error.contains("GART/host"), "{error}");
        g.sdma_skips_copies.set(false);
        let error =
            readback_matches(&mut g, &l, GART_START, &host, 0, 4, l.end, &mut |_| {}).unwrap_err();
        assert!(error.contains("GART/host"), "{error}");
        let error = readback_matches(
            &mut g,
            &l,
            GART_START + PAGE,
            &host,
            PAGE as usize,
            0,
            l.end,
            &mut |_| {},
        )
        .unwrap_err();
        assert!(error.contains("layout"));
        let error = readback_matches(
            &mut g,
            &l,
            GART_START + PAGE,
            &host,
            PAGE as usize + 1,
            4,
            l.end,
            &mut |_| {},
        )
        .unwrap_err();
        assert!(error.contains("layout"));
    }
}
