// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Convolucion 2D fp32 para AMD Polaris (gfx803) como GEMM implicito.
//
// Datos NCHW, pesos OIHW, salida NKPQ. Para cada imagen n:
//   Y[k][p,q] = sum_{c,r,s} W[k][c,r,s] * X[c][p*sh - pt + r*dh, q*sw - pl + s*dw]
// Es un GEMM con M = K (canales de salida), N = P*Q (pixeles), Kdim = C*R*S.
// Los pesos se leen como una matriz KxCRS fila mayor (OIHW ya lo es) y la
// entrada se recoge al vuelo (im2col implicito) al cargar el tile en LDS.
// Rendimiento (RX 580): las divisiones enteras son caras en GCN. Cada hilo carga
// siempre los mismos pixeles del tile, asi que su (p, q) se calcula una vez antes
// del bucle; el indice (c, r, s) avanza de forma incremental en vez de dividirse.

#include <metal_stdlib>
using namespace metal;

struct ConvParams {
    uint  C, H, W;          // entrada
    uint  K, P, Q;          // salida
    uint  R, S;             // filtro
    uint  sh, sw, dh, dw;   // stride y dilatacion
    int   pt, pl;           // padding superior e izquierdo
    uint  crs;              // C*R*S
    uint  pq;               // P*Q
    ulong offX, offW, offY; // en elementos
    ulong strideX, strideY; // entre imagenes del lote, en elementos
};

// Plantilla: TILE = 128 (8x8 por hilo) o 64 (4x4 por hilo), siempre 256 hilos (16x16).
#define KT 8

