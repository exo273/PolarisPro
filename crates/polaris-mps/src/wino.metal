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
    uint  _pad;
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
    device float* v = V + (ulong)c * wp.T + t;
    for (uint i = 0; i < 4; i++) {
        v[(i * 4 + 0) * plane] = b[i][0] - b[i][2];
        v[(i * 4 + 1) * plane] = b[i][1] + b[i][2];
        v[(i * 4 + 2) * plane] = b[i][2] - b[i][1];
        v[(i * 4 + 3) * plane] = b[i][1] - b[i][3];
    }
}

kernel void polaris_wino_output(device const float* Mm [[buffer(0)]],
                                device float*       Y  [[buffer(1)]],
                                constant WinoParams& wp [[buffer(2)]],
                                uint2 gid [[thread_position_in_grid]])
{
    const uint t = gid.x, k = gid.y;
    if (t >= wp.T || k >= wp.K) return;
    const ulong plane = wp.planeM;
    device const float* mp = Mm + (ulong)k * wp.T + t;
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
            bv[j] = (b_ok && c < C) ? vcol[(ulong)c * T] : 0.0f;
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
            if (tt < T) Mo[(ulong)k * T + tt] = acc[i][j];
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


// ---------------------------------------------------------------------------------
// Winograd F(2x2,3x3) fusionado en una sola pasada: ni V ni M pasan por VRAM.
//
// Cada threadgroup (256 hilos) calcula FK canales de salida x FT teselas para los 16
// planos. Por cada bloque de FC canales de entrada:
//   - copia U^T[e][c][k] (polaris_wino_filter_t, k contiguo) a LDS: Us[16][FC][FK]
//   - lee las ventanas 4x4 de la entrada, aplica B^T d B y escribe Vs[16][FC][FT]
//   - cada hilo pertenece a un plano e (16 hilos por plano) y acumula un bloque 8x8
//     de M[e] en registros (64 acumuladores)
// Al final M pasa por LDS en dos mitades de FK/2 canales y se aplica A^T M A.
// LDS: Us + Vs = 2 * 16*8*32*4 = 32 KB exactos -> 2 threadgroups por CU.
// PF = precargar el bloque siguiente en registros (+32 VGPR).
#define FK 32
#define FT 32
#define FC 8

kernel void polaris_wino_filter_t(device const float* Wt [[buffer(0)]],
                                  device float*       U  [[buffer(1)]],
                                  constant WinoParams& wp [[buffer(2)]],
                                  uint2 gid [[thread_position_in_grid]])
{
    // gid.x = k (contiguo en la escritura), gid.y = c
    const uint k = gid.x, c = gid.y;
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
    device float* u = U + (ulong)c * wp.K + k;
    for (uint i = 0; i < 4; i++) {
        float a = t[i][0], b = t[i][1], d = t[i][2];
        u[(i * 4 + 0) * plane] = a;
        u[(i * 4 + 1) * plane] = 0.5f * (a + b + d);
        u[(i * 4 + 2) * plane] = 0.5f * (a - b + d);
        u[(i * 4 + 3) * plane] = d;
    }
}

// Cache de U validada en la GPU por contenido.
//
// MPSGraph reutiliza el mismo MTLBuffer de pesos entre ejecuciones, y el contenido puede
// cambiar (entrenamiento, pesos alimentados por el usuario), asi que la identidad del
// buffer no basta. Snap guarda una copia bit a bit de los pesos con que se calculo U.
//   1. polaris_wino_fill: pone en cero los argumentos del despacho indirecto (y, al crear
//      la cache, llena Snap con 0xFFFFFFFF, un NaN que ningun peso real tiene).
//   2. polaris_wino_snap_check: compara W con Snap (lectura contigua) y, donde difieren,
//      actualiza Snap y escribe en Args el tamano de grilla de polaris_wino_filter_t.
//   3. polaris_wino_filter_t se despacha de forma indirecta con Args: 0 threadgroups si
//      los pesos no cambiaron, la grilla completa si cambio cualquier valor.
// Con pesos sin cambios el costo es leer W y Snap una vez, sin escrituras en U.
struct WinoCheck {
    uint  n;          // floats de W
    uint  gx, gy;     // grilla de polaris_wino_filter_t (threadgroups de 64x4)
    uint  _pad;
    ulong offW;       // en floats
};

kernel void polaris_wino_fill(device uint* Buf [[buffer(0)]],
                              constant uint2& nv [[buffer(1)]],   // (cantidad, valor)
                              uint gid [[thread_position_in_grid]])
{
    if (gid < nv.x) Buf[gid] = nv.y;
}

kernel void polaris_wino_snap_check(device const uint* Wt   [[buffer(0)]],
                                    device uint*       Snap [[buffer(1)]],
                                    device uint*       Args [[buffer(2)]],
                                    constant WinoCheck& ck  [[buffer(3)]],
                                    uint gid [[thread_position_in_grid]])
{
    if (gid >= ck.n) return;
    uint w = Wt[ck.offW + gid];
    if (w != Snap[gid]) {
        Snap[gid] = w;
        // varios hilos pueden escribir: todos escriben los mismos valores
        Args[0] = ck.gx;
        Args[1] = ck.gy;
        Args[2] = 1u;
    }
}

template <bool PF>
static inline void wino_fused(device const float* U, device const float* X, device float* Y,
                              constant WinoParams& wp, uint2 tg, uint t,
                              threadgroup float* lds)
{
    threadgroup float* Us = lds;                       // [16][FC][FK]
    threadgroup float* Vs = lds + 16 * FC * FK;        // [16][FC][FT]

    const uint K = wp.K, C = wp.C, T = wp.T, H = wp.H, W = wp.W, hw = H * W;
    const uint k0 = tg.y * FK, t0 = tg.x * FT;
    const ulong planeU = wp.planeU;

    const uint u_d = t / FK, u_k = t % FK;

    // ventana de entrada: hilo -> canal ci = t / FT, tesela ti = t % FT
    const uint ci = t / FT, ti = t % FT;
    const uint gt = t0 + ti;
    const bool tok = gt < T;
    int h0 = 0, w0 = 0;
    device const float* xb = X;
    if (tok) {
        uint n = gt / wp.tilesPerImg, r = gt - n * wp.tilesPerImg;
        uint ty = r / wp.tilesW, tx = r - ty * wp.tilesW;
        h0 = int(2 * ty) - wp.pt;
        w0 = int(2 * tx) - wp.pl;
        xb = X + wp.offX + (ulong)n * wp.strideX;
    }
    // xc[i * W + j] con wbase = h0 * W + w0 (puede ser negativo: el pixel solo se lee si
    // su bit de wmask esta activo, y entonces la direccion final es valida)
    const int wbase = h0 * int(W) + w0;
    uint wmask = 0;
    for (uint i = 0; i < 4; i++)
        for (uint j = 0; j < 4; j++) {
            int h = h0 + int(i), w = w0 + int(j);
            if (tok && h >= 0 && w >= 0 && uint(h) < H && uint(w) < W) wmask |= 1u << (i * 4 + j);
        }

    // calculo: hilo -> plano e, bloque 8x8 en (k, t)
    const uint e = t / 16, l = t % 16, lk = l / 4, lt = l % 4;

    float acc[8][8];
    for (uint i = 0; i < 8; i++) for (uint j = 0; j < 8; j++) acc[i][j] = 0.0f;

    float uv[16], dv[16];
    auto fetch = [&](uint c0) {
        // U^T[e][c][k] (polaris_wino_filter_t): plano e = j, (d, k) = (t / FK, t % FK);
        // 32 floats contiguos por fila c. Medido: leer U[e][k][c] (8 contiguos) es ~15 %
        // mas lento, y leer con float4 tampoco mejora.
        for (uint j = 0; j < 16; j++) {
            uint c = c0 + u_d, kk = k0 + u_k;
            uv[j] = (c < C && kk < K) ? U[j * planeU + c * K + kk] : 0.0f;
        }
        // La ventana de un hilo es fija; solo cambia el canal. Desplazamiento base y
        // mascara de validez de los 16 pixeles se calculan una vez (wbase, wmask).
        uint c = c0 + ci;
        uint m = (c < C) ? wmask : 0u;
        device const float* xc = xb + c * hw + wbase;
        for (uint i = 0; i < 4; i++)
            for (uint jj = 0; jj < 4; jj++) {
                uint q = i * 4 + jj;
                dv[q] = ((m >> q) & 1u) ? xc[i * W + jj] : 0.0f;
            }
    };
    auto store = [&]() {
        for (uint j = 0; j < 16; j++) Us[j * 256 + t] = uv[j];
        float b[4][4];
        for (uint j = 0; j < 4; j++) {
            b[0][j] = dv[0 * 4 + j] - dv[2 * 4 + j];
            b[1][j] = dv[1 * 4 + j] + dv[2 * 4 + j];
            b[2][j] = dv[2 * 4 + j] - dv[1 * 4 + j];
            b[3][j] = dv[1 * 4 + j] - dv[3 * 4 + j];
        }
        for (uint i = 0; i < 4; i++) {
            Vs[((i * 4 + 0) * FC + ci) * FT + ti] = b[i][0] - b[i][2];
            Vs[((i * 4 + 1) * FC + ci) * FT + ti] = b[i][1] + b[i][2];
            Vs[((i * 4 + 2) * FC + ci) * FT + ti] = b[i][2] - b[i][1];
            Vs[((i * 4 + 3) * FC + ci) * FT + ti] = b[i][1] - b[i][3];
        }
    };

    if (PF) fetch(0);
    for (uint c0 = 0; c0 < C; c0 += FC) {
        if (!PF) fetch(c0);
        store();
        threadgroup_barrier(mem_flags::mem_threadgroup);
        if (PF && c0 + FC < C) fetch(c0 + FC);
        threadgroup const float* ue = Us + e * FC * FK + lk * 8;
        threadgroup const float* ve = Vs + e * FC * FT + lt * 8;
        for (uint d = 0; d < FC; d++) {
            float a[8], b[8];
            for (uint i = 0; i < 8; i++) { a[i] = ue[d * FK + i]; b[i] = ve[d * FT + i]; }
            for (uint i = 0; i < 8; i++)
                for (uint j = 0; j < 8; j++) acc[i][j] = fma(a[i], b[j], acc[i][j]);
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }

    // A^T M A: M pasa por LDS en dos mitades de 16 canales de salida
    for (uint hk = 0; hk < 2; hk++) {
        if (lk / 2 == hk) {
            uint kl0 = (lk % 2) * 8;
            for (uint i = 0; i < 8; i++)
                for (uint j = 0; j < 8; j++)
                    lds[(e * 16 + kl0 + i) * FT + lt * 8 + j] = acc[i][j];
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
        for (uint s = 0; s < 2; s++) {
            uint idx = t + 256 * s;            // 512 pares (k, tesela) por mitad
            uint kl = idx / FT, tl = idx % FT;
            uint k = k0 + hk * 16 + kl, gt2 = t0 + tl;
            if (k < K && gt2 < T) {
                float m[16];
                for (uint q = 0; q < 16; q++) m[q] = lds[(q * 16 + kl) * FT + tl];
                float a0[4], a1[4];
                for (uint j = 0; j < 4; j++) {
                    a0[j] = m[0 * 4 + j] + m[1 * 4 + j] + m[2 * 4 + j];
                    a1[j] = m[1 * 4 + j] - m[2 * 4 + j] - m[3 * 4 + j];
                }
                float y00 = a0[0] + a0[1] + a0[2], y01 = a0[1] - a0[2] - a0[3];
                float y10 = a1[0] + a1[1] + a1[2], y11 = a1[1] - a1[2] - a1[3];
                const uint P = wp.P, Q = wp.Q;
                uint n = gt2 / wp.tilesPerImg, r = gt2 - n * wp.tilesPerImg;
                uint ty = r / wp.tilesW, tx = r - ty * wp.tilesW;
                uint p = 2 * ty, q = 2 * tx;
                device float* y = Y + wp.offY + (ulong)n * wp.strideY + (ulong)k * P * Q;
                y[p * Q + q] = y00;
                if (q + 1 < Q) y[p * Q + q + 1] = y01;
                if (p + 1 < P) {
                    y[(p + 1) * Q + q] = y10;
                    if (q + 1 < Q) y[(p + 1) * Q + q + 1] = y11;
                }
            }
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }
}

#define POLARIS_WINO_FUSED(NAME, PF)                                                 \
kernel void NAME(device const float* U [[buffer(0)]],                                \
                 device const float* X [[buffer(1)]],                                \
                 device float* Y [[buffer(2)]],                                      \
                 constant WinoParams& wp [[buffer(3)]],                              \
                 uint2 tg [[threadgroup_position_in_grid]],                          \
                 uint t [[thread_index_in_threadgroup]])                             \
{                                                                                    \
    threadgroup float lds[2 * 16 * FC * FK];                                         \
    wino_fused<PF>(U, X, Y, wp, tg, t, lds);                                         \
}

POLARIS_WINO_FUSED(polaris_wino_fused, true)
POLARIS_WINO_FUSED(polaris_wino_fused_np, false)

// ---------------------------------------------------------------------------------
// Variante sobre texturas de MPSImage (MPSCNNConvolution, cnn.rs).
//
// Igual que polaris_wino_fused, pero la entrada y la salida son texture2d_array (4
// canales por capa, normalmente float16): se leen y escriben las texturas directamente,
// con bias y ReLU al escribir, sin copiar a buffers NCHW. Hasta WTEX_N imagenes por
// despacho (un arreglo de texturas por lado); wp.T = imagenes * tilesPerImg.
//
// Entrada: un texel trae 4 canales. Cada hilo lee una fila (4 texeles float4) de la
// ventana 4x4 de una tesela para una capa, aplica d*B a esa fila y la deja en Vs; tras
// una barrera, cada hilo (canal, tesela) aplica B^T a sus 16 valores en el lugar. Asi
// cada texel se lee una vez por capa en vez de una vez por canal.
//
// Salida: una textura se escribe de a 4 canales, asi que en la etapa A^T M A cada hilo
// toma una capa de salida (4 canales) y una tesela.
#define WTEX_N 8

struct WinoTexOut {
    uint clip_x, clip_y;  // clipRect.origin de la salida
    uint k_slices;        // ceil(K / 4): capas de la textura de salida
    uint relu;
};

kernel void polaris_wino_fused_tex(device const float* U [[buffer(0)]],
                                   array<texture2d_array<float, access::read>, WTEX_N> X [[texture(0)]],
                                   array<texture2d_array<float, access::write>, WTEX_N> Y [[texture(WTEX_N)]],
                                   constant WinoParams& wp [[buffer(1)]],
                                   device const float4* bias [[buffer(2)]],
                                   constant WinoTexOut& o [[buffer(3)]],
                                   uint2 tg [[threadgroup_position_in_grid]],
                                   uint t [[thread_index_in_threadgroup]])
{
    threadgroup float lds[2 * 16 * FC * FK];
    threadgroup float* Us = lds;                       // [16][FC][FK]
    threadgroup float* Vs = lds + 16 * FC * FK;        // [16][FC][FT]

    const uint K = wp.K, C = wp.C, T = wp.T, H = wp.H, W = wp.W;
    const uint k0 = tg.y * FK, t0 = tg.x * FT;
    const ulong planeU = wp.planeU;
    const uint u_d = t / FK, u_k = t % FK;

    // carga: hilo -> capa local sp (0..1), fila r (0..3) de la ventana, tesela ti
    const uint sp = t / 128, r = (t % 128) / FT, ti = t % FT;
    const uint gt = t0 + ti;
    const bool tok = gt < T;
    uint img = 0;
    int h = 0, w0 = 0;
    if (tok) {
        img = gt / wp.tilesPerImg;
        uint rr = gt - img * wp.tilesPerImg;
        uint ty = rr / wp.tilesW, tx = rr - ty * wp.tilesW;
        h = int(2 * ty) - wp.pt + int(r);
        w0 = int(2 * tx) - wp.pl;
    }
    uint cmask = 0;   // columnas validas de la fila
    if (tok && h >= 0 && uint(h) < H)
        for (uint j = 0; j < 4; j++) {
            int w = w0 + int(j);
            if (w >= 0 && uint(w) < W) cmask |= 1u << j;
        }

    // calculo: hilo -> plano e, bloque 8x8 en (k, t); fase B^T: canal ci, tesela ti
    const uint e = t / 16, l = t % 16, lk = l / 4, lt = l % 4;
    const uint ci = t / FT;
    float acc[8][8];
    for (uint i = 0; i < 8; i++) for (uint j = 0; j < 8; j++) acc[i][j] = 0.0f;

    float uv[16];
    float4 dv[4];
    auto fetch = [&](uint c0) {
        for (uint j = 0; j < 16; j++) {
            uint c = c0 + u_d, kk = k0 + u_k;
            uv[j] = (c < C && kk < K) ? U[j * planeU + c * K + kk] : 0.0f;
        }
        uint slice = c0 / 4 + sp;
        uint m = (slice * 4 < C) ? cmask : 0u;
        for (uint j = 0; j < 4; j++)
            dv[j] = ((m >> j) & 1u) ? X[img].read(uint2(uint(w0 + int(j)), uint(h)), slice)
                                    : float4(0.0f);
    };
    auto store = [&]() {
        for (uint j = 0; j < 16; j++) Us[j * 256 + t] = uv[j];
        // d*B de la fila r para 4 canales
        float4 x0 = dv[0] - dv[2], x1 = dv[1] + dv[2], x2 = dv[2] - dv[1], x3 = dv[1] - dv[3];
        for (uint cc = 0; cc < 4; cc++) {
            uint c = sp * 4 + cc;
            Vs[((r * 4 + 0) * FC + c) * FT + ti] = x0[cc];
            Vs[((r * 4 + 1) * FC + c) * FT + ti] = x1[cc];
            Vs[((r * 4 + 2) * FC + c) * FT + ti] = x2[cc];
            Vs[((r * 4 + 3) * FC + c) * FT + ti] = x3[cc];
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
        // B^T en el lugar: cada (ci, ti) es dueno de sus 16 valores
        float m[4][4];
        for (uint i = 0; i < 4; i++)
            for (uint j = 0; j < 4; j++) m[i][j] = Vs[((i * 4 + j) * FC + ci) * FT + ti];
        for (uint j = 0; j < 4; j++) {
            Vs[((0 * 4 + j) * FC + ci) * FT + ti] = m[0][j] - m[2][j];
            Vs[((1 * 4 + j) * FC + ci) * FT + ti] = m[1][j] + m[2][j];
            Vs[((2 * 4 + j) * FC + ci) * FT + ti] = m[2][j] - m[1][j];
            Vs[((3 * 4 + j) * FC + ci) * FT + ti] = m[1][j] - m[3][j];
        }
    };

    fetch(0);
    for (uint c0 = 0; c0 < C; c0 += FC) {
        store();
        threadgroup_barrier(mem_flags::mem_threadgroup);
        if (c0 + FC < C) fetch(c0 + FC);
        threadgroup const float* ue = Us + e * FC * FK + lk * 8;
        threadgroup const float* ve = Vs + e * FC * FT + lt * 8;
        for (uint d = 0; d < FC; d++) {
            float a[8], b[8];
            for (uint i = 0; i < 8; i++) { a[i] = ue[d * FK + i]; b[i] = ve[d * FT + i]; }
            for (uint i = 0; i < 8; i++)
                for (uint j = 0; j < 8; j++) acc[i][j] = fma(a[i], b[j], acc[i][j]);
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }

    // A^T M A en dos mitades de 16 canales (4 capas). 4 capas x 32 teselas = 128 pares:
    // los hilos 0..127 escriben un texel float4 (4 canales) por pixel de su tesela.
    for (uint hk = 0; hk < 2; hk++) {
        if (lk / 2 == hk) {
            uint kl0 = (lk % 2) * 8;
            for (uint i = 0; i < 8; i++)
                for (uint j = 0; j < 8; j++)
                    lds[(e * 16 + kl0 + i) * FT + lt * 8 + j] = acc[i][j];
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
        if (t < 128) {
            uint sl = t / FT, tl = t % FT;              // capa local 0..3, tesela
            uint slice = (k0 + hk * 16) / 4 + sl, gt2 = t0 + tl;
            if (slice < o.k_slices && gt2 < T) {
                float4 y00, y01, y10, y11;
                for (uint cc = 0; cc < 4; cc++) {
                    uint kl = sl * 4 + cc;
                    float m[16];
                    for (uint q = 0; q < 16; q++) m[q] = lds[(q * 16 + kl) * FT + tl];
                    float a0[4], a1[4];
                    for (uint j = 0; j < 4; j++) {
                        a0[j] = m[0 * 4 + j] + m[1 * 4 + j] + m[2 * 4 + j];
                        a1[j] = m[1 * 4 + j] - m[2 * 4 + j] - m[3 * 4 + j];
                    }
                    y00[cc] = a0[0] + a0[1] + a0[2];
                    y01[cc] = a0[1] - a0[2] - a0[3];
                    y10[cc] = a1[0] + a1[1] + a1[2];
                    y11[cc] = a1[1] - a1[2] - a1[3];
                }
                float4 b4 = bias[slice];
                y00 += b4; y01 += b4; y10 += b4; y11 += b4;
                if (o.relu) {
                    y00 = max(y00, 0.0f); y01 = max(y01, 0.0f);
                    y10 = max(y10, 0.0f); y11 = max(y11, 0.0f);
                }
                const uint P = wp.P, Q = wp.Q;
                uint im = gt2 / wp.tilesPerImg, rr = gt2 - im * wp.tilesPerImg;
                uint ty = rr / wp.tilesW, tx = rr - ty * wp.tilesW;
                uint p = 2 * ty, q = 2 * tx;
                uint ox = o.clip_x + q, oy = o.clip_y + p;
                Y[im].write(y00, uint2(ox, oy), slice);
                if (q + 1 < Q) Y[im].write(y01, uint2(ox + 1, oy), slice);
                if (p + 1 < P) {
                    Y[im].write(y10, uint2(ox, oy + 1), slice);
                    if (q + 1 < Q) Y[im].write(y11, uint2(ox + 1, oy + 1), slice);
                }
            }
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }
}

// ---------------------------------------------------------------------------------
// Hibrido: entrada desde un buffer NCHW float32 (copiado de la textura, lectura rapida
// como en polaris_wino_fused) y salida directa a las texturas con bias y ReLU.
kernel void polaris_wino_fused_buf2tex(device const float* U [[buffer(0)]],
                                      device const float* X [[buffer(4)]],
                                      array<texture2d_array<float, access::write>, WTEX_N> Y [[texture(WTEX_N)]],
                                      constant WinoParams& wp [[buffer(1)]],
                                      device const float4* bias [[buffer(2)]],
                                      constant WinoTexOut& o [[buffer(3)]],
                                      uint2 tg [[threadgroup_position_in_grid]],
                                      uint t [[thread_index_in_threadgroup]])
{
    constexpr bool PF = true;
    threadgroup float lds[2 * 16 * FC * FK];
    threadgroup float* Us = lds;                       // [16][FC][FK]
    threadgroup float* Vs = lds + 16 * FC * FK;        // [16][FC][FT]

    const uint K = wp.K, C = wp.C, T = wp.T, H = wp.H, W = wp.W, hw = H * W;
    const uint k0 = tg.y * FK, t0 = tg.x * FT;
    const ulong planeU = wp.planeU;

    const uint u_d = t / FK, u_k = t % FK;

    // ventana de entrada: hilo -> canal ci = t / FT, tesela ti = t % FT
    const uint ci = t / FT, ti = t % FT;
    const uint gt = t0 + ti;
    const bool tok = gt < T;
    int h0 = 0, w0 = 0;
    device const float* xb = X;
    if (tok) {
        uint n = gt / wp.tilesPerImg, r = gt - n * wp.tilesPerImg;
        uint ty = r / wp.tilesW, tx = r - ty * wp.tilesW;
        h0 = int(2 * ty) - wp.pt;
        w0 = int(2 * tx) - wp.pl;
        xb = X + wp.offX + (ulong)n * wp.strideX;
    }
    // xc[i * W + j] con wbase = h0 * W + w0 (puede ser negativo: el pixel solo se lee si
    // su bit de wmask esta activo, y entonces la direccion final es valida)
    const int wbase = h0 * int(W) + w0;
    uint wmask = 0;
    for (uint i = 0; i < 4; i++)
        for (uint j = 0; j < 4; j++) {
            int h = h0 + int(i), w = w0 + int(j);
            if (tok && h >= 0 && w >= 0 && uint(h) < H && uint(w) < W) wmask |= 1u << (i * 4 + j);
        }

    // calculo: hilo -> plano e, bloque 8x8 en (k, t)
    const uint e = t / 16, l = t % 16, lk = l / 4, lt = l % 4;

    float acc[8][8];
    for (uint i = 0; i < 8; i++) for (uint j = 0; j < 8; j++) acc[i][j] = 0.0f;

    float uv[16], dv[16];
    auto fetch = [&](uint c0) {
        // U^T[e][c][k] (polaris_wino_filter_t): plano e = j, (d, k) = (t / FK, t % FK);
        // 32 floats contiguos por fila c. Medido: leer U[e][k][c] (8 contiguos) es ~15 %
        // mas lento, y leer con float4 tampoco mejora.
        for (uint j = 0; j < 16; j++) {
            uint c = c0 + u_d, kk = k0 + u_k;
            uv[j] = (c < C && kk < K) ? U[j * planeU + c * K + kk] : 0.0f;
        }
        // La ventana de un hilo es fija; solo cambia el canal. Desplazamiento base y
        // mascara de validez de los 16 pixeles se calculan una vez (wbase, wmask).
        uint c = c0 + ci;
        uint m = (c < C) ? wmask : 0u;
        device const float* xc = xb + c * hw + wbase;
        for (uint i = 0; i < 4; i++)
            for (uint jj = 0; jj < 4; jj++) {
                uint q = i * 4 + jj;
                dv[q] = ((m >> q) & 1u) ? xc[i * W + jj] : 0.0f;
            }
    };
    auto store = [&]() {
        for (uint j = 0; j < 16; j++) Us[j * 256 + t] = uv[j];
        float b[4][4];
        for (uint j = 0; j < 4; j++) {
            b[0][j] = dv[0 * 4 + j] - dv[2 * 4 + j];
            b[1][j] = dv[1 * 4 + j] + dv[2 * 4 + j];
            b[2][j] = dv[2 * 4 + j] - dv[1 * 4 + j];
            b[3][j] = dv[1 * 4 + j] - dv[3 * 4 + j];
        }
        for (uint i = 0; i < 4; i++) {
            Vs[((i * 4 + 0) * FC + ci) * FT + ti] = b[i][0] - b[i][2];
            Vs[((i * 4 + 1) * FC + ci) * FT + ti] = b[i][1] + b[i][2];
            Vs[((i * 4 + 2) * FC + ci) * FT + ti] = b[i][2] - b[i][1];
            Vs[((i * 4 + 3) * FC + ci) * FT + ti] = b[i][1] - b[i][3];
        }
    };

    if (PF) fetch(0);
    for (uint c0 = 0; c0 < C; c0 += FC) {
        if (!PF) fetch(c0);
        store();
        threadgroup_barrier(mem_flags::mem_threadgroup);
        if (PF && c0 + FC < C) fetch(c0 + FC);
        threadgroup const float* ue = Us + e * FC * FK + lk * 8;
        threadgroup const float* ve = Vs + e * FC * FT + lt * 8;
        for (uint d = 0; d < FC; d++) {
            float a[8], b[8];
            for (uint i = 0; i < 8; i++) { a[i] = ue[d * FK + i]; b[i] = ve[d * FT + i]; }
            for (uint i = 0; i < 8; i++)
                for (uint j = 0; j < 8; j++) acc[i][j] = fma(a[i], b[j], acc[i][j]);
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }

    // A^T M A en dos mitades de 16 canales (4 capas). 4 capas x 32 teselas = 128 pares:
    // los hilos 0..127 escriben un texel float4 (4 canales) por pixel de su tesela.
    for (uint hk = 0; hk < 2; hk++) {
        if (lk / 2 == hk) {
            uint kl0 = (lk % 2) * 8;
            for (uint i = 0; i < 8; i++)
                for (uint j = 0; j < 8; j++)
                    lds[(e * 16 + kl0 + i) * FT + lt * 8 + j] = acc[i][j];
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
        if (t < 128) {
            uint sl = t / FT, tl = t % FT;              // capa local 0..3, tesela
            uint slice = (k0 + hk * 16) / 4 + sl, gt2 = t0 + tl;
            if (slice < o.k_slices && gt2 < T) {
                float4 y00, y01, y10, y11;
                for (uint cc = 0; cc < 4; cc++) {
                    uint kl = sl * 4 + cc;
                    float m[16];
                    for (uint q = 0; q < 16; q++) m[q] = lds[(q * 16 + kl) * FT + tl];
                    float a0[4], a1[4];
                    for (uint j = 0; j < 4; j++) {
                        a0[j] = m[0 * 4 + j] + m[1 * 4 + j] + m[2 * 4 + j];
                        a1[j] = m[1 * 4 + j] - m[2 * 4 + j] - m[3 * 4 + j];
                    }
                    y00[cc] = a0[0] + a0[1] + a0[2];
                    y01[cc] = a0[1] - a0[2] - a0[3];
                    y10[cc] = a1[0] + a1[1] + a1[2];
                    y11[cc] = a1[1] - a1[2] - a1[3];
                }
                float4 b4 = bias[slice];
                y00 += b4; y01 += b4; y10 += b4; y11 += b4;
                if (o.relu) {
                    y00 = max(y00, 0.0f); y01 = max(y01, 0.0f);
                    y10 = max(y10, 0.0f); y11 = max(y11, 0.0f);
                }
                const uint P = wp.P, Q = wp.Q;
                uint im = gt2 / wp.tilesPerImg, rr = gt2 - im * wp.tilesPerImg;
                uint ty = rr / wp.tilesW, tx = rr - ty * wp.tilesW;
                uint p = 2 * ty, q = 2 * tx;
                uint ox = o.clip_x + q, oy = o.clip_y + p;
                Y[im].write(y00, uint2(ox, oy), slice);
                if (q + 1 < Q) Y[im].write(y01, uint2(ox + 1, oy), slice);
                if (p + 1 < P) {
                    Y[im].write(y10, uint2(ox, oy + 1), slice);
                    if (q + 1 < Q) Y[im].write(y11, uint2(ox + 1, oy + 1), slice);
                }
            }
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }
}
