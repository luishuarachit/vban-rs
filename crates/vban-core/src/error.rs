//! VBAN protocol error types.

use std::fmt;
use std::io;

/// Errors that can occur during VBAN protocol parsing and communication.
#[derive(Debug)]
pub enum VbanError {
    /// Packet is shorter than the minimum header size (28 bytes).
    TooShort,
    /// Packet does not start with the `VBAN` magic bytes.
    InvalidMagic,
    /// Stream name contains invalid UTF-8 or is empty.
    InvalidStreamName,
    /// Stream name exceeds the 16-byte maximum.
    StreamNameTooLong,
    /// BPS index is out of the valid range.
    InvalidBpsIndex,
    /// No Voicemeeter server is available.
    NoServer,
    /// The parameter name is not recognized.
    UnknownParameter,
    /// An unexpected internal error occurred.
    Unexpected,
    /// An I/O error occurred, preserving the original `io::ErrorKind`.
    IoError(io::Error),
}

impl Clone for VbanError {
    fn clone(&self) -> Self {
        match self {
            Self::TooShort => Self::TooShort,
            Self::InvalidMagic => Self::InvalidMagic,
            Self::InvalidStreamName => Self::InvalidStreamName,
            Self::StreamNameTooLong => Self::StreamNameTooLong,
            Self::InvalidBpsIndex => Self::InvalidBpsIndex,
            Self::NoServer => Self::NoServer,
            Self::UnknownParameter => Self::UnknownParameter,
            Self::Unexpected => Self::Unexpected,
            Self::IoError(e) => Self::IoError(io::Error::new(e.kind(), e.to_string())),
        }
    }
}

impl PartialEq for VbanError {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::TooShort, Self::TooShort) => true,
            (Self::InvalidMagic, Self::InvalidMagic) => true,
            (Self::InvalidStreamName, Self::InvalidStreamName) => true,
            (Self::StreamNameTooLong, Self::StreamNameTooLong) => true,
            (Self::InvalidBpsIndex, Self::InvalidBpsIndex) => true,
            (Self::NoServer, Self::NoServer) => true,
            (Self::UnknownParameter, Self::UnknownParameter) => true,
            (Self::Unexpected, Self::Unexpected) => true,
            (Self::IoError(a), Self::IoError(b)) => a.kind() == b.kind(),
            _ => false,
        }
    }
}

impl Eq for VbanError {}

impl fmt::Display for VbanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => write!(f, "packet too short"),
            Self::InvalidMagic => write!(f, "invalid VBAN magic bytes"),
            Self::InvalidStreamName => write!(f, "invalid stream name"),
            Self::StreamNameTooLong => write!(f, "stream name exceeds 16 characters"),
            Self::InvalidBpsIndex => write!(f, "invalid BPS index"),
            Self::NoServer => write!(f, "no server"),
            Self::UnknownParameter => write!(f, "unknown parameter"),
            Self::Unexpected => write!(f, "unexpected error"),
            Self::IoError(e) => write!(f, "I/O error ({:?}): {}", e.kind(), e),
        }
    }
}

impl std::error::Error for VbanError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IoError(e) => Some(e),
            _ => None,
        }
    }
}
