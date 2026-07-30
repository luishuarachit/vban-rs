//! FFI exports: `VBVMR_Login`, `VBVMR_LoginEx`, `VBVMR_Logout`.

use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::Duration;

use vban_service::VmClient;
use vban_service::{ServiceType, StreamName, SubProtocol, HEADER_SIZE, MAGIC};

use crate::state;

/// Perform a quick VBAN probe to check if a Voicemeeter instance is reachable.
///
/// Sends a PING packet and waits up to 150 ms for a PONG response.
/// Returns `true` if a valid PONG is received.
fn probe_voicemeeter(host: &str, port: u16) -> bool {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(_) => return false,
    };
    if socket
        .set_read_timeout(Some(Duration::from_millis(150)))
        .is_err()
    {
        return false;
    }
    let target: SocketAddr = match format!("{}:{}", host, port).parse() {
        Ok(a) => a,
        Err(_) => return false,
    };
    let name = match StreamName::new("PING0") {
        Ok(n) => n,
        Err(_) => return false,
    };

    let mut hdr = [0u8; HEADER_SIZE];
    hdr[0..4].copy_from_slice(MAGIC);
    hdr[4] = SubProtocol::Service as u8;
    hdr[6] = ServiceType::PingPong as u8;
    hdr[8..24].copy_from_slice(name.as_bytes());

    let mut ping_packet = Vec::with_capacity(HEADER_SIZE);
    ping_packet.extend_from_slice(&hdr);

    if socket.send_to(&ping_packet, target).is_err() {
        return false;
    }

    let mut buf = [0u8; HEADER_SIZE + 16];
    match socket.recv_from(&mut buf) {
        Ok((n, _)) => {
            n >= HEADER_SIZE && &buf[..4] == MAGIC && buf[6] == ServiceType::PingPong as u8
        }
        Err(_) => false,
    }
}

/// Open communication with Voicemeeter on `localhost:6980` with stream name `"Command1"`.
///
/// Returns `-2` if already logged in, `-1` on error, `0` on success (VM running),
/// or `1` on success (connection OK but Voicemeeter application not detected).
#[no_mangle]
pub extern "system" fn VBVMR_Login() -> i32 {
    {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        if guard.is_some() {
            return -2;
        }
    }

    let vm_running = probe_voicemeeter("localhost", 6980);

    let client = match VmClient::new("localhost", 6980, "Command1") {
        Ok(c) => c,
        Err(_) => return -1,
    };

    let mut guard = state::CLIENT.lock().expect("lock poisoned");
    *guard = Some(Arc::new(client));
    if vm_running {
        0
    } else {
        1
    }
}

/// Open communication with Voicemeeter using custom connection parameters.
///
/// `properties` — reserved, must be `0`. Connection parameters are read from
/// environment variables: `VBAN_HOST` (default `"localhost"`), `VBAN_PORT`
/// (default `"6980"`), `VBAN_STREAM` (default `"Command1"`).
///
/// Returns `-2` if already logged in, `-1` on error, `0` on success (VM running),
/// or `1` on success (connection OK but Voicemeeter application not detected).
#[no_mangle]
pub extern "system" fn VBVMR_LoginEx(_properties: i32) -> i32 {
    let host = std::env::var("VBAN_HOST").unwrap_or_else(|_| "localhost".to_string());
    let port: u16 = std::env::var("VBAN_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(6980);
    let stream = std::env::var("VBAN_STREAM").unwrap_or_else(|_| "Command1".to_string());

    {
        let guard = state::CLIENT.lock().expect("lock poisoned");
        if guard.is_some() {
            return -2;
        }
    }

    let vm_running = probe_voicemeeter(&host, port);

    let client = match VmClient::new(&host, port, &stream) {
        Ok(c) => c,
        Err(_) => return -1,
    };

    let mut guard = state::CLIENT.lock().expect("lock poisoned");
    *guard = Some(Arc::new(client));
    if vm_running {
        0
    } else {
        1
    }
}

/// Close the communication pipe with Voicemeeter.
#[no_mangle]
pub extern "system" fn VBVMR_Logout() -> i32 {
    let mut guard = state::CLIENT.lock().expect("lock poisoned");
    *guard = None;
    0
}
