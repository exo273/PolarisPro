// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Pide a PolarisProOwn la prueba de relleno SDMA1 y muestra el resultado.
//   sudo own-sdma1
#include <CoreFoundation/CoreFoundation.h>
#include <IOKit/IOKitLib.h>
#include <stdio.h>
#include <string.h>

static io_service_t find_hwservices(void) {
    io_iterator_t it = 0;
    if (IOServiceGetMatchingServices(kIOMainPortDefault, IOServiceMatching("PolarisProOwn"), &it)) {
        return 0;
    }
    io_service_t s, found = 0;
    while ((s = IOIteratorNext(it))) {
        CFTypeRef c = IORegistryEntryCreateCFProperty(s, CFSTR("IOMatchCategory"), NULL, 0);
        int ok = c && CFGetTypeID(c) == CFStringGetTypeID() &&
                 CFEqual(c, CFSTR("AMDRadeonX4000HWServices"));
        if (c) CFRelease(c);
        if (ok && !found) {
            found = s;
        } else {
            IOObjectRelease(s);
        }
    }
    IOObjectRelease(it);
    return found;
}

static void show(io_service_t svc, const char *key) {
    CFStringRef k = CFStringCreateWithCString(NULL, key, kCFStringEncodingUTF8);
    CFTypeRef v = IORegistryEntryCreateCFProperty(svc, k, NULL, 0);
    if (v && CFGetTypeID(v) == CFNumberGetTypeID()) {
        unsigned long long n = 0;
        CFNumberGetValue(v, kCFNumberLongLongType, &n);
        printf("  %-20s 0x%llx\n", key, n);
    } else if (v && CFGetTypeID(v) == CFStringGetTypeID()) {
        char buf[256];
        CFStringGetCString(v, buf, sizeof buf, kCFStringEncodingUTF8);
        printf("  %-20s %s\n", key, buf);
    }
    if (v) CFRelease(v);
    CFRelease(k);
}

int main(int argc, char **argv) {
    const int preflight = argc == 2 && strcmp(argv[1], "preflight") == 0;
    if (argc != 1 && !preflight) return 2;
    io_service_t svc = find_hwservices();
    if (!svc) {
        fprintf(stderr, "FALLA: no hay PolarisProOwn en AMDRadeonX4000HWServices "
                        "(¿arranque con polarispro_own=1?)\n");
        return 1;
    }
    kern_return_t kr = IORegistryEntrySetCFProperty(svc, preflight ? CFSTR("CheckSDMA1Preflight") : CFSTR("RunSDMA1Selftest"), kCFBooleanTrue);
    printf("%s: 0x%08x\n", preflight ? "CheckSDMA1Preflight" : "RunSDMA1Selftest", kr);
    const char *keys[] = {"SDMA1Result", "SDMA1Stage", "SDMA1Error", "SDMA1Seen", "SDMA1SeenLast",
                          "SDMA1SentinelsOk", "SDMA1WaitedUs", "SDMA1Status", "SDMA1RbRptr",
                          "SDMA1SignalSeen", "SDMA1SignalExpected", "SDMA1RptrWriteback",
                          "SDMA1WptrExpected", "SDMA1FillsVerified", "SDMA1ContextStatus", "SDMA1F32Cntl", "SDMA1UcodeVersion",
                          "SDMA1MismatchReg", "SDMA1MismatchSeen", "SDMA1MismatchExpected", "SDMA1WindowMC", "SDMA1ConsoleMC", "SDMA1ConsoleBytes"};
    for (size_t i = 0; i < sizeof keys / sizeof *keys; i++) show(svc, keys[i]);
    IOObjectRelease(svc);
    return kr == KERN_SUCCESS ? 0 : 1;
}
