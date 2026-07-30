# vban-rs Technical Reference

Cross-platform Rust workspace implementing the full VBAN protocol suite as a drop-in
replacement for VoicemeeterRemote64.dll. Nine crates covering TEXT, RT (NBS0/NBS1),
Service (PING/PONG), Audio PCM, and MIDI over the VBAN protocol.

---

## Table of Contents

1. [Architecture Overview](#1-architecture-overview)
2. [vban-core — Protocol Foundations](#2-vban-core--protocol-foundations)
3. [vban-transport — UDP I/O and Rate Limiting](#3-vban-transport--udp-io-and-rate-limiting)
4. [vban-text — TEXT Command Sending](#4-vban-text--text-command-sending)
5. [vban-rt — RT State Reception](#5-vban-rt--rt-state-reception)
6. [vban-service — High-Level Client](#6-vban-service--high-level-client)
7. [vban-audio — Audio PCM Streaming](#7-vban-audio--audio-pcm-streaming)
8. [vban-midi — MIDI Messaging](#8-vban-midi--midi-messaging)
9. [vban-ffi — C ABI (VoicemeeterRemote64.dll Replacement)](#9-vban-ffi--c-abi-voicemeeterremote64dll-replacement)
10. [vban-wasm — WebAssembly Bridge](#10-vban-wasm--webassembly-bridge)
11. [Testing Strategy](#11-testing-strategy)
12. [Return Codes](#12-return-codes)

---

## 1. Architecture Overview

```
                    ┌─────────────────────────────────────────────┐
                    │                 vban-service                 │
                    │  VmClient, Strip, Bus, Recorder, Command    │
                    └──────────┬──────────────────────┬───────────┘
                               │                      │
                    ┌──────────▼──────┐      ┌────────▼──────────┐
                    │    vban-text    │      │      vban-rt      │
                    │  TextClient     │      │  RtClient, NBS0/1 │
                    │  ScriptBuilder  │      │  VoicemeeterState │
                    └──────────┬──────┘      └────────┬──────────┘
                               │                      │
                    ┌──────────▼──────────────────────▼──────────┐
                    │              vban-transport                 │
                    │     UdpTransport, RateLimiter               │
                    └──────────┬──────────────────────┬───────────┘
                               │                      │
                    ┌──────────▼──────┐      ┌────────▼──────────┐
                    │   vban-audio   │      │    vban-midi      │
                    │ AudioPacket    │      │  MidiPacket       │
                    └──────────┬──────┘      └────────┬──────────┘
                               │                      │
                    ┌──────────▼──────────────────────▼──────────┐
                    │                vban-core                    │
                    │  VbanHeader, SubProtocol, StreamName, SR   │
                    │  FrameCounter, VbanSocket, ProtocolHandler │
                    └────────────────────────────────────────────┘
```

### Crate Dependency Rules

| Crate | Depends on | Purpose |
|-------|-----------|---------|
| vban-core | (none) | Packet headers, enums, traits, errors |
| vban-transport | vban-core | UDP socket wrapper, rate limiter |
| vban-text | vban-core, vban-transport | Send TEXT commands |
| vban-rt | vban-core, vban-transport | Receive RT state (NBS0/NBS1) |
| vban-service | vban-core, vban-text, vban-rt, vban-audio, vban-midi | High-level VM client |
| vban-audio | vban-core, vban-transport | Audio PCM streaming |
| vban-midi | vban-core, vban-transport | MIDI message streaming |
| vban-ffi | vban-service | C ABI exports (`extern "system"`) |
| vban-wasm | vban-core | WebAssembly bridge (UDP via WebSocket) |

---

## 2. vban-core — Protocol Foundations

Zero external dependencies. Defines the fundamental VBAN data types.

### 2.1 VbanHeader (`vban_core::header`)

28-byte VBAN packet header. Every VBAN packet starts with exactly 28 header bytes.

```rust
use vban_core::{VbanHeader, StreamName, HEADER_SIZE, MAGIC};

// Build a TEXT header
let name = StreamName::new("Command1").unwrap();
let mut hdr = VbanHeader::new(name);
hdr.frame_counter = 42;
hdr.sr_byte = 0x40;  // TEXT sub-protocol
hdr.nb_sample = 0;
hdr.nb_channel = 0;
hdr.format = 0x10;   // UTF-8

// Serialise to bytes
let bytes: [u8; 28] = hdr.to_bytes();

// Parse from bytes
let parsed = VbanHeader::parse(&bytes).unwrap();
assert_eq!(parsed.frame_counter, 42);
```

**Field reference:**

| Offset | Field | Type | Description |
|--------|-------|------|-------------|
| 0–3 | MAGIC | `[u8; 4]` | Always `b"VBAN"` |
| 4 | sr_byte | `u8` | Upper 3 bits = SubProtocol, lower 5 = BPS index |
| 5 | nb_sample | `u8` | Samples per channel − 1 (0 = 1 sample, 255 = 256) |
| 6 | nb_channel | `u8` | Channels − 1 (0 = 1 channel, 255 = 256; for Service = ServiceType) |
| 7 | format | `u8` | Bit depth + sub-frame encoding |
| 8–23 | stream_name | `[u8; 16]` | Null-padded stream name |
| 24–27 | frame_counter | `u32` | Little-endian, wraps at `u32::MAX` |

### 2.2 SubProtocol (`vban_core::protocol`)

```rust
pub enum SubProtocol {
    Audio   = 0x00,  // Audio PCM stream
    Serial  = 0x20,  // MIDI / serial data
    Text    = 0x40,  // TEXT commands
    Service = 0x60,  // PING/PONG, RT registration
}

// Extract from a raw SR byte
let sp = SubProtocol::from_byte(0x42);  // Some(SubProtocol::Text)
```

The sub-protocol is encoded in the upper 3 bits of `sr_byte`. The mask is `0xE0`.

### 2.3 ServiceType (`vban_core::service`)

```rust
pub enum ServiceType {
    PingPong          = 0,
    ChatUtf8          = 1,
    RtPacketRegister  = 32,
    RtPacket          = 33,
    RequestReply      = 0x02,
    FnctReply         = 0x80,
}
```

Used in the NBC byte (header offset 6) when `SubProtocol::Service`.

### 2.4 StreamName (`vban_core::stream_name`)

Validated 16-byte null-padded wrapper. Construction enforces max length.

```rust
use vban_core::StreamName;

let name = StreamName::new("Command1").unwrap();
assert_eq!(name.as_str(), "Command1");
assert_eq!(name.as_bytes().len(), 16);
assert!(StreamName::new("this is way too long for vban").is_err());
```

### 2.5 Sample Rate / BPS (`vban_core::sr`)

The 25 standard BPS (baud-rate) values from the VBAN spec.

```rust
use vban_core::sr::{BPS_OPTIONS, bps_to_index, index_to_bps};

assert_eq!(bps_to_index(9600), Some(8));
assert_eq!(index_to_bps(8), Some(9600));
```

### 2.6 FrameCounter (`vban_core::frame_counter`)

Atomic 32-bit counter that wraps at `u32::MAX` per VBAN spec.

```rust
use vban_core::FrameCounter;

let fc = FrameCounter::new();
assert_eq!(fc.bump(), 0);  // returns previous value
assert_eq!(fc.bump(), 1);
assert_eq!(fc.get(), 2);
```

### 2.7 StreamType (`vban_core::stream_type`)

TEXT payload encoding:

```rust
pub enum StreamType {
    Ascii = 0x00,
    Utf8  = 0x10,
    WChar = 0x20,
}
```

### 2.8 VbanError (`vban_core::error`)

```rust
pub enum VbanError {
    TooShort,              // < 28 bytes
    InvalidMagic,          // first 4 bytes != b"VBAN"
    InvalidStreamName,     // non-UTF8, empty, or embedded nulls
    StreamNameTooLong,     // > 16 bytes
    InvalidBpsIndex,       // BPS index out of range
    NoServer,              // PING timeout
    UnknownParameter,      // unrecognised param name
    Unexpected,            // internal error
    IoError(io::Error),    // I/O error (preserves ErrorKind + source)
}
```

### 2.9 Traits (`vban_core::traits`)

Pluggable transport and extensible protocol handler system.

```rust
pub trait VbanSocket: Send + Sync {
    fn send_to(&self, buf: &[u8], addr: SocketAddr) -> io::Result<usize>;
    fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)>;
}

pub trait ProtocolHandler: Send + Sync {
    fn sub_protocol(&self) -> SubProtocol;
    fn handle(&self, header: &VbanHeader, payload: &[u8], src: SocketAddr)
        -> Result<ProtocolEvent, VbanError>;
}

pub struct PacketDispatcher {
    // Vec<Box<dyn ProtocolHandler>>
}

impl PacketDispatcher {
    pub fn new() -> Self;
    pub fn register(&mut self, handler: Box<dyn ProtocolHandler>);
}
```

---

## 3. vban-transport — UDP I/O and Rate Limiting

### 3.1 UdpTransport (`vban_transport::udp`)

Wraps `std::net::UdpSocket` and implements `VbanSocket`.

```rust
use vban_transport::UdpTransport;

let transport = UdpTransport::new().unwrap();  // random port
let transport = UdpTransport::bind(6980).unwrap();  // specific port

transport.send_to(b"hello", "127.0.0.1:6980".parse().unwrap());
let (buf, src) = transport.recv_from(&mut [0u8; 2048]).unwrap();
```

### 3.2 RateLimiter (`vban_transport::rate_limiter`)

Enforces a minimum interval between commands (default 20 ms). Required because
Voicemeeter drops packets that arrive faster than ~20 ms apart.

```rust
use vban_transport::RateLimiter;
use std::time::Duration;

let mut rl = RateLimiter::new(Duration::from_millis(50));
rl.wait_if_needed();  // first call returns immediately
// ... send command ...
rl.wait_if_needed();  // blocks if < 50 ms since last call
rl.reset();           // next call will not be delayed
```

### 3.3 AsyncUdpTransport (`vban_transport::async_udp`, feature `async`)

Bridges to `tokio::net::UdpSocket` via a global tokio runtime.

```rust
use vban_transport::AsyncUdpTransport;

let transport = AsyncUdpTransport::new().unwrap();
// Same VbanSocket interface
```

---

## 4. vban-text — TEXT Command Sending

### 4.1 TextClient (`vban_text::client`)

Sends VBAN TEXT commands to a Voicemeeter instance. Enforces rate limiting
and automatic frame counter bumping.

```rust
use vban_text::TextClient;

let client = TextClient::new("192.168.1.50", 6980, "Command1").unwrap();

// Single parameter
client.send("Strip[0].Mute=1;").unwrap();

// Multiple parameters in one packet
client.send("Strip[0].Mute=1;Strip[0].Gain=-6.0;").unwrap();
```

**Constructor:** `TextClient::new(host: &str, port: u16, stream_name: &str) -> Result<Self, VbanError>`

**Methods:**
- `send(&self, command: &str) -> Result<(), VbanError>` — sends with rate limiting + frame counter

### 4.2 ScriptBuilder (`vban_text::script`)

Composes multi-parameter scripts:

```rust
use vban_text::ScriptBuilder;

let script = ScriptBuilder::new()
    .set("Strip[0].Mute", 1)
    .set("Strip[0].Gain", -6.0)
    .set_raw("Strip[0].Label=\"My Channel\"")
    .build();

assert_eq!(script, "Strip[0].Mute=1;Strip[0].Gain=-6;Strip[0].Label=\"My Channel\";");
```

---

## 5. vban-rt — RT State Reception

### 5.1 RtClient (`vban_rt::client`)

Subscribes to Voicemeeter's real-time data stream on a background thread.
Parses NBS0 (levels, states, labels) and NBS1 (EQ, compressor, gate, sends)
packets, maintaining a thread-safe state mirror.

```rust
use vban_rt::RtClient;
use std::sync::Arc;

let mut rt = RtClient::new("192.168.1.50", 6980).unwrap();
rt.start();

// Read state from anywhere
let state: Arc<VoicemeeterState> = rt.state().clone();

// Register dirty callback
rt.on_pdirty(Box::new(|| {
    println!("Parameters changed!");
}));

// Clean shutdown
rt.stop();
```

**Methods:**
- `new(host: &str, port: u16) -> Result<Self, VbanError>`
- `start(&mut self)` — spawns receive thread + heartbeat
- `stop(&mut self)` — joins thread, stops heartbeat
- `state(&self) -> &Arc<VoicemeeterState>`
- `on_pdirty(&self, cb: Box<dyn Fn() + Send + 'static>)`

### 5.2 VbanRtPacketNbs0 (`vban_rt::nbs0`)

Parsed NBS0 RT packet (1384 bytes body). Contains strip/bus states, levels,
gain layers, and labels.

```rust
use vban_rt::VbanRtPacketNbs0;

if let Some(nbs0) = state.read_nbs0() {
    assert_eq!(nbs0.voicemeeter_type, 3);  // Potato
    assert_eq!(nbs0.samplerate, 48000);

    // Levels in dB (value * 0.01)
    let level_db: Option<f32> = nbs0.strip_level(0);
    let bus_level_db: Option<f32> = nbs0.bus_level(0);

    // State flags
    let muted: Option<bool> = nbs0.strip_has_flag(0, 0x0000_0001);  // Mute
    let solo: Option<bool>  = nbs0.strip_has_flag(0, 0x0000_0002);  // Solo

    // Labels
    let label: String = nbs0.strip_label(0);
}
```

**Key fields:**

| Field | Type | Description |
|-------|------|-------------|
| `voicemeeter_type` | `u8` | 1=Basic, 2=Banana, 3=Potato |
| `voicemeeter_version` | `[u8; 4]` | Version in LE (e.g. `[3, 0, 2, 0]` = 2.0.3) |
| `samplerate` | `u32` | Sample rate in Hz |
| `input_level_d100` | `[i16; 34]` | Strip levels in dB × 100 |
| `output_level_d100` | `[i16; 64]` | Bus levels in dB × 100 |
| `strip_states` | `[u32; 8]` | Strip state bitmasks |
| `bus_states` | `[u32; 8]` | Bus state bitmasks |
| `gain_layers` | `[[i16; 8]; 8]` | 8 gain layers per strip |
| `bus_gains` | `[i16; 8]` | Bus gains in dB × 100 |
| `strip_labels` | `[u8; 480]` | 8 × 60-byte null-terminated UTF-8 labels |
| `bus_labels` | `[u8; 480]` | 8 × 60-byte null-terminated UTF-8 labels |

### 5.3 VbanRtPacketNbs1 (`vban_rt::nbs1`)

Parsed NBS1 RT packet. Contains per-strip EQ (6-band parametric), compressor,
gate, denoiser, pitch shifter, and send levels.

```rust
use vban_rt::{VbanRtPacketNbs1, VbanVMParamStrip, VMPARAMSTRIP_SIZE};

if let Some(nbs1) = state.read_nbs1() {
    let strip0: &VbanVMParamStrip = &nbs1.strips[0];
    println!("Mode: {}", strip0.mode);
    println!("Audibility: {}", strip0.audibility_knob);

    // Parametric EQ band
    let band0 = &strip0.eq_bands[0];
    println!("EQ band 0: {} Hz, {} dB, Q={}", band0.freq, band0.gain, band0.q);
}
```

**VbanVMParamStrip fields:**

| Field | Type | Description |
|-------|------|-------------|
| `mode` | `u32` | Strip mode |
| `audibility_knob` | `f32` | 0.0 = silence, 1.0 = nominal |
| `positions` | `[f32; 6]` | Pan/stereo positions |
| `eq_gains` | `[f32; 3]` | 3-band fixed EQ [low, mid, high] in dB |
| `eq_bands` | `[ParametricEqBand; 6]` | 6-band parametric EQ |
| `compressor` | `CompressorSettings` | Compressor configuration |
| `gate` | `GateSettings` | Gate configuration |
| `denoiser` | `f32` | Denoiser threshold |
| `pitch` | `PitchSettings` | Pitch shifter |
| `sends` | `[f32; 8]` | Bus send levels |

### 5.4 VoicemeeterState (`vban_rt::state`)

Thread-safe state mirror updated atomically by `RtClient`. Readers never
block writers (`RwLock`).

```rust
use vban_rt::VoicemeeterState;

// Read snapshots (always safe, non-blocking)
let nbs0: Option<VbanRtPacketNbs0> = state.read_nbs0();
let nbs1: Option<VbanRtPacketNbs1> = state.read_nbs1();

// Dirty tracking
let dirty = state.is_parameters_dirty();
state.clear_dirty();
```

### 5.5 EventDispatcher (`vban_rt::events`)

Callback registration for dirty-state notifications:

```rust
use vban_rt::EventDispatcher;

let events = EventDispatcher::new();
events.on_pdirty(Box::new(|| println!("Dirty!")));
```

### 5.6 SubscriptionHeartbeat (`vban_rt::subscription`)

Sends periodic `RTPACKETREGISTER` packets every 10 seconds to keep the
RT data stream alive (Voicemeeter stops sending after ~15 s without).

```rust
let mut hb = SubscriptionHeartbeat::new();
hb.start(socket, target_addr);
// ...
hb.stop();
```

---

## 6. vban-service — High-Level Client

### 6.1 VmClient (`vban_service::client`)

Orchestrates TEXT command sending and RT state mirroring into a unified API.

```rust
use vban_service::VmClient;

let mut client = VmClient::new("192.168.1.50", 6980, "Command1").unwrap();

// Login: PING/PONG handshake + start RT subscription
client.login("192.168.1.50", 6980).unwrap();
assert!(client.kind().is_some());  // detected Voicemeeter type

// Send commands
client.send_text("Strip[0].Mute=1;").unwrap();
client.set_float("Strip[0].Gain", -6.0);
client.set_string("Strip[1].Label", "Vocals");

// Read state
let state = client.state().unwrap();
let nbs0 = state.read_nbs0();
let level = client.get_level(0, 0);  // strip 0 level
let vm_type = client.get_voicemeeter_type();
let vm_version = client.get_voicemeeter_version();

// Read parameters from state mirror
let mute: Option<f32> = client.get_parameter_float("Strip[0].Mute");
let label: Option<String> = client.get_parameter_string("Strip[0].Label");

// Dirty tracking
let dirty = client.is_parameters_dirty();
client.clear_dirty();

// Logout
client.logout();
```

**Constructor:** `VmClient::new(host: &str, port: u16, stream_name: &str) -> Result<Self, VbanError>`

**Key methods:**
- `login(&mut self, host: &str, port: u16) -> Result<(), VbanError>` — PING/PONG + RT start
- `logout(&mut self)` — stops RT thread, clears state
- `send_text(&self, command: &str) -> Result<(), VbanError>`
- `set_float(&self, param: &str, value: f32)` — sends `param=value;`
- `set_string(&self, param: &str, value: &str)` — sends `param=value;`
- `state(&self) -> Option<&Arc<VoicemeeterState>>`
- `kind(&self) -> Option<&KindLayout>`
- `is_parameters_dirty(&self) -> bool`
- `clear_dirty(&self)`
- `get_level(&self, level_type: i32, channel: usize) -> Option<f32>`
- `get_voicemeeter_type(&self) -> Option<i32>`
- `get_voicemeeter_version(&self) -> Option<i32>`
- `get_parameter_float(&self, param: &str) -> Option<f32>`
- `get_parameter_string(&self, param: &str) -> Option<String>`

### 6.2 KindId and KindLayout (`vban_service::kinds`)

```rust
pub enum KindId {
    Basic  = 1,  // 3 strips, 2 buses
    Banana = 2,  // 5 strips, 5 buses
    Potato = 3,  // 8 strips, 8 buses
}

pub struct KindLayout {
    pub kind: KindId,
    pub num_strips: usize,
    pub num_buses: usize,
    pub num_phys_in: usize,
    pub num_virt_in: usize,
    pub num_phys_out: usize,
    pub num_virt_out: usize,
    pub num_strip_levels: usize,
    pub num_bus_levels: usize,
}

let layout = KindLayout::for_kind(KindId::Potato);
assert_eq!(layout.num_strips, 8);
```

### 6.3 Strip and Bus Controllers (`vban_service::strip`, `vban_service::bus`)

Typed wrappers over `CommandClient`:

```rust
use vban_service::{Strip, Bus, CommandClient};

// Strip operations
let strip = Strip::new(&command_client, 0);
strip.set_mute(true);
strip.set_gain(-6.0);
strip.set_mono(false);
strip.set_solo(false);
strip.set_bus(0, true);  // route to A1
strip.set_label("Vocals");
strip.set_eq_on(true);

// Bus operations
let bus = Bus::new(&command_client, 0);
bus.set_mute(false);
bus.set_gain(0.0);
bus.set_eq_on(true);
bus.set_label("Main Out");
bus.set_mode("2.0");
```

### 6.4 CommandClient (`vban_service::command`)

Low-level command wrapper with convenience methods:

```rust
let cmd = CommandClient::new(text_client);
cmd.set_float("Strip[0].Mute", 1.0);
cmd.set_string("Strip[0].Label", "Hi!");
cmd.send_script("Strip[0].Mute=1;Strip[0].Gain=-6;");
cmd.show();      // Show Voicemeeter UI
cmd.hide();      // Hide Voicemeeter UI
cmd.restart();   // Restart audio engine
cmd.shutdown();  // Shut down Voicemeeter
```

### 6.5 Recorder (`vban_service::recorder`)

Controls Voicemeeter's built-in recorder:

```rust
use vban_service::Recorder;

let rec = Recorder::new(&command_client);
rec.play();
rec.pause();
rec.record();
rec.stop();
rec.goto_start();
rec.load("C:\\recordings\\take1.wav");
rec.set_loop(true);
```

---

## 7. vban-audio — Audio PCM Streaming

### 7.1 AudioBitDepth (`vban_audio::format`)

```rust
pub enum AudioBitDepth {
    Bits8       = 0,  // 1 byte/sample
    Bits16      = 1,  // 2 bytes/sample
    Bits24      = 2,  // 3 bytes/sample
    Bits32Float = 3,  // 4 bytes/sample
}

// Helpers
let bd = AudioBitDepth::from_format_byte(0x01);  // Bits16
assert_eq!(bd.bytes_per_sample(), 2);
```

### 7.2 Sample Rate Mapping (`vban_audio::packet`)

Audio-specific sample rate table (separate from BPS baud rate table):

```rust
use vban_audio::{AUDIO_SR_TABLE, audio_sr_to_index, index_to_audio_sr};

assert_eq!(audio_sr_to_index(48000), Some(3));
assert_eq!(index_to_audio_sr(3), Some(48000));

// Supported rates: 6000, 12000, 24000, 48000, 96000, 192000,
//                   8000, 16000, 32000, 64000, 128000,
//                   22050, 44100, 88200, 176400, 352800
```

### 7.3 VbanAudioPacket (`vban_audio::packet`)

Build and parse VBAN Audio packets with interleaved PCM data.

```rust
use vban_audio::{VbanAudioPacket, AudioBitDepth};
use vban_core::StreamName;

// Build a 16-bit stereo packet (64 samples per channel)
let name = StreamName::new("Audio1").unwrap();
let mut data = Vec::new();
for s in 0..64 {
    for ch in 0..2 {
        let sample = (s as i16) * 100;
        data.extend_from_slice(&sample.to_le_bytes());
    }
}

let pkt = VbanAudioPacket::new(
    name,
    48000,                      // sample rate Hz
    2,                          // channels
    64,                         // samples per channel
    AudioBitDepth::Bits16,      // bit depth
    data,
).unwrap();

// Serialise
let bytes: Vec<u8> = pkt.to_bytes();

// Parse
let parsed = VbanAudioPacket::parse(&bytes).unwrap();
assert_eq!(parsed.channels, 2);
assert_eq!(parsed.samples_per_channel, 64);
assert_eq!(parsed.data.len(), 2 * 64 * 2);  // ch * samples * bps
```

### 7.4 AudioClient (`vban_audio::client`)

Send/receive audio packets over UDP:

```rust
use vban_audio::AudioClient;
use std::net::SocketAddr;

let client = AudioClient::new().unwrap();
let target: SocketAddr = "192.168.1.50:6980".parse().unwrap();
client.send(&pkt, target).unwrap();

// Receive (blocking)
let (recv_pkt, src) = client.recv().unwrap();
```

**Limitations:**
- Maximum 256 channels (`MAX_CHANNELS = 255`)
- Maximum 256 samples per frame (`MAX_SAMPLES_PER_FRAME = 255`)

---

## 8. vban-midi — MIDI Messaging

### 8.1 VbanMidiPacket (`vban_midi::packet`)

Build and parse VBAN MIDI packets over the Serial sub-protocol.

```rust
use vban_midi::VbanMidiPacket;
use vban_core::StreamName;

// Note On: status 0x90, note 60, velocity 100
let msg = vec![0x90, 60, 100];
let pkt = VbanMidiPacket::new(
    StreamName::new("MIDI1").unwrap(),
    0,         // channel in header
    msg,
);

// Serialise
let bytes: Vec<u8> = pkt.to_bytes();

// Parse
let parsed = VbanMidiPacket::parse(&bytes).unwrap();
assert_eq!(parsed.data, [0x90, 60, 100]);
```

### 8.2 MidiClient (`vban_midi::client`)

Send/receive MIDI messages over UDP:

```rust
use vban_midi::MidiClient;
use std::net::SocketAddr;

let client = MidiClient::new().unwrap();
let target: SocketAddr = "192.168.1.50:6980".parse().unwrap();
client.send(&pkt, target).unwrap();

let (recv_pkt, src) = client.recv().unwrap();
```

**Maximum message size:** 1024 bytes (`MAX_MIDI_MESSAGE`).

---

## 9. vban-ffi — C ABI (VoicemeeterRemote64.dll Replacement)

Exposes 18 `extern "system"` functions matching the original `VoicemeeterRemote.h`
signatures. Built as both `cdylib` (DLL/SO) and `rlib` (Rust library).

### 9.1 Login / Logout

```c
int VBVMR_Login();                                    // localhost:6980, stream="Command1"
int VBVMR_LoginEx(int properties);                    // reserved, must be 0
int VBVMR_Logout();
```

| Return | Meaning |
|--------|---------|
| 0 | Success (VM running) |
| 1 | Success (connection OK but VM not detected) |
| -1 | Error (connection failed, NULL pointer, invalid UTF-8) |
| -2 | Already logged in |

`VBVMR_LoginEx` reads connection parameters from environment variables:
- `VBAN_HOST` (default `"localhost"`)
- `VBAN_PORT` (default `"6980"`)
- `VBAN_STREAM` (default `"Command1"`)

### 9.2 Parameter Control

```c
int VBVMR_SetParameterFloat(char* sz_param_name, float value);
int VBVMR_SetParameterStringA(char* sz_param_name, char* sz_string);
int VBVMR_SetParameters(char* sz_script);
int VBVMR_GetParameterFloat(char* sz_param_name, float* p_value);
int VBVMR_GetParameterStringA(char* sz_param_name, char* sz_string);
int VBVMR_IsParametersDirty();
```

| Return | Meaning |
|--------|---------|
| 0 | Success |
| -1 | NULL pointer |
| -2 | Not logged in |
| -3 | Unknown parameter |

**Important difference from real DLL:** Parameter reads come from the RT state
mirror, not from a shared-memory API. The state mirror is updated every ~100 ms
via NBS0/NBS1 packets.

### 9.3 Type and Version

```c
int VBVMR_GetVoicemeeterType(int* p_type);     // 1=Basic, 2=Banana, 3=Potato
int VBVMR_GetVoicemeeterVersion(int* p_version); // packed: 0x02040300 = 2.4.3.0
```

| Return | Meaning |
|--------|---------|
| 0 | Success |
| -1 | NULL pointer |
| -2 | Not logged in |

### 9.4 Levels

```c
int VBVMR_GetLevel(int n_type, int nu_channel, float* p_value);
```

| n_type | Channel range | Value |
|--------|--------------|-------|
| 0 | 0..n | Strip pre-fader level (dB) |
| 1 | 0..n | Strip post-fader level (dB) |
| 2 | 0..n | Strip post-mute level (dB) |
| 3 | 0..n | Bus level (dB) |

| Return | Meaning |
|--------|---------|
| 0 | Success |
| -1 | NULL `p_value` |
| -2 | Not logged in |
| -3 | Unknown channel index |
| -4 | Negative channel index |

### 9.5 MIDI

```c
int VBVMR_GetMidiMessage(unsigned char* p_midi_buffer, int nb_byte_max);  // stub → -5
int VBVMR_SendMidiMessage(const unsigned char* p_midi_buffer, int nb_byte);
```

`VBVMR_GetMidiMessage` always returns `-5` — VBAN does not provide poll-based
MIDI receive. `VBVMR_SendMidiMessage` embeds MIDI bytes as a TEXT command.

### 9.6 Macro Buttons

```c
int VBVMR_MacroButton_IsDirty();                                          // stub → 0
int VBVMR_MacroButton_GetStatus(int index, float* p_value, int bitmode);  // stub → -3
int VBVMR_MacroButton_SetStatus(int index, float value, int bitmode);
```

`bitmode` constants: `0` = default push/release, `2` = state only, `3` = trigger, `4` = color.

### 9.7 Audio Callbacks (Stubs)

```c
int VBVMR_AudioCallbackRegister(int mode, void* callback, void* lp_user, char* sz_client_name);
int VBVMR_AudioCallbackStart();
int VBVMR_AudioCallbackStop();
int VBVMR_AudioCallbackUnregister();
```

All return `-1`. The VBAN protocol cannot replace native shared-memory audio
callbacks. Use the `vban-audio` crate for network PCM streaming.

### 9.8 Device Enumeration (Stubs)

```c
int VBVMR_Output_GetDeviceNumber();        // → 0
int VBVMR_Output_GetDeviceDescA(int zindex, int* n_type, char* sz_device_name, char* sz_hardware_id);  // → -1
int VBVMR_Input_GetDeviceNumber();         // → 0
int VBVMR_Input_GetDeviceDescA(int zindex, int* n_type, char* sz_device_name, char* sz_hardware_id);   // → -1
```

### 9.9 Run Voicemeeter

```c
int VBVMR_RunVoicemeeter(int vtype);  // 1=Basic, 2=Banana, 3=Potato, 6=Potato x64
```

Launches the Voicemeeter executable from the Windows registry install path.

| Return | Meaning |
|--------|---------|
| 0 | Process launched |
| -1 | Not installed |
| -2 | Unknown type |

### 9.10 Global State

All FFI functions share a global `VmClient` singleton. The lock is dropped
before any I/O operation to avoid blocking other threads:

```rust
// vban-ffi/src/state.rs
pub static CLIENT: Mutex<Option<Arc<VmClient>>> = Mutex::new(None);
```

Thread-safe via `Mutex`. All FFI functions are safe to call from any thread.
Callers that send commands (SetParameterFloat, SetParameters, etc.) clone the
`Arc` under the lock and release it before performing rate-limited I/O, so
polling functions (GetLevel, GetParameterFloat, IsParametersDirty) are never
blocked by a sleeping sender.

### 9.11 C# Interop Example

```csharp
[DllImport("VoicemeeterRemote64", CallingConvention = CallingConvention.StdCall)]
static extern int VBVMR_Login();

[DllImport("VoicemeeterRemote64", CallingConvention = CallingConvention.StdCall)]
static extern int VBVMR_LoginEx(int properties);

[DllImport("VoicemeeterRemote64", CallingConvention = CallingConvention.StdCall)]
static extern int VBVMR_SetParameterStringA(string param, string value);

[DllImport("VoicemeeterRemote64", CallingConvention = CallingConvention.StdCall)]
static extern int VBVMR_SetParameterFloat(string param, float value);

[DllImport("VoicemeeterRemote64", CallingConvention = CallingConvention.StdCall)]
static extern int VBVMR_GetParameterFloat(string param, out float value);

[DllImport("VoicemeeterRemote64", CallingConvention = CallingConvention.StdCall)]
static extern int VBVMR_GetParameterStringA(string param, StringBuilder value, int maxLen);

[DllImport("VoicemeeterRemote64", CallingConvention = CallingConvention.StdCall)]
static extern int VBVMR_Logout();

// Usage (drop-in replacement — same DLL name, same signatures)
VBVMR_LoginEx(0);         // properties=0, reads VBAN_HOST/VBAN_PORT/VBAN_STREAM from env
VBVMR_SetParameterFloat("Strip[0].Mute", 1.0f);
VBVMR_SetParameterStringA("Strip[1].Label", "Guitar");
float gain;
VBVMR_GetParameterFloat("Strip[0].Gain", out gain);
VBVMR_Logout();
```

### 9.12 Compiled Binary Names

| Platform | File Name |
|----------|-----------|
| Windows x64 | `VoicemeeterRemote64.dll` (or `vban_ffi.dll`) |
| Windows x86 | `VoicemeeterRemote.dll` |
| Linux | `libvoicemeeterremote.so` |
| macOS | `libvoicemeeterremote.dylib` |

---

## 10. vban-wasm — WebAssembly Bridge

Enables Voicemeeter control from browser JavaScript via a WebSocket-to-UDP relay.

```js
import init, { VbanClient, VbanClientBuilder } from "vban-wasm";

await init();

// Direct construction
const client = new VbanClient("ws://192.168.1.50:8080", "Command1");
client.send_text("Strip[0].Mute=1;");
client.set_float("Strip[0].Gain", -6.0);
client.set_string("Strip[1].Label", "Guitar");

// Builder pattern
const builder = new VbanClientBuilder("ws://192.168.1.50:8080", "Command1");
const client2 = builder.build();
```

**Architecture:** Uses a `WsBridge` (WebSocket) to relay UDP VBAN packets.
The bridge process (separate daemon) converts WebSocket messages to UDP
and forwards to the Voicemeeter host.

**Limitations:** No RT state reception (requires UDP server that browsers
cannot provide).

---

## 11. Testing Strategy

### 11.1 Unit Tests (inline `#[cfg(test)]`)

Every `pub fn` containing logic has at least one test. Exceptions: pure
delegation methods.

```bash
cargo test --all-features
```

### 11.2 Integration Tests (`tests/` per crate)

Binary fixtures in `tests/fixtures/` validate parsing against known-good
byte sequences:

| Fixture | Size | Protocol | Description |
|---------|------|----------|-------------|
| `nbs0_v3_potato.bin` | 1412 | Service/NBS0 | Potato type 3, 48 kHz |
| `nbs0_v3_banana.bin` | 1412 | Service/NBS0 | Banana type 2, 44.1 kHz |
| `nbs1_v3_potato.bin` | 2828 | Service/NBS1 | Potato with PEQ bands |
| `ping_payload.bin` | 676 | Service/PING | PING payload |
| `pong_vm.bin` | 704 | Service/PONG | PONG response |
| `audio_16bit_stereo.bin` | 284 | Audio | 16-bit, 2 ch, 64 samples |
| `audio_32bit_mono.bin` | 540 | Audio | 32-bit float, 1 ch, 128 samples |
| `midi_note_on.bin` | 31 | Serial/MIDI | Note On message |
| `text_command.bin` | 63 | TEXT | Multi-parameter script |

Generating fixtures:

```bash
python scripts/gen_fixtures.py
```

### 11.3 Property-Based Tests (proptest)

Key invariants tested with random inputs:

| Crate | Property |
|-------|----------|
| vban-core | Header round-trip (any SR byte, frame counter, ...) |
| vban-core | Stream name round-trip (1-16 chars) |
| vban-core | Stream name rejects >16 chars |
| vban-core | Stream name null-padding |
| vban-core | BPS index round-trip (all 25 standard values) |
| vban-core | BPS index in range |
| vban-core | Frame counter bump increases |
| vban-audio | PCM round-trip (any channels 1-8, samples 1-64, 8/16/24/32-bit) |
| vban-midi | MIDI round-trip (any byte sequence 1-10 bytes) |

### 11.4 Security / Edge Cases

Every parser crate tests against:

- Empty input
- One byte less than minimum size
- Maximum size boundaries
- All-ones / all-zeros
- Non-UTF8 stream names (where applicable)
- Extreme level values (i16::MIN, i16::MAX)

### 11.5 FFI C Harness

A C program (`tests/ffi/test_ffi.c`) dynamically loads the compiled DLL
and exercises exported functions under error conditions.

---

## 12. Return Codes

### FFI Return Code Quick Reference

| Code | Meaning | Most used by |
|------|---------|-------------|
| 0 | Success | All functions |
| 1 | Login OK but VM not detected | VBVMR_Login, VBVMR_LoginEx |
| -1 | Error / NULL pointer / stub | All functions |
| -2 | Not logged in / already logged in / unknown type | Login, param, level, type, run_vm |
| -3 | Unknown parameter / no data | GetParameterFloat, GetParameterStringA, GetLevel, MacroButton |
| -4 | Negative channel index | GetLevel |
| -5 | No MIDI data available | GetMidiMessage |

### VbanError Codes

```rust
VbanError::TooShort          // < 28 bytes in packet
VbanError::InvalidMagic      // first 4 bytes != b"VBAN"
VbanError::InvalidStreamName // non-UTF8 or empty name
VbanError::StreamNameTooLong // > 16 bytes
VbanError::InvalidBpsIndex   // BPS index out of range
VbanError::NoServer          // PING response timeout
VbanError::UnknownParameter  // unrecognised param name
VbanError::Unexpected        // internal error
VbanError::IoError(io::Error)   // I/O operation failed, preserves ErrorKind
```

---

## Index Maps

### Voicemeeter Potato (type 3) — 8 strips, 8 buses

| Strip | Index | Bus A | Index | Bus B | Index |
|-------|-------|-------|-------|-------|-------|
| Strip 1 | 0 | A1 | 0 | B1 | 5 |
| Strip 2 | 1 | A2 | 1 | B2 | 6 |
| Strip 3 | 2 | A3 | 2 | B3 | 7 |
| Strip 4 | 3 | A4 | 3 | | |
| Strip 5 | 4 | A5 | 4 | | |
| Virtual Input | 5 | | | | |
| Virtual AUX | 6 | | | | |
| VAIO3 | 7 | | | | |

### Voicemeeter Banana (type 2) — 5 strips, 5 buses

| Strip | Index | Bus | Index |
|-------|-------|-----|-------|
| Strip 1 | 0 | A1 | 0 |
| Strip 2 | 1 | A2 | 1 |
| Strip 3 | 2 | A3 | 2 |
| VIN 1 | 3 | B1 | 3 |
| VIN 2 | 4 | B2 | 4 |

### Voicemeeter Basic (type 1) — 3 strips, 2 buses

| Strip | Index | Bus | Index |
|-------|-------|-----|-------|
| Strip 1 | 0 | A | 0 |
| Strip 2 | 1 | B | 1 |

---

## VBAN Parameter String Format

### Strip Parameters

```
Strip[<index>].<field>  where <index> = 0..N, <field> is one of:
  Mute        float  0/1
  Solo        float  0/1
  Mono        float  0/1
  Gain        float  dB (-60.0 .. 12.0)
  EQ.on       float  0/1
  A1..A5      float  0/1  (bus routing)
  B1..B3      float  0/1  (bus routing)
  Label       string UTF-8
  name        string UTF-8
```

### Bus Parameters

```
Bus[<index>].<field>  where <index> = 0..N, <field> is one of:
  Mute        float  0/1
  Mono        float  0/1
  Gain        float  dB
  EQ.on       float  0/1
  Label       string UTF-8
  mode        string "2.0", "2.1", "5.1", "7.1", etc.
```

### Recorder Parameters

```
Recorder.<field>  where <field> is one of:
  Play        float  1.0
  Stop        float  1.0
  Record      float  1.0
  Pause       float  1.0
  looping     float  0/1
  load        string file path
  gotoStart   float  1.0
```

### Macro Button Parameters

```
Button[<index>].state  float  value
Button[<index>].trigger  float  1.0
```

### System Commands

```
Show;           // Show Voicemeeter UI
Hide;           // Hide Voicemeeter UI
Restart;        // Restart audio engine
Shutdown;       // Shut down Voicemeeter
Midi.Command=  // Send raw MIDI hex string
```

---

## Performance Considerations

- **Rate limiting:** Voicemeeter drops packets sent faster than ~20 ms apart.
  `TextClient` enforces this automatically. Do NOT disable it.
- **Frame counter:** Must be monotonic increasing (wrapping at `u32::MAX`).
  `FrameCounter` handles this atomically.
- **RT state mirror:** Updated on every valid NBS0/NBS1 packet (~100 ms
  intervals). Reads are lock-free (RwLock, no contention in practice).
- **NBS0 body size:** Always exactly 1384 bytes. NBS1 body is 2800 bytes
  (16 + 16 × 174). Allocate buffers accordingly.
- **Audio data:** Interleaved PCM, maximum 256 channels × 256 samples
  per frame. A 32-bit float 256×256 frame is ~256 KB.
- **MIDI maximum:** 1024 bytes per message.
