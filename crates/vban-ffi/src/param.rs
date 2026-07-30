//! FFI exports: parameter get/set functions and dirty checking.

use std::ffi::CStr;
use std::sync::Arc;

use crate::state;

const MAX_STRING_BUFFER: usize = 512;

/// Set a float parameter by name.
///
/// Returns `0` on success, `-1` for null/invalid params, `-2` if not logged in.
///
/// # Safety
///
/// `sz_param_name` must be non-null and point to a valid null-terminated C string
/// that lives for the duration of this call.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_SetParameterFloat(sz_param_name: *const i8, value: f32) -> i32 {
    if sz_param_name.is_null() {
        return -1;
    }
    // SAFETY: caller must provide a valid null-terminated C string.
    // The pointer is non-null (checked above) and points to a valid C string
    // that lives for the duration of this call.
    let name = match CStr::from_ptr(sz_param_name).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    let client = {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        match guard.as_ref() {
            Some(c) => Arc::clone(c),
            None => return -2,
        }
    };
    let command = format!("{}={};", name, value);
    match client.send_text(&command) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// Send a multi-parameter script (semicolon-separated).
///
/// Returns `0` on success, `-1` for null pointer, `-2` if not logged in.
///
/// # Safety
///
/// `sz_script` must be non-null and point to a valid null-terminated C string
/// that lives for the duration of this call.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_SetParameters(sz_script: *const i8) -> i32 {
    if sz_script.is_null() {
        return -1;
    }
    // SAFETY: caller must provide a valid null-terminated C string.
    // The pointer is non-null (checked above) and points to a valid C string
    // that lives for the duration of this call.
    let script = match CStr::from_ptr(sz_script).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    let client = {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        match guard.as_ref() {
            Some(c) => Arc::clone(c),
            None => return -2,
        }
    };
    match client.send_text(script) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// Read a float parameter from the RT state mirror.
///
/// Returns `0` on success, `-1` for null pointers, `-2` if not logged in,
/// `-3` for unknown parameter.
///
/// # Safety
///
/// `sz_param_name` must be non-null and point to a valid null-terminated C string.
/// `p_value` must be non-null and point to a valid writable `f32`.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_GetParameterFloat(
    sz_param_name: *const i8,
    p_value: *mut f32,
) -> i32 {
    if sz_param_name.is_null() || p_value.is_null() {
        return -1;
    }
    // SAFETY: caller must provide a valid null-terminated C string.
    // Both pointers are non-null (checked above) and point to valid memory
    // that lives for the duration of this call.
    let name = match CStr::from_ptr(sz_param_name).to_str() {
        Ok(s) => s,
        // Invalid UTF-8 → generic error (FFI-08 fix)
        Err(_) => return -1,
    };

    // SAFETY: p_value is non-null (checked above) and points to a valid f32.
    let client = {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        match guard.as_ref() {
            Some(c) => Arc::clone(c),
            None => return -2,
        }
    };

    match client.get_parameter_float(name) {
        Some(v) => {
            // SAFETY: p_value is non-null and points to a valid f32.
            unsafe { *p_value = v };
            0
        }
        None => -3,
    }
}

/// Read a string parameter (label) from the RT state mirror.
///
/// Returns `0` on success, `-1` for null pointers, `-2` if not logged in,
/// `-3` for unknown parameter. Writes up to `MAX_STRING_BUFFER - 1` bytes
/// plus null terminator (max 512 bytes total).
///
/// # Safety
///
/// `sz_param_name` must be non-null and point to a valid null-terminated C string.
/// `sz_string` must be non-null and point to a writable buffer of at least
/// `MAX_STRING_BUFFER` (512) bytes.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_GetParameterStringA(
    sz_param_name: *const i8,
    sz_string: *mut i8,
) -> i32 {
    if sz_param_name.is_null() || sz_string.is_null() {
        return -1;
    }
    // SAFETY: caller must provide a valid null-terminated C string.
    // Both pointers are non-null (checked above) and point to valid memory
    // that lives for the duration of this call.
    let name = match CStr::from_ptr(sz_param_name).to_str() {
        Ok(s) => s,
        // Invalid UTF-8 → generic error (FFI-08 fix)
        Err(_) => return -1,
    };

    let client = {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        match guard.as_ref() {
            Some(c) => Arc::clone(c),
            None => return -2,
        }
    };

    match client.get_parameter_string(name) {
        Some(s) => {
            let bytes = s.as_bytes();
            let len = bytes.len().min(MAX_STRING_BUFFER - 1);
            // SAFETY: sz_string is non-null (checked above), and len ≤ 511.
            // The caller guarantees at least MAX_STRING_BUFFER bytes of writable space.
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), sz_string as *mut u8, len);
                *sz_string.add(len) = 0;
            }
            0
        }
        None => -3,
    }
}

/// Set a string parameter by name.
///
/// Returns `0` on success, `-1` for null/invalid params, `-2` if not logged in.
///
/// # Safety
///
/// `sz_param_name` must be non-null and point to a valid null-terminated C string.
/// `sz_string` must be non-null and point to a valid null-terminated C string.
/// Both must live for the duration of this call.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_SetParameterStringA(
    sz_param_name: *const i8,
    sz_string: *const i8,
) -> i32 {
    if sz_param_name.is_null() || sz_string.is_null() {
        return -1;
    }
    // SAFETY: caller must provide valid null-terminated C strings.
    // Both pointers are non-null (checked above) and point to valid C strings
    // that live for the duration of this call.
    let name = match CStr::from_ptr(sz_param_name).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };
    let value = match CStr::from_ptr(sz_string).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    let client = {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        match guard.as_ref() {
            Some(c) => Arc::clone(c),
            None => return -2,
        }
    };
    let command = format!("{}={:?};", name, value);
    match client.send_text(&command) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// Check if any parameters changed since the last check.
///
/// Returns `1` if dirty (clears the flag), `0` if clean, `-2` if not logged in.
#[no_mangle]
pub extern "system" fn VBVMR_IsParametersDirty() -> i32 {
    let guard = state::CLIENT.lock().expect("lock poisoned");
    match guard.as_ref() {
        Some(client) => {
            let dirty = client.is_parameters_dirty();
            if dirty {
                client.clear_dirty();
                1
            } else {
                0
            }
        }
        None => -2,
    }
}
