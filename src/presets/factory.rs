//! Factory presets — 94 built-in presets generated from element defaults
//!
//! Factory presets are not loaded from disk at runtime. Instead, they are
//! generated on-demand from the ElementRegistry and ElementSpec data,
//! ensuring they always match the current element definitions.

use crate::core::engine::EngineKind;
use crate::core::engine_factory::engine_for_category;
use crate::core::patch::Patch;
use crate::elements::factory::{create_patch, get_element_category};
use crate::elements::registry::ElementRegistry;
use crate::elements::spec::ElementSpec;
use crate::presets::model::{Preset, PresetIndexEntry, PresetMetadata};

/// Get a factory preset for the given atomic number (1–94)
///
/// Generates the preset on-demand from the element's default parameters.
/// This avoids loading 94 JSON files at startup.
pub fn get_factory_preset(atomic_number: u8) -> Option<Preset> {
    let spec = ElementRegistry::get(atomic_number)?;
    let macro_knobs = crate::core::element_config::MacroKnobs::DEFAULT;

    // Create element patch from spec
    let element_patch = create_patch(spec, macro_knobs);

    // Get engine kind for this element's category
    let category = get_element_category(atomic_number);
    let engine_kind = engine_for_category(category);

    // Create patch with full state
    let patch = Patch::from_state(
        atomic_number,
        atomic_number == 1, // hydrogen dual mode
        &macro_knobs,
        engine_kind,
        &element_patch,
        Vec::new(), // No MIDI learn bindings for factory presets
    );

    // Customize name based on element
    let mut patch = patch;
    patch.name = format!("{} Default", spec.name);
    patch.author = "Periodic Instruments".to_string();
    patch.version = 1;

    Some(Preset::new(patch, spec, true))
}

/// Get all 94 factory presets
pub fn all_factory_presets() -> Vec<Preset> {
    (1..=94).filter_map(get_factory_preset).collect()
}

/// Get factory preset index entries (metadata only, for fast browser loading)
pub fn factory_preset_index_entries() -> Vec<PresetIndexEntry> {
    (1..=94)
        .filter_map(|z| {
            let spec = ElementRegistry::get(z)?;
            let metadata = PresetMetadata::factory_from_spec(spec);
            Some(PresetIndexEntry {
                file_name: format!("factory_{:03}.json", z),
                metadata,
                schema_version: 1,
            })
        })
        .collect()
}

/// Get factory preset count (always 94)
pub fn factory_preset_count() -> usize {
    94
}

/// Get the default factory preset (Hydrogen)
pub fn default_factory_preset() -> Preset {
    get_factory_preset(1).unwrap()
}

