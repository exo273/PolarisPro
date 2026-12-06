# Phase 4: PowerPlay

[Roadmap](roadmap.md) · [Technical plan](plan.md) · [Phase 3](phase-3.md)

amdgpu builds the SMC state table (`SMU74_Discrete_DpmTable`, 0x75c bytes) from the VBIOS and copies it to SMC RAM. Phase 4 builds the same table in Rust. Checking it does not require VFIO: read the table left by amdgpu.

## How it compares

1. In the live environment with amdgpu loaded, `polaris-smcdump` reads the SMC firmware header (0x20000) and copies the table region through `SMC_RAM_END` (0x40000), not the firmware code. It runs from `tools/polaris-linux.sh`.
2. On the Mac, each table section built in Rust is compared against those bytes.

The SMC is big-endian. `amdgpu_regs_smc` returns each dword as-is; reverse each dword to recover SMC memory order (`smu74::smc_bytes_from_dump`).

## Reading VBIOS and comparing with hardware

PowerPlay tables are calculated from the VBIOS. Card-dependent fields (EVV voltage, fan registers, memory type) come from the Linux dump. On the RX 580 Nitro+, `scripts/revisar-linux.sh` compared `sclk-pll`, `pp-levels`, `pp-link` and `pp-tables` against amdgpu with no differences in calculated fields. Runtime state fields that Linux changes are reported separately.

| Table part | Source | Code |
|---|---|---|
| `SclkFcwRangeTable` | `SMU_Info` VBIOS v2.1 | `smu74::sclk_ranges` |
| `SclkSetting` of each sclk level | ComputeMemoryEnginePLL command table (60) | `smu74::sclk_setting` |
| Who controls VDDCI and MVDD, VDDCI table | PowerPlay caps, `VoltageObjectInfo` v3.1 | `smu74::voltage::VoltageSetup` |
| `MinVoltage` and `MinMvdd` of each level | PowerPlay dependency tables | `smu74::voltage::min_voltage` |
| `GraphicsLevel` integer (0x38 bytes) | the above + default profile | `smu74::levels::graphics_level` |
| `MemoryLevel` integer (0x18 bytes) | the above + profile according to the bus | `smu74::levels::memory_level` |
| `LinkLevel` (0x10 bytes each) and `LinkLevelCount` | PowerPlay PCIe table + PCIe capabilities | `smu74::link::link_levels` |
| `Ulv` (0x10 bytes) | `usUlvVoltageOffset` + VDDC Controller SVI2 | `smu74::link::ulv` |
| `ACPILevel` (0x30 bytes) | FirmwareInfo boot sclk | `smu74::acpi::acpi_level` |
| `MemoryACPILevel` (0x18 bytes) | mclk boot FirmwareInfo | `smu74::acpi::memory_acpi_level` |
| `MCArbDramTimingTable` (8 × 4 inputs) | command table DynamicMemorySettings (63) | `smu74::arb::arb_entry` |
| `FanTable` (36 bytes) | PowerPlay fan table + 3 registers | `smu74::fan::fan_table` |
| leakage voltages (EVV) | GetVoltageInfo command table (80) + fuses | `smu74::evv::evv_voltages` |

On the Nitro+, VDDCI uses GPIO with four values (800, 850, 900 and 950 mV). MVDD has no control: the capability is off, so each level uses the boot MVDD, which is 0.

| mclk | VDDC | VDDCI |
|---|---|---|
| 300MHz | 750mV | 800mV |
| 1000MHz | 800mV | 850mV |
| 2000MHz | 950mV | 950mV |

sclk levels 1–7 use leak IDs (0xff02 to 0xff08). amdgpu resolves them with each chip's fuses (EVV). Rust performs the same calculation using fuses collected by `polaris-smcdump`; run `20261203-181949` matched all seven voltages. `pp-levels` also reads those voltages from the SMC table when comparing frequency and memory levels.

Some fields depend on system state rather than VBIOS: active levels, deep sleep, stutter and power-profile hysteresis. `pp-levels` compares them separately as state.

