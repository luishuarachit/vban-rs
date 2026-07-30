//! Audio sample format definitions for VBAN Audio packets.

/// Bit depth per sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioBitDepth {
    /// 8-bit integer samples.
    Bits8 = 0,
    /// 16-bit integer samples.
    Bits16 = 1,
    /// 24-bit integer samples.
    Bits24 = 2,
    /// 32-bit float samples.
    Bits32Float = 3,
}

impl AudioBitDepth {
    /// Decode bit depth from the format byte (lower 2 bits).
    pub fn from_format_byte(byte: u8) -> Self {
        match byte & 0x03 {
            0 => Self::Bits8,
            1 => Self::Bits16,
            2 => Self::Bits24,
            _ => Self::Bits32Float,
        }
    }

    /// Bytes per sample (for non-float), or 4 for 32-bit float.
    pub fn bytes_per_sample(self) -> usize {
        match self {
            Self::Bits8 => 1,
            Self::Bits16 => 2,
            Self::Bits24 => 3,
            Self::Bits32Float => 4,
        }
    }
}

/// Subframe format for VBAN Audio packets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioSubFrame {
    /// Standard interleaved PCM (no subframes).
    Standard = 0,
}

impl AudioSubFrame {
    /// Decode sub-frame format from the format byte (bits 2-3).
    pub fn from_format_byte(byte: u8) -> Self {
        match (byte >> 2) & 0x03 {
            0 => Self::Standard,
            _ => Self::Standard, // reserved — map to Standard
        }
    }
}

/// Encoded format byte for a VBAN Audio packet header.
///
/// Combines bit depth (lower 2 bits) and sub-frame format (bits 2-3).
pub fn encode_format_byte(bit_depth: AudioBitDepth, subframe: AudioSubFrame) -> u8 {
    (bit_depth as u8) | ((subframe as u8) << 2)
}