/// Build a complete preset index including all factory presets
pub fn build_factory_index() -> crate::presets::model::PresetIndex {
    let mut index = crate::presets::model::PresetIndex::new();
    for entry in factory_preset_index_entries() {
        index.upsert(entry);
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::registry::ElementRegistry;

    #[test]
    fn test_factory_preset_count() {
        assert_eq!(factory_preset_count(), 94);
    }

    #[test]
    fn test_get_factory_preset_valid() {
        let preset = get_factory_preset(1).unwrap(); // Hydrogen
        assert_eq!(preset.patch.element_atomic_number, 1);
        assert_eq!(preset.name(), "Hydrogen Default");
        assert!(preset.is_factory());

        let preset = get_factory_preset(26).unwrap(); // Iron
        assert_eq!(preset.patch.element_atomic_number, 26);
        assert_eq!(preset.name(), "Iron Default");
        assert!(preset.is_factory());

        let preset = get_factory_preset(94).unwrap(); // Plutonium
        assert_eq!(preset.patch.element_atomic_number, 94);
        assert_eq!(preset.name(), "Plutonium Default");
        assert!(preset.is_factory());
    }

    #[test]
    fn test_get_factory_preset_invalid() {
        assert!(get_factory_preset(0).is_none());
        assert!(get_factory_preset(95).is_none());
        assert!(get_factory_preset(255).is_none());
    }

    #[test]
    fn test_all_factory_presets() {
        let presets = all_factory_presets();
        assert_eq!(presets.len(), 94);

        // Check all atomic numbers 1-94 present exactly once
        let mut atomic_numbers: Vec<u8> = presets
            .iter()
            .map(|p| p.patch.element_atomic_number)
            .collect();
        atomic_numbers.sort();
        assert_eq!(atomic_numbers, (1..=94).collect::<Vec<u8>>());

        // Check all have correct names
        for preset in &presets {
            let spec = ElementRegistry::get(preset.patch.element_atomic_number).unwrap();
            assert_eq!(preset.name(), format!("{} Default", spec.name));
            assert_eq!(preset.author(), "Periodic Instruments");
            assert!(preset.is_factory());
        }
    }

    #[test]
    fn test_factory_preset_index_entries() {
        let entries = factory_preset_index_entries();
        assert_eq!(entries.len(), 94);

        // Check all have correct metadata
        for entry in &entries {
            let spec = ElementRegistry::get(entry.metadata.element_atomic_number).unwrap();
            assert_eq!(entry.metadata.element_symbol, spec.symbol);
            assert_eq!(entry.metadata.element_name, spec.name);
            assert_eq!(entry.metadata.group, spec.group);
            assert_eq!(entry.metadata.period, spec.period);
            assert_eq!(entry.metadata.block, spec.block);
            assert!(entry.metadata.is_factory);
            assert_eq!(
                entry.file_name,
                format!("factory_{:03}.json", spec.atomic_number)
            );
        }
    }

    #[test]
    fn test_build_factory_index() {
        let index = build_factory_index();
        assert_eq!(index.presets.len(), 94);

        // Verify we can look up by file name
        let entry = index.get("factory_026.json").unwrap(); // Iron
        assert_eq!(entry.metadata.element_symbol, "Fe");
        assert_eq!(entry.metadata.element_name, "Iron");
    }

    #[test]
    fn test_hydrogen_dual_mode() {
        let preset = get_factory_preset(1).unwrap();
        assert!(preset.patch.hydrogen_dual_mode);

        // No other element should have dual mode
        for z in 2..=94 {
            let preset = get_factory_preset(z).unwrap();
            assert!(
                !preset.patch.hydrogen_dual_mode,
                "Element {} has dual_mode=true",
                z
            );
        }
    }

    #[test]
    fn test_factory_preset_engine_kind() {
        // Check a few elements have correct engine kinds
        // Per engine_for_category mapping in engine_factory.rs
        let preset_h = get_factory_preset(1).unwrap(); // Hydrogen - AlkaliMetal -> Subtractive
        assert_eq!(
            preset_h.patch.get_engine_kind(),
            Some(EngineKind::Subtractive)
        );

        let preset_fe = get_factory_preset(26).unwrap(); // Iron - TransitionMetal -> Subtractive
        assert_eq!(
            preset_fe.patch.get_engine_kind(),
            Some(EngineKind::Subtractive)
        );

        // Boron (Z=5) is Metalloid -> FM
        let preset_b = get_factory_preset(5).unwrap();
        assert_eq!(preset_b.patch.get_engine_kind(), Some(EngineKind::FM));

        // Neon (Z=10) is NobleGas -> Subtractive (per engine_factory.rs)
        let preset_ne = get_factory_preset(10).unwrap();
        assert_eq!(
            preset_ne.patch.get_engine_kind(),
            Some(EngineKind::Subtractive)
        );

        // Carbon (Z=6) is Nonmetal -> Subtractive
        let preset_c = get_factory_preset(6).unwrap();
        assert_eq!(
            preset_c.patch.get_engine_kind(),
            Some(EngineKind::Subtractive)
        );

        // Uranium (Z=92) is Actinide -> Granular
        let preset_u = get_factory_preset(92).unwrap();
        assert_eq!(preset_u.patch.get_engine_kind(), Some(EngineKind::Granular));
    }
}
