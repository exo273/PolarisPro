# Phase 3: GPU bring-up from Rust

[Roadmap](roadmap.md) · [Technical plan](plan.md)

This machine has one RX 580, which also drives the display. The work therefore proceeds from the least risky hardware step to the most risky. All tests run in CachyOS live from the Ventoy USB, not in macOS. A failure may kill a process or, in the worst case, require a reboot.

| Step | Action | amdgpu | Display | Risk |
|---|---|---|---|---|
| 3.1 | Read real MMIO registers from Rust via BAR, read-only | loaded | on | almost zero |
| 3.2 | Indirect reads (SMC, PCIE), performed by amdgpu | loaded | on | almost zero |
| 3.3 | Transfer the GPU to VFIO and read it there | unloaded | **off** | low; the script continues unattended |
| 3.4 | AtomBIOS interpreter and card POST | unloaded | off | medium: the GPU may hang (recover by reboot) |
| 3.5 | GMC 8.1, IH, SMU firmware, CP GFX8, SDMA3 | unloaded | off | medium |
| 3.6 | `WRITE_DATA` + fence through GFX and SDMA, with interrupt | unloaded | off | medium: phase criterion |

From step 3.3, the display turns off because amdgpu releases the only GPU. Tests run as a systemd service that survives desktop shutdown, saves everything to USB and reboots when finished. SSH is unnecessary.

## 3.1: reading MMIO from Rust

`crates/polaris-linux` builds a static Linux binary on the Mac named `polaris-mmio`. It:

1. Finds Polaris cards with the same IDs as `tools/polaris-linux.sh`.
2. Maps `resource5`, the 256 KiB register BAR, **read-only**.
3. Reads a fixed list of status registers with `RegisterWindow` from `polaris-pro-core` and offsets from `polaris-regs`.
4. Reads the same registers through `debugfs/dri/N/amdgpu_regs`, that is, through amdgpu, and compares them.

These are status registers with no expected side effects from reads: GRBM, SRBM, CP, RLC, SDMA, GMC and BIF.

Criterion: stable registers (memory, straps, configuration) must match between Rust and amdgpu. Status registers may change between the two reads.

### Result (CachyOS live, RX 580 Nitro+, 2026-12-02): done

`0 problema(s)`. The eight stable registers match between Rust and amdgpu:

| Register | Value |
|---|---|
| `MC_SEQ_MISC0` | `0x506076b2` (GDDR5) |
| `MC_ARB_RAMCFG` | `0x000060a2` |
| `MC_SHARED_CHMAP` | `0x00433210` |
| `MC_VM_FB_LOCATION` | `0xf5fff400` |
| `CONFIG_MEMSIZE` | `0x00002000` (8192 MB) |
| `BIOS_SCRATCH_4` | `0x00020000` (module 2, Hynix) |
| `GB_ADDR_CONFIG` | `0x22011003` |
| `CC_DRM_ID_STRAPS` | `0x17e67df1` |

Seven of eight status registers also matched. `SRBM_STATUS` changed between reads (`0x20000a40` versus `0x20000040`), which is normal while amdgpu is active.

Rust can therefore read real GPU registers using the generated Linux offsets.

## 3.2: indirect registers (SMC and PCIE)

SMC and PCIe port registers are read indirectly: write an address to an index register, then read data. amdgpu uses the same pairs (`SMC_IND_INDEX_11`/`DATA_11`, `PCIE_INDEX`/`PCIE_DATA`) and protects them with a lock.

If Rust wrote the index while amdgpu was loaded, the two would interfere without coordination. At this step:

- `polaris-pro-core` provides indirect access (`Indirect`), tested with a mock MMIO. Hardware use happens in phase 3.3, after amdgpu is detached.
- `polaris-mmio` reads registers via `amdgpu_regs_smc` and `amdgpu_regs_pcie`, so amdgpu performs the access under its lock. Rust decodes them using `polaris-regs` and compares them with other kernel interfaces.

| Register | Compared with | Criterion |
|---|---|---|
| `CG_MULT_THERMAL_STATUS.CTF_TEMP` | `hwmon/temp1_input` | ±3 °C (changes) |
| `PCIE_LC_SPEED_CNTL.LC_CURRENT_DATA_RATE` | `current_link_speed` | equal |
| SMC 0x20014 (`SMU7_Firmware_Header.Version`) | `amdgpu_firmware_info` | informative |
| `SMC_PC_C` | — | informative (changes) |

`PCIE_LC_LINK_WIDTH_CNTL` (0x100100a2) cannot be read through debugfs because amdgpu requires addresses that are multiples of four.

