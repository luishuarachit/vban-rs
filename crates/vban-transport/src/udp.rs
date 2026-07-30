//! UDP socket wrapper implementing [`VbanSocket`].

use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use vban_core::VbanSocket;

/// A blocking UDP transport that implements [`VbanSocket`].
///
/// Wraps [`std::net::UdpSocket`] with a 1-second read timeout.
pub struct UdpTransport {
    socket: UdpSocket,
}

impl UdpTransport {
    /// Create a new `UdpTransport` bound to a random OS-assigned port.
    pub fn new() -> io::Result<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        socket.set_read_timeout(Some(Duration::from_secs(1)))?;
        Ok(Self { socket })
    }

    /// Create a new `UdpTransport` bound to a specific local port.
    pub fn bind(port: u16) -> io::Result<Self> {
        let addr = std::net::SocketAddrV4::new(std::net::Ipv4Addr::UNSPECIFIED, port);
        let socket = UdpSocket::bind(addr)?;
        socket.set_read_timeout(Some(Duration::from_secs(1)))?;
        Ok(Self { socket })
    }
}

impl VbanSocket for UdpTransport {
    fn send_to(&self, buf: &[u8], addr: SocketAddr) -> io::Result<usize> {
        self.socket.send_to(buf, addr)
    }

    fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        self.socket.recv_from(buf)
    }
}
