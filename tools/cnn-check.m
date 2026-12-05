// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Compara MPSCNNConvolution con y sin el plugin de PolarisPro, y mide tiempos de GPU.
//
//   POLARIS_MPS_LOG=1 DYLD_INSERT_LIBRARIES=target/release/libpolaris_mps.dylib target/cnn-check
//
// La misma app crea dos convoluciones con los mismos pesos: una con POLARIS_MPS_CNN=0
// (kernel de Apple, referencia) y otra con POLARIS_MPS_CNN=1 (plugin). Sale con 1 si
// algún caso difiere más que la tolerancia de float16.
#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>

@interface RandomWeights : NSObject <MPSCNNConvolutionDataSource>
- (instancetype)initWithK:(int)k c:(int)c kw:(int)kw kh:(int)kh stride:(int)s dilation:(int)d relu:(BOOL)relu;
@end

@implementation RandomWeights {
    int _k, _c, _kw, _kh, _s, _d;
    BOOL _relu;
    float *_w, *_b;
}
- (instancetype)initWithK:(int)k c:(int)c kw:(int)kw kh:(int)kh stride:(int)s dilation:(int)d relu:(BOOL)relu {
    if ((self = [super init])) {
        _k = k; _c = c; _kw = kw; _kh = kh; _s = s; _d = d; _relu = relu;
        size_t n = (size_t)k * c * kw * kh;
        _w = malloc(n * 4);
        _b = malloc(k * 4);
        float scale = 1.0f / sqrtf((float)(c * kw * kh));
        for (size_t i = 0; i < n; i++) _w[i] = ((float)arc4random_uniform(2001) / 1000.0f - 1.0f) * scale;
        for (int i = 0; i < k; i++) _b[i] = (float)arc4random_uniform(201) / 1000.0f - 0.1f;
    }
    return self;
}
- (MPSDataType)dataType { return MPSDataTypeFloat32; }
- (MPSCNNConvolutionDescriptor *)descriptor {
    MPSCNNConvolutionDescriptor *d = [MPSCNNConvolutionDescriptor cnnConvolutionDescriptorWithKernelWidth:_kw
        kernelHeight:_kh inputFeatureChannels:_c outputFeatureChannels:_k];
    d.strideInPixelsX = d.strideInPixelsY = _s;
    d.dilationRateX = d.dilationRateY = _d;
    if (_relu) d.fusedNeuronDescriptor = [MPSNNNeuronDescriptor cnnNeuronDescriptorWithType:MPSCNNNeuronTypeReLU a:0];
    return d;
}
- (void *)weights { return _w; }
- (float *)biasTerms { return _b; }
- (BOOL)load { return YES; }
- (void)purge {}
- (NSString *)label { return @"cnn-check"; }
- (id)copyWithZone:(NSZone *)z { return self; }
@end

typedef struct {
    int c, k, w, kw, stride, dilation, images, offset, edge;
    BOOL relu, fp32;
} Case;

static double gpuMs(id<MTLCommandQueue> q, MPSCNNConvolution *conv, NSArray<MPSImage *> *src,
                    NSArray<MPSImage *> *dst, int reps) {
    id<MTLCommandBuffer> cb = [q commandBuffer];
    for (int i = 0; i < reps; i++) [conv encodeBatchToCommandBuffer:cb sourceImages:src destinationImages:dst];
    [cb commit];
    [cb waitUntilCompleted];
    return (cb.GPUEndTime - cb.GPUStartTime) * 1000.0 / reps;
}

