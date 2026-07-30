//! Thread-safe state mirror for Voicemeeter RT data.

use std::sync::RwLock;

use crate::nbs0::VbanRtPacketNbs0;
use crate::nbs1::VbanRtPacketNbs1;

/// Thread-safe mirror of the latest Voicemeeter RT state.
///
/// Updated atomically by [`RtClient`](crate::client::RtClient) on each valid packet. Readers never
/// block writers (`RwLock`). Dirty detection uses byte-level comparison
/// with the previous snapshot.
pub struct VoicemeeterState {
    nbs0: RwLock<Option<VbanRtPacketNbs0>>,
    nbs1: RwLock<Option<VbanRtPacketNbs1>>,
    nbs0_prev: RwLock<Option<VbanRtPacketNbs0>>,
    pdirty: RwLock<bool>,
}

impl Default for VoicemeeterState {
    fn default() -> Self {
        Self::new()
    }
}

impl VoicemeeterState {
    /// Create a new empty state mirror.
    pub fn new() -> Self {
        Self {
            nbs0: RwLock::new(None),
            nbs1: RwLock::new(None),
            nbs0_prev: RwLock::new(None),
            pdirty: RwLock::new(false),
        }
    }

    /// Update NBS0 state and mark dirty if changed.
    pub fn update_nbs0(&self, packet: VbanRtPacketNbs0) {
        {
            let mut prev = self.nbs0_prev.write().expect("lock poisoned");
            let mut nbs0 = self.nbs0.write().expect("lock poisoned");
            *prev = nbs0.take();
            *nbs0 = Some(packet);
        }
        self.detect_dirty();
    }

    /// Update NBS1 state and mark dirty.
    pub fn update_nbs1(&self, packet: VbanRtPacketNbs1) {
        {
            let mut nbs1 = self.nbs1.write().expect("lock poisoned");
            *nbs1 = Some(packet);
        }
        // NBS1 updates always mark dirty (params changed)
        let mut pdirty = self.pdirty.write().expect("lock poisoned");
        *pdirty = true;
    }

    /// Read the current NBS0 state.
    pub fn read_nbs0(&self) -> Option<VbanRtPacketNbs0> {
        self.nbs0.read().expect("lock poisoned").clone()
    }

    /// Read the current NBS1 state.
    pub fn read_nbs1(&self) -> Option<VbanRtPacketNbs1> {
        self.nbs1.read().expect("lock poisoned").clone()
    }

    /// Returns true if parameters changed since last check.
    pub fn is_parameters_dirty(&self) -> bool {
        *self.pdirty.read().expect("lock poisoned")
    }

    /// Clear the dirty flag.
    pub fn clear_dirty(&self) {
        let mut pdirty = self.pdirty.write().expect("lock poisoned");
        *pdirty = false;
    }

    fn detect_dirty(&self) {
        let nbs0 = self.nbs0.read().expect("lock poisoned");
        let prev = self.nbs0_prev.read().expect("lock poisoned");

        let changed = match (nbs0.as_ref(), prev.as_ref()) {
            (Some(curr), Some(prev)) => {
                curr.voicemeeter_type != prev.voicemeeter_type
                    || curr.samplerate != prev.samplerate
                    || curr.strip_states != prev.strip_states
                    || curr.bus_states != prev.bus_states
                    || curr.gain_layers != prev.gain_layers
                    || curr.bus_gains != prev.bus_gains
                    || curr.strip_labels != prev.strip_labels
                    || curr.bus_labels != prev.bus_labels
            }
            (Some(_), None) => true,
            _ => false,
        };

        if changed {
            let mut pdirty = self.pdirty.write().expect("lock poisoned");
            *pdirty = true;
        }
    }
}
