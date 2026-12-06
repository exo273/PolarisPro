# Phase 0: portable driver foundation

The `crates/polaris-pro-core` crate is named **`polaris-pro-core`**. It builds as an `rlib`, uses neither `std` nor `alloc`, and does not access hardware by itself. The separate MPS plugin remains in `polaris-mps`.

## What can run today

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p polaris-pro-core
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
RUSTFLAGS='-C target-cpu=ivybridge' cargo build -p polaris-pro-core --release
```

A platform adapter supplies the `Mmio`, `Dma`, `Clock`, `Interrupts` and `Logger` contracts. `RegisterWindow` checks alignment and bounds before each access. Tests use an MMIO adapter in process memory: they validate behavior, not real MMIO ordering, DMA or interrupts.

Rust nightly and `rust-src` were installed for target experiments. An attempt with `-C target-feature=-sse2` on the standard x86_64-apple-darwin target produced a warning that SSE2 is required by the ABI and that the option will become an error in a future version. **This is not a validated kernel configuration.** No kext binary was built or loaded at that stage.

## Earlier work to close phase 0

The following entries record the sequence of experiments that led to the successful load.

1. **Preliminary object and link:** `kext/lab-probe/build.sh` generated a Rust `no_std` object with no red zone, `panic=abort`, `target-cpu=ivybridge`, kernel code model and static relocation, and linked a C++ `IOService` class with `polaris_pro_probe_abi`. The resulting binary was `KEXTBUNDLE x86_64` with `_kmod_info`. `otool` showed no FP/SIMD instructions or accesses below `%rsp` in this small binary. This does not validate all future core paths: the standard x86_64 ABI still requires SSE2. `kmutil libraries` found `com.apple.kpi.iokit` and `com.apple.kpi.libkern` in the current BootKC (25.6.0). With no IOKit personality or PCI match, `start` would not be called on load; the link proved the Rust symbol existed, not that it ran in the kernel.
2. **Further ABI work:** verify real MMIO, copy and DMA code, inspect instructions and relocations in the full object, and settle on an ABI-compatible strategy without FP/SIMD. Add a test that runs the Rust symbol in the kernel without claiming hardware.
3. **Signing, backup, rollback and supervised testing:** the build produced an unsigned bundle; a locally signed ad hoc copy passed `codesign --verify`, which does not prove authorization to load. The eventual real load procedure is documented below.

The build used the Xcode 26.5 SDK headers and checked symbols against the KDK installed for Tahoe 25G342; BootKC reported 25.6.0. The original completion criterion was to load and unload the lab kext without a panic.

## Loadable laboratory kext (`kext/lab-load`)

The earlier probe linked the Rust symbol but had no personality, so `start()` never ran. `kext/lab-load` was added to execute Rust in the kernel without touching the GPU:

- It was initially matched to **`IOResources`**, not `pci1002,67df`, so `start()` could run without claiming the RX 580. `verify.py` rejects any personality referring to `pci`, `1002` or `67df`.
- In `start()`, it calls `polaris_pro_probe_abi` and `polaris_pro_lab_selftest`. The latter runs a nontrivial MMIO sequence against a stack-resident mock (`CellMmio`, without `alloc` or FP/SIMD), checking writes, reads, read-modify-write, alignment, bounds and a complete register-bank sweep. A nonzero result prevents service publication.
- The loadable binary contains no `xmm`, `ymm` or `zmm` instructions and no accesses below `%rsp`. Ad hoc `codesign` passes `--verify` and `satisfies its Designated Requirement`.

Status of block A (see [roadmap](roadmap.md)) before the first real load:

- A1/A2 reached linking and signing. The kext built and signed ad hoc, its host-process Rust self-test passed (`cargo test`, 8/8) and static inspection confirmed the loadable binary was SIMD-free.
- The first load test required `sudo` and supervised execution:
  ```sh
  sudo kmutil load -p target/lab-load/PolarisProLabLoad.kext
  log show --last 2m --predicate 'eventMessage CONTAINS "PolarisProLabLoad"'
  # expected: "start en kernel; Rust abi=0x42661948 selftest=0"
  sudo kmutil unload -b cl.polarispro.lab.load
  ```
- For rollback, `kmutil load` does not install the kext in `/Library/Extensions`; a reboot removes it. The subsequent test sequence also covered boot-time recovery.

### C++ startup glue on x86_64

The first `kmutil load` failed while constructing the collection:

```text
Failed to bind '__realmain' ... could not find a kext which exports this symbol
```

`libkmod.a` (`c_start.o`) defines `__start` but imports `__realmain`. On x86_64 that symbol was expected from `libkmodc++.a`, whose x86_64 slice in the Xcode 26.5 SDK is empty (`cplus_start.o` has no symbols). The disassembly was:

```text
__start: rax = *(void**)__realmain ; jmp *((kmod_info_t*)rax)->start
```

`__realmain` and `__antimain` are variables holding a pointer to the module's `kmod_info`. They were defined in `Module.cpp`:

```c
kmod_info_t *_realmain = &kmod_info;
kmod_info_t *_antimain = &kmod_info;
```

The resulting binary no longer left these symbols unresolved and remained SIMD-free. The bundle also required `chown root:wheel`; `kmutil` rejected ownership `501:20`.

### Panic while loading an IOKit class (NX fault), then a C-only kext

The first `kmutil load` with an `IOService` class hung the machine. The `.panic` showed a kernel NX fault inside `OSKext::load`, before `start()`: a jump to a non-executable page (`0x…980`, within `__DATA`). At that point, the working hypothesis was that hand-linking a C++ IOKit class with `ld -kext` left the `IOService`/`OSMetaClass` vtable incorrectly linked; the kernel builds it using `kmutil create` and vtable patching not done by the manual link. The virtual call to `registerService()` (`callq *0x5b0(%rax)`) jumped to invalid data.

For phase 0, IOKit was unnecessary. The lab kext became C-only: no `OSMetaClass`, `IOService` or personality. `kmod_info.start` points directly to a C function that calls Rust and `IOLog`; `stop` performs cleanup. It imports only `_IOLog`, with no vtables. The safer load test `sudo kext/lab-load/load-test.sh` loads, reads the log and unloads with a timeout. A panic during load would prevent any script from unloading, hence the static `verify.py` checks first. The later corrected `_realmain` diagnosis below means IOKit was probably not the cause of that initial panic.

### Kext loading on this Tahoe x86_64 system (OCLP) required reboot

Third-party kexts did not hot-load on this machine:

1. Ad hoc signing without a Team ID meant syspolicy did not retain approval by path, and `kmutil load` requested permission on each attempt.
2. With SIP `Kext Signing: disabled`, `kmutil load -z` (`--no-authorization`) bypassed that check.
3. `kmutil load -z` then returned `Loading extension(s): … requires a reboot`: the kext was queued in the auxiliary collection and activated only on reboot.

The two-step test flow was:

```sh
sudo kext/lab-load/install-test.sh install  # installs in /Library/Extensions and queues it
# reboot
sudo kext/lab-load/install-test.sh check    # reads the boot log and uninstalls
```

The warning `failed to create bundle … 20261202-145513` refers to a stale path remembered by `kmutil`; it was nonfatal because the kext still entered `newAuxiliaryContents`.

### Manually rebuilding AKC did not work; OpenCore injection was tested and reverted

Rebuilding AKC manually with `kmutil create -z` regenerated it, but boot did not honor it: the lab kext did not run and HighPoint stopped loading because the manual AKC was incomplete for this OCLP boot. `kmutil rebuild`, the appropriate route, requested biometric approval and failed on this Mac Pro without Touch ID.

The next experiment injected the kext through OpenCore on the **USB OpenCore volume** (`/Volumes/OPENCORE`, disk7, removable), not the internal EFI. It copied `PolarisProLabLoad.kext` into `EFI/OC/Kexts/` and added it to `Kernel>Add` in the USB `config.plist` (`Enabled=True`, x86_64), with a backup. The intent was immediate recovery by removing the USB if boot failed. This was reverted after testing; cleanup of the earlier `/Library/Extensions` and AKC experiment was tracked separately.

### Result: Rust ran in the kernel (2026-12-02 16:38)

OpenCore injection was discarded and reverted: a kext with no personality does not start on its own, from either AKC or OpenCore; it must be requested by bundle identifier. What worked:

1. The kext was already in AKC from `kmutil create -z`, but unloaded.
2. The same binary (UUID `4C75B994-FB9D-379F-86F0-DB6DC3E77312`) was restored to `/Library/Extensions`, avoiding another `rebuild`.
3. `sudo kmutil load -b cl.polarispro.lab.load` produced:
   ```text
   kernel: (PolarisProLabLoad) PolarisProLabLoad: start en kernel; Rust abi=0x42661948 selftest=0
   ```
4. `sudo kmutil unload -b cl.polarispro.lab.load` returned no error, and `kmutil showloaded` no longer listed it. No panic occurred.

The actual cause of the first panic was that `_realmain` pointed to `&kmod_info`, which is data and non-executable. `c_start.o` executes `jmp *_realmain`, so it must hold the startup function. That was corrected in `Module.cpp`; the IOKit class was probably not at fault.

**Phase 0 load criterion: closed.** Rust `no_std` code built for the kernel loaded, ran its MMIO self-test and unloaded on Tahoe 25G342. This does not establish a complete ABI strategy for all future driver paths.

For subsequent iterations, changing the binary changes its UUID and requires `kmutil create -z` plus a reboot to put it into AKC; `rebuild` requires biometrics on this machine.
