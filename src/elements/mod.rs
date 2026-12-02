//! Element definitions and registry
//!
//! This module contains per-element definitions aligned with `docs/elements.md`.

pub mod category;
pub mod data;
pub mod magnetism;
pub mod registry;
pub mod spec;
pub mod state;

pub use category::ElementCategory;
pub use magnetism::{EmissionColor, MagnetismType};
pub use registry::ElementRegistry;
pub use spec::ElementSpec;
pub use state::PhysicalState;
