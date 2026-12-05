// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Mide directamente polaris_conv2d_nchw (sin MPS). Uso: conv-tune [archivo.metal] [funcion]
#import <Metal/Metal.h>
#include <mach/mach_time.h>
typedef struct { uint32_t C,H,W,K,P,Q,R,S,sh,sw,dh,dw; int32_t pt,pl; uint32_t crs,pq; uint64_t offX,offW,offY,strideX,strideY; } ConvParams;
static double now(void){ static mach_timebase_info_data_t tb; if(!tb.denom) mach_timebase_info(&tb); return (double)mach_absolute_time()*tb.numer/tb.denom/1e9; }
int main(int argc,char**argv){@autoreleasepool{
  id<MTLDevice> d=MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q=[d newCommandQueue]; NSError*e;
  NSString*path=argc>1?[NSString stringWithUTF8String:argv[1]]:@"crates/polaris-mps/src/conv.metal";
  NSString*fn=argc>2?[NSString stringWithUTF8String:argv[2]]:@"polaris_conv2d_nchw";
  id<MTLLibrary> L=[d newLibraryWithSource:[NSString stringWithContentsOfFile:path encoding:NSUTF8StringEncoding error:&e] options:nil error:&e]; if(!L){NSLog(@"%@",e);return 1;}
  id<MTLComputePipelineState> P=[d newComputePipelineStateWithFunction:[L newFunctionWithName:fn] error:&e]; if(!P){NSLog(@"%@",e);return 1;}
  int cases[][5]={{64,56,56,256,1},{256,56,56,64,1},{64,224,224,64,3},{128,112,112,128,3},{256,56,56,256,3},{512,28,28,512,3},{512,28,28,512,1}};
  for(int ci=0;ci<7;ci++){ int C=cases[ci][0],H=cases[ci][1],W=cases[ci][2],K=cases[ci][3],R=cases[ci][4];
    ConvParams p={C,H,W,K,H,W,R,R,1,1,1,1,R/2,R/2,C*R*R,H*W,0,0,0,0,0};
    id<MTLBuffer> x=[d newBufferWithLength:(size_t)C*H*W*4 options:MTLResourceStorageModePrivate], w=[d newBufferWithLength:(size_t)K*C*R*R*4 options:MTLResourceStorageModePrivate], y=[d newBufferWithLength:(size_t)K*H*W*4 options:MTLResourceStorageModePrivate];
    int reps=20; id<MTLCommandBuffer> last; double t0=0;
    for(int r=-1;r<reps;r++){ if(r==0)t0=now(); last=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[last computeCommandEncoder]; [en setComputePipelineState:P];
      [en setBuffer:x offset:0 atIndex:0]; [en setBuffer:w offset:0 atIndex:1]; [en setBuffer:y offset:0 atIndex:2]; [en setBytes:&p length:sizeof p atIndex:3];
      int T=getenv("TILE")?atoi(getenv("TILE")):64; [en dispatchThreadgroups:MTLSizeMake((H*W+T-1)/T,(K+T-1)/T,1) threadsPerThreadgroup:MTLSizeMake(16,16,1)]; [en endEncoding]; [last commit]; if(r<0)[last waitUntilCompleted]; }
    [last waitUntilCompleted]; double t=(now()-t0)/reps;
    printf("C=%3d %3dx%3d K=%3d %dx%d: %.2f TFLOPS (%.3f ms)\n",C,H,W,K,R,R,2.0*K*H*W*C*R*R/t/1e12,t*1e3);
  }
}}
