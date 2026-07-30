//! VBAN Audio packet building and parsing.

use vban_core::header::{HEADER_SIZE, MAGIC};
use vban_core::protocol::SubProtocol;
use vban_core::stream_name::StreamName;
use vban_core::VbanError;

use crate::format::{encode_format_byte, AudioBitDepth, AudioSubFrame};

/// VBAN Audio SR index table (maps index → sample rate in Hz).
pub const AUDIO_SR_TABLE: &[u32] = &[
    6000, 12000, 24000, 48000, 96000, 192000, 8000, 16000, 32000, 64000, 128000, 22050, 44100,
    88200, 176400, 352800,
];

/// Look up the audio SR index for a sample rate in Hz.
pub fn audio_sr_to_index(sample_rate: u32) -> Option<u8> {
    AUDIO_SR_TABLE
        .iter()
        .position(|&v| v == sample_rate)
        .map(|i| i as u8)
}

/// Look up the sample rate in Hz for a given audio SR index.
pub fn index_to_audio_sr(index: u8) -> Option<u32> {
    AUDIO_SR_TABLE.get(index as usize).copied()
}

/// Maximum number of audio channels supported by VBAN.
pub const MAX_CHANNELS: usize = 255;

/// Maximum number of samples per frame per channel.
pub const MAX_SAMPLES_PER_FRAME: usize = 255;

/// A single audio frame: multiple channels, each with multiple samples.
#[derive(Debug, Clone)]
pub struct VbanAudioPacket {
    /// Stream name identifying this audio stream.
    pub stream_name: StreamName,
    /// Audio sample rate index (index into AUDIO_SR_TABLE).
    pub sample_rate_index: u8,
    /// Number of audio channels.
    pub channels: u8,
    /// Number of samples per channel per frame.
    pub samples_per_channel: u8,
    /// Bit depth per sample.
    pub bit_depth: AudioBitDepth,
    /// Interleaved PCM data: [ch0s0, ch1s0, ch0s1, ch1s1, ...]
    pub data: Vec<u8>,
}

impl VbanAudioPacket {
    /// Build a new audio packet from raw interleaved PCM data.
    pub fn new(
        stream_name: StreamName,
        sample_rate_hz: u32,
        channels: u8,
        samples_per_channel: u8,
        bit_depth: AudioBitDepth,
        data: Vec<u8>,
    ) -> Result<Self, VbanError> {
        let sr_idx = audio_sr_to_index(sample_rate_hz).ok_or(VbanError::InvalidBpsIndex)?;
        Ok(Self {
            stream_name,
            sample_rate_index: sr_idx,
            channels,
            samples_per_channel,
            bit_depth,
            data,
        })
    }

    /// Serialize into a complete VBAN datagram (header + payload).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(HEADER_SIZE + self.data.len());

        let sr_byte = self.sample_rate_index | (SubProtocol::Audio as u8);
        let nbc = self.channels.saturating_sub(1);
        let nb_sample = self.samples_per_channel.saturating_sub(1);
        let format = encode_format_byte(self.bit_depth, AudioSubFrame::Standard);

        buf.extend_from_slice(MAGIC);
        buf.push(sr_byte);
        buf.push(nb_sample);
        buf.push(nbc);
        buf.push(format);
        buf.extend_from_slice(self.stream_name.as_bytes());
        buf.extend_from_slice(&[0u8; 4]); // frame counter placeholder
        buf.extend_from_slice(&self.data);

