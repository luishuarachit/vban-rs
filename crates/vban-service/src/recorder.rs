//! Recorder control (play/stop/record/goto/load).

use vban_core::VbanError;

use crate::command::CommandClient;

/// Controls Voicemeeter's built-in recorder.
pub struct Recorder<'a> {
    client: &'a CommandClient,
}

impl<'a> Recorder<'a> {
    /// Create a new recorder controller.
    pub fn new(client: &'a CommandClient) -> Self {
        Self { client }
    }

    fn cmd(&self, action: &str) -> Result<(), VbanError> {
        self.client.set_float(&format!("Recorder.{}", action), 1.0)
    }

    /// Start playback.
    pub fn play(&self) -> Result<(), VbanError> {
        self.cmd("Play")
    }

    /// Stop playback.
    pub fn stop(&self) -> Result<(), VbanError> {
        self.cmd("Stop")
    }

    /// Start recording.
    pub fn record(&self) -> Result<(), VbanError> {
        self.cmd("Record")
    }

    /// Pause playback or recording.
    pub fn pause(&self) -> Result<(), VbanError> {
        self.cmd("Pause")
    }

    /// Go to the start of the current file.
    pub fn goto_start(&self) -> Result<(), VbanError> {
        self.cmd("gotoStart")
    }

    /// Load a file into the recorder.
    pub fn load(&self, filepath: &str) -> Result<(), VbanError> {
        self.client.set_string("Recorder.load", filepath)
    }

    /// Enable or disable loop mode.
    pub fn set_loop(&self, enabled: bool) -> Result<(), VbanError> {
        self.client
            .set_float("Recorder.looping", if enabled { 1.0 } else { 0.0 })
    }
}
