//! Magnetic behavior types for elements

use serde::{Deserialize, Serialize};

/// Characteristic emission-line color for spectral glow mapping (Radiance macro)
///
/// Maps to DSP formant/spectral shift per Metaphor→DSP table:
/// - Red → low-mid warmth
/// - Green → upper-mid peak
/// - Blue → high airy
/// - Pink → soft formant
/// - Yellow/Orange → bright presence
/// - White → broadband
/// - Violet → high spectral tilt
/// - Gold/Silver → metallic sheen
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EmissionColor {
    /// No characteristic glow (most metals)
    None,
    /// Red glow (e.g., Eu, He)
    Red,
    /// Green glow (e.g., Tb, B)
    Green,
    /// Blue glow (e.g., Tm, Hg)
    Blue,
    /// Pink glow (e.g., Er)
    Pink,
    /// Yellow glow (e.g., Na)
    Yellow,
    /// White glow (e.g., Mg, Al)
    White,
    /// Violet glow (e.g., I, Cs)
    Violet,
    /// Orange glow (e.g., Ca, Sr)
    Orange,
    /// Crimson glow (e.g., Rb, Li)
    Crimson,
    /// Gold glow (e.g., Au)
    Gold,
    /// Silver glow (e.g., Ag)
    Silver,
    /// Custom color for rare cases not covered above
    Custom(&'static str),
}

/// Magnetic behavior type
///
/// Used for resonance and pitch glide mapping (magnetism metaphor → DSP)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MagnetismType {
    /// Non-magnetic
    None,
    /// Diamagnetic (repelled by magnetic fields)
    Diamagnetic,
    /// Paramagnetic (weakly attracted)
    Paramagnetic,
    /// Ferromagnetic (strongly magnetic, retains magnetization)
    Ferromagnetic,
    /// Antiferromagnetic (magnetic moments align antiparallel)
    Antiferromagnetic,
}

