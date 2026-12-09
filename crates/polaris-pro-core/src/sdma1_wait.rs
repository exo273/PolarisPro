// SPDX-License-Identifier: GPL-3.0-only

use core::sync::atomic::{AtomicU32, Ordering};

#[derive(Debug, PartialEq, Eq)]
pub enum WaitError {
    InvalidSequence,
    Timeout,
}

/// Waits for a submission's fence in CPU-accessible RAM, not a PCIe BAR.
///
/// The caller must clear the fence before submission, use a nonzero sequence
/// unique to this submission, and keep the backing memory valid. A real DMA
/// adapter must establish coherent CPU visibility and isolation separately.
/// `now` must be a host monotonic clock in the same units as `deadline`.
/// Neither success nor timeout proves that DMA has stopped.
pub fn wait_host_fence(
    fence: &AtomicU32,
    expected: u32,
    deadline: u64,
    mut now: impl FnMut() -> u64,
) -> Result<(), WaitError> {
    if expected == 0 {
        return Err(WaitError::InvalidSequence);
    }
    loop {
        let observed = fence.load(Ordering::Acquire);
        if now() >= deadline {
            return Err(WaitError::Timeout);
        }
        if observed == expected {
            return Ok(());
        }
        core::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn missing_fence_expires_without_device_access() {
        let fence = AtomicU32::new(6);
        let mut clock = [100, 109, 110].into_iter();
        assert_eq!(
            wait_host_fence(&fence, 7, 110, || clock.next().unwrap()),
            Err(WaitError::Timeout)
        );
    }

    #[test]
    fn accepts_fresh_fence_before_deadline() {
        let fence = AtomicU32::new(6);
        let mut now = 100;
        assert_eq!(
            wait_host_fence(&fence, 7, 110, || {
                now += 1;
                if now == 103 {
                    fence.store(7, Ordering::Release);
                }
                now
            }),
            Ok(())
        );
    }

    #[test]
    fn late_fence_and_zero_epoch_do_not_pass() {
        let fence = AtomicU32::new(7);
        assert_eq!(
            wait_host_fence(&fence, 7, 110, || 110),
            Err(WaitError::Timeout)
        );
        assert_eq!(
            wait_host_fence(&AtomicU32::new(0), 0, 110, || 100),
            Err(WaitError::InvalidSequence)
        );
    }
}
