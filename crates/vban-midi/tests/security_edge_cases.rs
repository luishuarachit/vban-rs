use vban_midi::VbanMidiPacket;

#[test]
fn midi_empty() {
    assert!(VbanMidiPacket::parse(b"").is_err());
}

#[test]
fn midi_just_header() {
    let mut buf = [0u8; 28];
    buf[0..4].copy_from_slice(b"VBAN");
    buf[4] = 0x20;
    let pkt = VbanMidiPacket::parse(&buf).unwrap();
    assert!(pkt.data.is_empty());
}

#[test]
fn midi_max_size() {
    let name = vban_core::StreamName::new("MIDI").unwrap();
    let mut msg = vec![0xF0u8; 1024];
    let last = msg.len() - 1;
    msg[last] = 0xF7;
    let pkt = VbanMidiPacket::new(name, 0, msg.clone());
    let bytes = pkt.to_bytes();
    let parsed = VbanMidiPacket::parse(&bytes).unwrap();
    assert_eq!(parsed.data.len(), 1024);
}

#[test]
fn midi_wrong_sub_protocol() {
    let mut buf = [0u8; 32];
    buf[0..4].copy_from_slice(b"VBAN");
    buf[4] = 0x40;
    assert!(VbanMidiPacket::parse(&buf).is_err());
}

#[test]
fn midi_non_utf8_stream_name() {
    let mut buf = [0u8; 32];
    buf[0..4].copy_from_slice(b"VBAN");
    buf[4] = 0x20;
    buf[8] = 0xFF;
    assert!(VbanMidiPacket::parse(&buf).is_err());
}

#[test]
fn midi_running_status() {
    let name = vban_core::StreamName::new("MIDI1").unwrap();
    let msg = vec![0x90, 60, 100, 64, 80, 48, 96];
    let pkt = VbanMidiPacket::new(name, 0, msg.clone());
    let bytes = pkt.to_bytes();
    let parsed = VbanMidiPacket::parse(&bytes).unwrap();
    assert_eq!(parsed.data, msg);
}