```sh
cargo run -p polaris-atombios --example pp-levels -- target/vbios/polaris.rom \
  /Volumes/Ventoy/polaris/resultados/<date>/smc/0000-02-00.0
```

`VRAM_WIDTH=128` changes memory hysteresis for Polaris cards with a 128-bit bus.

ComputeMemoryEnginePLL only calculates; with the Nitro+ ROM it reads or writes no registers. `sclk_setting` errors if a ROM does either. For 1411 MHz it gives `fcw_int` 56 and `fcw_frac` 0x70a3: 56.44 × 100 MHz / 4 = 1411 MHz.

The ROM contains four of eight possible ranges; amdgpu leaves the rest zero.

```sh
cargo run -p polaris-atombios --example sclk-pll                       # VBIOS only
cargo run -p polaris-atombios --example sclk-pll -- target/vbios/polaris.rom \
  /Volumes/Ventoy/polaris/resultados/<date>/smc/0000-02-00.0          # against SMC
```

Table offsets come from compiling `smu74.h` and `smu74_discrete.h` (MIT) with clang.

## PCIe link, ULV and ACPI

**PCIe.** The PowerPlay PCIe table has one entry per level; the first is ULV, not a level. After those levels, amdgpu adds a boot level (Gen1 at maximum width) that does not count in `LinkLevelCount`. Each level's generation and width are limited by the GPU and the port it is connected to. This does not come from VBIOS: the example receives `PCIE=gpu_gen,gpu_width,port_gen,port_width` (from `LnkCap` in `lspci -vv`, already collected in `collect/.../lspci.txt`).

| Nitro+, Gen3 x16 on Gen3 x16 port | Generation | Lanes |
|---|---|---|
| Level 0 | Gen1 | x16 |
| Level 1 | Gen3 | x16 |
| Boot, with PCIe DPM | Gen1 | x16 |
| Boot, no PCIe DPM (Intel CPU) | Gen3 | x16 |

amdgpu disables PCIe DPM when the host does not support dynamic switching (`amdgpu_device_pcie_dynamic_switching_supported`): Intel CPUs and Ryzen 2000. Without PCIe DPM, boot uses the fastest supported GPU/port mode (`smu7_override_pcie_speed`/`_width`). This machine's Xeon E5-2650 v2 is Intel, so SMC boot is Gen3 x16. `PcieCaps::without_dpm` and `PCIE_DPM=0` reproduce that case; `polaris-linux.sh` records `pcie_dpm` based on CPU.

This matches the live `pp_dpm_pcie`; its "x8" text for Gen1 is a fixed amdgpu string, not the actual width.

Each level carries the BIF clock's DFS divisor (`BifSclkDfs`), calculated by the same VBIOS table 60 in another mode (`smu74::dfs_divider`). This ROM provides no BIF clock (all zero), so all divisors are 127.

**ULV** (ultra-low voltage). VBIOS requests 25 mV below level 0, four 6.25 mV VID steps. `VddcPhase` depends on the regulator: kicker revisions (P20, P21, P30, P31 and Polaris12) take `usLoadLine_PSI` from the VDDC object's SVI2 structure. RX 580 rev e7 is P20 and its regulator gives `VddcPhase` 3. Original RX 470/480 use 0 (`KICKER=0`).

**ACPI.** Use FirmwareInfo boot clocks (300 MHz and 300 MHz), not DPM levels. Boot sclk maps to level 0, which has no leak ID, so everything comes from VBIOS: VDDC 750 mV and VDDCI 800 mV. The memory ACPI level has no activity or throttle, `DownHyst` 100 and sclk activity 30, like amdgpu.

```sh
cargo run -p polaris-atombios --example pp-link -- target/vbios/polaris.rom \
  /Volumes/Ventoy/polaris/resultados/<date>/smc/0000-02-00.0
PCIE=3,16,2,8 KICKER=0 cargo run -p polaris-atombios --example pp-link   # otra placa
```

### Result against amdgpu (CachyOS live, RX 580 Nitro+, 2026-12-03)

The first real SMC dump (`polaris-smcdump`) was compared using `scripts/revisar-linux.sh`:

