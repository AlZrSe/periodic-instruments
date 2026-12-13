//! Factory Preset Generator
//!
//! Generates 94 factory presets (one per element) as JSON files.
//! Run with: cargo run --bin generate_presets

use periodic_instruments::core::patch::Patch;
use periodic_instruments::core::element_config::MacroKnobs;
use periodic_instruments::core::engine::EngineKind;
use periodic_instruments::elements::{factory::create_patch, ElementRegistry};
use periodic_instruments::core::engine_factory::engine_for_category;
use periodic_instruments::elements::factory::get_element_category;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output_dir = "resources/presets/factory";
    fs::create_dir_all(output_dir)?;
    
    println!("Generating 94 factory presets...");
    
    for atomic_number in 1..=94 {
        let spec = ElementRegistry::get(atomic_number)
            .unwrap_or_else(|| ElementRegistry::get(1).unwrap());
        
        // Use default macro knobs (0.5 each) for factory presets
        let macro_knobs = MacroKnobs::DEFAULT;
        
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
        );
        
        // Customize name based on element
        let mut patch = patch;
        patch.name = format!("{} Default", spec.name);
        patch.author = "Periodic Instruments".to_string();
        patch.version = 1;
        
        // Serialize to JSON
        let json = patch.to_json()?;
        
        // Write to file
        let filename = format!("{}/factory_{:03}.json", output_dir, atomic_number);
        fs::write(&filename, json)?;
        
        if atomic_number % 10 == 0 {
            println!("  Generated {}/94...", atomic_number);
        }
    }
    
    println!("All 94 factory presets generated in {}", output_dir);
    Ok(())
}