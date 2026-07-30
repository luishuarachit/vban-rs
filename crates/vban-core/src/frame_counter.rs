//! Atomic frame counter for VBAN packets.

use std::sync::atomic::{AtomicU32, Ordering};

/// Thread-safe frame counter that wraps on overflow (per VBAN spec).
///
/// Each VBAN packet carries a 32-bit frame counter. The counter silently
/// wraps to 0 after reaching `u32::MAX`.
#[derive(Debug)]
pub struct FrameCounter(AtomicU32);

impl FrameCounter {
    /// Create a new counter starting at 0.
    pub const fn new() -> Self {
        Self(AtomicU32::new(0))
    }
}

impl Default for FrameCounter {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameCounter {
    /// Read the current counter value.
    pub fn get(&self) -> u32 {
        self.0.load(Ordering::Relaxed)
    }

    /// Atomically increment the counter and return the **previous** value.
    ///
    /// The counter wraps from `u32::MAX` to 0.
    pub fn bump(&self) -> u32 {
        self.0.fetch_add(1, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn bump_returns_old(start: u32) {
            let fc = FrameCounter::new();
            fc.0.store(start, Ordering::Relaxed);
            let prev = fc.bump();
            assert_eq!(prev, start);
            let expected = start.wrapping_add(1);
            assert_eq!(fc.get(), expected);
        }
    }

    #[test]
    fn starts_at_zero() {
        let fc = FrameCounter::new();
        assert_eq!(fc.get(), 0);
    }

    #[test]
    fn bump_returns_previous() {
        let fc = FrameCounter::new();
        assert_eq!(fc.bump(), 0);
        assert_eq!(fc.bump(), 1);
        assert_eq!(fc.bump(), 2);
    }

    #[test]
    fn wraps_at_max() {
        let fc = FrameCounter::new();
        fc.0.store(u32::MAX, Ordering::Relaxed);
        assert_eq!(fc.bump(), u32::MAX);
        assert_eq!(fc.get(), 0);
    }
}