### Result (CachyOS 7.3.5 live, 2026-12-03): done

Temperature was 29 °C by both register and hwmon. PCIe reported 8 GT/s by register and sysfs. SMC version 0x171100 matches `amdgpu_firmware_info`; the register has 0x02 in its high byte (0x02171100), which amdgpu does not display.

In the same batch, `polaris-fwcheck` scored 10/10: the file, version and feature of each engine's firmware matched amdgpu (linux-firmware 20261019). The phase 2 `linux-compare` also reported zero errors.

## 3.3: the card via VFIO without amdgpu

`polaris-linux::vfio` opens the card as specified by `include/uapi/linux/vfio.h`: container, group and device. It uses configuration space and maps BAR5, now writable because the SMC and PCIE index/data pairs are exclusively Rust's. At this point there is no DMA, so VFIO no-IOMMU mode is sufficient when IOMMU (VT-d) is unavailable.

vfio-pci resets the card on open and close when the kernel knows how. A reset would clear POST, while the test compares against the already initialized card. Therefore `polaris-linux.sh` writes an empty string to each function's `reset_method` before binding vfio-pci. On reboot, `default` is restored.

`polaris-vfio --expect esperados.txt` compares against values saved while amdgpu was loaded:

| Item | Method | Criterion |
|---|---|---|
| vendor/device | configuration region | same as sysfs |
| eight stable registers | BAR5 | same as with amdgpu |
| `SMU7_Firmware_Header.Version` | `SMC_IND_INDEX_11` from Rust | same as with amdgpu |
| temperature | `CG_MULT_THERMAL_STATUS` from Rust | 10–100 °C |
| PCIe link | `PCIE_INDEX` from Rust | same as `current_link_speed` |
| ROM | ROM region | informational (signature 55 AA) |

### All Linux tests together

`scripts/build-linux.sh` builds `polaris-mmio`, `polaris-vfio`, `polaris-fwcheck` and `polaris-smcdump` and copies them to USB with `tools/polaris-linux.sh`. In the live environment, from the USB's `polaris` directory:

```sh
sudo bash polaris-linux.sh                  # all tests, then reboot
sudo bash polaris-linux.sh --sin-reiniciar  # all tests, no reboot
sudo bash polaris-linux.sh --sin-vfio       # only amdgpu tests
```

| Step | Test | Phase |
|---|---|---|
| 0 | install missing packages with pacman; record system, IOMMU and kernel command line | |
| 1 | collect: VBIOS, PowerPlay, DPM, memory, GPU and port PCIe | 2, 4 |
| 2 | `polaris-mmio`: Rust registers against amdgpu, saves `esperados.txt` | 3.1, 3.2 |
| 3 | `polaris-fwcheck`: Rust firmware selection against amdgpu's loaded firmware | 3.5 |
| 4 | `polaris-smcdump`: tables left by amdgpu in SMC RAM | 4 |
| 5 | VFIO: detach amdgpu (display turns off) and run `polaris-vfio` | 3.3 |
| 6 | summary and reboot | |

The script relaunches as a service (`systemd-run`, unit `polaris-linux`), so it survives closing the desktop. It writes to USB through its own mount (`/mnt/polaris-usb`), independent of the graphical session.

If VFIO is unavailable (no IOMMU and no `CONFIG_VFIO_NOIOMMU`), step 5 is skipped without changing the display. The Ventoy menu starts with `intel_iommu=on`; VT-d also had to be enabled in BIOS.

Hang safeguards:

| Event | Response |
|---|---|
| Test does not finish | per-test timeout (60–120 s) |
| Entire script hangs | overall watchdog (`POLARIS_LIMITE`, 15 min), then reboot |
| Kernel hangs during VFIO | `softlockup_panic` and `hung_task_panic`: panic and reboot after 10 s |
| `systemctl reboot` does not respond | after 60 s, SysRq sync, read-only, reset |

Each step is logged in `resumen.txt` and synced before it is reported. `polaris-vfio` writes its own substeps to `vfio-pasos.txt`; after a hang, the last line identifies the location.

Back on the Mac:

```sh
bash scripts/revisar-linux.sh
```

It takes the latest USB run and compares each card against its own VBIOS using `linux-compare` (phase 2), plus `sclk-pll`, `pp-levels` and `pp-link` when an SMC dump exists (phase 4). `pp-link` uses the measured PCIe capabilities and kicker-revision status.

`polaris-fwcheck` selects each engine's firmware as amdgpu does (`polaris_firmware::plan`) from `/lib/firmware/amdgpu`, and compares each header's version and feature with `amdgpu_firmware_info`.

