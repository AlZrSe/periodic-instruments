//! Audio processor — allocation-free process callback
//!
//! Implements the VST3 audio processing callback with:
//! - Silence output (stub implementation)
//! - Allocation-free on audio thread
//! - Variable block size and sample rate support
//! - Bypass handling

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Maximum supported block size
pub const MAX_BLOCK_SIZE: usize = 4096;

/// Audio processor state
pub struct PeriodicInstrumentsProcessor {
    /// Shared parameter values
    parameters: Arc<crate::plugin::parameters::ParameterValues>,
    /// Current sample rate
    sample_rate: f32,
    /// Current maximum block size
    max_block_size: u32,
    /// Bypass state
    bypassed: AtomicBool,
    /// Processing active flag
    active: AtomicBool,
}

impl PeriodicInstrumentsProcessor {
    /// Create new processor instance
    pub fn new(sample_rate: f32, max_block_size: u32) -> Self {
        let max_block = max_block_size as usize;
        assert!(max_block <= MAX_BLOCK_SIZE, "Block size exceeds maximum");

        Self {
            parameters: crate::plugin::parameters::ParameterValues::new(),
            sample_rate,
            max_block_size,
            bypassed: AtomicBool::new(false),
            active: AtomicBool::new(false),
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