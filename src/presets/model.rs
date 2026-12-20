//! Preset model and serialization
//!
//! Defines the `Preset` struct that wraps a `Patch` with additional
//! metadata for the browser (tags, author, etc.) and provides JSON
//! serialization with schema versioning.

use crate::core::patch::Patch;
use crate::elements::registry::ElementRegistry;
use crate::elements::spec::ElementSpec;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Element category (re-export from elements::factory)
pub use crate::elements::factory::ElementCategory as GroupCategory;

/// Current preset schema version — increment when making breaking changes
pub const PRESET_SCHEMA_VERSION: u32 = 1;

/// Preset metadata for browser display and filtering
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PresetMetadata {
    /// Human-readable preset name
    pub name: String,
    /// Author name (optional)
    pub author: String,
    /// User-defined tags (comma-separated in UI, stored as array)
    #[serde(default)]
    pub tags: Vec<String>,
    /// Element atomic number (1–94)
    pub element_atomic_number: u8,
    /// Element symbol (e.g., "Fe", "Au")
    pub element_symbol: String,
    /// Element name (e.g., "Iron", "Gold")
    pub element_name: String,
    /// Chemical group category for filtering
    pub category: GroupCategory,
    /// Periodic table group (1–18)
    pub group: u8,
    /// Periodic table period (1–7)
    pub period: u8,
    /// Block (s, p, d, f)
    pub block: char,
    /// Whether this is a factory preset (vs user preset)
    pub is_factory: bool,
    /// File modification timestamp (for sorting)
    #[serde(default)]
    pub modified_timestamp: u64,
    /// File size in bytes
    #[serde(default)]
    pub file_size: u64,
}

impl PresetMetadata {
    /// Create metadata from a Patch and ElementSpec
    pub fn from_patch(patch: &Patch, spec: &ElementSpec, is_factory: bool) -> Self {
        let category = crate::elements::factory::get_element_category(spec.atomic_number);
        Self {
            name: patch.name.clone(),
            author: patch.author.clone(),
            tags: Vec::new(), // Tags not stored in Patch, could be extended
            element_atomic_number: spec.atomic_number,
            element_symbol: spec.symbol.to_string(),
            element_name: spec.name.to_string(),
            category,
            group: spec.group,
            period: spec.period,
            block: spec.block,
            is_factory,
            modified_timestamp: 0,
            file_size: 0,
        }
    }

    /// Create metadata for a factory preset from ElementSpec
    pub fn factory_from_spec(spec: &ElementSpec) -> Self {
        let category = crate::elements::factory::get_element_category(spec.atomic_number);
        Self {
            name: format!("{} Default", spec.name),
            author: "Periodic Instruments".to_string(),
            tags: Vec::new(),
            element_atomic_number: spec.atomic_number,
            element_symbol: spec.symbol.to_string(),
            element_name: spec.name.to_string(),
            category,
            group: spec.group,
            period: spec.period,
            block: spec.block,
            is_factory: true,
            modified_timestamp: 0,
            file_size: 0,
        }
    }

    /// Get a display string for the category
    pub fn category_display(&self) -> &'static str {
        match self.category {
            GroupCategory::AlkaliMetal => "Alkali Metals",
            GroupCategory::AlkalineEarthMetal => "Alkaline Earth Metals",
            GroupCategory::TransitionMetal => "Transition Metals",
            GroupCategory::PostTransitionMetal => "Post-Transition Metals",
            GroupCategory::Metalloid => "Metalloids",
            GroupCategory::Nonmetal => "Nonmetals",
            GroupCategory::Halogen => "Halogens",
            GroupCategory::NobleGas => "Noble Gases",
            GroupCategory::Lanthanide => "Lanthanides",
            GroupCategory::Actinide => "Actinides",
        }
    }
}

/// Complete preset including full patch data and metadata
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Preset {
    /// Schema version for migration
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    /// Full patch data (DSP parameters, MIDI learn, etc.)
    #[serde(flatten)]
    pub patch: Patch,
    /// Browser metadata (derived from patch + element spec)
    #[serde(skip)]
    pub metadata: Option<PresetMetadata>,
}

fn default_schema_version() -> u32 {
    PRESET_SCHEMA_VERSION
}

impl Preset {
    /// Create a new preset from a patch and element spec
    pub fn new(patch: Patch, spec: &ElementSpec, is_factory: bool) -> Self {
        let metadata = PresetMetadata::from_patch(&patch, spec, is_factory);
        Self {
            schema_version: PRESET_SCHEMA_VERSION,
            patch,
            metadata: Some(metadata),
        }
    }