| Comparison | Result |
|---|---|
| `SclkFcwRangeTable` and `SclkSetting` of all eight levels (`sclk-pll`) | equal |
| `GraphicsLevel` and `MemoryLevel`, VBIOS fields (`pp-levels`) | zero differences |
| `LinkLevel`, `Ulv`, `ACPILevel`, `MemoryACPILevel` (`pp-link`) | zero differences, with PCIe DPM off |

The first pass found the boot PCIe level at Gen3 in SMC versus Gen1 in Rust. The cause was PCIe DPM being disabled on Intel CPUs; that was corrected.

Leakage voltages selected by amdgpu for this chip (EVV):

| ID | 0xff02 | 0xff03 | 0xff04 | 0xff05 | 0xff06 | 0xff07 | 0xff08 |
|---|---|---|---|---|---|---|---|
| mV | 775 | 975 | 1081 | 1175 | 1150 | 1150 | 1150 |

Differing runtime fields were expected: amdgpu had enabled all levels, deep sleep (dividers 3 and 4 at levels 0 and 1) and memory stutter.

## Memory timings, fan and EVV

**Memory timings.** amdgpu does not calculate them: it executes VBIOS table 63 for each sclk/mclk pair and reads the resulting `MC_ARB_DRAM_TIMING`, `MC_ARB_DRAM_TIMING2` and `MC_ARB_BURST_TIME`. On the Nitro+, that table only touches those three registers and reads `BIOS_SCRATCH_4`, so it can run against a mock card. Timings depend on installed memory: Samsung (module 1) differs from Hynix (module 2). The SMC table reserves four mclk columns although only three levels exist.

| Against the SMC of 2026-12-03 | Result |
|---|---|
| 24 entries (8 sclk × 3 mclk), Hynix | equal |

**Fan.** Values come from the PowerPlay fan table (revision 9, Polaris) and three hardware values: `FMAX_DUTY100` (135), the sensor and the reference clock (25 MHz; 100 MHz with `XTALIN_DIVIDE`). These produce the same table as SMC: 40/65/109 °C, slopes 17 and 22, minimum PWM 27, period 156250. `polaris-smcdump` saves those registers in `smc-regs.txt`. Run `20261203-181949` read them from hardware and Rust's calculated table matched SMC.

**EVV.** IDs `0xff02..0xff08` resolve through VBIOS table 80, which in this ROM reads only two SMU fuses (`0xc0100038` and `0xc010010c`). Zero fuses produce the default 1150 mV. `polaris-smcdump` saves all 128 `SMU_EFUSE_*` dwords; `pp-tables` calculates voltages and compares them with SMC values (775, 975, 1081, 1175, 1150, 1150 and 1150 mV). Run `20261203-181949` matched all seven IDs.

```sh
cargo run -p polaris-atombios --example pp-tables -- <rom> <dir-smc> <facts.txt>
```

## Full DpmTable (`smu74::dpm`)

`smu74::dpm::build` assembles the complete `SMU74_Discrete_DpmTable` as `polaris10_init_smc_table` does, along with the associated memory, `PmFuses`, AVFS (`meanNsigma` and `SclkOffset`) and fan tables uploaded by amdgpu. It uses VBIOS data plus system-only information (`System`): fuses, PCIe link, `BIOS_SCRATCH_4`, memory type/width and three fan registers. It adds:

- UVD, VCE and SAMU from the PowerPlay MM table (8 levels);
- BAPM: TDP 180 W, edge/hotspot limits of 87/105 °C and Polaris10's `BAPMTI_R`/`BAPMTI_RC` coefficients;
- clock stretcher: per-level voltage offset from the silicon speed fuse (VBIOS `ReadEfuseValue`, bits 2168–2175), and `LdoRefSel` = 6;
- AVFS: `ASIC_ProfilingInfo` v3.6 coefficients, with amdgpu's P20 fixes;
- `VRConfig` 0x05030001 (VDDC through SVI2 rail 1, VDDCI through GPIO, fixed MVDD), VRHot GPIO (bit 5) and the VDDCI SMIO table.

