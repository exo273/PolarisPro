# PolarisPro documentation

[Home](../../README.md) · [Documentación en español](../es/plan.md)

Start with the [execution roadmap](roadmap.md) for current hardware status and the [technical plan](plan.md) for architecture, dependencies and acceptance criteria. Estimated schedules are not part of the plan.

## Hardware and kernel work

- [Phase 0: portable driver foundation and Rust kernel self-test](phase-0.md)
- [Phase 2: registers and VBIOS](phase-2.md)
- [Phase 3: GPU bring-up from Rust](phase-3.md)
- [GFX and SDMA bring-up over VFIO](gfx-sdma-vfio.md)
- [Phase 4: PowerPlay](phase-4.md)
- [Phase 5: per-process memory and sparse mappings](phase-5.md)
- [Phase 6: RADV on macOS and the first real-GPU path](phase-6.md)

## Metal and GPU compute

- [Phase 1: Metal plugin with a fake backend](phase-1.md)
- [polaris-mps: MPS plugin for Polaris](polaris-mps.md)
- [PyTorch MPS measurements and limitations](pytorch.md)
- [Measured model speedup](../../assets/benchmark-mlp.svg)

The MPS and PyTorch results use the existing macOS driver with an opt-in plugin. They are not results from the planned replacement driver.
