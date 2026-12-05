// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Winograd F(2x2, 3x3) fp32 para AMD Polaris (gfx803).
//
// Tres etapas alrededor de un GEMM por lotes (polaris_sgemm_nn, 16 matrices):
//   1. filtro:  U[e][k][c] = (G g G^T)[e]        e = 0..15 (tile 4x4)
//   2. entrada: V[e][c][t] = (B^T d B)[e]        t = tesela 2x2 de salida (todo el lote)
//   3. GEMM:    M[e] = U[e] (KxC) * V[e] (CxT)
//   4. salida:  Y = A^T M A                       2x2 pixeles por tesela
//
//   G   = [1 0 0; .5 .5 .5; .5 -.5 .5; 0 0 1]
//   B^T = [1 0 -1 0; 0 1 1 0; 0 -1 1 0; 0 1 0 -1]
//   A^T = [1 1 1 0; 0 1 -1 -1]
//
// Todas las escrituras van con t (o c) como indice mas rapido para que sean contiguas.

#include <metal_stdlib>
using namespace metal;

struct WinoParams {
    uint  C, H, W;           // entrada
    uint  K, P, Q;           // salida
    int   pt, pl;            // padding superior e izquierdo
    uint  tilesW;            // teselas por fila = ceil(Q/2)
    uint  tilesPerImg;       // ceil(P/2) * ceil(Q/2)
    uint  T;                 // N * tilesPerImg
    uint  ldv;               // paso entre filas c de V y M (>= T, multiplo de 4 para float4)
    ulong offX, offW, offY;  // en elementos
    ulong strideX, strideY;  // entre imagenes, en elementos
    ulong planeU, planeV, planeM; // paso entre los 16 planos de U, V y M, en elementos
};

kernel void polaris_wino_filter(device const float* Wt [[buffer(0)]],
                                device float*       U  [[buffer(1)]],
                                constant WinoParams& wp [[buffer(2)]],
                                uint2 gid [[thread_position_in_grid]])
{
    const uint c = gid.x, k = gid.y;
    if (c >= wp.C || k >= wp.K) return;
    device const float* g = Wt + wp.offW + ((ulong)k * wp.C + c) * 9;

    float t[4][3];
    for (uint j = 0; j < 3; j++) {
        float g0 = g[j], g1 = g[3 + j], g2 = g[6 + j];
        t[0][j] = g0;
        t[1][j] = 0.5f * (g0 + g1 + g2);
        t[2][j] = 0.5f * (g0 - g1 + g2);
        t[3][j] = g2;
    }
    const ulong plane = wp.planeU;
    device float* u = U + (ulong)k * wp.C + c;
    for (uint i = 0; i < 4; i++) {
        float a = t[i][0], b = t[i][1], d = t[i][2];
        u[(i * 4 + 0) * plane] = a;
        u[(i * 4 + 1) * plane] = 0.5f * (a + b + d);
        u[(i * 4 + 2) * plane] = 0.5f * (a - b + d);
        u[(i * 4 + 3) * plane] = d;
    }
}

kernel void polaris_wino_input(device const float* X [[buffer(0)]],
                               device float*       V [[buffer(1)]],
                               constant WinoParams& wp [[buffer(2)]],
                               uint2 gid [[thread_position_in_grid]])
{
    const uint t = gid.x, c = gid.y;
    if (t >= wp.T || c >= wp.C) return;
    const uint H = wp.H, W = wp.W;
    const uint n = t / wp.tilesPerImg, tt = t - n * wp.tilesPerImg;
    const uint ty = tt / wp.tilesW, tx = tt - ty * wp.tilesW;
    const int h0 = int(2 * ty) - wp.pt, w0 = int(2 * tx) - wp.pl;
    device const float* xc = X + wp.offX + (ulong)n * wp.strideX + (ulong)c * H * W;

    float d[4][4];
    for (uint i = 0; i < 4; i++) {
        int h = h0 + int(i);
        bool hok = h >= 0 && uint(h) < H;
        for (uint j = 0; j < 4; j++) {
            int w = w0 + int(j);
            d[i][j] = (hok && w >= 0 && uint(w) < W) ? xc[uint(h) * W + uint(w)] : 0.0f;
        }
    }
    float b[4][4];
    for (uint j = 0; j < 4; j++) {
        b[0][j] = d[0][j] - d[2][j];
        b[1][j] = d[1][j] + d[2][j];
        b[2][j] = d[2][j] - d[1][j];
        b[3][j] = d[1][j] - d[3][j];
    }
    const ulong plane = wp.planeV;
    device float* v = V + c * wp.ldv + t;
    for (uint i = 0; i < 4; i++) {
        v[(i * 4 + 0) * plane] = b[i][0] - b[i][2];
        v[(i * 4 + 1) * plane] = b[i][1] + b[i][2];
        v[(i * 4 + 2) * plane] = b[i][2] - b[i][1];
        v[(i * 4 + 3) * plane] = b[i][1] - b[i][3];
    }
}

