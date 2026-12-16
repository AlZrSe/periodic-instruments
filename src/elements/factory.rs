//! Element Factory — per-element definitions and category mapping
//!
//! Provides 10 chemical group categories (per docs/elements.md) mapped to synthesis engine kinds.

use super::category::ElementCategory as BlockCategory;
use crate::core::engine::EngineKind;
use serde::{Deserialize, Serialize};

/// Element synthesis type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementSynthesisType {
    /// Subtractive synthesis (most elements)
    Subtractive,
    /// FM synthesis
    FM,
    /// Wavetable synthesis
    Wavetable,
    /// Granular synthesis
    Granular,
    /// Physical modeling
    PhysicalModeling,
    /// Hybrid (multiple engines)
    Hybrid,
}

/// Element definition containing synthesis parameters
#[derive(Debug, Clone)]
pub struct ElementDefinition {
    pub atomic_number: u8,
    pub symbol: &'static str,
    pub name: &'static str,
    pub synthesis_type: ElementSynthesisType,
    pub category: ElementCategory,
}

/// Periodic table category (10 chemical groups per docs/elements.md)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ElementCategory {
    AlkaliMetal,
    AlkalineEarthMetal,
    TransitionMetal,
    PostTransitionMetal,
    Metalloid,
    Nonmetal,
    Halogen,
    NobleGas,
    Lanthanide,
    Actinide,
}

/// Atomic number range for elements (H=1 through Pu=94)
pub const MIN_ATOMIC_NUMBER: u8 = 1;
pub const MAX_ATOMIC_NUMBER: u8 = 94;
pub const DEFAULT_ATOMIC_NUMBER: u8 = 1; // Hydrogen

/// Get element definition by atomic number
pub fn get_element(atomic_number: u8) -> Option<&'static ElementDefinition> {
    if (MIN_ATOMIC_NUMBER..=MAX_ATOMIC_NUMBER).contains(&atomic_number) {
        Some(&HYDROGEN)
    } else {
        None
    }
}

/// Get element category by atomic number
/// Maps each element to its periodic table group/category per docs/elements.md
pub fn get_element_category(atomic_number: u8) -> ElementCategory {
    match atomic_number {
        // Group 1: Alkali Metals (H, Li, Na, K, Rb, Cs, Fr)
        1 | 3 | 11 | 19 | 37 | 55 | 87 => ElementCategory::AlkaliMetal,
        // Group 2: Alkaline Earth Metals (Be, Mg, Ca, Sr, Ba, Ra)
        4 | 12 | 20 | 38 | 56 | 88 => ElementCategory::AlkalineEarthMetal,
        // Groups 3-12: Transition Metals
        // Sc, Ti, V, Cr, Mn, Fe, Co, Ni, Cu, Zn
        // Y, Zr, Nb, Mo, Tc, Ru, Rh, Pd, Ag, Cd
        // La-Lu (Lanthanides handled separately), Hf, Ta, W, Re, Os, Ir, Pt, Au, Hg
        // Ac-Lr (Actinides handled separately), Rf, Db, Sg, Bh, Hs, Mt, Ds, Rg, Cn, Nh, Fl, Mc, Lv, Ts, Og
        // For MVP: map known transition metals
        21..=30 => ElementCategory::TransitionMetal, // Sc-Zn
        39..=48 => ElementCategory::TransitionMetal, // Y-Cd
        72..=80 => ElementCategory::TransitionMetal, // Hf-Hg
        104..=112 => ElementCategory::TransitionMetal, // Rf-Cn (not in 1-94)
        // Metalloids (B, Si, Ge, As, Sb, Te, Po) - check before PostTransitionMetal due to overlap (Sb=51, Po=84)
        5 | 14 | 32 | 33 | 51 | 52 | 84 => ElementCategory::Metalloid,
        // Post-transition metals (Al, Ga, In, Tl, Sn, Pb, Bi, Po, Nh, Fl, Mc, Lv)
        13 | 31 | 49 | 50 | 51 | 81 | 82 | 83 | 84 => ElementCategory::PostTransitionMetal,
        // Nonmetals (C, N, O, P, S, Se)
        6 | 7 | 8 | 15 | 16 | 34 => ElementCategory::Nonmetal,
        // Halogens (F, Cl, Br, I, At)
        9 | 17 | 35 | 53 | 85 => ElementCategory::Halogen,
        // Noble Gases (He, Ne, Ar, Kr, Xe, Rn)
        2 | 10 | 18 | 36 | 54 | 86 => ElementCategory::NobleGas,
        // Lanthanides (Ce-Lu, La=57)
        57..=71 => ElementCategory::Lanthanide,
        // Actinides (Ac-Lr, Th=90, Pa=91, U=92, Np=93, Pu=94)
        89..=94 => ElementCategory::Actinide,
        // Default fallback
        _ => ElementCategory::Nonmetal,
    }
}

