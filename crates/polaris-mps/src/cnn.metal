// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
//
// Convolucion de MPSCNNConvolution sobre texturas de MPSImage (texture2d_array, 4
// canales por capa). Un hilo calcula un pixel de salida para OUT_SLICES capas de
// salida (4 canales cada una). Con OUT_SLICES = 4 fue 2-3 veces mas lento en la RX 580
// (menos hilos en vuelo), asi que queda en 1.
//
// Coordenadas (MPSCNNKernel): el centro del filtro para el pixel de salida (x, y)
// cae en (x * stride + offset) de la entrada; el tap kx lee
// centro + (kx - kW / 2) * dilatacion. Fuera de la imagen se lee 0: el kernel de Apple
// hace lo mismo tambien con edgeMode clamp (medido).
#include <metal_stdlib>
using namespace metal;

#define OUT_SLICES 1

struct CnnParams {
    int src_w, src_h;
    uint c_slices;   // ceil(C / 4): capas de la textura de entrada
    uint k_slices;   // ceil(K / 4)
    uint kw, kh;
    int stride_x, stride_y;
    int dil_x, dil_y;
    int off_x, off_y;   // MPSCNNKernel.offset
    uint clip_x, clip_y; // clipRect.origin de la salida
    uint out_w, out_h;   // clipRect.size
    uint relu;           // neurona fusionada ReLU (a = 0)
};

// w: [k_slices][kh][kw][c_slices * 4] de float4 (x, y, z, w = 4 canales de salida).
// gid.z = grupo de OUT_SLICES capas de salida.
kernel void polaris_cnn_conv(texture2d_array<float, access::read> src [[texture(0)]],
                             texture2d_array<float, access::write> dst [[texture(1)]],
                             device const float4 *w [[buffer(0)]],
                             device const float4 *bias [[buffer(1)]],
                             constant CnnParams &p [[buffer(2)]],
                             uint3 gid [[thread_position_in_grid]]) {
    uint k0 = gid.z * OUT_SLICES;
    if (gid.x >= p.out_w || gid.y >= p.out_h || k0 >= p.k_slices) return;
    uint nk = min(uint(OUT_SLICES), p.k_slices - k0);
    float4 acc[OUT_SLICES];
    for (uint j = 0; j < OUT_SLICES; j++) acc[j] = j < nk ? bias[k0 + j] : 0.0f;

    int cx = int(gid.x) * p.stride_x + p.off_x - int(p.kw / 2) * p.dil_x;
    int cy = int(gid.y) * p.stride_y + p.off_y - int(p.kh / 2) * p.dil_y;
    uint cin = p.c_slices * 4;
    uint per_slice = p.kh * p.kw * cin;  // float4 por capa de salida
    for (uint ky = 0; ky < p.kh; ky++) {
        int sy = cy + int(ky) * p.dil_y;
        if (sy < 0 || sy >= p.src_h) continue;
        for (uint kx = 0; kx < p.kw; kx++) {
            int sx = cx + int(kx) * p.dil_x;
            if (sx < 0 || sx >= p.src_w) continue;
            device const float4 *wt = w + k0 * per_slice + (ky * p.kw + kx) * cin;
            for (uint s = 0; s < p.c_slices; s++) {
                float4 v = src.read(uint2(sx, sy), s);
                for (uint j = 0; j < OUT_SLICES; j++) {
                    if (j >= nk) break;
                    device const float4 *ws = wt + j * per_slice + s * 4;
                    acc[j] += ws[0] * v.x + ws[1] * v.y + ws[2] * v.z + ws[3] * v.w;
                }
            }
        }
    }
    for (uint j = 0; j < nk; j++) {
        float4 r = p.relu ? max(acc[j], 0.0f) : acc[j];
        dst.write(r, uint2(p.clip_x + gid.x, p.clip_y + gid.y), k0 + j);
    }
}

// --- Camino Winograd: MPSImage <-> buffer NCHW float32 ---------------------------
// El Winograd de conv.rs (wino.metal) lee y escribe buffers NCHW en float32. Para
// usarlo con MPSCNNConvolution se copia la textura a un buffer y el resultado de
// vuelta, sumando el bias y la ReLU al escribir (el Winograd no los hace).

struct CopyParams {
    uint w, h;       // ancho y alto de la imagen
    uint c;          // canales reales (el buffer no guarda el relleno hasta 4)
    uint image;      // indice de la imagen en el buffer (N)
    uint clip_x, clip_y; // solo salida: clipRect.origin
    uint relu;
};

kernel void polaris_cnn_tex_to_nchw(texture2d_array<float, access::read> src [[texture(0)]],
                                    device float *dst [[buffer(0)]],
                                    constant CopyParams &p [[buffer(1)]],
                                    uint3 gid [[thread_position_in_grid]]) {
    if (gid.x >= p.w || gid.y >= p.h || gid.z * 4 >= p.c) return;
    float4 v = src.read(gid.xy, gid.z);
    size_t plane = size_t(p.w) * p.h;
    size_t base = (size_t(p.image) * p.c + gid.z * 4) * plane + size_t(gid.y) * p.w + gid.x;
    uint n = min(4u, p.c - gid.z * 4);
    for (uint j = 0; j < n; j++) dst[base + j * plane] = v[j];
}

kernel void polaris_cnn_nchw_to_tex(device const float *src [[buffer(0)]],
                                    device const float4 *bias [[buffer(1)]],
                                    constant CopyParams &p [[buffer(2)]],
                                    texture2d_array<float, access::write> dst [[texture(0)]],
                                    uint3 gid [[thread_position_in_grid]]) {
    if (gid.x >= p.w || gid.y >= p.h || gid.z * 4 >= p.c) return;
    size_t plane = size_t(p.w) * p.h;
    size_t base = (size_t(p.image) * p.c + gid.z * 4) * plane + size_t(gid.y) * p.w + gid.x;
    uint n = min(4u, p.c - gid.z * 4);
    float4 v = bias[gid.z];
    for (uint j = 0; j < n; j++) v[j] += src[base + j * plane];
    if (p.relu) v = max(v, 0.0f);
    dst.write(v, uint2(p.clip_x + gid.x, p.clip_y + gid.y), gid.z);
}
