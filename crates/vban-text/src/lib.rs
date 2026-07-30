#![deny(missing_docs)]

//! VBAN TEXT command sending over UDP.
//!
//! Provides [`TextClient`] for sending parameter commands to Voicemeeter
//! and [`ScriptBuilder`] for composing multi-parameter scripts.

pub mod client;
pub mod script;

pub use client::TextClient;
pub use script::ScriptBuilder;
