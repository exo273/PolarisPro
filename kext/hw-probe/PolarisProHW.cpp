// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Fase 6, paso 1 en GPU real: sonda MMIO de SOLO LECTURA de la RX 580 en macOS.
//
// Se acopla a la RX 580 (pci1002,67df) en su propia IOMatchCategory, así que no
// desplaza a AMD9500Controller, AMDFramebuffer ni AMDRadeonX4000. No reclama el
// dispositivo, no cambia el comando PCI (memoria, bus master), no programa DMA
// ni anillos y no escribe ningún registro: solo lee una lista fija de registros
// de estado por BAR5 y los publica en el registro de IOKit.
//
// Doble llave: sin el boot-arg `polarispro_hw=1` el probe falla y no se mapea
// nada. Para desactivarlo basta con arrancar sin ese boot-arg.
#include <IOKit/IOLib.h>
#include <IOKit/IOService.h>
#include <IOKit/pci/IOPCIDevice.h>
#include <libkern/c++/OSNumber.h>
#include <pexpert/pexpert.h>

namespace {
// Registros directos de MMIO (desplazamiento en dwords, dentro de los primeros
// 256 KiB de BAR5). Ninguno usa MM_INDEX/MM_DATA ni bancos de SRBM/GRBM: leerlos
// no cambia el estado de la GPU ni compite con el driver de Apple.
struct Reg {
    const char *name;
    uint32_t dword;
};
constexpr Reg kRegs[] = {
    // Estado general.
    {"GRBM_STATUS", 0x2004},      {"GRBM_STATUS2", 0x2002},   {"SRBM_STATUS", 0x0394},
    {"CP_STAT", 0x21a0},          {"CP_ME_CNTL", 0x21b6},     {"CP_MEC_CNTL", 0x208d},
    {"RLC_CNTL", 0xec00},         {"RLC_STAT", 0xec04},       {"SDMA0_STATUS_REG", 0x340d},
    {"SDMA1_STATUS_REG", 0x360d}, {"MC_VM_FB_LOCATION", 0x0809}, {"CONFIG_MEMSIZE", 0x150a},
    // Paso 3: qué dejó programado el driver de Apple (VM, anillos, IH). Ninguno es
    // un puerto de microcódigo ni un registro con banco SRBM/GRBM.
    {"MC_VM_FB_OFFSET", 0x081a},  {"MC_VM_AGP_BASE", 0x080c}, {"MC_VM_AGP_BOT", 0x080b},
    {"MC_VM_AGP_TOP", 0x080a},    {"MC_VM_SYSTEM_APERTURE_LOW_ADDR", 0x080d},
    {"MC_VM_SYSTEM_APERTURE_HIGH_ADDR", 0x080e}, {"MC_VM_MX_L1_TLB_CNTL", 0x0819},
    {"VM_L2_CNTL", 0x0500},       {"VM_CONTEXT0_CNTL", 0x0504}, {"VM_CONTEXT1_CNTL", 0x0505},
    {"VM_CONTEXT0_PAGE_TABLE_BASE_ADDR", 0x054f}, {"VM_CONTEXT0_PAGE_TABLE_START_ADDR", 0x0557},
    {"VM_CONTEXT0_PAGE_TABLE_END_ADDR", 0x055f}, {"BIF_FB_EN", 0x1524},
    {"SDMA0_F32_CNTL", 0x3412},   {"SDMA1_F32_CNTL", 0x3612}, {"SDMA0_GFX_RB_CNTL", 0x3480},
    {"SDMA1_GFX_RB_CNTL", 0x3680}, {"SDMA0_GFX_RB_BASE", 0x3481}, {"SDMA0_GFX_RB_BASE_HI", 0x3482},
    {"SDMA0_GFX_RB_RPTR", 0x3483}, {"SDMA0_GFX_RB_WPTR", 0x3484}, {"SDMA0_VERSION", 0x341d},
    {"CP_RB0_CNTL", 0x3041},      {"CP_RB0_BASE", 0x3040},    {"IH_RB_CNTL", 0x0e30},
    {"IH_CNTL", 0x0e36},
};
constexpr uint32_t kVendorDevice = 0x67df1002;
constexpr IOByteCount kMinMmio = 0x40000;
} // namespace

class PolarisProHW final : public IOService {
    OSDeclareDefaultStructors(PolarisProHW)
public:
    IOService *probe(IOService *provider, SInt32 *score) override;
    bool start(IOService *provider) override;
    void stop(IOService *provider) override;
};

OSDefineMetaClassAndStructors(PolarisProHW, IOService)

IOService *PolarisProHW::probe(IOService *provider, SInt32 *score) {
    uint32_t enabled = 0;
    if (!PE_parse_boot_argn("polarispro_hw", &enabled, sizeof(enabled)) || enabled != 1) {
        return nullptr;
    }
    IOPCIDevice *pci = OSDynamicCast(IOPCIDevice, provider);
    if (!pci || pci->configRead32(kIOPCIConfigVendorID) != kVendorDevice) {
        return nullptr;
    }
    return IOService::probe(provider, score);
}

bool PolarisProHW::start(IOService *provider) {
    if (!IOService::start(provider)) {
        return false;
    }
    IOPCIDevice *pci = OSDynamicCast(IOPCIDevice, provider);
    // Sin opciones: mapeo no cacheado de BAR5, solo para leer.
    IOMemoryMap *map = pci ? pci->mapDeviceMemoryWithRegister(kIOPCIConfigBaseAddress5) : nullptr;
    if (!map || map->getLength() < kMinMmio) {
        IOLog("PolarisProHW: BAR5 no disponible o menor que 256 KiB; sin lecturas\n");
        if (map) {
            map->release();
        }
        return false;
    }
    const volatile uint32_t *mmio = (const volatile uint32_t *)map->getVirtualAddress();
    for (const Reg &r : kRegs) {
        const uint32_t value = mmio[r.dword];
        setProperty(r.name, value, 32);
        IOLog("PolarisProHW: %s (0x%04x) = 0x%08x\n", r.name, r.dword, value);
    }
    setProperty("MMIOBytes", (unsigned long long)map->getLength(), 64);
    map->release();
    IOLog("PolarisProHW: lectura completa; BAR5 desmapeado, sin escrituras\n");
    registerService();
    return true;
}

void PolarisProHW::stop(IOService *provider) {
    IOLog("PolarisProHW: stop\n");
    IOService::stop(provider);
}
