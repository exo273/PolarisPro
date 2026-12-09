// SPDX-License-Identifier: GPL-3.0-only
#pragma once
#include <stddef.h>

inline bool mapProbeBootAllowed(const char *args, size_t limit) {
    if (!args) return false;
    unsigned seen = 0;
    size_t i = 0;
    auto space = [](char c) { return c == ' ' || c == '\t'; };
    while (i < limit && args[i]) {
        if (space(args[i])) { ++i; continue; }
        const size_t start = i;
        while (i < limit && args[i] && !space(args[i])) ++i;
        if (i == limit) return false;
        auto matches = [&](const char *s, bool key) {
            size_t n = start;
            while (n < i && *s && args[n] == *s) { ++n; ++s; }
            return !*s && (n == i || (key && args[n] == '='));
        };
        if (matches("polarispro_own", true) || matches("polarispro_hw", true) ||
            matches("polarispro_sdma1_write", true)) return false;
        unsigned bit = 0;
        if (matches("pci-dev-mapper", true)) {
            if (!matches("pci-dev-mapper=1002:67df", false)) return false;
            bit = 1;
        } else if (matches("polarispro_map_probe", true)) {
            if (!matches("polarispro_map_probe=1", false)) return false;
            bit = 2;
        }
        if (seen & bit) return false;
        seen |= bit;
    }
    return i < limit && seen == 3;
}
