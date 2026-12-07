// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Declaración de módulo del kext con clases IOKit.
//
// A diferencia del kext de laboratorio solo-C, aquí hay constructores de
// OSMetaClass: OSKext::start llama a OSRuntimeInitializeCPP (que corre
// __mod_init_func) ANTES de kmod_info.start (xnu OSKext.cpp), así que start/stop
// pueden ser funciones vacías. _realmain/_antimain guardan esas funciones: el
// SDK trae libkmodc++.a sin slice x86_64 y c_start.o hace `jmp *_realmain`.
#include <mach/kmod.h>

extern "C" kern_return_t PolarisProUCModuleStart(kmod_info_t *, void *) { return KERN_SUCCESS; }
extern "C" kern_return_t PolarisProUCModuleStop(kmod_info_t *, void *) { return KERN_SUCCESS; }

extern "C" {
KMOD_EXPLICIT_DECL(cl.polarispro.userclient, "0.1.0", PolarisProUCModuleStart, PolarisProUCModuleStop)
kmod_start_func_t *_realmain = PolarisProUCModuleStart;
kmod_stop_func_t *_antimain = PolarisProUCModuleStop;
}