// Variante float4: cada hilo transforma 4 teselas consecutivas (t..t+3) del mismo canal
// y escribe cada uno de los 16 planos con un solo float4. Si las 4 teselas estan en la
// misma fila de teselas, la ventana 4x10 se lee una vez; si no (borde de fila o de
// imagen), cada tesela se lee por separado.
static inline void wino_bt(thread const float (&d)[4][4], thread float (&o)[16])
{
    float b[4][4];
    for (uint j = 0; j < 4; j++) {
        b[0][j] = d[0][j] - d[2][j];
        b[1][j] = d[1][j] + d[2][j];
        b[2][j] = d[2][j] - d[1][j];
        b[3][j] = d[1][j] - d[3][j];
    }
    for (uint i = 0; i < 4; i++) {
        o[i * 4 + 0] = b[i][0] - b[i][2];
        o[i * 4 + 1] = b[i][1] + b[i][2];
        o[i * 4 + 2] = b[i][2] - b[i][1];
        o[i * 4 + 3] = b[i][1] - b[i][3];
    }
}

kernel void polaris_wino_input4(device const float* X [[buffer(0)]],
                                device float*       V [[buffer(1)]],
                                constant WinoParams& wp [[buffer(2)]],
                                uint2 gid [[thread_position_in_grid]])
{
    const uint t0 = gid.x * 4, c = gid.y;
    if (t0 >= wp.T || c >= wp.C) return;
    const uint H = wp.H, W = wp.W, tw = wp.tilesW;
    const uint n = t0 / wp.tilesPerImg, tt = t0 - n * wp.tilesPerImg;
    const uint ty = tt / tw, tx = tt - ty * tw;
    device const float* xc = X + wp.offX + (ulong)n * wp.strideX + (ulong)c * H * W;
    float o[4][16];
    if (tx + 3 < tw && t0 + 3 < wp.T) {
        const int h0 = int(2 * ty) - wp.pt, w0 = int(2 * tx) - wp.pl;
        float row[4][10];
        for (uint i = 0; i < 4; i++) {
            int h = h0 + int(i);
            bool hok = h >= 0 && uint(h) < H;
            for (uint j = 0; j < 10; j++) {
                int w = w0 + int(j);
                row[i][j] = (hok && w >= 0 && uint(w) < W) ? xc[uint(h) * W + uint(w)] : 0.0f;
            }
        }
        for (uint u = 0; u < 4; u++) {
            float d[4][4];
            for (uint i = 0; i < 4; i++) for (uint j = 0; j < 4; j++) d[i][j] = row[i][2 * u + j];
            wino_bt(d, o[u]);
        }
    } else {
        for (uint u = 0; u < 4; u++) {
            uint t = t0 + u;
            if (t >= wp.T) { for (uint e = 0; e < 16; e++) o[u][e] = 0.0f; continue; }
            uint nn = t / wp.tilesPerImg, r = t - nn * wp.tilesPerImg;
            uint y = r / tw, x = r - y * tw;
            device const float* xn = X + wp.offX + (ulong)nn * wp.strideX + (ulong)c * H * W;
            int h0 = int(2 * y) - wp.pt, w0 = int(2 * x) - wp.pl;
            float d[4][4];
            for (uint i = 0; i < 4; i++) {
                int h = h0 + int(i);
                bool hok = h >= 0 && uint(h) < H;
                for (uint j = 0; j < 4; j++) {
                    int w = w0 + int(j);
                    d[i][j] = (hok && w >= 0 && uint(w) < W) ? xn[uint(h) * W + uint(w)] : 0.0f;
                }
            }
            wino_bt(d, o[u]);
        }
    }
    const ulong plane = wp.planeV;
    device float4* v = (device float4*)(V + c * wp.ldv + t0);
    for (uint e = 0; e < 16; e++)
        *(device float4*)((device float*)v + e * plane) = float4(o[0][e], o[1][e], o[2][e], o[3][e]);
}

