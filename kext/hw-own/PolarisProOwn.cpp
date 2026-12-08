// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Fase 6, PolarisProOwn: reclama la RX 580 para que Apple no la administre.
//
// OCLP deja los kexts AMD en la colección del sistema, donde OpenCore no puede
// bloquearlos. Este kext gana el probe de la RX 580 en las cinco categorías que
// usa Apple (IOFramebuffer, ATIFramebuffer, AMDSupport, AMDRadeonX4000HWServices,
// IOAccelerator) con un puntaje mayor. Solo actúa con `polarispro_own=1`; sin ese
// boot-arg `probe` falla y Apple toma la tarjeta como siempre.
//
// Prueba SDMA1: al arrancar no toca la GPU. Solo cuando root escribe la propiedad
// `RunSDMA1Selftest` en la instancia de categoría AMDRadeonX4000HWServices, y
// únicamente si las cinco instancias están en marcha (Apple no tiene la tarjeta),
// mapea BAR5 y una ventana de 1 MiB del BAR0 con combinación de escritura, y deja a
// Rust (`polaris_own_sdma1_selftest`) validar firmware, topología y consola de
// arranque, rellenar 4 KiB con SDMA1 y detenerlo. Una sola vez por arranque.
#include <IOKit/IODeviceMemory.h>
#include <IOKit/IOLib.h>
#include <IOKit/IOService.h>
#include <IOKit/pci/IOPCIDevice.h>
#include <libkern/c++/OSNumber.h>
#include <libkern/c++/OSString.h>
#include <pexpert/pexpert.h>
#include <sys/kauth.h>

#if __has_include("sdma1_fw.h")
#include "sdma1_fw.h" // generado por build.sh desde target/firmware (no versionado)
#define POLARIS_HAVE_SDMA1_FW 1
#endif

extern "C" {
struct PolarisOwnDevice {
    void *ctx;
    uint32_t (*reg_read)(void *, uint32_t);
    void (*reg_write)(void *, uint32_t, uint32_t);
    uint32_t (*vram_read)(void *, uint64_t);
    void (*vram_write)(void *, uint64_t, uint32_t);
    void (*store_fence)(void *);
    void (*delay_us)(void *, uint32_t);
    uint32_t owns_gpu;
    uint64_t bar0_bytes;
    uint64_t console_phys;
    uint64_t console_bytes;
    uint64_t bar0_phys;
};
struct PolarisOwnReport {
    uint32_t stage, error, waited_us, seen, seen_last, sentinels_ok;
    uint32_t status[4];
    uint32_t ucode_version;
    uint64_t window_mc, console_mc;
    uint32_t mismatch_reg, mismatch_seen, mismatch_expected;
    uint32_t sample[5], fills_verified;
};
uint32_t polaris_own_sdma1_selftest(const PolarisOwnDevice *, const uint8_t *, size_t,
                                    PolarisOwnReport *, bool dryRun);
uint32_t polaris_own_sdma1_word(const PolarisOwnDevice *, const uint8_t *, size_t, PolarisOwnReport *, uint32_t);
void polaris_own_window(uint64_t *offset, uint64_t *bytes);
}

namespace {
constexpr uint32_t kVendorDevice = 0x67df1002;
constexpr IOByteCount kMinMmio = 0x40000;
constexpr SInt32 kCategories = 5;
volatile SInt32 gStarted = 0; // instancias en marcha: Apple no tiene la tarjeta si = 5

struct Hw {
    volatile uint32_t *regs;
    IOByteCount regsBytes;
    volatile uint32_t *vram;
    uint64_t vramBytes;
};

uint32_t regRead(void *c, uint32_t r) {
    Hw *h = static_cast<Hw *>(c);
    return (uint64_t(r) + 1) * 4 <= h->regsBytes ? h->regs[r] : 0xffffffff;
}
void regWrite(void *c, uint32_t r, uint32_t v) {
    Hw *h = static_cast<Hw *>(c);
    if ((uint64_t(r) + 1) * 4 <= h->regsBytes) {
        h->regs[r] = v;
    }
}
uint32_t vramRead(void *c, uint64_t o) {
    Hw *h = static_cast<Hw *>(c);
    return o + 4 <= h->vramBytes ? h->vram[o / 4] : 0xffffffff;
}
void vramWrite(void *c, uint64_t o, uint32_t v) {
    Hw *h = static_cast<Hw *>(c);
    if (o + 4 <= h->vramBytes) {
        h->vram[o / 4] = v;
    }
}
void storeFence(void *) { __asm__ volatile("sfence" ::: "memory"); }
void delayUs(void *, uint32_t us) { IODelay(us); }
} // namespace

