//! FFI export: `VBVMR_GetLevel` — read strip/bus level values.

use std::sync::Arc;

use crate::state;

/// Read a strip or bus level from the RT state mirror.
///
/// `n_type`: 0–2 for strip levels, 3 for bus level.
/// Returns `0` on success, `-1` for null ptr, `-2` not logged in,
/// `-3` unknown channel, `-4` negative channel.
///
/// # Safety
///
/// `p_value` must be non-null and point to a valid writable `f32`.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_GetLevel(
    n_type: i32,
    nu_channel: i32,
    p_value: *mut f32,
) -> i32 {
    if p_value.is_null() {
        return -1;
    }

    let client = {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        match guard.as_ref() {
            Some(c) => Arc::clone(c),
            None => return -2,
        }
    };

    match client.get_level(n_type, nu_channel as usize) {
        Some(v) => {
            // SAFETY: p_value is non-null (checked above) and points to a valid f32.
            unsafe { *p_value = v };
            0
        }
        None => {
            if nu_channel < 0 {
                -4
            } else {
                -3
            }
        }
    }
}
