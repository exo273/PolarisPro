// SPDX-License-Identifier: GPL-3.0-only
#include "Lifecycle.h"
#include <cassert>

struct Service {
    bool lockable = true;
    bool locked = false;
    unsigned refs = 0;
    void retain() { ++refs; }
    void release() { assert(refs && !locked); --refs; }
    bool lockForArbitration(bool required) {
        assert(!required && !locked);
        return locked = lockable;
    }
    void unlockForArbitration() {
        assert(locked);
        locked = false;
    }
};

int main() {
    DmaHandoffGate gate;
    assert(gate.canProbe());
    assert(gate.canTerminate());
    gate.quarantine();
    assert(!gate.canProbe());
    assert(!gate.canTerminate());

    DmaHandoffGate retiring;
    assert(retiring.beginTermination());
    assert(!retiring.canProbe());
    assert(retiring.canTerminate());
    assert(!gate.beginTermination());

    ProviderPowerGate detached;
    detached.detach();
    detached.transitionFinished(true);
    assert(!detached.allowsPreflight());
    ProviderPowerGate power;
    assert(!power.allowsPreflight());
    power.transitionFinished(true);
    assert(power.allowsPreflight());
    power.transitionStarted();
    assert(!power.allowsPreflight());
    power.transitionFinished(false);
    assert(!power.allowsPreflight());
    power.transitionFinished(true);
    assert(power.allowsPreflight());
    assert(mayMapForProbe(true));
    assert(!mayMapForProbe(false));
    Service provider, first, second;
    using Lease = ArbitrationLease<Service, 3>;
    {
        Lease lease;
        assert(lease.capture(&provider));
        assert(lease.capture(&first));
        assert(lease.capture(&second));
        assert(lease.lockAll());
        assert(provider.locked && first.locked && second.locked);
    }
    assert(!provider.locked && !first.locked && !second.locked);
    second.lockable = false;
    {
        Lease lease;
        assert(lease.capture(&provider));
        assert(lease.capture(&first));
        assert(!lease.lockAll());
        assert(lease.capture(&second));
        assert(!lease.lockAll());
    }
    assert(!provider.locked && !first.locked && !second.locked);
    assert(!provider.refs && !first.refs && !second.refs);
}
