//! FFI exports: macro button functions.
//!
//! Macro buttons are controlled via VBAN TEXT commands.
//! See VoicemeeterRemoteAPI.pdf for the button parameter format.

use std::sync::Arc;

use crate::state;

/// Check if any macro button has changed (not reliably supported over VBAN).
///
/// Returns 0 (no change) since the VBAN TEXT protocol does not provide
/// dirty tracking for macro buttons.
#[no_mangle]
pub extern "system" fn VBVMR_MacroButton_IsDirty() -> i32 {
    0
}

/// Get the state of a macro button by index.
///
/// `bitmode` — `0` = default, `2` = state only, `3` = trigger.
///
/// Always returns -3 (unknown parameter) since macro button state
/// is not available through the VBAN protocol.
///
/// # Safety
///
/// `_p_value` must be null or point to a valid writable `f32`.
/// This stub ignores the parameter.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_MacroButton_GetStatus(
    _index: i32,
    _p_value: *mut f32,
    _bitmode: i32,
) -> i32 {
    -3
}

/// Set the state of a macro button via TEXT command.
///
/// `bitmode` — `0` = default, `2` = state only, `3` = trigger.
///
/// Example: `"Button[0].state = 1;"`
#[no_mangle]
pub extern "system" fn VBVMR_MacroButton_SetStatus(index: i32, value: f32, _bitmode: i32) -> i32 {
    let client = {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        match guard.as_ref() {
            Some(c) => Arc::clone(c),
            None => return -2,
        }
    };
    let command = format!("Button[{0}].state={1};", index, value);
    match client.send_text(&command) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}
