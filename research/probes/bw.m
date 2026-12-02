#import <Metal/Metal.h>
static NSString* src=@"#include <metal_stdlib>\nusing namespace metal;\nkernel void cp(device const float4* a [[buffer(0)]], device float4* b [[buffer(1)]], uint id [[thread_position_in_grid]]){ b[id]=a[id]*1.0001f; }\n";
int main(){@autoreleasepool{ id<MTLDevice> d=MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q=[d newCommandQueue]; NSError*e;
 id<MTLComputePipelineState> P=[d newComputePipelineStateWithFunction:[[d newLibraryWithSource:src options:nil error:&e] newFunctionWithName:@"cp"] error:&e];
 NSUInteger n=64<<20; id<MTLBuffer> a=[d newBufferWithLength:n*16 options:MTLResourceStorageModePrivate], b=[d newBufferWithLength:n*16 options:MTLResourceStorageModePrivate]; double best=1e9;
 for(int r=0;r<10;r++){ id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[cb computeCommandEncoder]; [en setComputePipelineState:P]; [en setBuffer:a offset:0 atIndex:0]; [en setBuffer:b offset:0 atIndex:1];
  [en dispatchThreads:MTLSizeMake(n,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)]; [en endEncoding]; [cb commit]; [cb waitUntilCompleted]; best=fmin(best,cb.GPUEndTime-cb.GPUStartTime);}
 printf("copy bandwidth: %.0f GB/s\n", 2.0*n*16/best/1e9); }}
