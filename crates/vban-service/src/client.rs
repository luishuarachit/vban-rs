//! High-level Voicemeeter client with RT state mirror.

use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::Duration;

use vban_core::header::{HEADER_SIZE, MAGIC};
use vban_core::protocol::SubProtocol;
use vban_core::service::ServiceType;
use vban_core::stream_name::StreamName;
use vban_core::VbanError;
use vban_rt::RtClient;
use vban_rt::VbanRtPacketNbs0;
use vban_rt::VoicemeeterState;
use vban_text::TextClient;

use crate::kinds::{KindId, KindLayout};

/// High-level Voicemeeter client that orchestrates TEXT and RT communication.
///
/// Call [`login`](VmClient::login) to establish the PING/PONG handshake and
/// start the RT data stream. Use `VmClient::strip` and `VmClient::bus` for typed parameter control.
pub struct VmClient {
    text: TextClient,
    rt: Option<RtClient>,
    state: Option<Arc<VoicemeeterState>>,
    kind: Option<KindLayout>,
}

impl VmClient {
    /// Create a new `VmClient` with the given connection parameters.
    ///
    /// Does not connect — call [`login`](VmClient::login) to start communication.
    pub fn new(host: &str, port: u16, stream_name: &str) -> Result<Self, VbanError> {
        let text = TextClient::new(host, port, stream_name)?;
        Ok(Self {
            text,
            rt: None,
            state: None,
            kind: None,
        })
    }

    /// Perform PING/PONG handshake and start the RT stream.
    pub fn login(&mut self, host: &str, port: u16) -> Result<(), VbanError> {
        let target: SocketAddr = format!("{}:{}", host, port)
            .parse()
            .map_err(|e| VbanError::IoError(io::Error::new(io::ErrorKind::InvalidInput, e)))?;

        let socket = UdpSocket::bind("0.0.0.0:0").map_err(VbanError::IoError)?;
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .map_err(VbanError::IoError)?;
        socket
            .set_write_timeout(Some(Duration::from_secs(2)))
            .map_err(VbanError::IoError)?;

        let name = StreamName::new("PING0").map_err(|_| VbanError::Unexpected)?;
        let mut hdr = [0u8; HEADER_SIZE];
        hdr[0..4].copy_from_slice(MAGIC);
        hdr[4] = SubProtocol::Service as u8;
        hdr[6] = ServiceType::PingPong as u8;
        hdr[8..24].copy_from_slice(name.as_bytes());

        let ping_payload = build_ping_payload();
        let mut ping_packet = Vec::with_capacity(HEADER_SIZE + ping_payload.len());
        ping_packet.extend_from_slice(&hdr);
        ping_packet.extend_from_slice(&ping_payload);

        socket
            .send_to(&ping_packet, target)
            .map_err(VbanError::IoError)?;

        let mut buf = [0u8; 2048];
        let (n, _) = socket
            .recv_from(&mut buf)
            .map_err(|_| VbanError::NoServer)?;

        if n < HEADER_SIZE || &buf[..4] != MAGIC {
            return Err(VbanError::InvalidMagic);
        }
        let nbc = buf[6];
        if nbc != ServiceType::PingPong as u8 {
            return Err(VbanError::Unexpected);
        }

        let detected_kind = if n >= 28 + 16 {
            let vt = buf[28];
            KindId::from_u8(vt).unwrap_or(KindId::Basic)
        } else {
            KindId::Basic
        };

        self.kind = Some(KindLayout::for_kind(detected_kind));

        let mut rt = RtClient::new(host, port).map_err(|_| VbanError::Unexpected)?;
        rt.start();

        self.state = Some(rt.state().clone());
        self.rt = Some(rt);

        Ok(())
    }

    /// Stop the RT stream and release resources.
    pub fn logout(&mut self) {
        if let Some(mut rt) = self.rt.take() {
            rt.stop();
        }
        self.state = None;
        self.kind = None;
    }

