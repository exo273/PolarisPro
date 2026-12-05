// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Fase 1, paso C3: registra qué le pregunta MPS al MTLDevice para decidir si usa
// kernels del driver (el "plugin MPS"). Solo en un proceso de prueba, con
// DYLD_INSERT_LIBRARIES; no cambia ninguna respuesta.
//
// Engancha -respondsToSelector: del dispositivo y anota, una vez por par
// (selector, librería que preguntó), qué respondió el driver.
// Al salir escribe la tabla en $POLARIS_MPS_TRACE (o stderr).
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#import <objc/runtime.h>
#include <dlfcn.h>

static NSMutableDictionary<NSString *, NSString *> *gSeen;
static NSMutableArray<NSString *> *gOrder;
static IMP gOrigResponds;

// Nombre corto de la librería que contiene `addr` (p. ej. "MPSCore").
static NSString *ImageOf(const void *addr) {
    Dl_info info = {0};
    if (!dladdr(addr, &info) || !info.dli_fname) return @"?";
    const char *slash = strrchr(info.dli_fname, '/');
    return @(slash ? slash + 1 : info.dli_fname);
}

// Solo interesa lo que preguntan las librerías de MPS (no Metal ni la app).
static BOOL FromMPS(NSString *image) {
    return [image hasPrefix:@"MPS"] || [image hasPrefix:@"MetalPerformanceShaders"];
}

static BOOL TraceResponds(id self, SEL _cmd, SEL query) {
    BOOL answer = ((BOOL (*)(id, SEL, SEL))gOrigResponds)(self, _cmd, query);
    NSString *caller = ImageOf(__builtin_return_address(0));
    if (FromMPS(caller)) {
        NSString *key = [NSString stringWithFormat:@"%@\t%@", NSStringFromSelector(query), caller];
        @synchronized(gSeen) {
            if (!gSeen[key]) {
                gSeen[key] = answer ? @"sí" : @"no";
                [gOrder addObject:key];
            }
        }
    }
    return answer;
}

static void Dump(void) {
    NSMutableString *out = [NSMutableString stringWithString:@"selector\tpregunta\tdriver\n"];
    @synchronized(gSeen) {
        for (NSString *key in gOrder) [out appendFormat:@"%@\t%@\n", key, gSeen[key]];
    }
    const char *path = getenv("POLARIS_MPS_TRACE");
    if (path && *path) {
        [out writeToFile:@(path) atomically:YES encoding:NSUTF8StringEncoding error:NULL];
    } else {
        fputs(out.UTF8String, stderr);
    }
}

__attribute__((constructor)) static void PolarisMPSTraceInstall(void) {
    gSeen = [NSMutableDictionary dictionary];
    gOrder = [NSMutableArray array];
    // _MTLDevice es la base común de todos los dispositivos (Bronze incluido). Se le
    // agrega un -respondsToSelector: propio que llama al de NSObject.
    Class device = NSClassFromString(@"_MTLDevice");
    Method base = class_getInstanceMethod([NSObject class], @selector(respondsToSelector:));
    if (!device || !base) {
        fprintf(stderr, "PolarisMPSTrace: no encontré _MTLDevice; no registro nada\n");
        return;
    }
    gOrigResponds = method_getImplementation(class_getInstanceMethod(device, @selector(respondsToSelector:)));
    class_replaceMethod(device, @selector(respondsToSelector:), (IMP)TraceResponds,
                        method_getTypeEncoding(base));
    atexit(Dump);
}
