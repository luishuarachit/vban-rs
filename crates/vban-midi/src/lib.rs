#![deny(missing_docs)]

//! VBAN MIDI (Serial) protocol — send and receive MIDI messages over UDP.
//!
//! MIDI messages are transmitted over the VBAN Serial sub-protocol.
//! Provides [`VbanMidiPacket`] for building and parsing raw MIDI byte
//! streams.

pub mod client;
pub mod packet;

pub use client::MidiClient;
pub use packet::VbanMidiPacket;