    /// Send a raw TEXT command.
    pub fn send_text(&self, command: &str) -> Result<(), VbanError> {
        self.text.send(command)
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

    /// Access the RT state mirror.
    pub fn state(&self) -> Option<&Arc<VoicemeeterState>> {
        self.state.as_ref()
    }

    /// Returns the detected Voicemeeter kind layout.
    pub fn kind(&self) -> Option<&KindLayout> {
        self.kind.as_ref()
    }

    /// Check if parameters changed since last check.
    pub fn is_parameters_dirty(&self) -> bool {
        self.state
            .as_ref()
            .map(|s| s.is_parameters_dirty())
            .unwrap_or(false)
    }

    /// Clear the parameters-dirty flag after reading.
    pub fn clear_dirty(&self) {
        if let Some(s) = self.state.as_ref() {
            s.clear_dirty();
        }
    }

    /// Read a float level value from the RT state mirror.
    pub fn get_level(&self, level_type: i32, channel: usize) -> Option<f32> {
        let nbs0 = self.state.as_ref()?.read_nbs0()?;
        match level_type {
            0..=2 => nbs0.strip_level(channel),
            3 => nbs0.bus_level(channel),
            _ => None,
        }
    }

    /// Read the Voicemeeter type from the state mirror.
    pub fn get_voicemeeter_type(&self) -> Option<i32> {
        self.state
            .as_ref()?
            .read_nbs0()
            .map(|p| p.voicemeeter_type as i32)
    }

    /// Read the Voicemeeter version as a packed integer.
    pub fn get_voicemeeter_version(&self) -> Option<i32> {
        let nbs0 = self.state.as_ref()?.read_nbs0()?;
        let v = nbs0.voicemeeter_version;
        Some((v[3] as i32) << 24 | (v[2] as i32) << 16 | (v[1] as i32) << 8 | v[0] as i32)
    }

    /// Look up a float parameter from the state mirror.
    pub fn get_parameter_float(&self, param: &str) -> Option<f32> {
        let nbs0 = self.state.as_ref()?.read_nbs0()?;
        parse_float_param(&nbs0, param)
    }

    /// Look up a string parameter from the state mirror.
    pub fn get_parameter_string(&self, param: &str) -> Option<String> {
        let nbs0 = self.state.as_ref()?.read_nbs0()?;
        parse_string_param(&nbs0, param)
    }
}

fn parse_float_param(nbs0: &VbanRtPacketNbs0, param: &str) -> Option<f32> {
    let (kind, idx, field) = parse_param_name(param)?;
    let state = match kind {
        's' => nbs0.strip_states.get(idx)?,
        'b' => nbs0.bus_states.get(idx)?,
        _ => return None,
    };
    match (kind, field) {
        ('s', "Mute") => Some(if *state & 0x0000_0001 != 0 { 1.0 } else { 0.0 }),
        ('s', "Solo") => Some(if *state & 0x0000_0002 != 0 { 1.0 } else { 0.0 }),
        ('s', "Mono") => Some(if *state & 0x0000_0004 != 0 { 1.0 } else { 0.0 }),
        ('s', "EQ.on") => Some(if *state & 0x0000_0100 != 0 { 1.0 } else { 0.0 }),
        ('s', "Gain") => nbs0.gain_layers.first()?.get(idx).map(|&v| v as f32 * 0.01),
        ('s', "A1") => Some(if *state & 0x0000_1000 != 0 { 1.0 } else { 0.0 }),
        ('s', "A2") => Some(if *state & 0x0000_2000 != 0 { 1.0 } else { 0.0 }),
        ('s', "A3") => Some(if *state & 0x0000_4000 != 0 { 1.0 } else { 0.0 }),
        ('s', "A4") => Some(if *state & 0x0000_8000 != 0 { 1.0 } else { 0.0 }),
        ('s', "A5") => Some(if *state & 0x0008_0000 != 0 { 1.0 } else { 0.0 }),
        ('s', "B1") => Some(if *state & 0x0001_0000 != 0 { 1.0 } else { 0.0 }),
        ('s', "B2") => Some(if *state & 0x0002_0000 != 0 { 1.0 } else { 0.0 }),
        ('s', "B3") => Some(if *state & 0x0004_0000 != 0 { 1.0 } else { 0.0 }),
        ('b', "Mute") => Some(if *state & 0x0000_0001 != 0 { 1.0 } else { 0.0 }),
        ('b', "Mono") => Some(if *state & 0x0000_0004 != 0 { 1.0 } else { 0.0 }),
        ('b', "EQ.on") => Some(if *state & 0x0000_0100 != 0 { 1.0 } else { 0.0 }),
        ('b', "Gain") => nbs0.bus_gains.get(idx).map(|&v| v as f32 * 0.01),
        _ => None,
    }
}

fn parse_string_param(nbs0: &VbanRtPacketNbs0, param: &str) -> Option<String> {
    let (kind, idx, field) = parse_param_name(param)?;
    if field != "Label" {
        return None;
    }
    let buf = match kind {
        's' => &nbs0.strip_labels,
        'b' => &nbs0.bus_labels,
        _ => return None,
    };
    if idx >= 8 {
        return None;
    }
    let start = idx * 60;
    let chunk = buf.get(start..start + 60)?;
    let end = chunk.iter().position(|&b| b == 0).unwrap_or(60);
    Some(String::from_utf8_lossy(&chunk[..end]).to_string())
}

/// Parse a parameter name like `"Strip[0].Mute"` into `(kind, index, field)`.
///
/// Returns `None` if the name does not match the `Strip[N].<field>` or
/// `Bus[N].<field>` pattern.
pub fn parse_param_name(name: &str) -> Option<(char, usize, &str)> {
    if let Some(rest) = name.strip_prefix("Strip[") {
        let (idx_str, field) = rest.split_once("].")?;
        let idx: usize = idx_str.parse().ok()?;
        Some(('s', idx, field))
    } else if let Some(rest) = name.strip_prefix("Bus[") {
        let (idx_str, field) = rest.split_once("].")?;
        let idx: usize = idx_str.parse().ok()?;
        Some(('b', idx, field))
    } else {
        None
    }
}

fn build_ping_payload() -> Vec<u8> {
    let mut payload = vec![0u8; 676];
    payload[0..4].copy_from_slice(&(0x0000_0001u32).to_le_bytes());
    payload[4..8].copy_from_slice(&(0x0001_0000u32).to_le_bytes());
    payload[12..16].copy_from_slice(&48000u32.to_le_bytes());
    payload[16..20].copy_from_slice(&8000u32.to_le_bytes());
    payload[20..24].copy_from_slice(&192000u32.to_le_bytes());
    let dev = b"vban-rs Rust Client\0";
    payload[124..124 + dev.len()].copy_from_slice(dev);
    let app = b"vban-rs\0";
    payload[252..252 + app.len()].copy_from_slice(app);
    payload
}
