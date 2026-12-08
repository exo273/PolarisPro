// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Fase 6, PolarisProOwn: reclama la RX 580 para que Apple no la administre.
//
// OCLP deja los kexts AMD en la colección del sistema, donde OpenCore no puede
// bloquearlos. Este kext gana el probe de la RX 580 en las cinco categorías que
// usa Apple (IOFramebuffer, ATIFramebuffer, AMDSupport, AMDRadeonX4000HWServices,
// IOAccelerator) con un puntaje mayor. Solo actúa con `polarispro_own=1`; sin ese
// boot-arg `probe` falla y Apple toma la tarjeta como siempre. La primera versión no
// toca la GPU: no mapea BAR, no escribe en PCI y no habilita DMA.
#include <IOKit/IOLib.h>
#include <IOKit/IOService.h>
#include <IOKit/pci/IOPCIDevice.h>
#include <libkern/c++/OSString.h>
#include <pexpert/pexpert.h>

namespace {
constexpr uint32_t kVendorDevice = 0x67df1002;
} // namespace

class PolarisProOwn final : public IOService {
    OSDeclareDefaultStructors(PolarisProOwn)

public:
    IOService *probe(IOService *provider, SInt32 *score) override;
    bool start(IOService *provider) override;
    void stop(IOService *provider) override;
};

OSDefineMetaClassAndStructors(PolarisProOwn, IOService)

IOService *PolarisProOwn::probe(IOService *provider, SInt32 *score) {
    uint32_t own = 0;
    if (!PE_parse_boot_argn("polarispro_own", &own, sizeof(own)) || own != 1) {
        return nullptr;
    }
    IOPCIDevice *pci = OSDynamicCast(IOPCIDevice, provider);
    if (!pci || pci->configRead32(kIOPCIConfigVendorID) != kVendorDevice) {
        return nullptr;
    }
    return IOService::probe(provider, score);
}

bool PolarisProOwn::start(IOService *provider) {
    if (!IOService::start(provider)) {
        return false;
    }
    const OSString *category = OSDynamicCast(OSString, getProperty(gIOMatchCategoryKey));
    IOLog("PolarisProOwn: RX 580 reclamada en %s; sin MMIO ni DMA\n",
          category ? category->getCStringNoCopy() : "?");
    registerService();
    return true;
}

void PolarisProOwn::stop(IOService *provider) {
    IOLog("PolarisProOwn: stop\n");
    IOService::stop(provider);
}
