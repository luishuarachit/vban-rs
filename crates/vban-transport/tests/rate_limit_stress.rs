use std::time::Instant;
use vban_transport::RateLimiter;

#[test]
fn rate_limiter_allows_one_call() {
    let mut rl = RateLimiter::default();
    let start = Instant::now();
    rl.wait_if_needed();
    let elapsed = start.elapsed();
    assert!(elapsed.as_millis() < 5);
}

#[test]
fn rate_limiter_blocks_rapid_calls() {
    let mut rl = RateLimiter::default();
    rl.wait_if_needed();
    let start = Instant::now();
    rl.wait_if_needed();
    let elapsed = start.elapsed();
    assert!(elapsed.as_millis() >= 15);
}

#[test]
fn rate_limiter_reset_clears_timer() {
    let mut rl = RateLimiter::default();
    rl.wait_if_needed();
    rl.reset();
    let start = Instant::now();
    rl.wait_if_needed();
    let elapsed = start.elapsed();
    assert!(elapsed.as_millis() < 5);
}

#[test]
fn rate_limiter_custom_interval() {
    let mut rl = RateLimiter::new(std::time::Duration::from_millis(5));
    rl.wait_if_needed();
    let start = Instant::now();
    rl.wait_if_needed();
    let elapsed = start.elapsed();
    assert!(elapsed.as_millis() >= 3);
}

#[test]
fn rate_limiter_1000_calls() {
    let mut rl = RateLimiter::default();
    let start = Instant::now();
    for _ in 0..1000 {
        rl.wait_if_needed();
    }
    let total = start.elapsed();
    assert!(total.as_secs() >= 19, "too fast: {}s", total.as_secs());
    assert!(total.as_secs() < 60);
}
