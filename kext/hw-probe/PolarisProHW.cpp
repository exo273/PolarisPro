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
    {"GRBM_STATUS", 0x2004},      {"GRBM_STATUS2", 0x2002},   {"SRBM_STATUS", 0x0394},
    {"CP_STAT", 0x21a0},          {"CP_ME_CNTL", 0x21b6},     {"CP_MEC_CNTL", 0x208d},
    {"RLC_CNTL", 0xec00},         {"RLC_STAT", 0xec04},       {"SDMA0_STATUS_REG", 0x340d},
    {"SDMA1_STATUS_REG", 0x360d}, {"MC_VM_FB_LOCATION", 0x0809}, {"CONFIG_MEMSIZE", 0x150a},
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