    /// Create a preset from JSON string
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let mut preset: Preset = serde_json::from_str(json)?;
        preset.validate_and_fixup();
        Ok(preset)
    }

    /// Serialize to JSON string
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Validate and fixup after deserialization
    fn validate_and_fixup(&mut self) {
        // Clamp element atomic number
        self.patch.element_atomic_number = self.patch.element_atomic_number.clamp(1, 94);

        // Clamp macro knobs
        self.patch.macro_knobs.mass = self.patch.macro_knobs.mass.clamp(0.0, 1.0);
        self.patch.macro_knobs.reactivity = self.patch.macro_knobs.reactivity.clamp(0.0, 1.0);
        self.patch.macro_knobs.state = self.patch.macro_knobs.state.clamp(0.0, 1.0);
        self.patch.macro_knobs.radiance = self.patch.macro_knobs.radiance.clamp(0.0, 1.0);

        // Handle unknown schema versions
        if self.schema_version > PRESET_SCHEMA_VERSION {
            // Future version - log warning but continue
            #[cfg(debug_assertions)]
            eprintln!(
                "Warning: Loading preset from future schema version {} (current: {})",
                self.schema_version, PRESET_SCHEMA_VERSION
            );
        }

        // Rebuild metadata if missing
        if self.metadata.is_none() {
            if let Some(spec) = ElementRegistry::get(self.patch.element_atomic_number) {
                self.metadata = Some(PresetMetadata::from_patch(
                    &self.patch,
                    spec,
                    false, // Default to user preset
                ));
            }
        }
    }

    /// Get the element atomic number
    pub fn element_atomic_number(&self) -> u8 {
        self.patch.element_atomic_number
    }

    /// Get the preset name
    pub fn name(&self) -> &str {
        &self.patch.name
    }

    /// Get the author
    pub fn author(&self) -> &str {
        &self.patch.author
    }

    /// Check if this is a factory preset
    pub fn is_factory(&self) -> bool {
        self.metadata
            .as_ref()
            .map(|m| m.is_factory)
            .unwrap_or(false)
    }

    /// Get the patch reference
    pub fn patch(&self) -> &Patch {
        &self.patch
    }

    /// Get mutable patch reference
    pub fn patch_mut(&mut self) -> &mut Patch {
        &mut self.patch
    }

    /// Set metadata (used when loading from file)
    pub fn set_metadata(&mut self, metadata: PresetMetadata) {
        self.metadata = Some(metadata);
    }
}

/// Preset index entry for fast browser loading (metadata only, no patch data)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PresetIndexEntry {
    /// File name (without extension)
    pub file_name: String,
    /// Preset metadata
    pub metadata: PresetMetadata,
    /// Schema version of the preset file
    pub schema_version: u32,
}

/// Preset index file for lazy loading
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PresetIndex {
    /// Index version for migration
    #[serde(default = "default_index_version")]
    pub index_version: u32,
    /// All indexed presets (factory + user)
    #[serde(default)]
    pub presets: HashMap<String, PresetIndexEntry>,
}

fn default_index_version() -> u32 {
    1
}

impl PresetIndex {
    /// Create a new empty index
    pub fn new() -> Self {
        Self::default()
    }

    /// Add or update a preset entry
    pub fn upsert(&mut self, entry: PresetIndexEntry) {
        self.presets.insert(entry.file_name.clone(), entry);
    }

    /// Remove a preset entry
    pub fn remove(&mut self, file_name: &str) -> Option<PresetIndexEntry> {
        self.presets.remove(file_name)
    }

    /// Get all entries as a vector
    pub fn all_entries(&self) -> Vec<&PresetIndexEntry> {
        self.presets.values().collect()
    }

    /// Get entry by file name
    pub fn get(&self, file_name: &str) -> Option<&PresetIndexEntry> {
        self.presets.get(file_name)
    }

    /// Filter entries by search query (case-insensitive)
    /// Searches in name, element symbol, and element name only (not author or tags)
    pub fn search(&self, query: &str) -> Vec<&PresetIndexEntry> {
        if query.is_empty() {
            return self.all_entries();
        }
        let query_lower = query.to_lowercase();
        self.presets
            .values()
            .filter(|entry| {
                entry.metadata.name.to_lowercase().contains(&query_lower)
                    || entry
                        .metadata
                        .element_symbol
                        .to_lowercase()
                        .contains(&query_lower)
                    || entry
                        .metadata
                        .element_name
                        .to_lowercase()
                        .contains(&query_lower)
            })
            .collect()
    }

    /// Filter by group (1–18)
    pub fn filter_by_group(&self, group: u8) -> Vec<&PresetIndexEntry> {
        self.presets
            .values()
            .filter(|e| e.metadata.group == group)
            .collect()
    }

    /// Filter by period (1–7)
    pub fn filter_by_period(&self, period: u8) -> Vec<&PresetIndexEntry> {
        self.presets
            .values()
            .filter(|e| e.metadata.period == period)
            .collect()
    }

