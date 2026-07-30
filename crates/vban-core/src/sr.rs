//! Baud-rate / sample-rate index mapping.

/// The 25 standard BPS (bits-per-second) values defined by the VBAN spec.
///
/// Index positions correspond to the 5-bit index stored in the SR byte
/// (header offset 4, lower 5 bits).
pub const BPS_OPTIONS: &[u32] = &[
    0, 110, 150, 300, 600, 1200, 2400, 4800, 9600, 14400, 19200, 31250, 38400, 57600, 115200,
    128000, 230400, 250000, 256000, 460800, 921600, 1000000, 1500000, 2000000, 3000000,
];

/// Look up the index of a BPS value in the standard table.
pub fn bps_to_index(bps: u32) -> Option<u8> {
    BPS_OPTIONS.iter().position(|&v| v == bps).map(|i| i as u8)
}

/// Look up the BPS value for a given table index.
pub fn index_to_bps(index: u8) -> Option<u32> {
    BPS_OPTIONS.get(index as usize).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn index_in_range(i: u8) {
            if (i as usize) < BPS_OPTIONS.len() {
                let bps = index_to_bps(i).unwrap();
                assert_eq!(bps_to_index(bps), Some(i));
            } else {
                assert!(index_to_bps(i).is_none());
            }
        }
    }

    #[test]
    fn index_round_trip() {
        for (i, &bps) in BPS_OPTIONS.iter().enumerate() {
            assert_eq!(bps_to_index(bps), Some(i as u8));
            assert_eq!(index_to_bps(i as u8), Some(bps));
        }
    }

    #[test]
    fn unknown_bps_returns_none() {
        assert_eq!(bps_to_index(99999), None);
    }

    #[test]
    fn out_of_range_index_returns_none() {
        assert_eq!(index_to_bps(30), None);
    }
}
