//! RT subscription heartbeat — keeps Voicemeeter sending RT packets.

use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use vban_core::protocol::SubProtocol;
use vban_core::service::ServiceType;
use vban_core::stream_name::StreamName;

/// Sends periodic RTPACKETREGISTER packets to keep the RT stream alive.
///
/// Voicemeeter stops sending RT packets if no subscription packet is
/// received for ~15 seconds. This heartbeat sends one every 10 seconds.
pub struct SubscriptionHeartbeat {
    running: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Default for SubscriptionHeartbeat {
    fn default() -> Self {
        Self::new()
    }
}

impl SubscriptionHeartbeat {
    /// Create a new subscription heartbeat.
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            handle: None,
        }
    }

    /// Start the heartbeat on a background thread.
    ///
    /// If already running, this is a no-op.
    pub fn start(&mut self, socket: Arc<UdpSocket>, target: SocketAddr) {
        if self.running.load(Ordering::Relaxed) {
            return;
        }
        self.running.store(true, Ordering::Relaxed);
        let running = self.running.clone();

        self.handle = Some(thread::spawn(move || {
            let Ok(stream_name) = StreamName::new("Register-RTP") else {
                return;
            };
            let mut frame_counter: u32 = 0;

            // Build subscription packet header once.
            let mut hdr = [0u8; 28];
            hdr[0..4].copy_from_slice(b"VBAN");
            hdr[4] = SubProtocol::Service as u8;
            hdr[5] = 0; // NBS=0
            hdr[6] = ServiceType::RtPacketRegister as u8;
            hdr[7] = 15; // timeout = 15s
            hdr[8..24].copy_from_slice(stream_name.as_bytes());

            while running.load(Ordering::Relaxed) {
                hdr[24..28].copy_from_slice(&frame_counter.to_le_bytes());
                let _ = socket.send_to(&hdr, target);
                frame_counter = frame_counter.wrapping_add(1);

                // Sleep for 10 seconds, checking stop flag every 500ms.
                for _ in 0..20 {
                    if !running.load(Ordering::Relaxed) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(500));
                }
            }
        }));
    }

    /// Stop the heartbeat thread.
    pub fn stop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}