Results are stored in `polaris/resultados/<date>/` on USB, with one line per test in `resumen.txt`.

### First attempt (2026-12-03): blocked

The live environment initially had no active IOMMU (VT-d disabled in BIOS), and its kernel lacked `CONFIG_VFIO_NOIOMMU`, so vfio-pci could not take the card. The script now checks this before turning off the display, leaving the GPU on amdgpu. Continuing required VT-d in BIOS plus `intel_iommu=on`, or another route without VFIO.

### Second attempt (2026-12-03, VT-d active): hang on open

With VT-d and `intel_iommu=on`, `polaris-linux.sh` reached VFIO: IOMMU active, GPU and HDMI audio on vfio-pci (group 24). `polaris-vfio` logged "open by VFIO" and never returned. The summary had no final line, so the entire machine hung; even the overall watchdog could not reboot. macOS booted normally with VT-d enabled.

The likely cause was power management: vfio-pci puts unused cards into D3, returning them to D0 and enabling them on open. A Polaris that passed through D3hot may lose its POST state and reading it can hang the bus. The next attempt changed:

| Change | Purpose |
|---|---|
| `vfio-pci disable_idle_d3=1` | keep the card out of D3 |
| power state of each function after binding (`power_state`, runtime PM) | determine whether it entered D3 |
| substeps within VFIO open (container, group, IOMMU, `GET_DEVICE_FD`) | locate the hanging call |
| line-by-line kernel messages to USB during VFIO | preserve the last kernel message |
| `hardlockup_panic` and NMI watchdog | reboot if a CPU is stuck |

### Third attempt (2026-12-03): done

With `vfio-pci disable_idle_d3=1`, the card stayed in D0 and `polaris-vfio` finished without problems. The entire run (collect, mmio, fwcheck, smcdump, VFIO) took four seconds and the live environment rebooted itself.

| Item | Result |
|---|---|
| VFIO open (with IOMMU, group 24) | passed; every call logged |
| configuration space | 1002:67df, same as sysfs |
| ROM via VFIO | 128 KiB, signature 55 AA |
| eight stable registers via BAR5 | same as with amdgpu |
| `SMU7_Firmware_Header.Version` from Rust | 0x02171100, same |
| temperature from Rust | 34 °C |
| PCIe link from Rust | 8 GT/s, same as sysfs |

The second attempt's hang was therefore associated with D3; keeping the card in D0 prevented its recurrence.

## 3.4 (non-hardware part): AtomBIOS interpreter

`polaris-atombios::atom` ports Linux's `atom.c` instruction by instruction, including its unusual behavior (for example, different indices for indirect I/O reads and writes). It is `no_std` without `alloc`, so it works in userspace and in a kext. The caller supplies hardware through the `Card` trait.

Tests without a GPU, using the Nitro+ ROM:

| Test | Result |
|---|---|
| Decode all 61 command tables without executing them | every table ends at its boundary; every jump lands at an instruction start |
| Opcodes not implemented in atom.c (REPEAT, SAVEREG, RESTOREREG) | none occur |
| ASIC_Init against a mock card | ~667,000 instructions without warnings; waits for an SMC bit in table 71 |

The final wait is expected: without a GPU, no status bit changes. Running ASIC_Init on the real card is the hardware part of this step and requires amdgpu to be detached (3.3).

```sh
cargo run -p polaris-atombios --example atom-walk
cargo run --release -p polaris-atombios --example atom-dryrun
```

### Ready for live: ASIC_Init dry run

`polaris-post --ensayo` runs VBIOS ASIC_Init using the Rust interpreter on the real card through VFIO. In dry-run mode the interpreter **reads** real registers, but its writes stop in a layer above the card (`polaris_linux::atom_card`); subsequent reads of those registers return the written values. SMC index/data pairs used by VBIOS are simulated too, while pair 11 reads SMC SRAM just as `polaris-vfio` does.

The card already has POST from the PC's BIOS, so the test shows what VBIOS would do to that state:

| File | Contents |
|---|---|
| `post-resumen.txt` | result, instructions, reads, writes and where execution waits |
| `post-escrituras.txt` | every register that would be written: current value, new value, unchanged or CAMBIA |
| `post-accesos.txt` | first 4000 accesses |
| `vbios-vfio.rom` | ROM read by VFIO and used by the interpreter |

It runs in `polaris-linux.sh` after `polaris-vfio` only if the latter passed. A simulated BAR on the Mac produced the same result as `atom-dryrun` with no BAR writes. Real POST, with writes, was attempted only after the dry run looked safe.

### Dry run on the card (2026-12-03)

