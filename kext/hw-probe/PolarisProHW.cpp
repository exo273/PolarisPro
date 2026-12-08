// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Fase 6, PolarisProHW: sonda de la RX 580 en macOS.
//
// Paso 1/2 (polarispro_hw=1): solo lectura. Se acopla a la RX 580 (pci1002,67df) en su
// propia IOMatchCategory, sin desplazar a AMD9500Controller ni al framebuffer, lee una
// lista fija de registros por BAR5 y los publica en IOKit.
//
// Paso 3 (polarispro_hw=2, además pedido explícito de root): primera escritura. SDMA1
// carga su microcódigo y escribe 0xDEADBEEF en VRAM, como `sdma_v3_0_ring_test_ring`
// y la etapa D validada por VFIO (rings.rs). Solo se escriben los registros de la
// lista `kWritable`; anillo y writeback viven en el último MiB del BAR0, lejos de las
// superficies de pantalla, y su contenido se guarda y se restaura. Al terminar, pase o
// falle, SDMA1 queda detenido y la apertura del MC vuelve a sus valores.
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

namespace {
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

// --- Paso 3 -------------------------------------------------------------------------
// Registros (dwords). SDMA1 = SDMA0 + 0x200.
enum : uint32_t {
    MC_VM_FB_LOCATION = 0x0809,
    MC_VM_SYSTEM_APERTURE_LOW_ADDR = 0x080d,
    MC_VM_SYSTEM_APERTURE_HIGH_ADDR = 0x080e,
    MC_VM_SYSTEM_APERTURE_DEFAULT_ADDR = 0x080f,
    HDP_NONSURFACE_BASE = 0x0b01,
    HDP_DEBUG0 = 0x0bcc,
    HDP_MEM_COHERENCY_FLUSH_CNTL = 0x1520,
    CONFIG_MEMSIZE = 0x150a,
    GB_ADDR_CONFIG = 0x263e,
    S1_UCODE_ADDR = 0x3600,
    S1_UCODE_DATA = 0x3601,
    S1_CLK_CTRL = 0x3603,
    S1_CNTL = 0x3604,
    S1_CHICKEN_BITS = 0x3605,
    S1_TILING_CONFIG = 0x3606,
    S1_SEM_WAIT_FAIL_TIMER_CNTL = 0x3609,
    S1_STATUS_REG = 0x360d,
    S1_F32_CNTL = 0x3612,
    S1_GFX_RB_CNTL = 0x3680,
    S1_GFX_RB_BASE = 0x3681,
    S1_GFX_RB_BASE_HI = 0x3682,
    S1_GFX_RB_RPTR = 0x3683,
    S1_GFX_RB_WPTR = 0x3684,
    S1_GFX_RB_WPTR_POLL_CNTL = 0x3685,
    S1_GFX_RB_WPTR_POLL_ADDR_HI = 0x3686,
    S1_GFX_RB_WPTR_POLL_ADDR_LO = 0x3687,
    S1_GFX_RB_RPTR_ADDR_HI = 0x3688,
    S1_GFX_RB_RPTR_ADDR_LO = 0x3689,
    S1_GFX_IB_CNTL = 0x368a,
    S1_GFX_IB_RPTR = 0x368b,
    S1_GFX_IB_OFFSET = 0x368c,
    S1_GFX_CONTEXT_STATUS = 0x3691,
    S1_GFX_DOORBELL = 0x3692,
    S1_RLC0_IB_CNTL = 0x370a,
    S1_RLC1_IB_CNTL = 0x378a,
};

// Única lista de registros que el kext puede escribir.
constexpr uint32_t kWritable[] = {
    MC_VM_SYSTEM_APERTURE_LOW_ADDR, MC_VM_SYSTEM_APERTURE_HIGH_ADDR,
    MC_VM_SYSTEM_APERTURE_DEFAULT_ADDR, HDP_DEBUG0, HDP_MEM_COHERENCY_FLUSH_CNTL,
    S1_UCODE_ADDR, S1_UCODE_DATA, S1_CLK_CTRL, S1_CNTL, S1_CHICKEN_BITS, S1_TILING_CONFIG,
    S1_SEM_WAIT_FAIL_TIMER_CNTL, S1_F32_CNTL, S1_GFX_RB_CNTL, S1_GFX_RB_BASE,
    S1_GFX_RB_BASE_HI, S1_GFX_RB_RPTR, S1_GFX_RB_WPTR, S1_GFX_RB_WPTR_POLL_CNTL,
    S1_GFX_RB_WPTR_POLL_ADDR_HI, S1_GFX_RB_WPTR_POLL_ADDR_LO, S1_GFX_RB_RPTR_ADDR_HI,
    S1_GFX_RB_RPTR_ADDR_LO, S1_GFX_IB_CNTL, S1_GFX_IB_RPTR, S1_GFX_IB_OFFSET,
    S1_GFX_DOORBELL, S1_RLC0_IB_CNTL, S1_RLC1_IB_CNTL,
};

// Superficies primarias de los seis controladores de pantalla (DCE 11.2).
constexpr uint32_t kGrphEnable[] = {0x1a00, 0x1c00, 0x1e00, 0x4000, 0x4200, 0x4400};

// Ventana de trabajo: el último MiB de los primeros 256 MiB de VRAM (BAR0).
constexpr uint64_t kWindow = 0x0ff00000;
constexpr uint64_t kWindowBytes = 0x2000;   // anillo (4 KiB) + writeback (4 KiB)
constexpr uint64_t kRing = 0;
constexpr uint64_t kWb = 0x1000;
constexpr uint64_t kWbRptr = kWb + 0, kWbTest = kWb + 16, kWbPoll = kWb + 48;
constexpr uint32_t kRingDw = 1024;
constexpr uint32_t kPacketDw = 16;
constexpr uint32_t kPollUs = 200000;
constexpr uint32_t kSeed = 0xCAFEDEAD, kMagic = 0xDEADBEEF;

inline void storeFence() { __asm__ volatile("sfence" ::: "memory"); }

uint32_t crc32(const uint8_t *p, size_t n) {
    uint32_t c = ~0u;
    for (size_t i = 0; i < n; i++) {
        c ^= p[i];
        for (int k = 0; k < 8; k++) {
            c = (c >> 1) ^ (0xedb88320u & (0u - (c & 1)));
        }
    }
    return ~c;
}

class Mmio {
    volatile uint32_t *base_;

public:
    explicit Mmio(volatile uint32_t *base) : base_(base) {}
    uint32_t read(uint32_t reg) const { return base_[reg]; }
    bool write(uint32_t reg, uint32_t value) {
        for (uint32_t ok : kWritable) {
            if (ok == reg) {
                base_[reg] = value;
                return true;
            }
        }
        IOLog("PolarisProHW: escritura rechazada en 0x%04x\n", reg);
        return false;
    }
    void rmw(uint32_t reg, uint32_t clear, uint32_t set) { write(reg, (read(reg) & ~clear) | set); }
};
} // namespace

