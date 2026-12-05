//! Synthesis Engines Module
//!
//! Contains all engine implementations:
//! - subtractive: Classic subtractive synthesis (Oscillator → Filter → Envelope)
//! - fm: 2-operator FM synthesis
//! - stubs: Wavetable, Granular, Physical Modeling (silence stubs for MVP)

pub mod fm;
pub mod stubs;
pub mod subtractive;

// Re-export for convenience
pub use fm::FMEngine;
pub use stubs::{GranularEngine, PhysicalModelingEngine, WavetableEngine};
pub use subtractive::SubtractiveEngine;