// Referencia de ancho de banda: solo escribe ceros en V con float4 (mismo tamano).
kernel void polaris_wino_writebw(device float4* V [[buffer(1)]],
                                 constant WinoParams& wp [[buffer(2)]],
                                 uint2 gid [[thread_position_in_grid]])
{
    const uint t0 = gid.x * 4, c = gid.y;
    if (t0 >= wp.T || c >= wp.C) return;
    for (uint e = 0; e < 16; e++)
        *(device float4*)((device float*)V + e * wp.planeV + c * wp.ldv + t0) = float4(0.0f);
}

kernel void polaris_wino_output(device const float* Mm [[buffer(0)]],
                                device float*       Y  [[buffer(1)]],
                                constant WinoParams& wp [[buffer(2)]],
                                uint2 gid [[thread_position_in_grid]])
{
    const uint t = gid.x, k = gid.y;
    if (t >= wp.T || k >= wp.K) return;
    const ulong plane = wp.planeM;
    device const float* mp = Mm + k * wp.ldv + t;
    float m[4][4];
    for (uint e = 0; e < 16; e++) m[e / 4][e % 4] = mp[e * plane];

    float a0[4], a1[4];
    for (uint j = 0; j < 4; j++) {
        a0[j] = m[0][j] + m[1][j] + m[2][j];
        a1[j] = m[1][j] - m[2][j] - m[3][j];
    }
    float y00 = a0[0] + a0[1] + a0[2], y01 = a0[1] - a0[2] - a0[3];
    float y10 = a1[0] + a1[1] + a1[2], y11 = a1[1] - a1[2] - a1[3];

    const uint P = wp.P, Q = wp.Q;
    const uint n = t / wp.tilesPerImg, tt = t - n * wp.tilesPerImg;
    const uint ty = tt / wp.tilesW, tx = tt - ty * wp.tilesW;
    const uint p = 2 * ty, q = 2 * tx;
    device float* y = Y + wp.offY + (ulong)n * wp.strideY + (ulong)k * P * Q;
    y[p * Q + q] = y00;
    if (q + 1 < Q) y[p * Q + q + 1] = y01;
    if (p + 1 < P) {
        y[(p + 1) * Q + q] = y10;
        if (q + 1 < Q) y[(p + 1) * Q + q + 1] = y11;
    }
}

// GEMM por lotes para la etapa 3: M[e] (KxT) = U[e] (KxC) * V[e] (CxT), e = tg.z.
// Tile TM (canales de salida) x TN (teselas), 256 hilos (16x16), (TM/16)x(TN/16)
// resultados por hilo. El bloque siguiente de C se precarga en registros mientras se
// calcula el actual. Las formas de Winograd tienen K o T chicos (64, 196...), por eso
// hay varias variantes de tile y el host elige segun la forma.
#define WKT 8