static int run(id<MTLDevice> dev, id<MTLCommandQueue> q, Case t) {
    MPSImageFeatureChannelFormat fmt =
        t.fp32 ? MPSImageFeatureChannelFormatFloat32 : MPSImageFeatureChannelFormatFloat16;
    int ow = (t.w + t.stride - 1) / t.stride;
    MPSImageDescriptor *in = [MPSImageDescriptor imageDescriptorWithChannelFormat:fmt width:t.w height:t.w featureChannels:t.c];
    MPSImageDescriptor *out = [MPSImageDescriptor imageDescriptorWithChannelFormat:fmt width:ow height:ow featureChannels:t.k];
    NSMutableArray *src = [NSMutableArray array], *ref = [NSMutableArray array], *got = [NSMutableArray array];
    size_t nin = (size_t)t.c * t.w * t.w, nout = (size_t)t.k * ow * ow;
    float *buf = malloc(nin * 4);
    for (int i = 0; i < t.images; i++) {
        MPSImage *s = [[MPSImage alloc] initWithDevice:dev imageDescriptor:in];
        for (size_t j = 0; j < nin; j++) buf[j] = (float)arc4random_uniform(2001) / 1000.0f - 1.0f;
        if (t.fp32) {
            [s writeBytes:buf dataLayout:MPSDataLayoutFeatureChannelsxHeightxWidth imageIndex:0];
        } else {
            __fp16 *h = malloc(nin * 2);
            for (size_t j = 0; j < nin; j++) h[j] = (__fp16)buf[j];
            [s writeBytes:h dataLayout:MPSDataLayoutFeatureChannelsxHeightxWidth imageIndex:0];
            free(h);
        }
        [src addObject:s];
        [ref addObject:[[MPSImage alloc] initWithDevice:dev imageDescriptor:out]];
        [got addObject:[[MPSImage alloc] initWithDevice:dev imageDescriptor:out]];
    }
    free(buf);
    RandomWeights *w = [[RandomWeights alloc] initWithK:t.k c:t.c kw:t.kw kh:t.kw stride:t.stride
                                               dilation:t.dilation relu:t.relu];
    setenv("POLARIS_MPS_CNN", "0", 1);
    MPSCNNConvolution *apple = [[MPSCNNConvolution alloc] initWithDevice:dev weights:w];
    setenv("POLARIS_MPS_CNN", "1", 1);
    MPSCNNConvolution *ours = [[MPSCNNConvolution alloc] initWithDevice:dev weights:w];
    for (MPSCNNConvolution *cv in @[apple, ours]) {
        cv.offset = (MPSOffset){t.offset, t.offset, 0};
        cv.edgeMode = t.edge;
    }
    double ta = gpuMs(q, apple, src, ref, 1), to = gpuMs(q, ours, src, got, 1);  // calentamiento
    ta = gpuMs(q, apple, src, ref, 10);
    to = gpuMs(q, ours, src, got, 10);
    // Las texturas de MPSImage son "managed": hay que copiarlas a la CPU antes de leer.
    id<MTLCommandBuffer> sync = [q commandBuffer];
    for (int i = 0; i < t.images; i++) {
        [ref[i] synchronizeOnCommandBuffer:sync];
        [got[i] synchronizeOnCommandBuffer:sync];
    }
    [sync commit];
    [sync waitUntilCompleted];

    float *a = malloc(nout * 4), *b = malloc(nout * 4);
    __fp16 *ha = malloc(nout * 2), *hb = malloc(nout * 2);
    double maxErr = 0, maxRef = 0;
    for (int i = 0; i < t.images; i++) {
        if (t.fp32) {
            [ref[i] readBytes:a dataLayout:MPSDataLayoutFeatureChannelsxHeightxWidth imageIndex:0];
            [got[i] readBytes:b dataLayout:MPSDataLayoutFeatureChannelsxHeightxWidth imageIndex:0];
        } else {
            [ref[i] readBytes:ha dataLayout:MPSDataLayoutFeatureChannelsxHeightxWidth imageIndex:0];
            [got[i] readBytes:hb dataLayout:MPSDataLayoutFeatureChannelsxHeightxWidth imageIndex:0];
            for (size_t j = 0; j < nout; j++) { a[j] = ha[j]; b[j] = hb[j]; }
        }
        for (size_t j = 0; j < nout; j++) {
            maxErr = fmax(maxErr, fabs((double)a[j] - b[j]));
            maxRef = fmax(maxRef, fabs((double)a[j]));
        }
    }
    free(a); free(b); free(ha); free(hb);
    // float16 tiene ~11 bits de mantisa; los dos kernels suman en distinto orden.
    double tol = t.fp32 ? 1e-4 * fmax(1, maxRef) : 4e-3 * fmax(1, maxRef);
    BOOL ok = maxErr <= tol;
    printf("[%s] C=%-3d K=%-3d %3dx%-3d %dx%d s=%d d=%d N=%d off=%d edge=%d relu=%d %s  "
           "max=%.2f err=%.2e  Apple %.3f ms  PolarisPro %.3f ms\n",
           ok ? " OK " : "FALLA", t.c, t.k, t.w, t.w, t.kw, t.kw, t.stride, t.dilation, t.images, t.offset,
           t.edge, t.relu, t.fp32 ? "f32" : "f16", maxRef, maxErr, ta, to);
    return ok ? 0 : 1;
}

