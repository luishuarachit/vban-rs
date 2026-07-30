//! VBAN packet header — 28-byte builder, parser, and byte serialisation.

use crate::protocol::SubProtocol;
use crate::stream_name::StreamName;
use crate::stream_type::StreamType;
use crate::VbanError;

/// Size of a VBAN packet header in bytes.
pub const HEADER_SIZE: usize = 28;

/// Magic bytes that identify a VBAN packet.
pub const MAGIC: &[u8; 4] = b"VBAN";

/// A 28-byte VBAN packet header.
///
/// Can be built manually or parsed from raw bytes via [`VbanHeader::parse`].
/// The default constructor [`VbanHeader::new`] creates a TEXT header with UTF-8
/// encoding, channel 0, and frame counter 0.
///
/// The `sr_byte` field stores the full SR byte. Only the lower 5 bits (BPS
/// index) are used from this field at serialization time; the upper 3 bits
/// (sub-protocol) are always derived from `sub_protocol` to maintain
/// consistency.
#[derive(Debug, Clone)]
pub struct VbanHeader {
    /// Sub-protocol identifier (Audio, Serial, Text, Service). The upper 3 bits
    /// of the SR byte are always derived from this field at serialization time.
    pub sub_protocol: SubProtocol,
    /// Raw SR byte — lower 5 bits are BPS index. Upper 3 bits are ignored at
    /// serialization time (derived from `sub_protocol` instead).
    pub sr_byte: u8,
    /// Stores the raw protocol `nb_sample` value — actual count = value + 1.
    /// (0 = 1 sample, 255 = 256 samples).
    pub nb_sample: u8,
    /// Stores the raw protocol `nb_channel` value — actual count = value + 1.
    /// (0 = 1 channel, 255 = 256 channels).
    pub nb_channel: u8,
    /// Format byte — bit depth (bits 0-1), sub-frame (bits 2-3).
    pub format: u8,
    /// Stream name (up to 16 bytes, null-padded).
    pub stream_name: StreamName,
    /// Frame counter — wraps at u32::MAX.
    pub frame_counter: u32,
}

impl VbanHeader {
    /// Create a new TEXT header with default values.
    ///
    /// The resulting header has:
    /// - Sub-protocol: [`SubProtocol::Text`]
    /// - BPS index: 0 (combined with `0x40` for TEXT)
    /// - Samples: 0
    /// - Channels: 0
    /// - Format: [`StreamType::Utf8`]
    /// - Frame counter: 0
    pub fn new(stream_name: StreamName) -> Self {
        Self {
            sub_protocol: SubProtocol::Text,
            sr_byte: SubProtocol::Text as u8,
            nb_sample: 0,
            nb_channel: 0,
            format: StreamType::Utf8 as u8,
            stream_name,
            frame_counter: 0,
        }
    }

    /// Parse a `VbanHeader` from a byte slice.
    ///
    /// Returns `Err(VbanError::TooShort)` if the slice is shorter than
    /// [`HEADER_SIZE`], or `Err(VbanError::InvalidMagic)` if the first
    /// four bytes are not `b"VBAN"`.
    pub fn parse(data: &[u8]) -> Result<Self, VbanError> {
        if data.len() < HEADER_SIZE {
            return Err(VbanError::TooShort);
        }
        if &data[0..4] != MAGIC {
            return Err(VbanError::InvalidMagic);
        }

        let sr_byte = data[4];
        let sub_protocol = SubProtocol::from_byte(sr_byte).ok_or(VbanError::InvalidMagic)?;

        let stream_name_bytes = &data[8..24];
        let name_len = stream_name_bytes.iter().position(|&b| b == 0).unwrap_or(16);
        let name_str = std::str::from_utf8(&stream_name_bytes[..name_len])
            .map_err(|_| VbanError::InvalidStreamName)?;
        let stream_name = StreamName::new(name_str)?;

        let frame_counter = u32::from_le_bytes([data[24], data[25], data[26], data[27]]);

        Ok(Self {
            sub_protocol,
            sr_byte,
            nb_sample: data[5],
            nb_channel: data[6],
            format: data[7],
            stream_name,
            frame_counter,
        })
    }

