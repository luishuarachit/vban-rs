//! NBS1 packet parser — per-strip EQ, compressor, gate, denoiser, sends, pitch.

use vban_core::VbanError;

/// Size of each VMParamStrip structure.
pub const VMPARAMSTRIP_SIZE: usize = 174;

/// Number of strips in an NBS1 packet.
pub const NUM_STRIPS: usize = 16;

/// Size of the common prefix in an NBS1 body (after 28-byte header).
pub const NBS1_COMMON_SIZE: usize = 16;

/// Size of a complete NBS1 RT packet body.
pub const NBS1_BODY_SIZE: usize = NBS1_COMMON_SIZE + NUM_STRIPS * VMPARAMSTRIP_SIZE;

/// Processed parametric EQ band for one strip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParametricEqBand {
    /// Whether this EQ band is enabled.
    pub on: bool,
    /// EQ filter type (0=Peak, 1=LowShelf, 2=HighShelf, 3=LowPass, 4=HighPass, etc.).
    pub eq_type: u8,
    /// Gain in dB.
    pub gain: f32,
    /// Frequency in Hz.
    pub freq: f32,
    /// Quality factor.
    pub q: f32,
}

/// Compressor settings for one strip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompressorSettings {
    /// Input gain in dB.
    pub gain_in: f32,
    /// Attack time in ms.
    pub attack_ms: f32,
    /// Release time in ms.
    pub release_ms: f32,
    /// Knee width in dB.
    pub knee: f32,
    /// Compression ratio.
    pub ratio: f32,
    /// Threshold in dB.
    pub threshold: f32,
    /// Whether the compressor is enabled.
    pub enabled: bool,
    /// Whether auto makeup gain is enabled.
    pub auto_makeup: bool,
    /// Output gain in dB.
    pub gain_out: f32,
}

/// Gate settings for one strip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateSettings {
    /// Threshold in dB.
    pub threshold_in: f32,
    /// Maximum damping in dB.
    pub damping_max: f32,
    /// Band-pass sidechain frequency in Hz.
    pub bp_sidechain: f32,
    /// Attack time in ms.
    pub attack_ms: f32,
    /// Hold time in ms.
    pub hold_ms: f32,
    /// Release time in ms.
    pub release_ms: f32,
}

/// Pitch shifter settings for one strip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitchSettings {
    /// Whether pitch shifting is enabled.
    pub enabled: bool,
    /// Dry/wet mix ratio.
    pub dry_wet: f32,
    /// Pitch shift value in semitones.
    pub value: f32,
    /// Low formant correction.
    pub formant_lo: f32,
    /// Mid formant correction.
    pub formant_med: f32,
    /// High formant correction.
    pub formant_hi: f32,
}

/// Parsed per-strip parameters from an NBS1 packet.
#[derive(Debug, Clone, PartialEq)]
pub struct VbanVMParamStrip {
    /// Strip mode / configuration flags.
    pub mode: u32,
    /// Audibility knob value (0.0 = silence, 1.0 = nominal).
    pub audibility_knob: f32,
    /// Pan/Stereo balance positions [pan_x, pan_y, panorama, balance, x2, y2].
    pub positions: [f32; 6],
    /// EQ band gains for 3-band fixed EQ [low, mid, high] in dB.
    pub eq_gains: [f32; 3],
    /// 6-band parametric EQ.
    pub parametric_eq: [ParametricEqBand; 6],
    /// Bus send levels [A1, A2, A3, A4] (4 hardware output channels).
    pub sends: [f32; 4],
    /// Compressor settings.
    pub compressor: CompressorSettings,
    /// Gate/expander settings.
    pub gate: GateSettings,
    /// Denoiser threshold in dB.
    pub denoiser_threshold: f32,
    /// Pitch shifter settings.
    pub pitch: PitchSettings,
}

