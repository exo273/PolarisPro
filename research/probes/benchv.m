#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
static NSString* src = @"#include <metal_stdlib>\nusing namespace metal;\n"
"kernel void peak(device float* o [[buffer(0)]], uint id [[thread_position_in_grid]]) {\n"
"  float a0=id*1e-7f,a1=a0+1,a2=a0+2,a3=a0+3,a4=a0+4,a5=a0+5,a6=a0+6,a7=a0+7; float b=0.9999f,c=1e-6f;\n"
"  for(int i=0;i<1024;i++){ a0=fma(a0,b,c);a1=fma(a1,b,c);a2=fma(a2,b,c);a3=fma(a3,b,c);a4=fma(a4,b,c);a5=fma(a5,b,c);a6=fma(a6,b,c);a7=fma(a7,b,c);}\n"
"  o[id]=a0+a1+a2+a3+a4+a5+a6+a7; }\n"
// tiled SGEMM 64x64 tile, 256 threads, each 4x4 outputs, K-tile 16, LDS
"kernel void sgemm(device const float* A [[buffer(0)]], device const float* B [[buffer(1)]], device float* C [[buffer(2)]], constant uint& N [[buffer(3)]],\n"
" uint2 tg [[threadgroup_position_in_grid]], uint2 lt [[thread_position_in_threadgroup]]) {\n"
"  threadgroup float As[16][64+4]; threadgroup float Bs[16][64+4];\n"
"  uint tx=lt.x, ty=lt.y; uint row0=tg.y*64, col0=tg.x*64; float acc[4][4]={{0}}; uint t=ty*16+tx;\n"
"  for(uint k0=0;k0<N;k0+=16){\n"
"    for(uint i=t;i<1024;i+=256){ uint r=i/16,k=i%16; As[k][r]=A[(row0+r)*N+k0+k]; uint kk=i/64,c=i%64; Bs[kk][c]=B[(k0+kk)*N+col0+c]; }\n"
"    threadgroup_barrier(mem_flags::mem_threadgroup);\n"
"    for(uint k=0;k<16;k++){ float a[4],b[4]; for(int i=0;i<4;i++){a[i]=As[k][ty*4+i]; b[i]=Bs[k][tx*4+i];} for(int i=0;i<4;i++)for(int j=0;j<4;j++)acc[i][j]=fma(a[i],b[j],acc[i][j]); }\n"
"    threadgroup_barrier(mem_flags::mem_threadgroup);\n"
"  }\n"
"  for(int i=0;i<4;i++)for(int j=0;j<4;j++) C[(row0+ty*4+i)*N+col0+tx*4+j]=acc[i][j]; }\n";
static double gpu(id<MTLCommandBuffer> cb){ return cb.GPUEndTime-cb.GPUStartTime; }
int main(){@autoreleasepool{
 id<MTLDevice> d=MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q=[d newCommandQueue]; NSError*e;
 id<MTLLibrary> L=[d newLibraryWithSource:src options:nil error:&e]; if(!L){NSLog(@"%@",e);return 1;}
 id<MTLComputePipelineState> P=[d newComputePipelineStateWithFunction:[L newFunctionWithName:@"peak"] error:&e];
 id<MTLComputePipelineState> G=[d newComputePipelineStateWithFunction:[L newFunctionWithName:@"sgemm"] error:&e];
 NSUInteger T=36*64*40*8; id<MTLBuffer> ob=[d newBufferWithLength:T*4 options:MTLResourceStorageModePrivate];
 double best=1e9; for(int r=0;r<15;r++){ id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[cb computeCommandEncoder];
  [en setComputePipelineState:P]; [en setBuffer:ob offset:0 atIndex:0]; [en dispatchThreads:MTLSizeMake(T,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)]; [en endEncoding]; [cb commit]; [cb waitUntilCompleted]; best=fmin(best,gpu(cb)); }
 printf("FMA peak: %.2f TFLOPS\n", (double)T*1024*8*2/best/1e12);
 for (NSNumber* nn in @[@1024,@2048,@4096,@8192]) { NSUInteger N=nn.unsignedIntegerValue;
  id<MTLBuffer> a=[d newBufferWithLength:N*N*4 options:MTLResourceStorageModeManaged], b=[d newBufferWithLength:N*N*4 options:MTLResourceStorageModeManaged], c=[d newBufferWithLength:N*N*4 options:MTLResourceStorageModeManaged];
  float*pa=a.contents,*pb=b.contents; for(NSUInteger i=0;i<N*N;i++){pa[i]=(i%7)*0.01f; pb[i]=(i%5)*0.02f;} [a didModifyRange:NSMakeRange(0,N*N*4)]; [b didModifyRange:NSMakeRange(0,N*N*4)];
  MPSMatrixDescriptor*md=[MPSMatrixDescriptor matrixDescriptorWithRows:N columns:N rowBytes:N*4 dataType:MPSDataTypeFloat32];
  MPSMatrix*A=[[MPSMatrix alloc] initWithBuffer:a descriptor:md],*B=[[MPSMatrix alloc] initWithBuffer:b descriptor:md],*C=[[MPSMatrix alloc] initWithBuffer:c descriptor:md];
  MPSMatrixMultiplication*mm=[[MPSMatrixMultiplication alloc] initWithDevice:d resultRows:N resultColumns:N interiorColumns:N];
  double bm=1e9,bg=1e9;
  for(int r=0;r<8;r++){ id<MTLCommandBuffer> cb=[q commandBuffer]; [mm encodeToCommandBuffer:cb leftMatrix:A rightMatrix:B resultMatrix:C]; [cb commit]; [cb waitUntilCompleted]; bm=fmin(bm,gpu(cb)); }
  {id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLBlitCommandEncoder> bl=[cb blitCommandEncoder]; [bl synchronizeResource:c]; [bl endEncoding]; [cb commit]; [cb waitUntilCompleted];}
  float ref=0; for(NSUInteger k=0;k<N;k++) ref+=pa[5*N+k]*pb[k*N+7]; float mpsv=((float*)c.contents)[5*N+7];
  uint32_t n32=(uint32_t)N;
  for(int r=0;r<8;r++){ id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[cb computeCommandEncoder]; [en setComputePipelineState:G];
   [en setBuffer:a offset:0 atIndex:0]; [en setBuffer:b offset:0 atIndex:1]; [en setBuffer:c offset:0 atIndex:2]; [en setBytes:&n32 length:4 atIndex:3];
   [en dispatchThreadgroups:MTLSizeMake(N/64,N/64,1) threadsPerThreadgroup:MTLSizeMake(16,16,1)]; [en endEncoding]; [cb commit]; [cb waitUntilCompleted]; bg=fmin(bg,gpu(cb)); }
  {id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLBlitCommandEncoder> bl=[cb blitCommandEncoder]; [bl synchronizeResource:c]; [bl endEncoding]; [cb commit]; [cb waitUntilCompleted];}
  float myv=((float*)c.contents)[5*N+7];
  double fl=2.0*N*N*N; printf("N=%lu  MPS %.2f TFLOPS (val %.4f)   hand-LDS %.2f TFLOPS (val %.4f)  ref %.4f\n",N,fl/bm/1e12,mpsv,fl/bg/1e12,myv,ref);
 }
}}
