// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// TFLOPS de MPSMatrixMultiplication por variante de transposicion (fp32, VRAM, tiempo de pared).
#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#include <mach/mach_time.h>
static double now(void){ static mach_timebase_info_data_t tb; if(!tb.denom) mach_timebase_info(&tb); return (double)mach_absolute_time()*tb.numer/tb.denom/1e9; }
int main(void){@autoreleasepool{
  id<MTLDevice> d=MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q=[d newCommandQueue];
  printf("%-6s","N"); for(int t=0;t<4;t++) printf("  %s%s   ", (t&1)?"T":"N", (t>>1)?"T":"N"); printf("\n");
  for (NSNumber* nn in @[@256,@512,@1024,@2048,@4096,@8192]) { NSUInteger N=nn.unsignedIntegerValue; printf("%-6lu",N);
    id<MTLBuffer> a=[d newBufferWithLength:N*N*4 options:MTLResourceStorageModePrivate], c=[d newBufferWithLength:N*N*4 options:MTLResourceStorageModePrivate];
    MPSMatrixDescriptor*md=[MPSMatrixDescriptor matrixDescriptorWithRows:N columns:N rowBytes:N*4 dataType:MPSDataTypeFloat32];
    MPSMatrix*A=[[MPSMatrix alloc] initWithBuffer:a descriptor:md],*C=[[MPSMatrix alloc] initWithBuffer:c descriptor:md];
    for(int t=0;t<4;t++){
      MPSMatrixMultiplication*mm=[[MPSMatrixMultiplication alloc] initWithDevice:d transposeLeft:t&1 transposeRight:t>>1 resultRows:N resultColumns:N interiorColumns:N alpha:1 beta:0];
      int reps = N>=8192?3:(N>=2048?10:(N>=512?50:200)); double fl=2.0*N*N*N;
      id<MTLCommandBuffer> last=[q commandBuffer]; [mm encodeToCommandBuffer:last leftMatrix:A rightMatrix:A resultMatrix:C]; [last commit]; [last waitUntilCompleted];
      double t0=now(); for(int r=0;r<reps;r++){ last=[q commandBuffer]; [mm encodeToCommandBuffer:last leftMatrix:A rightMatrix:A resultMatrix:C]; [last commit]; } [last waitUntilCompleted];
      printf("  %5.2f ", fl/((now()-t0)/reps)/1e12);
    }
    printf(" TFLOPS\n");
  }
}}
