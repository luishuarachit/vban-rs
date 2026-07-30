#![no_main]

use libfuzzer_sys::fuzz_target;
use vban_core::VbanHeader;

fuzz_target!(|data: &[u8]| {
    // fuzzing VbanHeader::parse — must not panic on any input
    let _ = VbanHeader::parse(data);
});
