#![deny(missing_docs)]

//! VBAN for WebAssembly — control Voicemeeter from the browser.
//!
//! Since browsers cannot open raw UDP sockets, all VBAN traffic is relayed
//! through a WebSocket-to-UDP bridge running on the target host.
//!
//! ## Usage (JavaScript)
//!
//! ```js
//! import init, { VbanClient, VbanClientBuilder } from "vban-wasm";
//!
//! await init();
//! const client = new VbanClient("ws://192.168.1.50:8080", "Command1");
//! client.send_text("Strip[0].Mute=1;");
//! ```

mod bridge;

use wasm_bindgen::prelude::*;

use vban_core::FrameCounter;
use vban_core::StreamName;
use vban_core::VbanHeader;
use vban_core::HEADER_SIZE;

use crate::bridge::WsBridge;

/// WASM-exposed Voicemeeter client that sends VBAN TEXT commands via a
/// WebSocket relay.
#[wasm_bindgen]
pub struct VbanClient {
    bridge: WsBridge,
    header: VbanHeader,
    frame_counter: FrameCounter,
}

#[wasm_bindgen]
impl VbanClient {
    /// Connect to a VBAN WebSocket relay.
    ///
    /// - `relay_url` — e.g. `"ws://192.168.1.50:8080"`
    /// - `stream_name` — stream name for the TEXT header (max 16 chars)
    #[wasm_bindgen(constructor)]
    pub fn new(relay_url: &str, stream_name: &str) -> Result<VbanClient, JsValue> {
        let name = StreamName::new(stream_name)
            .map_err(|_| js_sys::Error::new("invalid stream name (max 16 chars)"))?;
        let bridge = WsBridge::connect(relay_url)?;
        let header = VbanHeader::new(name);
        Ok(Self {
            bridge,
            header,
            frame_counter: FrameCounter::default(),
        })
    }

    /// Send a VBAN TEXT command to Voicemeeter.
    ///
    /// Example: `client.send_text("Strip[0].Mute=1;");`
    pub fn send_text(&self, command: &str) -> Result<(), JsValue> {
        let mut packet = Vec::with_capacity(HEADER_SIZE + command.len());
        let mut header = self.header.clone();
        header.frame_counter = self.frame_counter.bump();
        packet.extend_from_slice(&header.to_bytes());
        packet.extend_from_slice(command.as_bytes());
        self.bridge.send(&packet)
    }

    /// Set a float parameter.
    pub fn set_float(&self, param: &str, value: f32) -> Result<(), JsValue> {
        let cmd = format!("{}={};", param, value);
        self.send_text(&cmd)
    }

    /// Set a string parameter.
    pub fn set_string(&self, param: &str, value: &str) -> Result<(), JsValue> {
        let cmd = format!("{}={};", param, value);
        self.send_text(&cmd)
    }
}

/// Builder pattern for `VbanClient` with optional configuration.
#[wasm_bindgen]
pub struct VbanClientBuilder {
    relay_url: String,
    stream_name: String,
}

#[wasm_bindgen]
impl VbanClientBuilder {
    /// Create a new builder with the required relay URL and stream name.
    #[wasm_bindgen(constructor)]
    pub fn new(relay_url: &str, stream_name: &str) -> Self {
        Self {
            relay_url: relay_url.to_string(),
            stream_name: stream_name.to_string(),
        }
    }

    /// Build the `VbanClient`.
    pub fn build(&self) -> Result<VbanClient, JsValue> {
        VbanClient::new(&self.relay_url, &self.stream_name)
    }
}
