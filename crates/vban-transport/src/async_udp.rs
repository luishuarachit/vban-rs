//! Async UDP transport feature-gated behind `async`.

use std::io;
use std::net::SocketAddr;
use std::sync::OnceLock;

use vban_core::VbanSocket;

static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn runtime() -> &'static tokio::runtime::Runtime {
    RUNTIME.get_or_init(|| tokio::runtime::Runtime::new().expect("failed to create tokio runtime"))
}

/// An async UDP transport that implements [`VbanSocket`] by bridging to
/// `tokio::net::UdpSocket` via a global tokio runtime.
///
/// Instantiate via [`AsyncUdpTransport::new()`] or
/// [`AsyncUdpTransport::bind()`]. The runtime is lazily created on first use.
pub struct AsyncUdpTransport {
    socket: tokio::net::UdpSocket,
}

impl AsyncUdpTransport {
    /// Create bound to a random OS-assigned port.
    pub fn new() -> io::Result<Self> {
        let socket = runtime().block_on(tokio::net::UdpSocket::bind("0.0.0.0:0"))?;
        Ok(Self { socket })
    }

    /// Create bound to a specific local port.
    pub fn bind(port: u16) -> io::Result<Self> {
        let addr = format!("0.0.0.0:{}", port);
        let socket = runtime().block_on(tokio::net::UdpSocket::bind(addr))?;
        Ok(Self { socket })
    }
}

impl VbanSocket for AsyncUdpTransport {
    fn send_to(&self, buf: &[u8], addr: SocketAddr) -> io::Result<usize> {
        runtime().block_on(self.socket.send_to(buf, addr))
    }

    fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        runtime().block_on(self.socket.recv_from(buf))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_and_ping() {
        let t = AsyncUdpTransport::bind(0).unwrap();
        let local = "127.0.0.1:0".parse().unwrap();
        // Just verify creation works; actual I/O tested via integration.
        let _ = t.send_to(b"ping", local);
    }
}
