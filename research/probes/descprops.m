#import <Foundation/Foundation.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#import <objc/runtime.h>
int main(){@autoreleasepool{
 [MPSNDArray class];
 Class c=objc_getClass("MPSPluginNDArrayConvolutionDescriptor");
 unsigned n; objc_property_t*ps=class_copyPropertyList(c,&n);
 for(unsigned i=0;i<n;i++) printf("%s : %s\n",property_getName(ps[i]),property_getAttributes(ps[i]));
}}
