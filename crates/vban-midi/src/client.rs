//! MIDI message client over VBAN Serial protocol.

use std::net::SocketAddr;

use vban_core::FrameCounter;
use vban_core::VbanError;
use vban_core::VbanSocket;
use vban_transport::UdpTransport;

use crate::packet::VbanMidiPacket;

/// Client for sending and receiving MIDI messages over the VBAN Serial protocol.
pub struct MidiClient {
    transport: Box<dyn VbanSocket>,
    frame_counter: FrameCounter,
}

impl MidiClient {
    /// Create a new `MidiClient` bound to a random local port.
    pub fn new() -> Result<Self, VbanError> {
        let transport = UdpTransport::new().map_err(VbanError::IoError)?;
        Ok(Self {
            transport: Box::new(transport),
            frame_counter: FrameCounter::new(),
        })
    }

    /// Send a MIDI packet to the given target address.
    pub fn send(&self, packet: &VbanMidiPacket, target: SocketAddr) -> Result<(), VbanError> {
        let mut bytes = packet.to_bytes();
        let fc = self.frame_counter.bump();
        bytes[24..28].copy_from_slice(&fc.to_le_bytes());
        self.transport
            .send_to(&bytes, target)
            .map_err(VbanError::IoError)?;
        Ok(())
    }

    /// Receive a MIDI packet, blocking until one arrives (or timeout).
    pub fn recv(&self) -> Result<(VbanMidiPacket, SocketAddr), VbanError> {
        let mut buf = [0u8; vban_core::MAX_UDP_PAYLOAD];
        let (n, src) = self
            .transport
            .recv_from(&mut buf)
            .map_err(VbanError::IoError)?;
        let pkt = VbanMidiPacket::parse(&buf[..n])?;
        Ok((pkt, src))
    }
}