`polaris-post --ensayo` ran on the real card with no access errors or interpreter warnings: five million instructions in 0.2 s, 1,664,072 reads, 1,011 simulated writes, 241 MMIO registers and 17 SMC addresses. The VFIO ROM matched the Mac's.

Two findings:

1. **The card no longer had POST.** After `polaris-vfio` closed the card, vfio-pci reset the bus (`needs_reset` after the first close; the log says "resetting" twice). An empty `reset_method` does not prevent a bus reset, only a function reset. Hence `BIOS_SCRATCH_7` was zero.
2. **ASIC_Init waited for memory.** In table 31 (`MC_SEQ_Control`), it writes `0xff07` to `MC_SEQ_MISC9` and waits for the memory sequencer to change it. The dry-run write never reaches hardware, so this wait is expected; proceeding requires real writes.

### Real POST

`polaris-post --real` performs POST as `amdgpu_device_asic_init`: only if the card lacks POST, initialize VBIOS scratch registers like `amdgpu_atombios_scratch_regs_init` and execute ASIC_Init with writes. Then check:

| Item | Criterion |
|---|---|
| `BIOS_SCRATCH_7.ASIC_INIT_COMPLETE` | set by VBIOS |
| eight stable registers | same as with amdgpu |
| VRAM | write, reread and restore 64 dwords at the end via `MM_INDEX`/`MM_DATA` |
| SMC | header same as amdgpu and reasonable temperature |

`polaris-linux.sh` runs real POST after the dry run only when the latter has no access errors and the card lacks POST. `--sin-post` skips it.

### Real POST (2026-12-03): done

After the vfio-pci reset removed POST, `polaris-post --real` executed ASIC_Init with writes. It finished in 0.1 s (50,498 instructions, 16,734 reads, 1,233 writes, 2.5 ms of waits), with no access errors or interpreter warnings.

| Check | Result |
|---|---|
| `BIOS_SCRATCH_7.ASIC_INIT_COMPLETE` | set (0x200) |
| eight stable registers | seven matched; `MC_SEQ_MISC0` differed only in bit 0x40 |
| VRAM, 64 dwords at the end of 8 GB | wrote and reread correctly |
| SMC header | 0x02171100, same |
| temperature | 35 °C |

VBIOS leaves bit 0x40 of `MC_SEQ_MISC0` set and amdgpu clears it when loading MC firmware (`gmc_v8_0_polaris_mc_load_microcode`). Expected values were captured with amdgpu loaded, so the difference was correct for a VBIOS-only POST. The check ignored and documented that bit before the firmware step (3.5).

## 3.5: memory controller firmware

`polaris_linux::mc_fw::load` follows `gmc_v8_0_polaris_mc_load_microcode`:

1. clear bit 0x40 of `MC_SEQ_MISC0`;
2. write the firmware's 24 `io_debug` pairs to `MC_SEQ_IO_DEBUG_INDEX`/`DATA`;
3. set `MC_SEQ_SUP_CNTL` = 8, 0x10 (write), write the microcode's 8,071 words to `MC_SEQ_SUP_PGM`, then 8, 4, 1 to start;
4. wait up to 100 ms for bit 0x80 of `MC_SEQ_MISC0` (training complete).

`polaris-post --real --mc-fw <dir>` runs this after POST. `polaris_firmware::plan` selects the file as amdgpu does (`polaris10_mc.bin` for RX 580 rev e7, confirmed by `polaris-fwcheck`). A dry run first requires that only those five MC registers be touched; then the real load runs. With firmware loaded, bit 0x40 is no longer ignored: `MC_SEQ_MISC0` must match amdgpu.

A simulated BAR on the Mac verified the amdgpu write order, completion on bit 0x80 and the 100 ms timeout without it. `polaris-linux.sh` supplies the live firmware from `/tmp/polaris-fw`, the same files checked by `polaris-fwcheck`.

### Card result (CachyOS live, 2026-12-03): MC firmware loaded

In `resultados/20261203-181949`, `post-real` finished OK. `mc-firmware.txt` confirms `polaris10_mc.bin` version `0x03b4dc40`: dry run of 24 `io_debug` pairs, 8,071 dwords and 8,125 writes; real load of 8,125 writes in 0.8 ms. Training reported completion after 1 µs; `MC_SEQ_MISC0` changed from `0x506076f2` to `0x506076b2`, identical to amdgpu including bit 0x40. POST was marked, all eight stable registers matched, the 64-dword VRAM test passed, and the SMC header and temperature (36 °C) were correct. These are initialization checks, not a stability or performance test of all VRAM under load.

## 3.5 and 3.6 (non-hardware part): firmware and command packages

