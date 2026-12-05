// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Prueba contra la VBIOS real de la Sapphire Nitro+ RX 580 8 GB (113-3E366DU-S4Y).
//!
//! La ROM no se versiona: se vuelca con `python3 tools/dump-vbios.py`. Sin ella,
//! o si es de otra tarjeta, la prueba se salta. Los valores esperados salen de
//! `upp 0.2.4 dump` (implementación independiente) sobre la misma ROM.
use polaris_atombios::powerplay::PowerPlay;
use polaris_atombios::AtomBios;

fn rom() -> Option<Vec<u8>> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/vbios/polaris.rom"
    );
    let image = std::fs::read(path).ok()?;
    let ours = AtomBios::new(&image).ok()?.subsystem().ok()? == (0x1da2, 0xe366);
    if !ours {
        eprintln!("ROM de otra tarjeta; se salta");
    }
    ours.then_some(image)
}

#[test]
fn powerplay_matches_upp() {
    let Some(image) = rom() else {
        eprintln!("sin target/vbios/polaris.rom; se salta");
        return;
    };
    let bios = AtomBios::new(&image).unwrap();
    let pp = PowerPlay::new(&bios).unwrap();
    assert_eq!(
        (pp.header.size, pp.header.format_rev, pp.header.content_rev),
        (833, 7, 1)
    );
    assert_eq!((pp.golden_pp_id, pp.golden_revision), (1742, 10500));
    assert_eq!(pp.platform_caps, 16_941_056);
    assert_eq!(
        (pp.max_od_engine_clock, pp.max_od_memory_clock),
        (200_000, 225_000)
    );
    assert_eq!(pp.power_control_limit, 50);

    let sclk: Vec<_> = pp
        .sclk_levels()
        .unwrap()
        .iter()
        .map(|l| l.unwrap())
        .collect();
    let clocks: Vec<u32> = sclk.iter().map(|l| l.sclk).collect();
    assert_eq!(
        clocks,
        [30000, 75100, 104800, 115800, 124000, 130900, 136400, 141100]
    );
    let vdd: Vec<u8> = sclk.iter().map(|l| l.vddc_index).collect();
    assert_eq!(vdd, [0, 1, 2, 3, 4, 5, 6, 7]);
    // CKSVOffsetandDisable = 128 solo en el nivel 0: Linux lo marca deshabilitado.
    let enabled: Vec<bool> = sclk.iter().map(|l| l.enabled).collect();
    assert_eq!(enabled, [false, true, true, true, true, true, true, true]);
    assert!(sclk.iter().all(|l| l.sclk_offset == Some(0)));

    let mclk: Vec<_> = pp
        .mclk_levels()
        .unwrap()
        .iter()
        .map(|l| l.unwrap())
        .collect();
    let rows: Vec<(u32, u8, u16, u16)> = mclk
        .iter()
        .map(|l| (l.mclk, l.vddc_index, l.vddci, l.mvdd))
        .collect();
    assert_eq!(
        rows,
        [
            (30000, 0, 800, 1000),
            (100000, 8, 850, 1000),
            (200000, 11, 950, 1000)
        ]
    );

    let vddc: Vec<u16> = pp
        .vddc_lookup()
        .unwrap()
        .iter()
        .map(|v| v.unwrap().vdd)
        .collect();
    assert_eq!(
        vddc,
        [
            750, 0xff02, 0xff03, 0xff04, 0xff05, 0xff06, 0xff07, 0xff08, 800, 850, 900, 950, 1000,
            1050, 1100, 1150
        ]
    );
}

#[test]
fn vram_modules() {
    use polaris_atombios::vram::{vendor_name, MemoryType, VramInfo};
    let Some(image) = rom() else { return };
    let bios = AtomBios::new(&image).unwrap();
    let vram = VramInfo::new(&bios).unwrap();
    assert_eq!((vram.module_count, vram.module_version), (3, 8));
    let modules: Vec<_> = vram.modules().map(|m| m.unwrap()).collect();
    let parts: Vec<(&str, &str)> = modules
        .iter()
        .map(|m| (vendor_name(m.vendor_id), m.part_number))
        .collect();
    // Los números de parte coinciden con los fabricantes: K4G = Samsung, H5GQ = Hynix.
    assert_eq!(parts[1], ("Samsung", "K4G80325FB"));
    assert_eq!(parts[2], ("Hynix", "H5GQ8H24MJR"));
    assert_eq!(parts[0].1, "");
    // La misma ROM sirve a tarjetas con distinta memoria: elige BIOS_SCRATCH_4[23:16].
    assert_eq!(
        vram.installed(0x0001_0000).unwrap().part_number,
        "K4G80325FB"
    );
    assert_eq!(
        vram.installed(0x0002_0000).unwrap().part_number,
        "H5GQ8H24MJR"
    );
    assert!(vram.installed(0x0003_0000).is_err());
    for m in &modules {
        assert_eq!(m.memory_type, MemoryType::Gddr5);
        // 8192 MB, igual que VRAM,totalMB en IOKit.
        assert_eq!(m.memory_size_mb, 8192);
    }
}

