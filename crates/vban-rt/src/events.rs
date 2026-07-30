//! Event dispatcher for dirty-state notifications.

use std::sync::Mutex;

type DirtyCallback = Box<dyn Fn() + Send + 'static>;

/// Manages callbacks for parameter-dirty and level-dirty events.
///
/// Callbacks are invoked from the RT receive thread when changes are
/// detected in the state mirror.
pub struct EventDispatcher {
    pdirty_callbacks: Mutex<Vec<DirtyCallback>>,
}

impl Default for EventDispatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl EventDispatcher {
    /// Create a new event dispatcher.
    pub fn new() -> Self {
        Self {
            pdirty_callbacks: Mutex::new(Vec::new()),
        }
    }

    /// Register a callback invoked when parameter dirtiness is detected.
    pub fn on_pdirty(&self, cb: DirtyCallback) {
        self.pdirty_callbacks
            .lock()
            .expect("lock poisoned")
            .push(cb);
    }

    /// Fire all registered pdirty callbacks.
    pub fn fire_pdirty(&self) {
        let cbs = self.pdirty_callbacks.lock().expect("lock poisoned");
        for cb in cbs.iter() {
            cb();
        }
    }
}
