// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Compile-only: never install. This personality has no provider or PCI match.
#include <IOKit/IOService.h>

extern "C" unsigned int polaris_pro_probe_abi(unsigned int);

class PolarisProLabProbe final : public IOService {
    OSDeclareDefaultStructors(PolarisProLabProbe)
public:
    bool start(IOService *provider) override;
    void stop(IOService *provider) override;
};

OSDefineMetaClassAndStructors(PolarisProLabProbe, IOService)

bool PolarisProLabProbe::start(IOService *provider) {
    if (polaris_pro_probe_abi(0x12345678u) != 0x42661948u) return false;
    return IOService::start(provider);
}

void PolarisProLabProbe::stop(IOService *provider) {
    IOService::stop(provider);
}
