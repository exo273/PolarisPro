// SPDX-License-Identifier: GPL-3.0-only
#include <metal_stdlib>
using namespace metal;

kernel void increment(device uint *values [[buffer(0)]],
                      uint tid [[thread_position_in_grid]]) {
    values[tid] += 1u;
}
