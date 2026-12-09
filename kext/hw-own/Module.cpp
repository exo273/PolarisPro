// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Declaración de módulo, igual que en kext/user-client/Module.cpp.
#include <mach/kmod.h>

extern "C" kern_return_t polaris_own_claims_init();
extern "C" kern_return_t polaris_own_claims_fini();
extern "C" kern_return_t PolarisProOwnModuleStart(kmod_info_t *, void *) { return polaris_own_claims_init(); }
extern "C" kern_return_t PolarisProOwnModuleStop(kmod_info_t *, void *) { return polaris_own_claims_fini(); }

extern "C" {
KMOD_EXPLICIT_DECL(cl.polarispro.hwown, "0.5.0", PolarisProOwnModuleStart, PolarisProOwnModuleStop)
kmod_start_func_t *_realmain = PolarisProOwnModuleStart;
kmod_stop_func_t *_antimain = PolarisProOwnModuleStop;
}
