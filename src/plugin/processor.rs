//! Audio processor — allocation-free process callback
//!
//! Implements the VST3 audio processing callback with:
//! - Silence output (stub implementation)
//! - Allocation-free on audio thread
//! - Variable block size and sample rate support
//! - Bypass handling

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Maximum supported block size
pub const MAX_BLOCK_SIZE: usize = 4096;

/// Audio processor state
pub struct PeriodicInstrumentsProcessor {
    /// Shared parameter values
    parameters: std::sync::Arc<crate::plugin::parameters::ParameterValues>,
    /// Bypass state
    bypassed: AtomicBool,
}

impl PeriodicInstrumentsProcessor {
    /// Create new processor instance
    pub fn new(_sample_rate: f32, _max_block_size: u32) -> Self {
        Self {
            parameters: crate::plugin::parameters::ParameterValues::new(),
            bypassed: AtomicBool::new(false),
        }
    }

    /// Get parameter values (for editor/automation)
    pub fn parameters(&self) -> Arc<crate::plugin::parameters::ParameterValues> {
        Arc::clone(&self.parameters)
    }

    /// Set bypass state
    pub fn set_bypass(&mut self, bypassed: bool) {
        self.bypassed.store(bypassed, Ordering::Relaxed);
    }
}
