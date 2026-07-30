#![deny(missing_docs)]

//! C ABI compatible with `VoicemeeterRemote64.dll`.
//!
//! Drop-in replacement for the Voicemeeter Remote DLL that uses the VBAN
//! protocol over UDP instead of shared-memory IPC. Aiming for full API
//! parity (except audio callbacks).

/// FFI: `VBVMR_AudioCallbackRegister`, `VBVMR_AudioCallbackStart/Stop/Unregister`.
pub mod audio_cb;
/// FFI: `VBVMR_Input_*`, `VBVMR_Output_*` device enumeration.
pub mod device;
/// FFI: `VBVMR_GetLevel`.
pub mod level;
/// FFI: `VBVMR_Login`, `VBVMR_LoginEx`, `VBVMR_Logout`.
pub mod login;
/// FFI: `VBVMR_MacroButton_*`.
pub mod macro_button;
/// FFI: `VBVMR_GetMidiMessage`, `VBVMR_SendMidiMessage`.
pub mod midi;
/// FFI: `VBVMR_SetParameterFloat`, `VBVMR_SetParameters`, `VBVMR_GetParameterFloat`,
/// `VBVMR_GetParameterStringA`, `VBVMR_IsParametersDirty`.
pub mod param;
/// FFI: `VBVMR_RunVoicemeeter`.
pub mod run_vm;
/// FFI: global `VmClient` singleton.
pub mod state;
/// FFI: `VBVMR_GetVoicemeeterType`, `VBVMR_GetVoicemeeterVersion`.
pub mod type_ver;
