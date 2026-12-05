// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Verifica MPSMatrixMultiplication contra un GEMM de referencia en CPU (double).
// Uso: DYLD_INSERT_LIBRARIES=target/release/libpolaris_mps.dylib ./mps-check
#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#include <stdlib.h>
#include <math.h>

static int run_case(id<MTLDevice> d, id<MTLCommandQueue> q, BOOL tA, BOOL tB, NSUInteger M, NSUInteger N, NSUInteger K,
                    NSUInteger batch, double alpha, double beta, NSUInteger pad, NSUInteger offA) {
  NSUInteger ar = tA ? K : M, ac = tA ? M : K, br = tB ? N : K, bc = tB ? K : N;
  NSUInteger lda = ac + pad, ldb = bc + pad, ldc = N + pad;
  NSUInteger mbA = lda * ar, mbB = ldb * br, mbC = ldc * M;
  id<MTLBuffer> A = [d newBufferWithLength:(offA + mbA * batch) * 4 options:MTLResourceStorageModeManaged];
  id<MTLBuffer> B = [d newBufferWithLength:mbB * batch * 4 options:MTLResourceStorageModeManaged];
  id<MTLBuffer> C = [d newBufferWithLength:mbC * batch * 4 options:MTLResourceStorageModeManaged];
  float *pa = A.contents, *pb = B.contents, *pc = C.contents;
  srand48(M * 31 + N * 7 + K);
  for (NSUInteger i = 0; i < offA + mbA * batch; i++) pa[i] = (float)(drand48() - 0.5);
  for (NSUInteger i = 0; i < mbB * batch; i++) pb[i] = (float)(drand48() - 0.5);
  for (NSUInteger i = 0; i < mbC * batch; i++) pc[i] = (float)(drand48() - 0.5);
  float *c0 = malloc(mbC * batch * 4); memcpy(c0, pc, mbC * batch * 4);
  [A didModifyRange:NSMakeRange(0, A.length)]; [B didModifyRange:NSMakeRange(0, B.length)]; [C didModifyRange:NSMakeRange(0, C.length)];
  MPSMatrixDescriptor *da = [MPSMatrixDescriptor matrixDescriptorWithRows:ar columns:ac matrices:batch rowBytes:lda*4 matrixBytes:mbA*4 dataType:MPSDataTypeFloat32];
  MPSMatrixDescriptor *db = [MPSMatrixDescriptor matrixDescriptorWithRows:br columns:bc matrices:batch rowBytes:ldb*4 matrixBytes:mbB*4 dataType:MPSDataTypeFloat32];
  MPSMatrixDescriptor *dc = [MPSMatrixDescriptor matrixDescriptorWithRows:M columns:N matrices:batch rowBytes:ldc*4 matrixBytes:mbC*4 dataType:MPSDataTypeFloat32];
  MPSMatrix *mA = [[MPSMatrix alloc] initWithBuffer:A offset:offA*4 descriptor:da];
  MPSMatrix *mB = [[MPSMatrix alloc] initWithBuffer:B descriptor:db];
  MPSMatrix *mC = [[MPSMatrix alloc] initWithBuffer:C descriptor:dc];
  MPSMatrixMultiplication *mm = [[MPSMatrixMultiplication alloc] initWithDevice:d transposeLeft:tA transposeRight:tB
                                   resultRows:M resultColumns:N interiorColumns:K alpha:alpha beta:beta];
  id<MTLCommandBuffer> cb = [q commandBuffer];
  [mm encodeToCommandBuffer:cb leftMatrix:mA rightMatrix:mB resultMatrix:mC];
  id<MTLBlitCommandEncoder> bl = [cb blitCommandEncoder]; [bl synchronizeResource:C]; [bl endEncoding];
  [cb commit]; [cb waitUntilCompleted];
  double maxerr = 0;
  for (NSUInteger b = 0; b < batch; b++)
    for (NSUInteger i = 0; i < M; i += (M > 600 ? 7 : 1))
      for (NSUInteger j = 0; j < N; j += (N > 600 ? 5 : 1)) {
        double s = 0;
        for (NSUInteger k = 0; k < K; k++) {
          double av = tA ? pa[offA + b*mbA + k*lda + i] : pa[offA + b*mbA + i*lda + k];
          double bv = tB ? pb[b*mbB + j*ldb + k] : pb[b*mbB + k*ldb + j];
          s += av * bv;
        }
        double ref = alpha * s + beta * c0[b*mbC + i*ldc + j];
        double e = fabs(ref - pc[b*mbC + i*ldc + j]) / (1.0 + fabs(ref));
        if (e > maxerr) maxerr = e;
      }
  // el relleno de C no se debe tocar
  int padok = 1;
  for (NSUInteger b = 0; b < batch && pad; b++) for (NSUInteger i = 0; i < M; i++) for (NSUInteger j = N; j < ldc; j++)
    if (pc[b*mbC + i*ldc + j] != c0[b*mbC + i*ldc + j]) padok = 0;
  free(c0);
  int ok = maxerr < 1e-4 && padok;
  printf("%s tA=%d tB=%d M=%4lu N=%4lu K=%4lu lote=%lu alpha=%.1f beta=%.1f pad=%lu offA=%lu  err=%.2e relleno=%s\n",
         ok ? "OK  " : "FAIL", tA, tB, M, N, K, batch, alpha, beta, pad, offA, maxerr, padok ? "intacto" : "PISADO");
  return ok;
}

int main(void) { @autoreleasepool {
  id<MTLDevice> d = MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q = [d newCommandQueue];
  printf("dispositivo: %s  plugin MPS: %s\n", d.name.UTF8String,
    [d respondsToSelector:NSSelectorFromString(@"newMatrixMultiplicationWithTransposeLeft:transposeRight:resultRows:resultColumns:interiorColumns:alpha:beta:")] ? "si" : "no");
  int fails = 0;
  for (int t = 0; t < 4; t++) {
    fails += !run_case(d, q, t & 1, t >> 1, 512, 384, 256, 1, 1.0, 0.0, 0, 0);
    fails += !run_case(d, q, t & 1, t >> 1, 300, 517, 131, 2, 2.0, 0.5, 13, 16);
  }
  fails += !run_case(d, q, NO, NO, 1024, 1024, 1024, 1, 1.0, 1.0, 0, 0);
  fails += !run_case(d, q, NO, NO, 64, 64, 64, 1, 1.0, 0.0, 0, 0);
  fails += !run_case(d, q, NO, YES, 777, 1025, 999, 3, -1.5, 0.25, 3, 5);
  printf(fails ? "%d casos FALLARON\n" : "todos los casos OK\n", fails);
  return fails != 0;
}}
