// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Fase 5: IOUserClient de PolarisPro, backend software (NO toca la GPU).
//
// PolarisProUC matchea IOResources (como el kext de laboratorio original), nunca
// pci1002,67df: reclamar la RX 580 desde macOS sigue prohibido hasta tener una
// recuperación probada. El usuario abre el servicio con IOServiceOpen y llama a
// los selectores de `polaris_pro_core::uapi` (INFO, BO, VM, FILL, FENCE). Toda la
// validación vive en Rust; este archivo solo hace de puente con IOKit y aporta la
// memoria de los buffers (IOBufferMemoryDescriptor compartible con el usuario).
#include <IOKit/IOService.h>
#include <IOKit/IOUserClient.h>
#include <IOKit/IOBufferMemoryDescriptor.h>
#include <IOKit/IOLib.h>
#include <IOKit/IOLocks.h>

extern "C" {
size_t polaris_uc_state_size(void);
uint32_t polaris_uc_max_bos(void);
uint32_t polaris_uc_init(uint8_t *mem, size_t len);
uint32_t polaris_uc_call(uint8_t *state, uint32_t selector, const uint64_t *in, uint32_t n_in,
                         uint64_t *out, uint32_t n_out);
struct PolarisUcFill {
    uint32_t slot;
    uint32_t value;
    uint64_t offset;
    uint64_t bytes;
    uint64_t seq;
};
bool polaris_uc_pending_fill(uint8_t *state, PolarisUcFill *out);
uint32_t polaris_uc_signal(uint8_t *state, uint64_t seq);
uint32_t polaris_uc_bo(uint8_t *state, uint64_t handle, uint32_t *slot, uint64_t *bytes);
void polaris_uc_fini(uint8_t *state);
}

// Status de Rust -> IOReturn.
static IOReturn toIOReturn(uint32_t s) {
    switch (s) {
    case 0: return kIOReturnSuccess;
    case 1: return kIOReturnBadArgument;
    case 2: return kIOReturnNoSpace;
    case 3: return kIOReturnNotFound;
    case 4: return kIOReturnBusy;
    case 5: return kIOReturnNotFound;
    case 6: return kIOReturnUnsupported;
    case 7: return kIOReturnNotReady;
    default: return kIOReturnError;
    }
}

enum { kMaxBos = 32, kSelectorBoCreate = 1, kSelectorBoFree = 2,
       kSelectorFill = 6, kSelectorSubmitFill = 15 };

class PolarisProUC final : public IOService {
    OSDeclareDefaultStructors(PolarisProUC)
public:
    bool start(IOService *provider) override;
    void stop(IOService *provider) override;
};

class PolarisProUCClient final : public IOUserClient {
    OSDeclareDefaultStructors(PolarisProUCClient)
    task_t task_ = nullptr;
    IOLock *lock_ = nullptr;
    uint8_t *state_ = nullptr;
    size_t stateBytes_ = 0;
    IOBufferMemoryDescriptor *bos_[kMaxBos] = {};

public:
    bool initWithTask(task_t owningTask, void *securityToken, UInt32 type,
                      OSDictionary *properties) override;
    bool start(IOService *provider) override;
    IOReturn clientClose() override;
    void free() override;
    IOReturn externalMethod(uint32_t selector, IOExternalMethodArguments *args,
                            IOExternalMethodDispatch *dispatch, OSObject *target,
                            void *reference) override;
    IOReturn clientMemoryForType(UInt32 type, IOOptionBits *options,
                                 IOMemoryDescriptor **memory) override;

private:
    IOReturn runFill();
};

OSDefineMetaClassAndStructors(PolarisProUC, IOService)
OSDefineMetaClassAndStructors(PolarisProUCClient, IOUserClient)

bool PolarisProUC::start(IOService *provider) {
    if (!IOService::start(provider)) {
        return false;
    }
    if (polaris_uc_max_bos() != kMaxBos) {
        IOLog("PolarisProUC: ABI Rust/C++ distinta (max_bos %u)\n", polaris_uc_max_bos());
        return false;
    }
    IOLog("PolarisProUC: start, backend software, estado Rust %lu bytes\n",
          (unsigned long)polaris_uc_state_size());
    registerService();
    return true;
}

void PolarisProUC::stop(IOService *provider) {
    IOLog("PolarisProUC: stop\n");
    IOService::stop(provider);
}

bool PolarisProUCClient::initWithTask(task_t owningTask, void *securityToken, UInt32 type,
                                      OSDictionary *properties) {
    if (!IOUserClient::initWithTask(owningTask, securityToken, type, properties)) {
        return false;
    }
    // Solo root mientras el ABI sea experimental.
    if (clientHasPrivilege(securityToken, kIOClientPrivilegeAdministrator) != kIOReturnSuccess) {
        IOLog("PolarisProUC: cliente sin privilegio de administrador\n");
        return false;
    }
    task_ = owningTask;
    return true;
}