class PolarisProOwn final : public IOService {
    OSDeclareDefaultStructors(PolarisProOwn)
    bool started_ = false;

public:
    IOService *probe(IOService *provider, SInt32 *score) override;
    bool start(IOService *provider) override;
    void stop(IOService *provider) override;
    IOReturn setProperties(OSObject *properties) override;

private:
    IOReturn runSelftest(bool dryRun, const OSNumber *requested);
    void publish(const char *key, const char *value) {
        OSString *s = OSString::withCString(value);
        if (s) {
            setProperty(key, s);
            s->release();
        }
    }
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
    started_ = true;
    OSIncrementAtomic(&gStarted);
    const OSString *category = OSDynamicCast(OSString, getProperty(gIOMatchCategoryKey));
    IOLog("PolarisProOwn: RX 580 reclamada en %s; sin MMIO ni DMA\n",
          category ? category->getCStringNoCopy() : "?");
    registerService();
    return true;
}

void PolarisProOwn::stop(IOService *provider) {
    if (started_) {
        OSDecrementAtomic(&gStarted);
        started_ = false;
    }
    IOLog("PolarisProOwn: stop\n");
    IOService::stop(provider);
}

// `IORegistryEntrySetCFProperty(svc, "RunSDMA1Selftest", kCFBooleanTrue)` desde root.
IOReturn PolarisProOwn::setProperties(OSObject *properties) {
    OSDictionary *dict = OSDynamicCast(OSDictionary, properties);
    const bool dryRun = dict && dict->getObject("CheckSDMA1Preflight");
    OSObject *word = dict ? dict->getObject("RunSDMA1Word") : nullptr;
    const auto *requested = OSDynamicCast(OSNumber, word);
    if (word && (!requested || requested->unsigned64BitValue() > UINT32_MAX || dryRun ||
                 dict->getObject("RunSDMA1Selftest"))) return kIOReturnBadArgument;
    if (!requested && !dryRun && (!dict || !dict->getObject("RunSDMA1Selftest"))) {
        return kIOReturnUnsupported;
    }
    const OSString *category = OSDynamicCast(OSString, getProperty(gIOMatchCategoryKey));
    if (!category || !category->isEqualTo("AMDRadeonX4000HWServices")) {
        return kIOReturnUnsupported;
    }
    if (!kauth_cred_issuser(kauth_cred_get())) {
        return kIOReturnNotPrivileged;
    }
    // El arranque de laboratorio actual solo autoriza el preflight.
    uint32_t writeOptIn = 0;
    if (!dryRun && (!PE_parse_boot_argn("polarispro_sdma1_write", &writeOptIn, sizeof(writeOptIn)) ||
                    writeOptIn != 1)) {
        return kIOReturnNotPermitted;
    }
    return runSelftest(dryRun, requested);
}

