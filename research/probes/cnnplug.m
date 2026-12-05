// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Sonda: qué entrega MPS a un plugin de MPSCNNConvolution.
//
// Firmas sacadas de los metadatos ObjC de AMDRadeonX6000MTLDriver (Navi, Tahoe):
//   -[GFX10_MtlDevice newCNNConvolutionWithDescriptor:convolutionData:]
//       @32@0:8@16^{MPSPluginCNNConvolutionData=IiI^v^f^f^^{MPSCNNBatchNormParamsForInference}}24
//   protocolo MPSExternalCNNConvolution (hereda MPSExternalCNNUnary):
//       encodeBatchToCommandBuffer:computeCommandEncoder:options:pluginOptions:
//         sourceTextures:sourceInfo:destinationTextures:destinationInfo:
//         predicationBuffer:predicationOffset:                                 -> Q
//       reloadWeightsAndBiases:                                                 v ^{data}
//       reloadWeightsAndBiasesWithCommandBuffer:encoder:weights:weightsDataType:biases:
//         predicationBuffer:predicationOffset:                                  v @@@I@@Q
//       exportWeightsAndBiasesWithCommandBuffer:... (misma firma)
//
// La sonda acepta la convolución, registra todo y devuelve "no manejado" (1) en el
// encode, así MPS usa su propio kernel y el resultado sigue siendo correcto.
//
// Medido en Tahoe 26.7.3 (variables: C K W KS S N OX OY EDGE FP32):
// - El objeto plugin debe heredar de MPSExternalCNNUnary (MPSNeuralNetwork): su
//   encodeWithFilter: traduce la llamada de MPS a encodeBatch...
// - MPS crea el plugin siempre, pero solo lo usa con MPS_ALLOW_ALL_PLUGINS=1. Se lee
//   tarde: un setenv antes del primer uso basta.
// - convolutionData: a = tipo de los pesos (MPSDataTypeFloat16 aunque la fuente dé
//   float32), weights en [K][kH][kW][C], bias float32.
// - sourceInfo: {canales, 1, offset, 0, edgeMode, formato (3 = f16, 4 = f32)}.
// - destinationInfo: {canales, 1, 0, clipRect (size.z = imágenes), formato}.
// - Una textura por imagen; texture2d_array con ceil(C/4) capas (2D si C <= 4).
//   clang -fobjc-arc -framework Metal -framework MetalPerformanceShaders cnnplug.m -o cnnplug
#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#import <objc/message.h>
#import <objc/runtime.h>

static int E(const char *k, int d) { const char *v = getenv(k); return v ? atoi(v) : d; }

typedef struct {
    uint32_t a;
    int32_t b;
    uint32_t c;
    void *weights;
    float *bias;
    float *f2;
    void **bn;
} PluginConvData;

typedef struct { int64_t x, y, z; } Q3;
typedef struct { uint64_t q0, q1; Q3 o1, o2; uint64_t q2, q3; } SrcInfo;
typedef struct { uint64_t x, y, z; } U3;
typedef struct { uint64_t q0, q1, q2; U3 origin, size; uint64_t q3; } DstInfo;

static void dumpProps(id obj) {
    for (Class c = [obj class]; c && c != [NSObject class]; c = class_getSuperclass(c)) {
        unsigned n;
        objc_property_t *ps = class_copyPropertyList(c, &n);
        for (unsigned i = 0; i < n; i++) {
            const char *name = property_getName(ps[i]);
            @try {
                printf("      %s.%s = %s\n", class_getName(c), name,
                       [[[obj valueForKey:@(name)] description] UTF8String]);
            } @catch (NSException *e) {
                printf("      %s.%s = (%s)\n", class_getName(c), name, property_getAttributes(ps[i]));
            }
        }
        free(ps);
    }
}

