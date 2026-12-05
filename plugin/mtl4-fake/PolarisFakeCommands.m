// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Allocator, command buffer y cola MTL4 falsos. Siguen las reglas de uso que
// documenta MTL4CommandBuffer.h (begin/end, un allocator por buffer) y las
// comprueban, pero no ejecutan nada en la GPU.
#import "PolarisFake.h"

#pragma clang diagnostic ignored "-Wprotocol"

// Bytes que el backend falso "graba" por cada comando, para que allocatedSize cambie.
static const uint64_t kBytesPerCommand = 16;

@implementation PolarisFakeAllocator {
    uint64_t _allocated;
}

- (uint64_t)allocatedSize {
    @synchronized(self) {
        return _allocated;
    }
}

- (void)reset {
    @synchronized(self) {
        _allocated = 0;
    }
}

- (void)recordBytes:(uint64_t)bytes {
    @synchronized(self) {
        _allocated += bytes;
    }
}

@end

@implementation PolarisFakeCommandBuffer {
    PolarisFakeAllocator *_allocator;
}

- (void)record {
    if (!_encoding) {
        PolarisFakeLog(@"%@: comando fuera de begin/end; se ignora", self);
        return;
    }
    [_allocator recordBytes:kBytesPerCommand];
}

- (void)beginCommandBufferWithAllocator:(id<MTL4CommandAllocator>)allocator {
    [self beginCommandBufferWithAllocator:allocator options:[MTL4CommandBufferOptions new]];
}

- (void)beginCommandBufferWithAllocator:(id<MTL4CommandAllocator>)allocator
                                options:(MTL4CommandBufferOptions *)options {
    if (_encoding) {
        PolarisFakeLog(@"%@: begin sin end previo", self);
        return;
    }
    if (![(id)allocator isKindOfClass:[PolarisFakeAllocator class]]) {
        PolarisFakeLog(@"%@: el allocator no es del backend falso: %@", self, allocator);
        return;
    }
    _allocator = (PolarisFakeAllocator *)allocator;
    _encoding = YES;
    _ended = NO;
    _debugGroupDepth = 0;
    [self record];
}

- (void)endCommandBuffer {
    if (!_encoding) {
        PolarisFakeLog(@"%@: end sin begin", self);
        return;
    }
    if (_debugGroupDepth != 0) {
        PolarisFakeLog(@"%@: end con %lu grupos de depuración abiertos", self,
                       (unsigned long)_debugGroupDepth);
    }
    [self record];
    _encoding = NO;
    _ended = YES;
}

- (void)pushDebugGroup:(NSString *)string {
    [self record];
    _debugGroupDepth++;
}

- (void)popDebugGroup {
    if (_debugGroupDepth == 0) {
        PolarisFakeLog(@"%@: pop sin push", self);
        return;
    }
    [self record];
    _debugGroupDepth--;
}

- (void)useResidencySet:(id<MTLResidencySet>)residencySet {
    [self record];
}

- (void)useResidencySets:(const id<MTLResidencySet> _Nonnull[_Nonnull])residencySets
                   count:(NSUInteger)count {
    [self record];
}

// Encoders: llegan con la fase 7. Devolver nil está permitido por la firma.
- (id<MTL4ComputeCommandEncoder>)computeCommandEncoder {
    PolarisFakeLog(@"%@: computeCommandEncoder todavía no existe", self);
    return nil;
}

- (id<MTL4RenderCommandEncoder>)renderCommandEncoderWithDescriptor:(MTL4RenderPassDescriptor *)d {
    PolarisFakeLog(@"%@: renderCommandEncoder todavía no existe", self);
    return nil;
}

- (id<MTL4MachineLearningCommandEncoder>)machineLearningCommandEncoder {
    PolarisFakeLog(@"%@: machineLearningCommandEncoder todavía no existe", self);
    return nil;
}

@end

@implementation PolarisFakeQueue {
    NSMutableArray<id<MTLResidencySet>> *_residency;
}

- (instancetype)initWithDevice:(id<MTLDevice>)device label:(NSString *)label {
    if ((self = [super initWithDevice:device])) {
        self.label = label;
        _residency = [NSMutableArray array];
    }
    return self;
}

- (NSUInteger)residencySetCount {
    @synchronized(self) {
        return _residency.count;
    }
}

- (void)commit:(const id<MTL4CommandBuffer> _Nonnull[_Nonnull])buffers count:(NSUInteger)count {
    for (NSUInteger i = 0; i < count; i++) {
        PolarisFakeCommandBuffer *cb = (PolarisFakeCommandBuffer *)buffers[i];
        if (![(id)cb isKindOfClass:[PolarisFakeCommandBuffer class]] || !cb.ended) {
            PolarisFakeLog(@"%@: commit de un buffer que no terminó: %@", self, buffers[i]);
            continue;
        }
        @synchronized(self) {
            _committedCount++;
        }
    }
}

- (void)commit:(const id<MTL4CommandBuffer> _Nonnull[_Nonnull])buffers
         count:(NSUInteger)count
       options:(MTL4CommitOptions *)options {
    // Los feedback handlers de options no se llaman: no hay GPU que avise.
    [self commit:buffers count:count];
}

// Sin GPU, el trabajo "termina" al instante: la señal se aplica en la CPU.
- (void)signalEvent:(id<MTLEvent>)event value:(uint64_t)value {
    if ([(id)event conformsToProtocol:@protocol(MTLSharedEvent)]) {
        ((id<MTLSharedEvent>)event).signaledValue = value;
    } else {
        PolarisFakeLog(@"%@: signalEvent con un MTLEvent no compartido; no se aplica", self);
    }
}

- (void)waitForEvent:(id<MTLEvent>)event value:(uint64_t)value {
    if ([(id)event conformsToProtocol:@protocol(MTLSharedEvent)] &&
        ((id<MTLSharedEvent>)event).signaledValue < value) {
        PolarisFakeLog(@"%@: la GPU esperaría el evento hasta %llu", self, value);
    }
}

- (void)addResidencySet:(id<MTLResidencySet>)set {
    @synchronized(self) {
        if (![_residency containsObject:set]) [_residency addObject:set];
    }
}

- (void)addResidencySets:(const id<MTLResidencySet> _Nonnull[_Nonnull])sets count:(NSUInteger)count {
    for (NSUInteger i = 0; i < count; i++) [self addResidencySet:sets[i]];
}

- (void)removeResidencySet:(id<MTLResidencySet>)set {
    @synchronized(self) {
        [_residency removeObject:set];
    }
}

- (void)removeResidencySets:(const id<MTLResidencySet> _Nonnull[_Nonnull])sets
                      count:(NSUInteger)count {
    for (NSUInteger i = 0; i < count; i++) [self removeResidencySet:sets[i]];
}

@end
