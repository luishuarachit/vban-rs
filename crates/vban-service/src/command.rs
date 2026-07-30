//! Low-level TEXT command client and helpers.

use vban_core::VbanError;
use vban_text::TextClient;

/// Wraps a [`TextClient`] with convenience methods for parameter commands.
pub struct CommandClient {
    text: TextClient,
}

impl CommandClient {
    /// Create a new command client wrapping an existing text client.
    pub fn new(text: TextClient) -> Self {
        Self { text }
    }

    /// Set a float parameter via TEXT.
    pub fn set_float(&self, param: &str, value: f32) -> Result<(), VbanError> {
        let cmd = format!("{}={};", param, value);
        self.text.send(&cmd)
    }

    /// Set a string parameter via TEXT.
    pub fn set_string(&self, param: &str, value: &str) -> Result<(), VbanError> {
        let cmd = format!("{}={};", param, value);
        self.text.send(&cmd)
    }

    /// Send a raw TEXT script.
    pub fn send_script(&self, script: &str) -> Result<(), VbanError> {
        self.text.send(script)
    }

    /// Show the Voicemeeter UI.
    pub fn show(&self) -> Result<(), VbanError> {
        self.text.send("Show;\0")
    }

    /// Hide the Voicemeeter UI.
    pub fn hide(&self) -> Result<(), VbanError> {
        self.text.send("Hide;\0")
    }

    /// Restart Voicemeeter's audio engine.
    pub fn restart(&self) -> Result<(), VbanError> {
        self.text.send("Restart;\0")
    }

    /// Shut down Voicemeeter.
    pub fn shutdown(&self) -> Result<(), VbanError> {
        self.text.send("Shutdown;\0")
    }
}
