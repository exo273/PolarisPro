// SPDX-License-Identifier: GPL-3.0-only
#include "Lifetime.h"
#include <cassert>
#include <thread>

int main() {
    ProbeLifetime stopped{};
    assert(stopped.tryStop());
    assert(!stopped.tryRun());
    ProbeLifetime started{};
    assert(started.tryRun());
    assert(!started.tryRun());
    assert(!started.tryStop());
    for (int i = 0; i < 100; ++i) {
        ProbeLifetime raced{};
        bool ran = false;
        std::thread runner([&] { ran = raced.tryRun(); });
        const bool stopped = raced.tryStop();
        runner.join();
        assert(ran != stopped);
    }
}
