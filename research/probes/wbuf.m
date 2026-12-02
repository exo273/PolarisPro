// Que buffer de pesos entrega MPSGraph al plugin: placeholder vs constante, varias ejecuciones.
#import <Metal/Metal.h>
#import <MetalPerformanceShadersGraph/MetalPerformanceShadersGraph.h>
#import <objc/runtime.h>
@interface P : NSObject @end
@implementation P
- (BOOL)respondsToSelector:(SEL)s { return strstr(sel_getName(s),"padding")!=NULL && strstr(sel_getName(s),"primaryBuffer"); }
- (NSMethodSignature*)methodSignatureForSelector:(SEL)s { return [NSMethodSignature signatureWithObjCTypes:"q@:@@QQ@^v@^v@^v^v@Q"]; }
- (void)forwardInvocation:(NSInvocation*)inv { __unsafe_unretained id w; uint64_t*wi; [inv getArgument:&w atIndex:8]; [inv getArgument:&wi atIndex:9];
  printf("  encode plugin=%p  pesos=%p (%s, len %lu, gpuAddr 0x%llx, offset %llu, label %s)\n",(__bridge void*)self,(__bridge void*)w,class_getName([w class]),[(id<MTLBuffer>)w length],[(id<MTLBuffer>)w gpuAddress],wi[0],[[(id<MTLBuffer>)w label] UTF8String]?:"-");
  NSInteger r=1; [inv setReturnValue:&r]; }
@end
static id newND(id self, SEL _cmd, id desc){ id p=[P new]; printf("  new plugin %p\n",(__bridge void*)p); return (__bridge id)(__bridge_retained void*)p; }
int main(int argc,char**argv){@autoreleasepool{
 id<MTLDevice> d=MTLCreateSystemDefaultDevice();
 class_addMethod([d class],NSSelectorFromString(@"newNDArrayConvolution2DWithDescriptor:"),(IMP)newND,"@@:@");
 id<MTLCommandQueue> q=[d newCommandQueue];
 int C=128,K=128,H=28,W=28;
 for(int mode=0;mode<2;mode++){
  printf("== %s\n", mode==0?"pesos placeholder (feed)":"pesos constante (constantWithData)");
  MPSGraph*g=[MPSGraph new];
  MPSGraphTensor*x=[g placeholderWithShape:@[@1,@(C),@(H),@(W)] dataType:MPSDataTypeFloat32 name:nil];
  NSMutableData*wd=[NSMutableData dataWithLength:K*C*9*4];
  MPSGraphTensor*w= mode==0 ? [g placeholderWithShape:@[@(K),@(C),@3,@3] dataType:MPSDataTypeFloat32 name:nil] : [g constantWithData:wd shape:@[@(K),@(C),@3,@3] dataType:MPSDataTypeFloat32];
  MPSGraphConvolution2DOpDescriptor*od=[MPSGraphConvolution2DOpDescriptor descriptorWithStrideInX:1 strideInY:1 dilationRateInX:1 dilationRateInY:1 groups:1 paddingStyle:MPSGraphPaddingStyleTF_SAME dataLayout:MPSGraphTensorNamedDataLayoutNCHW weightsLayout:MPSGraphTensorNamedDataLayoutOIHW];
  MPSGraphTensor*y=[g convolution2DWithSourceTensor:x weightsTensor:w descriptor:od name:nil];
  id<MTLBuffer> xb=[d newBufferWithLength:C*H*W*4 options:0], wb1=[d newBufferWithLength:K*C*9*4 options:0], wb2=[d newBufferWithLength:K*C*9*4 options:0];
  for(int run=0;run<3;run++){
    NSMutableDictionary*feeds=[@{x:[[MPSGraphTensorData alloc] initWithMTLBuffer:xb shape:@[@1,@(C),@(H),@(W)] dataType:MPSDataTypeFloat32]} mutableCopy];
    if(mode==0){ id<MTLBuffer> wb = run<2?wb1:wb2; printf(" run %d: feed pesos=%p\n",run,(__bridge void*)wb); feeds[w]=[[MPSGraphTensorData alloc] initWithMTLBuffer:wb shape:@[@(K),@(C),@3,@3] dataType:MPSDataTypeFloat32]; }
    else printf(" run %d\n",run);
    [g runWithMTLCommandQueue:q feeds:feeds targetTensors:@[y] targetOperations:nil];
  }
 }
}}
