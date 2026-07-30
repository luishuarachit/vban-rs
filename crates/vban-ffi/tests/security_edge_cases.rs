use std::ffi::CString;

fn c(s: &str) -> CString {
    CString::new(s).unwrap()
}

#[test]
fn set_param_null_ptr() {
    unsafe {
        assert_eq!(
            vban_ffi::param::VBVMR_SetParameterFloat(std::ptr::null(), 0.0),
            -1
        );
    }
}

#[test]
fn set_param_empty_string() {
    unsafe {
        let param = c("");
        assert_eq!(
            vban_ffi::param::VBVMR_SetParameterFloat(param.as_ptr(), 0.0),
            -2
        );
    }
}

#[test]
fn set_param_very_long_name() {
    unsafe {
        let long = "A".repeat(4096);
        let param = c(&long);
        let rc = vban_ffi::param::VBVMR_SetParameterFloat(param.as_ptr(), 0.0);
        assert!(rc != 0);
    }
}

#[test]
fn get_param_null_ptr() {
    unsafe {
        assert_eq!(
            vban_ffi::param::VBVMR_GetParameterFloat(std::ptr::null(), std::ptr::null_mut()),
            -1
        );
    }
}

#[test]
fn get_param_null_value() {
    unsafe {
        let param = c("Strip[0].Mute");
        assert_eq!(
            vban_ffi::param::VBVMR_GetParameterFloat(param.as_ptr(), std::ptr::null_mut()),
            -1
        );
    }
}

#[test]
fn midi_send_null() {
    unsafe {
        assert_eq!(
            vban_ffi::midi::VBVMR_SendMidiMessage(std::ptr::null(), 3),
            -1
        );
    }
}

#[test]
fn midi_send_zero_bytes() {
    unsafe {
        let buf = [0x90u8, 60, 100];
        assert_eq!(vban_ffi::midi::VBVMR_SendMidiMessage(buf.as_ptr(), 0), -1);
    }
}

#[test]
fn midi_send_negative_bytes() {
    unsafe {
        let buf = [0x90u8, 60, 100];
        assert_eq!(vban_ffi::midi::VBVMR_SendMidiMessage(buf.as_ptr(), -1), -1);
    }
}

#[test]
fn midi_get_null_buffer() {
    unsafe {
        assert_eq!(
            vban_ffi::midi::VBVMR_GetMidiMessage(std::ptr::null_mut(), 1024),
            -5
        );
    }
}

#[test]
fn midi_get_zero_max() {
    unsafe {
        let mut buf = [0u8; 1024];
        assert_eq!(
            vban_ffi::midi::VBVMR_GetMidiMessage(buf.as_mut_ptr(), 0),
            -5
        );
    }
}

#[test]
fn get_level_null_ptr() {
    unsafe {
        assert_eq!(
            vban_ffi::level::VBVMR_GetLevel(0, 0, std::ptr::null_mut()),
            -1
        );
    }
}

#[test]
fn get_voicemeeter_type_null_ptr() {
    unsafe {
        assert_eq!(
            vban_ffi::type_ver::VBVMR_GetVoicemeeterType(std::ptr::null_mut()),
            -1
        );
    }
}

#[test]
fn get_voicemeeter_version_null_ptr() {
    unsafe {
        assert_eq!(
            vban_ffi::type_ver::VBVMR_GetVoicemeeterVersion(std::ptr::null_mut()),
            -1
        );
    }
}

#[test]
fn run_voicemeeter_default() {
    assert_eq!(vban_ffi::run_vm::VBVMR_RunVoicemeeter(0), -2);
}

#[test]
fn macro_button_zero() {
    let rc = vban_ffi::macro_button::VBVMR_MacroButton_SetStatus(0, 1.0, 0);
    assert!(rc != 0);
}

#[test]
fn audio_callback_null_params() {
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
    }
}
