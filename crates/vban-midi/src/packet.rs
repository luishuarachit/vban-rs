//! VBAN MIDI (Serial) packet building and parsing.

use vban_core::header::{HEADER_SIZE, MAGIC};
use vban_core::protocol::SubProtocol;
use vban_core::stream_name::StreamName;
use vban_core::VbanError;

/// Maximum MIDI message size recommended by the VBAN spec.
pub const MAX_MIDI_MESSAGE: usize = 1024;

/// A VBAN MIDI packet, wrapping raw MIDI bytes.
///
/// MIDI messages are sent over the VBAN Serial sub-protocol.
/// Typical messages are 1–3 bytes (status + 1-2 data bytes).
#[derive(Debug, Clone)]
pub struct VbanMidiPacket {
    /// Stream name identifying this MIDI stream.
    pub stream_name: StreamName,
    /// MIDI channel (0-15).
    pub channel: u8,
    /// Raw MIDI message bytes.
    pub data: Vec<u8>,
}

impl VbanMidiPacket {
    /// Create a new MIDI packet with the given raw MIDI bytes.
    pub fn new(stream_name: StreamName, channel: u8, data: Vec<u8>) -> Self {
        Self {
            stream_name,
            channel,
            data,
        }
    }

    /// Serialize into a complete VBAN datagram (header + payload).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(HEADER_SIZE + self.data.len());

        let sr_byte = SubProtocol::Serial as u8; // bps_index = 0
        let format = 0x00; // ASCII / raw bytes

        buf.extend_from_slice(MAGIC);
        buf.push(sr_byte);
        buf.push(0); // nb_sample = 0
        buf.push(self.channel);
        buf.push(format);
        buf.extend_from_slice(self.stream_name.as_bytes());
        buf.extend_from_slice(&[0u8; 4]); // frame counter placeholder
        buf.extend_from_slice(&self.data);

        buf
    }

    /// Parse a VBAN MIDI packet from a full datagram.
    pub fn parse(data: &[u8]) -> Result<Self, VbanError> {
        if data.len() < HEADER_SIZE {
            return Err(VbanError::TooShort);
        }
        if &data[0..4] != MAGIC {
            return Err(VbanError::InvalidMagic);
        }

        let sr_byte = data[4];
        let proto = SubProtocol::from_byte(sr_byte);
        if proto != Some(SubProtocol::Serial) {
            return Err(VbanError::InvalidMagic);
        }

        let channel = data[6];

        let stream_name_bytes = &data[8..24];
        let name_len = stream_name_bytes.iter().position(|&b| b == 0).unwrap_or(16);
        let name_str = std::str::from_utf8(&stream_name_bytes[..name_len])
            .map_err(|_| VbanError::InvalidStreamName)?;
        let stream_name = StreamName::new(name_str).map_err(|_| VbanError::InvalidStreamName)?;

        let payload = data[HEADER_SIZE..].to_vec();

        Ok(Self {
            stream_name,
            channel,
            data: payload,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn round_trip_any_midi(msg in proptest::collection::vec(any::<u8>(), 1..10)) {
            let name = StreamName::new("MIDI").unwrap();
            let pkt = VbanMidiPacket::new(name, 0, msg.clone());
            let bytes = pkt.to_bytes();
            let parsed = VbanMidiPacket::parse(&bytes).unwrap();
            assert_eq!(parsed.data, msg);
            assert_eq!(parsed.stream_name.as_str(), "MIDI");
        }
    }

    #[test]
    fn round_trip_note_on() {
        let name = StreamName::new("MIDI1").unwrap();
        // Note On: status 0x90, note 60, velocity 100
        let msg = vec![0x90, 60, 100];
        let pkt = VbanMidiPacket::new(name, 0, msg.clone());
        let bytes = pkt.to_bytes();
        let parsed = VbanMidiPacket::parse(&bytes).unwrap();
        assert_eq!(parsed.data, msg);
    }

    #[test]
    fn round_trip_control_change() {
        let name = StreamName::new("Ctrl").unwrap();
        // Control Change: status 0xB0, controller 7, value 127
        let msg = vec![0xB0, 7, 127];
        let pkt = VbanMidiPacket::new(name, 0, msg.clone());
        let bytes = pkt.to_bytes();
        let parsed = VbanMidiPacket::parse(&bytes).unwrap();
        assert_eq!(parsed.data, msg);
        assert_eq!(parsed.stream_name.as_str(), "Ctrl");
    }

    #[test]
    fn parse_too_short() {
        let err = VbanMidiPacket::parse(b"VBAN\x00").unwrap_err();
        assert_eq!(err, VbanError::TooShort);
    }

    #[test]
    fn parse_invalid_protocol() {
        let mut buf = [0u8; 32];
        buf[0..4].copy_from_slice(b"VBAN");
        buf[4] = SubProtocol::Text as u8; // wrong protocol
        let err = VbanMidiPacket::parse(&buf).unwrap_err();
        assert_eq!(err, VbanError::InvalidMagic);
    }
}
