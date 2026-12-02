// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
// Kext de laboratorio CARGABLE: matchea IOResources (no la GPU). start() ejecuta
// Rust en el kernel y registra el resultado; stop() limpia. No reclama hardware.
#include <IOKit/IOService.h>
#include <IOKit/IOLib.h>

extern "C" unsigned int polaris_pro_probe_abi(unsigned int);
extern "C" unsigned int polaris_pro_lab_selftest(void);

class PolarisProLabLoad final : public IOService {
    OSDeclareDefaultStructors(PolarisProLabLoad)
public:
    bool start(IOService *provider) override;
    void stop(IOService *provider) override;
};

OSDefineMetaClassAndStructors(PolarisProLabLoad, IOService)

bool PolarisProLabLoad::start(IOService *provider) {
    if (!IOService::start(provider)) return false;

    // Ejecuta código Rust en contexto de kernel, sin tocar la GPU.
    unsigned int abi = polaris_pro_probe_abi(0x12345678u);
    unsigned int selftest = polaris_pro_lab_selftest();

    IOLog("PolarisProLabLoad: start en kernel; Rust abi=0x%08x selftest=%u\n", abi, selftest);

    if (abi != 0x42661948u || selftest != 0u) {
        IOLog("PolarisProLabLoad: fallo de contrato Rust; no se publica el servicio\n");
        return false;
    }
    registerService();
    return true;
}

void PolarisProLabLoad::stop(IOService *provider) {
    IOLog("PolarisProLabLoad: stop, descarga limpia\n");
    IOService::stop(provider);
}
