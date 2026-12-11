//! Element specification types and data structures
//!
//! This module contains the core type definitions for element properties
//! as defined in `docs/elements.md`.

use serde::{Deserialize, Serialize};

pub use crate::elements::category::ElementCategory;
pub use crate::elements::magnetism::{EmissionColor, MagnetismType};
pub use crate::elements::state::PhysicalState;

/// Complete element specification containing all properties from `docs/elements.md`
///
/// All string fields are `&'static str` for zero-allocation compile-time constants.
/// This struct is NOT `Copy` due to the reference fields, but it is `Clone`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ElementSpec {
    /// Atomic number (1–94, H=1 … Pu=94)
    pub atomic_number: u8,
    /// Chemical symbol (e.g., "H", "He", "Pu") — max 3 chars
    pub symbol: &'static str,
    /// Full element name (e.g., "Hydrogen", "Helium", "Plutonium")
    pub name: &'static str,
    /// Periodic table block category (s/p/d/f)
    pub category: crate::elements::category::ElementCategory,
    /// IUPAC group number (1–18)
    pub group: u8,
    /// Period number (1–7)
    pub period: u8,
    /// Block character ('s', 'p', 'd', 'f') — redundant with category, kept for clarity
    pub block: char,
    /// Physical state at STP
    pub state_at_stp: crate::elements::state::PhysicalState,
    /// Standard atomic weight (e.g., 1.008 for H)
    pub atomic_mass: f32,
    /// Pauling electronegativity (0.0 for nobles/synthetics where undefined)
    pub electronegativity: f32,
    /// First ionization energy in eV (e.g., 13.598 for H)
    pub ionization_energy: f32,
    /// Density at STP: g/cm³ for solids/liquids, g/L for gases (CRC convention)
    pub density: f32,
    /// Melting point in Kelvin (0.0 if sublimes or synthetic)
    pub melting_point: f32,
    /// Boiling point in Kelvin (0.0 if sublimes or synthetic)
    pub boiling_point: f32,
    /// Common valence / max oxidation state (e.g., 1 for H)
    pub valence: u8,
    /// Magnetic moment in Bohr magnetons (0.0 for non-magnetic)
    pub magnetic_moment: f32,
    /// Characteristic emission color for Radiance macro mapping
    pub emission_color: crate::elements::magnetism::EmissionColor,
    /// True for all elements with no stable isotopes
    pub is_radioactive: bool,
    /// Half-life in seconds; f64::NAN for stable elements
    pub half_life: f64,
    /// True ONLY for Hydrogen (Z=1) — dual alkali/halogen mode
    pub dual_mode: bool,
    /// Base timbre / synthesis character from docs/elements.md "Sound" column
    pub sound_description: &'static str,
    /// Default effects chain from docs/elements.md "Signature FX" column
    pub signature_fx: &'static str,
    /// Human feel / production use from docs/elements.md "Human feel" column
    pub human_feel: &'static str,
    /// Orchestral color from docs/elements.md "Orchestral color" column
    pub orchestral_color: &'static str,
}

impl ElementSpec {
    /// Validate a single element spec for internal consistency
    pub fn validate(&self) -> Result<(), &'static str> {
        // Atomic number must be 1–94
        if self.atomic_number == 0 || self.atomic_number > 94 {
            return Err("atomic_number out of range (1–94)");
        }

        // Symbol must be non-empty and <= 3 chars
        if self.symbol.is_empty() || self.symbol.len() > 3 {
            return Err("symbol empty or too long");
        }

        // Name must be non-empty
        if self.name.is_empty() {
            return Err("name empty");
        }

        // Block char must match category
        if self.block != self.category.block_char() {
            return Err("block char does not match category");
        }

        // Group must be 1–18
        if self.group == 0 || self.group > 18 {
            return Err("group out of range (1–18)");
        }

        // Period must be 1–7
        if self.period == 0 || self.period > 7 {
            return Err("period out of range (1–7)");
        }

