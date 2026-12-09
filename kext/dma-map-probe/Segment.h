// SPDX-License-Identifier: GPL-3.0-only
#pragma once
#include <stdint.h>

constexpr bool validProbeSegment(uint64_t address, uint64_t length, uint64_t offset,
                                 unsigned count, uint64_t page) {
    return page && count == 1 && length == page && offset == page && address &&
           address % page == 0 && page <= (1ull << 32) && address <= (1ull << 32) - page;
}
