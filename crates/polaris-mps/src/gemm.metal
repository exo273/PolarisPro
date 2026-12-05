// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// GEMM fp32 para AMD Polaris (gfx803). Tile de 128x128 por threadgroup,
// 256 hilos (16x16), 8x8 resultados por hilo, K en bloques de 8 a traves de LDS.
// Cuatro variantes segun transposicion de A y B.
//
// Rendimiento (RX 580):
// - Los parametros se copian a registros antes del bucle principal.
// - Los tiles completos usan un camino sin comprobaciones de borde; solo los
//   tiles del borde de la matriz pagan las comprobaciones.
// - Indices de 32 bits dentro de una matriz; el desplazamiento de 64 bits se
//   aplica una sola vez al puntero base.

#include <metal_stdlib>
using namespace metal;

struct Params {
    uint  M, N, K;
    uint  lda, ldb, ldc;             // en elementos
    ulong offA, offB, offC;          // en elementos
    ulong strideA, strideB, strideC; // entre matrices del lote, en elementos
    float alpha, beta;
};

#define TILE 128
#define KT   8
#define PAD  132

template <bool TA, bool TB, bool EDGE>
static inline void load_tiles(device const float* A, device const float* B,
                              threadgroup float (&As)[KT][PAD], threadgroup float (&Bs)[KT][PAD],
                              uint t, uint row0, uint col0, uint k0,
                              uint M, uint N, uint K, uint lda, uint ldb)
{
    for (uint i = t; i < TILE * KT; i += 256) {
        uint r, k;
        if (TA) { k = i / TILE; r = i % TILE; } else { r = i / KT; k = i % KT; }
        uint gr = row0 + r, gk = k0 + k;
        float v;
        if (EDGE) v = (gr < M && gk < K) ? (TA ? A[gk * lda + gr] : A[gr * lda + gk]) : 0.0f;
        else      v = TA ? A[gk * lda + gr] : A[gr * lda + gk];
        As[k][r] = v;

        uint c, kk;
        if (TB) { c = i / KT; kk = i % KT; } else { kk = i / TILE; c = i % TILE; }
        uint gc = col0 + c, gk2 = k0 + kk;
        float w;
        if (EDGE) w = (gc < N && gk2 < K) ? (TB ? B[gc * ldb + gk2] : B[gk2 * ldb + gc]) : 0.0f;
        else      w = TB ? B[gc * ldb + gk2] : B[gk2 * ldb + gc];
        Bs[kk][c] = w;
    }
}

template <bool TA, bool TB>
static inline void gemm(device const float* A, device const float* B, device float* C,
                        constant Params& p, uint3 tg, uint3 lt,
                        threadgroup float (&As)[KT][PAD], threadgroup float (&Bs)[KT][PAD])
{
    const uint M = p.M, N = p.N, K = p.K, lda = p.lda, ldb = p.ldb, ldc = p.ldc;
    const float alpha = p.alpha, beta = p.beta;
    const uint tx = lt.x, ty = lt.y, t = ty * 16 + tx;
    const uint row0 = tg.y * TILE, col0 = tg.x * TILE;
    A += p.offA + (ulong)tg.z * p.strideA;
    B += p.offB + (ulong)tg.z * p.strideB;
    C += p.offC + (ulong)tg.z * p.strideC;

    const bool edge_mn = (row0 + TILE > M) || (col0 + TILE > N);
    const uint k_full = edge_mn ? 0 : (K / KT) * KT;

    float acc[8][8];
    for (int i = 0; i < 8; i++) for (int j = 0; j < 8; j++) acc[i][j] = 0.0f;

    for (uint k0 = 0; k0 < K; k0 += KT) {
        if (k0 < k_full) load_tiles<TA, TB, false>(A, B, As, Bs, t, row0, col0, k0, M, N, K, lda, ldb);
        else             load_tiles<TA, TB, true >(A, B, As, Bs, t, row0, col0, k0, M, N, K, lda, ldb);
        threadgroup_barrier(mem_flags::mem_threadgroup);
        for (uint k = 0; k < KT; k++) {
            float a[8], b[8];
            for (int i = 0; i < 8; i++) { a[i] = As[k][ty + 16 * i]; b[i] = Bs[k][tx + 16 * i]; }
            for (int i = 0; i < 8; i++)
                for (int j = 0; j < 8; j++) acc[i][j] = fma(a[i], b[j], acc[i][j]);
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }

    for (int i = 0; i < 8; i++) {
        uint r = row0 + ty + 16 * i;
        if (r >= M) break;
        for (int j = 0; j < 8; j++) {
            uint c = col0 + tx + 16 * j;
            if (c >= N) continue;
            uint idx = r * ldc + c;
            float v = alpha * acc[i][j];
            if (beta != 0.0f) v = fma(beta, C[idx], v);
            C[idx] = v;
        }
    }
}

#define POLARIS_GEMM(NAME, TA, TB)                                   \
kernel void NAME(device const float* A [[buffer(0)]],                 \
                 device const float* B [[buffer(1)]],                 \
                 device float*       C [[buffer(2)]],                 \
                 constant Params&    p [[buffer(3)]],                 \
                 uint3 tg [[threadgroup_position_in_grid]],           \
                 uint3 lt [[thread_position_in_threadgroup]])         \
{                                                                     \
    threadgroup float As[KT][PAD];                                    \
    threadgroup float Bs[KT][PAD];                                    \
    gemm<TA, TB>(A, B, C, p, tg, lt, As, Bs);                         \
}

POLARIS_GEMM(polaris_sgemm_nn, false, false)
POLARIS_GEMM(polaris_sgemm_tn, true,  false)
POLARIS_GEMM(polaris_sgemm_nt, false, true)
POLARIS_GEMM(polaris_sgemm_tt, true,  true)
