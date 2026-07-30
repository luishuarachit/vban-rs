use proptest::prelude::*;
use vban_core::{StreamName, VbanHeader, HEADER_SIZE};

proptest! {
    #[test]
    fn header_round_trip(stream_name in "[a-zA-Z0-9_]{1,16}", fc: u32) {
        let name = StreamName::new(&stream_name).unwrap();
        let mut hdr = VbanHeader::new(name);
        hdr.frame_counter = fc;
        let bytes = hdr.to_bytes();
        assert_eq!(bytes.len(), HEADER_SIZE);
        let parsed = VbanHeader::parse(&bytes).unwrap();
        assert_eq!(parsed.stream_name.as_str(), stream_name);
        assert_eq!(parsed.frame_counter, fc);
    }

    #[test]
    fn header_rejects_short(data in proptest::collection::vec(any::<u8>(), 0..27)) {
        assert!(VbanHeader::parse(&data).is_err());
    }

    #[test]
    fn stream_name_valid_length(name in "[a-zA-Z0-9 _.-]{1,16}") {
        let s = StreamName::new(&name).unwrap();
        assert_eq!(s.as_str(), name);
        assert_eq!(s.as_bytes().len(), 16);
    }

    #[test]
    fn stream_name_rejects_long(name in "[a-zA-Z0-9_]{17,32}") {
        assert!(StreamName::new(&name).is_err());
    }
}
