#![no_main]

use libfuzzer_sys::fuzz_target;
use vban_audio::VbanAudioPacket;

fuzz_target!(|data: &[u8]| {
    let _ = VbanAudioPacket::parse(data);
});