    /// Serialise the header into a 28-byte array.
    ///
    /// The upper 3 bits of the SR byte are always derived from
    /// `sub_protocol` to maintain consistency between the two fields.
    pub fn to_bytes(&self) -> [u8; HEADER_SIZE] {
        let mut buf = [0u8; HEADER_SIZE];
        buf[0..4].copy_from_slice(MAGIC);
        buf[4] = (self.sr_byte & !SubProtocol::MASK) | (self.sub_protocol as u8);
        buf[5] = self.nb_sample;
        buf[6] = self.nb_channel;
        buf[7] = self.format;
        buf[8..24].copy_from_slice(self.stream_name.as_bytes());
        buf[24..28].copy_from_slice(&self.frame_counter.to_le_bytes());
        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream_name::StreamName;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn round_trip_any_header(name in "[a-zA-Z0-9_]{1,16}", fc: u32, bps in 0u8..32u8, ns: u8, nc: u8, fmt: u8) {
            let stream = StreamName::new(&name).unwrap();
            let mut hdr = VbanHeader::new(stream);
            hdr.frame_counter = fc;
            hdr.sr_byte = bps; // lower 5 bits = BPS index
            hdr.nb_sample = ns;
            hdr.nb_channel = nc;
            hdr.format = fmt;
            let bytes = hdr.to_bytes();
            let parsed = VbanHeader::parse(&bytes).unwrap();
            // sr_byte upper 3 bits derived from sub_protocol at serialization
            assert_eq!(parsed.sr_byte & 0x1F, bps, "BPS index mismatch");
            assert_eq!(parsed.sub_protocol, hdr.sub_protocol, "sub_protocol mismatch");
            assert_eq!(parsed.nb_sample, ns);
            assert_eq!(parsed.nb_channel, nc);
            assert_eq!(parsed.format, fmt);
            assert_eq!(parsed.frame_counter, fc);
        }
    }

    #[test]
    fn new_creates_text_header() {
        let name = StreamName::new("Command1").unwrap();
        let h = VbanHeader::new(name.clone());
        assert_eq!(h.sub_protocol, SubProtocol::Text);
        assert_eq!(h.stream_name, name);
        assert_eq!(h.nb_sample, 0);
        assert_eq!(h.nb_channel, 0);
        assert_eq!(h.format, StreamType::Utf8 as u8);
    }

    #[test]
    fn to_bytes_has_vban_magic() {
        let name = StreamName::new("Test").unwrap();
        let h = VbanHeader::new(name);
        let bytes = h.to_bytes();
        assert_eq!(&bytes[0..4], b"VBAN");
        assert_eq!(bytes.len(), HEADER_SIZE);
    }

    #[test]
    fn parse_valid_header() {
        let name = StreamName::new("Stream1").unwrap();
        let h = VbanHeader::new(name);
        let bytes = h.to_bytes();
        let parsed = VbanHeader::parse(&bytes).unwrap();
        assert_eq!(parsed.sub_protocol, h.sub_protocol);
        assert_eq!(parsed.stream_name.as_str(), "Stream1");
        assert_eq!(parsed.frame_counter, 0);
    }

    #[test]
    fn parse_too_short() {
        let err = VbanHeader::parse(b"VBAN").unwrap_err();
        assert_eq!(err, VbanError::TooShort);
    }

    #[test]
    fn parse_invalid_magic() {
        let err = VbanHeader::parse(b"XXXX\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00").unwrap_err();
        assert_eq!(err, VbanError::InvalidMagic);
    }

    #[test]
    fn to_bytes_round_trip_uses_little_endian_frame_counter() {
        let name = StreamName::new("Test").unwrap();
        let mut h = VbanHeader::new(name);
        h.frame_counter = 0xDEAD_BEEF;
        let bytes = h.to_bytes();
        let parsed = VbanHeader::parse(&bytes).unwrap();
        assert_eq!(parsed.frame_counter, 0xDEAD_BEEF);
    }
}
