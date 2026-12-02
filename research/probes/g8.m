#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#include <mach/mach_time.h>
static NSString* src = @"#include <metal_stdlib>\nusing namespace metal;\n"
"kernel void sgemm8(device const float* A [[buffer(0)]], device const float* B [[buffer(1)]], device float* C [[buffer(2)]], constant uint& N [[buffer(3)]],\n"
" uint2 tg [[threadgroup_position_in_grid]], uint2 lt [[thread_position_in_threadgroup]]) {\n"
"  threadgroup float As[8][128+4]; threadgroup float Bs[8][128+4];\n"
"  uint tx=lt.x, ty=lt.y; uint row0=tg.y*128, col0=tg.x*128; float acc[8][8]; for(int i=0;i<8;i++)for(int j=0;j<8;j++)acc[i][j]=0; uint t=ty*16+tx;\n"
"  for(uint k0=0;k0<N;k0+=8){\n"
"    for(uint i=t;i<1024;i+=256){ uint r=i/8,k=i%8; As[k][r]=A[(row0+r)*N+k0+k]; uint kk=i/128,c=i%128; Bs[kk][c]=B[(k0+kk)*N+col0+c]; }\n"
"    threadgroup_barrier(mem_flags::mem_threadgroup);\n"
"    for(uint k=0;k<8;k++){ float a[8],b[8]; for(int i=0;i<8;i++){a[i]=As[k][ty+16*i]; b[i]=Bs[k][tx+16*i];} for(int i=0;i<8;i++)for(int j=0;j<8;j++)acc[i][j]=fma(a[i],b[j],acc[i][j]); }\n"
"    threadgroup_barrier(mem_flags::mem_threadgroup);\n"
"  }\n"
"  for(int i=0;i<8;i++)for(int j=0;j<8;j++) C[(row0+ty+16*i)*N+col0+tx+16*j]=acc[i][j]; }\n";
static double now(){ static mach_timebase_info_data_t tb; if(!tb.denom) mach_timebase_info(&tb); return (double)mach_absolute_time()*tb.numer/tb.denom/1e9; }
int main(){@autoreleasepool{
 id<MTLDevice> d=MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q=[d newCommandQueue]; NSError*e;
 id<MTLComputePipelineState> G=[d newComputePipelineStateWithFunction:[[d newLibraryWithSource:src options:nil error:&e] newFunctionWithName:@"sgemm8"] error:&e]; if(!G){NSLog(@"%@",e);return 1;}
 for (NSNumber* nn in @[@2048,@4096,@8192]) { NSUInteger N=nn.unsignedIntegerValue; uint32_t n32=(uint32_t)N;
  id<MTLBuffer> a=[d newBufferWithLength:N*N*4 options:MTLResourceStorageModeManaged], b=[d newBufferWithLength:N*N*4 options:MTLResourceStorageModeManaged], c=[d newBufferWithLength:N*N*4 options:MTLResourceStorageModeManaged];
  float*pa=a.contents,*pb=b.contents; for(NSUInteger i=0;i<N*N;i++){pa[i]=(i%7)*0.01f; pb[i]=(i%5)*0.02f;} [a didModifyRange:NSMakeRange(0,N*N*4)]; [b didModifyRange:NSMakeRange(0,N*N*4)];
  MPSMatrixDescriptor*md=[MPSMatrixDescriptor matrixDescriptorWithRows:N columns:N rowBytes:N*4 dataType:MPSDataTypeFloat32];
  MPSMatrix*A=[[MPSMatrix alloc] initWithBuffer:a descriptor:md],*B=[[MPSMatrix alloc] initWithBuffer:b descriptor:md],*C=[[MPSMatrix alloc] initWithBuffer:c descriptor:md];
  MPSMatrixMultiplication*mm=[[MPSMatrixMultiplication alloc] initWithDevice:d resultRows:N resultColumns:N interiorColumns:N];
  int reps = N>=8192?3:10; double fl=2.0*N*N*N;
  // warm
  { id<MTLCommandBuffer> cb=[q commandBuffer]; [mm encodeToCommandBuffer:cb leftMatrix:A rightMatrix:B resultMatrix:C]; [cb commit]; [cb waitUntilCompleted]; }
  double t0=now(); id<MTLCommandBuffer> last;
  for(int r=0;r<reps;r++){ last=[q commandBuffer]; [mm encodeToCommandBuffer:last leftMatrix:A rightMatrix:B resultMatrix:C]; [last commit]; } [last waitUntilCompleted]; double tm=(now()-t0)/reps;
  t0=now();
  for(int r=0;r<reps;r++){ last=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[last computeCommandEncoder]; [en setComputePipelineState:G];
   [en setBuffer:a offset:0 atIndex:0]; [en setBuffer:b offset:0 atIndex:1]; [en setBuffer:c offset:0 atIndex:2]; [en setBytes:&n32 length:4 atIndex:3];
   [en dispatchThreadgroups:MTLSizeMake(N/128,N/128,1) threadsPerThreadgroup:MTLSizeMake(16,16,1)]; [en endEncoding]; [last commit]; } [last waitUntilCompleted]; double tg=(now()-t0)/reps;
  { id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLBlitCommandEncoder> bl=[cb blitCommandEncoder]; [bl synchronizeResource:c]; [bl endEncoding]; [cb commit]; [cb waitUntilCompleted]; }
  float ref=0; for(NSUInteger k=0;k<N;k++) ref+=pa[5*N+k]*pb[k*N+7];
  printf("N=%lu wall-clock: MPS %.2f TFLOPS | GEMM propio 8x8 %.2f TFLOPS (val %.4f ref %.4f)\n",N,fl/tm/1e12,fl/tg/1e12,((float*)c.contents)[5*N+7],ref);
 }
}}
