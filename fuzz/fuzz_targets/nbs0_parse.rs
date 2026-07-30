#![no_main]

use libfuzzer_sys::fuzz_target;
use vban_rt::VbanRtPacketNbs0;

fuzz_target!(|data: &[u8]| {
    let _ = VbanRtPacketNbs0::parse(data);
});
