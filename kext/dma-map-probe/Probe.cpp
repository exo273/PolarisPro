// SPDX-License-Identifier: GPL-3.0-only
#include <IOKit/IOLib.h>
#include <IOKit/IOBufferMemoryDescriptor.h>
#include <IOKit/IODMACommand.h>
#include <IOKit/IOMapper.h>
#include <IOKit/pci/IOPCIDevice.h>
#include <mach/kmod.h>
#include <pexpert/pexpert.h>
#include <pexpert/i386/boot.h>
#include <sys/kauth.h>
#include "Admission.h"
#include "Segment.h"
#include "Lifetime.h"

// Research only until the PCI provider can serialize VT-d domain changes.
static constexpr bool kAllowLiveMapping = false;
static ProbeLifetime lifetime;

class PolarisProMapProbe : public IOService {
    OSDeclareDefaultStructors(PolarisProMapProbe)
public:
    bool start(IOService *provider) override;
    IOReturn setProperties(OSObject *properties) override;
};
OSDefineMetaClassAndStructors(PolarisProMapProbe, IOService)

static bool matchesId(IOService *device, const char *key, uint32_t expected) {
    OSSharedPtr<OSObject> prop = device->copyProperty(key);
    auto *data = OSDynamicCast(OSData, prop.get());
    uint32_t value = 0;
    if (!data || data->getLength() != sizeof(value)) return false;
    memcpy(&value, data->getBytesNoCopy(), sizeof(value));
    return value == expected;
}

static const char *runMappingCheck() {
    OSSharedPtr<OSDictionary> match = IOService::serviceMatching("IOPCIDevice");
    if (!match) return "failed: matching";
    OSSharedPtr<OSIterator> devices = IOService::getMatchingServices(match.get());
    if (!devices) return "failed: enumeration";
    IOPCIDevice *target = nullptr;
    while (auto *obj = devices->getNextObject()) {
        auto *dev = OSDynamicCast(IOPCIDevice, obj);
        if (!dev || !matchesId(dev, "vendor-id", 0x1002) || !matchesId(dev, "device-id", 0x67df) ||
            !matchesId(dev, "class-code", 0x030000)) continue;
        if (target) return "denied: ambiguous GPU";
        target = dev;
    }
    if (!target || target->isInactive()) return "denied: no active RX 580";
    OSSharedPtr<IOPCIDevice> retained(target, OSRetain);
    OSSharedPtr<OSObject> parent = retained->copyProperty("iommu-parent");
    auto *mapper = OSDynamicCast(IOMapper, parent.get());
    if (!mapper || !mapper->metaCast("AppleVTDDeviceMapper"))
        return "denied: no per-device AppleVTD mapper";
    constexpr unsigned page = 4096;
    OSSharedPtr<IOBufferMemoryDescriptor> ram = IOBufferMemoryDescriptor::inTaskWithOptions(
        kernel_task, kIODirectionOut | kIOMemoryMapperNone, page, page);
    if (!ram) return "failed: allocate RAM";
    bzero(ram->getBytesNoCopy(), page);
    OSSharedPtr<IODMACommand> cmd = IODMACommand::withSpecification(IODMACommand::OutputHost64, 32, page,
                                               IODMACommand::kMapped, page, page, mapper);
    if (!cmd || cmd->setMemoryDescriptor(ram.get(), false) != kIOReturnSuccess)
        return "failed: configure command";
    auto sameProvider = [&] {
        OSSharedPtr<OSObject> current = retained->copyProperty("iommu-parent");
        return !retained->isInactive() && current.get() == parent.get();
    };
    if (!sameProvider()) return "failed: provider changed before mapping";
    // Preserve the backing and command even if prepare partially succeeds.
    // Reboot, not a cleanup return code, ends this diagnostic reservation.
    (void)OSSharedPtr<IOPCIDevice>(retained).detach();
    (void)OSSharedPtr<OSObject>(parent).detach();
    (void)OSSharedPtr<IOBufferMemoryDescriptor>(ram).detach();
    (void)OSSharedPtr<IODMACommand>(cmd).detach();
    const auto prepared = cmd->prepare(0, page, false, false);
    if (prepared != kIOReturnSuccess) {
        IOLog("PolarisProMapProbe: prepare=%#x; resources retained\n", prepared);
        return "failed: prepare mapping; resources retained until reboot";
    }
    IODMACommand::Segment64 segment{};
    UInt32 count = 1;
    UInt64 offset = 0;
    const bool valid = cmd->gen64IOVMSegments(&offset, &segment, &count) == kIOReturnSuccess &&
                       validProbeSegment(segment.fIOVMAddr, segment.fLength, offset, count, page);
    // Never give the IOVA to hardware, including on success.
    if (!sameProvider()) return "failed: provider changed; resources retained until reboot";
    return valid ? "OK: valid segment; resources retained until reboot; no GPU submission"
                 : "failed: segment; resources retained until reboot";
}

bool PolarisProMapProbe::start(IOService *provider) {
    if (!kAllowLiveMapping) return false;
    if (!mapProbeBootAllowed(PE_boot_args(), BOOT_LINE_LENGTH) || !IOService::start(provider)) return false;
    registerService();
    return true;
}

IOReturn PolarisProMapProbe::setProperties(OSObject *properties) {
    if (!kAllowLiveMapping) return kIOReturnUnsupported;
    auto *dict = OSDynamicCast(OSDictionary, properties);
    if (!dict || dict->getCount() != 1 || dict->getObject("RunMapProbe") != kOSBooleanTrue)
        return kIOReturnBadArgument;
    if (!kauth_cred_issuser(kauth_cred_get())) return kIOReturnNotPrivileged;
    if (isInactive() || !mapProbeBootAllowed(PE_boot_args(), BOOT_LINE_LENGTH)) return kIOReturnNotPermitted;
    if (!lifetime.tryRun()) return kIOReturnBusy;
    const char *result = runMappingCheck();
    IOLog("PolarisProMapProbe: %s\n", result);
    if (!setProperty("MapProbeResult", result)) return kIOReturnNoResources;
    return result[0] == 'O' && result[1] == 'K' ? kIOReturnSuccess : kIOReturnError;
}

extern "C" kern_return_t MapProbeStart(kmod_info_t *, void *) {
    return KERN_SUCCESS;
}
extern "C" kern_return_t MapProbeStop(kmod_info_t *, void *) { return lifetime.tryStop() ? KERN_SUCCESS : KERN_FAILURE; }
extern "C" {
KMOD_EXPLICIT_DECL(cl.polarispro.mapprobe, "0.3.0", MapProbeStart, MapProbeStop)
kmod_start_func_t *_realmain = MapProbeStart;
kmod_stop_func_t *_antimain = MapProbeStop;
}