@interface ProbeConv : NSObject
@end
@implementation ProbeConv
- (NSUInteger)maxBatchSize { return 64; }
- (id)device { return MTLCreateSystemDefaultDevice(); }
- (NSUInteger)encodeBatchToCommandBuffer:(id)cb computeCommandEncoder:(id)enc options:(NSUInteger)opt
                           pluginOptions:(NSUInteger)popt sourceTextures:(id)src sourceInfo:(const SrcInfo *)si
                     destinationTextures:(id)dst destinationInfo:(const DstInfo *)di
                       predicationBuffer:(id)pb predicationOffset:(NSUInteger)po {
    printf("  encodeBatch: enc=%s options=%#lx pluginOptions=%#lx pred=%p\n", class_getName([enc class]),
           (unsigned long)opt, (unsigned long)popt, (__bridge void *)pb);
    id t0 = [src firstObject];
    printf("    src %s count=%lu tex %s %lux%lu array=%lu\n", class_getName([src class]), (unsigned long)[src count],
           class_getName([t0 class]), (unsigned long)[t0 width], (unsigned long)[t0 height], (unsigned long)[t0 arrayLength]);
    printf("    srcInfo q0=%llu q1=%llu o1=(%lld,%lld,%lld) o2=(%lld,%lld,%lld) q2=%llu q3=%llu\n", si->q0, si->q1,
           si->o1.x, si->o1.y, si->o1.z, si->o2.x, si->o2.y, si->o2.z, si->q2, si->q3);
    printf("    dst %s count=%lu\n", class_getName([dst class]), (unsigned long)[dst count]);
    printf("    dstInfo q0=%llu q1=%llu q2=%llu origin=(%llu,%llu,%llu) size=(%llu,%llu,%llu) q3=%llu\n", di->q0,
           di->q1, di->q2, di->origin.x, di->origin.y, di->origin.z, di->size.x, di->size.y, di->size.z, di->q3);
    return 1;
}
- (void)reloadWeightsAndBiases:(PluginConvData *)d { printf("  reloadWeightsAndBiases:\n"); }
- (BOOL)respondsToSelector:(SEL)s {
    BOOL r = [super respondsToSelector:s];
    printf("  plugin respondsToSelector? %s -> %d\n", sel_getName(s), r);
    return r;
}
- (NSMethodSignature *)methodSignatureForSelector:(SEL)s {
    return [super methodSignatureForSelector:s] ?: [NSMethodSignature signatureWithObjCTypes:"v@:"];
}
- (void)forwardInvocation:(NSInvocation *)inv { printf("  plugin call (sin implementar): %s\n", sel_getName(inv.selector)); }
@end

static id newConv(id self, SEL _cmd, id desc, PluginConvData *d) __attribute__((ns_returns_retained));
static id newConv(id self, SEL _cmd, id desc, PluginConvData *d) {
    printf("device <- newCNNConvolutionWithDescriptor:%s convolutionData:%p\n", class_getName([desc class]), d);
    dumpProps(desc);
    if (d) {
        float *w = d->weights;
        printf("    data a=%u b=%d c=%u weights=%p bias=%p f2=%p bn=%p\n", d->a, d->b, d->c, d->weights,
               d->bias, d->f2, d->bn);
        if (w) printf("    weights[0..3] = %g %g %g %g\n", w[0], w[1], w[2], w[3]);
        if (d->bias) printf("    bias[0..1] = %g %g\n", d->bias[0], d->bias[1]);
    }
    // El plugin debe heredar de MPSExternalCNNUnary (clase de MPSNeuralNetwork, no
    // pública): su encodeWithFilter: traduce la llamada de MPS a encodeBatch.
    static Class probe;
    static dispatch_once_t once;
    dispatch_once(&once, ^{
        probe = objc_allocateClassPair(objc_getClass("MPSExternalCNNUnary"), "ProbeCNNConv", 0);
        unsigned n;
        Method *ms = class_copyMethodList([ProbeConv class], &n);
        for (unsigned i = 0; i < n; i++) {
            if (method_getName(ms[i]) == @selector(device)) continue;  // la base ya lo tiene
            class_addMethod(probe, method_getName(ms[i]), method_getImplementation(ms[i]),
                            method_getTypeEncoding(ms[i]));
        }
        free(ms);
        objc_registerClassPair(probe);
    });
    return ((id (*)(id, SEL, id))objc_msgSend)([probe alloc], @selector(initWithDevice:), self);
}