The `crates/polaris-atombios/tests/dpm_vs_amdgpu.rs` test compares byte-for-byte with run `20261204-022420` (in uncommitted `target/smc-fixture/`):

| Against amdgpu's SMC | Result |
|---|---|
| `DpmTable` from `SystemFlags` (1776 bytes) | same except four runtime fields |
| `MCArbDramTimingTable` | equal |
| `FanTable` (excluding six firmware-written bytes) | equal |
| `PmFuses` (84 bytes uploaded) | equal |
| AVFS `meanNsigma` and `SclkOffset` | equal |

The four differing fields do not come from VBIOS: `MasterDeepSleepControl` (firmware-written), memory level 0 `StutterEnable`, `DisplayWatermark` (dependent on displays controlled by amdgpu), and `CurrSclkPllRange` (firmware-written). The test fails if any other byte changes.

## Power on hardware (step `gfx-L` of `polaris-post`)

`polaris_linux::dpm::enable` follows `smu7_enable_dpm_tasks` and `smu7_start_thermal_controller`: thermal protection, voting clients, switching the memory arbiter to F1, table upload with readback (aborting on a mismatched byte), `Voltage_Cntl_Enable`, ULV, `DPM_Enable`, `MCLKDPM_Enable`, CAC, power limits (175 W), thermal alerts up to 91 °C and table-based fan control.

Current differences from amdgpu:

- DIDT is not programmed (about 130 di/dt-limiting registers), which does not prevent level changes.
- AVFS is not enabled: amdgpu enables it after a BTC that runs while loading SMC firmware. Without AVFS, the SMC uses the table's EVV voltages.
- `NoDisplay` is used because VFIO has no attached displays.

In the live environment, `polaris-post` runs L after K in the same VFIO session:

1. enable DPM;
2. force every sclk level (0–7 and back), then every mclk level, waiting for the SMC to report each index;
3. read frequency (`API_GetSclkFrequency`), temperature and fan;
4. set the fan to 50% manually for three seconds, then return to automatic.

It passes if all levels are reached, the fan responds and temperature remains reasonable. Before enabling, `gfx-L: EMPEZADA` is saved to disk so `revisar-linux.sh` counts a hang there as failure.

### Hardware result (run `20261204-184116`)

`gfx-L: OK`, all 11 phase 3.x stages plus L, `0 comparación(es) con diferencias`.

- SMC table readback: zero different bytes. Every message replied 0x1 except `DisableEDCController` (0xfe, "unknown command" for this firmware; amdgpu ignores the same response).
- `FEATURE_STATUS` 0xe003: sclk and mclk DPM enabled.
- 16 sclk changes (0→7→0) and six mclk changes (0→2→0): the SMC index arrived immediately in every case. Memory measured 300, 1000 and 2000 MHz at the requested levels.
- The fan responded: manual 50% gave PWM 126 and 2134 RPM; automatic gave PWM 51 and 1413 RPM. Temperature was 32–33 °C.

### Run `20261204-185444`: sclk follows every level

This time `gfx-L` waits for the measured clock to reach ±3% of the forced level; all 22 changes reached it.

| sclk level | Requested | Measured | Settling time |
|---|---|---|---|
| 0 | 300MHz | 306 | 280ms |
| 1 | 751 | 730 | 260ms |
| 2 | 1048 | 1018 | 200ms |
| 3 | 1158 | 1124 | 120ms |
| 4 | 1240 | 1205 | 100ms |
| 5 | 1309 | 1277 | 100ms |
| 6 | 1364 | 1331 | 80ms |
| 7 | 1411 | 1372 | 60ms |

`API_GetSclkFrequency` reports an average: the index changes immediately while the measured value takes 60–340 ms to settle (2–3% below target when increasing and above it when decreasing). The previous run read too soon after forcing a level, which made it appear unchanged. Memory measured exactly 300/1000/2000 MHz. Temperature rose from 33 to 37 °C at sclk 7 and returned to 34 °C; the automatic fan changed from 1311 to 1023 RPM, while manual 50% produced 2123 RPM.

