// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// App de prueba del shim: imprime familias y sale con 1 si no ve Metal 3 y Metal 4.
//     plugin/family-shim/run.sh
#import <Metal/Metal.h>
#include <dlfcn.h>

int main(void) {
    @autoreleasepool {
        id<MTLDevice> dev = MTLCreateSystemDefaultDevice();
        if (!dev) {
            fprintf(stderr, "sin dispositivo Metal\n");
            return 2;
        }
        uint64_t (*orig)(void) = dlsym(RTLD_DEFAULT, "PolarisFamilyShimOriginalProfile");
        printf("dispositivo: %s\n", dev.name.UTF8String);
        printf("shim cargado: %s\n", orig ? "sí" : "no");
        if (orig) {
            printf("featureProfile del driver: %#llx\n", orig());
        }
        struct { MTLGPUFamily f; const char *name; } fams[] = {
            {MTLGPUFamilyCommon3, "Common3"}, {MTLGPUFamilyMac2, "Mac2"},
            {MTLGPUFamilyMetal3, "Metal3"}, {(MTLGPUFamily)5002, "Metal4"},
            {MTLGPUFamilyApple7, "Apple7"},
        };
        BOOL m3 = NO, m4 = NO;
        for (size_t i = 0; i < sizeof fams / sizeof fams[0]; i++) {
            BOOL ok = [dev supportsFamily:fams[i].f];
            printf("  %-8s %s\n", fams[i].name, ok ? "sí" : "no");
            if (fams[i].f == MTLGPUFamilyMetal3) m3 = ok;
            if (fams[i].f == (MTLGPUFamily)5002) m4 = ok;
        }
        return (m3 && m4) ? 0 : 1;
    }
}