### Firmware (`polaris-firmware`)

`plan(device, revision)` returns the firmware files requested by amdgpu for each Polaris, in load order, following `amdgpu_drv.c`, `gfx_v8_0.c`, `sdma_v3_0.c` and `gmc_v8_0.c`, including kicker revisions. `Firmware::parse` reads `amdgpu_ucode.h` headers and performs the same validation as amdgpu (`size_bytes` equals the file size). It also checks that ucode, jump table and RLC lists fit within the file. Firmware content is not disassembled.

Firmware is not committed. `tools/get-firmware.sh` downloads it from linux-firmware to `target/firmware/`, along with LICENSE.amdgpu.

For this card (1002:67df rev e7, a P20):

| Engine | File | Header | ucode |
|---|---|---|---|
| PFP, ME, CE | `polaris10_{pfp,me,ce}_2.bin` | gfx v1.0 | 16 788, 16 788, 8 596 B |
| RLC | `polaris10_rlc.bin` | rlc v2.0 | 16 404 B |
| MEC, MEC2 | `polaris10_mec_2.bin`, `polaris10_mec2_2.bin` | gfx v1.0 | 262 568 B |
| SDMA0, SDMA1 | `polaris10_sdma.bin`, `polaris10_sdma1.bin` | sdma v1.1 | 12 436 B |
| SMC | `polaris10_k_smc.bin` (kicker) | smc v1.0 | 129 988 B |
| MC | `polaris10_mc.bin` (MC kicker is only for P30) | mc v1.0 | 32 284 B |

The header's `crc32` field is the CRC-32 of everything after the common header (byte 32 to the end). It matches for PFP, ME, CE, RLC, SDMA and MC, but not for MEC, MEC2, SMC or `k_mc.bin`. amdgpu does not check this field, so a mismatch does not indicate a damaged file.

```sh
tools/get-firmware.sh polaris10
cargo test -p polaris-firmware --test real_files -- --nocapture
```

### Command packets (`polaris-pm4`)

Constructs the same dwords that amdgpu writes to rings, without touching hardware.

| Queue | Packets | Ported from |
|---|---|---|
| GFX/compute (PM4 type 3) | `SET_UCONFIG_REG`, `WRITE_DATA` (memory and register), fence with two `EVENT_WRITE_EOP`, compute fence with `RELEASE_MEM`, `WAIT_REG_MEM` | `gfx_v8_0.c` |
| SDMA v3 | `WRITE_LINEAR`, `FENCE` + `TRAP`, `SRBM_WRITE` | `sdma_v3_0.c` |

Tests compare against manually calculated encodings from `vid.h` and `tonga_sdma_pkt_open.h`. The 3.6 card test follows amdgpu: write `0xDEADBEEF` to `SCRATCH_REG0` via GFX and to memory via SDMA, then produce a fence with an interrupt. That requires loaded rings and firmware, after 3.3.

The following work is detailed in [GFX/SDMA over VFIO](gfx-sdma-vfio.md): `gfx_sdma_firmware::prepare` validates images, `dma_layout::DmaLayout` calculates IOVA and `polaris-dma` maps memory through the IOMMU without enabling queues.

**3.6 on hardware (run `20261203-231226`):** GFX wrote `0xDEADBEEF` to `SCRATCH_REG0`, SDMA0/SDMA1 wrote to VRAM, SDMA0/GFX fences arrived by polling and interrupt, and IH delivered `SDMA_TRAP` (0xe0) and `CP_EOP` (0xb5) as MSI to VFIO. This is the minimal version: VMID0, rings in VRAM, WPTR by MMIO, no GART or doorbells. Details and limits are in [GFX/SDMA over VFIO](gfx-sdma-vfio.md).

## Phase closed (`20261204-022420` run)

All eleven stages passed in a single live boot, and `revisar-linux.sh` reported zero differences:

| Stages | Demonstrated |
|---|---|
| A | Microcode loaded by SMU |
| B–D | SDMA0, GFX and SDMA1 rings |
| E | Fences by polling |
| F–G | IH entries and MSI |
| H | WPTR by doorbell in BAR2 |
| I | complete GFX8 clear state |
| J | KIQ on MEC1: `WRITE_DATA`, `RELEASE_MEM`, register write |
| K | VMID0 GART to a host page |

Not included in this phase:

- KCQ queues through `MAP_QUEUES` and VMID 1–15: per-process memory, phase 5.
- Returning from doorbell mode to register WPTR in the same GFX ring: unnecessary for the driver, which uses doorbells.

See [GFX/SDMA over VFIO](gfx-sdma-vfio.md) for details.
