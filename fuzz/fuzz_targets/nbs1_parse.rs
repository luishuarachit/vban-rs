#![no_main]

use libfuzzer_sys::fuzz_target;
use vban_rt::VbanRtPacketNbs1;

fuzz_target!(|data: &[u8]| {
    let _ = VbanRtPacketNbs1::parse(data);
});
