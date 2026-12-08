// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Pide a PolarisProHW la prueba de SDMA1 (paso 3) y muestra el resultado.
//   sudo sdma1-test 1   # VMID 0 tal como lo dejó Apple
//   sudo sdma1-test 2   # además apertura del sistema sobre toda la VRAM
#include <CoreFoundation/CoreFoundation.h>
#include <IOKit/IOKitLib.h>
#include <stdio.h>
#include <stdlib.h>

static void show(io_service_t svc, const char *key) {
    CFStringRef k = CFStringCreateWithCString(NULL, key, kCFStringEncodingUTF8);
    CFTypeRef v = IORegistryEntryCreateCFProperty(svc, k, NULL, 0);
    if (v && CFGetTypeID(v) == CFNumberGetTypeID()) {
        long long n = 0;
        CFNumberGetValue(v, kCFNumberLongLongType, &n);
        printf("  %-22s 0x%08llx\n", key, n);
    } else if (v && CFGetTypeID(v) == CFStringGetTypeID()) {
        char buf[256];
        CFStringGetCString(v, buf, sizeof buf, kCFStringEncodingUTF8);
        printf("  %-22s %s\n", key, buf);
    } else if (v && CFGetTypeID(v) == CFBooleanGetTypeID()) {
        printf("  %-22s %s\n", key, CFBooleanGetValue(v) ? "sí" : "no");
    }
    if (v) CFRelease(v);
    CFRelease(k);
}

int main(int argc, char **argv) {
    int mode = argc == 2 ? atoi(argv[1]) : 0;
    if (mode != 1 && mode != 2) {
        fprintf(stderr, "uso: sudo %s 1|2\n", argv[0]);
        return 2;
    }
    io_service_t svc = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("PolarisProHW"));
    if (!svc) {
        fprintf(stderr, "FALLA: no hay servicio PolarisProHW (¿boot-arg polarispro_hw=2?)\n");
        return 1;
    }
    CFNumberRef n = CFNumberCreate(NULL, kCFNumberIntType, &mode);
    kern_return_t kr = IORegistryEntrySetCFProperty(svc, CFSTR("RunSDMA1Test"), n);
    CFRelease(n);
    printf("RunSDMA1Test(%d): 0x%08x\n", mode, kr);
    const char *keys[] = {"SDMA1Result", "SDMA1Aperture", "SDMA1Seen", "SDMA1WaitedUs",
                          "SDMA1Status", "SDMA1RbRptr", "SDMA1WbRptr", "SDMA1ContextStatus",
                          "SDMA1F32CntlAtEnd", "SDMA1UcodeAddrBefore", "SDMA1UcodeVersion"};
    for (size_t i = 0; i < sizeof keys / sizeof *keys; i++) show(svc, keys[i]);
    IOObjectRelease(svc);
    return kr == KERN_SUCCESS ? 0 : 1;
}
