use vban_audio::{AudioBitDepth, VbanAudioPacket};

#[test]
fn audio_empty() {
    assert!(VbanAudioPacket::parse(b"").is_err());
}

#[test]
fn audio_header_minus_one() {
    let mut buf = vec![0u8; 27];
    buf[0..4].copy_from_slice(b"VBAN");
    assert!(VbanAudioPacket::parse(&buf).is_err());
}

#[test]
fn audio_max_channels_samples() {
    let payload = vec![0u8; 256 * 256 * 2];
    let mut pkt = vec![0u8; 28 + payload.len()];
    pkt[0..4].copy_from_slice(b"VBAN");
    pkt[4] = 0x00;
    pkt[5] = 255;
    pkt[6] = 254; // 255 channels (max), field stores count - 1
    pkt[7] = 1;
    let name = b"Test\0\0\0\0\0\0\0\0\0\0\0\0";
    pkt[8..24].copy_from_slice(name);
    pkt[28..].copy_from_slice(&payload);
    let parsed = VbanAudioPacket::parse(&pkt).unwrap();
    assert_eq!(parsed.channels, 255);
    assert_eq!(parsed.samples_per_channel, 255);
    assert_eq!(parsed.bit_depth, AudioBitDepth::Bits16);
}

#[test]
fn audio_round_trip_extreme_channels() {
    for ch in 1u8..4 {
        let mut data = Vec::new();
        for s in 0..16 {
            for _c in 0..ch {
                data.extend_from_slice(&(s as i16).to_le_bytes());
            }
        }
        let name = vban_core::StreamName::new("Test").unwrap();
        let pkt = VbanAudioPacket::new(name, 48000, ch, 16, AudioBitDepth::Bits16, data).unwrap();
        let bytes = pkt.to_bytes();
        let reparsed = VbanAudioPacket::parse(&bytes).unwrap();
        assert_eq!(reparsed.channels, ch);
    }
}

#[test]
fn audio_missing_samples() {
    let mut buf = vec![0u8; 28 + 128];
    buf[0..4].copy_from_slice(b"VBAN");
    buf[4] = 0x00;
    buf[5] = 63;
    buf[6] = 1;
    buf[7] = 1;
    assert!(VbanAudioPacket::parse(&buf).is_err());
}