@interface Weights : NSObject <MPSCNNConvolutionDataSource>
@end
@implementation Weights {
    float *_w, _b[1024];
}
- (instancetype)init {
    if ((self = [super init])) {
        int n = E("KS", 3) * E("KS", 3) * E("C", 4) * E("K", 8);
        _w = calloc(n, 4);
        for (int i = 0; i < n; i++) _w[i] = i + 1;  // 1, 2, 3...
        for (int i = 0; i < 1024; i++) _b[i] = 100 + i;
    }
    return self;
}
- (MPSDataType)dataType { return MPSDataTypeFloat32; }
- (MPSCNNConvolutionDescriptor *)descriptor {
    MPSCNNConvolutionDescriptor *d = [MPSCNNConvolutionDescriptor cnnConvolutionDescriptorWithKernelWidth:E("KS", 3)
        kernelHeight:E("KS", 3) inputFeatureChannels:E("C", 4) outputFeatureChannels:E("K", 8)];
    d.strideInPixelsX = E("S", 1);
    d.strideInPixelsY = E("S", 1);
    return d;
}
- (void *)weights { return _w; }
- (float *)biasTerms { return _b; }
- (BOOL)load { return YES; }
- (void)purge {}
- (NSString *)label { return @"w"; }
- (id)copyWithZone:(NSZone *)z { return self; }
@end

static IMP origResponds;
static BOOL respondsHook(id s, SEL c, SEL q) {
    if (q == @selector(newCNNConvolutionWithDescriptor:convolutionData:)) return YES;
    return ((BOOL (*)(id, SEL, SEL))origResponds)(s, c, q);
}

int main(void) {
    setvbuf(stdout, NULL, _IONBF, 0);
    @autoreleasepool {
        id<MTLDevice> dev = MTLCreateSystemDefaultDevice();
        Class dc = [dev class];
        class_addMethod(dc, @selector(newCNNConvolutionWithDescriptor:convolutionData:), (IMP)newConv, "@32@0:8@16^v24");
        Method rm = class_getInstanceMethod(dc, @selector(respondsToSelector:));
        origResponds = method_getImplementation(rm);
        class_replaceMethod(dc, @selector(respondsToSelector:), (IMP)respondsHook, method_getTypeEncoding(rm));

        MPSCNNConvolution *conv = [[MPSCNNConvolution alloc] initWithDevice:dev weights:[Weights new]];
        int W = E("W", 32), C = E("C", 4), K = E("K", 8), S = E("S", 1), N = E("N", 1);
        MPSImageFeatureChannelFormat fmt = E("FP32", 0) ? MPSImageFeatureChannelFormatFloat32 : MPSImageFeatureChannelFormatFloat16;
        conv.offset = (MPSOffset){E("OX", 1), E("OY", 1), 0};
        conv.edgeMode = E("EDGE", 0);
        MPSImageDescriptor *in = [MPSImageDescriptor imageDescriptorWithChannelFormat:fmt width:W height:W featureChannels:C];
        in.numberOfImages = N;
        MPSImageDescriptor *out = [MPSImageDescriptor imageDescriptorWithChannelFormat:fmt width:W / S height:W / S featureChannels:K];
        out.numberOfImages = N;
        MPSImage *src = [[MPSImage alloc] initWithDevice:dev imageDescriptor:in];
        void *zeros = calloc((size_t)4 * C * W * W, 1);
        for (int i = 0; i < N; i++) [src writeBytes:zeros dataLayout:MPSDataLayoutFeatureChannelsxHeightxWidth imageIndex:i];
        free(zeros);
        printf("caso C=%d K=%d %dx%d k=%d s=%d N=%d fp32=%d offset=(%ld,%ld) edge=%lu\n", C, K, W, W, E("KS", 3), S, N,
               E("FP32", 0), (long)conv.offset.x, (long)conv.offset.y, (unsigned long)conv.edgeMode);
        id<MTLCommandQueue> q = [dev newCommandQueue];
        id<MTLCommandBuffer> cb = [q commandBuffer];
        [conv encodeToCommandBuffer:cb sourceImage:src destinationImage:[[MPSImage alloc] initWithDevice:dev imageDescriptor:out]];
        [cb commit];
        [cb waitUntilCompleted];
        printf("fin: %s\n", cb.error ? cb.error.description.UTF8String : "sin error");
    }
}
