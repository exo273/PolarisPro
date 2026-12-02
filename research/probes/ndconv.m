#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#import <MetalPerformanceShadersGraph/MetalPerformanceShadersGraph.h>
#import <objc/runtime.h>
#import <objc/message.h>
static void dumpobj(const char*tag,id o){ if(!o){printf("  %s=nil\n",tag);return;} printf("  %s: %s\n",tag,class_getName([o class]));
  unsigned n; objc_property_t*ps=class_copyPropertyList([o class],&n);
  for(unsigned i=0;i<n;i++){ const char*pn=property_getName(ps[i]); @try{ id v=[o valueForKey:[NSString stringWithUTF8String:pn]]; printf("     .%s = %s\n",pn,[[v description] UTF8String]); }@catch(id e){} } }
@interface P : NSObject @end
@implementation P
+ (BOOL)resolveInstanceMethod:(SEL)s { printf("  plugin resolveInstanceMethod %s\n",sel_getName(s)); return NO; }
- (id)forwardingTargetForSelector:(SEL)s { printf("  plugin forwardingTarget %s\n",sel_getName(s)); return nil; }
- (BOOL)respondsToSelector:(SEL)s { BOOL r=strncmp(sel_getName(s),"encodeToCommandBuffer:encoder:options:pluginOptions:primaryBuffer:",66)==0 && (getenv("PAD")? 1 : strstr(sel_getName(s),"padding")==NULL);
  printf("  plugin respondsToSelector %s -> %d\n",sel_getName(s),r); return r; }
- (NSMethodSignature*)methodSignatureForSelector:(SEL)s { return strstr(sel_getName(s),"padding")?[NSMethodSignature signatureWithObjCTypes:"q@:@@QQ@^v@^v@^v^v@Q"]:[NSMethodSignature signatureWithObjCTypes:"q@:@@QQ@^v@^v@^v@Q"]; }
- (void)forwardInvocation:(NSInvocation*)inv {
  printf("  ENCODE %s\n",sel_getName(inv.selector));
  __unsafe_unretained id cb,en,s,w,dst; NSUInteger opt,popt; void*si,*wi,*di,*pad=NULL;
  [inv getArgument:&cb atIndex:2];[inv getArgument:&en atIndex:3];[inv getArgument:&opt atIndex:4];[inv getArgument:&popt atIndex:5];
  [inv getArgument:&s atIndex:6];[inv getArgument:&si atIndex:7];[inv getArgument:&w atIndex:8];[inv getArgument:&wi atIndex:9];[inv getArgument:&dst atIndex:10];[inv getArgument:&di atIndex:11];
  if(strstr(sel_getName(inv.selector),"padding")) [inv getArgument:&pad atIndex:12];
  printf("  opt=%lu pluginOpt=%lu primary=%s(len %lu) secondary=%s dest=%s\n",opt,popt,class_getName([s class]),[(id<MTLBuffer>)s length],class_getName([w class]),class_getName([dst class]));
  for(int k=0;k<3;k++){ uint32_t*x=(uint32_t*)(k==0?si:k==1?wi:di); printf("  info%d:",k); for(int i=0;i<12;i++) printf(" %u",x[i]); printf("\n"); }
  if(pad){ uint64_t*x=pad; printf("  pad:"); for(int i=0;i<8;i++) printf(" %lld",(long long)x[i]); printf("\n"); }
  NSInteger r=getenv("RET")?atoi(getenv("RET")):1; [inv setReturnValue:&r]; }
@end
static id newND(id self, SEL _cmd, id desc){ printf("device <- newNDArrayConvolution2DWithDescriptor:\n"); dumpobj("desc",desc); return (__bridge id)(__bridge_retained void*)[P new]; }
int main(int argc,char**argv){@autoreleasepool{
 id<MTLDevice> d=MTLCreateSystemDefaultDevice();
 class_addMethod([d class],NSSelectorFromString(@"newNDArrayConvolution2DWithDescriptor:"),(IMP)newND,"@@:@");
 id<MTLCommandQueue> q=[d newCommandQueue];
 int HH=getenv("HH")?atoi(getenv("HH")):64, WW=getenv("WW")?atoi(getenv("WW")):48; int N=getenv("NB")?atoi(getenv("NB")):1, C=getenv("CC")?atoi(getenv("CC")):32,H=HH,W=WW,K=getenv("KK")?atoi(getenv("KK")):64, R=getenv("RR")?atoi(getenv("RR")):3,S=getenv("SS")?atoi(getenv("SS")):3, st=getenv("STRIDE")?atoi(getenv("STRIDE")):1;
 MPSGraph*g=[MPSGraph new];
 MPSGraphTensor*x=[g placeholderWithShape:@[@(N),@(C),@(H),@(W)] dataType:MPSDataTypeFloat32 name:nil];
 MPSGraphTensor*w=[g placeholderWithShape:@[@(K),@(C),@(R),@(S)] dataType:MPSDataTypeFloat32 name:nil];
 MPSGraphConvolution2DOpDescriptor*od=[MPSGraphConvolution2DOpDescriptor descriptorWithStrideInX:st strideInY:st dilationRateInX:1 dilationRateInY:1 groups:1 paddingStyle:(getenv("VALID")?MPSGraphPaddingStyleTF_VALID:MPSGraphPaddingStyleTF_SAME) dataLayout:MPSGraphTensorNamedDataLayoutNCHW weightsLayout:MPSGraphTensorNamedDataLayoutOIHW];
 MPSGraphTensor*y=[g convolution2DWithSourceTensor:x weightsTensor:w descriptor:od name:nil];
 id<MTLBuffer> xb=[d newBufferWithLength:N*C*H*W*4 options:0], wb=[d newBufferWithLength:K*C*R*S*4 options:0];
 MPSGraphTensorData*xd=[[MPSGraphTensorData alloc] initWithMTLBuffer:xb shape:@[@(N),@(C),@(H),@(W)] dataType:MPSDataTypeFloat32];
 MPSGraphTensorData*wd=[[MPSGraphTensorData alloc] initWithMTLBuffer:wb shape:@[@(K),@(C),@(R),@(S)] dataType:MPSDataTypeFloat32];
 NSDictionary*r=[g runWithMTLCommandQueue:q feeds:@{x:xd,w:wd} targetTensors:@[y] targetOperations:nil];
 printf("out shape %s\n",[[((MPSGraphTensorData*)r[y]).shape description] UTF8String]);
}}
