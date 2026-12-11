//! Patch/Preset Data Structures
//!
//! Minimal patch structure for MVP engine integration.
//! Full preset system in Task 008.

use crate::core::engine::EngineKind;
use serde::{Deserialize, Serialize};

/// Patch data for subtractive engine.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SubtractivePatch {
    /// Oscillator waveform override (None = use element default)
    pub waveform: Option<u8>,
    /// Filter type override
    pub filter_type: Option<u8>,
    /// Additional engine-specific parameters (extensible)
    #[serde(default)]
    pub extra: std::collections::HashMap<String, f32>,
}

/// Patch data for FM engine.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FMPatch {
    /// Fixed ratio override (None = use Radiance macro)
    pub ratio: Option<f32>,
    /// Fixed modulation index override (None = use Reactivity macro)
    pub mod_index: Option<f32>,
    /// Operator waveform overrides (both sine for classic FM)
    pub carrier_waveform: Option<u8>,
    pub modulator_waveform: Option<u8>,
    #[serde(default)]
    pub extra: std::collections::HashMap<String, f32>,
}

/// Complete patch/preset structure.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Patch {
    /// Engine kind this patch is for (overrides category-derived kind)
    pub engine_kind: Option<EngineKind>,
    /// Subtractive engine parameters
    pub subtractive: Option<SubtractivePatch>,
    /// FM engine parameters
    pub fm: Option<FMPatch>,
    /// Global patch metadata
    pub name: String,
    pub author: String,
    pub version: u32,
}

impl Patch {
    /// Create empty patch for given engine kind.
    pub fn new(engine_kind: EngineKind) -> Self {
        Self {
            engine_kind: Some(engine_kind),
            name: "New Patch".to_string(),
            author: "".to_string(),
            version: 1,
            ..Default::default()
        }
    }

    /// Check if patch is compatible with engine kind.
    pub fn compatible_with(&self, kind: EngineKind) -> bool {
        self.engine_kind.map_or(true, |k| k == kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_patch_creation() {
        let patch = Patch::new(EngineKind::Subtractive);
        assert_eq!(patch.engine_kind, Some(EngineKind::Subtractive));
        assert!(patch.compatible_with(EngineKind::Subtractive));
        assert!(!patch.compatible_with(EngineKind::FM));
    }

    #[test]
    fn test_patch_default_compatible_all() {
        let patch = Patch::default();
        // No engine_kind = compatible with all
        assert!(patch.compatible_with(EngineKind::Subtractive));
        assert!(patch.compatible_with(EngineKind::FM));
    }

    #[test]
    fn test_subtractive_patch() {
        let mut patch = SubtractivePatch::default();
        patch.waveform = Some(1); // Saw
        patch.filter_type = Some(0); // LowPass

        let full_patch = Patch {
            engine_kind: Some(EngineKind::Subtractive),
            subtractive: Some(patch),
            ..Default::default()
        };

        assert!(full_patch.subtractive.is_some());
        assert_eq!(full_patch.subtractive.unwrap().waveform, Some(1));
    }

    #[test]
    fn test_fm_patch() {
        let mut patch = FMPatch::default();
        patch.ratio = Some(2.0);
        patch.mod_index = Some(5.0);

        let full_patch = Patch {
            engine_kind: Some(EngineKind::FM),
            fm: Some(patch),
            ..Default::default()
        };

        assert!(full_patch.fm.is_some());
        assert_eq!(full_patch.fm.unwrap().ratio, Some(2.0));
    }
}
