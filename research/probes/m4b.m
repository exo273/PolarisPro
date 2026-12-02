#import <Metal/Metal.h>
#import <objc/runtime.h>
#include <dlfcn.h>
static BOOL (*orig)(id,SEL,MTLGPUFamily);
static BOOL hook(id s,SEL c,MTLGPUFamily f){ if(f==MTLGPUFamilyMetal4||f==MTLGPUFamilyMetal3) return YES; return orig(s,c,f);}
static void who(id d,NSString*s){Method m=class_getInstanceMethod([d class],NSSelectorFromString(s));Dl_info i={0};if(m)dladdr((void*)method_getImplementation(m),&i);printf("  %-55s %s\n",[s UTF8String],m?strrchr(i.dli_fname,'/')+1:"(none)");}
int main(){@autoreleasepool{
 id<MTLDevice> d=MTLCreateSystemDefaultDevice();
 Method m=class_getInstanceMethod([d class],@selector(supportsFamily:)); orig=(void*)method_setImplementation(m,(IMP)hook);
 printf("metal4 %d metal3 %d\n",[d supportsFamily:MTLGPUFamilyMetal4],[d supportsFamily:MTLGPUFamilyMetal3]);
 for(NSString*s in @[@"newMTL4CommandQueue",@"newMTL4CommandQueueWithDescriptor:error:",@"newCommandAllocator",@"newCommandBuffer",@"newArgumentTableWithDescriptor:error:",@"newCompilerWithDescriptor:error:",@"newResidencySetWithDescriptor:error:",@"newTensorWithDescriptor:error:",@"newCounterHeapWithDescriptor:error:",@"newTextureViewPoolWithDescriptor:error:",@"newRenderPipelineStateWithDescriptor:error:"]) who(d,s);
 NSError*e=nil;
 id q=[d newMTL4CommandQueue]; printf("queue %s\n",q?class_getName([q class]):"nil");
 id a=[d newCommandAllocator]; printf("allocator %s\n",a?class_getName([a class]):"nil");
 id cb=[d newCommandBuffer]; printf("cmdbuf %s\n",cb?class_getName([cb class]):"nil");
 MTL4ArgumentTableDescriptor*ad=[MTL4ArgumentTableDescriptor new]; ad.maxBufferBindCount=4;
 id at=[d newArgumentTableWithDescriptor:ad error:&e]; printf("argtable %s %s\n",at?class_getName([at class]):"nil",e?[[e description] UTF8String]:"");
 e=nil; id c=[d newCompilerWithDescriptor:[MTL4CompilerDescriptor new] error:&e]; printf("compiler %s %s\n",c?class_getName([c class]):"nil",e?[[e description] UTF8String]:"");
}}