IOReturn PolarisProOwn::runSelftest(bool dryRun, const OSNumber *requested) {
#ifndef POLARIS_HAVE_SDMA1_FW
    publish("SDMA1Result", "sin firmware: compilar con target/firmware/amdgpu/polaris10_sdma1.bin");
    return kIOReturnUnsupported;
#else
    if (gStarted != kCategories) {
        publish("SDMA1Result", "no todas las categorías son nuestras: Apple puede tener la GPU");
        return kIOReturnNotPermitted;
    }
    IOPCIDevice *pci = OSDynamicCast(IOPCIDevice, getProvider());
    uint64_t winOffset = 0, winBytes = 0;
    polaris_own_window(&winOffset, &winBytes);
    IOMemoryMap *regs = pci ? pci->mapDeviceMemoryWithRegister(kIOPCIConfigBaseAddress5) : nullptr;
    IODeviceMemory *bar0 = pci ? pci->getDeviceMemoryWithRegister(kIOPCIConfigBaseAddress0) : nullptr;
    IODeviceMemory *sub = nullptr;
    IOMemoryMap *win = nullptr;
    if (!dryRun && bar0 && winBytes && bar0->getLength() >= winOffset + winBytes) {
        // Solo la ventana: no crear un alias del resto de la VRAM (ni de la consola).
        sub = IODeviceMemory::withSubRange(bar0, winOffset, winBytes);
        win = sub ? sub->map(kIOMapWriteCombineCache) : nullptr;
    }
    IOReturn ret = kIOReturnNoResources;
    if (regs && regs->getLength() >= kMinMmio && bar0 && (dryRun || (win && win->getLength() == winBytes))) {
        Hw hw{(volatile uint32_t *)regs->getVirtualAddress(), regs->getLength(),
              win ? (volatile uint32_t *)win->getVirtualAddress() : nullptr, win ? winBytes : 0};
        const PE_Video &v = PE_state.video;
        uint64_t consoleBytes = v.v_length;
        if ((!consoleBytes && __builtin_mul_overflow(uint64_t(v.v_rowBytes),
                                                     uint64_t(v.v_height), &consoleBytes)) ||
            __builtin_add_overflow(consoleBytes, uint64_t(v.v_offset), &consoleBytes)) {
            consoleBytes = UINT64_MAX; // Rust rechaza una consola que no cabe en BAR0.
        }
        PolarisOwnDevice dev{&hw,         regRead,
                             regWrite,    vramRead,
                             vramWrite,   storeFence,
                             delayUs,     1,
                             bar0->getLength(),
                             uint64_t(v.v_baseAddr) & ~3ull,
                             consoleBytes,
                             bar0->getPhysicalAddress()};
        PolarisOwnReport rep{};
        uint32_t err = requested ? polaris_own_sdma1_word(&dev, kPolarisSdma1Fw, sizeof(kPolarisSdma1Fw), &rep, requested->unsigned32BitValue()) :
            polaris_own_sdma1_selftest(&dev, kPolarisSdma1Fw, sizeof(kPolarisSdma1Fw), &rep, dryRun);
        if (requested && rep.stage == 4 && !setProperty("SDMA1VerifiedWord", rep.seen, 32)) {
            err = 104;
            rep.stage = 3;
        }
        static const char *const kStages[] = {"?", "arranque", "relleno", "verificación", "relleno confirmado", "preflight de solo lectura", "control WRITE_LINEAR"};
        char line[160];
        snprintf(line, sizeof(line), "%s: etapa %s, error %u", (rep.stage == 4 || rep.stage == 5) ? "OK" : "FALLA",
                 kStages[rep.stage < 7 ? rep.stage : 0], err);
        publish("SDMA1Result", line);
        setProperty("SDMA1Stage", rep.stage, 32);
        setProperty("SDMA1Error", err, 32);
        setProperty("SDMA1MismatchReg", rep.mismatch_reg, 32);
        setProperty("SDMA1MismatchSeen", rep.mismatch_seen, 32);
        setProperty("SDMA1MismatchExpected", rep.mismatch_expected, 32);
        setProperty("SDMA1WaitedUs", rep.waited_us, 32);
        setProperty("SDMA1SignalSeen", rep.sample[1], 32);
        setProperty("SDMA1SignalExpected", rep.sample[2], 32);
        setProperty("SDMA1RptrWriteback", rep.sample[3], 32);
        setProperty("SDMA1WptrExpected", rep.sample[4], 32);
        setProperty("SDMA1FillsVerified", rep.fills_verified, 32);
        setProperty("SDMA1Seen", rep.seen, 32);
        setProperty("SDMA1SeenLast", rep.seen_last, 32);
        setProperty("SDMA1SentinelsOk", rep.sentinels_ok, 32);
        setProperty("SDMA1Status", rep.status[0], 32);
        setProperty("SDMA1RbRptr", rep.status[1], 32);
        setProperty("SDMA1ContextStatus", rep.status[2], 32);
        setProperty("SDMA1F32Cntl", rep.status[3], 32);
        setProperty("SDMA1UcodeVersion", rep.ucode_version, 32);
        setProperty("SDMA1WindowMC", rep.window_mc, 64);
        setProperty("SDMA1ConsoleMC", rep.console_mc, 64);
        setProperty("SDMA1ConsoleBytes", consoleBytes, 64);
        IOLog("PolarisProOwn: SDMA1 %s (visto 0x%08x/0x%08x, centinelas %u, %u us)\n", line,
              rep.seen, rep.seen_last, rep.sentinels_ok, rep.waited_us);
        IOLog("PolarisProOwn: ventana MC 0x%llx, consola MC 0x%llx (%llu bytes)\n",
              (unsigned long long)rep.window_mc, (unsigned long long)rep.console_mc,
              (unsigned long long)consoleBytes);
        ret = (rep.stage == 4 || rep.stage == 5) ? kIOReturnSuccess : kIOReturnError;
    } else {
        publish("SDMA1Result", "no pude mapear BAR5 o la ventana de BAR0");
    }
    if (win) win->release();
    if (sub) sub->release();
    if (regs) regs->release();
    return ret;
#endif
}
