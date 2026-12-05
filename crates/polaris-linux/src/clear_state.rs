// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Clear state de GFX8/VI (Linux v6.12 `gfx_v8_0_cp_gfx_start`).
//!
//! Construye el CSB (912 dwords) y SET_BASE (4); no arranca el CP ni publica WPTR.
//! El caller debe obtener ambos PA_SC_RASTER_CONFIG del hardware, reservar al menos
//! 916 dwords libres en el anillo de 1024 y hacer flush HDP antes de publicar WPTR.

use polaris_atombios::atom::Card;
use polaris_pm4::{gfx, Full, Stream};
use polaris_regs::gfx_8_0;

use crate::smu_load::Vram;

/// Tamaño del bloque de estado (sin inicialización de particiones CE).
pub const CSB_DW: usize = 912;
/// Bloque completo que `gfx_v8_0_cp_gfx_start` deposita en el anillo.
pub const CLEAR_STATE_DW: usize = CSB_DW + 4;

// Valores literales de los siete arrays de clearstate_vi.h (Linux v6.12),
// little-endian. La cabecera C se conserva para contrastarlos en los tests.
const VALUES: &[u8; 885 * 4] = include_bytes!("clearstate_vi.bin");
const EXTENTS: [(u32, usize); 7] = [
    (0xa000, 212),
    (0xa0d6, 274),
    (0xa1f5, 6),
    (0xa200, 157),
    (0xa2a0, 2),
    (0xa2a3, 1),
    (0xa2a5, 233),
];

/// Emite la secuencia exacta del CP en un Stream; falla sin escribir nada si no cabe.
/// `raster_config` y `raster_config_1` son valores de hardware, no defaults.
pub fn emit(s: &mut Stream<'_>, raster_config: u32, raster_config_1: u32) -> Result<(), Full> {
    if s.capacity() - s.len() < CLEAR_STATE_DW {
        return Err(Full);
    }
    s.emit(&[
        gfx::packet3(0x4a, 0),
        2 << 28,
        gfx::packet3(0x28, 1),
        0x8000_0000,
        0x8000_0000,
    ])?;
    let mut cursor = 0;
    for (reg, count) in EXTENTS {
        s.emit(&[gfx::packet3(0x69, count as u32), reg - 0xa000])?;
        for bytes in VALUES[cursor..cursor + count * 4].as_chunks::<4>().0 {
            s.emit(&[u32::from_le_bytes(*bytes)])?;
        }
        cursor += count * 4;
    }
    s.emit(&[
        gfx::packet3(0x69, 2),
        gfx_8_0::mm::PA_SC_RASTER_CONFIG - 0xa000,
        raster_config,
        raster_config_1,
        gfx::packet3(0x4a, 0),
        3 << 28,
        gfx::packet3(0x12, 0),
        0,
        gfx::packet3(0x11, 2),
        3,
        0x8000,
        0x8000,
    ])
}

/// Construye los 916 dwords para un anillo de 4 KiB; no los publica.
pub fn build(raster_config: u32, raster_config_1: u32) -> [u32; CLEAR_STATE_DW] {
    let mut out = [0; CLEAR_STATE_DW];
    let mut stream = Stream::new(&mut out);
    emit(&mut stream, raster_config, raster_config_1).expect("capacidad fija de 916 dwords");
    out
}

/// Escribe la secuencia en VRAM (offset en bytes desde MC_VM_FB_LOCATION).
/// Se debe llamar con el CP parado; el caller hace `flush_hdp`, lo arranca,
/// publica WPTR en dwords y espera su avance antes de usar/reutilizar el anillo.
pub fn write_to_vram(c: &mut dyn Card, vram_offset: u64, raster_config: u32, raster_config_1: u32) {
    let words = build(raster_config, raster_config_1);
    let mut vram = Vram::new();
    for (i, &word) in words.iter().enumerate() {
        vram.write32(c, vram_offset + i as u64 * 4, word);
    }
}

/// `PA_SC_RASTER_CONFIG`/`_1` de Polaris10 (`gfx_v8_0_raster_config`) si los 8 RB
/// (4 SE x 2) están activos, como en `gfx_v8_0_setup_rb`. Con RB recortados amdgpu
/// usa `write_harvested_raster_configs`, que no está portado: devuelve la máscara
/// de RB activos en `Err` para no emitir una configuración inventada.
pub fn polaris10_raster_config(c: &mut dyn Card) -> Result<(u32, u32), u32> {
    use gfx_8_0::{fields::GRBM_GFX_INDEX as gi, mm as g};
    const SE: u32 = 4;
    const RB_PER_SE: u32 = 2;
    let mut active = 0u32;
    for se in 0..SE {
        // gfx_v8_0_select_se_sh(se, sh 0, instancia en difusión).
        let sel = gi::INSTANCE_BROADCAST_WRITES.set(gi::SE_INDEX.set(0, se), 1);
        c.reg_write(g::GRBM_GFX_INDEX, sel);
        let data = c.reg_read(g::CC_RB_BACKEND_DISABLE) | c.reg_read(g::GC_USER_RB_BACKEND_DISABLE);
        let disabled = (data >> 16) & 0xff;
        active |= (!disabled & ((1 << RB_PER_SE) - 1)) << (se * RB_PER_SE);
    }
    c.reg_write(g::GRBM_GFX_INDEX, 0xe000_0000);
    if active != 0xff {
        return Err(active);
    }
    // RB_MAP_PKR0(2) | RB_XSEL2(1) | SE_MAP(2) | SE_XSEL(1) | SE_YSEL(1)
    let rconf = 2 | (1 << 4) | (2 << 24) | (1 << 26) | (1 << 28);
    // SE_PAIR_MAP(2) | SE_PAIR_XSEL(2) | SE_PAIR_YSEL(2)
    let rconf1 = 2 | (2 << 2) | (2 << 4);
    Ok((rconf, rconf1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_gpu::FakeGpu;

    #[test]
    fn full_polaris10_gets_amdgpu_raster_config() {
        let mut g = FakeGpu::new();
        assert_eq!(polaris10_raster_config(&mut g), Ok((0x1600_0012, 0x2a)));
        assert_eq!(g.reg(gfx_8_0::mm::GRBM_GFX_INDEX), 0xe000_0000);
    }

    #[test]
    fn harvested_rbs_are_refused_not_guessed() {
        let mut g = FakeGpu::new();
        // RB1 deshabilitado en todos los SE.
        g.regs.insert(gfx_8_0::mm::CC_RB_BACKEND_DISABLE, 0x2 << 16);
        assert_eq!(polaris10_raster_config(&mut g), Err(0x55));
    }
}
