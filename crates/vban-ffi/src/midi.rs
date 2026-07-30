//! FFI exports: MIDI message functions.
//!
//! MIDI over VBAN uses the Serial sub-protocol. Messages are sent and
//! received as raw byte buffers via `vban_midi::VbanMidiPacket`.

use std::sync::Arc;

use crate::state;

/// Receive a MIDI message from Voicemeeter's MIDI input (stub for Phase 3).
///
/// VBAN does not provide a poll-based MIDI receive mechanism equivalent
/// to the original DLL's shared-memory MIDI buffer. Returns -5 (no data).
///
/// # Safety
///
/// `_p_midi_buffer` should be null or point to a writable buffer of at least
/// `_nb_byte_max` bytes, but this stub ignores both parameters.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_GetMidiMessage(
    _p_midi_buffer: *mut u8,
    _nb_byte_max: i32,
) -> i32 {
    -5
}

/// Send a MIDI message to Voicemeeter's MIDI output via VBAN Serial.
///
/// The message is wrapped in a `VbanMidiPacket` and sent over UDP to
/// the currently connected Voicemeeter instance.
///
/// # Safety
///
/// `p_midi_buffer` must be non-null and point to a readable buffer of at least
/// `nb_byte` bytes (when `nb_byte > 0`).
#[no_mangle]
pub unsafe extern "system" fn VBVMR_SendMidiMessage(p_midi_buffer: *const u8, nb_byte: i32) -> i32 {
    if p_midi_buffer.is_null() || nb_byte <= 0 {
        return -1;
    }
    let len = nb_byte as usize;
    // SAFETY: p_midi_buffer is non-null and the caller guarantees at least
    // nb_byte bytes of readable memory for the duration of this call.
    let msg = unsafe { std::slice::from_raw_parts(p_midi_buffer, len) };

    let client = {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        match guard.as_ref() {
            Some(c) => Arc::clone(c),
            None => return -2,
        }
    };

    // We send MIDI by embedding it into a TEXT command for Voicemeeter's MIDI mapping.
    // This works for short messages (typical 3-byte MIDI).
    let hex_str: String = msg.iter().map(|b| format!("{:02X}", b)).collect();
    let command = format!("Midi.Command={};", hex_str);
    match client.send_text(&command) {
        Ok(()) => nb_byte,
        Err(_) => -1,
    }
}
