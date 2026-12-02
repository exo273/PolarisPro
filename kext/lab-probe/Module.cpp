// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
// Present even though this lab bundle has no IOKit personality or PCI match.
#include <mach/kmod.h>

extern "C" kern_return_t _start(kmod_info_t *, void *);
extern "C" kern_return_t _stop(kmod_info_t *, void *);

extern "C" {
KMOD_EXPLICIT_DECL(cl.polarispro.lab.probe, "0.1.0", _start, _stop)
}
