//! FFI exports: `VBVMR_GetVoicemeeterType`, `VBVMR_GetVoicemeeterVersion`.

use std::sync::Arc;

use crate::state;

/// Read the Voicemeeter type (1=Basic, 2=Banana, 3=Potato).
///
/// Returns `0` on success, `-1` for null ptr, `-2` if not logged in.
///
/// # Safety
///
/// `p_type` must be non-null and point to a valid writable `i32`.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_GetVoicemeeterType(p_type: *mut i32) -> i32 {
    if p_type.is_null() {
        return -1;
    }

    let client = {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        match guard.as_ref() {
            Some(c) => Arc::clone(c),
            None => return -2,
        }
    };

    match client.get_voicemeeter_type() {
        Some(t) => {
            // SAFETY: p_type is non-null (checked above) and points to a valid i32.
            unsafe { *p_type = t };
            0
        }
        None => -2,
    }
}

/// Read the Voicemeeter version as a packed integer.
///
/// Returns `0` on success, `-1` for null ptr, `-2` if not logged in.
///
/// # Safety
///
/// `p_version` must be non-null and point to a valid writable `i32`.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_GetVoicemeeterVersion(p_version: *mut i32) -> i32 {
    if p_version.is_null() {
        return -1;
    }

    let client = {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        match guard.as_ref() {
            Some(c) => Arc::clone(c),
            None => return -2,
        }
    };

    match client.get_voicemeeter_version() {
        Some(v) => {
            // SAFETY: p_version is non-null (checked above) and points to a valid i32.
            unsafe { *p_version = v };
            0
        }
        None => -2,
    }
}
