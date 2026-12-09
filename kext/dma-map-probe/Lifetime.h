// SPDX-License-Identifier: GPL-3.0-only
#pragma once

class ProbeLifetime {
    enum : unsigned { Ready, Consumed, Stopped };
    unsigned state_ = Ready;

    bool transition(unsigned next) {
        unsigned expected = Ready;
        return __atomic_compare_exchange_n(&state_, &expected, next, false,
                                           __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE);
    }

public:
    bool tryRun() { return transition(Consumed); }
    bool tryStop() { return transition(Stopped); }
};
