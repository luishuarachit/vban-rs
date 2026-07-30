//! Rate limiter for VBAN command throttling.

use std::time::{Duration, Instant};

/// Enforces a minimum interval between successive operations.
///
/// Voicemeeter drops packets that arrive faster than ~20 ms apart.
/// The rate limiter sleeps the current thread for the remaining
/// duration when `wait_if_needed` is called too early.
pub struct RateLimiter {
    min_interval: Duration,
    last_send: Option<Instant>,
}

impl RateLimiter {
    /// Create a new rate limiter with the given minimum interval.
    pub fn new(min_interval: Duration) -> Self {
        Self {
            min_interval,
            last_send: None,
        }
    }

    /// Block until the minimum interval has elapsed since the last call.
    ///
    /// The first call always returns immediately.
    pub fn wait_if_needed(&mut self) {
        if let Some(last) = self.last_send {
            let elapsed = last.elapsed();
            if elapsed < self.min_interval {
                std::thread::sleep(self.min_interval - elapsed);
            }
        }
        self.last_send = Some(Instant::now());
    }

    /// Non-blocking asynchronous version of [`wait_if_needed`](RateLimiter::wait_if_needed).
    ///
    /// Uses `tokio::time::sleep` instead of `std::thread::sleep` so it does not
    /// block a tokio worker thread.
    #[cfg(feature = "tokio")]
    pub async fn wait_if_needed_async(&mut self) {
        if let Some(last) = self.last_send {
            let elapsed = last.elapsed();
            if elapsed < self.min_interval {
                tokio::time::sleep(self.min_interval - elapsed).await;
            }
        }
        self.last_send = Some(Instant::now());
    }

    /// Reset the timer so the next call is not delayed.
    pub fn reset(&mut self) {
        self.last_send = None;
    }
}

impl Default for RateLimiter {
    /// Default minimum interval is 20 ms (Voicemeeter requirement).
    fn default() -> Self {
        Self::new(Duration::from_millis(20))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn first_call_returns_immediately() {
        let mut rl = RateLimiter::new(Duration::from_millis(100));
        let start = Instant::now();
        rl.wait_if_needed();
        assert!(start.elapsed() < Duration::from_millis(10));
    }

    #[test]
    fn second_call_waits() {
        let mut rl = RateLimiter::new(Duration::from_millis(50));
        rl.wait_if_needed();
        let start = Instant::now();
        rl.wait_if_needed();
        assert!(start.elapsed() >= Duration::from_millis(40));
    }

    #[test]
    fn reset_clears_timer() {
        let mut rl = RateLimiter::new(Duration::from_millis(100));
        rl.wait_if_needed();
        rl.reset();
        let start = Instant::now();
        rl.wait_if_needed();
        assert!(start.elapsed() < Duration::from_millis(10));
    }
}
