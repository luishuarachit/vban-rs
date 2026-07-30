//! NBS0 packet parser — strip/bus states, levels, gain layers, labels.

use vban_core::VbanError;

/// Size of a complete NBS0 RT packet body (after the 28-byte header).
pub const NBS0_BODY_SIZE: usize = 1384;

/// Parsed NBS0 RT packet data.
///
/// Each field stores raw byte slices for zero-copy access.
/// Use the accessor methods to read typed values.
#[derive(Debug, Clone)]
pub struct VbanRtPacketNbs0 {
    /// Voicemeeter type byte (1=Basic, 2=Banana, 3=Potato).
    pub voicemeeter_type: u8,
    /// Voicemeeter version as 4-byte array `[v1, v2, v3, v4]`.
    ///
    /// The packed integer can be reconstructed as:
    /// `(v[3] as i32) << 24 | (v[2] as i32) << 16 | (v[1] as i32) << 8 | v[0] as i32`
    /// which matches the convention from `VoicemeeterRemote.h`:
    /// `HIWORD(ver) = major.minor`, `LOWORD(ver) = release.build`.
    pub voicemeeter_version: [u8; 4],
    /// Sample rate in Hz.
    pub samplerate: u32,
    /// Input levels: 34 × int16 in dB*100.
    pub input_level_d100: [i16; 34],
    /// Output levels: 64 × int16 in dB*100.
    pub output_level_d100: [i16; 64],
    /// Strip state bitmasks: 8 × u32.
    pub strip_states: [u32; 8],
    /// Bus state bitmasks: 8 × u32.
    pub bus_states: [u32; 8],
    /// Gain layers 1-8: each 8 × int16 in dB*100.
    pub gain_layers: [[i16; 8]; 8],
    /// Bus gains: 8 × int16 in dB*100.
    pub bus_gains: [i16; 8],
    /// Strip labels: up to 8 null-terminated UTF-8 strings, 60 bytes each.
    pub strip_labels: [u8; 480],
    /// Bus labels: up to 8 null-terminated UTF-8 strings, 60 bytes each.
    pub bus_labels: [u8; 480],
}

impl VbanRtPacketNbs0 {
    /// Parse an NBS0 packet body starting at offset 28 of the full datagram.
    pub fn parse(data: &[u8]) -> Result<Self, VbanError> {
        if data.len() < NBS0_BODY_SIZE {
            return Err(VbanError::TooShort);
        }

        let mut input_level_d100 = [0i16; 34];
        for (i, chunk) in data[16..84].chunks(2).enumerate() {
            input_level_d100[i] = i16::from_le_bytes([chunk[0], chunk[1]]);
        }

        let mut output_level_d100 = [0i16; 64];
        for (i, chunk) in data[84..212].chunks(2).enumerate() {
            output_level_d100[i] = i16::from_le_bytes([chunk[0], chunk[1]]);
        }

        let mut strip_states = [0u32; 8];
        for (i, chunk) in data[216..248].chunks(4).enumerate() {
            strip_states[i] = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }

        let mut bus_states = [0u32; 8];
        for (i, chunk) in data[248..280].chunks(4).enumerate() {
            bus_states[i] = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }

        let mut gain_layers = [[0i16; 8]; 8];
        for (layer, row) in gain_layers.iter_mut().enumerate() {
            let off = 280 + layer * 16;
            for (i, val) in row.iter_mut().enumerate() {
                *val = i16::from_le_bytes([data[off + i * 2], data[off + i * 2 + 1]]);
            }
        }

        let mut bus_gains = [0i16; 8];
        for (i, chunk) in data[408..424].chunks(2).enumerate() {
            bus_gains[i] = i16::from_le_bytes([chunk[0], chunk[1]]);
        }

        let mut strip_labels = [0u8; 480];
        strip_labels.copy_from_slice(&data[424..904]);

        let mut bus_labels = [0u8; 480];
        bus_labels.copy_from_slice(&data[904..1384]);

        let voicemeeter_type = data[0];
        if !(1..=3).contains(&voicemeeter_type) {
            return Err(VbanError::Unexpected);
        }

        Ok(Self {
            voicemeeter_type,
            voicemeeter_version: [data[4], data[5], data[6], data[7]],
            samplerate: u32::from_le_bytes([data[12], data[13], data[14], data[15]]),
            input_level_d100,
            output_level_d100,
            strip_states,
            bus_states,
            gain_layers,
            bus_gains,
            strip_labels,
            bus_labels,
        })
    }

