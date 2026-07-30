#![no_main]

use libfuzzer_sys::fuzz_target;
use vban_midi::VbanMidiPacket;

fuzz_target!(|data: &[u8]| {
    let _ = VbanMidiPacket::parse(data);
});
