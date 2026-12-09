// SPDX-License-Identifier: GPL-3.0-only
#include <CoreFoundation/CoreFoundation.h>
#include <IOKit/IOKitLib.h>
#include <stdio.h>
#include <unistd.h>

int main(void) {
    if (geteuid() != 0) {
        fputs("RunMapProbe requires root\n", stderr);
        return 1;
    }
    io_service_t service = IOServiceGetMatchingService(kIOMainPortDefault,
                                                      IOServiceMatching("PolarisProMapProbe"));
    if (!service) {
        fputs("PolarisProMapProbe service not available\n", stderr);
        return 1;
    }
    kern_return_t rc = IORegistryEntrySetCFProperty(service, CFSTR("RunMapProbe"), kCFBooleanTrue);
    printf("RunMapProbe: 0x%08x\n", (unsigned)rc);
    CFTypeRef result = IORegistryEntryCreateCFProperty(service, CFSTR("MapProbeResult"),
                                                       kCFAllocatorDefault, 0);
    IOObjectRelease(service);
    char message[256];
    int reported = result && CFGetTypeID(result) == CFStringGetTypeID() &&
                   CFStringGetCString((CFStringRef)result, message, sizeof(message), kCFStringEncodingUTF8);
    if (reported) puts(message);
    if (result) CFRelease(result);
    return rc == KERN_SUCCESS && reported ? 0 : 1;
}