template <uint TM, uint TN>
static inline void wino_gemm(device const float* U, device const float* V, device float* Mo,
                             constant WinoParams& wp, uint3 tg, uint3 lt,
                             threadgroup float (&As)[WKT][TM + 4],
                             threadgroup float (&Bs)[WKT][TN + 4])
{
    constexpr uint RM = TM / 16, RN = TN / 16;
    constexpr uint AL = TM * WKT / 256;     // elementos de U por hilo
    constexpr uint BL = TN * WKT / 256;     // elementos de V por hilo
    constexpr uint BSTEP = 256 / TN;        // filas de V entre cargas de un hilo
    const uint K = wp.K, C = wp.C, T = wp.T;
    const uint tx = lt.x, ty = lt.y, t = ty * 16 + tx;
    const uint k0 = tg.y * TM, t0 = tg.x * TN;
    U  += (ulong)tg.z * wp.planeU;
    V  += (ulong)tg.z * wp.planeV;
    Mo += (ulong)tg.z * wp.planeM;

    const uint a_k = t / (WKT / AL), a_c = (t % (WKT / AL)) * AL;
    const bool a_ok = k0 + a_k < K;
    device const float* urow = U + (ulong)(a_ok ? k0 + a_k : 0) * C;
    const uint b_t = t % TN, b_c = t / TN;
    const bool b_ok = t0 + b_t < T;
    device const float* vcol = V + (b_ok ? t0 + b_t : 0);
    const uint ldv = wp.ldv;

    float acc[RM][RN];
    for (uint i = 0; i < RM; i++) for (uint j = 0; j < RN; j++) acc[i][j] = 0.0f;
    float av[AL], bv[BL];
    auto fetch = [&](uint c0) {
        for (uint j = 0; j < AL; j++) {
            uint c = c0 + a_c + j;
            av[j] = (a_ok && c < C) ? urow[c] : 0.0f;
        }
        for (uint j = 0; j < BL; j++) {
            uint c = c0 + b_c + BSTEP * j;
            bv[j] = (b_ok && c < C) ? vcol[c * ldv] : 0.0f;
        }
    };
    fetch(0);
    for (uint c0 = 0; c0 < C; c0 += WKT) {
        for (uint j = 0; j < AL; j++) As[a_c + j][a_k] = av[j];
        for (uint j = 0; j < BL; j++) Bs[b_c + BSTEP * j][b_t] = bv[j];
        threadgroup_barrier(mem_flags::mem_threadgroup);
        if (c0 + WKT < C) fetch(c0 + WKT);
        for (uint d = 0; d < WKT; d++) {
            float a[RM], b[RN];
            for (uint i = 0; i < RM; i++) a[i] = As[d][ty + 16 * i];
            for (uint j = 0; j < RN; j++) b[j] = Bs[d][tx + 16 * j];
            for (uint i = 0; i < RM; i++)
                for (uint j = 0; j < RN; j++) acc[i][j] = fma(a[i], b[j], acc[i][j]);
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }
    for (uint i = 0; i < RM; i++) {
        uint k = k0 + ty + 16 * i;
        if (k >= K) break;
        for (uint j = 0; j < RN; j++) {
            uint tt = t0 + tx + 16 * j;
            if (tt < T) Mo[k * ldv + tt] = acc[i][j];
        }
    }
}

#define POLARIS_WINO_GEMM(NAME, TM, TN)                                              \
kernel void NAME(device const float* U [[buffer(0)]],                                \
                 device const float* V [[buffer(1)]],                                \
                 device float* Mo [[buffer(2)]],                                     \
                 constant WinoParams& wp [[buffer(3)]],                              \
                 uint3 tg [[threadgroup_position_in_grid]],                          \
                 uint3 lt [[thread_position_in_threadgroup]])                        \
{                                                                                    \
    threadgroup float As[WKT][TM + 4];                                               \
    threadgroup float Bs[WKT][TN + 4];                                               \
    wino_gemm<TM, TN>(U, V, Mo, wp, tg, lt, As, Bs);                                 \
}

POLARIS_WINO_GEMM(polaris_wino_gemm_64x64, 64, 64)
POLARIS_WINO_GEMM(polaris_wino_gemm_128x64, 128, 64)
POLARIS_WINO_GEMM(polaris_wino_gemm_64x128, 64, 128)
POLARIS_WINO_GEMM(polaris_wino_gemm_128x128, 128, 128)

