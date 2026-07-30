//! Audio PCM streaming client over VBAN Audio protocol.

use std::net::SocketAddr;

use vban_core::FrameCounter;
use vban_core::VbanError;
use vban_core::VbanSocket;
use vban_transport::UdpTransport;

use crate::packet::VbanAudioPacket;

/// Client for sending and receiving VBAN Audio PCM streams.
pub struct AudioClient {
    transport: Box<dyn VbanSocket>,
    frame_counter: FrameCounter,
}

impl AudioClient {
    /// Create a new `AudioClient` bound to a random local port.
    pub fn new() -> Result<Self, VbanError> {
        let transport = UdpTransport::new().map_err(VbanError::IoError)?;
        Ok(Self {
            transport: Box::new(transport),
            frame_counter: FrameCounter::new(),
        })
    }

    /// Send an audio packet to the given target address.
    pub fn send(&self, packet: &VbanAudioPacket, target: SocketAddr) -> Result<(), VbanError> {
        let mut bytes = packet.to_bytes();
        // Overwrite the frame counter placeholder at offset 24 with a real counter.
        let fc = self.frame_counter.bump();
        bytes[24..28].copy_from_slice(&fc.to_le_bytes());
        self.transport
            .send_to(&bytes, target)
            .map_err(VbanError::IoError)?;
        Ok(())
    }

    /// Receive an audio packet, blocking until one arrives (or timeout).
    pub fn recv(&self) -> Result<(VbanAudioPacket, SocketAddr), VbanError> {
        let mut buf = [0u8; vban_core::MAX_UDP_PAYLOAD];
        let (n, src) = self
            .transport
            .recv_from(&mut buf)
            .map_err(VbanError::IoError)?;
        let pkt = VbanAudioPacket::parse(&buf[..n])?;
        Ok((pkt, src))
    }
}
