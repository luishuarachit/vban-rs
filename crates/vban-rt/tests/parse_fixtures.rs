use vban_rt::{VbanRtPacketNbs0, VbanRtPacketNbs1};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/");

fn load_fixture(name: &str) -> Vec<u8> {
    let path = format!("{}{}", FIXTURES, name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("cannot load {path}: {e}"))
}

#[test]
fn nbs0_potato_parse() {
    let raw = load_fixture("nbs0_v3_potato.bin");
    let body = &raw[28..]; // skip VBAN header
    let pkt = VbanRtPacketNbs0::parse(body).unwrap();
    assert_eq!(pkt.voicemeeter_type, 3);
    assert_eq!(pkt.voicemeeter_version, [3, 0, 2, 0]);
    assert_eq!(pkt.samplerate, 48000);
    // All input levels should be -6.00 dB
    assert!((pkt.strip_level(0).unwrap() - (-6.0)).abs() < 0.01);
    // All output levels should be -12.00 dB
    assert!((pkt.bus_level(0).unwrap() - (-12.0)).abs() < 0.01);
    // Strip 0 should have Mute+Mono+EQ.on bits
    assert!(pkt.strip_has_flag(0, 0x0000_0001).unwrap()); // Mute
    assert!(pkt.strip_has_flag(0, 0x0000_0200).unwrap()); // Mono
    assert!(pkt.strip_has_flag(0, 0x0000_0100).unwrap()); // EQ.on
                                                          // Labels
    assert_eq!(pkt.strip_label(0), "Mic");
    assert_eq!(pkt.strip_label(7), "VAIO3");
    assert_eq!(pkt.bus_label(0), "A1");
    assert_eq!(pkt.bus_label(7), "B3");
}

#[test]
fn nbs0_banana_parse() {
    let raw = load_fixture("nbs0_v3_banana.bin");
    let body = &raw[28..];
    let pkt = VbanRtPacketNbs0::parse(body).unwrap();
    assert_eq!(pkt.voicemeeter_type, 2);
    assert_eq!(pkt.voicemeeter_version, [2, 0, 6, 0]);
    assert_eq!(pkt.samplerate, 44100);
    assert_eq!(pkt.strip_label(0), "Strip1");
    assert_eq!(pkt.bus_label(4), "B2");
}

#[test]
fn nbs1_potato_parse() {
    let raw = load_fixture("nbs1_v3_potato.bin");
    let body = &raw[28..];
    let pkt = VbanRtPacketNbs1::parse(body).unwrap();
    assert_eq!(pkt.voicemeeter_type, 3);
    // Strip 0 should have mode=42, audibility=5.0
    let s0 = &pkt.strips[0];
    assert_eq!(s0.mode, 42);
    assert!((s0.audibility_knob - 5.0).abs() < 0.01);
    // First PEQ band should be active with type=2, gain=3.0, freq=1000, q=0.7
    let eq0 = &s0.parametric_eq[0];
    assert!(eq0.on);
    assert_eq!(eq0.eq_type, 2);
    assert!((eq0.gain - 3.0).abs() < 0.001);
    assert!((eq0.freq - 1000.0).abs() < 0.001);
    assert!((eq0.q - 0.7).abs() < 0.001);
    // Strip 1-15 should be default
    for i in 1..16 {
        assert_eq!(pkt.strips[i].mode, 0);
    }
}

#[test]
fn nbs0_out_of_range_returns_none() {
    let raw = load_fixture("nbs0_v3_potato.bin");
    let body = &raw[28..];
    let pkt = VbanRtPacketNbs0::parse(body).unwrap();
    assert_eq!(pkt.strip_level(99), None);
    assert_eq!(pkt.strip_has_flag(99, 1), None);
}

#[test]
fn nbs0_empty_labels() {
    let mock = make_mock_nbs0();
    let pkt = VbanRtPacketNbs0::parse(&mock).unwrap();
    // labels beyond the set ones might be empty strings
    // Just verify no panic
    for i in 0..8 {
        let _s = pkt.strip_label(i);
        let _b = pkt.bus_label(i);
    }
}

fn make_mock_nbs0() -> Vec<u8> {
    let mut buf = vec![0u8; 1384];
    buf[0] = 1;
    buf[4..8].copy_from_slice(&[1, 0, 0, 0]);
    buf[12..16].copy_from_slice(&48000u32.to_le_bytes());
    buf
}
