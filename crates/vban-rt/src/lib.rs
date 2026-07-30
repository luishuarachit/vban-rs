#![deny(missing_docs)]

//! VBAN RT (real-time) packet reception and state mirroring.
//!
//! Provides [`RtClient`] for subscribing to Voicemeeter's real-time data
//! stream, parsing NBS0 (levels/states/labels) and NBS1 (EQ/comp/gate)
//! packets, and maintaining a thread-safe [`VoicemeeterState`] mirror.

pub mod client;
pub mod events;
pub mod nbs0;
pub mod nbs1;
pub mod state;
pub mod subscription;

pub use client::RtClient;
pub use events::EventDispatcher;
pub use nbs0::VbanRtPacketNbs0;
pub use nbs1::{VbanRtPacketNbs1, VbanVMParamStrip, VMPARAMSTRIP_SIZE};
pub use state::VoicemeeterState;
pub use subscription::SubscriptionHeartbeat;
