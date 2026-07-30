# vban-rs — Referencia Técnica

Workspace multiplataforma en Rust que implementa el conjunto completo del
protocolo VBAN como reemplazo directo de VoicemeeterRemote64.dll. Nueve
crates que cubren TEXT, RT (NBS0/NBS1), Service (PING/PONG), Audio PCM y
MIDI sobre el protocolo VBAN.

---

## Tabla de Contenidos

1. [Descripción General de la Arquitectura](#1-descripción-general-de-la-arquitectura)
2. [vban-core — Fundamentos del Protocolo](#2-vban-core--fundamentos-del-protocolo)
3. [vban-transport — E/S UDP y Limitación de Tasa](#3-vban-transport--es-udp-y-limitación-de-tasa)
4. [vban-text — Envío de Comandos TEXT](#4-vban-text--envío-de-comandos-text)
5. [vban-rt — Recepción de Estado RT](#5-vban-rt--recepción-de-estado-rt)
6. [vban-service — Cliente de Alto Nivel](#6-vban-service--cliente-de-alto-nivel)
7. [vban-audio — Streaming de Audio PCM](#7-vban-audio--streaming-de-audio-pcm)
8. [vban-midi — Mensajería MIDI](#8-vban-midi--mensajería-midi)
9. [vban-ffi — ABI C (Reemplazo de VoicemeeterRemote64.dll)](#9-vban-ffi--abi-c-reemplazo-de-voicemeeterremote64dll)
10. [vban-wasm — Puente WebAssembly](#10-vban-wasm--puente-webassembly)
11. [Estrategia de Pruebas](#11-estrategia-de-pruebas)
12. [Códigos de Retorno](#12-códigos-de-retorno)

---

## 1. Descripción General de la Arquitectura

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

### Reglas de Dependencia entre Crates

| Crate | Depende de | Propósito |
|-------|-----------|-----------|
| vban-core | (ninguno) | Cabeceras de paquete, enumeraciones, traits, errores |
| vban-transport | vban-core | Envoltura de socket UDP, limitador de tasa |
| vban-text | vban-core, vban-transport | Enviar comandos TEXT |
| vban-rt | vban-core, vban-transport | Recibir estado RT (NBS0/NBS1) |
| vban-service | vban-core, vban-text, vban-rt, vban-audio, vban-midi | Cliente VM de alto nivel |
| vban-audio | vban-core, vban-transport | Streaming de audio PCM |
| vban-midi | vban-core, vban-transport | Streaming de mensajes MIDI |
| vban-ffi | vban-service | Exportaciones ABI C (`extern "system"`) |
| vban-wasm | vban-core | Puente WebAssembly (UDP vía WebSocket) |

---

## 2. vban-core — Fundamentos del Protocolo

Cero dependencias externas. Define los tipos fundamentales de datos VBAN.

### 2.1 VbanHeader (`vban_core::header`)

Cabecera de paquete VBAN de 28 bytes. Todo paquete VBAN comienza con
exactamente 28 bytes de cabecera.

```rust
use vban_core::{VbanHeader, StreamName, HEADER_SIZE, MAGIC};

// Construir una cabecera TEXT
let name = StreamName::new("Command1").unwrap();
let mut hdr = VbanHeader::new(name);
hdr.frame_counter = 42;
hdr.sr_byte = 0x40;  // Subprotocolo TEXT
hdr.nb_sample = 0;
hdr.nb_channel = 0;
hdr.format = 0x10;   // UTF-8

// Serializar a bytes
let bytes: [u8; 28] = hdr.to_bytes();

// Analizar desde bytes
let parsed = VbanHeader::parse(&bytes).unwrap();
assert_eq!(parsed.frame_counter, 42);
```

**Referencia de campos:**

| Desplazamiento | Campo | Tipo | Descripción |
|---------------|-------|------|-------------|
| 0–3 | MAGIC | `[u8; 4]` | Siempre `b"VBAN"` |
| 4 | sr_byte | `u8` | 3 bits superiores = SubProtocol, 5 inferiores = índice BPS |
| 5 | nb_sample | `u8` | Muestras por canal − 1 (0 = 1 muestra, 255 = 256) |
| 6 | nb_channel | `u8` | Canales − 1 (0 = 1 canal, 255 = 256; para Service = ServiceType) |
| 7 | format | `u8` | Codificación de profundidad de bits + subtrama |
| 8–23 | stream_name | `[u8; 16]` | Nombre de flujo rellenado con ceros |
| 24–27 | frame_counter | `u32` | Little-endian, wrappeo en `u32::MAX` |

### 2.2 SubProtocol (`vban_core::protocol`)

```rust
pub enum SubProtocol {
    Audio   = 0x00,  // Flujo de audio PCM
    Serial  = 0x20,  // MIDI / datos serie
    Text    = 0x40,  // Comandos TEXT
    Service = 0x60,  // PING/PONG, registro RT
}

// Extraer de un byte SR crudo
let sp = SubProtocol::from_byte(0x42);  // Some(SubProtocol::Text)
```

El subprotocolo está codificado en los 3 bits superiores de `sr_byte`.
La máscara es `0xE0`.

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

Se usa en el byte NBC (desplazamiento 6 de la cabecera) cuando el
subprotocolo es `SubProtocol::Service`.

### 2.4 StreamName (`vban_core::stream_name`)

Envoltura validada de 16 bytes rellenada con ceros. La construcción
impone una longitud máxima.

```rust
use vban_core::StreamName;

let name = StreamName::new("Command1").unwrap();
assert_eq!(name.as_str(), "Command1");
assert_eq!(name.as_bytes().len(), 16);
assert!(StreamName::new("this is way too long for vban").is_err());
```

### 2.5 Sample Rate / BPS (`vban_core::sr`)

Los 25 valores estándar de BPS (baud-rate) definidos en la especificación VBAN.

```rust
use vban_core::sr::{BPS_OPTIONS, bps_to_index, index_to_bps};

assert_eq!(bps_to_index(9600), Some(8));
assert_eq!(index_to_bps(8), Some(9600));
```

### 2.6 FrameCounter (`vban_core::frame_counter`)

Contador atómico de 32 bits que wrappeo en `u32::MAX` según la especificación VBAN.

```rust
use vban_core::FrameCounter;

let fc = FrameCounter::new();
assert_eq!(fc.bump(), 0);  // devuelve el valor anterior
assert_eq!(fc.bump(), 1);
assert_eq!(fc.get(), 2);
```

### 2.7 StreamType (`vban_core::stream_type`)

Codificación de la carga útil TEXT:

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
    TooShort,            // < 28 bytes
    InvalidMagic,        // primeros 4 bytes != b"VBAN"
    InvalidStreamName,   // UTF-8 no válido o vacío
    StreamNameTooLong,   // > 16 bytes
    InvalidBpsIndex,     // índice BPS fuera de rango
    NoServer,            // tiempo de espera de PING agotado
    UnknownParameter,    // nombre de parámetro no reconocido
    Unexpected,          // error interno
    IoError(io::Error),    // fallo de E/S (preserva ErrorKind y cadena de origen)
}
```

### 2.9 Traits (`vban_core::traits`)

Sistema de transporte conectable y de manejadores de protocolo extensibles.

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

## 3. vban-transport — E/S UDP y Limitación de Tasa

### 3.1 UdpTransport (`vban_transport::udp`)

Envuelve `std::net::UdpSocket` e implementa `VbanSocket`.

```rust
use vban_transport::UdpTransport;

let transport = UdpTransport::new().unwrap();  // puerto aleatorio
let transport = UdpTransport::bind(6980).unwrap();  // puerto específico

transport.send_to(b"hello", "127.0.0.1:6980".parse().unwrap());
let (buf, src) = transport.recv_from(&mut [0u8; 2048]).unwrap();
```

### 3.2 RateLimiter (`vban_transport::rate_limiter`)

Impone un intervalo mínimo entre comandos (por defecto 20 ms). Necesario
porque Voicemeeter descarta paquetes que llegan a menos de ~20 ms de
distancia.

```rust
use vban_transport::RateLimiter;
use std::time::Duration;

let mut rl = RateLimiter::new(Duration::from_millis(50));
rl.wait_if_needed();  // la primera llamada regresa inmediatamente
// ... enviar comando ...
rl.wait_if_needed();  // bloquea si han pasado < 50 ms desde la última llamada
rl.reset();           // la próxima llamada no será retrasada
```

### 3.3 AsyncUdpTransport (`vban_transport::async_udp`, característica `async`)

Puentea a `tokio::net::UdpSocket` mediante un runtime tokio global.

```rust
use vban_transport::AsyncUdpTransport;

let transport = AsyncUdpTransport::new().unwrap();
// Misma interfaz VbanSocket
```

---

## 4. vban-text — Envío de Comandos TEXT

### 4.1 TextClient (`vban_text::client`)

Envía comandos TEXT VBAN a una instancia de Voicemeeter. Aplica
automáticamente limitación de tasa e incremento del contador de trama.

```rust
use vban_text::TextClient;

let client = TextClient::new("192.168.1.50", 6980, "Command1").unwrap();

// Parámetro único
client.send("Strip[0].Mute=1;").unwrap();

// Múltiples parámetros en un solo paquete
client.send("Strip[0].Mute=1;Strip[0].Gain=-6.0;").unwrap();
```

**Constructor:** `TextClient::new(host: &str, port: u16, stream_name: &str) -> Result<Self, VbanError>`

**Métodos:**
- `send(&self, command: &str) -> Result<(), VbanError>` — envía con limitación de tasa + contador de trama

### 4.2 ScriptBuilder (`vban_text::script`)

Compone scripts multiparámetro:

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

## 5. vban-rt — Recepción de Estado RT

### 5.1 RtClient (`vban_rt::client`)

Se suscribe al flujo de datos en tiempo real de Voicemeeter en un hilo
de fondo. Analiza paquetes NBS0 (niveles, estados, etiquetas) y NBS1
(EQ, compresor, puerta, envíos), manteniendo un espejo de estado
thread-safe.

```rust
use vban_rt::RtClient;
use std::sync::Arc;

let mut rt = RtClient::new("192.168.1.50", 6980).unwrap();
rt.start();

// Leer estado desde cualquier lugar
let state: Arc<VoicemeeterState> = rt.state().clone();

// Registrar callback de suciedad
rt.on_pdirty(Box::new(|| {
    println!("¡Parámetros cambiados!");
}));

// Apagado limpio
rt.stop();
```

**Métodos:**
- `new(host: &str, port: u16) -> Result<Self, VbanError>`
- `start(&mut self)` — lanza hilo receptor + heartbeat
- `stop(&mut self)` — espera al hilo, detiene heartbeat
- `state(&self) -> &Arc<VoicemeeterState>`
- `on_pdirty(&self, cb: Box<dyn Fn() + Send + 'static>)`

### 5.2 VbanRtPacketNbs0 (`vban_rt::nbs0`)

Paquete RT NBS0 analizado (cuerpo de 1384 bytes). Contiene estados de
pista/bus, niveles, capas de ganancia y etiquetas.

```rust
use vban_rt::VbanRtPacketNbs0;

if let Some(nbs0) = state.read_nbs0() {
    assert_eq!(nbs0.voicemeeter_type, 3);  // Potato
    assert_eq!(nbs0.samplerate, 48000);

    // Niveles en dB (valor * 0.01)
    let level_db: Option<f32> = nbs0.strip_level(0);
    let bus_level_db: Option<f32> = nbs0.bus_level(0);

    // Banderas de estado
    let muted: Option<bool> = nbs0.strip_has_flag(0, 0x0000_0001);  // Mute
    let solo: Option<bool>  = nbs0.strip_has_flag(0, 0x0000_0002);  // Solo

    // Etiquetas
    let label: String = nbs0.strip_label(0);
}
```

**Campos clave:**

| Campo | Tipo | Descripción |
|-------|------|-------------|
| `voicemeeter_type` | `u8` | 1=Basic, 2=Banana, 3=Potato |
| `voicemeeter_version` | `[u8; 4]` | Versión en LE (ej. `[3, 0, 2, 0]` = 2.0.3) |
| `samplerate` | `u32` | Frecuencia de muestreo en Hz |
| `input_level_d100` | `[i16; 34]` | Niveles de pista en dB × 100 |
| `output_level_d100` | `[i16; 64]` | Niveles de bus en dB × 100 |
| `strip_states` | `[u32; 8]` | Máscaras de bits de estado de pista |
| `bus_states` | `[u32; 8]` | Máscaras de bits de estado de bus |
| `gain_layers` | `[[i16; 8]; 8]` | 8 capas de ganancia por pista |
| `bus_gains` | `[i16; 8]` | Ganancias de bus en dB × 100 |
| `strip_labels` | `[u8; 480]` | 8 etiquetas UTF-8 de 60 bytes terminadas en nulo |
| `bus_labels` | `[u8; 480]` | 8 etiquetas UTF-8 de 60 bytes terminadas en nulo |

### 5.3 VbanRtPacketNbs1 (`vban_rt::nbs1`)

Paquete RT NBS1 analizado. Contiene EQ por pista (paramétrico de 6 bandas),
compresor, puerta, eliminador de ruido, pitch shifter y niveles de envío.

```rust
use vban_rt::{VbanRtPacketNbs1, VbanVMParamStrip, VMPARAMSTRIP_SIZE};

if let Some(nbs1) = state.read_nbs1() {
    let strip0: &VbanVMParamStrip = &nbs1.strips[0];
    println!("Modo: {}", strip0.mode);
    println!("Audibilidad: {}", strip0.audibility_knob);

    // Banda EQ paramétrica
    let band0 = &strip0.eq_bands[0];
    println!("Banda EQ 0: {} Hz, {} dB, Q={}", band0.freq, band0.gain, band0.q);
}
```

**Campos de VbanVMParamStrip:**

| Campo | Tipo | Descripción |
|-------|------|-------------|
| `mode` | `u32` | Modo de pista |
| `audibility_knob` | `f32` | 0.0 = silencio, 1.0 = nominal |
| `positions` | `[f32; 6]` | Posiciones de paneo/estéreo |
| `eq_gains` | `[f32; 3]` | EQ fija de 3 bandas [grave, medio, agudo] en dB |
| `eq_bands` | `[ParametricEqBand; 6]` | EQ paramétrica de 6 bandas |
| `compressor` | `CompressorSettings` | Configuración del compresor |
| `gate` | `GateSettings` | Configuración de la puerta |
| `denoiser` | `f32` | Umbral del eliminador de ruido |
| `pitch` | `PitchSettings` | Pitch shifter |
| `sends` | `[f32; 8]` | Niveles de envío a bus |

### 5.4 VoicemeeterState (`vban_rt::state`)

Espejo de estado thread-safe actualizado atómicamente por `RtClient`.
Los lectores nunca bloquean a los escritores (`RwLock`).

```rust
use vban_rt::VoicemeeterState;

// Leer instantáneas (siempre seguro, no bloqueante)
let nbs0: Option<VbanRtPacketNbs0> = state.read_nbs0();
let nbs1: Option<VbanRtPacketNbs1> = state.read_nbs1();

// Seguimiento de suciedad
let dirty = state.is_parameters_dirty();
state.clear_dirty();
```

### 5.5 EventDispatcher (`vban_rt::events`)

Registro de callbacks para notificaciones de cambio de estado:

```rust
use vban_rt::EventDispatcher;

let events = EventDispatcher::new();
events.on_pdirty(Box::new(|| println!("¡Sucio!")));
```

### 5.6 SubscriptionHeartbeat (`vban_rt::subscription`)

Envía paquetes `RTPACKETREGISTER` periódicos cada 10 segundos para mantener
vivo el flujo de datos RT (Voicemeeter deja de enviar después de ~15 s sin
actividad).

```rust
let mut hb = SubscriptionHeartbeat::new();
hb.start(socket, target_addr);
// ...
hb.stop();
```

---

## 6. vban-service — Cliente de Alto Nivel

### 6.1 VmClient (`vban_service::client`)

Orquesta el envío de comandos TEXT y el espejo de estado RT en una API unificada.

```rust
use vban_service::VmClient;

let mut client = VmClient::new("192.168.1.50", 6980, "Command1").unwrap();

// Iniciar sesión: handshake PING/PONG + inicio de suscripción RT
client.login("192.168.1.50", 6980).unwrap();
assert!(client.kind().is_some());  // tipo de Voicemeeter detectado

// Enviar comandos
client.send_text("Strip[0].Mute=1;").unwrap();
client.set_float("Strip[0].Gain", -6.0);
client.set_string("Strip[1].Label", "Vocals");

// Leer estado
let state = client.state().unwrap();
let nbs0 = state.read_nbs0();
let level = client.get_level(0, 0);  // nivel de pista 0
let vm_type = client.get_voicemeeter_type();
let vm_version = client.get_voicemeeter_version();

// Leer parámetros del espejo de estado
let mute: Option<f32> = client.get_parameter_float("Strip[0].Mute");
let label: Option<String> = client.get_parameter_string("Strip[0].Label");

// Seguimiento de suciedad
let dirty = client.is_parameters_dirty();
client.clear_dirty();

// Cerrar sesión
client.logout();
```

**Constructor:** `VmClient::new(host: &str, port: u16, stream_name: &str) -> Result<Self, VbanError>`

**Métodos clave:**
- `login(&mut self, host: &str, port: u16) -> Result<(), VbanError>` — PING/PONG + inicio RT
- `logout(&mut self)` — detiene el hilo RT, limpia el estado
- `send_text(&self, command: &str) -> Result<(), VbanError>`
- `set_float(&self, param: &str, value: f32)` — envía `param=value;`
- `set_string(&self, param: &str, value: &str)` — envía `param=value;`
- `state(&self) -> Option<&Arc<VoicemeeterState>>`
- `kind(&self) -> Option<&KindLayout>`
- `is_parameters_dirty(&self) -> bool`
- `clear_dirty(&self)`
- `get_level(&self, level_type: i32, channel: usize) -> Option<f32>`
- `get_voicemeeter_type(&self) -> Option<i32>`
- `get_voicemeeter_version(&self) -> Option<i32>`
- `get_parameter_float(&self, param: &str) -> Option<f32>`
- `get_parameter_string(&self, param: &str) -> Option<String>`

### 6.2 KindId y KindLayout (`vban_service::kinds`)

```rust
pub enum KindId {
    Basic  = 1,  // 3 pistas, 2 buses
    Banana = 2,  // 5 pistas, 5 buses
    Potato = 3,  // 8 pistas, 8 buses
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

### 6.3 Controladores Strip y Bus (`vban_service::strip`, `vban_service::bus`)

Envolturas tipadas sobre `CommandClient`:

```rust
use vban_service::{Strip, Bus, CommandClient};

// Operaciones de pista
let strip = Strip::new(&command_client, 0);
strip.set_mute(true);
strip.set_gain(-6.0);
strip.set_mono(false);
strip.set_solo(false);
strip.set_bus(0, true);  // enrutar a A1
strip.set_label("Vocals");
strip.set_eq_on(true);

// Operaciones de bus
let bus = Bus::new(&command_client, 0);
bus.set_mute(false);
bus.set_gain(0.0);
bus.set_eq_on(true);
bus.set_label("Main Out");
bus.set_mode("2.0");
```

### 6.4 CommandClient (`vban_service::command`)

Envoltura de comandos de bajo nivel con métodos de conveniencia:

```rust
let cmd = CommandClient::new(text_client);
cmd.set_float("Strip[0].Mute", 1.0);
cmd.set_string("Strip[0].Label", "Hi!");
cmd.send_script("Strip[0].Mute=1;Strip[0].Gain=-6;");
cmd.show();      // Mostrar interfaz de Voicemeeter
cmd.hide();      // Ocultar interfaz de Voicemeeter
cmd.restart();   // Reiniciar motor de audio
cmd.shutdown();  // Apagar Voicemeeter
```

### 6.5 Recorder (`vban_service::recorder`)

Controla el grabador incorporado de Voicemeeter:

```rust
use vban_service::Recorder;

let rec = Recorder::new(&command_client);
rec.play();
rec.pause();
rec.record();
rec.stop();
rec.goto_start();
rec.load("C:\\grabaciones\\toma1.wav");
rec.set_loop(true);
```

---

## 7. vban-audio — Streaming de Audio PCM

### 7.1 AudioBitDepth (`vban_audio::format`)

```rust
pub enum AudioBitDepth {
    Bits8       = 0,  // 1 byte/muestra
    Bits16      = 1,  // 2 bytes/muestra
    Bits24      = 2,  // 3 bytes/muestra
    Bits32Float = 3,  // 4 bytes/muestra
}

// Ayudantes
let bd = AudioBitDepth::from_format_byte(0x01);  // Bits16
assert_eq!(bd.bytes_per_sample(), 2);
```

### 7.2 Mapeo de Frecuencia de Muestreo (`vban_audio::packet`)

Tabla de frecuencias de muestreo específica de audio (independiente de la
tabla de BPS):

```rust
use vban_audio::{AUDIO_SR_TABLE, audio_sr_to_index, index_to_audio_sr};

assert_eq!(audio_sr_to_index(48000), Some(3));
assert_eq!(index_to_audio_sr(3), Some(48000));

// Frecuencias soportadas: 6000, 12000, 24000, 48000, 96000, 192000,
//                          8000, 16000, 32000, 64000, 128000,
//                          22050, 44100, 88200, 176400, 352800
```

### 7.3 VbanAudioPacket (`vban_audio::packet`)

Construye y analiza paquetes de audio VBAN con datos PCM entrelazados.

```rust
use vban_audio::{VbanAudioPacket, AudioBitDepth};
use vban_core::StreamName;

// Construir un paquete estéreo de 16 bits (64 muestras por canal)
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
    48000,                      // frecuencia de muestreo en Hz
    2,                          // canales
    64,                         // muestras por canal
    AudioBitDepth::Bits16,      // profundidad de bits
    data,
).unwrap();

// Serializar
let bytes: Vec<u8> = pkt.to_bytes();

// Analizar
let parsed = VbanAudioPacket::parse(&bytes).unwrap();
assert_eq!(parsed.channels, 2);
assert_eq!(parsed.samples_per_channel, 64);
assert_eq!(parsed.data.len(), 2 * 64 * 2);  // canales * muestras * bps
```

### 7.4 AudioClient (`vban_audio::client`)

Envía y recibe paquetes de audio por UDP:

```rust
use vban_audio::AudioClient;
use std::net::SocketAddr;

let client = AudioClient::new().unwrap();
let target: SocketAddr = "192.168.1.50:6980".parse().unwrap();
client.send(&pkt, target).unwrap();

// Recibir (bloqueante)
let (recv_pkt, src) = client.recv().unwrap();
```

**Limitaciones:**
- Máximo 256 canales (`MAX_CHANNELS = 255`)
- Máximo 256 muestras por trama (`MAX_SAMPLES_PER_FRAME = 255`)

---

## 8. vban-midi — Mensajería MIDI

### 8.1 VbanMidiPacket (`vban_midi::packet`)

Construye y analiza paquetes MIDI VBAN mediante el subprotocolo Serial.

```rust
use vban_midi::VbanMidiPacket;
use vban_core::StreamName;

// Note On: estado 0x90, nota 60, velocidad 100
let msg = vec![0x90, 60, 100];
let pkt = VbanMidiPacket::new(
    StreamName::new("MIDI1").unwrap(),
    0,         // canal en la cabecera
    msg,
);

// Serializar
let bytes: Vec<u8> = pkt.to_bytes();

// Analizar
let parsed = VbanMidiPacket::parse(&bytes).unwrap();
assert_eq!(parsed.data, [0x90, 60, 100]);
```

### 8.2 MidiClient (`vban_midi::client`)

Envía y recibe mensajes MIDI por UDP:

```rust
use vban_midi::MidiClient;
use std::net::SocketAddr;

let client = MidiClient::new().unwrap();
let target: SocketAddr = "192.168.1.50:6980".parse().unwrap();
client.send(&pkt, target).unwrap();

let (recv_pkt, src) = client.recv().unwrap();
```

**Tamaño máximo de mensaje:** 1024 bytes (`MAX_MIDI_MESSAGE`).

---

## 9. vban-ffi — ABI C (Reemplazo de VoicemeeterRemote64.dll)

Expone 18 funciones `extern "system"` que coinciden con las firmas del
`VoicemeeterRemote.h` original. Se compila como `cdylib` (DLL/SO) y como
`rlib` (biblioteca Rust).

### 9.1 Inicio / Cierre de Sesión

```c
int VBVMR_Login();                                    // localhost:6980, flujo="Command1"
int VBVMR_LoginEx(int properties);                    // reservado, debe ser 0
int VBVMR_Logout();
```

| Retorno | Significado |
|---------|-------------|
| 0 | Éxito (VM en ejecución) |
| 1 | Éxito (conexión OK pero VM no detectada) |
| -1 | Error (fallo de conexión, puntero NULL, UTF-8 no válido) |
| -2 | Ya se ha iniciado sesión |

`VBVMR_LoginEx` lee los parámetros de conexión de variables de entorno:
- `VBAN_HOST` (por defecto `"localhost"`)
- `VBAN_PORT` (por defecto `"6980"`)
- `VBAN_STREAM` (por defecto `"Command1"`)

### 9.2 Control de Parámetros

```c
int VBVMR_SetParameterFloat(char* sz_param_name, float value);
int VBVMR_SetParameterStringA(char* sz_param_name, char* sz_string);
int VBVMR_SetParameters(char* sz_script);
int VBVMR_GetParameterFloat(char* sz_param_name, float* p_value);
int VBVMR_GetParameterStringA(char* sz_param_name, char* sz_string);
int VBVMR_IsParametersDirty();
```

| Retorno | Significado |
|---------|-------------|
| 0 | Éxito |
| -1 | Puntero NULL |
| -2 | No se ha iniciado sesión |
| -3 | Parámetro desconocido |

**Diferencia importante con la DLL real:** Las lecturas de parámetros
provienen del espejo de estado RT, no de una API de memoria compartida.
El espejo de estado se actualiza cada ~100 ms mediante paquetes NBS0/NBS1.

### 9.3 Tipo y Versión

```c
int VBVMR_GetVoicemeeterType(int* p_type);     // 1=Basic, 2=Banana, 3=Potato
int VBVMR_GetVoicemeeterVersion(int* p_version); // empaquetado: 0x02040300 = 2.4.3.0
```

| Retorno | Significado |
|---------|-------------|
| 0 | Éxito |
| -1 | Puntero NULL |
| -2 | No se ha iniciado sesión |

### 9.4 Niveles

```c
int VBVMR_GetLevel(int n_type, int nu_channel, float* p_value);
```

| n_type | Rango de canales | Valor |
|--------|------------------|-------|
| 0 | 0..n | Nivel de pista pre-fader (dB) |
| 1 | 0..n | Nivel de pista post-fader (dB) |
| 2 | 0..n | Nivel de pista post-mute (dB) |
| 3 | 0..n | Nivel de bus (dB) |

| Retorno | Significado |
|---------|-------------|
| 0 | Éxito |
| -1 | `p_value` NULL |
| -2 | No se ha iniciado sesión |
| -3 | Índice de canal desconocido |
| -4 | Índice de canal negativo |

### 9.5 MIDI

```c
int VBVMR_GetMidiMessage(unsigned char* p_midi_buffer, int nb_byte_max);  // stub → -5
int VBVMR_SendMidiMessage(const unsigned char* p_midi_buffer, int nb_byte);
```

`VBVMR_GetMidiMessage` siempre retorna `-5` — VBAN no proporciona un
mecanismo de recepción MIDI por sondeo. `VBVMR_SendMidiMessage` incrusta
los bytes MIDI como un comando TEXT.

### 9.6 Botones de Macro

```c
int VBVMR_MacroButton_IsDirty();                                          // stub → 0
int VBVMR_MacroButton_GetStatus(int index, float* p_value, int bitmode);  // stub → -3
int VBVMR_MacroButton_SetStatus(int index, float value, int bitmode);
```

Constantes `bitmode`: `0` = push/release por defecto, `2` = solo estado, `3` = trigger, `4` = color.

### 9.7 Callbacks de Audio (Stubs)

```c
int VBVMR_AudioCallbackRegister(int mode, void* callback, void* lp_user, char* sz_client_name);
int VBVMR_AudioCallbackStart();
int VBVMR_AudioCallbackStop();
int VBVMR_AudioCallbackUnregister();
```

Todos retornan `-1`. El protocolo VBAN no puede reemplazar los callbacks
de audio nativos de memoria compartida. Use el crate `vban-audio` para
streaming PCM por red.

### 9.8 Enumeración de Dispositivos (Stubs)

```c
int VBVMR_Output_GetDeviceNumber();        // → 0
int VBVMR_Output_GetDeviceDescA(int zindex, int* n_type, char* sz_device_name, char* sz_hardware_id);  // → -1
int VBVMR_Input_GetDeviceNumber();         // → 0
int VBVMR_Input_GetDeviceDescA(int zindex, int* n_type, char* sz_device_name, char* sz_hardware_id);   // → -1
```

### 9.9 Ejecutar Voicemeeter

```c
int VBVMR_RunVoicemeeter(int vtype);  // 1=Basic, 2=Banana, 3=Potato, 6=Potato x64
```

Lanza el ejecutable de Voicemeeter desde la ruta de instalación del
registro de Windows.

| Retorno | Significado |
|---------|-------------|
| 0 | Proceso lanzado |
| -1 | No instalado |
| -2 | Tipo desconocido |

### 9.10 Estado Global

Todas las funciones FFI comparten un singleton global de `VmClient`:

```rust
// vban-ffi/src/state.rs
pub static CLIENT: Mutex<Option<Arc<VmClient>>> = Mutex::new(None);
```

Thread-safe mediante `Mutex`. Todas las funciones FFI se pueden llamar de
forma segura desde cualquier hilo. Las funciones que envían comandos clonan
el `Arc` bajo el lock y lo liberan antes de la E/S con limitación de tasa,
para que las funciones de sondeo (GetLevel, GetParameterFloat,
IsParametersDirty) nunca se bloqueen por un emisor en espera.

### 9.11 Ejemplo de Interoperabilidad con C#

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

// Uso (reemplazo directo — mismo nombre de DLL, mismas firmas)
VBVMR_LoginEx(0);         // properties=0, lee VBAN_HOST/VBAN_PORT/VBAN_STREAM del entorno
VBVMR_SetParameterFloat("Strip[0].Mute", 1.0f);
VBVMR_SetParameterStringA("Strip[1].Label", "Guitar");
float gain;
VBVMR_GetParameterFloat("Strip[0].Gain", out gain);
VBVMR_Logout();
```

### 9.12 Nombres de los Binarios Compilados

| Plataforma | Nombre de Archivo |
|------------|-------------------|
| Windows x64 | `VoicemeeterRemote64.dll` (o `vban_ffi.dll`) |
| Windows x86 | `VoicemeeterRemote.dll` |
| Linux | `libvoicemeeterremote.so` |
| macOS | `libvoicemeeterremote.dylib` |

---

## 10. vban-wasm — Puente WebAssembly

Permite controlar Voicemeeter desde JavaScript en el navegador mediante un
relé WebSocket a UDP.

```js
import init, { VbanClient, VbanClientBuilder } from "vban-wasm";

await init();

// Construcción directa
const client = new VbanClient("ws://192.168.1.50:8080", "Command1");
client.send_text("Strip[0].Mute=1;");
client.set_float("Strip[0].Gain", -6.0);
client.set_string("Strip[1].Label", "Guitar");

// Patrón constructor
const builder = new VbanClientBuilder("ws://192.168.1.50:8080", "Command1");
const client2 = builder.build();
```

**Arquitectura:** Usa un `WsBridge` (WebSocket) para retransmitir paquetes
VBAN UDP. El proceso puente (un daemon separado) convierte mensajes WebSocket
a UDP y los reenvía al host de Voicemeeter.

**Limitaciones:** No hay recepción de estado RT (requiere un servidor UDP
que los navegadores no pueden proporcionar).

---

## 11. Estrategia de Pruebas

### 11.1 Pruebas Unitarias (en línea `#[cfg(test)]`)

Toda función `pub` que contenga lógica tiene al menos una prueba.
Excepción: métodos de delegación pura.

```bash
cargo test --all-features
```

### 11.2 Pruebas de Integración (`tests/` por crate)

Los fixtures binarios en `tests/fixtures/` validan el análisis sintáctico
contra secuencias de bytes conocidas y correctas:

| Fixture | Tamaño | Protocolo | Descripción |
|---------|--------|-----------|-------------|
| `nbs0_v3_potato.bin` | 1412 | Service/NBS0 | Potato tipo 3, 48 kHz |
| `nbs0_v3_banana.bin` | 1412 | Service/NBS0 | Banana tipo 2, 44.1 kHz |
| `nbs1_v3_potato.bin` | 2828 | Service/NBS1 | Potato con bandas PEQ |
| `ping_payload.bin` | 676 | Service/PING | Carga útil PING |
| `pong_vm.bin` | 704 | Service/PONG | Respuesta PONG |
| `audio_16bit_stereo.bin` | 284 | Audio | 16 bits, 2 canales, 64 muestras |
| `audio_32bit_mono.bin` | 540 | Audio | 32 bits flotante, 1 canal, 128 muestras |
| `midi_note_on.bin` | 31 | Serial/MIDI | Mensaje Note On |
| `text_command.bin` | 63 | TEXT | Script multiparámetro |

Generación de fixtures:

```bash
python scripts/gen_fixtures.py
```

### 11.3 Pruebas Basadas en Propiedades (proptest)

Invariantes clave probadas con entradas aleatorias:

| Crate | Propiedad |
|-------|-----------|
| vban-core | Viaje redondo de cabecera (cualquier byte SR, contador de trama, ...) |
| vban-core | Viaje redondo de nombre de flujo (1-16 caracteres) |
| vban-core | El nombre de flujo rechaza >16 caracteres |
| vban-core | Relleno con ceros del nombre de flujo |
| vban-core | Viaje redondo de índice BPS (los 25 valores estándar) |
| vban-core | Índice BPS en rango |
| vban-core | El incremento del contador de trama aumenta |
| vban-audio | Viaje redondo PCM (cualquier canal 1-8, muestras 1-64, 8/16/24/32 bits) |
| vban-midi | Viaje redondo MIDI (cualquier secuencia de bytes de 1-10 bytes) |

### 11.4 Casos Límite / Seguridad

Cada crate de análisis sintáctico prueba contra:

- Entrada vacía
- Un byte menos del tamaño mínimo
- Límites de tamaño máximo
- Todos unos / todos ceros
- Nombres de flujo no UTF-8 (cuando aplica)
- Valores extremos de nivel (i16::MIN, i16::MAX)

### 11.5 Banco de Pruebas C para FFI

Un programa en C (`tests/ffi/test_ffi.c`) carga dinámicamente la DLL
compilada y ejercita las funciones exportadas bajo condiciones de error.

---

## 12. Códigos de Retorno

### Referencia Rápida de Códigos de Retorno FFI

| Código | Significado | Usado principalmente por |
|--------|-------------|--------------------------|
| 0 | Éxito | Todas las funciones |
| 1 | Login OK pero VM no detectada | VBVMR_Login, VBVMR_LoginEx |
| -1 | Error / puntero NULL / stub | Todas las funciones |
| -2 | No se ha iniciado sesión / ya iniciado / tipo desconocido | Login, param, level, type, run_vm |
| -3 | Parámetro desconocido / sin datos | GetParameterFloat, GetParameterStringA, GetLevel, MacroButton |
| -4 | Índice de canal negativo | GetLevel |
| -5 | No hay datos MIDI disponibles | GetMidiMessage |

### Códigos de VbanError

```rust
VbanError::TooShort          // < 28 bytes en el paquete
VbanError::InvalidMagic      // primeros 4 bytes != b"VBAN"
VbanError::InvalidStreamName // UTF-8 no válido o nombre vacío
VbanError::StreamNameTooLong // > 16 bytes
VbanError::InvalidBpsIndex   // índice BPS fuera de rango
VbanError::NoServer          // tiempo de espera de respuesta PING agotado
VbanError::UnknownParameter  // nombre de parámetro no reconocido
VbanError::Unexpected        // error interno
VbanError::IoError(io::Error)   // fallo en operación de E/S, preserva ErrorKind
```

---

## Mapas de Índices

### Voicemeeter Potato (tipo 3) — 8 pistas, 8 buses

| Pista | Índice | Bus A | Índice | Bus B | Índice |
|-------|--------|-------|--------|-------|--------|
| Strip 1 | 0 | A1 | 0 | B1 | 5 |
| Strip 2 | 1 | A2 | 1 | B2 | 6 |
| Strip 3 | 2 | A3 | 2 | B3 | 7 |
| Strip 4 | 3 | A4 | 3 | | |
| Strip 5 | 4 | A5 | 4 | | |
| Virtual Input | 5 | | | | |
| Virtual AUX | 6 | | | | |
| VAIO3 | 7 | | | | |

### Voicemeeter Banana (tipo 2) — 5 pistas, 5 buses

| Pista | Índice | Bus | Índice |
|-------|--------|-----|--------|
| Strip 1 | 0 | A1 | 0 |
| Strip 2 | 1 | A2 | 1 |
| Strip 3 | 2 | A3 | 2 |
| VIN 1 | 3 | B1 | 3 |
| VIN 2 | 4 | B2 | 4 |

### Voicemeeter Basic (tipo 1) — 3 pistas, 2 buses

| Pista | Índice | Bus | Índice |
|-------|--------|-----|--------|
| Strip 1 | 0 | A | 0 |
| Strip 2 | 1 | B | 1 |

---

## Formato de Cadenas de Parámetros VBAN

### Parámetros de Pista

```
Strip[<índice>].<campo>  donde <índice> = 0..N, <campo> es uno de:
  Mute        float  0/1
  Solo        float  0/1
  Mono        float  0/1
  Gain        float  dB (-60.0 .. 12.0)
  EQ.on       float  0/1
  A1..A5      float  0/1  (enrutamiento a bus)
  B1..B3      float  0/1  (enrutamiento a bus)
  Label       string UTF-8
  name        string UTF-8
```

### Parámetros de Bus

```
Bus[<índice>].<campo>  donde <índice> = 0..N, <campo> es uno de:
  Mute        float  0/1
  Mono        float  0/1
  Gain        float  dB
  EQ.on       float  0/1
  Label       string UTF-8
  mode        string "2.0", "2.1", "5.1", "7.1", etc.
```

### Parámetros del Grabador

```
Recorder.<campo>  donde <campo> es uno de:
  Play        float  1.0
  Stop        float  1.0
  Record      float  1.0
  Pause       float  1.0
  looping     float  0/1
  load        string ruta de archivo
  gotoStart   float  1.0
```

### Parámetros de Botón de Macro

```
Button[<índice>].state  float  valor
Button[<índice>].trigger  float  1.0
```

### Comandos de Sistema

```
Show;           // Mostrar interfaz de Voicemeeter
Hide;           // Ocultar interfaz de Voicemeeter
Restart;        // Reiniciar motor de audio
Shutdown;       // Apagar Voicemeeter
Midi.Command=   // Enviar cadena MIDI hexadecimal cruda
```

---

## Consideraciones de Rendimiento

- **Limitación de tasa:** Voicemeeter descarta paquetes enviados a menos
  de ~20 ms de distancia. `TextClient` aplica esto automáticamente. NO
  lo deshabilite.
- **Contador de trama:** Debe ser monótonamente creciente (wrappeo en
  `u32::MAX`). `FrameCounter` maneja esto atómicamente.
- **Espejo de estado RT:** Se actualiza en cada paquete NBS0/NBS1 válido
  (intervalos de ~100 ms). Las lecturas son libres de bloqueos (RwLock,
  sin contención en la práctica).
- **Tamaño del cuerpo NBS0:** Siempre exactamente 1384 bytes. El cuerpo
  NBS1 es de 2800 bytes (16 + 16 × 174). Asigne los búferes en
  consecuencia.
- **Datos de audio:** PCM entrelazado, máximo 256 canales × 256 muestras
  por trama. Una trama flotante de 32 bits 256×256 es de ~256 KB.
- **MIDI máximo:** 1024 bytes por mensaje.