#[test]
fn display_paths() {
    use polaris_atombios::object::{connector_name, encoder_name, ObjectTable};
    let Some(image) = rom() else { return };
    let bios = AtomBios::new(&image).unwrap();
    let objects = ObjectTable::new(&bios).unwrap();
    let paths: Vec<_> = objects.paths().map(|p| p.unwrap()).collect();
    let rows: Vec<(u16, &str, u8, &str)> = paths
        .iter()
        .map(|p| {
            assert_eq!(p.graphic_count, 1);
            let enc = p.graphic(0).unwrap();
            (
                p.device_tag,
                connector_name(p.connector.id()),
                p.connector.instance(),
                encoder_name(enc.id()),
            )
        })
        .collect();
    // Las salidas físicas de la Nitro+ RX 580: 2 DP, 2 HDMI, 1 DVI-D.
    assert_eq!(
        rows,
        [
            (0x0008, "DisplayPort", 1, "UNIPHY2"),
            (0x0080, "DisplayPort", 2, "UNIPHY2"),
            (0x0200, "HDMI tipo A", 1, "UNIPHY1"),
            (0x0400, "HDMI tipo A", 2, "UNIPHY1"),
            (0x0800, "DVI-D dual link", 1, "UNIPHY"),
        ]
    );
    // usDeviceSupport es la unión de los tags de las rutas.
    assert_eq!(
        objects.device_support,
        paths.iter().fold(0, |acc, p| acc | p.device_tag)
    );
}

#[test]
fn every_command_table_decodes() {
    use polaris_atombios::atom::{decode, Interpreter, COMMAND_TABLES};
    let Some(image) = rom() else { return };
    let mut scratch = vec![0u32; 5 * 1024];
    let it = Interpreter::new(&image, &mut scratch).unwrap();
    let mut tables = 0;
    for idx in 0..COMMAND_TABLES {
        let base = it.table_offset(idx).unwrap();
        if base == 0 {
            continue;
        }
        tables += 1;
        // Cada instrucción termina justo al final de la tabla, y todo salto cae al
        // comienzo de una instrucción: las longitudes del decodificador son correctas.
        let w = decode::walk(it.rom(), base).unwrap_or_else(|e| panic!("tabla {idx}: {e:?}"));
        assert_eq!(w.bad_jumps, 0, "tabla {idx}");
        assert_eq!(w.unimplemented, 0, "tabla {idx}");
    }
    assert_eq!(tables, 61);
}

#[test]
fn asic_init_runs_until_it_waits_for_hardware() {
    use polaris_atombios::atom::{Card, ExecError, Interpreter};
    let Some(image) = rom() else { return };
    // Sin GPU nada cambia solo: ASIC_Init termina esperando un bit de estado.
    struct Zeros(u64);
    impl Card for Zeros {
        fn reg_read(&mut self, _: u32) -> u32 {
            0
        }
        fn reg_write(&mut self, _: u32, _: u32) {
            self.0 += 1;
        }
        fn delay_us(&mut self, _: u32) {}
    }
    let mut scratch = vec![0u32; 5 * 1024];
    let mut it = Interpreter::new(&image, &mut scratch).unwrap();
    it.max_ops = 200_000;
    let mut card = Zeros(0);
    let r = it.asic_init(&mut card);
    assert!(matches!(r, Err(ExecError::TooManyOps(_))), "{r:?}");
    assert!(card.0 > 0);
    assert_eq!(it.warnings, Default::default());
}

#[test]
fn pcie_table_and_ulv() {
    let Some(image) = rom() else { return };
    let bios = AtomBios::new(&image).unwrap();
    let pp = PowerPlay::new(&bios).unwrap();
    // usUlvVoltageOffset = 25 mV.
    assert_eq!(pp.ulv_voltage_offset, 25);
    let pcie = pp.pcie_table().unwrap().unwrap();
    assert_eq!(pcie.revision, 1);
    let rows: Vec<(u8, u8, u32)> = pcie
        .iter()
        .map(|l| l.unwrap())
        .map(|l| (l.gen_speed, l.lane_width, l.pcie_sclk))
        .collect();
    // Entrada 0 = ULV; después Gen1 x16 y Gen3 x16. Esta ROM no trae reloj del BIF.
    assert_eq!(rows, [(0, 16, 0), (0, 16, 0), (2, 16, 0)]);
}

