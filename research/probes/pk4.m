#import <Metal/Metal.h>
#include <mach/mach_time.h>
static double now(){ static mach_timebase_info_data_t tb; if(!tb.denom) mach_timebase_info(&tb); return (double)mach_absolute_time()*tb.numer/tb.denom/1e9; }
static NSString* src=@"#include <metal_stdlib>\nusing namespace metal;\n"
"kernel void v4(device float4* o [[buffer(0)]], constant float2& bc [[buffer(1)]], uint id [[thread_position_in_grid]]){ float4 a0=float4(id)*1e-7f,a1=a0+1,a2=a0+2,a3=a0+3; float4 b=bc.x,c=bc.y;\n"
" for(int i=0;i<ITER;i++){a0=fma(a0,b,c);a1=fma(a1,b,c);a2=fma(a2,b,c);a3=fma(a3,b,c);} o[id]=a0+a1+a2+a3; }\n"
"kernel void s16(device float* o [[buffer(0)]], constant float2& bc [[buffer(1)]], uint id [[thread_position_in_grid]]){ float a[16]; for(int j=0;j<16;j++)a[j]=id*1e-7f+j; float b=bc.x,c=bc.y;\n"
" for(int i=0;i<ITER;i++){ for(int j=0;j<16;j++) a[j]=fma(a[j],b,c);} float s=0; for(int j=0;j<16;j++)s+=a[j]; o[id]=s; }\n";
int main(){@autoreleasepool{ id<MTLDevice> d=MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q=[d newCommandQueue]; NSError*e;
 for(NSNumber* itn in @[@1024,@8192]){ int IT=itn.intValue;
 MTLCompileOptions*o=[MTLCompileOptions new]; o.preprocessorMacros=@{@"ITER":itn};
 id<MTLLibrary> L=[d newLibraryWithSource:src options:o error:&e]; if(!L){NSLog(@"%@",e);return 1;}
 for(NSString*fn in @[@"v4",@"s16"]){ id<MTLComputePipelineState> P=[d newComputePipelineStateWithFunction:[L newFunctionWithName:fn] error:&e];
  NSUInteger T=36*4*64*40*4; id<MTLBuffer> ob=[d newBufferWithLength:T*16 options:MTLResourceStorageModeShared]; float bc[2]={0.9999f,1e-6f};
  int reps=8; double gbest=1e9; id<MTLCommandBuffer> last; double t0=now();
  for(int r=0;r<reps;r++){ last=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[last computeCommandEncoder]; [en setComputePipelineState:P]; [en setBuffer:ob offset:0 atIndex:0]; [en setBytes:bc length:8 atIndex:1];
   [en dispatchThreads:MTLSizeMake(T,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)]; [en endEncoding]; [last commit]; }
  [last waitUntilCompleted]; double wall=(now()-t0)/reps; gbest=last.GPUEndTime-last.GPUStartTime;
  double fl=(double)T*IT*16*2;
  printf("ITER=%d %s: wall %.2f TFLOPS (%.2f ms/disp)  gpu-ts %.2f TFLOPS\n",IT,fn.UTF8String,fl/wall/1e12,wall*1e3,fl/gbest/1e12);}}
}}
