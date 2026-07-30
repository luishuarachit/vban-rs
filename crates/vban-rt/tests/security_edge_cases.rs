use vban_rt::{VbanRtPacketNbs0, VbanRtPacketNbs1};

const NBS0_SIZE: usize = 1384;
const NBS1_SIZE: usize = 16 + 16 * 174;

#[test]
fn nbs0_empty() {
    assert!(VbanRtPacketNbs0::parse(b"").is_err());
}

#[test]
fn nbs0_one_less_than_body() {
    assert!(VbanRtPacketNbs0::parse(&vec![0u8; NBS0_SIZE - 1]).is_err());
}

#[test]
fn nbs0_exact_size() {
    let mut buf = vec![0u8; NBS0_SIZE];
    buf[0] = 1;
    let pkt = VbanRtPacketNbs0::parse(&buf).unwrap();
    assert_eq!(pkt.voicemeeter_type, 1);
}

#[test]
fn nbs0_larger_than_body() {
    let mut buf = vec![0u8; NBS0_SIZE + 100];
    buf[0] = 3;
    let pkt = VbanRtPacketNbs0::parse(&buf).unwrap();
    assert_eq!(pkt.voicemeeter_type, 3);
}

#[test]
fn nbs0_all_ones() {
    let mut buf = vec![0xFFu8; NBS0_SIZE];
    buf[0] = 3;
    let pkt = VbanRtPacketNbs0::parse(&buf).unwrap();
    let _ = pkt.strip_level(0);
}

#[test]
fn nbs0_strip_label_overflow() {
    let mut buf = vec![0u8; NBS0_SIZE];
    buf[0] = 1;
    let pkt = VbanRtPacketNbs0::parse(&buf).unwrap();
    assert_eq!(pkt.strip_label(8), "");
    assert_eq!(pkt.strip_label(99), "");
}

#[test]
fn nbs0_bus_label_overflow() {
    let mut buf = vec![0u8; NBS0_SIZE];
    buf[0] = 1;
    let pkt = VbanRtPacketNbs0::parse(&buf).unwrap();
    assert_eq!(pkt.bus_label(8), "");
}

#[test]
fn nbs1_empty() {
    assert!(VbanRtPacketNbs1::parse(b"").is_err());
}

#[test]
fn nbs1_one_less_than_body() {
    assert!(VbanRtPacketNbs1::parse(&vec![0u8; NBS1_SIZE - 1]).is_err());
}

#[test]
fn nbs1_exact_size() {
    let buf = vec![0u8; NBS1_SIZE];
    let pkt = VbanRtPacketNbs1::parse(&buf).unwrap();
    assert_eq!(pkt.strips.len(), 16);
}

#[test]
fn nbs1_all_ones() {
    let buf = vec![0xFFu8; NBS1_SIZE];
    let pkt = VbanRtPacketNbs1::parse(&buf).unwrap();
    for strip in &pkt.strips {
        let _ = strip.mode;
    }
    assert_eq!(pkt.strips[0].mode, 0xFFFFFFFF);
}

#[test]
fn nbs0_extreme_level_values() {
    let mut buf = vec![0u8; NBS0_SIZE];
    buf[0] = 1;
    buf[16..18].copy_from_slice(&i16::MAX.to_le_bytes());
    buf[18..20].copy_from_slice(&i16::MIN.to_le_bytes());
    let pkt = VbanRtPacketNbs0::parse(&buf).unwrap();
    assert!((pkt.strip_level(0).unwrap() - 327.67).abs() < 0.01);
    assert!((pkt.strip_level(1).unwrap() - (-327.68)).abs() < 0.01);
}

#[test]
fn nbs0_non_utf8_labels() {
    let mut buf = vec![0u8; NBS0_SIZE];
    buf[0] = 1;
    buf[424] = 0xFF;
    buf[425] = 0xFE;
    let pkt = VbanRtPacketNbs0::parse(&buf).unwrap();
    let label = pkt.strip_label(0);
    assert!(label.is_empty());
}
