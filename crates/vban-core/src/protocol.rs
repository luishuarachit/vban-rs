//! VBAN sub-protocol identifiers.

/// Identifies the sub-protocol carried by a VBAN packet.
///
/// The sub-protocol is encoded in the upper 3 bits of the SR byte
/// (header offset 4). Use [`from_byte`](SubProtocol::from_byte) to
/// extract it from a raw header byte.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubProtocol {
    /// Audio PCM stream (0x00).
    Audio = 0x00,
    /// Serial data / MIDI (0x20).
    Serial = 0x20,
    /// TEXT commands (0x40).
    Text = 0x40,
    /// Service protocol — PING/PONG, RT registration (0x60).
    Service = 0x60,
}

impl SubProtocol {
    /// Bit-mask to isolate the sub-protocol field from the SR byte.
    pub const MASK: u8 = 0xE0;

    /// Extract a `SubProtocol` from a raw SR byte.
    ///
    /// Returns `None` if the masked value does not match a known variant.
    pub fn from_byte(b: u8) -> Option<Self> {
        match b & Self::MASK {
            0x00 => Some(Self::Audio),
            0x20 => Some(Self::Serial),
            0x40 => Some(Self::Text),
            0x60 => Some(Self::Service),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_byte_audio() {
        assert_eq!(SubProtocol::from_byte(0x00), Some(SubProtocol::Audio));
        assert_eq!(SubProtocol::from_byte(0x01), Some(SubProtocol::Audio));
        assert_eq!(SubProtocol::from_byte(0x1F), Some(SubProtocol::Audio));
    }

    #[test]
    fn from_byte_serial() {
        assert_eq!(SubProtocol::from_byte(0x20), Some(SubProtocol::Serial));
    }

    #[test]
    fn from_byte_text() {
        assert_eq!(SubProtocol::from_byte(0x40), Some(SubProtocol::Text));
        assert_eq!(SubProtocol::from_byte(0x5F), Some(SubProtocol::Text));
    }

    #[test]
    fn from_byte_service() {
        assert_eq!(SubProtocol::from_byte(0x60), Some(SubProtocol::Service));
    }

    #[test]
    fn from_byte_unknown() {
        assert_eq!(SubProtocol::from_byte(0x80), None);
        assert_eq!(SubProtocol::from_byte(0xE0), None);
    }

    #[test]
    fn mask_isolates_upper_bits() {
        for byte in 0..=0xFFu8 {
            if let Some(sp) = SubProtocol::from_byte(byte) {
                assert_eq!(sp as u8, byte & SubProtocol::MASK);
            }
        }
    }
}
