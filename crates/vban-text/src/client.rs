//! VBAN TEXT command client.

use std::io;
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::Mutex;

use vban_core::FrameCounter;
use vban_core::VbanError;
use vban_core::VbanHeader;
use vban_core::VbanSocket;
use vban_core::{StreamName, HEADER_SIZE};
use vban_transport::RateLimiter;
use vban_transport::UdpTransport;

/// Sends TEXT commands to a Voicemeeter instance over UDP.
///
/// Rate limiting (20 ms minimum interval) and frame counter bumping
/// are applied automatically on every [`send`](TextClient::send) call.
///
/// # Example
///
/// ```no_run
/// use vban_text::TextClient;
///
/// let client = TextClient::new("192.168.1.50", 6980, "Command1").unwrap();
/// client.send("Strip[0].Mute=1;").unwrap();
/// ```
pub struct TextClient {
    transport: Box<dyn VbanSocket>,
    header: VbanHeader,
    rate_limiter: Mutex<RateLimiter>,
    target: SocketAddr,
    frame_counter: FrameCounter,
}

impl TextClient {
    /// Create a new `TextClient` bound to a random local UDP port.
    ///
    /// Validates the stream name (max 16 bytes) and resolves the target
    /// address.
    pub fn new(host: &str, port: u16, stream_name: &str) -> Result<Self, VbanError> {
        let target = format!("{}:{}", host, port)
            .to_socket_addrs()
            .map_err(VbanError::IoError)?
            .next()
            .ok_or_else(|| VbanError::IoError(io::Error::other("failed to resolve address")))?;

        let name = StreamName::new(stream_name)?;
        let transport = UdpTransport::new().map_err(VbanError::IoError)?;
        let header = VbanHeader::new(name);

        Ok(Self {
            transport: Box::new(transport),
            header,
            rate_limiter: Mutex::new(RateLimiter::default()),
            target,
            frame_counter: FrameCounter::new(),
        })
    }

    /// Send a TEXT command string to the configured Voicemeeter.
    ///
    /// Automatically enforces rate limiting and bumps the frame counter.
    pub fn send(&self, command: &str) -> Result<(), VbanError> {
        {
            let mut limiter = self.rate_limiter.lock().expect("lock poisoned");
            limiter.wait_if_needed();
        }

        let fc = self.frame_counter.bump();
        let mut header = self.header.clone();
        header.frame_counter = fc;
        let header_bytes = header.to_bytes();

        let mut packet = Vec::with_capacity(HEADER_SIZE + command.len());
        packet.extend_from_slice(&header_bytes);
        packet.extend_from_slice(command.as_bytes());

        let sent = self
            .transport
            .send_to(&packet, self.target)
            .map_err(VbanError::IoError)?;
        if sent != packet.len() {
            return Err(VbanError::IoError(std::io::Error::new(
                std::io::ErrorKind::WriteZero,
                "incomplete send",
            )));
        }

        Ok(())
    }
}