impl VbanVMParamStrip {
    /// Create a zeroed default param strip.
    fn default() -> Self {
        Self {
            mode: 0,
            audibility_knob: 0.0,
            positions: [0.0; 6],
            eq_gains: [0.0; 3],
            parametric_eq: [ParametricEqBand {
                on: false,
                eq_type: 0,
                gain: 0.0,
                freq: 0.0,
                q: 0.0,
            }; 6],
            sends: [0.0; 4],
            compressor: CompressorSettings {
                gain_in: 0.0,
                attack_ms: 0.0,
                release_ms: 0.0,
                knee: 0.0,
                ratio: 0.0,
                threshold: 0.0,
                enabled: false,
                auto_makeup: false,
                gain_out: 0.0,
            },
            gate: GateSettings {
                threshold_in: 0.0,
                damping_max: 0.0,
                bp_sidechain: 0.0,
                attack_ms: 0.0,
                hold_ms: 0.0,
                release_ms: 0.0,
            },
            denoiser_threshold: 0.0,
            pitch: PitchSettings {
                enabled: false,
                dry_wet: 0.0,
                value: 0.0,
                formant_lo: 0.0,
                formant_med: 0.0,
                formant_hi: 0.0,
            },
        }
    }

    fn parse(data: &[u8]) -> Self {
        if data.len() < VMPARAMSTRIP_SIZE {
            return Self::default();
        }
        let mode = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);

        let audibility_knob = i16::from_le_bytes([data[8], data[9]]) as f32 * 0.01;

        let positions = [
            i16::from_le_bytes([data[10], data[11]]) as f32 * 0.01,
            i16::from_le_bytes([data[12], data[13]]) as f32 * 0.01,
            i16::from_le_bytes([data[14], data[15]]) as f32 * 0.01,
            i16::from_le_bytes([data[16], data[17]]) as f32 * 0.01,
            i16::from_le_bytes([data[114], data[115]]) as f32 * 0.01,
            i16::from_le_bytes([data[116], data[117]]) as f32 * 0.01,
        ];

        let eq_gains = [
            i16::from_le_bytes([data[18], data[19]]) as f32 * 0.01,
            i16::from_le_bytes([data[20], data[21]]) as f32 * 0.01,
            i16::from_le_bytes([data[22], data[23]]) as f32 * 0.01,
        ];

        let parametric_eq = {
            let mut bands = [ParametricEqBand {
                on: false,
                eq_type: 0,
                gain: 0.0,
                freq: 0.0,
                q: 0.0,
            }; 6];
            for i in 0..6 {
                bands[i] = ParametricEqBand {
                    on: data[24 + i] != 0,
                    eq_type: data[30 + i],
                    gain: f32::from_le_bytes([
                        data[36 + i * 4],
                        data[37 + i * 4],
                        data[38 + i * 4],
                        data[39 + i * 4],
                    ]),
                    freq: f32::from_le_bytes([
                        data[60 + i * 4],
                        data[61 + i * 4],
                        data[62 + i * 4],
                        data[63 + i * 4],
                    ]),
                    q: f32::from_le_bytes([
                        data[84 + i * 4],
                        data[85 + i * 4],
                        data[86 + i * 4],
                        data[87 + i * 4],
                    ]),
                };
            }
            bands
        };

        let sends = [
            i16::from_le_bytes([data[118], data[119]]) as f32 * 0.01,
            i16::from_le_bytes([data[120], data[121]]) as f32 * 0.01,
            i16::from_le_bytes([data[122], data[123]]) as f32 * 0.01,
            i16::from_le_bytes([data[124], data[125]]) as f32 * 0.01,
        ];

        let compressor = CompressorSettings {
            gain_in: i16::from_le_bytes([data[130], data[131]]) as f32 * 0.01,
            attack_ms: u16::from_le_bytes([data[132], data[133]]) as f32 * 0.1,
            release_ms: u16::from_le_bytes([data[134], data[135]]) as f32 * 0.1,
            knee: i16::from_le_bytes([data[136], data[137]]) as f32 * 0.01,
            ratio: i16::from_le_bytes([data[138], data[139]]) as f32 * 0.01,
            threshold: i16::from_le_bytes([data[140], data[141]]) as f32 * 0.01,
            enabled: data[142] != 0,
            auto_makeup: data[144] != 0,
            gain_out: i16::from_le_bytes([data[146], data[147]]) as f32 * 0.01,
        };