        // Atomic mass must be > 0
        if self.atomic_mass <= 0.0 {
            return Err("atomic_mass must be > 0");
        }

        // Electronegativity must be >= 0
        if self.electronegativity < 0.0 {
            return Err("electronegativity must be >= 0");
        }

        // Ionization energy must be > 0
        if self.ionization_energy <= 0.0 {
            return Err("ionization_energy must be > 0");
        }

        // Density must be >= 0
        if self.density < 0.0 {
            return Err("density must be >= 0");
        }

        // Melting point must be >= 0
        if self.melting_point < 0.0 {
            return Err("melting_point must be >= 0");
        }

        // Boiling point must be >= 0
        if self.boiling_point < 0.0 {
            return Err("boiling_point must be >= 0");
        }

        // Magnetic moment must be >= 0
        if self.magnetic_moment < 0.0 {
            return Err("magnetic_moment must be >= 0");
        }

        // String fields must be non-empty
        if self.sound_description.is_empty() {
            return Err("sound_description empty");
        }
        if self.signature_fx.is_empty() {
            return Err("signature_fx empty");
        }
        if self.human_feel.is_empty() {
            return Err("human_feel empty");
        }
        if self.orchestral_color.is_empty() {
            return Err("orchestral_color empty");
        }

        // dual_mode only for Hydrogen (Z=1)
        if self.dual_mode && self.atomic_number != 1 {
            return Err("dual_mode true only for Hydrogen (Z=1)");
        }
        if self.atomic_number == 1 && !self.dual_mode {
            return Err("Hydrogen (Z=1) must have dual_mode = true");
        }

        // Radioactive consistency: if radioactive, half_life should not be NaN
        if self.is_radioactive && self.half_life.is_nan() {
            return Err("radioactive element has NaN half_life");
        }
        if !self.is_radioactive && !self.half_life.is_nan() {
            return Err("non-radioactive element has half_life");
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::{
        category::ElementCategory, magnetism::EmissionColor, state::PhysicalState,
    };

    #[test]
    fn test_element_spec_validate() {
        let spec = ElementSpec {
            atomic_number: 1,
            symbol: "H",
            name: "Hydrogen",
            category: ElementCategory::SBlock,
            group: 1,
            period: 1,
            block: 's',
            state_at_stp: PhysicalState::Gas,
            atomic_mass: 1.008,
            electronegativity: 2.20,
            ionization_energy: 13.598,
            density: 0.0899,
            melting_point: 13.99,
            boiling_point: 20.27,
            valence: 1,
            magnetic_moment: 0.0,
            emission_color: EmissionColor::Violet,
            is_radioactive: false,
            half_life: f64::NAN,
            dual_mode: true,
            sound_description: "Airy high sine pad",
            signature_fx: "Shimmer reverb, high-pass",
            human_feel: "Ethereal top-end layers",
            orchestral_color: "Piccolo harmonics",
        };
        assert!(spec.validate().is_ok());
    }

    #[test]
    fn test_element_spec_validate_dual_mode_only_hydrogen() {
        let mut spec = ElementSpec {
            atomic_number: 6,
            symbol: "C",
            name: "Carbon",
            category: ElementCategory::PBlock,
            group: 14,
            period: 2,
            block: 'p',
            state_at_stp: PhysicalState::Solid,
            atomic_mass: 12.011,
            electronegativity: 2.55,
            ionization_energy: 11.260,
            density: 2.267,
            melting_point: 3915.0,
            boiling_point: 4098.0,
            valence: 4,
            magnetic_moment: 0.0,
            emission_color: EmissionColor::None,
            is_radioactive: false,
            half_life: f64::NAN,
            dual_mode: true, // Invalid for non-Hydrogen
            sound_description: "Test",
            signature_fx: "Test",
            human_feel: "Test",
            orchestral_color: "Test",
        };
        assert!(spec.validate().is_err());

        spec.dual_mode = false;
        assert!(spec.validate().is_ok());
    }
}