int main(void) {
    setvbuf(stdout, NULL, _IONBF, 0);
    setenv("MPS_ALLOW_ALL_PLUGINS", "1", 1);
    @autoreleasepool {
        id<MTLDevice> dev = MTLCreateSystemDefaultDevice();
        id<MTLCommandQueue> q = [dev newCommandQueue];
        Case cases[] = {
            {.c = 8, .k = 8, .w = 16, .kw = 3, .stride = 1, .dilation = 1, .images = 1},
            {.c = 8, .k = 10, .w = 17, .kw = 3, .stride = 1, .dilation = 1, .images = 1},
            {.c = 8, .k = 8, .w = 16, .kw = 3, .stride = 1, .dilation = 1, .images = 3},
            {.c = 8, .k = 8, .w = 16, .kw = 3, .stride = 1, .dilation = 1, .images = 1, .offset = 1},
            {.c = 8, .k = 8, .w = 16, .kw = 3, .stride = 1, .dilation = 1, .images = 1, .edge = 1},
            {.c = 16, .k = 32, .w = 32, .kw = 3, .stride = 2, .dilation = 1, .images = 1},
            {.c = 16, .k = 16, .w = 32, .kw = 3, .stride = 1, .dilation = 2, .images = 1},
            {.c = 16, .k = 16, .w = 32, .kw = 5, .stride = 1, .dilation = 1, .images = 1},
            {.c = 64, .k = 128, .w = 28, .kw = 1, .stride = 1, .dilation = 1, .images = 1},
            {.c = 16, .k = 16, .w = 32, .kw = 3, .stride = 1, .dilation = 1, .images = 1, .relu = YES},
            {.c = 12, .k = 8, .w = 16, .kw = 3, .stride = 1, .dilation = 1, .images = 1, .fp32 = YES},
            // 4 canales o menos: el plugin se rechaza al crear y MPS hace la convolución.
            {.c = 3, .k = 16, .w = 32, .kw = 3, .stride = 1, .dilation = 1, .images = 1},
            {.c = 16, .k = 4, .w = 32, .kw = 3, .stride = 1, .dilation = 1, .images = 1},
            {.c = 64, .k = 64, .w = 56, .kw = 3, .stride = 1, .dilation = 1, .images = 1},
            {.c = 128, .k = 128, .w = 28, .kw = 3, .stride = 1, .dilation = 1, .images = 4},
            // Donde se usa el Winograd: 3x3, stride 1, C y K >= 128, K*C <= 65536.
            {.c = 128, .k = 128, .w = 112, .kw = 3, .stride = 1, .dilation = 1, .images = 1},
            {.c = 256, .k = 256, .w = 56, .kw = 3, .stride = 1, .dilation = 1, .images = 1},
            {.c = 128, .k = 256, .w = 27, .kw = 3, .stride = 1, .dilation = 1, .images = 2, .relu = YES},
            {.c = 128, .k = 128, .w = 28, .kw = 3, .stride = 1, .dilation = 1, .images = 1, .offset = 1},
            {.c = 128, .k = 128, .w = 28, .kw = 3, .stride = 1, .dilation = 1, .images = 1, .offset = -1},
            {.c = 160, .k = 136, .w = 30, .kw = 3, .stride = 1, .dilation = 1, .images = 1, .fp32 = YES},
        };
        int fails = 0;
        for (size_t i = 0; i < sizeof cases / sizeof cases[0]; i++) fails += run(dev, q, cases[i]);
        printf("\n%d caso(s) fallaron\n", fails);
        return fails ? 1 : 0;
    }
}