impl MagnetismType {
    /// Determine magnetism type from atomic number (1–94)
    ///
    /// This is a const fn for compile-time evaluation.
    pub const fn from_atomic_number(z: u8) -> Self {
        match z {
            // Ferromagnetic elements at room temperature
            26 => MagnetismType::Ferromagnetic, // Fe
            27 => MagnetismType::Ferromagnetic, // Co
            28 => MagnetismType::Ferromagnetic, // Ni
            44 => MagnetismType::Ferromagnetic, // Ru (some sources say paramagnetic, but has magnetic ordering)
            45 => MagnetismType::Ferromagnetic, // Rh
            46 => MagnetismType::Ferromagnetic, // Pd
            77 => MagnetismType::Ferromagnetic, // Ir
            78 => MagnetismType::Ferromagnetic, // Pt

            // Gadolinium is ferromagnetic below room temp (Curie ~293 K), paramagnetic at STP
            // We'll mark it as Paramagnetic for STP
            64 => MagnetismType::Paramagnetic, // Gd

            // Strongly paramagnetic (lanthanides/actinides with unpaired f-electrons)
            57 => MagnetismType::Paramagnetic, // La
            58 => MagnetismType::Paramagnetic, // Ce
            59 => MagnetismType::Paramagnetic, // Pr
            60 => MagnetismType::Paramagnetic, // Nd
            61 => MagnetismType::Paramagnetic, // Pm
            62 => MagnetismType::Paramagnetic, // Sm
            63 => MagnetismType::Paramagnetic, // Eu
            65 => MagnetismType::Paramagnetic, // Tb
            66 => MagnetismType::Paramagnetic, // Dy
            67 => MagnetismType::Paramagnetic, // Ho
            68 => MagnetismType::Paramagnetic, // Er
            69 => MagnetismType::Paramagnetic, // Tm
            70 => MagnetismType::Paramagnetic, // Yb
            71 => MagnetismType::Paramagnetic, // Lu
            89 => MagnetismType::Paramagnetic, // Ac
            90 => MagnetismType::Paramagnetic, // Th
            91 => MagnetismType::Paramagnetic, // Pa
            92 => MagnetismType::Paramagnetic, // U
            93 => MagnetismType::Paramagnetic, // Np
            94 => MagnetismType::Paramagnetic, // Pu

            // Paramagnetic transition metals
            21 => MagnetismType::Paramagnetic, // Sc
            22 => MagnetismType::Paramagnetic, // Ti
            23 => MagnetismType::Paramagnetic, // V
            24 => MagnetismType::Paramagnetic, // Cr
            25 => MagnetismType::Paramagnetic, // Mn
            39 => MagnetismType::Paramagnetic, // Y
            40 => MagnetismType::Paramagnetic, // Zr
            41 => MagnetismType::Paramagnetic, // Nb
            42 => MagnetismType::Paramagnetic, // Mo
            43 => MagnetismType::Paramagnetic, // Tc
            72 => MagnetismType::Paramagnetic, // Hf
            73 => MagnetismType::Paramagnetic, // Ta
            74 => MagnetismType::Paramagnetic, // W
            75 => MagnetismType::Paramagnetic, // Re
            76 => MagnetismType::Paramagnetic, // Os

            // Diamagnetic (most other metals, noble gases)
            // For simplicity, default to Diamagnetic for non-magnetic elements
            _ => MagnetismType::Diamagnetic,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_magnetism_type_variants() {
        let _ = MagnetismType::None;
        let _ = MagnetismType::Diamagnetic;
        let _ = MagnetismType::Paramagnetic;
        let _ = MagnetismType::Ferromagnetic;
        let _ = MagnetismType::Antiferromagnetic;
    }

    #[test]
    fn test_emission_color_variants() {
        let _ = EmissionColor::None;
        let _ = EmissionColor::Red;
        let _ = EmissionColor::Green;
        let _ = EmissionColor::Blue;
        let _ = EmissionColor::Pink;
        let _ = EmissionColor::Yellow;
        let _ = EmissionColor::White;
        let _ = EmissionColor::Violet;
        let _ = EmissionColor::Orange;
        let _ = EmissionColor::Crimson;
        let _ = EmissionColor::Gold;
        let _ = EmissionColor::Silver;
        let _ = EmissionColor::Custom("Test");
    }

    #[test]
    fn test_ferromagnetic_elements() {
        // Fe, Co, Ni are ferromagnetic at room temperature
        assert_eq!(
            MagnetismType::from_atomic_number(26),
            MagnetismType::Ferromagnetic
        );
        assert_eq!(
            MagnetismType::from_atomic_number(27),
            MagnetismType::Ferromagnetic
        );
        assert_eq!(
            MagnetismType::from_atomic_number(28),
            MagnetismType::Ferromagnetic
        );
    }

    #[test]
    fn test_paramagnetic_lanthanides() {
        // Lanthanides with unpaired f-electrons
        assert_eq!(
            MagnetismType::from_atomic_number(58),
            MagnetismType::Paramagnetic
        ); // Ce
        assert_eq!(
            MagnetismType::from_atomic_number(59),
            MagnetismType::Paramagnetic
        ); // Pr
        assert_eq!(
            MagnetismType::from_atomic_number(60),
            MagnetismType::Paramagnetic
        ); // Nd
        assert_eq!(
            MagnetismType::from_atomic_number(64),
            MagnetismType::Paramagnetic
        ); // Gd
        assert_eq!(
            MagnetismType::from_atomic_number(65),
            MagnetismType::Paramagnetic
        ); // Tb
        assert_eq!(
            MagnetismType::from_atomic_number(66),
            MagnetismType::Paramagnetic
        ); // Dy
        assert_eq!(
            MagnetismType::from_atomic_number(67),
            MagnetismType::Paramagnetic
        ); // Ho
        assert_eq!(
            MagnetismType::from_atomic_number(68),
            MagnetismType::Paramagnetic
        ); // Er
    }

    #[test]
    fn test_diamagnetic_default() {
        // Most elements are diamagnetic
        assert_eq!(
            MagnetismType::from_atomic_number(6),
            MagnetismType::Diamagnetic
        ); // C
        assert_eq!(
            MagnetismType::from_atomic_number(13),
            MagnetismType::Diamagnetic
        ); // Al
        assert_eq!(
            MagnetismType::from_atomic_number(29),
            MagnetismType::Diamagnetic
        ); // Cu
        assert_eq!(
            MagnetismType::from_atomic_number(47),
            MagnetismType::Diamagnetic
        ); // Ag
        assert_eq!(
            MagnetismType::from_atomic_number(79),
            MagnetismType::Diamagnetic
        ); // Au
    }
}