/// Hydrogen (element 1) — placeholder definition
static HYDROGEN: ElementDefinition = ElementDefinition {
    atomic_number: 1,
    symbol: "H",
    name: "Hydrogen",
    synthesis_type: ElementSynthesisType::Subtractive,
    category: ElementCategory::Nonmetal,
};

/// Convert from upstream block category to chemical group category
pub fn block_category_to_group_category(block: BlockCategory) -> ElementCategory {
    match block {
        BlockCategory::SBlock => ElementCategory::AlkaliMetal, // Simplified: s-block includes alkali + alkaline earth
        BlockCategory::PBlock => ElementCategory::Nonmetal,    // Simplified
        BlockCategory::DBlock => ElementCategory::TransitionMetal,
        BlockCategory::FBlock => ElementCategory::Lanthanide, // Simplified
    }
}

/// Element Patch Factory — creates ElementPatch from ElementSpec + MacroKnobs
pub mod patch_factory {
    use super::super::mapping::{
        default_macro_mod_ranges, ElementPatch, MacroKnobs, MacroModRanges,
    };
    use super::super::spec::ElementSpec;
    use crate::core::oscillator::Waveform;

    /// Default base cutoff frequencies per category (Hz)
    fn base_cutoff_for_category(category: &super::ElementCategory) -> f32 {
        match category {
            super::ElementCategory::AlkaliMetal => 6000.0,
            super::ElementCategory::AlkalineEarthMetal => 4000.0,
            super::ElementCategory::TransitionMetal => 3000.0,
            super::ElementCategory::PostTransitionMetal => 3500.0,
            super::ElementCategory::Metalloid => 5000.0,
            super::ElementCategory::Nonmetal => 4500.0,
            super::ElementCategory::Halogen => 7000.0,
            super::ElementCategory::NobleGas => 5000.0,
            super::ElementCategory::Lanthanide => 2500.0,
            super::ElementCategory::Actinide => 1500.0,
        }
    }

    /// Default base resonance per category
    fn base_resonance_for_category(category: &super::ElementCategory) -> f32 {
        match category {
            super::ElementCategory::AlkaliMetal => 0.7,
            super::ElementCategory::AlkalineEarthMetal => 0.8,
            super::ElementCategory::TransitionMetal => 1.2,
            super::ElementCategory::PostTransitionMetal => 1.0,
            super::ElementCategory::Metalloid => 1.5,
            super::ElementCategory::Nonmetal => 0.9,
            super::ElementCategory::Halogen => 1.0,
            super::ElementCategory::NobleGas => 0.8,
            super::ElementCategory::Lanthanide => 1.3,
            super::ElementCategory::Actinide => 1.5,
        }
    }

