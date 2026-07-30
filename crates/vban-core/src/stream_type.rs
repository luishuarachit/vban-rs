//! TEXT stream encoding types.

/// Encoding used for the payload of a TEXT sub-protocol packet.
///
/// Encoded in the format byte (header offset 7) when the sub-protocol is
/// [`crate::protocol::SubProtocol::Text`].
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StreamType {
    /// 8-bit ASCII encoding.
    Ascii = 0x00,
    /// UTF-8 encoding.
    Utf8 = 0x10,
    /// Wide character (UTF-16) encoding.
    WChar = 0x20,
}

impl StreamType {
    /// Bit-mask to isolate the stream type field from the format byte.
    pub const MASK: u8 = 0x30;

    /// Extract a `StreamType` from a raw format byte.
    ///
    /// Returns `None` if the masked value does not match a known variant.
    pub fn from_byte(b: u8) -> Option<Self> {
        match b & Self::MASK {
            0x00 => Some(Self::Ascii),
            0x10 => Some(Self::Utf8),
            0x20 => Some(Self::WChar),
            _ => None,
        }
    }
}

impl TryFrom<u8> for StreamType {
    type Error = crate::VbanError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_byte(value).ok_or(crate::VbanError::Unexpected)
    }
}
