//! Bus abstractions for controlling Voicemeeter output channels.

use vban_core::VbanError;

use crate::command::CommandClient;

/// High-level bus abstraction over a TEXT command interface.
pub struct Bus<'a> {
    client: &'a CommandClient,
    index: usize,
}

impl<'a> Bus<'a> {
    /// Create a new bus controller for the given bus index.
    pub fn new(client: &'a CommandClient, index: usize) -> Self {
        Self { client, index }
    }

    fn param(&self, field: &str) -> String {
        format!("Bus[{}].{}", self.index, field)
    }

    /// Mute or unmute this bus.
    pub fn set_mute(&self, mute: bool) -> Result<(), VbanError> {
        self.client
            .set_float(&self.param("Mute"), if mute { 1.0 } else { 0.0 })
    }

    /// Set the bus gain in dB.
    pub fn set_gain(&self, gain_db: f32) -> Result<(), VbanError> {
        self.client.set_float(&self.param("Gain"), gain_db)
    }

    /// Enable or disable mono mode.
    pub fn set_mono(&self, mono: bool) -> Result<(), VbanError> {
        self.client
            .set_float(&self.param("Mono"), if mono { 1.0 } else { 0.0 })
    }

    /// Enable or disable the bus EQ.
    pub fn set_eq_on(&self, on: bool) -> Result<(), VbanError> {
        self.client
            .set_float(&self.param("EQ.on"), if on { 1.0 } else { 0.0 })
    }

    /// Set the bus label text.
    pub fn set_label(&self, label: &str) -> Result<(), VbanError> {
        self.client.set_string(&self.param("Label"), label)
    }

    /// Set the bus output mode.
    pub fn set_mode(&self, mode: &str) -> Result<(), VbanError> {
        self.client.set_string(&self.param("mode"), mode)
    }
}
