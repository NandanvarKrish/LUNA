use std::sync::atomic::{AtomicBool, Ordering};

/// Deterministic Offline Lock enforced in Rust Core outside any LLM prompt.
pub struct OfflineLock {
    enabled: AtomicBool,
}

impl OfflineLock {
    pub fn new(default_on: bool) -> Self {
        Self {
            enabled: AtomicBool::new(default_on),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }

    pub fn set_enabled(&self, value: bool) {
        self.enabled.store(value, Ordering::SeqCst);
    }
}
