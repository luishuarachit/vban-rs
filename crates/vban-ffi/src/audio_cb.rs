//! FFI exports: audio callback functions.
//!
//! These are **stubs** — the VBAN protocol cannot replace Voicemeeter's
//! native shared-memory audio callback mechanism. All functions return
//! `-1` (error). The `vban-audio` crate provides the network alternative
//! for PCM streaming.

/// Register an audio callback function (stub — not supported over VBAN).
///
/// # Safety
///
/// `_callback` must be a valid function pointer or `None`.
/// `_lp_user` must be null or point to valid user data.
/// `_sz_client_name` must be null or a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_AudioCallbackRegister(
    _mode: i32,
    _callback: Option<
        unsafe extern "system" fn(*mut std::ffi::c_void, i32, *mut std::ffi::c_void, i32) -> i32,
    >,
    _lp_user: *mut std::ffi::c_void,
    _sz_client_name: *mut i8,
) -> i32 {
    -1
}

/// Start audio processing (stub — not supported over VBAN).
#[no_mangle]
pub extern "system" fn VBVMR_AudioCallbackStart() -> i32 {
    -1
}

/// Stop audio processing (stub — not supported over VBAN).
#[no_mangle]
pub extern "system" fn VBVMR_AudioCallbackStop() -> i32 {
    -1
}

/// Unregister audio callback (stub — not supported over VBAN).
#[no_mangle]
pub extern "system" fn VBVMR_AudioCallbackUnregister() -> i32 {
    -1
}
