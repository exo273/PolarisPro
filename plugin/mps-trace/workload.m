// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Carga de prueba para mps-trace: los caminos de MPS que puede usar un plugin del
// driver. Cada operación es pequeña; solo importa qué consulta MPS.
//     plugin/mps-trace/run.sh
#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#import <MetalPerformanceShadersGraph/MetalPerformanceShadersGraph.h>

// Pesos para MPSCNNConvolution (API clásica).
@interface Weights : NSObject <MPSCNNConvolutionDataSource>
@end
@implementation Weights {
    float _w[3 * 3 * 4 * 8];
}
- (MPSDataType)dataType { return MPSDataTypeFloat32; }
- (MPSCNNConvolutionDescriptor *)descriptor {
    return [MPSCNNConvolutionDescriptor cnnConvolutionDescriptorWithKernelWidth:3 kernelHeight:3
                                                       inputFeatureChannels:4 outputFeatureChannels:8];
}
- (void *)weights { return _w; }
- (float *)biasTerms { return NULL; }
- (BOOL)load { return YES; }
- (void)purge {}
- (NSString *)label { return @"w"; }
- (id)copyWithZone:(NSZone *)zone { return self; }
@end

static void step(const char *name, void (^body)(void)) {
    printf("== %s\n", name);
    @try {
        body();
    } @catch (NSException *e) {
        printf("   excepción: %s\n", e.reason.UTF8String);
    }
}

int main(void) {
    @autoreleasepool {
        id<MTLDevice> dev = MTLCreateSystemDefaultDevice();
        id<MTLCommandQueue> queue = [dev newCommandQueue];
        printf("dispositivo: %s\n", dev.name.UTF8String);

        step("MPSMatrixMultiplication", ^{
            NSUInteger n = 256;
            MPSMatrixDescriptor *d = [MPSMatrixDescriptor matrixDescriptorWithRows:n columns:n
                                                                          rowBytes:n * 4
                                                                          dataType:MPSDataTypeFloat32];
            id<MTLBuffer> b = [dev newBufferWithLength:n * n * 4 options:MTLResourceStorageModePrivate];
            MPSMatrix *m = [[MPSMatrix alloc] initWithBuffer:b descriptor:d];
            MPSMatrixMultiplication *mm = [[MPSMatrixMultiplication alloc]
                initWithDevice:dev resultRows:n resultColumns:n interiorColumns:n];
            id<MTLCommandBuffer> cb = [queue commandBuffer];
            [mm encodeToCommandBuffer:cb leftMatrix:m rightMatrix:m resultMatrix:m];
            [cb commit];
            [cb waitUntilCompleted];
        });

        step("MPSCNNConvolution", ^{
            MPSCNNConvolution *conv = [[MPSCNNConvolution alloc] initWithDevice:dev weights:[Weights new]];
            MPSImageDescriptor *in = [MPSImageDescriptor imageDescriptorWithChannelFormat:MPSImageFeatureChannelFormatFloat16
                                                                                  width:32 height:32 featureChannels:4];
            MPSImageDescriptor *out = [MPSImageDescriptor imageDescriptorWithChannelFormat:MPSImageFeatureChannelFormatFloat16
                                                                                   width:32 height:32 featureChannels:8];
            MPSImage *src = [[MPSImage alloc] initWithDevice:dev imageDescriptor:in];
            uint16_t *zeros = calloc(4 * 32 * 32, sizeof(uint16_t));  // MPS exige imagen escrita
            [src writeBytes:zeros dataLayout:MPSDataLayoutFeatureChannelsxHeightxWidth imageIndex:0];
            free(zeros);
            id<MTLCommandBuffer> cb = [queue commandBuffer];
            [conv encodeToCommandBuffer:cb sourceImage:src
                       destinationImage:[[MPSImage alloc] initWithDevice:dev imageDescriptor:out]];
            [cb commit];
            [cb waitUntilCompleted];
        });

        step("MPSNDArrayMatrixMultiplication", ^{
            MPSNDArrayDescriptor *d = [MPSNDArrayDescriptor descriptorWithDataType:MPSDataTypeFloat32
                                                                             shape:@[@64, @64]];
            MPSNDArray *a = [[MPSNDArray alloc] initWithDevice:dev descriptor:d];
            MPSNDArray *r = [[MPSNDArray alloc] initWithDevice:dev descriptor:d];
            MPSNDArrayMatrixMultiplication *mm = [[MPSNDArrayMatrixMultiplication alloc]
                initWithDevice:dev sourceCount:2];
            id<MTLCommandBuffer> cb = [queue commandBuffer];
            [mm encodeToCommandBuffer:cb sourceArrays:@[a, a] destinationArray:r];
            [cb commit];
            [cb waitUntilCompleted];
        });

        step("MPSGraph matmul, conv2d, add, relu, softmax", ^{
            MPSGraph *g = [MPSGraph new];
            MPSGraphTensor *a = [g placeholderWithShape:@[@64, @64] dataType:MPSDataTypeFloat32 name:@"a"];
            MPSGraphTensor *mm = [g matrixMultiplicationWithPrimaryTensor:a secondaryTensor:a name:nil];
            MPSGraphTensor *x = [g placeholderWithShape:@[@1, @4, @16, @16] dataType:MPSDataTypeFloat32 name:@"x"];
            MPSGraphTensor *w = [g placeholderWithShape:@[@8, @4, @3, @3] dataType:MPSDataTypeFloat32 name:@"w"];
            MPSGraphConvolution2DOpDescriptor *cd = [MPSGraphConvolution2DOpDescriptor
                descriptorWithStrideInX:1 strideInY:1 dilationRateInX:1 dilationRateInY:1 groups:1
                           paddingStyle:MPSGraphPaddingStyleTF_SAME
                             dataLayout:MPSGraphTensorNamedDataLayoutNCHW
                          weightsLayout:MPSGraphTensorNamedDataLayoutOIHW];
            MPSGraphTensor *c = [g convolution2DWithSourceTensor:x weightsTensor:w descriptor:cd name:nil];
            MPSGraphTensor *s = [g softMaxWithTensor:[g reLUWithTensor:[g additionWithPrimaryTensor:mm
                                                                                     secondaryTensor:a
                                                                                                name:nil]
                                                                  name:nil]
                                                axis:1 name:nil];
            MPSGraphDevice *gd = [MPSGraphDevice deviceWithMTLDevice:dev];
            MPSGraphTensorData *(^data)(NSArray<NSNumber *> *) = ^(NSArray<NSNumber *> *shape) {
                NSUInteger n = 4;
                for (NSNumber *v in shape) n *= v.unsignedIntegerValue;
                return [[MPSGraphTensorData alloc] initWithMTLBuffer:[dev newBufferWithLength:n options:0]
                                                               shape:shape
                                                            dataType:MPSDataTypeFloat32];
            };
            (void)gd;
            [g runWithMTLCommandQueue:queue
                                feeds:@{a: data(@[@64, @64]), x: data(@[@1, @4, @16, @16]),
                                        w: data(@[@8, @4, @3, @3])}
                        targetTensors:@[s, c]
                     targetOperations:nil];
        });
        printf("fin\n");
    }
    return 0;
}
