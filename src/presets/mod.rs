//! Preset system — factory presets, user presets, and browser
//!
//! This module provides:
//! - `Preset` model with metadata for browser display
//! - Factory preset loading (94 elements, generated from ElementSpec)
//! - User preset file operations with sandboxing and index caching
//! - Browser UI integration (iced/VSTGUI)

pub mod browser;
pub mod factory;
pub mod model;
pub mod user;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::registry::ElementRegistry;

    #[test]
    fn test_preset_module_compiles() {
        // Just ensure the module compiles
    }
}