class PolarisProHW final : public IOService {
    OSDeclareDefaultStructors(PolarisProHW)
    uint32_t level_ = 0;
    uint32_t attempts_ = 0; // bit 0: sin apertura, bit 1: con apertura

public:
    IOService *probe(IOService *provider, SInt32 *score) override;
    bool start(IOService *provider) override;
    void stop(IOService *provider) override;
    IOReturn setProperties(OSObject *properties) override;

private:
    IOReturn runSdma1Test(bool aperture);
    void publish(const char *key, const char *value) {
        OSString *s = OSString::withCString(value);
        if (s) {
            setProperty(key, s);
            s->release();
        }
    }
};

OSDefineMetaClassAndStructors(PolarisProHW, IOService)

IOService *PolarisProHW::probe(IOService *provider, SInt32 *score) {
    uint32_t level = 0;
    if (!PE_parse_boot_argn("polarispro_hw", &level, sizeof(level)) || (level != 1 && level != 2)) {
        return nullptr;
    }
    IOPCIDevice *pci = OSDynamicCast(IOPCIDevice, provider);
    if (!pci || pci->configRead32(kIOPCIConfigVendorID) != kVendorDevice) {
        return nullptr;
    }
    level_ = level;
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
    setProperty("PolarisProHWLevel", level_, 32);
    map->release();
    IOLog("PolarisProHW: lectura completa; BAR5 desmapeado, sin escrituras\n");
    registerService();
    return true;
}

