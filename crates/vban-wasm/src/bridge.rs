//! WebSocket transport bridge.
//!
//! Browsers cannot open raw UDP sockets. This module connects to a relay
//! server (typically running on the same host as Voicemeeter) that converts
//! WebSocket messages to VBAN UDP packets and vice versa.

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CloseEvent, ErrorEvent, MessageEvent, WebSocket};

/// Wraps a [`WebSocket`] connection to a VBAN relay.
///
/// Messages are sent as raw bytes (binary WebSocket frames). The relay
/// forwards them as UDP to the target Voicemeeter instance.
pub struct WsBridge {
    ws: WebSocket,
}

#[allow(dead_code)]
impl WsBridge {
    /// Connect to a VBAN relay at the given URL (e.g. `"ws://192.168.1.50:8080"`).
    ///
    /// Returns immediately. The WebSocket handshake happens asynchronously in the
    /// browser event loop. Callers should wait for the `onopen` callback before
    /// calling `send()` to avoid data loss.
    pub fn connect(url: &str) -> Result<Self, JsValue> {
        let ws = WebSocket::new(url)?;
        ws.set_binary_type(web_sys::BinaryType::Arraybuffer);
        Ok(Self { ws })
    }

    /// Send raw VBAN packet bytes via the WebSocket relay.
    ///
    /// Returns `Err(JsValue)` if the WebSocket is not in OPEN state.
    pub fn send(&self, data: &[u8]) -> Result<(), JsValue> {
        if self.ws.ready_state() != WebSocket::OPEN {
            return Err(JsValue::from_str("WebSocket is not connected"));
        }
        let buf = js_sys::Uint8Array::from(data);
        self.ws.send_with_array_buffer(&buf.buffer())
    }

    /// Set the `onopen` handler, called when the connection is established.
    pub fn on_open(&self, handler: impl Fn() + 'static) {
        let cb = Closure::<dyn Fn(JsValue)>::new(move |_ev: JsValue| {
            handler();
        });
        self.ws.set_onopen(Some(cb.as_ref().unchecked_ref()));
        cb.forget();
    }

    /// Set the `onmessage` handler for incoming VBAN data.
    pub fn on_message(&self, handler: impl Fn(Vec<u8>) + 'static) {
        let cb = Closure::<dyn Fn(MessageEvent)>::new(move |ev: MessageEvent| {
            if let Some(buf) = ev.data().dyn_ref::<js_sys::ArrayBuffer>() {
                let view = js_sys::Uint8Array::new(buf);
                let mut bytes = vec![0u8; view.length() as usize];
                view.copy_to(&mut bytes);
                handler(bytes);
            }
        });
        self.ws.set_onmessage(Some(cb.as_ref().unchecked_ref()));
        cb.forget();
    }

    /// Set the `onerror` handler.
    pub fn on_error(&self, handler: impl Fn(String) + 'static) {
        let cb = Closure::<dyn Fn(ErrorEvent)>::new(move |ev: ErrorEvent| {
            handler(ev.message());
        });
        self.ws.set_onerror(Some(cb.as_ref().unchecked_ref()));
        cb.forget();
    }

    /// Set the `onclose` handler.
    pub fn on_close(&self, handler: impl Fn(u16, String) + 'static) {
        let cb = Closure::<dyn Fn(CloseEvent)>::new(move |ev: CloseEvent| {
            handler(ev.code(), ev.reason());
        });
        self.ws.set_onclose(Some(cb.as_ref().unchecked_ref()));
        cb.forget();
    }
}
