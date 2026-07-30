//! Strip abstractions for controlling Voicemeeter channels.

use vban_core::VbanError;

use crate::command::CommandClient;

/// High-level strip abstraction over a TEXT command interface.
pub struct Strip<'a> {
    client: &'a CommandClient,
    index: usize,
}

impl<'a> Strip<'a> {
    /// Create a new strip controller for the given strip index.
    pub fn new(client: &'a CommandClient, index: usize) -> Self {
        Self { client, index }
    }

    fn param(&self, field: &str) -> String {
        format!("Strip[{}].{}", self.index, field)
    }

    /// Mute or unmute this strip.
    pub fn set_mute(&self, mute: bool) -> Result<(), VbanError> {
        self.client
            .set_float(&self.param("Mute"), if mute { 1.0 } else { 0.0 })
    }

    /// Set the strip gain in dB.
    pub fn set_gain(&self, gain_db: f32) -> Result<(), VbanError> {
        self.client.set_float(&self.param("Gain"), gain_db)
    }

    /// Enable or disable mono mode.
    pub fn set_mono(&self, mono: bool) -> Result<(), VbanError> {
        self.client
            .set_float(&self.param("Mono"), if mono { 1.0 } else { 0.0 })
    }

    /// Enable or disable solo mode.
    pub fn set_solo(&self, solo: bool) -> Result<(), VbanError> {
        self.client
            .set_float(&self.param("Solo"), if solo { 1.0 } else { 0.0 })
    }

    /// Route this strip to a bus (0=A1, 1=A2, 2=A3, 3=A4, 4=A5, 5=B1, 6=B2, 7=B3).
    pub fn set_bus(&self, bus: usize, on: bool) -> Result<(), VbanError> {
        let bus_name = match bus {
            0 => "A1",
            1 => "A2",
            2 => "A3",
            3 => "A4",
            4 => "A5",
            5 => "B1",
            6 => "B2",
            7 => "B3",
            _ => return Ok(()),
        };
        self.client
            .set_float(&self.param(bus_name), if on { 1.0 } else { 0.0 })
    }

    /// Set the strip label text.
    pub fn set_label(&self, label: &str) -> Result<(), VbanError> {
        self.client.set_string(&self.param("Label"), label)
    }

    /// Set the strip name.
    pub fn set_name(&self, name: &str) -> Result<(), VbanError> {
        self.client.set_string(&self.param("name"), name)
    }

    /// Enable or disable the strip EQ.
    pub fn set_eq_on(&self, on: bool) -> Result<(), VbanError> {
        self.client
            .set_float(&self.param("EQ.on"), if on { 1.0 } else { 0.0 })
    }
}
