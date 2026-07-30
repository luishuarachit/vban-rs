//! FFI export: `VBVMR_RunVoicemeeter` — launch the Voicemeeter application.

/// Read the Voicemeeter installation directory from the Windows registry.
///
/// Looks up `HKLM\...\Uninstall\VB:Voicemeeter {17359A74-1236-5467}\UninstallString`
/// and extracts the parent directory.
#[cfg(windows)]
fn get_voicemeeter_folder_impl() -> Option<String> {
    use winreg::enums::*;
    use winreg::RegKey;

    let key_path =
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\VB:Voicemeeter {17359A74-1236-5467}";

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm
        .open_subkey_with_flags(key_path, KEY_READ)
        .or_else(|_| hklm.open_subkey_with_flags(key_path, KEY_READ | KEY_WOW64_32KEY));

    let key = match key {
        Ok(k) => k,
        Err(_) => return None,
    };
    let uninstall_string: String = key.get_value("UninstallString").ok()?;
    let path = std::path::Path::new(&uninstall_string);
    let dir = path.parent()?;
    Some(dir.to_str()?.to_string())
}

#[cfg(not(windows))]
fn get_voicemeeter_folder_impl() -> Option<String> {
    None
}

/// Map a Voicemeeter type code to its executable name.
fn exe_name_for_type(vtype: i32) -> Option<&'static str> {
    match vtype {
        1 => Some("Voicemeeter.exe"),
        2 => Some("VoicemeeterProB.exe"),
        3 | 6 => Some("VoicemeeterPro.exe"),
        _ => None,
    }
}

/// Launch the Voicemeeter application for the given type.
///
/// * `vtype` — `1` (Basic), `2` (Banana), `3` (Potato), `6` (Potato x64)
///
/// Returns `-2` for unknown type, `-1` if not installed, or `0` on success.
#[no_mangle]
pub extern "system" fn VBVMR_RunVoicemeeter(vtype: i32) -> i32 {
    let exe_name = match exe_name_for_type(vtype) {
        Some(n) => n,
        None => return -2,
    };
    let folder = match get_voicemeeter_folder_impl() {
        Some(f) => f,
        None => return -1,
    };
    let exe_path = format!("{}\\{}", folder, exe_name);
    match std::process::Command::new(&exe_path).spawn() {
        Ok(_) => 0,
        Err(_) => -1,
    }
}
