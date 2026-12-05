// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// MTL4Compiler falso. Las librerías se compilan con el compilador del driver actual
// (Bronze), para que una app pueda avanzar. Los pipelines devuelven un error claro:
// necesitan el traductor de shaders de la fase 7.
#import "PolarisFake.h"

#pragma clang diagnostic ignored "-Wprotocol"

static NSError *NotYet(NSString *what) {
    return [NSError errorWithDomain:PolarisFakeErrorDomain code:2 userInfo:@{
        NSLocalizedDescriptionKey: [NSString stringWithFormat:
            @"%@ todavía no está en el backend falso de PolarisPro", what]
    }];
}

@implementation PolarisFakeCompiler

- (id<MTL4PipelineDataSetSerializer>)pipelineDataSetSerializer {
    return nil;
}

- (id<MTLLibrary>)newLibraryWithDescriptor:(MTL4LibraryDescriptor *)d error:(NSError **)error {
    if (!d.source) {
        if (error) *error = NotYet(@"Una librería sin código fuente");
        return nil;
    }
    id<MTLLibrary> lib = [self.device newLibraryWithSource:d.source
                                                   options:d.options
                                                     error:error];
    if (lib && d.name) lib.label = d.name;
    return lib;
}

- (id<MTLDynamicLibrary>)newDynamicLibrary:(id<MTLLibrary>)library error:(NSError **)error {
    if (error) *error = NotYet(@"newDynamicLibrary");
    return nil;
}

- (id<MTLDynamicLibrary>)newDynamicLibraryWithURL:(NSURL *)url error:(NSError **)error {
    if (error) *error = NotYet(@"newDynamicLibraryWithURL");
    return nil;
}

- (id<MTLComputePipelineState>)newComputePipelineStateWithDescriptor:(MTL4ComputePipelineDescriptor *)d
                                                 compilerTaskOptions:(MTL4CompilerTaskOptions *)o
                                                               error:(NSError **)error {
    if (error) *error = NotYet(@"Un pipeline de compute MTL4");
    return nil;
}

- (id<MTLComputePipelineState>)newComputePipelineStateWithDescriptor:(MTL4ComputePipelineDescriptor *)d
                                                 dynamicLinkingDescriptor:(MTL4PipelineStageDynamicLinkingDescriptor *)l
                                                 compilerTaskOptions:(MTL4CompilerTaskOptions *)o
                                                               error:(NSError **)error {
    if (error) *error = NotYet(@"Un pipeline de compute MTL4");
    return nil;
}

- (id<MTLRenderPipelineState>)newRenderPipelineStateWithDescriptor:(MTL4PipelineDescriptor *)d
                                               compilerTaskOptions:(MTL4CompilerTaskOptions *)o
                                                             error:(NSError **)error {
    if (error) *error = NotYet(@"Un pipeline de render MTL4");
    return nil;
}

- (id<MTLRenderPipelineState>)newRenderPipelineStateWithDescriptor:(MTL4PipelineDescriptor *)d
                                          dynamicLinkingDescriptor:(MTL4RenderPipelineDynamicLinkingDescriptor *)l
                                               compilerTaskOptions:(MTL4CompilerTaskOptions *)o
                                                             error:(NSError **)error {
    if (error) *error = NotYet(@"Un pipeline de render MTL4");
    return nil;
}

@end