// `IORegistryEntrySetCFProperty(svc, "RunSDMA1Test", n)` desde root. n = 1: VMID 0 tal
// como lo dejó Apple; n = 2: además abre la apertura del sistema sobre toda la VRAM
// (rings::mc_program) y la restaura al final. Cada modo, una sola vez por arranque.
IOReturn PolarisProHW::setProperties(OSObject *properties) {
    OSDictionary *dict = OSDynamicCast(OSDictionary, properties);
    OSNumber *mode = dict ? OSDynamicCast(OSNumber, dict->getObject("RunSDMA1Test")) : nullptr;
    if (!mode || (mode->unsigned32BitValue() != 1 && mode->unsigned32BitValue() != 2)) {
        return kIOReturnUnsupported;
    }
    const uint32_t bit = mode->unsigned32BitValue();
    if (level_ != 2) {
        return kIOReturnNotPermitted;
    }
    if (!kauth_cred_issuser(kauth_cred_get())) {
        return kIOReturnNotPrivileged;
    }
    if (attempts_ & bit) {
        return kIOReturnBusy;
    }
    attempts_ |= bit;
    return runSdma1Test(bit == 2);
}

IOReturn PolarisProHW::runSdma1Test(bool aperture) {
#ifndef POLARIS_HAVE_SDMA1_FW
    publish("SDMA1Result", "sin firmware: compilar con target/firmware/amdgpu/polaris10_sdma1.bin");
    return kIOReturnUnsupported;
#else
    IOPCIDevice *pci = OSDynamicCast(IOPCIDevice, getProvider());
    // Firmware: cabecera común v1 de amdgpu y CRC del archivo.
    const uint8_t *fw = kPolarisSdma1Fw;
    auto u32at = [fw](size_t o) {
        return (uint32_t)fw[o] | (uint32_t)fw[o + 1] << 8 | (uint32_t)fw[o + 2] << 16 |
               (uint32_t)fw[o + 3] << 24;
    };
    const uint32_t fwSize = u32at(0), ucodeVersion = u32at(16), ucodeBytes = u32at(20),
                   ucodeOffset = u32at(24), fwCrc = u32at(28);
    if (fwSize != sizeof(kPolarisSdma1Fw) || ucodeBytes % 4 || ucodeOffset + ucodeBytes > fwSize ||
        crc32(fw + 32, fwSize - 32) != fwCrc) {
        publish("SDMA1Result", "firmware inválido");
        return kIOReturnBadArgument;
    }

    IOMemoryMap *regs = pci ? pci->mapDeviceMemoryWithRegister(kIOPCIConfigBaseAddress5) : nullptr;
    IOMemoryMap *bar0 =
        // Combinación de escritura, como mapea Linux la VRAM: no crear un alias UC de la
        // memoria que el framebuffer de Apple ya usa. Cada tanda de escrituras cierra con sfence.
        pci ? pci->mapDeviceMemoryWithRegister(kIOPCIConfigBaseAddress0, kIOMapWriteCombineCache)
            : nullptr;
    if (!regs || regs->getLength() < kMinMmio || !bar0 ||
        bar0->getLength() < kWindow + kWindowBytes) {
        publish("SDMA1Result", "no pude mapear BAR5 o BAR0");
        if (regs) regs->release();
        if (bar0) bar0->release();
        return kIOReturnNoResources;
    }
    Mmio m((volatile uint32_t *)regs->getVirtualAddress());
    volatile uint32_t *vram = (volatile uint32_t *)(bar0->getVirtualAddress() + kWindow);

    // Topología: BAR0 debe empezar en la base de la VRAM y la ventana no debe tocar la
    // pantalla (32 MiB por superficie es más que 1080p, 4K o varias en mosaico).
    const uint64_t fb = (uint64_t)(m.read(MC_VM_FB_LOCATION) & 0xffff) << 24;
    const uint64_t vramBytes = (uint64_t)m.read(CONFIG_MEMSIZE) << 20;
    const uint64_t win = fb + kWindow;
    const char *why = nullptr;
    if (m.read(HDP_NONSURFACE_BASE) != (uint32_t)(fb >> 8)) {
        why = "BAR0 no empieza en la base de la VRAM";
    }
    for (uint32_t base : kGrphEnable) {
        if (why || !(m.read(base) & 1)) {
            continue;
        }
        const uint64_t s = ((uint64_t)m.read(base + 7) << 32) | (m.read(base + 4) & ~0xffu);
        if (s < win + kWindowBytes && win < s + (32ull << 20)) {
            why = "la ventana se solapa con una superficie de pantalla";
        }
    }
    if (!why && (m.read(S1_GFX_RB_CNTL) & 1)) {
        why = "SDMA1 ya tiene un anillo activo";
    }
    if (why) {
        publish("SDMA1Result", why);
        regs->release();
        bar0->release();
        return kIOReturnNotReady;
    }

    // Guardar la ventana y la apertura del MC.
    uint32_t *saved = (uint32_t *)IOMallocZero(kWindowBytes);
    if (!saved) {
        regs->release();
        bar0->release();
        return kIOReturnNoMemory;
    }
    for (uint32_t i = 0; i < kWindowBytes / 4; i++) {
        saved[i] = vram[i];
    }
    const uint32_t apLow = m.read(MC_VM_SYSTEM_APERTURE_LOW_ADDR),
                   apHigh = m.read(MC_VM_SYSTEM_APERTURE_HIGH_ADDR),
                   apDef = m.read(MC_VM_SYSTEM_APERTURE_DEFAULT_ADDR);
    auto halt = [&m]() {
        m.rmw(S1_GFX_RB_CNTL, 1, 0);
        m.rmw(S1_GFX_IB_CNTL, 1, 0);
        m.rmw(S1_F32_CNTL, 0, 1);
    };
    auto flushHdp = [&m]() {
        m.write(HDP_MEM_COHERENCY_FLUSH_CNTL, 1);
        (void)m.read(HDP_MEM_COHERENCY_FLUSH_CNTL);
    };
    auto invalidateHdp = [&m]() {
        m.write(HDP_DEBUG0, 1);
        (void)m.read(HDP_DEBUG0);
    };
    IOLog("PolarisProHW: SDMA1: inicio (VRAM MC 0x%llx, ventana 0x%llx)\n", fb, win);

    setProperty("SDMA1UcodeAddrBefore", m.read(S1_UCODE_ADDR), 32);
    // sdma_v3_0_start / gfx_resume solo para SDMA1 (rings.rs, validado por VFIO).
    halt();
    m.rmw(S1_CHICKEN_BITS, 0xfc910007, 0x00810007);
    m.rmw(S1_CLK_CTRL, 0xff000fff, 0);
    m.rmw(S1_GFX_IB_CNTL, 0x800f0111, 0x100);
    m.rmw(S1_RLC0_IB_CNTL, 0x800f0111, 0x100);
    m.rmw(S1_RLC1_IB_CNTL, 0x800f0111, 0x100);
    m.rmw(S1_CNTL, (1u << 18) | 1u, 1u << 1); // sin ctx switch ni TRAP, ATC_L1 encendido
    // sdma_v3_0_load_microcode (carga directa).
    m.write(S1_UCODE_ADDR, 0);
    for (uint32_t i = 0; i < ucodeBytes / 4; i++) {
        m.write(S1_UCODE_DATA, u32at(ucodeOffset + 4 * i));
    }
    m.write(S1_UCODE_ADDR, ucodeVersion);
    if (aperture) {
        // Apertura del sistema = toda la VRAM (rings::mc_program).
        m.write(MC_VM_SYSTEM_APERTURE_LOW_ADDR, (uint32_t)(fb >> 12));
        m.write(MC_VM_SYSTEM_APERTURE_HIGH_ADDR, (uint32_t)((fb + vramBytes - 1) >> 12));
        m.write(MC_VM_SYSTEM_APERTURE_DEFAULT_ADDR, (uint32_t)((win + kWb) >> 12));
    }

    // Anillo: NOP, WRITE_LINEAR de un dword y relleno a 16 dwords.
    for (uint32_t i = 0; i < kRingDw; i++) {
        vram[kRing / 4 + i] = 0;
    }
    const uint64_t target = win + kWbTest;
    const uint32_t packet[kPacketDw] = {2, (uint32_t)target, (uint32_t)(target >> 32), 1, kMagic};
    for (uint32_t i = 0; i < kPacketDw; i++) {
        vram[kRing / 4 + i] = packet[i];
    }
    vram[kWbRptr / 4] = 0;
    vram[kWbPoll / 4] = 0;
    vram[kWbTest / 4] = kSeed;
    storeFence();

    m.write(S1_TILING_CONFIG, m.read(GB_ADDR_CONFIG) & 0x70);
    m.write(S1_SEM_WAIT_FAIL_TIMER_CNTL, 0);
    uint32_t rb = m.read(S1_GFX_RB_CNTL);
    rb = (rb & ~0x3eu & ~0x0f000000u) | (10u << 1); // RB_SIZE = log2(1024), VMID 0
    m.write(S1_GFX_RB_CNTL, rb);
    m.write(S1_GFX_RB_RPTR, 0);
    m.write(S1_GFX_RB_WPTR, 0);
    m.write(S1_GFX_IB_RPTR, 0);
    m.write(S1_GFX_IB_OFFSET, 0);
    const uint64_t rptrWb = win + kWbRptr, ring = win + kRing, poll = win + kWbPoll;
    m.write(S1_GFX_RB_RPTR_ADDR_HI, (uint32_t)(rptrWb >> 32));
    m.write(S1_GFX_RB_RPTR_ADDR_LO, (uint32_t)rptrWb & ~3u);
    rb |= 1u << 12; // RPTR_WRITEBACK_ENABLE
    m.write(S1_GFX_RB_BASE, (uint32_t)(ring >> 8));
    m.write(S1_GFX_RB_BASE_HI, (uint32_t)(ring >> 40));
    m.rmw(S1_GFX_DOORBELL, 1u << 28, 0);
    m.write(S1_GFX_RB_WPTR_POLL_ADDR_LO, (uint32_t)poll);
    m.write(S1_GFX_RB_WPTR_POLL_ADDR_HI, (uint32_t)(poll >> 32));
    m.rmw(S1_GFX_RB_WPTR_POLL_CNTL, 1, 0);
    m.write(S1_GFX_RB_CNTL, rb | 1);
    m.rmw(S1_GFX_IB_CNTL, 0, 1);
    flushHdp();

    // Arrancar y publicar WPTR (bytes).
    m.rmw(S1_F32_CNTL, 1, 0);
    m.write(S1_GFX_RB_WPTR, kPacketDw * 4);
    uint32_t seen = 0, waited = 0;
    bool passed = false;
    for (; waited < kPollUs; waited += 10) {
        invalidateHdp();
        seen = vram[kWbTest / 4];
        if (seen == kMagic) {
            passed = true;
            break;
        }
        IODelay(10);
    }
    const uint32_t status = m.read(S1_STATUS_REG), rptr = m.read(S1_GFX_RB_RPTR),
                   ctx = m.read(S1_GFX_CONTEXT_STATUS), f32 = m.read(S1_F32_CNTL);
    invalidateHdp();
    const uint32_t wbRptr = vram[kWbRptr / 4];

    // Dejar todo como estaba: SDMA1 detenido, apertura y ventana restauradas.
    halt();
    if (aperture) {
        m.write(MC_VM_SYSTEM_APERTURE_LOW_ADDR, apLow);
        m.write(MC_VM_SYSTEM_APERTURE_HIGH_ADDR, apHigh);
        m.write(MC_VM_SYSTEM_APERTURE_DEFAULT_ADDR, apDef);
    }
    for (uint32_t i = 0; i < kWindowBytes / 4; i++) {
        vram[i] = saved[i];
    }
    storeFence();
    flushHdp();
    IOFree(saved, kWindowBytes);

    setProperty("SDMA1Aperture", aperture);
    setProperty("SDMA1Seen", seen, 32);
    setProperty("SDMA1WaitedUs", waited, 32);
    setProperty("SDMA1Status", status, 32);
    setProperty("SDMA1RbRptr", rptr, 32);
    setProperty("SDMA1WbRptr", wbRptr, 32);
    setProperty("SDMA1ContextStatus", ctx, 32);
    setProperty("SDMA1F32CntlAtEnd", f32, 32);
    setProperty("SDMA1UcodeVersion", ucodeVersion, 32);
    publish("SDMA1Result", passed ? "OK: SDMA1 escribió 0xDEADBEEF en VRAM"
                                  : "FALLA: SDMA1 no escribió en VRAM");
    IOLog("PolarisProHW: SDMA1: %s (leído 0x%08x, %u us, status 0x%08x, rptr 0x%x, wb 0x%x)\n",
          passed ? "OK" : "FALLA", seen, waited, status, rptr, wbRptr);
    regs->release();
    bar0->release();
    return passed ? kIOReturnSuccess : kIOReturnTimeout;
#endif
}

void PolarisProHW::stop(IOService *provider) {
    IOLog("PolarisProHW: stop\n");
    IOService::stop(provider);
}
