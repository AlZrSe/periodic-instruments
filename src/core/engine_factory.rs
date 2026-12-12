//! Engine Factory — maps ElementCategory to EngineKind and creates engine instances.

use crate::core::engine::{EngineKind, PatchError, VoiceEngine};
use crate::core::patch::Patch;
use crate::elements::factory::{get_element_category, ElementCategory};
use crate::engines::fm::FMEngine;
use crate::engines::stubs::{GranularEngine, PhysicalModelingEngine, WavetableEngine};
use crate::engines::subtractive::SubtractiveEngine;

/// Map ElementCategory to EngineKind for MVP.
/// Per docs/elements.md group families.
pub fn engine_for_category(category: ElementCategory) -> EngineKind {
    match category {
        // Metals → Subtractive
        ElementCategory::AlkaliMetal => EngineKind::Subtractive,
        ElementCategory::AlkalineEarthMetal => EngineKind::Subtractive,
        ElementCategory::TransitionMetal => EngineKind::Subtractive,
        ElementCategory::PostTransitionMetal => EngineKind::Subtractive,
        // Metalloids → FM (glassy/bell-like)
        ElementCategory::Metalloid => EngineKind::FM,
        // Nonmetals → mostly Subtractive (Carbon group could be Wavetable)
        ElementCategory::Nonmetal => EngineKind::Subtractive,
        // Halogens → Subtractive (sharp, biting)
        ElementCategory::Halogen => EngineKind::Subtractive,
        // Noble gases → Subtractive (airy, glowing)
        ElementCategory::NobleGas => EngineKind::Subtractive,
        // Lanthanides → FM (rare-earth shimmer)
        ElementCategory::Lanthanide => EngineKind::FM,
        // Actinides → Granular stub (radioactive, unstable)
        ElementCategory::Actinide => EngineKind::Granular,
    }
}

/// Create a boxed engine instance for the given kind and sample rate.
/// If `patch` is provided and has an `engine_kind`, it overrides `kind`.
pub fn create_engine(
    kind: EngineKind,
    sample_rate: f32,
    patch: Option<&Patch>,
) -> Box<dyn VoiceEngine> {
    // Patch override: if patch specifies a different engine kind, use that
    let effective_kind = patch
        .and_then(|p| p.engine_kind.and_then(EngineKind::from_repr))
        .unwrap_or(kind);

    match effective_kind {
        EngineKind::Subtractive => Box::new(SubtractiveEngine::new(sample_rate)),
        EngineKind::FM => Box::new(FMEngine::new(sample_rate)),
        EngineKind::Wavetable => Box::new(WavetableEngine::new(sample_rate)),
        EngineKind::Granular => Box::new(GranularEngine::new(sample_rate)),
        EngineKind::PhysicalModeling => Box::new(PhysicalModelingEngine::new(sample_rate)),
    }
}

/// Create engine for an element's category (convenience function).
pub fn create_engine_for_element(
    atomic_number: u8,
    sample_rate: f32,
    patch: Option<&Patch>,
) -> Box<dyn VoiceEngine> {
    let category = get_element_category(atomic_number);
    let kind = engine_for_category(category);
    create_engine(kind, sample_rate, patch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_for_category_all() {
        assert_eq!(
            engine_for_category(ElementCategory::AlkaliMetal),
            EngineKind::Subtractive
        );
        assert_eq!(
            engine_for_category(ElementCategory::AlkalineEarthMetal),
            EngineKind::Subtractive
        );
        assert_eq!(
            engine_for_category(ElementCategory::TransitionMetal),
            EngineKind::Subtractive
        );
        assert_eq!(
            engine_for_category(ElementCategory::PostTransitionMetal),
            EngineKind::Subtractive
        );
        assert_eq!(
            engine_for_category(ElementCategory::Metalloid),
            EngineKind::FM
        );
        assert_eq!(
            engine_for_category(ElementCategory::Nonmetal),
            EngineKind::Subtractive
        );
        assert_eq!(
            engine_for_category(ElementCategory::Halogen),
            EngineKind::Subtractive
        );
        assert_eq!(
            engine_for_category(ElementCategory::NobleGas),
            EngineKind::Subtractive
        );
        assert_eq!(
            engine_for_category(ElementCategory::Lanthanide),
            EngineKind::FM
        );
        assert_eq!(
            engine_for_category(ElementCategory::Actinide),
            EngineKind::Granular
        );
    }

    #[test]
    fn test_create_engine_all_kinds() {
        let sr = 44100.0;
        let engines = [
            (EngineKind::Subtractive, "Subtractive"),
            (EngineKind::FM, "FM"),
            (EngineKind::Wavetable, "Wavetable"),
            (EngineKind::Granular, "Granular"),
            (EngineKind::PhysicalModeling, "PhysicalModeling"),
        ];

        for (kind, name) in engines {
            let engine = create_engine(kind, sr, None);
            assert_eq!(engine.engine_kind(), kind, "{} engine_kind mismatch", name);
        }
    }

    #[test]
    fn test_create_engine_patch_override() {
        // TODO: Test when Patch struct is defined with engine_kind
        // For now just verify function compiles
        let _ = create_engine(EngineKind::Subtractive, 44100.0, None);
    }
}
