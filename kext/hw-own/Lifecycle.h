// SPDX-License-Identifier: GPL-3.0-only
#pragma once

// Write admission stays closed until provider power and DMA handoff are coordinated.
constexpr bool mayMapForProbe(bool readOnly) { return readOnly; }

class DmaHandoffGate {
    enum class State { Ready, Retiring, Quarantined };
    State state_ = State::Ready;

public:
    bool canProbe() const { return state_ == State::Ready; }
    bool canTerminate() const { return state_ != State::Quarantined; }
    bool beginTermination() {
        if (!canTerminate()) return false;
        state_ = State::Retiring;
        return true;
    }
    void quarantine() { state_ = State::Quarantined; }
};

class ProviderPowerGate {
    bool usable_ = false;
    bool detached_ = false;

public:
    void transitionStarted() { usable_ = false; }
    void transitionFinished(bool usable) { usable_ = usable; }
    void detach() { detached_ = true; usable_ = false; }
    bool allowsPreflight() const { return usable_ && !detached_; }
};

template <typename Service, unsigned Capacity>
class ArbitrationLease {
    Service *held_[Capacity]{};
    unsigned count_ = 0;
    unsigned locked_ = 0;

public:
    ArbitrationLease() = default;
    ArbitrationLease(const ArbitrationLease &) = delete;
    ArbitrationLease &operator=(const ArbitrationLease &) = delete;
    ~ArbitrationLease() {
        while (locked_) held_[--locked_]->unlockForArbitration();
        while (count_) held_[--count_]->release();
    }

    bool capture(Service *service) {
        if (!service || count_ == Capacity || locked_) return false;
        service->retain();
        held_[count_++] = service;
        return true;
    }

    bool lockAll() {
        if (locked_ || count_ != Capacity) return false;
        while (locked_ < count_) {
            if (!held_[locked_]->lockForArbitration(false)) return false;
            ++locked_;
        }
        return true;
    }

    Service *operator[](unsigned index) const { return held_[index]; }
};
