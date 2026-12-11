//! Element definitions and registry
//!
//! This module contains per-element definitions aligned with `docs/elements.md`.

pub mod category;
pub mod data;
pub mod factory;
pub mod magnetism;
pub mod mapping;
pub mod registry;
pub mod spec;
pub mod state;

pub use category::ElementCategory;
pub use factory::{
    get_element, get_element_category, ElementCategory as GroupCategory, ElementDefinition,
    ElementSynthesisType,
};
pub use magnetism::{EmissionColor, MagnetismType};
pub use mapping::{
    default_macro_mod_ranges, map_atomic_mass, map_electronegativity, map_emission_color,
    map_magnetism, map_radioactivity, map_reactivity, map_valence, ElementPatch, MacroKnobs,
    MacroModRanges,
};
pub use registry::ElementRegistry;
pub use spec::ElementSpec;
pub use state::PhysicalState;
