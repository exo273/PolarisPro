// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Fase 1, paso C2: objetos MTL4 de prueba sobre memoria de CPU (backend falso).
// No ejecutan nada en la GPU. Sirven para ver qué acepta Metal.framework y qué
// llamadas hace una app, antes de tener el driver propio.
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>

NS_ASSUME_NONNULL_BEGIN

// Base de todos los objetos falsos. Un método de protocolo que no implementamos no
// rompe la app con "unrecognized selector": se registra una vez en el log y
// devuelve cero/nil. Así se ve qué llamadas faltan.
@interface PolarisFakeObject : NSObject
@property (readonly, nonatomic) id<MTLDevice> device;
@property (nullable, copy, atomic) NSString *label;
- (instancetype)initWithDevice:(id<MTLDevice>)device;
- (instancetype)init NS_UNAVAILABLE;
// Selectores no implementados que se llamaron en este proceso, en orden.
+ (NSArray<NSString *> *)missingCalls;
@end

void PolarisFakeLog(NSString *format, ...) NS_FORMAT_FUNCTION(1, 2);

@interface PolarisFakeAllocator : PolarisFakeObject <MTL4CommandAllocator>
- (void)recordBytes:(uint64_t)bytes;
@end

@interface PolarisFakeCommandBuffer : PolarisFakeObject <MTL4CommandBuffer>
@property (readonly, nonatomic) BOOL encoding;
@property (readonly, nonatomic) BOOL ended;
@property (readonly, nonatomic) NSUInteger debugGroupDepth;
@end

@interface PolarisFakeQueue : PolarisFakeObject <MTL4CommandQueue>
@property (readonly, nonatomic) NSUInteger committedCount;
@property (readonly, nonatomic) NSUInteger residencySetCount;
- (instancetype)initWithDevice:(id<MTLDevice>)device label:(nullable NSString *)label;
@end

@interface PolarisFakeArgumentTable : PolarisFakeObject <MTL4ArgumentTable>
- (nullable instancetype)initWithDevice:(id<MTLDevice>)device
                             descriptor:(MTL4ArgumentTableDescriptor *)descriptor
                                  error:(NSError **)error;
- (MTLGPUAddress)addressAtIndex:(NSUInteger)index;
- (NSUInteger)strideAtIndex:(NSUInteger)index;
- (MTLResourceID)textureAtIndex:(NSUInteger)index;
- (MTLResourceID)samplerAtIndex:(NSUInteger)index;
@end

@interface PolarisFakeCompiler : PolarisFakeObject <MTL4Compiler>
@end

extern NSErrorDomain const PolarisFakeErrorDomain;

NS_ASSUME_NONNULL_END