        buf
    }

    /// Parse a VBAN audio packet from a full datagram (header + payload).
    pub fn parse(data: &[u8]) -> Result<Self, VbanError> {
        if data.len() < HEADER_SIZE {
            return Err(VbanError::TooShort);
        }
        if &data[0..4] != MAGIC {
            return Err(VbanError::InvalidMagic);
        }

        let sr_byte = data[4];
        let proto = SubProtocol::from_byte(sr_byte);
        if proto != Some(SubProtocol::Audio) {
            return Err(VbanError::InvalidMagic);
        }
        let sample_rate_index = sr_byte & 0x1F;

        let nb_sample = data[5]; // 0 = 1 sample, 1 = 2 samples ...
        let nbc = data[6]; // 0 = 1 channel, 1 = 2 channels ...
        let format_byte = data[7];

        let channels = nbc.saturating_add(1);
        let samples_per_channel = nb_sample.saturating_add(1);

        if (channels as usize) > MAX_CHANNELS
            || (samples_per_channel as usize) > MAX_SAMPLES_PER_FRAME
        {
            return Err(VbanError::InvalidBpsIndex);
        }

        let bit_depth = AudioBitDepth::from_format_byte(format_byte);
        let bytes_per_sample = bit_depth.bytes_per_sample();

        let expected_payload = channels as usize * samples_per_channel as usize * bytes_per_sample;
        let payload = &data[HEADER_SIZE..];

        if payload.len() < expected_payload {
            return Err(VbanError::TooShort);
        }

        let stream_name_bytes = &data[8..24];
        let name_len = stream_name_bytes.iter().position(|&b| b == 0).unwrap_or(16);
        let name_str = std::str::from_utf8(&stream_name_bytes[..name_len])
            .map_err(|_| VbanError::InvalidStreamName)?;
        let stream_name = StreamName::new(name_str).map_err(|_| VbanError::InvalidStreamName)?;

        Ok(Self {
            stream_name,
            sample_rate_index,
            channels,
            samples_per_channel,
            bit_depth,
            data: payload[..expected_payload].to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn round_trip_any_pcm(ch in 1u8..9u8, samples in 1u8..64u8, bd in 0u8..4u8) {
            use crate::format::AudioBitDepth;
            let bd_enum = match bd { 0 => AudioBitDepth::Bits8, 1 => AudioBitDepth::Bits16, 2 => AudioBitDepth::Bits24, _ => AudioBitDepth::Bits32Float };
            let bps = bd_enum.bytes_per_sample();
            let data_len = ch as usize * samples as usize * bps;
            if data_len == 0 { return Ok(()); }
            let data = vec![0u8; data_len];
            let name = vban_core::StreamName::new("Test").unwrap();
            let pkt = crate::VbanAudioPacket::new(name, 48000, ch, samples, bd_enum, data).unwrap();
            let bytes = pkt.to_bytes();
            let parsed = crate::VbanAudioPacket::parse(&bytes).unwrap();
            assert_eq!(parsed.channels, ch);
            assert_eq!(parsed.samples_per_channel, samples);
            assert_eq!(parsed.bit_depth, bd_enum);
        }
    }

    fn make_sine_chunk(channels: u8, samples: u8) -> Vec<u8> {
        let mut data = Vec::new();
        for s in 0..samples {
            for ch in 0..channels {
                let val = (s as i16 + ch as i16) * 100;
                data.extend_from_slice(&val.to_le_bytes());
            }
        }
        data
    }

    #[test]
    fn round_trip_16bit_stereo() {
        let name = StreamName::new("Audio1").unwrap();
        let data = make_sine_chunk(2, 64);
        let pkt =
            VbanAudioPacket::new(name, 48000, 2, 64, AudioBitDepth::Bits16, data.clone()).unwrap();
        let bytes = pkt.to_bytes();
        let parsed = VbanAudioPacket::parse(&bytes).unwrap();
        assert_eq!(parsed.channels, 2);
        assert_eq!(parsed.samples_per_channel, 64);
        assert_eq!(parsed.bit_depth, AudioBitDepth::Bits16);
        assert_eq!(parsed.data.len(), data.len());
        assert_eq!(parsed.data, data);
    }

    #[test]
    fn round_trip_32bit_mono() {
        let name = StreamName::new("Test").unwrap();
        let mut data = Vec::new();
        for i in 0..128 {
            data.extend_from_slice(&(i as f32 * 0.5).to_le_bytes());
        }
        let pkt = VbanAudioPacket::new(
            name,
            44100,
            1,
            128,
            AudioBitDepth::Bits32Float,
            data.clone(),
        )
        .unwrap();
        let bytes = pkt.to_bytes();
        let parsed = VbanAudioPacket::parse(&bytes).unwrap();
        assert_eq!(parsed.channels, 1);
        assert_eq!(parsed.sample_rate_index, audio_sr_to_index(44100).unwrap());
    }

    #[test]
    fn parse_too_short() {
        let err = VbanAudioPacket::parse(b"VBAN\x00").unwrap_err();
        assert_eq!(err, VbanError::TooShort);
    }

    #[test]
    fn parse_invalid_magic() {
        let err = VbanAudioPacket::parse(&[0u8; 32]).unwrap_err();
        assert_eq!(err, VbanError::InvalidMagic);
    }
}
