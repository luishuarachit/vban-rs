//! Core traits for extensible protocol handling.

use std::io;
use std::net::SocketAddr;

use crate::header::VbanHeader;
use crate::protocol::SubProtocol;
use crate::VbanError;

/// Abstract socket interface for pluggable transport.
///
/// Enables swapping between `std::net::UdpSocket`, tokio, or mock transports
/// for testing.
pub trait VbanSocket: Send + Sync {
    /// Send a buffer of bytes to the given socket address.
    fn send_to(&self, buf: &[u8], addr: SocketAddr) -> io::Result<usize>;
    /// Receive bytes into a buffer, returning the count and source address.
    fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)>;
}

/// Handler registered with a [`PacketDispatcher`] to process incoming packets.
///
/// Each handler declares which [`SubProtocol`] it processes. The dispatcher
/// routes validated packets to the matching handler.
pub trait ProtocolHandler: Send + Sync {
    /// Return the sub-protocol this handler processes.
    fn sub_protocol(&self) -> SubProtocol;
    /// Process a validated VBAN packet. Called by the dispatcher.
    fn handle(
        &self,
        header: &VbanHeader,
        payload: &[u8],
        src: SocketAddr,
    ) -> Result<ProtocolEvent, VbanError>;
}

/// Events emitted by protocol handlers after processing a packet.
pub enum ProtocolEvent {
    /// A TEXT command was received successfully.
    TextReceived(String),
}

/// Dispatches incoming VBAN packets to registered protocol handlers.
///
/// New protocol crates (Audio, MIDI, Video) register their handlers here
/// without modifying any existing crate.
pub struct PacketDispatcher {
    handlers: Vec<Box<dyn ProtocolHandler>>,
}

impl PacketDispatcher {
    /// Create a new empty dispatcher.
    pub fn new() -> Self {
        Self {
            handlers: Vec::new(),
        }
    }
}

impl Default for PacketDispatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl PacketDispatcher {
    /// Register a handler for a specific sub-protocol.
    pub fn register(&mut self, handler: Box<dyn ProtocolHandler>) {
        self.handlers.push(handler);
    }

    /// Dispatch a packet to all registered handlers that match the sub-protocol.
    ///
    /// Iterates over registered handlers and calls `handle()` on each whose
    /// `sub_protocol()` matches the given header's sub-protocol. Collects and
    /// returns all emitted events.
    pub fn dispatch(
        &self,
        header: &VbanHeader,
        payload: &[u8],
        src: SocketAddr,
    ) -> Vec<Result<ProtocolEvent, VbanError>> {
        let mut results = Vec::new();
        for handler in &self.handlers {
            if handler.sub_protocol() == header.sub_protocol {
                results.push(handler.handle(header, payload, src));
            }
        }
        results
    }
}