#[test]
fn fan_thermal_and_powertune() {
    let Some(image) = rom() else { return };
    let bios = AtomBios::new(&image).unwrap();
    let pp = PowerPlay::new(&bios).unwrap();
    let f = pp.fan_table().unwrap().unwrap();
    // Revisión 9: ATOM_Polaris_Fan_Table.
    assert_eq!((f.revision, f.t_hyst), (9, 3));
    assert_eq!(
        (f.t_min, f.t_med, f.t_high, f.t_max),
        (4000, 6500, 8500, 10900)
    );
    assert_eq!((f.pwm_min, f.pwm_med, f.pwm_high), (2000, 4000, 6000));
    assert_eq!(
        (f.minimum_pwm_limit, f.min_fan_sclk_acoustic_limit),
        (18, 141_100)
    );
    let t = pp.thermal_controller().unwrap().unwrap();
    assert!(!t.no_fan());
    assert_eq!(pp.clock_stretch_amount().unwrap(), 2);
}

/// Fase 4: lo que `polaris10_init_smc_table` lee de la ROM además de los niveles.
#[test]
fn dpm_inputs() {
    use polaris_atombios::powerplay::{MmLevel, PowerTune};
    let Some(image) = rom() else { return };
    let bios = AtomBios::new(&image).unwrap();
    let pp = PowerPlay::new(&bios).unwrap();
    let pt = pp.power_tune().unwrap().unwrap();
    assert_eq!(
        pt,
        PowerTune {
            revision: 4,
            tdp: 180,
            tdc: 148,
            low_cac_leakage: 0,
            high_cac_leakage: 0,
            maximum_power_delivery_limit: 175,
            tj_max: 87,
            data_set_id: 0,
            software_shutdown_temp: 91,
            clock_stretch_amount: 2,
            temperature_limit_hotspot: 105,
            cks_ldo_refsel: 6,
        }
    );
    let mm: Vec<MmLevel> = pp
        .mm_levels()
        .unwrap()
        .unwrap()
        .iter()
        .map(|m| m.unwrap())
        .collect();
    assert_eq!(mm.len(), 8);
    assert_eq!(
        (
            mm[0].vddc_index,
            mm[0].dclk,
            mm[0].vclk,
            mm[0].eclk,
            mm[0].samclk
        ),
        (8, 58000, 75000, 63000, 57000)
    );
    assert_eq!(mm[7].vddc_index, 15);
    assert_eq!(pp.vrhot_sclk_level().unwrap(), Some(1));
    let fan = pp.fan_extra().unwrap().unwrap();
    assert_eq!(
        (
            fan.output_sensitivity,
            fan.rpm_max,
            fan.gain_edge,
            fan.gain_hotspot
        ),
        (4836, 2280, 120, 120)
    );
    assert_eq!(
        (fan.zero_rpm, fan.stop_temperature, fan.start_temperature),
        (1, 46, 54)
    );
}

#[test]
fn gpio_pins_and_avfs() {
    use polaris_atombios::smu74::dpm::{avfs, gpio_pin_shift};
    let Some(image) = rom() else { return };
    let bios = AtomBios::new(&image).unwrap();
    // VDDC_VRHOT_GPIO_PINID: bit 5. Sin pin de AC/DC ni de salida térmica.
    assert_eq!(gpio_pin_shift(&bios, 61).unwrap(), Some(5));
    assert_eq!(gpio_pin_shift(&bios, 60).unwrap(), None);
    assert_eq!(gpio_pin_shift(&bios, 65).unwrap(), None);
    let a = avfs(&bios).unwrap();
    assert_eq!(
        (a.cks_on_a0, a.cks_on_a1, a.cks_on_a2),
        (0, 0x30df3, 0xfffe_607f)
    );
    assert_eq!(
        (a.fuse_on_m1, a.fuse_on_m2, a.fuse_on_b),
        (0, 0x8a, 0xffff_ffeb)
    );
    assert_eq!(a.max_voltage, 0x12c0);
    assert_eq!(
        (
            a.enable_vdroop_off,
            a.enable_vdroop_on,
            a.enable_fuse_off,
            a.enable_fuse_on
        ),
        (0, 1, 0, 1)
    );
}