    /// Filter by block (s, p, d, f)
    pub fn filter_by_block(&self, block: char) -> Vec<&PresetIndexEntry> {
        self.presets
            .values()
            .filter(|e| e.metadata.block == block)
            .collect()
    }

    /// Filter by category
    pub fn filter_by_category(&self, category: GroupCategory) -> Vec<&PresetIndexEntry> {
        self.presets
            .values()
            .filter(|e| e.metadata.category == category)
            .collect()
    }

    /// Filter by factory/user
    pub fn filter_by_factory(&self, is_factory: bool) -> Vec<&PresetIndexEntry> {
        self.presets
            .values()
            .filter(|e| e.metadata.is_factory == is_factory)
            .collect()
    }

    /// Combine multiple filters (AND logic)
    pub fn filter(
        &self,
        group: Option<u8>,
        period: Option<u8>,
        block: Option<char>,
        category: Option<GroupCategory>,
        is_factory: Option<bool>,
        search_query: Option<&str>,
    ) -> Vec<&PresetIndexEntry> {
        let mut results: Vec<_> = self.presets.values().collect();

        if let Some(g) = group {
            results.retain(|e| e.metadata.group == g);
        }
        if let Some(p) = period {
            results.retain(|e| e.metadata.period == p);
        }
        if let Some(b) = block {
            results.retain(|e| e.metadata.block == b);
        }
        if let Some(c) = category {
            results.retain(|e| e.metadata.category == c);
        }
        if let Some(f) = is_factory {
            results.retain(|e| e.metadata.is_factory == f);
        }
        if let Some(q) = search_query {
            if !q.is_empty() {
                let q_lower = q.to_lowercase();
                results.retain(|e| {
                    e.metadata.name.to_lowercase().contains(&q_lower)
                        || e.metadata.element_symbol.to_lowercase().contains(&q_lower)
                        || e.metadata.element_name.to_lowercase().contains(&q_lower)
                        || e.metadata.author.to_lowercase().contains(&q_lower)
                        || e.metadata
                            .tags
                            .iter()
                            .any(|t| t.to_lowercase().contains(&q_lower))
                });
            }
        }

        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::engine::EngineKind;
    use crate::core::patch::Patch;
    use crate::elements::registry::ElementRegistry;

    #[test]
    fn test_preset_serialization_roundtrip() {
        let spec = ElementRegistry::get(26).unwrap(); // Iron
        let patch = Patch::new(spec.atomic_number, EngineKind::Subtractive);
        let preset = Preset::new(patch, spec, true);

        let json = preset.to_json().unwrap();
        let restored = Preset::from_json(&json).unwrap();

        assert_eq!(preset.schema_version, restored.schema_version);
        assert_eq!(
            preset.patch.element_atomic_number,
            restored.patch.element_atomic_number
        );
        assert_eq!(preset.patch.macro_knobs, restored.patch.macro_knobs);
        assert_eq!(preset.patch.name, restored.patch.name);
    }

    #[test]
    fn test_preset_unknown_fields_ignored() {
        // Simulate a future version with extra fields
        let json = r#"{
            "schema_version": 1,
            "preset_version": 1,
            "element_atomic_number": 26,
            "hydrogen_dual_mode": false,
            "macro_knobs": {"mass": 0.5, "reactivity": 0.5, "state": 0.5, "radiance": 0.5},
            "engine_kind": 0,
            "name": "Test",
            "author": "Test",
            "version": 1,
            "unknown_future_field": "should be ignored"
        }"#;

        let preset = Preset::from_json(json).unwrap();
        assert_eq!(preset.patch.element_atomic_number, 26);
        assert_eq!(preset.patch.name, "Test");
    }

    #[test]
    fn test_preset_invalid_element_rejected() {
        let json = r#"{
            "schema_version": 1,
            "preset_version": 1,
            "element_atomic_number": 0,
            "hydrogen_dual_mode": false,
            "macro_knobs": {"mass": 0.5, "reactivity": 0.5, "state": 0.5, "radiance": 0.5},
            "engine_kind": 0,
            "name": "Test",
            "author": "Test",
            "version": 1
        }"#;

