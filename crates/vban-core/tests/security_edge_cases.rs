use vban_core::{StreamName, VbanHeader, HEADER_SIZE};

#[test]
fn header_zero_length() {
    assert!(VbanHeader::parse(b"").is_err());
}

#[test]
fn header_exactly_magic() {
    assert!(VbanHeader::parse(b"VBAN").is_err());
}

#[test]
fn header_one_byte_less() {
    let mut buf = vec![0u8; HEADER_SIZE - 1];
    buf[0..4].copy_from_slice(b"VBAN");
    assert!(VbanHeader::parse(&buf).is_err());
}

#[test]
fn header_exact_size_invalid_magic() {
    let buf = [0xFFu8; HEADER_SIZE];
    assert!(VbanHeader::parse(&buf).is_err());
}

#[test]
fn header_valid_magic_truncated_stream_name() {
    // Magic is VBAN but stream name field is non-UTF8
    let mut buf = [0u8; HEADER_SIZE];
    buf[0..4].copy_from_slice(b"VBAN");
    buf[4] = 0x40; // TEXT
    buf[8] = 0xFF; // first byte of stream name is invalid UTF-8 start byte
    let result = VbanHeader::parse(&buf);
    assert!(result.is_err(), "expected error for non-UTF8 stream name");
    assert_eq!(result.unwrap_err(), vban_core::VbanError::InvalidStreamName);
}

#[test]
fn header_all_ones() {
    let buf = [0xFFu8; HEADER_SIZE];
    let result = VbanHeader::parse(&buf);
    // Should either fail (invalid magic) or produce a header
    // Must not panic
    let _ = result;
}

#[test]
fn stream_name_null_bytes() {
    // Stream name with embedded null should be rejected
    let result = StreamName::new("ab\0cd");
    assert!(result.is_err(), "expected error for embedded null");
}

#[test]
fn stream_name_unicode() {
    // Unicode within ASCII range works
    let s = StreamName::new("café").unwrap();
    assert!(s.as_str().contains("caf"));
}

#[test]
fn stream_name_max_length() {
    let name = "A".repeat(16);
    let s = StreamName::new(&name).unwrap();
    assert_eq!(s.as_str(), name);
}

#[test]
fn stream_name_overflow_by_one() {
    let name = "A".repeat(17);
    assert!(StreamName::new(&name).is_err());
}

#[test]
fn stream_name_all_whitespace() {
    let s = StreamName::new("   ").unwrap();
    assert_eq!(s.as_str(), "   ");
}

#[test]
fn header_frame_counter_max() {
    let name = StreamName::new("Test").unwrap();
    let mut hdr = VbanHeader::new(name);
    hdr.frame_counter = u32::MAX;
    let bytes = hdr.to_bytes();
    let parsed = VbanHeader::parse(&bytes).unwrap();
    assert_eq!(parsed.frame_counter, u32::MAX);
}

#[test]
fn header_frame_counter_zero() {
    let name = StreamName::new("Test").unwrap();
    let mut hdr = VbanHeader::new(name);
    hdr.frame_counter = 0;
    let bytes = hdr.to_bytes();
    let parsed = VbanHeader::parse(&bytes).unwrap();
    assert_eq!(parsed.frame_counter, 0);
}

#[test]
fn header_all_subprotocols() {
    for sp in &[0x00u8, 0x20, 0x40, 0x60, 0x80, 0xA0, 0xC0, 0xE0] {
        let mut buf = [0u8; HEADER_SIZE];
        buf[0..4].copy_from_slice(b"VBAN");
        buf[4] = *sp;
        let result = VbanHeader::parse(&buf);
        // Sub-protocol values with upper bits set may be invalid
        // Must not panic
        let _ = result;
    }
}

// Helper to check that a function consumes error correctly
#[test]
fn parse_short_returns_correct_error() {
    let err = VbanHeader::parse(&[0u8; 4]).unwrap_err();
    assert_eq!(err, vban_core::VbanError::TooShort);
}

#[test]
fn parse_no_magic_returns_correct_error() {
    let mut buf = [0u8; HEADER_SIZE];
    buf[0..4].copy_from_slice(b"XXXX");
    let err = VbanHeader::parse(&buf).unwrap_err();
    assert_eq!(err, vban_core::VbanError::InvalidMagic);
}
