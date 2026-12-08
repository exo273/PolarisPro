// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Ejercita el IOUserClient de PolarisProUC desde espacio de usuario (como root):
// INFO, crear un BO, mapearlo en la VM del cliente, consultarlo, rellenarlo en el
// kernel, esperar el fence, leerlo desde el usuario por IOConnectMapMemory64,
// errores esperados, desmapear y liberar. Imprime OK/FALLA por paso.
#include <IOKit/IOKitLib.h>
#include <inttypes.h>
#include <stdio.h>
#include <string.h>

static int fails = 0;
#define CHECK(cond, ...)                                                                           \
    do {                                                                                           \
        if (cond) {                                                                                \
            printf("[ OK ] ");                                                                     \
        } else {                                                                                   \
            printf("[FALLA] ");                                                                    \
            fails++;                                                                               \
        }                                                                                          \
        printf(__VA_ARGS__);                                                                       \
        printf("\n");                                                                              \
    } while (0)

static kern_return_t call(io_connect_t c, uint32_t sel, const uint64_t *in, uint32_t nin,
                          uint64_t *out, uint32_t nout) {
    uint32_t n = nout;
    kern_return_t kr = IOConnectCallScalarMethod(c, sel, in, nin, out, out ? &n : NULL);
    if (kr == KERN_SUCCESS && n != nout) {
        return kIOReturnError;
    }
    return kr;
}