    /// Default envelope times per category
    fn envelope_for_category(category: &super::ElementCategory) -> (f32, f32, f32, f32) {
        // (attack, decay, sustain, release)
        match category {
            super::ElementCategory::AlkaliMetal => (0.001, 0.3, 0.1, 0.5),
            super::ElementCategory::AlkalineEarthMetal => (0.001, 0.1, 0.0, 0.2),
            super::ElementCategory::TransitionMetal => (0.01, 0.5, 0.3, 1.0),
            super::ElementCategory::PostTransitionMetal => (0.01, 0.4, 0.2, 0.8),
            super::ElementCategory::Metalloid => (0.005, 0.6, 0.4, 1.5),
            super::ElementCategory::Nonmetal => (0.01, 0.8, 0.5, 2.0),
            super::ElementCategory::Halogen => (0.001, 0.2, 0.05, 0.3),
            super::ElementCategory::NobleGas => (0.1, 2.0, 0.7, 3.0),
            super::ElementCategory::Lanthanide => (0.05, 1.5, 0.6, 2.5),
            super::ElementCategory::Actinide => (0.1, 3.0, 0.4, 5.0),
        }
    }

    /// Default waveform per category
    fn waveform_for_category(category: &super::ElementCategory) -> Waveform {
        match category {
            super::ElementCategory::AlkaliMetal => Waveform::Sine,
            super::ElementCategory::AlkalineEarthMetal => Waveform::Sine,
            super::ElementCategory::TransitionMetal => Waveform::Saw,
            super::ElementCategory::PostTransitionMetal => Waveform::Saw,
            super::ElementCategory::Metalloid => Waveform::Square,
            super::ElementCategory::Nonmetal => Waveform::Saw,
            super::ElementCategory::Halogen => Waveform::Square,
            super::ElementCategory::NobleGas => Waveform::Sine,
            super::ElementCategory::Lanthanide => Waveform::Sine,
            super::ElementCategory::Actinide => Waveform::Saw,
        }
    }

    /// Create an ElementPatch from ElementSpec and MacroKnobs
    pub fn create_patch(spec: &ElementSpec, macros: MacroKnobs) -> ElementPatch {
        let category = super::get_element_category(spec.atomic_number);

        // Map all properties
        let mass_map = super::super::mapping::map_atomic_mass(spec.atomic_mass);
        let en_map = super::super::mapping::map_electronegativity(spec.electronegativity);
        let react_map = super::super::mapping::map_reactivity(
            // Derive reactivity from category and properties
            derive_reactivity(&category, spec.electronegativity, spec.is_radioactive),
        );
        let radio_map =
            super::super::mapping::map_radioactivity(if spec.is_radioactive { 1.0 } else { 0.0 });
        let mag_map = super::super::mapping::map_magnetism(
            // Derive magnetism from magnetic_moment
            derive_magnetism(spec.magnetic_moment),
        );
        let color_map = super::super::mapping::map_emission_color(spec.emission_color);
        let valence_map = super::super::mapping::map_valence(spec.valence);

        // Base parameters from category
        let base_cutoff = base_cutoff_for_category(&category);
        let base_resonance = base_resonance_for_category(&category);
        let (base_attack, base_decay, base_sustain, base_release) =
            envelope_for_category(&category);
        let waveform = waveform_for_category(&category);

        // Apply property mappings to base parameters
        let oscillator = super::super::mapping::OscillatorPatch {
            waveform,
            pitch_offset_semitones: mass_map.pitch_offset_semitones,
            harmonic_count: valence_map.harmonic_count,
            layer_count: valence_map.layer_count,
            sub_gain: mass_map.sub_gain,
        };

        let filter = super::super::mapping::FilterPatch {
            base_cutoff: base_cutoff * (0.5 + en_map.filter_brightness),
            base_resonance: base_resonance * mag_map.resonance_boost,
            formant_shift_hz: color_map.formant_shift_hz,
            spectral_tilt: color_map.spectral_tilt,
            brightness: en_map.filter_brightness,
        };

        let envelope = super::super::mapping::EnvelopePatch {
            base_attack: base_attack / en_map.attack_speed / react_map.env_speed_mult,
            base_decay: base_decay * mass_map.decay_mult,
            base_sustain,
            base_release: base_release * mass_map.decay_mult,
            speed_mult: react_map.env_speed_mult,
            decay_release_mult: mass_map.decay_mult,
        };

        let fx_chain = super::super::mapping::FxChainPatch {
            chain_type: spec.signature_fx.to_string(),
            granular_amount: radio_map.granular_amount,
            lfo_rate_hz: radio_map.lfo_rate_hz,
            pitch_instability_cents: radio_map.pitch_instability_cents,
            resonance_boost: mag_map.resonance_boost,
            glide_time_ms: mag_map.glide_time_ms,
            harmonic_pull: mag_map.harmonic_pull,
        };

        ElementPatch {
            oscillator,
            filter,
            envelope,
            fx_chain,
            macro_mod: default_macro_mod_ranges(),
        }
    }