bool PolarisProUCClient::start(IOService *provider) {
    if (!OSDynamicCast(PolarisProUC, provider) || !IOUserClient::start(provider)) {
        return false;
    }
    lock_ = IOLockAlloc();
    stateBytes_ = polaris_uc_state_size();
    // IOMalloc alinea a 16 bytes, lo que exige polaris_uc_init.
    state_ = (uint8_t *)IOMallocZero(stateBytes_);
    if (!lock_ || !state_ || polaris_uc_init(state_, stateBytes_) != 0) {
        IOLog("PolarisProUC: no pude crear el estado del cliente\n");
        return false;
    }
    return true;
}

IOReturn PolarisProUCClient::clientClose() {
    terminate();
    return kIOReturnSuccess;
}

void PolarisProUCClient::free() {
    for (auto &bo : bos_) {
        if (bo) {
            bo->release();
            bo = nullptr;
        }
    }
    if (state_) {
        polaris_uc_fini(state_);
        IOFree(state_, stateBytes_);
        state_ = nullptr;
    }
    if (lock_) {
        IOLockFree(lock_);
        lock_ = nullptr;
    }
    IOUserClient::free();
}

// Ejecuta el relleno pendiente con la CPU (backend software) y señala el fence.
IOReturn PolarisProUCClient::runFill() {
    PolarisUcFill f;
    if (!polaris_uc_pending_fill(state_, &f)) {
        return kIOReturnError;
    }
    IOBufferMemoryDescriptor *bo = f.slot < kMaxBos ? bos_[f.slot] : nullptr;
    if (!bo || f.offset + f.bytes > bo->getLength()) {
        return kIOReturnError;
    }
    uint32_t *p = (uint32_t *)((uint8_t *)bo->getBytesNoCopy() + f.offset);
    for (uint64_t i = 0; i < f.bytes / 4; i++) {
        p[i] = f.value;
    }
    return toIOReturn(polaris_uc_signal(state_, f.seq));
}

IOReturn PolarisProUCClient::externalMethod(uint32_t selector, IOExternalMethodArguments *args,
                                            IOExternalMethodDispatch *, OSObject *, void *) {
    // Solo escalares: nada de estructuras ni llamadas asíncronas.
    if (args->structureInputSize || args->structureOutputSize || args->structureInputDescriptor ||
        args->structureOutputDescriptor || args->asyncWakePort) {
        return kIOReturnBadArgument;
    }
    IOLockLock(lock_);
    uint64_t *out = args->scalarOutput;
    uint32_t nOut = args->scalarOutputCount;
    uint32_t st = polaris_uc_call(state_, selector, args->scalarInput, args->scalarInputCount, out,
                                  nOut);
    IOReturn ret = toIOReturn(st);
    if (ret == kIOReturnSuccess && selector == kSelectorBoCreate) {
        // Rust eligió slot y tamaño: crear la memoria compartible del BO.
        uint32_t slot = 0;
        uint64_t bytes = 0;
        if (polaris_uc_bo(state_, out[0], &slot, &bytes) != 0 || slot >= kMaxBos) {
            ret = kIOReturnError;
        } else {
            if (bos_[slot]) {
                bos_[slot]->release();
            }
            bos_[slot] = IOBufferMemoryDescriptor::inTaskWithOptions(
                kernel_task, kIODirectionInOut | kIOMemoryKernelUserShared, bytes, 4096);
            if (!bos_[slot]) {
                uint64_t h = out[0];
                polaris_uc_call(state_, kSelectorBoFree, &h, 1, nullptr, 0);
                ret = kIOReturnNoMemory;
            } else {
                bzero(bos_[slot]->getBytesNoCopy(), bytes);
            }
        }
    } else if (ret == kIOReturnSuccess && selector == kSelectorBoFree) {
        uint32_t slot = args->scalarInput[0] & 0xff;
        if (slot < kMaxBos && bos_[slot]) {
            bos_[slot]->release();
            bos_[slot] = nullptr;
        }
    } else if (ret == kIOReturnSuccess &&
               (selector == kSelectorFill || selector == kSelectorSubmitFill)) {
        ret = runFill();
    }
    IOLockUnlock(lock_);
    return ret;
}

// type = handle del BO: el usuario lo mapea con IOConnectMapMemory64.
IOReturn PolarisProUCClient::clientMemoryForType(UInt32 type, IOOptionBits *options,
                                                 IOMemoryDescriptor **memory) {
    IOLockLock(lock_);
    uint32_t slot = 0;
    uint64_t bytes = 0;
    IOReturn ret = toIOReturn(polaris_uc_bo(state_, type, &slot, &bytes));
    if (ret == kIOReturnSuccess && (slot >= kMaxBos || !bos_[slot])) {
        ret = kIOReturnNotFound;
    }
    if (ret == kIOReturnSuccess) {
        bos_[slot]->retain();
        *memory = bos_[slot];
        *options = 0;
    }
    IOLockUnlock(lock_);
    return ret;
}
