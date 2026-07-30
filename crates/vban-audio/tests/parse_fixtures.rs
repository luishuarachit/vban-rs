use vban_audio::{AudioBitDepth, VbanAudioPacket};

fn load_fixture(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/../../tests/fixtures/{}",
        env!("CARGO_MANIFEST_DIR"),
        name
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("cannot load {path}: {e}"))
}

#[test]
fn audio_16bit_stereo_parse() {
    let raw = load_fixture("audio_16bit_stereo.bin");
    let pkt = VbanAudioPacket::parse(&raw).unwrap();
    assert_eq!(pkt.channels, 2);
    assert_eq!(pkt.samples_per_channel, 64);
    assert_eq!(pkt.bit_depth, AudioBitDepth::Bits16);
    assert_eq!(pkt.data.len(), 256);
}

#[test]
fn audio_32bit_mono_parse() {
    let raw = load_fixture("audio_32bit_mono.bin");
    let pkt = VbanAudioPacket::parse(&raw).unwrap();
    assert_eq!(pkt.channels, 1);
    assert_eq!(pkt.samples_per_channel, 128);
    assert_eq!(pkt.bit_depth, AudioBitDepth::Bits32Float);
    assert_eq!(pkt.data.len(), 512);
}

#[test]
fn audio_round_trip_fixture() {
    let raw = load_fixture("audio_16bit_stereo.bin");
    let pkt = VbanAudioPacket::parse(&raw).unwrap();
    let serialized = pkt.to_bytes();
    let reparsed = VbanAudioPacket::parse(&serialized).unwrap();
    assert_eq!(pkt.channels, reparsed.channels);
    assert_eq!(pkt.samples_per_channel, reparsed.samples_per_channel);
    assert_eq!(pkt.bit_depth, reparsed.bit_depth);
    assert_eq!(pkt.data, reparsed.data);
}

#[test]
fn audio_all_bit_depths() {
    for (bd, name) in &[
        (AudioBitDepth::Bits8, "8bit"),
        (AudioBitDepth::Bits16, "16bit"),
        (AudioBitDepth::Bits24, "24bit"),
        (AudioBitDepth::Bits32Float, "32bit"),
    ] {
        let pkt = VbanAudioPacket::new(
            vban_core::StreamName::new("Test").unwrap(),
            48000,
            2,
            32,
            *bd,
            vec![0u8; 2 * 32 * bd.bytes_per_sample()],
        )
        .unwrap();
        let bytes = pkt.to_bytes();
        let parsed = VbanAudioPacket::parse(&bytes).unwrap();
        assert_eq!(parsed.bit_depth, *bd, "failed for {name}");
    }
}
