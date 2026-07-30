#![deny(missing_docs)]

//! VBAN Audio protocol — PCM stream send/receive over UDP.
//!
//! Provides [`VbanAudioPacket`] for building and parsing VBAN Audio packets
//! with 8/16/24/32-bit float samples, 1–256 channels, and 1–256 samples per
//! frame.

pub mod client;
pub mod format;
pub mod packet;

pub use client::AudioClient;
pub use format::{AudioBitDepth, AudioSubFrame};
pub use packet::{audio_sr_to_index, index_to_audio_sr, VbanAudioPacket, AUDIO_SR_TABLE};
