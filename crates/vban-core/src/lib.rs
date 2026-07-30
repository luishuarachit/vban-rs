#![deny(missing_docs)]

//! Protocol foundations for the VBAN protocol suite.
//!
//! This crate defines the immutable "what is a VBAN packet" layer with
//! zero external dependencies. It provides header build/parse, protocol
//! enums, shared traits, and error types consumed by all other crates.

pub mod error;
pub mod frame_counter;
pub mod header;
pub mod protocol;
pub mod service;
pub mod sr;
pub mod stream_name;
pub mod stream_type;
pub mod traits;

pub use error::VbanError;

/// Maximum size of a UDP datagram payload (64 KiB).
pub const MAX_UDP_PAYLOAD: usize = 65535;
pub use frame_counter::FrameCounter;
pub use header::{VbanHeader, HEADER_SIZE, MAGIC};
pub use protocol::SubProtocol;
pub use service::ServiceType;
pub use sr::{bps_to_index, index_to_bps, BPS_OPTIONS};
pub use stream_name::{StreamName, STREAM_NAME_MAX_LENGTH};
pub use stream_type::StreamType;
pub use traits::{PacketDispatcher, ProtocolEvent, ProtocolHandler, VbanSocket};
