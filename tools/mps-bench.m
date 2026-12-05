// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// TFLOPS de MPSMatrixMultiplication y MPSGraph matmul (fp32, buffers en VRAM, tiempo de pared).
#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#import <MetalPerformanceShadersGraph/MetalPerformanceShadersGraph.h>
#include <mach/mach_time.h>
static double now(void){ static mach_timebase_info_data_t tb; if(!tb.denom) mach_timebase_info(&tb); return (double)mach_absolute_time()*tb.numer/tb.denom/1e9; }
int main(void){@autoreleasepool{
  id<MTLDevice> d=MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q=[d newCommandQueue];
  for (NSNumber* nn in @[@512,@1024,@2048,@4096,@8192]) { NSUInteger N=nn.unsignedIntegerValue;
    id<MTLBuffer> a=[d newBufferWithLength:N*N*4 options:MTLResourceStorageModeManaged], c=[d newBufferWithLength:N*N*4 options:MTLResourceStorageModeManaged];
    float*p=a.contents; for(NSUInteger i=0;i<N*N;i++) p[i]=(i%7)*0.01f; [a didModifyRange:NSMakeRange(0,N*N*4)];
    MPSMatrixDescriptor*md=[MPSMatrixDescriptor matrixDescriptorWithRows:N columns:N rowBytes:N*4 dataType:MPSDataTypeFloat32];
    MPSMatrix*A=[[MPSMatrix alloc] initWithBuffer:a descriptor:md],*C=[[MPSMatrix alloc] initWithBuffer:c descriptor:md];
    MPSMatrixMultiplication*mm=[[MPSMatrixMultiplication alloc] initWithDevice:d resultRows:N resultColumns:N interiorColumns:N];
    int reps = N>=8192?3:(N>=2048?10:50); double fl=2.0*N*N*N;
    id<MTLCommandBuffer> last=[q commandBuffer]; [mm encodeToCommandBuffer:last leftMatrix:A rightMatrix:A resultMatrix:C]; [last commit]; [last waitUntilCompleted];
    double t0=now(); for(int r=0;r<reps;r++){ last=[q commandBuffer]; [mm encodeToCommandBuffer:last leftMatrix:A rightMatrix:A resultMatrix:C]; [last commit]; } [last waitUntilCompleted];
    double tm=(now()-t0)/reps;
    // MPSGraph
    MPSGraph*g=[MPSGraph new]; NSArray*sh=@[nn,nn];
    MPSGraphTensor*pa=[g placeholderWithShape:sh dataType:MPSDataTypeFloat32 name:nil];
    MPSGraphTensor*pc=[g matrixMultiplicationWithPrimaryTensor:pa secondaryTensor:pa name:nil];
    MPSGraphTensorData*ta=[[MPSGraphTensorData alloc] initWithMTLBuffer:a shape:sh dataType:MPSDataTypeFloat32];
    MPSGraphExecutable*ex=[g compileWithDevice:[MPSGraphDevice deviceWithMTLDevice:d] feeds:@{pa:[[MPSGraphShapedType alloc] initWithShape:sh dataType:MPSDataTypeFloat32]} targetTensors:@[pc] targetOperations:nil compilationDescriptor:nil];
    MPSCommandBuffer*gb=[MPSCommandBuffer commandBufferFromCommandQueue:q]; [ex encodeToCommandBuffer:gb inputsArray:@[ta] resultsArray:nil executionDescriptor:nil]; [gb commit]; [gb waitUntilCompleted];
    t0=now(); for(int r=0;r<reps;r++){ gb=[MPSCommandBuffer commandBufferFromCommandQueue:q]; [ex encodeToCommandBuffer:gb inputsArray:@[ta] resultsArray:nil executionDescriptor:nil]; [gb commit]; } [gb waitUntilCompleted];
    double tg=(now()-t0)/reps;
    printf("N=%5lu  MPSMatrixMultiplication %5.2f TFLOPS   MPSGraph matmul %5.2f TFLOPS\n", N, fl/tm/1e12, fl/tg/1e12);
  }
}}
