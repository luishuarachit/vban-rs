//! Voicemeeter kind identification and channel layout.

/// Identifies a Voicemeeter product variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KindId {
    /// Voicemeeter Basic (type 1).
    Basic = 1,
    /// Voicemeeter Banana (type 2).
    Banana = 2,
    /// Voicemeeter Potato (type 3).
    Potato = 3,
}

impl KindId {
    /// Create from the raw type byte in an RT packet.
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::Basic),
            2 => Some(Self::Banana),
            3 => Some(Self::Potato),
            _ => None,
        }
    }
}

/// Channel counts for a specific Voicemeeter kind.
#[derive(Debug, Clone, Copy)]
pub struct KindLayout {
    /// The Voicemeeter product type.
    pub kind: KindId,
    /// Number of physical input strips.
    pub num_phys_in: usize,
    /// Number of virtual input strips.
    pub num_virt_in: usize,
    /// Number of physical output buses.
    pub num_phys_out: usize,
    /// Number of virtual output buses.
    pub num_virt_out: usize,
    /// Total number of strips (physical + virtual + AUX).
    pub num_strips: usize,
    /// Total number of buses (A + B).
    pub num_buses: usize,
    /// Number of strip level entries in the RT stream.
    pub num_strip_levels: usize,
    /// Number of bus level entries in the RT stream.
    pub num_bus_levels: usize,
}

impl KindLayout {
    /// Get the channel layout for a given Voicemeeter kind.
    pub fn for_kind(kind: KindId) -> Self {
        match kind {
            KindId::Basic => Self {
                kind,
                num_phys_in: 2,
                num_virt_in: 1,
                num_phys_out: 1,
                num_virt_out: 1,
                num_strips: 3,
                num_buses: 2,
                num_strip_levels: 2 * 2 + 8,
                num_bus_levels: 8 * (1 + 1),
            },
            KindId::Banana => Self {
                kind,
                num_phys_in: 3,
                num_virt_in: 2,
                num_phys_out: 3,
                num_virt_out: 2,
                num_strips: 5,
                num_buses: 5,
                num_strip_levels: 2 * 3 + 8 * 2,
                num_bus_levels: 8 * (3 + 2),
            },
            KindId::Potato => Self {
                kind,
                num_phys_in: 5,
                num_virt_in: 3,
                num_phys_out: 5,
                num_virt_out: 3,
                num_strips: 8,
                num_buses: 8,
                num_strip_levels: 2 * 5 + 8 * 3,
                num_bus_levels: 8 * (5 + 3),
            },
        }
    }
}
