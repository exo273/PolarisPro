#import <Metal/Metal.h>
#import <objc/runtime.h>
int main(){@autoreleasepool{
 id<MTLDevice> d=MTLCreateSystemDefaultDevice();
 printf("dev %s\n",[[d name] UTF8String]);
 long fams[]={1001,1002,1003,1004,1005,1006,1007,1008,1009,1010,2001,2002,3001,3002,3003,5001,5002,5003};
 for(int i=0;i<sizeof(fams)/sizeof(long);i++) printf("family %ld: %d\n",fams[i],[d supportsFamily:(MTLGPUFamily)fams[i]]);
 printf("MTL4CommandQueue sel: %d\n",[d respondsToSelector:NSSelectorFromString(@"newMTL4CommandQueue")]);
 printf("MTL4Compiler sel: %d\n",[d respondsToSelector:NSSelectorFromString(@"newCompilerWithDescriptor:error:")]);
 printf("class MTL4CommandQueueDescriptor: %p\n",NSClassFromString(@"MTL4CommandQueueDescriptor"));
 unsigned n; Method*m=class_copyMethodList([d class],&n); int c=0;
 for(unsigned i=0;i<n;i++){const char*s=sel_getName(method_getName(m[i])); if(strstr(s,"MTL4")||strstr(s,"Tensor")||strstr(s,"tensor")){printf("  %s\n",s);c++;}}
 printf("cls %s mtl4ish methods %d\n",class_getName([d class]),c);
 Class sc=class_getSuperclass([d class]); m=class_copyMethodList(sc,&n);
 for(unsigned i=0;i<n;i++){const char*s=sel_getName(method_getName(m[i])); if(strstr(s,"MTL4")||strstr(s,"newCompiler")||strstr(s,"ensor"))printf("  super %s: %s\n",class_getName(sc),s);}
}}
