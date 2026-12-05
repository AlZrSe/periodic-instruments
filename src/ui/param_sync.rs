//! Parameter synchronization between UI and host

use std::sync::atomic::{AtomicBool, Ordering};

/// Parameter synchronization state
#[derive(Debug, Default)]
pub struct ParamSync {
    /// Flag indicating UI is currently updating from host (to prevent feedback loops)
    updating_from_host: AtomicBool,
    /// Last known parameter values for change detection
    last_values: [f32; 6],
    /// Pending parameter changes from host
    pending_changes: std::sync::Mutex<Vec<(usize, f32)>>,
}

impl ParamSync {
    pub fn new() -> Self {
        Self {
            updating_from_host: AtomicBool::new(false),
            last_values: [0.5, 0.0, 0.5, 0.5, 0.5, 0.5], // Default values
            pending_changes: std::sync::Mutex::new(Vec::new()),
        }
    }

    /// Begin host-to-UI update (prevents feedback)
    pub fn begin_host_update(&self) {
        self.updating_from_host.store(true, Ordering::Relaxed);
    }

    /// End host-to-UI update
    pub fn end_host_update(&self) {
        self.updating_from_host.store(false, Ordering::Relaxed);
    }

    /// Check if currently updating from host
    pub fn is_updating_from_host(&self) -> bool {
        self.updating_from_host.load(Ordering::Relaxed)
    }

    /// Check if parameter value changed significantly
    pub fn has_changed(&self, index: usize, new_value: f32, threshold: f32) -> bool {
        if index >= self.last_values.len() {
            return true;
        }
        (new_value - self.last_values[index]).abs() > threshold
    }

    /// Update last known value
    pub fn set_last_value(&mut self, index: usize, value: f32) {
        if index < self.last_values.len() {
            self.last_values[index] = value;
        }
    }

    /// Queue a parameter change from host
    pub fn queue_host_change(&self, index: usize, normalized_value: f32) {
        if let Ok(mut pending) = self.pending_changes.lock() {
            pending.push((index, normalized_value.clamp(0.0, 1.0)));
        }
    }

    /// Drain pending changes from host
    pub fn drain_pending(&self) -> Vec<(usize, f32)> {
        if let Ok(mut pending) = self.pending_changes.lock() {
            std::mem::take(&mut *pending)
        } else {
            Vec::new()
        }
    }

    /// Check if a UI change should be sent to host (not a feedback loop)
    pub fn should_send_to_host(&self, index: usize, new_value: f32) -> bool {
        if self.is_updating_from_host() {
            return false; // Don't send back changes that came from host
        }
        self.has_changed(index, new_value, 0.001)
    }
}
