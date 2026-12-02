// what is pad struct order? use asymmetric explicit padding via MPSGraph explicit padding
#import <Metal/Metal.h>
#import <MetalPerformanceShadersGraph/MetalPerformanceShadersGraph.h>
#import <objc/runtime.h>
@interface P : NSObject @end
@implementation P
- (BOOL)respondsToSelector:(SEL)s { return strstr(sel_getName(s),"padding")!=NULL && strstr(sel_getName(s),"primaryBuffer"); }
- (NSMethodSignature*)methodSignatureForSelector:(SEL)s { return [NSMethodSignature signatureWithObjCTypes:"q@:@@QQ@^v@^v@^v^v@Q"]; }
- (void)forwardInvocation:(NSInvocation*)inv { int64_t*pad; [inv getArgument:&pad atIndex:12]; printf("ENCODE pad: %lld %lld %lld %lld %lld %lld\n",pad[0],pad[1],pad[2],pad[3],pad[4],pad[5]); NSInteger r=1; [inv setReturnValue:&r]; }
@end
static id newND(id self, SEL _cmd, id desc){ return (__bridge id)(__bridge_retained void*)[P new]; }
int main(int argc,char**argv){@autoreleasepool{
 id<MTLDevice> d=MTLCreateSystemDefaultDevice();
 class_addMethod([d class],NSSelectorFromString(@"newNDArrayConvolution2DWithDescriptor:"),(IMP)newND,"@@:@");
 id<MTLCommandQueue> q=[d newCommandQueue];
 int pl=atoi(argv[1]),pr=atoi(argv[2]),pt=atoi(argv[3]),pb=atoi(argv[4]);
 MPSGraph*g=[MPSGraph new];
 MPSGraphTensor*x=[g placeholderWithShape:@[@1,@32,@64,@48] dataType:MPSDataTypeFloat32 name:nil];
 MPSGraphTensor*w=[g placeholderWithShape:@[@64,@32,@3,@3] dataType:MPSDataTypeFloat32 name:nil];
 MPSGraphConvolution2DOpDescriptor*od=[MPSGraphConvolution2DOpDescriptor descriptorWithStrideInX:1 strideInY:1 dilationRateInX:1 dilationRateInY:1 groups:1 paddingLeft:pl paddingRight:pr paddingTop:pt paddingBottom:pb paddingStyle:MPSGraphPaddingStyleExplicit dataLayout:MPSGraphTensorNamedDataLayoutNCHW weightsLayout:MPSGraphTensorNamedDataLayoutOIHW];
 MPSGraphTensor*y=[g convolution2DWithSourceTensor:x weightsTensor:w descriptor:od name:nil];
 id<MTLBuffer> xb=[d newBufferWithLength:32*64*48*4 options:0], wb=[d newBufferWithLength:64*32*9*4 options:0];
 NSDictionary*r=[g runWithMTLCommandQueue:q feeds:@{x:[[MPSGraphTensorData alloc] initWithMTLBuffer:xb shape:@[@1,@32,@64,@48] dataType:MPSDataTypeFloat32], w:[[MPSGraphTensorData alloc] initWithMTLBuffer:wb shape:@[@64,@32,@3,@3] dataType:MPSDataTypeFloat32]} targetTensors:@[y] targetOperations:nil];
 printf("out %s\n",[[((MPSGraphTensorData*)r[y]).shape componentsJoinedByString:@"x"] UTF8String]);
}}