    /// Derive reactivity value (0.0–1.0) from category and properties
    fn derive_reactivity(
        category: &super::ElementCategory,
        electronegativity: f32,
        is_radioactive: bool,
    ) -> f32 {
        let base = match category {
            super::ElementCategory::AlkaliMetal => 0.8,
            super::ElementCategory::AlkalineEarthMetal => 0.3,
            super::ElementCategory::TransitionMetal => 0.5,
            super::ElementCategory::PostTransitionMetal => 0.4,
            super::ElementCategory::Metalloid => 0.6,
            super::ElementCategory::Nonmetal => 0.5,
            super::ElementCategory::Halogen => 0.9,
            super::ElementCategory::NobleGas => 0.1,
            super::ElementCategory::Lanthanide => 0.4,
            super::ElementCategory::Actinide => 0.7,
        };

        // Higher electronegativity = more reactive
        let en_factor = (electronegativity / 4.0).clamp(0.0, 1.0) * 0.3;

        // Radioactive elements are more "reactive" in our metaphor
        let radio_factor = if is_radioactive { 0.2 } else { 0.0 };

        (base + en_factor + radio_factor).clamp(0.0, 1.0)
    }

    /// Derive magnetism type from magnetic moment
    fn derive_magnetism(magnetic_moment: f32) -> super::super::magnetism::MagnetismType {
        if magnetic_moment <= 0.01 {
            super::super::magnetism::MagnetismType::None
        } else if magnetic_moment >= 5.0 {
            super::super::magnetism::MagnetismType::Ferromagnetic
        } else if magnetic_moment >= 1.0 {
            super::super::magnetism::MagnetismType::Paramagnetic
        } else {
            super::super::magnetism::MagnetismType::Antiferromagnetic
        }
    }
}

