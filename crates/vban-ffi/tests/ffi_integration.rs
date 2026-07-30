#[test]
fn login_without_vm_returns_one() {
    let rc = vban_ffi::login::VBVMR_Login();
    assert_eq!(rc, 1);
}

#[test]
fn logout_without_login_returns_ok() {
    let rc = vban_ffi::login::VBVMR_Logout();
    assert!(rc == 0);
}

#[test]
fn set_param_null_returns_error() {
    let rc = unsafe { vban_ffi::param::VBVMR_SetParameterFloat(std::ptr::null(), 1.0) };
    assert_eq!(rc, -1);
}

#[test]
fn get_voicemeeter_type_without_connection() {
    let mut t = 0i32;
    let rc = unsafe { vban_ffi::type_ver::VBVMR_GetVoicemeeterType(&mut t) };
    assert!(rc != 0);
}

#[test]
fn run_voicemeeter_default() {
    let rc = vban_ffi::run_vm::VBVMR_RunVoicemeeter(0);
    assert_eq!(rc, -2);
}

#[test]
fn audio_callbacks_return_minus_one() {
    unsafe {
        assert_eq!(
            vban_ffi::audio_cb::VBVMR_AudioCallbackRegister(
                0,
                None,
                std::ptr::null_mut(),
                std::ptr::null_mut()
            ),
            -1
        );
        assert_eq!(vban_ffi::audio_cb::VBVMR_AudioCallbackStart(), -1);
        assert_eq!(vban_ffi::audio_cb::VBVMR_AudioCallbackStop(), -1);
        assert_eq!(vban_ffi::audio_cb::VBVMR_AudioCallbackUnregister(), -1);
    }
}

#[test]
fn midi_send_null_returns_error() {
    let rc = unsafe { vban_ffi::midi::VBVMR_SendMidiMessage(std::ptr::null(), 3) };
    assert_eq!(rc, -1);
}

#[test]
fn midi_send_zero_size_returns_error() {
    let buf = [0x90u8, 60, 100];
    let rc = unsafe { vban_ffi::midi::VBVMR_SendMidiMessage(buf.as_ptr(), 0) };
    assert_eq!(rc, -1);
}

#[test]
fn midi_get_returns_minus_five() {
    let mut buf = [0u8; 1024];
    let rc = unsafe { vban_ffi::midi::VBVMR_GetMidiMessage(buf.as_mut_ptr(), 1024) };
    assert_eq!(rc, -5);
}

#[test]
fn input_output_device_without_connection() {
    let rc1 = vban_ffi::device::VBVMR_Input_GetDeviceNumber();
    assert_eq!(rc1, 0);
    let rc2 = vban_ffi::device::VBVMR_Output_GetDeviceNumber();
    assert_eq!(rc2, 0);
}

#[test]
fn get_level_without_connection() {
    let mut v = 0f32;
    let rc = unsafe { vban_ffi::level::VBVMR_GetLevel(0, 0, &mut v) };
    assert!(rc != 0);
}
