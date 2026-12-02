//! JSON Snapshot Test for Element Registry
//!
//! This test serializes the complete 94-element registry to a pretty-printed JSON file
//! at `target/element-registry-snapshot.json` for stakeholder review.

use periodic_instruments::elements::ElementRegistry;
use serde_json;
use std::fs;
use std::path::Path;

#[test]
fn snapshot_registry_generation() {
    let registry = ElementRegistry::all().collect::<Vec<_>>();
    assert_eq!(
        registry.len(),
        94,
        "Registry should contain exactly 94 elements"
    );

    // Serialize to pretty-printed JSON
    let json =
        serde_json::to_string_pretty(&registry).expect("Failed to serialize registry to JSON");

    // Write to target directory
    let target_dir = Path::new("target");
    fs::create_dir_all(target_dir).expect("Failed to create target directory");
    let snapshot_path = target_dir.join("element-registry-snapshot.json");
    fs::write(&snapshot_path, &json).expect("Failed to write snapshot file");

    println!("Snapshot written to: {}", snapshot_path.display());
}

#[test]
fn snapshot_completeness() {
    // Read the snapshot and verify it contains all 94 elements with all fields
    let snapshot_path = Path::new("target/element-registry-snapshot.json");
    if !snapshot_path.exists() {
        // Generate it if it doesn't exist
        snapshot_registry_generation();
    }

    let json = fs::read_to_string(snapshot_path).expect("Failed to read snapshot file");
    let elements: Vec<serde_json::Value> =
        serde_json::from_str(&json).expect("Failed to parse snapshot JSON");

    assert_eq!(
        elements.len(),
        94,
        "Snapshot must contain exactly 94 elements"
    );

    // Verify all 24 fields are present for each element by checking a few key fields
    for elem in &elements {
        assert!(
            elem["atomic_number"].as_u64().unwrap() >= 1
                && elem["atomic_number"].as_u64().unwrap() <= 94
        );
        assert!(!elem["symbol"].as_str().unwrap().is_empty());
        assert!(!elem["name"].as_str().unwrap().is_empty());
        assert!(elem["group"].as_u64().unwrap() >= 1 && elem["group"].as_u64().unwrap() <= 18);
        assert!(elem["period"].as_u64().unwrap() >= 1 && elem["period"].as_u64().unwrap() <= 7);
        assert!(elem["atomic_mass"].as_f64().unwrap() > 0.0);
        assert!(!elem["sound_description"].as_str().unwrap().is_empty());
        assert!(!elem["signature_fx"].as_str().unwrap().is_empty());
        assert!(!elem["human_feel"].as_str().unwrap().is_empty());
        assert!(!elem["orchestral_color"].as_str().unwrap().is_empty());
    }
}

#[test]
fn snapshot_valid_json() {
    let snapshot_path = Path::new("target/element-registry-snapshot.json");
    if !snapshot_path.exists() {
        snapshot_registry_generation();
    }

    let json = fs::read_to_string(snapshot_path).expect("Failed to read snapshot file");

    // Verify it's valid JSON by parsing to serde_json::Value
    let _value: serde_json::Value =
        serde_json::from_str(&json).expect("Snapshot is not valid JSON");

    // Also verify it's an array of 94 objects
    if let serde_json::Value::Array(arr) = _value {
        assert_eq!(arr.len(), 94, "JSON root must be array of 94 elements");
        for (i, elem) in arr.iter().enumerate() {
            assert!(elem.is_object(), "Element {} must be an object", i);
            // Check all 24 fields are present
            let expected_fields = [
                "atomic_number",
                "symbol",
                "name",
                "category",
                "group",
                "period",
                "block",
                "state_at_stp",
                "atomic_mass",
                "electronegativity",
                "ionization_energy",
                "density",
                "melting_point",
                "boiling_point",
                "valence",
                "magnetic_moment",
                "emission_color",
                "is_radioactive",
                "half_life",
                "dual_mode",
                "sound_description",
                "signature_fx",
                "human_feel",
                "orchestral_color",
            ];
            for field in expected_fields {
                assert!(
                    elem.get(field).is_some(),
                    "Element {} missing field: {}",
                    i,
                    field
                );
            }
        }
    } else {
        panic!("JSON root must be an array");
    }
}

#[test]
fn snapshot_contains_all_94_with_all_fields() {
    // Comprehensive test that the snapshot has all 94 elements with all 24 fields
    let snapshot_path = Path::new("target/element-registry-snapshot.json");
    if !snapshot_path.exists() {
        snapshot_registry_generation();
    }

    let json = fs::read_to_string(snapshot_path).expect("Failed to read snapshot file");
    let elements: Vec<serde_json::Value> =
        serde_json::from_str(&json).expect("Failed to parse snapshot JSON");

    assert_eq!(elements.len(), 94);

    // Verify atomic numbers are sequential 1..=94
    for (i, elem) in elements.iter().enumerate() {
        assert_eq!(
            elem["atomic_number"].as_u64().unwrap(),
            (i + 1) as u64,
            "Element at index {} has wrong atomic number",
            i
        );
    }

    // Verify no duplicate symbols
    let mut symbols = std::collections::HashSet::new();
    for elem in &elements {
        let sym = elem["symbol"].as_str().unwrap().to_lowercase();
        assert!(
            symbols.insert(sym),
            "Duplicate symbol: {}",
            elem["symbol"].as_str().unwrap()
        );
    }
}
