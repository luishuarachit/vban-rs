#![deny(missing_docs)]

//! UDP transport and rate limiting for VBAN.
//!
//! Provides the concrete [`UdpTransport`] (implements [`VbanSocket`](vban_core::traits::VbanSocket)) and
//! [`RateLimiter`] used by higher-level protocol crates.

pub mod rate_limiter;
pub mod udp;

#[cfg(feature = "tokio")]
pub mod async_udp;

pub use rate_limiter::RateLimiter;
pub use udp::UdpTransport;

#[cfg(feature = "tokio")]
pub use async_udp::AsyncUdpTransport;
