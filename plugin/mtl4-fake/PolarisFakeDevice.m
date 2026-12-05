// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Engancha los constructores MTL4 de MTLDevice a los objetos falsos.
//
// En Tahoe 26.7.3, Bronze no implementa ninguno: los métodos viven en _MTLDevice
// (Metal.framework) y devuelven nil (prueba research/probes/m4b.m). Aquí se
// reemplazan solo esos métodos de _MTLDevice, y solo en este proceso.
#import "PolarisFake.h"
#import <objc/runtime.h>

// Las implementaciones se escriben como métodos de una clase auxiliar para que ARC
// aplique la regla de la familia "new" (devolver retenido). Luego se copian a
// _MTLDevice; dentro de ellas, `self` es el dispositivo.
@interface PolarisFakeDeviceMethods : NSObject
@end

@implementation PolarisFakeDeviceMethods

- (id<MTL4CommandQueue>)newMTL4CommandQueue {
    return [[PolarisFakeQueue alloc] initWithDevice:(id<MTLDevice>)self label:nil];
}

- (id<MTL4CommandQueue>)newMTL4CommandQueueWithDescriptor:(MTL4CommandQueueDescriptor *)d
                                                    error:(NSError **)error {
    return [[PolarisFakeQueue alloc] initWithDevice:(id<MTLDevice>)self label:d.label];
}

- (id<MTL4CommandAllocator>)newCommandAllocator {
    return [[PolarisFakeAllocator alloc] initWithDevice:(id<MTLDevice>)self];
}

- (id<MTL4CommandAllocator>)newCommandAllocatorWithDescriptor:(MTL4CommandAllocatorDescriptor *)d
                                                        error:(NSError **)error {
    PolarisFakeAllocator *a = [[PolarisFakeAllocator alloc] initWithDevice:(id<MTLDevice>)self];
    a.label = d.label;
    return a;
}

- (id<MTL4CommandBuffer>)newCommandBuffer {
    return [[PolarisFakeCommandBuffer alloc] initWithDevice:(id<MTLDevice>)self];
}

- (id<MTL4ArgumentTable>)newArgumentTableWithDescriptor:(MTL4ArgumentTableDescriptor *)d
                                                  error:(NSError **)error {
    return [[PolarisFakeArgumentTable alloc] initWithDevice:(id<MTLDevice>)self
                                                 descriptor:d
                                                      error:error];
}

- (id<MTL4Compiler>)newCompilerWithDescriptor:(MTL4CompilerDescriptor *)d error:(NSError **)error {
    PolarisFakeCompiler *c = [[PolarisFakeCompiler alloc] initWithDevice:(id<MTLDevice>)self];
    c.label = d.label;
    return c;
}

@end

__attribute__((constructor)) static void PolarisFakeInstall(void) {
    Class device = NSClassFromString(@"_MTLDevice");
    if (!device) {
        PolarisFakeLog(@"no hay _MTLDevice en esta versión de macOS; no instalo nada");
        return;
    }
    unsigned count = 0;
    Method *methods = class_copyMethodList([PolarisFakeDeviceMethods class], &count);
    for (unsigned i = 0; i < count; i++) {
        SEL sel = method_getName(methods[i]);
        Method target = class_getInstanceMethod(device, sel);
        if (!target) {
            PolarisFakeLog(@"_MTLDevice no tiene %s; lo salto", sel_getName(sel));
            continue;
        }
        if (strcmp(method_getTypeEncoding(target), method_getTypeEncoding(methods[i])) != 0) {
            PolarisFakeLog(@"%s cambió de firma (%s); lo salto", sel_getName(sel),
                           method_getTypeEncoding(target));
            continue;
        }
        method_setImplementation(target, method_getImplementation(methods[i]));
    }
    free(methods);
}