This demonstrates selectable sclk/mclk states, temperature reading and fan control without hangs on this card. The sustained-load test remained separate.

**`DOORBELL_HIT`.** The MMIO control at the end of H failed the same way in both runs: `CP_RB_DOORBELL_CONTROL` remained 0x80000080 and register WPTR reread zero. Writing `DOORBELL_HIT` to zero did not clear it, nor did an RMW that left it set. After using the GFX doorbell, the GFX ring no longer accepted WPTR by register in this session. That is why I runs before H, as corrected in phase 3. The fake models this behavior and the control is no longer counted as a failure. Run `20261204-194205` confirmed that writing one also does not clear `DOORBELL_HIT`: `0x80000080` was read before and after.

## Sustained load (step `gfx-M`)

Optional `--carga` extends the same VFIO session after `gfx-L` for 60 minutes (`--carga=10` permits a shorter test). The systemd service survives display shutdown; `post-real` and the overall watchdog are extended by the requested duration, and the live environment reboots afterward. The report writes `gfx-M: EMPEZADA` to USB before the load and syncs every line. `revisar-linux.sh` treats a failure or unfinished start as a problem. Short run `20261204-194205` completed 600 seconds and ended with `post-real: OK` and `fin:`.

M uses **SDMA0 and SDMA1**, not a GFX shader: each engine copies eight 1 MiB blocks in VRAM in repeated `COPY_LINEAR` and `FENCE` batches with a counter. It checks progress on both fences (2 s timeout), verifies a destination sample, and records temperature, fan, frequencies and copied GiB every ten seconds. DPM alternates between automatic and each forced level every 30 seconds. It stops above 80 °C or when an engine makes no progress; rejected level changes count as final failures. Cleanup attempts to stop SDMA and restore level masks before closing VFIO. An OK result requires the full duration, copies on both engines, an uncorrupted sample and no failed changes.

### Hardware result: `20261204-194205` (10 minutes)

`gfx-M: OK`: 600 s, 289,448 batches per engine (4522.625 GiB total), 20 DPM changes without errors, zero differing dwords in the sample and no stopped engine. Maximum temperature was 48 °C and fan speed ranged from 974 to 1402 RPM. During the load, measured sclk reached 300, 751, 1048, 1158, 1240, 1309, 1364 and 1411 MHz; mclk recorded 300/1000/2000 MHz. `post-real: OK`, `fin: reinicio`, and `0 comparación(es) con diferencias` from `revisar-linux.sh`.

This demonstrates stability over ten minutes of SDMA/memory traffic with DPM changes on this card. It does not by itself demonstrate GFX shader stability. The GiB figure sums bytes in completed packets; only three dwords per destination block are compared, not every copied byte.

Long run `20261204-200512` completed **3600 s**: `gfx-M: OK`, 1,736,718 batches per engine (27,136.21875 GiB counted from completed packets), 120 DPM changes without failures, zero differences in the final sample and no stalled engine. Maximum temperature was 48 °C and the fan stayed between 959 and 1400 RPM. The log recorded 360 progress samples, about one every ten seconds; `post-real: OK`, `fin: reinicio` and `0 comparación(es) con diferencias`. sclk and mclk responded to forced states during the load.

**Demonstrated on this RX 580:** one hour of sustained SDMA/memory traffic with DPM transitions, without hangs or errors in sampled positions. This is not a GFX shader test or exhaustive validation of all VRAM bytes.

## Stage N: first GFX shader

`--shader-probe` adds stage N to `polaris-post`: a gfx803 thread from VRAM receives the output MC address in SGPR0/1 and writes a signature. Shaders are in `crates/polaris-linux/src/shaders/` and were assembled with LLVM 20 (`llvm-mc -triple=amdgcn-amd-amdhsa -mcpu=gfx803`).

A variant passes only if the signature matches, an adjacent guard is unchanged, the fence arrives and RPTR equals the published WPTR. A fence alone is insufficient.

### Run `20261204-220700`: CP processes, shader does not write

