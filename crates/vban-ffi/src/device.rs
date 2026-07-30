//! FFI exports: device enumeration functions.
//!
//! In the VBAN protocol, device enumeration is only available when running
//! locally. These functions provide cached values collected from periodic
//! RT updates. For Phase 2, stub implementations return empty results,
//! matching the behaviour when Voicemeeter is not running locally.

/// Return the number of output audio devices (stub: 0 for VBAN-only).
#[no_mangle]
pub extern "system" fn VBVMR_Output_GetDeviceNumber() -> i32 {
    0
}

/// Describe an output device by index.
///
/// Always returns -1 (not available) since the VBAN protocol cannot
/// enumerate audio devices remotely.
///
/// # Safety
///
/// `_n_type`, `_sz_device_name`, and `_sz_hardware_id` must be null or
/// point to valid writable memory.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_Output_GetDeviceDescA(
    _zindex: i32,
    _n_type: *mut i32,
    _sz_device_name: *mut i8,
    _sz_hardware_id: *mut i8,
) -> i32 {
    -1
}

/// Return the number of input audio devices (stub: 0 for VBAN-only).
#[no_mangle]
pub extern "system" fn VBVMR_Input_GetDeviceNumber() -> i32 {
    0
}

/// Describe an input device by index.
///
/// Always returns -1 (not available) since the VBAN protocol cannot
/// enumerate audio devices remotely.
///
/// # Safety
///
/// `_n_type`, `_sz_device_name`, and `_sz_hardware_id` must be null or
/// point to valid writable memory.
#[no_mangle]
pub unsafe extern "system" fn VBVMR_Input_GetDeviceDescA(
    _zindex: i32,
    _n_type: *mut i32,
    _sz_device_name: *mut i8,
    _sz_hardware_id: *mut i8,
) -> i32 {
    -1
}