    /// Get a strip level in dB (value = raw * 0.01).
    pub fn strip_level(&self, index: usize) -> Option<f32> {
        self.input_level_d100.get(index).map(|&v| v as f32 * 0.01)
    }

    /// Get a bus level in dB (value = raw * 0.01).
    pub fn bus_level(&self, index: usize) -> Option<f32> {
        self.output_level_d100.get(index).map(|&v| v as f32 * 0.01)
    }

    /// Check if a bitmask flag is set on the given strip.
    pub fn strip_has_flag(&self, strip: usize, mask: u32) -> Option<bool> {
        self.strip_states.get(strip).map(|&s| (s & mask) != 0)
    }

    /// Check if a bitmask flag is set on the given bus.
    pub fn bus_has_flag(&self, bus: usize, mask: u32) -> Option<bool> {
        self.bus_states.get(bus).map(|&s| (s & mask) != 0)
    }

    /// Get the label for a strip (index 0..8).
    pub fn strip_label(&self, index: usize) -> String {
        if index >= 8 {
            return String::new();
        }
        let start = index * 60;
        Self::extract_label_unsized(&self.strip_labels[start..start + 60])
    }

    /// Get the label for a bus (index 0..8).
    pub fn bus_label(&self, index: usize) -> String {
        if index >= 8 {
            return String::new();
        }
        let start = index * 60;
        Self::extract_label_unsized(&self.bus_labels[start..start + 60])
    }

    /// Extract a null-terminated label from a 60-byte chunk.
    fn extract_label_unsized(buf: &[u8]) -> String {
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        std::str::from_utf8(&buf[..end]).unwrap_or("").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_dummy_nbs0() -> Vec<u8> {
        let mut buf = vec![0u8; NBS0_BODY_SIZE];
        buf[0] = 3; // voicemeeter_type = Potato
        buf[4..8].copy_from_slice(&[3, 0, 2, 0]); // version 2.0.3
        buf[12..16].copy_from_slice(&(48000u32).to_le_bytes()); // 48000 Hz
                                                                // Put a level value in first strip level
        let level: i16 = -600; // -6.00 dB
        buf[16..18].copy_from_slice(&level.to_le_bytes());
        // Set strip 0 mute bit
        buf[216..220].copy_from_slice(&(1u32).to_le_bytes());
        // Label for strip 0
        buf[424..430].copy_from_slice(b"Mic\0\0\0");
        buf
    }

    #[test]
    fn parse_valid_nbs0() {
        let data = make_dummy_nbs0();
        let pkt = VbanRtPacketNbs0::parse(&data).unwrap();
        assert_eq!(pkt.voicemeeter_type, 3);
        assert_eq!(pkt.voicemeeter_version, [3, 0, 2, 0]);
        assert_eq!(pkt.samplerate, 48000);
    }

    #[test]
    fn parse_too_short() {
        let err = VbanRtPacketNbs0::parse(&[0u8; 100]).unwrap_err();
        assert_eq!(err, VbanError::TooShort);
    }

    #[test]
    fn strip_levels() {
        let data = make_dummy_nbs0();
        let pkt = VbanRtPacketNbs0::parse(&data).unwrap();
        assert!((pkt.strip_level(0).unwrap() - (-6.0)).abs() < 0.01);
        assert_eq!(pkt.strip_level(100), None);
    }

    #[test]
    fn strip_flags() {
        let data = make_dummy_nbs0();
        let pkt = VbanRtPacketNbs0::parse(&data).unwrap();
        assert!(pkt.strip_has_flag(0, 1).unwrap());
        assert!(!pkt.strip_has_flag(0, 2).unwrap());
    }
}