| Signal | Value |
|---|---|
| fence | `0x51`: CP reached the end of the ring |
| RPTR/WPTR | 256 / 256 |
| signature and guard | both `0xcafedead`: no write |
| `VM_CONTEXT0_PROTECTION_FAULT_STATUS` | 0: no memory fault |
| `CP_STAT`, `GRBM_STATUS` | `0x0`, `0x3028`: all idle |
| rest (A–L) | OK, unchanged |

The CP consumed `DISPATCH_DIRECT`, `EVENT_WRITE` and the fence, but there was no evidence of the wave. With no VM fault and everything idle, the issue was configuration rather than a hang.

**Hypothesis (unconfirmed):** amdgpu and Mesa always write `COMPUTE_STATIC_THREAD_MGMT_SE0..3` (the CU mask) before dispatch; if reset leaves it zero, no CU accepts the wave. Other candidates were shader caches without invalidation (`SURFACE_SYNC`), VMID0 `SH_MEM_CONFIG` (which `gfx_v8_0_constants_init` programs but this probe did not), or the FLAT path. The simulated GPU models only the first hypothesis, allowing the base test to reproduce the failure.

### Run `20261204-224700`: none of the five variants wrote

| Variant | fence | signature |
|---|---|---|
| N1 flat | `0x51` | absent |
| N2 flat + CU mask + `SURFACE_SYNC` | `0x52` | absent |
| N3 + VMID0 `SH_MEM` | `0x53` | absent |
| N4 MUBUF | `0x54` | absent |
| N5 SMEM | `0x55` | absent |

In every case RPTR equaled the published WPTR, there was no VM fault and `GRBM_STATUS` was `0x3028`.

Hardware ruled out:

- **CU mask:** `COMPUTE_STATIC_THREAD_MGMT_SE0..3` was already `0xffffffff` before stage N.
- **Write path:** FLAT, MUBUF and SMEM failed alike.
- **VMID0 `SH_MEM` and shader caches alone.**

All four SEs reported nine active CUs (`CU activos 0x01ff`, 36 total, as expected for the RX 580). The CP did program registers: `COMPUTE_PGM_LO` was `0xf4090000` and `COMPUTE_USER_DATA_0` changed per variant. However, `COMPUTE_PGM_RSRC2` remained `0x4` (the written value), and `SQ_CONFIG`, the rest of the GFX golden registers (`gfx_v8_0_init_golden_registers`) and `gfx_v8_0_constants_init` had never been applied: `SH_STATIC_MEM_CONFIG` was zero before N.

**Hypothesis (unconfirmed):** without the GFX golden configuration (`SQ_CONFIG`, `TA_CNTL_AUX`, `TCP_ADDR_CONFIG`, `TCC_CTRL`, SPI CU reservations and others), the SPI does not launch waves. The simulated GPU models this: without golden `SQ_CONFIG`, no variant writes.

### Run `20261204-233315`: first shader execution on the RX 580

| Variant | Result |
|---|---|
| N1 flat, without golden | fence `0x51`, no signature (same control as before) |
| N2 golden flat | **signature `0x4b495100`**, guard intact, fence `0x52`, RPTR 256 |
| N3 golden mubuf | **signature `0x4b495101`**, fence `0x53` |
| N4 golden smem | **signature `0x4b495102`**, fence `0x54` |
| N5 loop | two waves observed in SE0/CU1/SIMD2, PC inside code (`0xf409008000`/`…004`) |

**Demonstrated on this RX 580:** with the Polaris10 GFX golden settings (`golden_settings_polaris10_a11` + `polaris10_golden_common_all`, `CG_ACLK_CNTL` and VMID0 `constants_init`), a gfx803 shader launched by the GFX ring writes to VRAM through FLAT, MUBUF and SMEM. Without golden settings (N1), it does not. Only golden settings changed between N1 and N2. The exact register that unlocks execution was not isolated (possibly `SQ_CONFIG` `0x01180000` -> `0x07180000` or the SPI CU reservations); the full golden set is applied as in amdgpu.

