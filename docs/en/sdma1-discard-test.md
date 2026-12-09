# SDMA1 discard and recovery

[Phase 6](phase-6.md) · [Español](../es/prueba-descarte-sdma1.md)

**Offline only. Do not enable experimental writes or run a reset on macOS.** The USB read-only preflight is not a discard test.

In the simulator, a VRAM marker establishes that SDMA1 reached a memory poll. Opening the gate after stopping without reset executes the pending work; after reset, neither the old marker nor its fence appears, the guard remains intact, and a new submission completes. The model does not reproduce silicon timing or retry exhaustion.

The core also tests waiting for a nonzero fence in host RAM against a monotonic deadline without reading the PCIe BARs. This helper is not connected to the kext. It does not establish coherent DMA, a stable VT-d domain or quiescence.

A future live test must prove that the poll was still pending, that the old work was discarded before replacing the ring, and that a new submission actually completed. Verify the scope of the reset and preserve the DMA backing until quiescence or isolation is established. If PCIe stops responding, do not use BAR reads to confirm recovery or assume VRAM is safe to reuse. The [standalone mapping probe](../../kext/dma-map-probe/README.md) remains disabled.
