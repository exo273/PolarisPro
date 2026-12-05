// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Argument table MTL4 falsa: guarda los bindings en arreglos de CPU, con el tamaño
// que pide el descriptor. En el driver real será un descriptor buffer (plan.md §2).
#import "PolarisFake.h"

#pragma clang diagnostic ignored "-Wprotocol"

// Límite de bindings por tabla en GPUs Mac (Metal Feature Set Tables: 31 buffers,
// 128 texturas, 16 samplers).
static const NSUInteger kMaxBuffers = 31;
static const NSUInteger kMaxTextures = 128;
static const NSUInteger kMaxSamplers = 16;

@implementation PolarisFakeArgumentTable {
    NSUInteger _bufferCount, _textureCount, _samplerCount;
    BOOL _strides;
    MTLGPUAddress *_addresses;
    NSUInteger *_strideValues;
    MTLResourceID *_textures;
    MTLResourceID *_samplers;
}

- (instancetype)initWithDevice:(id<MTLDevice>)device
                    descriptor:(MTL4ArgumentTableDescriptor *)d
                         error:(NSError **)error {
    if (d.maxBufferBindCount > kMaxBuffers || d.maxTextureBindCount > kMaxTextures ||
        d.maxSamplerStateBindCount > kMaxSamplers) {
        if (error) {
            NSString *why = [NSString stringWithFormat:
                @"bindings pedidos %lu/%lu/%lu, máximo %lu/%lu/%lu",
                (unsigned long)d.maxBufferBindCount, (unsigned long)d.maxTextureBindCount,
                (unsigned long)d.maxSamplerStateBindCount, (unsigned long)kMaxBuffers,
                (unsigned long)kMaxTextures, (unsigned long)kMaxSamplers];
            *error = [NSError errorWithDomain:PolarisFakeErrorDomain code:1
                                     userInfo:@{NSLocalizedDescriptionKey: why}];
        }
        return nil;
    }
    if ((self = [super initWithDevice:device])) {
        self.label = d.label;
        _bufferCount = d.maxBufferBindCount;
        _textureCount = d.maxTextureBindCount;
        _samplerCount = d.maxSamplerStateBindCount;
        _strides = d.supportAttributeStrides;
        // calloc deja todo en cero, que es lo que pide initializeBindings.
        _addresses = calloc(MAX(_bufferCount, 1), sizeof *_addresses);
        _strideValues = calloc(MAX(_bufferCount, 1), sizeof *_strideValues);
        _textures = calloc(MAX(_textureCount, 1), sizeof *_textures);
        _samplers = calloc(MAX(_samplerCount, 1), sizeof *_samplers);
    }
    return self;
}

- (void)dealloc {
    free(_addresses);
    free(_strideValues);
    free(_textures);
    free(_samplers);
}

static BOOL InRange(PolarisFakeArgumentTable *t, const char *what, NSUInteger i, NSUInteger n) {
    if (i < n) return YES;
    PolarisFakeLog(@"%@: %s índice %lu fuera de la tabla (%lu)", t, what, (unsigned long)i,
                   (unsigned long)n);
    return NO;
}

- (void)setAddress:(MTLGPUAddress)address atIndex:(NSUInteger)index {
    if (!InRange(self, "buffer", index, _bufferCount)) return;
    _addresses[index] = address;
    _strideValues[index] = 0;
}

- (void)setAddress:(MTLGPUAddress)address attributeStride:(NSUInteger)stride atIndex:(NSUInteger)index {
    if (!_strides) {
        PolarisFakeLog(@"%@: stride sin supportAttributeStrides en el descriptor", self);
        return;
    }
    if (!InRange(self, "buffer", index, _bufferCount)) return;
    _addresses[index] = address;
    _strideValues[index] = stride;
}

- (void)setResource:(MTLResourceID)resource atBufferIndex:(NSUInteger)index {
    if (!InRange(self, "buffer", index, _bufferCount)) return;
    _addresses[index] = resource._impl;
    _strideValues[index] = 0;
}

- (void)setTexture:(MTLResourceID)resource atIndex:(NSUInteger)index {
    if (InRange(self, "textura", index, _textureCount)) _textures[index] = resource;
}

- (void)setSamplerState:(MTLResourceID)resource atIndex:(NSUInteger)index {
    if (InRange(self, "sampler", index, _samplerCount)) _samplers[index] = resource;
}

- (MTLGPUAddress)addressAtIndex:(NSUInteger)i {
    return i < _bufferCount ? _addresses[i] : 0;
}

- (NSUInteger)strideAtIndex:(NSUInteger)i {
    return i < _bufferCount ? _strideValues[i] : 0;
}

- (MTLResourceID)textureAtIndex:(NSUInteger)i {
    return i < _textureCount ? _textures[i] : (MTLResourceID){0};
}

- (MTLResourceID)samplerAtIndex:(NSUInteger)i {
    return i < _samplerCount ? _samplers[i] : (MTLResourceID){0};
}

@end