N5 showed that the wave exists and runs (`STATUS.VALID`, PC in the loop). Its `HW_ID.VM_ID` was 7 although the ring used VMID0, and `SQ_CMD` KILL from `gfx_v8_0_ring_soft_recovery` (CHECK_VMID=1, VM_ID=0) did not kill it: the CP waited on `CS_PARTIAL_FLUSH` (`CP_STAT 0x80030000`) and the N5 fence did not arrive. The kill now omits the VMID filter and waves are checked afterward. N5 runs last as a diagnostic (`gfx-N5: DIAG`) and does not count toward the result.

## Stage O: sustained GFX load

`--carga-gfx` (10 minutes; `--carga-gfx=N` for N minutes) adds O after N. It runs shaders on all CUs while DPM cycles through sclk and mclk levels, as in M.

- Shader `load-gfx803.s`: each thread iterates a 32-bit LCG (`x*1664525+1013904223`) `iters` times (`v_mul_lo_u32` + `v_add_u32`) and writes the result to `out[gid]`.
- Batch: 2304 groups of 64 threads (36 CU × 64 waves), 65,536 iterations per thread, ending with a GFX fence. Eight batches in the ring, each with its own salt, with one batch in flight published by doorbell.
- When each fence arrives, the host compares three results with the CPU calculation (`lcg^n` in O(log n)) before publishing the next batch. A fence with an incorrect calculation stops the test. A changed guard after the start, a missing fence after two seconds or a temperature outside the allowed range or above 80 °C also stops it.
- The simulated GPU runs the load shader and can simulate a fence without storing results; the test detects that case.

Order in `polaris-post`: N1–N4, O, then N5 (the looping wave).

### Run `20261205-001519`: 10 minutes of shaders with DPM

| Measurement | Value |
|---|---|
| duration | 600 s (requested 600) |
| batches | 29,183, 147,456 threads each (4.3 billion threads) |
| verified results | 87,549, **0 incorrect**; guard `0xcafedead` intact |
| DPM changes | 20, **0 unreached**: sclk 0–7 twice, mclk 0–2, automatic |
| temperature | 29 °C at start, **maximum 59 °C** |
| fan | 966–1623 RPM (PWM 51–92 automatic) |
| hangs | none; `post-real: OK`, `fin: reinicio` |

Work per second follows the selected clock, confirming that DPM really changes core speed under load (batches per ten-second log segment):

| Forced sclk | batches in 10 s | ms per batch |
|---|---|---|
| 300 MHz (level 0) | 130–131 | 76.9 |
| 751 MHz (level 1) | 322–323 | 31.1 |
| 1048 MHz (level 2) | 439–440 | 22.8 |
| 1158 MHz (level 3) | 483 | 20.7 |
| 1240 MHz (level 4) | 537 | 18.6 |
| 1309 MHz (level 5) | 536–537 | 18.6 |
| 1364 MHz (level 6) | 603–604 | 16.6 |
| 1411 MHz (level 7) | 603–604 | 16.6 |

Batch times are always multiples of roughly 2.07 ms (8, 9, 10, 11, 15 and 37 times), which is the host polling interval: it waits 2 ms between fence reads and publishes the next batch only after seeing the previous one. Levels 4/5 and 6/7 therefore give the same figure because the difference falls within one polling interval. This is a measurement limitation, not a GPU limit. In automatic mode, the SMC raised sclk to 1411 MHz with activity near maximum (25,600 in `gfx_activity`) and, with mclk free, lowered memory to 300 MHz because this load does not use it.

**Demonstrated on this RX 580:** ten minutes of gfx803 shaders across all 36 CUs with host-verified results while DPM traversed all eight sclk and three mclk levels, automatic fan control and no hangs or errors. Together with M's sustained SDMA load (`20261204-200512`), this closes phase 4.

N5 also clarified the kill: `SQ_CMD` KILL without the VMID filter killed both looping waves (`waves tras matar: 0`), the fence arrived and the CP went idle (`CP_STAT 0`).

## Pending (does not block phase 5)

- DIDT and AVFS (the current path uses EVV voltages without AVFS).
