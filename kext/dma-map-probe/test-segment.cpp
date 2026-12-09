// SPDX-License-Identifier: GPL-3.0-only
#include "Segment.h"
#include <cassert>
int main() {
    assert(validProbeSegment(0x2000, 4096, 4096, 1, 4096));
    assert(!validProbeSegment(0, 4096, 4096, 1, 4096));
    assert(!validProbeSegment(0x2001, 4096, 4096, 1, 4096));
    assert(!validProbeSegment(0x2000, 2048, 4096, 1, 4096));
    assert(!validProbeSegment(0x2000, 4096, 2048, 1, 4096));
    assert(!validProbeSegment(0x2000, 4096, 4096, 2, 4096));
    assert(!validProbeSegment(1ull << 32, 4096, 4096, 1, 4096));
}
