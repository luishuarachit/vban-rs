//! RT client — receives VBAN RT packets and maintains a state mirror.

use std::io;
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

use crate::events::EventDispatcher;
use crate::nbs0::VbanRtPacketNbs0;
use crate::nbs1::VbanRtPacketNbs1;
use crate::state::VoicemeeterState;
use crate::subscription::SubscriptionHeartbeat;
use vban_core::header::{HEADER_SIZE, MAGIC};
use vban_core::protocol::SubProtocol;
use vban_core::service::ServiceType;
use vban_core::VbanError;

/// Client that receives VBAN RT packets and maintains a thread-safe state mirror.
///
/// Call [`start`](RtClient::start) to begin receiving on a background thread.
/// Access state via [`state`](RtClient::state) and register for dirty
/// notifications via [`on_pdirty`](RtClient::on_pdirty).
pub struct RtClient {
    state: Arc<VoicemeeterState>,
    events: Arc<EventDispatcher>,
    socket: Arc<UdpSocket>,
    target: SocketAddr,
    heartbeat: SubscriptionHeartbeat,
    running: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl RtClient {
    /// Create a new `RtClient` bound to a random UDP port.
    ///
    /// The client binds to `0.0.0.0:0` and sends the subscription to
    /// the given target.
    pub fn new(host: &str, port: u16) -> Result<Self, VbanError> {
        let target = format!("{}:{}", host, port)
            .to_socket_addrs()
            .map_err(VbanError::IoError)?
            .next()
            .ok_or_else(|| VbanError::IoError(io::Error::other("failed to resolve address")))?;

        let socket = UdpSocket::bind("0.0.0.0:0").map_err(VbanError::IoError)?;
        socket
            .set_read_timeout(Some(std::time::Duration::from_secs(1)))
            .map_err(VbanError::IoError)?;

        Ok(Self {
            state: Arc::new(VoicemeeterState::new()),
            events: Arc::new(EventDispatcher::new()),
            socket: Arc::new(socket),
            target,
            heartbeat: SubscriptionHeartbeat::new(),
            running: Arc::new(AtomicBool::new(false)),
            handle: None,
        })
    }

    /// Start receiving RT packets on a background thread.
    ///
    /// If already running, this is a no-op.
    pub fn start(&mut self) {
        if self.running.load(Ordering::Relaxed) {
            return;
        }
        self.running.store(true, Ordering::Relaxed);
        let running = self.running.clone();
        let socket = self.socket.clone();
        let state = self.state.clone();
        let events = self.events.clone();

        self.heartbeat.start(self.socket.clone(), self.target);

        self.handle = Some(thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while running.load(Ordering::Relaxed) {
                match socket.recv_from(&mut buf) {
                    Ok((n, _src)) => {
                        if n < HEADER_SIZE || &buf[..4] != MAGIC {
                            continue;
                        }
                        let sr_raw = buf[4];
                        let proto = SubProtocol::from_byte(sr_raw);
                        let nbc = buf[6];

                        match proto {
                            Some(SubProtocol::Service) if nbc == ServiceType::RtPacket as u8 => {
                                let body = &buf[HEADER_SIZE..n];
                                let nbs = buf[5];
                                match nbs {
                                    0 => {
                                        if let Ok(pkt) = VbanRtPacketNbs0::parse(body) {
                                            let dirty_was = state.is_parameters_dirty();
                                            state.update_nbs0(pkt);
                                            if !dirty_was && state.is_parameters_dirty() {
                                                events.fire_pdirty();
                                            }
                                        }
                                    }
                                    1 => {
                                        if let Ok(pkt) = VbanRtPacketNbs1::parse(body) {
                                            state.update_nbs1(pkt);
                                            events.fire_pdirty();
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            _ => {}
                        }
                    }
                    Err(_) => {
                        // Timeout — loop back and check running flag.
                    }
                }
            }
        }));
    }

    /// Stop the receive thread and heartbeat.
    pub fn stop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        self.heartbeat.stop();
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }

    /// Access the thread-safe state mirror.
    pub fn state(&self) -> &Arc<VoicemeeterState> {
        &self.state
    }

    /// Register a callback for parameter-dirty events.
    pub fn on_pdirty(&self, cb: Box<dyn Fn() + Send + 'static>) {
        self.events.on_pdirty(cb);
    }
}