        let preset = Preset::from_json(json).unwrap();
        // Should be clamped to valid range
        assert_eq!(preset.patch.element_atomic_number, 1);
    }

    #[test]
    fn test_preset_invalid_element_high_rejected() {
        let json = r#"{
            "schema_version": 1,
            "preset_version": 1,
            "element_atomic_number": 95,
            "hydrogen_dual_mode": false,
            "macro_knobs": {"mass": 0.5, "reactivity": 0.5, "state": 0.5, "radiance": 0.5},
            "engine_kind": 0,
            "name": "Test",
            "author": "Test",
            "version": 1
        }"#;

        let preset = Preset::from_json(json).unwrap();
        // Should be clamped to valid range
        assert_eq!(preset.patch.element_atomic_number, 94);
    }

    #[test]
    fn test_preset_macro_knobs_clamped() {
        let json = r#"{
            "schema_version": 1,
            "preset_version": 1,
            "element_atomic_number": 26,
            "hydrogen_dual_mode": false,
            "macro_knobs": {"mass": 1.5, "reactivity": -0.5, "state": 2.0, "radiance": 0.5},
            "engine_kind": 0,
            "name": "Test",
            "author": "Test",
            "version": 1
        }"#;

        let preset = Preset::from_json(json).unwrap();
        assert_eq!(preset.patch.macro_knobs.mass, 1.0);
        assert_eq!(preset.patch.macro_knobs.reactivity, 0.0);
        assert_eq!(preset.patch.macro_knobs.state, 1.0);
        assert_eq!(preset.patch.macro_knobs.radiance, 0.5);
    }

    #[test]
    fn test_preset_metadata_from_spec() {
        let spec = ElementRegistry::get(26).unwrap(); // Iron
        let metadata = PresetMetadata::factory_from_spec(spec);

        assert_eq!(metadata.element_atomic_number, 26);
        assert_eq!(metadata.element_symbol, "Fe");
        assert_eq!(metadata.element_name, "Iron");
        assert_eq!(metadata.group, 8);
        assert_eq!(metadata.period, 4);
        assert_eq!(metadata.block, 'd');
        assert!(metadata.is_factory);
        assert_eq!(metadata.name, "Iron Default");
    }

    #[test]
    fn test_preset_index_search() {
        let mut index = PresetIndex::new();
        let spec_fe = ElementRegistry::get(26).unwrap();
        let spec_au = ElementRegistry::get(79).unwrap();

        let entry_fe = PresetIndexEntry {
            file_name: "factory_026.json".to_string(),
            metadata: PresetMetadata::factory_from_spec(spec_fe),
            schema_version: 1,
        };
        let entry_au = PresetIndexEntry {
            file_name: "factory_079.json".to_string(),
            metadata: PresetMetadata::factory_from_spec(spec_au),
            schema_version: 1,
        };

        index.upsert(entry_fe);
        index.upsert(entry_au);

        // Search by name
        let results = index.search("Iron");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].metadata.element_symbol, "Fe");

        // Search by element name
        let results = index.search("Gold");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].metadata.element_symbol, "Au");

        // Search by author - should return 0 since author is not searched
        let results = index.search("Periodic Instruments");
        assert_eq!(results.len(), 0);

        // Empty search returns all
        let results = index.search("");
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_preset_index_filter() {
        let mut index = PresetIndex::new();
        let spec_fe = ElementRegistry::get(26).unwrap(); // Iron: group 8, period 4, d-block, TransitionMetal
        let spec_he = ElementRegistry::get(2).unwrap(); // Helium: group 18, period 1, s-block, NobleGas

        let entry_fe = PresetIndexEntry {
            file_name: "factory_026.json".to_string(),
            metadata: PresetMetadata::factory_from_spec(spec_fe),
            schema_version: 1,
        };
        let entry_he = PresetIndexEntry {
            file_name: "factory_002.json".to_string(),
            metadata: PresetMetadata::factory_from_spec(spec_he),
            schema_version: 1,
        };

        index.upsert(entry_fe);
        index.upsert(entry_he);

        // Filter by group
        let results = index.filter_by_group(8);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].metadata.element_symbol, "Fe");

        // Filter by period
        let results = index.filter_by_period(1);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].metadata.element_symbol, "He");

        // Filter by block
        let results = index.filter_by_block('d');
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].metadata.element_symbol, "Fe");

        // Filter by category
        let results = index.filter_by_category(GroupCategory::TransitionMetal);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].metadata.element_symbol, "Fe");

        // Combined filter
        let results = index.filter(
            Some(8),
            Some(4),
            Some('d'),
            Some(GroupCategory::TransitionMetal),
            None,
            None,
        );
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_preset_index_upsert_remove() {
        let mut index = PresetIndex::new();
        let spec = ElementRegistry::get(26).unwrap();

        let entry = PresetIndexEntry {
            file_name: "test.json".to_string(),
            metadata: PresetMetadata::factory_from_spec(spec),
            schema_version: 1,
        };

        index.upsert(entry.clone());
        assert_eq!(index.presets.len(), 1);

        // Upsert same key
        let mut entry2 = entry.clone();
        entry2.metadata.name = "Updated".to_string();
        index.upsert(entry2);
        assert_eq!(index.presets.len(), 1);
        assert_eq!(index.get("test.json").unwrap().metadata.name, "Updated");

        // Remove
        let removed = index.remove("test.json");
        assert!(removed.is_some());
        assert_eq!(index.presets.len(), 0);

        // Remove non-existent
        assert!(index.remove("nonexistent.json").is_none());
    }
}
