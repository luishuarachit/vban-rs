use vban_core::{SubProtocol, VbanHeader, HEADER_SIZE};

fn check_fixture_header(name: &str, expected_proto: SubProtocol) -> VbanHeader {
    let path = format!(
        "{}/../../tests/fixtures/{}",
        env!("CARGO_MANIFEST_DIR"),
        name
    );
    let data = std::fs::read(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert!(data.len() >= HEADER_SIZE, "{name}: too short");
    let hdr = VbanHeader::parse(&data).unwrap_or_else(|_| panic!("{name}: header parse failed"));
    assert_eq!(
        hdr.sub_protocol, expected_proto,
        "{name}: wrong sub-protocol"
    );
    hdr
}

#[test]
fn nbs0_potato_header() {
    let hdr = check_fixture_header("nbs0_v3_potato.bin", SubProtocol::Service);
    assert_eq!(hdr.nb_channel, 33);
    assert_eq!(hdr.stream_name.as_str(), "NBS0RECV");
}

#[test]
fn nbs0_banana_header() {
    let hdr = check_fixture_header("nbs0_v3_banana.bin", SubProtocol::Service);
    assert_eq!(hdr.frame_counter, 1);
}

#[test]
fn nbs1_potato_header() {
    let hdr = check_fixture_header("nbs1_v3_potato.bin", SubProtocol::Service);
    assert_eq!(hdr.nb_sample, 1);
}

#[test]
fn audio_16bit_header() {
    let hdr = check_fixture_header("audio_16bit_stereo.bin", SubProtocol::Audio);
    assert_eq!(hdr.nb_channel, 1);
    assert_eq!(hdr.nb_sample, 63);
}

#[test]
fn audio_32bit_mono_header() {
    let hdr = check_fixture_header("audio_32bit_mono.bin", SubProtocol::Audio);
    assert_eq!(hdr.nb_channel, 0);
}

#[test]
fn midi_note_on_header() {
    let hdr = check_fixture_header("midi_note_on.bin", SubProtocol::Serial);
    assert_eq!(hdr.stream_name.as_str(), "MIDI1");
}

#[test]
fn text_command_header() {
    let hdr = check_fixture_header("text_command.bin", SubProtocol::Text);
    assert_eq!(hdr.frame_counter, 7);
}

#[test]
fn pong_header() {
    let hdr = check_fixture_header("pong_vm.bin", SubProtocol::Service);
    assert_eq!(hdr.nb_channel, 0);
}

#[test]
fn fixture_sizes() {
    let cases = [
        ("nbs0_v3_potato.bin", 1412),
        ("nbs0_v3_banana.bin", 1412),
        ("nbs1_v3_potato.bin", 2828),
        ("audio_16bit_stereo.bin", 284),
        ("audio_32bit_mono.bin", 540),
        ("midi_note_on.bin", 31),
        ("text_command.bin", 63),
        ("pong_vm.bin", 704),
    ];
    for (name, expected) in &cases {
        let path = format!(
            "{}/../../tests/fixtures/{}",
            env!("CARGO_MANIFEST_DIR"),
            name
        );
        let data = std::fs::read(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(data.len(), *expected, "{name}: wrong size");
    }
}
