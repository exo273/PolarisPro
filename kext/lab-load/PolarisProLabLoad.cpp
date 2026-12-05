// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Kext de laboratorio CARGABLE, solo-C: SIN clase IOKit, SIN OSMetaClass, SIN
// personalidad. El arranque del modulo (kmod_info.start) ejecuta Rust en el
// kernel y registra el resultado; stop limpia. No reclama hardware.
//
// Por que solo-C: enlazar a mano una clase IOService con `ld -kext` produce
// vtables que el kernel de Tahoe no liga bien al cargar (NX fault dentro de
// OSKext::load). La Fase 0 solo necesita probar que Rust corre en kernel, asi
// que evitamos IOKit por completo.
#include <mach/kmod.h>
#include <IOKit/IOLib.h>

extern "C" unsigned int polaris_pro_probe_abi(unsigned int);
extern "C" unsigned int polaris_pro_lab_selftest(void);

extern "C" kern_return_t PolarisProLabStart(kmod_info_t *ki, void *data);
extern "C" kern_return_t PolarisProLabStop(kmod_info_t *ki, void *data);

kern_return_t PolarisProLabStart(kmod_info_t *ki, void *data) {
    (void)ki;
    (void)data;
    unsigned int abi = polaris_pro_probe_abi(0x12345678u);
    unsigned int selftest = polaris_pro_lab_selftest();
    IOLog("PolarisProLabLoad: start en kernel; Rust abi=0x%08x selftest=%u\n", abi, selftest);
    if (abi != 0x42661948u || selftest != 0u) {
        IOLog("PolarisProLabLoad: fallo de contrato Rust; rechazo la carga\n");
        return KERN_FAILURE;
    }
    return KERN_SUCCESS;
}

kern_return_t PolarisProLabStop(kmod_info_t *ki, void *data) {
    (void)ki;
    (void)data;
    IOLog("PolarisProLabLoad: stop, descarga limpia\n");
    return KERN_SUCCESS;
}
