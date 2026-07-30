//! Service sub-protocol command types.

/// Identifies the kind of service packet (PING/PONG, RT register, etc.).
///
/// Used in the NBC byte (header offset 6) when the sub-protocol is
/// [`Service protocol`](crate::protocol::SubProtocol::Service). Both PING and PONG share the same byte value
/// (0); the packet direction differentiates them.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ServiceType {
    /// PING request or PONG response (same value 0; direction distinguishes them).
    PingPong = 0x00,
    /// UTF-8 chat message.
    ChatUtf8 = 0x01,
    /// RT packet subscription request.
    RtPacketRegister = 0x20,
    /// RT packet data.
    RtPacket = 0x21,
    /// Matrix request reply.
    RequestReply = 0x02,
    /// Function reply (RTPacket reply).
    FnctReply = 0x80,
}

impl ServiceType {
    /// Bit-mask to isolate the service type field from the NBC byte.
    pub const MASK: u8 = 0xFF;

    /// Extract a `ServiceType` from a raw NBC byte.
    ///
    /// Returns `None` if the value does not match a known variant.
    pub fn from_byte(b: u8) -> Option<Self> {
        match b {
            0x00 => Some(Self::PingPong),
            0x01 => Some(Self::ChatUtf8),
            0x20 => Some(Self::RtPacketRegister),
            0x21 => Some(Self::RtPacket),
            0x02 => Some(Self::RequestReply),
            0x80 => Some(Self::FnctReply),
            _ => None,
        }
    }
}

impl TryFrom<u8> for ServiceType {
    type Error = crate::VbanError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_byte(value).ok_or(crate::VbanError::Unexpected)
    }
}
