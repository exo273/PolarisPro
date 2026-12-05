// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// App de prueba de C2: crea los objetos MTL4 con la API pública, como lo haría una
// app, y comprueba que son nuestros y que se comportan. Sale con 1 si algo falla.
//     plugin/mtl4-fake/run.sh
#import <Metal/Metal.h>
#import <objc/runtime.h>

// Accesores de prueba del backend falso (ver PolarisFake.h); la app no enlaza el backend.
@protocol PolarisFakeTableProbe
- (MTLGPUAddress)addressAtIndex:(NSUInteger)index;
@end
@protocol PolarisFakeQueueProbe
- (NSUInteger)committedCount;
@end
@protocol PolarisFakeRegistry
+ (NSArray<NSString *> *)missingCalls;
@end

static int failures;

static void check(BOOL ok, const char *what) {
    printf("[%s] %s\n", ok ? " OK " : "FALLA", what);
    if (!ok) failures++;
}

static BOOL ours(id obj) {
    return obj && strncmp(class_getName([obj class]), "PolarisFake", 11) == 0;
}

int main(void) {
    @autoreleasepool {
        id<MTLDevice> dev = MTLCreateSystemDefaultDevice();
        printf("dispositivo: %s, Metal4: %s\n", dev.name.UTF8String,
               [dev supportsFamily:MTLGPUFamilyMetal4] ? "sí" : "no");
        check([dev supportsFamily:MTLGPUFamilyMetal4], "la app ve la familia Metal4");

        // Cola, allocator y command buffer.
        MTL4CommandQueueDescriptor *qd = [MTL4CommandQueueDescriptor new];
        qd.label = @"cola de prueba";
        NSError *err = nil;
        id<MTL4CommandQueue> queue = [dev newMTL4CommandQueueWithDescriptor:qd error:&err];
        check(ours(queue) && [queue.label isEqual:@"cola de prueba"], "MTL4CommandQueue");
        id<MTL4CommandAllocator> alloc = [dev newCommandAllocator];
        check(ours(alloc) && alloc.allocatedSize == 0, "MTL4CommandAllocator vacío");
        id<MTL4CommandBuffer> cb = [dev newCommandBuffer];
        check(ours(cb), "MTL4CommandBuffer");

        [cb beginCommandBufferWithAllocator:alloc];
        [cb pushDebugGroup:@"grupo"];
        [cb popDebugGroup];
        [cb endCommandBuffer];
        check(alloc.allocatedSize > 0, "el allocator crece al grabar");
        [queue commit:&cb count:1];
        check([(id<PolarisFakeQueueProbe>)queue committedCount] == 1, "commit");
        [alloc reset];
        check(alloc.allocatedSize == 0, "reset del allocator");

        // Evento compartido: sin GPU, la señal se aplica al instante en la CPU.
        id<MTLSharedEvent> ev = [dev newSharedEvent];
        [queue signalEvent:ev value:7];
        check(ev.signaledValue == 7, "signalEvent sobre MTLSharedEvent");

        // Argument table: tamaños del descriptor y bindings.
        MTL4ArgumentTableDescriptor *ad = [MTL4ArgumentTableDescriptor new];
        ad.maxBufferBindCount = 4;
        ad.maxTextureBindCount = 2;
        id<MTL4ArgumentTable> table = [dev newArgumentTableWithDescriptor:ad error:&err];
        check(ours(table), "MTL4ArgumentTable");
        id<MTLBuffer> buf = [dev newBufferWithLength:256 options:MTLResourceStorageModePrivate];
        [table setAddress:buf.gpuAddress atIndex:3];
        check([(id<PolarisFakeTableProbe>)table addressAtIndex:3] == buf.gpuAddress, "setAddress guarda la dirección");
        [table setAddress:buf.gpuAddress atIndex:9];  // fuera de rango: se anota y se ignora
        ad.maxBufferBindCount = 64;
        err = nil;
        check([dev newArgumentTableWithDescriptor:ad error:&err] == nil && err,
              "rechaza más de 31 buffers");

        // Compiler: compila una librería; los pipelines aún no.
        id<MTL4Compiler> comp = [dev newCompilerWithDescriptor:[MTL4CompilerDescriptor new] error:&err];
        check(ours(comp), "MTL4Compiler");
        MTL4LibraryDescriptor *ld = [MTL4LibraryDescriptor new];
        ld.source = @"kernel void k(device float *a [[buffer(0)]], uint i [[thread_position_in_grid]])"
                     " { a[i] = a[i] * 2.0f; }";
        err = nil;
        id<MTLLibrary> lib = [comp newLibraryWithDescriptor:ld error:&err];
        check(lib && [lib newFunctionWithName:@"k"], "newLibraryWithDescriptor compila MSL");

        // Llamada que el backend no implementa: no debe romper la app.
        [cb writeTimestampIntoHeap:(id<MTL4CounterHeap>)alloc atIndex:0];
        NSArray *missing = [(Class<PolarisFakeRegistry>)NSClassFromString(@"PolarisFakeObject") missingCalls];
        check(missing.count == 1, "las llamadas faltantes se registran sin romper la app");
        for (NSString *m in missing) printf("       falta: %s\n", m.UTF8String);

        printf("\n%d chequeo(s) fallaron\n", failures);
        return failures ? 1 : 0;
    }
}
