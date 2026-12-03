//! Synthesis Engines Module
//!
//! Contains all engine implementations:
//! - subtractive: Classic subtractive synthesis (Oscillator → Filter → Envelope)
//! - fm: 2-operator FM synthesis
//! - stubs: Wavetable, Granular, Physical Modeling (silence stubs for MVP)

pub mod subtractive;
pub mod fm;
pub mod stubs;

// Re-export for convenience
pub use subtractive::SubtractiveEngine;
pub use fm::FMEngine;
pub use stubs::{WavetableEngine, GranularEngine, PhysicalModelingEngine};