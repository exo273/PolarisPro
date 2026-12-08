// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Declaración de módulo, igual que en kext/user-client/Module.cpp.
#include <mach/kmod.h>

extern "C" kern_return_t PolarisProHWModuleStart(kmod_info_t *, void *) { return KERN_SUCCESS; }
extern "C" kern_return_t PolarisProHWModuleStop(kmod_info_t *, void *) { return KERN_SUCCESS; }

extern "C" {
KMOD_EXPLICIT_DECL(cl.polarispro.hwprobe, "0.1.0", PolarisProHWModuleStart, PolarisProHWModuleStop)
kmod_start_func_t *_realmain = PolarisProHWModuleStart;
kmod_stop_func_t *_antimain = PolarisProHWModuleStop;
}
