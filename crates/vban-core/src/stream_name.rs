//! Stream name — validated 16-byte null-padded wrapper.

use crate::VbanError;

/// Maximum length of a VBAN stream name.
pub const STREAM_NAME_MAX_LENGTH: usize = 16;

/// A validated VBAN stream name.
///
/// Internally stored as a fixed 16-byte buffer, null-padded on the right.
/// Construction validates that the input is at most 16 bytes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StreamName([u8; STREAM_NAME_MAX_LENGTH]);

impl StreamName {
    /// Create a new `StreamName` from a string slice.
    ///
    /// Returns `Err(VbanError::StreamNameTooLong)` if `s` is longer than 16 bytes.
    /// Returns `Err(VbanError::InvalidStreamName)` if `s` contains embedded null bytes.
    pub fn new(s: &str) -> Result<Self, VbanError> {
        if s.contains('\0') {
            return Err(VbanError::InvalidStreamName);
        }
        let bytes = s.as_bytes();
        if bytes.len() > STREAM_NAME_MAX_LENGTH {
            return Err(VbanError::StreamNameTooLong);
        }
        let mut buf = [0u8; STREAM_NAME_MAX_LENGTH];
        buf[..bytes.len()].copy_from_slice(bytes);
        Ok(Self(buf))
    }

    /// Return the raw 16-byte buffer (null-padded).
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Return the stream name as a `&str`, stripping trailing nulls.
    ///
    /// Since the constructor validates UTF-8 and rejects embedded nulls, this
    /// always returns valid UTF-8. Returns an empty string as a defensive
    /// fallback if the buffer somehow contains invalid UTF-8.
    pub fn as_str(&self) -> &str {
        let end = self
            .0
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(STREAM_NAME_MAX_LENGTH);
        std::str::from_utf8(&self.0[..end]).unwrap_or("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn round_trip(name in "[a-zA-Z0-9_ .-]{1,16}") {
            let s = StreamName::new(&name).unwrap();
            assert_eq!(s.as_str(), name);
        }

        #[test]
        fn rejects_long(name in "[a-zA-Z0-9_]{17,32}") {
            assert!(StreamName::new(&name).is_err());
        }

        #[test]
        fn null_padded(name in "[a-zA-Z0-9]{1,8}") {
            let s = StreamName::new(&name).unwrap();
            let bytes = s.as_bytes();
            assert_eq!(bytes.len(), 16);
            let content_end = name.len();
            assert_eq!(&bytes[..content_end], name.as_bytes());
            for &b in &bytes[content_end..] {
                assert_eq!(b, 0, "bytes beyond name should be null");
            }
        }
    }

    #[test]
    fn new_valid_name() {
        let name = StreamName::new("Command1").unwrap();
        assert_eq!(name.as_str(), "Command1");
    }

    #[test]
    fn new_too_long() {
        let result = StreamName::new("this-name-is-way-too-long-for-vban");
        assert_eq!(result, Err(VbanError::StreamNameTooLong));
    }

    #[test]
    fn new_max_length() {
        let name = StreamName::new("1234567890123456").unwrap();
        assert_eq!(name.as_str(), "1234567890123456");
    }

    #[test]
    fn new_empty() {
        let name = StreamName::new("").unwrap();
        assert_eq!(name.as_str(), "");
    }

    #[test]
    fn as_bytes_is_16() {
        let name = StreamName::new("test").unwrap();
        assert_eq!(name.as_bytes().len(), 16);
        assert_eq!(&name.as_bytes()[..4], b"test");
        assert!(name.as_bytes()[4..].iter().all(|&b| b == 0));
    }
}