/// Re-export patch factory for convenience
pub use patch_factory::create_patch;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_element_category_all() {
        // Group 1: Alkali Metals
        assert_eq!(get_element_category(1), ElementCategory::AlkaliMetal); // H
        assert_eq!(get_element_category(3), ElementCategory::AlkaliMetal); // Li
        assert_eq!(get_element_category(11), ElementCategory::AlkaliMetal); // Na
        assert_eq!(get_element_category(19), ElementCategory::AlkaliMetal); // K
        assert_eq!(get_element_category(37), ElementCategory::AlkaliMetal); // Rb
        assert_eq!(get_element_category(55), ElementCategory::AlkaliMetal); // Cs
        assert_eq!(get_element_category(87), ElementCategory::AlkaliMetal); // Fr

        // Group 2: Alkaline Earth Metals
        assert_eq!(get_element_category(4), ElementCategory::AlkalineEarthMetal); // Be
        assert_eq!(
            get_element_category(12),
            ElementCategory::AlkalineEarthMetal
        ); // Mg
        assert_eq!(
            get_element_category(20),
            ElementCategory::AlkalineEarthMetal
        ); // Ca
        assert_eq!(
            get_element_category(38),
            ElementCategory::AlkalineEarthMetal
        ); // Sr
        assert_eq!(
            get_element_category(56),
            ElementCategory::AlkalineEarthMetal
        ); // Ba
        assert_eq!(
            get_element_category(88),
            ElementCategory::AlkalineEarthMetal
        ); // Ra

        // Transition Metals
        assert_eq!(get_element_category(21), ElementCategory::TransitionMetal); // Sc
        assert_eq!(get_element_category(30), ElementCategory::TransitionMetal); // Zn
        assert_eq!(get_element_category(39), ElementCategory::TransitionMetal); // Y
        assert_eq!(get_element_category(48), ElementCategory::TransitionMetal); // Cd
        assert_eq!(get_element_category(72), ElementCategory::TransitionMetal); // Hf
        assert_eq!(get_element_category(80), ElementCategory::TransitionMetal); // Hg

        // Post-transition metals (excluding metalloids Sb=51, Po=84)
        assert_eq!(
            get_element_category(13),
            ElementCategory::PostTransitionMetal
        ); // Al
        assert_eq!(
            get_element_category(31),
            ElementCategory::PostTransitionMetal
        ); // Ga
        assert_eq!(
            get_element_category(49),
            ElementCategory::PostTransitionMetal
        ); // In
        assert_eq!(
            get_element_category(50),
            ElementCategory::PostTransitionMetal
        ); // Sn
        assert_eq!(
            get_element_category(81),
            ElementCategory::PostTransitionMetal
        ); // Tl
        assert_eq!(
            get_element_category(82),
            ElementCategory::PostTransitionMetal
        ); // Pb
        assert_eq!(
            get_element_category(83),
            ElementCategory::PostTransitionMetal
        ); // Bi

        // Metalloids
        assert_eq!(get_element_category(5), ElementCategory::Metalloid); // B
        assert_eq!(get_element_category(14), ElementCategory::Metalloid); // Si
        assert_eq!(get_element_category(32), ElementCategory::Metalloid); // Ge
        assert_eq!(get_element_category(33), ElementCategory::Metalloid); // As
        assert_eq!(get_element_category(51), ElementCategory::Metalloid); // Sb
        assert_eq!(get_element_category(52), ElementCategory::Metalloid); // Te
        assert_eq!(get_element_category(84), ElementCategory::Metalloid); // Po

        // Nonmetals
        assert_eq!(get_element_category(6), ElementCategory::Nonmetal); // C
        assert_eq!(get_element_category(7), ElementCategory::Nonmetal); // N
        assert_eq!(get_element_category(8), ElementCategory::Nonmetal); // O
        assert_eq!(get_element_category(15), ElementCategory::Nonmetal); // P
        assert_eq!(get_element_category(16), ElementCategory::Nonmetal); // S
        assert_eq!(get_element_category(34), ElementCategory::Nonmetal); // Se

        // Halogens
        assert_eq!(get_element_category(9), ElementCategory::Halogen); // F
        assert_eq!(get_element_category(17), ElementCategory::Halogen); // Cl
        assert_eq!(get_element_category(35), ElementCategory::Halogen); // Br
        assert_eq!(get_element_category(53), ElementCategory::Halogen); // I
        assert_eq!(get_element_category(85), ElementCategory::Halogen); // At

        // Noble Gases
        assert_eq!(get_element_category(2), ElementCategory::NobleGas); // He
        assert_eq!(get_element_category(10), ElementCategory::NobleGas); // Ne
        assert_eq!(get_element_category(18), ElementCategory::NobleGas); // Ar
        assert_eq!(get_element_category(36), ElementCategory::NobleGas); // Kr
        assert_eq!(get_element_category(54), ElementCategory::NobleGas); // Xe
        assert_eq!(get_element_category(86), ElementCategory::NobleGas); // Rn

        // Lanthanides
        assert_eq!(get_element_category(57), ElementCategory::Lanthanide); // La
        assert_eq!(get_element_category(71), ElementCategory::Lanthanide); // Lu

        // Actinides
        assert_eq!(get_element_category(89), ElementCategory::Actinide); // Ac
        assert_eq!(get_element_category(94), ElementCategory::Actinide); // Pu
    }
}
