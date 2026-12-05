// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Mide directamente los kernels de crates/polaris-mps/src/gemm.metal (sin MPS).
#import <Metal/Metal.h>
#include <mach/mach_time.h>
typedef struct { uint32_t M,N,K,lda,ldb,ldc; uint64_t offA,offB,offC,sA,sB,sC; float alpha,beta; } Params;
static double now(void){ static mach_timebase_info_data_t tb; if(!tb.denom) mach_timebase_info(&tb); return (double)mach_absolute_time()*tb.numer/tb.denom/1e9; }
int main(int argc,char**argv){@autoreleasepool{
  id<MTLDevice> d=MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q=[d newCommandQueue]; NSError*e;
  NSString*src=[NSString stringWithContentsOfFile:@"crates/polaris-mps/src/gemm.metal" encoding:NSUTF8StringEncoding error:&e];
  id<MTLLibrary> L=[d newLibraryWithSource:src options:nil error:&e]; if(!L){NSLog(@"%@",e);return 1;}
  NSString*fn = argc>1?[NSString stringWithUTF8String:argv[1]]:@"polaris_sgemm_nn";
  id<MTLComputePipelineState> P=[d newComputePipelineStateWithFunction:[L newFunctionWithName:fn] error:&e]; if(!P){NSLog(@"%@",e);return 1;}
  uint32_t tile = argc>2?atoi(argv[2]):128, tpg = argc>3?atoi(argv[3]):16;
  for (NSNumber* nn in @[@1024,@2048,@4096,@8192]) { uint32_t N=nn.unsignedIntValue;
    id<MTLBuffer> a=[d newBufferWithLength:(size_t)N*N*4 options:MTLResourceStorageModeManaged], b=[d newBufferWithLength:(size_t)N*N*4 options:MTLResourceStorageModeManaged], c=[d newBufferWithLength:(size_t)N*N*4 options:MTLResourceStorageModeManaged];
    float*pa=a.contents,*pb=b.contents; for(size_t i=0;i<(size_t)N*N;i++){pa[i]=(i%7)*0.01f; pb[i]=(i%5)*0.02f;} [a didModifyRange:NSMakeRange(0,a.length)]; [b didModifyRange:NSMakeRange(0,b.length)];
    Params p={N,N,N,N,N,N,0,0,0,0,0,0,1.0f,0.0f};
    int reps=N>=8192?3:10; id<MTLCommandBuffer> last=nil; double t0=0;
    for(int r=-1;r<reps;r++){ if(r==0) t0=now(); last=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[last computeCommandEncoder]; [en setComputePipelineState:P];
      [en setBuffer:a offset:0 atIndex:0]; [en setBuffer:b offset:0 atIndex:1]; [en setBuffer:c offset:0 atIndex:2]; [en setBytes:&p length:sizeof p atIndex:3];
      [en dispatchThreadgroups:MTLSizeMake((N+tile-1)/tile,(N+tile-1)/tile,1) threadsPerThreadgroup:MTLSizeMake(tpg,tpg,1)]; [en endEncoding]; [last commit]; if(r<0)[last waitUntilCompleted]; }
    [last waitUntilCompleted]; double t=(now()-t0)/reps;
    id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLBlitCommandEncoder> bl=[cb blitCommandEncoder]; [bl synchronizeResource:c]; [bl endEncoding]; [cb commit]; [cb waitUntilCompleted];
    double ref=0; for(uint32_t k=0;k<N;k++) ref+=(double)pa[5*N+k]*pb[(size_t)k*N+7];
    printf("%s N=%5u  %.2f TFLOPS  (c=%.4f ref=%.4f)\n",fn.UTF8String,N,2.0*N*N*N/t/1e12,((float*)c.contents)[5*N+7],ref);
  }
}}