        let gate = GateSettings {
            threshold_in: i16::from_le_bytes([data[148], data[149]]) as f32 * 0.01,
            damping_max: i16::from_le_bytes([data[150], data[151]]) as f32 * 0.01,
            bp_sidechain: u16::from_le_bytes([data[152], data[153]]) as f32 * 0.1,
            attack_ms: u16::from_le_bytes([data[154], data[155]]) as f32 * 0.1,
            hold_ms: u16::from_le_bytes([data[156], data[157]]) as f32 * 0.1,
            release_ms: u16::from_le_bytes([data[158], data[159]]) as f32 * 0.1,
        };

        let denoiser_threshold = i16::from_le_bytes([data[160], data[161]]) as f32 * 0.01;

        let pitch = PitchSettings {
            enabled: data[162] != 0,
            dry_wet: i16::from_le_bytes([data[164], data[165]]) as f32 * 0.01,
            value: i16::from_le_bytes([data[166], data[167]]) as f32 * 0.01,
            formant_lo: i16::from_le_bytes([data[168], data[169]]) as f32 * 0.01,
            formant_med: i16::from_le_bytes([data[170], data[171]]) as f32 * 0.01,
            formant_hi: i16::from_le_bytes([data[172], data[173]]) as f32 * 0.01,
        };

        Self {
            mode,
            audibility_knob,
            positions,
            eq_gains,
            parametric_eq,
            sends,
            compressor,
            gate,
            denoiser_threshold,
            pitch,
        }
    }
}

/// Parsed NBS1 RT packet data.
#[derive(Debug, Clone, PartialEq)]
pub struct VbanRtPacketNbs1 {
    /// Voicemeeter type (1=Basic, 2=Banana, 3=Potato).
    pub voicemeeter_type: u8,
    /// Per-strip parametric parameters (16 strips).
    pub strips: [VbanVMParamStrip; NUM_STRIPS],
}

impl VbanRtPacketNbs1 {
    /// Parse an NBS1 packet body starting at offset 28 of the full datagram.
    pub fn parse(data: &[u8]) -> Result<Self, VbanError> {
        if data.len() < NBS1_BODY_SIZE {
            return Err(VbanError::TooShort);
        }
        let voicemeeter_type = data[0];

        let strips = std::array::from_fn(|i| {
            let off = NBS1_COMMON_SIZE + i * VMPARAMSTRIP_SIZE;
            VbanVMParamStrip::parse(&data[off..off + VMPARAMSTRIP_SIZE])
        });

        Ok(Self {
            voicemeeter_type,
            strips,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_dummy_nbs1() -> Vec<u8> {
        let mut buf = vec![0u8; NBS1_BODY_SIZE];
        buf[0] = 3;
        // Strip 0: set mode (at strip data offset 0), audibility, first EQ band
        buf[16..20].copy_from_slice(&42u32.to_le_bytes());
        // audibility knob
        buf[24..26].copy_from_slice(&500i16.to_le_bytes());
        // first PEQ band: on=1, type=2, gain=3.0, freq=1000, q=0.7
        buf[40] = 1; // _PEQ_eqOn[0]
        buf[46] = 2; // _PEQ_eqtype[0]
        buf[52..56].copy_from_slice(&3.0f32.to_le_bytes());
        buf[76..80].copy_from_slice(&1000.0f32.to_le_bytes());
        buf[100..104].copy_from_slice(&0.7f32.to_le_bytes());
        buf
    }

    #[test]
    fn parse_valid_nbs1() {
        let data = make_dummy_nbs1();
        let pkt = VbanRtPacketNbs1::parse(&data).unwrap();
        assert_eq!(pkt.voicemeeter_type, 3);
        assert_eq!(pkt.strips[0].mode, 42);
    }

    #[test]
    fn parse_too_short() {
        let err = VbanRtPacketNbs1::parse(&[0u8; 100]).unwrap_err();
        assert_eq!(err, VbanError::TooShort);
    }

    #[test]
    fn parametric_eq_parsed() {
        let data = make_dummy_nbs1();
        let pkt = VbanRtPacketNbs1::parse(&data).unwrap();
        let band = pkt.strips[0].parametric_eq[0];
        assert!(band.on);
        assert_eq!(band.eq_type, 2);
        assert!((band.gain - 3.0).abs() < 0.001);
        assert!((band.freq - 1000.0).abs() < 0.001);
        assert!((band.q - 0.7).abs() < 0.001);
    }
}