int main(void) {
    io_service_t svc =
        IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("PolarisProUC"));
    if (!svc) {
        printf("[FALLA] no encuentro el servicio PolarisProUC (¿kext cargado?)\n");
        return 2;
    }
    io_connect_t c = 0;
    kern_return_t kr = IOServiceOpen(svc, mach_task_self(), 0, &c);
    IOObjectRelease(svc);
    if (kr != KERN_SUCCESS) {
        printf("[FALLA] IOServiceOpen: 0x%x (¿falta sudo?)\n", kr);
        return 2;
    }

    uint64_t info[6] = {0};
    kr = call(c, 0, NULL, 0, info, 6);
    CHECK(kr == 0 && info[0] == 2 && info[1] == 0,
          "INFO: abi %" PRIu64 ", backend %" PRIu64 " (software), VA 0x%" PRIx64 "+%" PRIu64
          " MiB, BO max %" PRIu64 " MiB",
          info[0], info[1], info[2], info[3] >> 20, info[5] >> 20);
    if (fails) {
        IOServiceClose(c);
        return 1;
    }
    uint64_t va = info[2] + (1 << 20);

    uint64_t bo[3] = {0};
    kr = call(c, 1, (uint64_t[]){3 * 65536 - 100}, 1, bo, 3);
    CHECK(kr == 0 && bo[2] == 3 * 65536, "BO_CREATE: handle 0x%" PRIx64 ", dir 0x%" PRIx64
                                          ", %" PRIu64 " bytes (0x%x)",
          bo[0], bo[1], bo[2], kr);
    uint64_t h = bo[0];

    uint64_t ptes = 0;
    kr = call(c, 3, (uint64_t[]){h, 0x10000, va, 0x20000, 1}, 5, &ptes, 1);
    CHECK(kr == 0 && ptes == 32, "VM_MAP: 128 KiB RW en VA 0x%" PRIx64 ", %" PRIu64 " PTE (0x%x)",
          va, ptes, kr);
    uint64_t q[2] = {0};
    kr = call(c, 5, (uint64_t[]){va + 0x1234}, 1, q, 2);
    CHECK(kr == 0 && q[0] == bo[1] + 0x11234 && (q[1] & 0x67) == 0x67,
          "VM_QUERY: VA+0x1234 -> 0x%" PRIx64 ", flags PTE 0x%" PRIx64, q[0], q[1]);
    kr = call(c, 5, (uint64_t[]){va + 0x20000}, 1, q, 2);
    CHECK(kr == kIOReturnNotFound, "VM_QUERY fuera del mapeo: NotFound (0x%x)", kr);

    uint64_t fence = 0;
    kr = call(c, 6, (uint64_t[]){h, 0x10000, 0x20000, 0xdeadbeef}, 4, &fence, 1);
    CHECK(kr == 0 && fence == 1, "FILL: 128 KiB con 0xdeadbeef, fence %" PRIu64 " (0x%x)", fence,
          kr);
    uint64_t done = 0;
    kr = call(c, 7, (uint64_t[]){fence}, 1, &done, 1);
    CHECK(kr == 0 && done >= fence, "FENCE_WAIT: completado %" PRIu64, done);

    mach_vm_address_t addr = 0;
    mach_vm_size_t size = 0;
    kr = IOConnectMapMemory64(c, (uint32_t)h, mach_task_self(), &addr, &size, kIOMapAnywhere);
    CHECK(kr == 0 && size == bo[2], "MAP al usuario: %" PRIu64 " bytes en %p (0x%x)", size,
          (void *)addr, kr);
    if (kr == 0 && size >= 0x30000) {
        const uint32_t *p = (const uint32_t *)addr;
        size_t bad = 0, untouched = 0;
        for (size_t i = 0; i < 0x10000 / 4; i++) {
            untouched += p[i] != 0;
        }
        for (size_t i = 0x10000 / 4; i < 0x30000 / 4; i++) {
            bad += p[i] != 0xdeadbeef;
        }
        CHECK(bad == 0 && untouched == 0,
              "lectura desde el usuario: 32768 dwords = 0xdeadbeef (%zu distintos), primeros 64 "
              "KiB intactos (%zu distintos)",
              bad, untouched);
        uint64_t ctx = 0, sync = 0, point = 0;
        kr = call(c, 8, NULL, 0, &ctx, 1);
        CHECK(kr == 0 && ctx != 0, "CTX_CREATE (0x%x)", kr);
        kr = call(c, 10, (uint64_t[]){0}, 1, &sync, 1);
        CHECK(kr == 0 && sync != 0, "SYNC_CREATE (0x%x)", kr);
        uint64_t submit[] = {ctx, h, 4, 8, 0x12345678, sync, 1, sync, 2};
        kr = call(c, 15, submit, 9, &fence, 1);
        CHECK(kr == kIOReturnNotReady && p[1] == 0 && p[2] == 0,
              "SUBMIT_FILL no modifica el BO si falta la dependencia (0x%x)", kr);
        kr = call(c, 13, (uint64_t[]){sync, 1}, 2, NULL, 0);
        CHECK(kr == 0, "SYNC_SIGNAL (0x%x)", kr);
        kr = call(c, 15, submit, 9, &fence, 1);
        CHECK(kr == 0 && fence == 2 && p[0] == 0 && p[1] == 0x12345678 &&
              p[2] == 0x12345678 && p[3] == 0, "SUBMIT_FILL: datos y vecinos (0x%x)", kr);
        kr = call(c, 12, &sync, 1, &point, 1);
        CHECK(kr == 0 && point == 2, "SYNC_QUERY: punto completado %" PRIu64, point);
        kr = call(c, 14, (uint64_t[]){sync, 3}, 2, NULL, 0);
        CHECK(kr == kIOReturnNotReady, "SYNC_POLL: punto futuro (0x%x)", kr);
        kr = call(c, 11, &sync, 1, NULL, 0);
        CHECK(kr == 0, "SYNC_DESTROY (0x%x)", kr);
        kr = call(c, 9, &ctx, 1, NULL, 0);
        CHECK(kr == 0, "CTX_DESTROY (0x%x)", kr);
    }
    if (addr != 0) {
        IOConnectUnmapMemory64(c, (uint32_t)h, mach_task_self(), addr);
    }

    kr = call(c, 2, (uint64_t[]){h}, 1, NULL, 0);
    CHECK(kr == kIOReturnBusy, "BO_FREE con mapeo vivo: Busy (0x%x)", kr);
    kr = call(c, 3, (uint64_t[]){h, 0, va, 0x1000, 0}, 5, &ptes, 1);
    CHECK(kr == kIOReturnBusy, "VM_MAP solapado: Busy (0x%x)", kr);
    kr = call(c, 3, (uint64_t[]){h, 0, va + 0x40800, 0x1000, 0}, 5, &ptes, 1);
    CHECK(kr == kIOReturnBadArgument, "VM_MAP desalineado: BadArgument (0x%x)", kr);
    kr = call(c, 6, (uint64_t[]){h, 0x2fffc, 8, 1}, 4, &fence, 1);
    CHECK(kr == kIOReturnBadArgument, "FILL fuera del BO: BadArgument (0x%x)", kr);
    kr = call(c, UINT32_MAX, NULL, 0, NULL, 0);
    CHECK(kr == kIOReturnUnsupported, "selector desconocido: Unsupported (0x%x)", kr);

    kr = call(c, 4, (uint64_t[]){va, 0x20000}, 2, &ptes, 1);
    CHECK(kr == 0 && ptes == 32, "VM_UNMAP: %" PRIu64 " PTE", ptes);
    kr = call(c, 2, (uint64_t[]){h}, 1, NULL, 0);
    CHECK(kr == 0, "BO_FREE (0x%x)", kr);
    kr = call(c, 2, (uint64_t[]){h}, 1, NULL, 0);
    CHECK(kr == kIOReturnNotFound, "BO_FREE repetido: NotFound (0x%x)", kr);
    kr = IOConnectMapMemory64(c, (uint32_t)h, mach_task_self(), &addr, &size, kIOMapAnywhere);
    CHECK(kr != 0, "MAP de un BO liberado: rechazado (0x%x)", kr);

    IOServiceClose(c);
    printf("%d comprobación(es) fallaron\n", fails);
    return fails ? 1 : 0;
}
