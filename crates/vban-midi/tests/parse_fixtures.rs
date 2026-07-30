use vban_midi::VbanMidiPacket;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/");

fn load_fixture(name: &str) -> Vec<u8> {
    let path = format!("{}{}", FIXTURES, name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("cannot load {path}: {e}"))
}

#[test]
fn midi_note_on_parse() {
    let raw = load_fixture("midi_note_on.bin");
    let pkt = VbanMidiPacket::parse(&raw).unwrap();
    assert_eq!(pkt.stream_name.as_str(), "MIDI1");
    assert_eq!(pkt.data, vec![0x90, 60, 100]);
}

#[test]
fn midi_sysex_round_trip() {
    let name = vban_core::StreamName::new("MIDI1").unwrap();
    // SysEx: F0 7E 7F 06 01 F7 (universal inquiry)
    let sysex = vec![0xF0, 0x7E, 0x7F, 0x06, 0x01, 0xF7];
    let pkt = VbanMidiPacket::new(name, 0, sysex.clone());
    let bytes = pkt.to_bytes();
    let parsed = VbanMidiPacket::parse(&bytes).unwrap();
    assert_eq!(parsed.data, sysex);
}

#[test]
fn midi_all_short_message_types() {
    let name = vban_core::StreamName::new("MIDI1").unwrap();
    let test_messages = vec![
        vec![0x80, 60, 64],  // Note Off
        vec![0x90, 48, 100], // Note On
        vec![0xA0, 64, 0],   // Poly Pressure
        vec![0xB0, 7, 100],  // Control Change
        vec![0xC0, 40],      // Program Change
        vec![0xD0, 64],      // Channel Pressure
        vec![0xE0, 0, 64],   // Pitch Bend
    ];
    for msg in &test_messages {
        let pkt = VbanMidiPacket::new(name.clone(), 0, msg.clone());
        let bytes = pkt.to_bytes();
        let parsed = VbanMidiPacket::parse(&bytes).unwrap();
        assert_eq!(parsed.data, *msg, "failed for {msg:?}");
    }
}

#[test]
fn midi_rejects_wrong_protocol() {
    // A TEXT packet should fail MIDI parsing
    let raw = load_fixture("text_command.bin");
    assert!(VbanMidiPacket::parse(&raw).is_err());
}

#[test]
fn midi_rejects_no_magic() {
    assert!(VbanMidiPacket::parse(&[0u8; 32]).is_err());
}
