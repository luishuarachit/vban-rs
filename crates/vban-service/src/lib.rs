#![deny(missing_docs)]

//! High-level Voicemeeter client orchestration.
//!
//! [`VmClient`] is the entry point for Rust-native consumers. It composes
//! TEXT command sending and RT state mirroring into a unified API with
//! typed strip, bus, and recorder abstractions.

pub mod bus;
pub mod client;
pub mod command;
pub mod kinds;
pub mod recorder;
pub mod strip;

pub use bus::Bus;
pub use client::parse_param_name;
pub use client::VmClient;
pub use command::CommandClient;
pub use kinds::{KindId, KindLayout};
pub use recorder::Recorder;
pub use strip::Strip;

// Intentional facade re-exports.
//
// vban-service is the single dependency of vban-ffi. These re-exports let
// vban-ffi (and other consumers) access types from vban-core, vban-rt,
// vban-audio, and vban-midi without depending on each sub-crate directly.
// This is an intentional exception to the "transitive dependency" antipattern
// rule — no other crate may use this pattern.
pub use vban_audio::AudioBitDepth;
pub use vban_audio::VbanAudioPacket;
pub use vban_core::ServiceType;
pub use vban_core::StreamName;
pub use vban_core::SubProtocol;
pub use vban_core::HEADER_SIZE;
pub use vban_core::MAGIC;
pub use vban_midi::VbanMidiPacket;
pub use vban_rt::VbanRtPacketNbs0;
pub use vban_rt::VoicemeeterState;
