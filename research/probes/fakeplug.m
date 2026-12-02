#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#import <objc/runtime.h>
static void logsel(id self, SEL _cmd){ printf("  plugin <- %s\n", sel_getName(_cmd)); }
@interface FakeGEMM : NSObject @end
@implementation FakeGEMM
+ (BOOL)resolveInstanceMethod:(SEL)s { return NO; }
- (BOOL)respondsToSelector:(SEL)s { BOOL r=[super respondsToSelector:s]; printf("  plugin respondsToSelector? %s -> %d\n", sel_getName(s), r); return r; }
- (NSInteger)encodeToCommandBuffer:(id)cb encoder:(id)en options:(NSUInteger)opt batchSize:(NSUInteger)bs resultRows:(NSUInteger)M resultColumns:(NSUInteger)N interiorColumns:(NSUInteger)K alpha:(double)al beta:(double)be A:(id)A aInfo:(void*)ai B:(id)B bInfo:(void*)bi C:(id)C cInfo:(void*)ci predicationBuffer:(id)pb predicationOffset:(NSUInteger)po {
  printf("  PLUGIN ENCODE M=%lu N=%lu K=%lu batch=%lu A=%s encoder=%s\n",M,N,K,bs,class_getName([A class]),class_getName([en class])); return 0; }
- (void)forwardInvocation:(NSInvocation*)inv { printf("  plugin call: %s\n", sel_getName(inv.selector)); }
- (NSMethodSignature*)methodSignatureForSelector:(SEL)s { NSMethodSignature*m=[super methodSignatureForSelector:s]; return m?:[NSMethodSignature signatureWithObjCTypes:"@@:@@@@@@@@@@@@@@"]; }
@end
static id newMM(id self, SEL _cmd, BOOL tl, BOOL tr, NSUInteger M, NSUInteger N, NSUInteger K, double alpha, double beta){
  printf("device <- newMatrixMultiplicationWithTransposeLeft:%d right:%d M=%lu N=%lu K=%lu alpha=%g beta=%g\n",tl,tr,M,N,K,alpha,beta);
  return [FakeGEMM new]; }
static IMP origR;
static NSString* fakeName(id s, SEL c){ const char*e=getenv("FAKE_NAME"); return e?[NSString stringWithUTF8String:e]:@"AMD Radeon RX 580"; }
static BOOL hookR(id s, SEL c, SEL a){ if(a==NSSelectorFromString(@"newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:resultColumns:interiorColumns:alpha:beta:")) return YES; return ((BOOL(*)(id,SEL,SEL))origR)(s,c,a); }
int main(){@autoreleasepool{
 id<MTLDevice> d=MTLCreateSystemDefaultDevice(); Class dc=[d class];
 SEL s=NSSelectorFromString(@"newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:resultColumns:interiorColumns:alpha:beta:");
 class_addMethod(dc,s,(IMP)newMM,"@@:ccQQQdd");
 Method rm=class_getInstanceMethod(dc,@selector(respondsToSelector:)); origR=method_getImplementation(rm); class_replaceMethod(dc,@selector(respondsToSelector:),(IMP)hookR,method_getTypeEncoding(rm));
 class_replaceMethod(dc,@selector(name),(IMP)fakeName,"@@:"); printf("name=%s\n",[[d name] UTF8String]);
 NSUInteger N=512; id<MTLBuffer> b=[d newBufferWithLength:N*N*4 options:0];
 MPSMatrixDescriptor*md=[MPSMatrixDescriptor matrixDescriptorWithRows:N columns:N rowBytes:N*4 dataType:MPSDataTypeFloat32];
 MPSMatrix*A=[[MPSMatrix alloc] initWithBuffer:b descriptor:md];
 MPSMatrixMultiplication*mm=[[MPSMatrixMultiplication alloc] initWithDevice:d resultRows:N resultColumns:N interiorColumns:N];
 id<MTLCommandQueue> q=[d newCommandQueue]; id<MTLCommandBuffer> cb=[q commandBuffer];
 @try{ [mm encodeToCommandBuffer:cb leftMatrix:A rightMatrix:A resultMatrix:A]; }@catch(NSException*e){printf("exception %s\n",e.reason.UTF8String);}
 [cb commit]; [cb waitUntilCompleted]; printf("done\n");
}}