template <uint TILE>
static inline void conv2d(device const float* X, device const float* Wt, device float* Y,
                          constant ConvParams& cp, uint3 tg, uint3 lt,
                          threadgroup float (&As)[KT][TILE + 4],
                          threadgroup float (&Bs)[KT][TILE + 4])
{
    constexpr uint TPT = TILE / 16;          // resultados por hilo en cada eje
    constexpr uint WL  = TILE * KT / 256;    // pesos que carga cada hilo (4 o 2)
    constexpr uint BL  = TILE * KT / 256;    // entradas que carga cada hilo (4 o 2)
    constexpr uint BSTEP = 256 / TILE;       // separacion entre filas Kdim de un hilo (2 o 4)

    const uint K = cp.K, pq = cp.pq, crs = cp.crs;
    const uint H = cp.H, W = cp.W, Q = cp.Q, R = cp.R, S = cp.S;
    const uint rs = R * S, hw = H * W;
    const uint sh = cp.sh, sw = cp.sw, dh = cp.dh, dw = cp.dw;
    const int  pt = cp.pt, pl = cp.pl;
    const uint tx = lt.x, ty = lt.y, t = ty * 16 + tx;
    const uint k0 = tg.y * TILE, pix0 = tg.x * TILE;
    X  += cp.offX + (ulong)tg.z * cp.strideX;
    Wt += cp.offW;
    Y  += cp.offY + (ulong)tg.z * cp.strideY;

    // Pesos: el hilo t carga As[w_d + j][w_kk], j < WL.
    const uint w_kk = t / (KT / WL), w_d = (t % (KT / WL)) * WL;
    const uint w_gk = k0 + w_kk;
    const bool w_ok = w_gk < K;
    device const float* w_row = Wt + w_gk * crs;

    // Entrada: el hilo t carga Bs[b_dd0 + BSTEP*j][b_px], j < BL.
    const uint b_px = t % TILE, b_dd0 = t / TILE;
    const uint gpix = pix0 + b_px;
    const bool pix_ok = gpix < pq;
    const uint op = pix_ok ? gpix / Q : 0, oq = pix_ok ? gpix - op * Q : 0;
    const int  h_base = int(op * sh) - pt, w_base = int(oq * sw) - pl;
    const bool one = (rs == 1);
    const bool in1 = pix_ok && h_base >= 0 && w_base >= 0 && uint(h_base) < H && uint(w_base) < W;
    device const float* xp1 = X + (in1 ? uint(h_base) * W + uint(w_base) : 0);

    uint c_cur = b_dd0 / rs, r_cur = (b_dd0 - c_cur * rs) / S, s_cur = b_dd0 - c_cur * rs - r_cur * S;

    float acc[TPT][TPT];
    for (uint i = 0; i < TPT; i++) for (uint j = 0; j < TPT; j++) acc[i][j] = 0.0f;

    // Registros de precarga: el bloque d0 + KT se lee de memoria mientras se calcula d0.
    float wv[WL], xv[BL];

    auto fetch = [&](uint d0) {
        for (uint j = 0; j < WL; j++) {
            uint gd = d0 + w_d + j;
            wv[j] = (w_ok && gd < crs) ? w_row[gd] : 0.0f;
        }
        if (one) {
            for (uint j = 0; j < BL; j++) {
                uint gd = d0 + b_dd0 + BSTEP * j;
                xv[j] = (in1 && gd < crs) ? xp1[gd * hw] : 0.0f;
            }
        } else {
            uint c = c_cur, r = r_cur, s = s_cur;
            for (uint j = 0; j < BL; j++) {
                uint gd = d0 + b_dd0 + BSTEP * j;
                float v = 0.0f;
                if (pix_ok && gd < crs) {
                    int h = h_base + int(r * dh), w = w_base + int(s * dw);
                    if (h >= 0 && w >= 0 && uint(h) < H && uint(w) < W)
                        v = X[c * hw + uint(h) * W + uint(w)];
                }
                xv[j] = v;
                s += BSTEP;
                while (s >= S) { s -= S; if (++r == R) { r = 0; c++; } }
            }
            s_cur += KT;
            while (s_cur >= S) { s_cur -= S; if (++r_cur == R) { r_cur = 0; c_cur++; } }
        }
    };

    fetch(0);
    for (uint d0 = 0; d0 < crs; d0 += KT) {
        for (uint j = 0; j < WL; j++) As[w_d + j][w_kk] = wv[j];
        for (uint j = 0; j < BL; j++) Bs[b_dd0 + BSTEP * j][b_px] = xv[j];
        threadgroup_barrier(mem_flags::mem_threadgroup);
        if (d0 + KT < crs) fetch(d0 + KT);
        for (uint d = 0; d < KT; d++) {
            float a[TPT], b[TPT];
            for (uint i = 0; i < TPT; i++) { a[i] = As[d][ty + 16 * i]; b[i] = Bs[d][tx + 16 * i]; }
            for (uint i = 0; i < TPT; i++)
                for (uint j = 0; j < TPT; j++) acc[i][j] = fma(a[i], b[j], acc[i][j]);
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }

    for (uint i = 0; i < TPT; i++) {
        uint k = k0 + ty + 16 * i;
        if (k >= K) break;
        for (uint j = 0; j < TPT; j++) {
            uint px = pix0 + tx + 16 * j;
            if (px < pq) Y[k * pq + px] = acc[i][j];
        }
    }
}

#define POLARIS_CONV(NAME, T)                                                        \
kernel void NAME(device const float* X [[buffer(0)]],                                \
                 device const float* Wt [[buffer(1)]],                               \
                 device float* Y [[buffer(2)]],                                      \
                 constant ConvParams& cp [[buffer(3)]],                              \
                 uint3 tg [[threadgroup_position_in_grid]],                          \
                 uint3 lt [[thread_position_in_threadgroup]])                        \
{                                                                                    \
    threadgroup float As[KT][T + 4];                                                 \
    threadgroup float Bs[KT][T + 4];                                                 \
    conv2d<T>(X, Wt, Y, cp, tg, lt, As, Bs);                                         \
}

// Medido en RX 580: el tile de 64 gana al de 128 en todas las formas probadas
// (mas threadgroups por CU y menos registros por hilo).
POLARIS_CONV(polaris_conv2d_nchw, 64)
