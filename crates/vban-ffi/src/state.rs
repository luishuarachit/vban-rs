//! Global singleton state for the FFI layer.

use std::sync::{Arc, Mutex};

use vban_service::VmClient;

/// Global `VmClient` instance, guarded by a `Mutex` for thread safety.
///
/// Uses `Arc` so callers can clone the handle, drop the lock,
/// and perform I/O without blocking other threads.
pub static CLIENT: Mutex<Option<Arc<VmClient>>> = Mutex::new(None);
