//! Element category (periodic table block classification)

use serde::{Deserialize, Serialize};

/// Periodic table block classification (s, p, d, f blocks)
///
/// Maps directly to periodic table blocks used for synthesis engine selection:
/// - SBlock: Groups 1–2 + He (alkali/alkaline metals → subtractive/plucked)
/// - PBlock: Groups 13–18 (halogens/nobles → additive/spectral)
/// - DBlock: Groups 3–12 (transition metals → subtractive/FM)
/// - FBlock: Lanthanides/Actinides (→ FM/granular)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ElementCategory {
    /// s-block elements (Groups 1–2 + Helium)
    SBlock,
    /// p-block elements (Groups 13–18)
    PBlock,
    /// d-block elements (Groups 3–12, transition metals)
    DBlock,
    /// f-block elements (Lanthanides and Actinides)
    FBlock,
}

impl ElementCategory {
    /// Determine the block category from atomic number (1–94)
    ///
    /// This is a const fn for compile-time evaluation.
    pub const fn from_atomic_number(z: u8) -> Self {
        match z {
            // Period 1: H, He (1s)
            1..=2 => ElementCategory::SBlock,
            // Period 2: Li, Be (2s) | B–Ne (2p)
            3..=4 => ElementCategory::SBlock,
            5..=10 => ElementCategory::PBlock,
            // Period 3: Na, Mg (3s) | Al–Ar (3p)
            11..=12 => ElementCategory::SBlock,
            13..=18 => ElementCategory::PBlock,
            // Period 4: K, Ca (4s) | Sc–Zn (3d) | Ga–Kr (4p)
            19..=20 => ElementCategory::SBlock,
            21..=30 => ElementCategory::DBlock,
            31..=36 => ElementCategory::PBlock,
            // Period 5: Rb, Sr (5s) | Y–Cd (4d) | In–Xe (5p)
            37..=38 => ElementCategory::SBlock,
            39..=48 => ElementCategory::DBlock,
            49..=54 => ElementCategory::PBlock,
            // Period 6: Cs, Ba (6s) | La–Lu (4f, 5d) | Hf–Hg (5d) | Tl–Rn (6p)
            55..=56 => ElementCategory::SBlock,
            57..=71 => ElementCategory::FBlock, // Lanthanides
            72..=80 => ElementCategory::DBlock,
            81..=86 => ElementCategory::PBlock,
            // Period 7: Fr, Ra (7s) | Ac–Pu (5f, 6d)
            87..=88 => ElementCategory::SBlock,
            89..=94 => ElementCategory::FBlock, // Actinides (Ac–Pu)
            // Default fallback (should not happen for valid 1–94)
            _ => ElementCategory::SBlock,
        }
    }

    /// Get the block character ('s', 'p', 'd', 'f') for this category
    pub const fn block_char(&self) -> char {
        match self {
            ElementCategory::SBlock => 's',
            ElementCategory::PBlock => 'p',
            ElementCategory::DBlock => 'd',
            ElementCategory::FBlock => 'f',
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_element_category_from_atomic_number() {
        // Period 1
        assert_eq!(
            ElementCategory::from_atomic_number(1),
            ElementCategory::SBlock
        ); // H
        assert_eq!(
            ElementCategory::from_atomic_number(2),
            ElementCategory::SBlock
        ); // He

        // Period 2
        assert_eq!(
            ElementCategory::from_atomic_number(3),
            ElementCategory::SBlock
        ); // Li
        assert_eq!(
            ElementCategory::from_atomic_number(4),
            ElementCategory::SBlock
        ); // Be
        assert_eq!(
            ElementCategory::from_atomic_number(5),
            ElementCategory::PBlock
        ); // B
        assert_eq!(
            ElementCategory::from_atomic_number(10),
            ElementCategory::PBlock
        ); // Ne

        // Period 3
        assert_eq!(
            ElementCategory::from_atomic_number(11),
            ElementCategory::SBlock
        ); // Na
        assert_eq!(
            ElementCategory::from_atomic_number(12),
            ElementCategory::SBlock
        ); // Mg
        assert_eq!(
            ElementCategory::from_atomic_number(13),
            ElementCategory::PBlock
        ); // Al
        assert_eq!(
            ElementCategory::from_atomic_number(18),
            ElementCategory::PBlock
        ); // Ar

        // Period 4
        assert_eq!(
            ElementCategory::from_atomic_number(19),
            ElementCategory::SBlock
        ); // K
        assert_eq!(
            ElementCategory::from_atomic_number(20),
            ElementCategory::SBlock
        ); // Ca
        assert_eq!(
            ElementCategory::from_atomic_number(21),
            ElementCategory::DBlock
        ); // Sc
        assert_eq!(
            ElementCategory::from_atomic_number(30),
            ElementCategory::DBlock
        ); // Zn
        assert_eq!(
            ElementCategory::from_atomic_number(31),
            ElementCategory::PBlock
        ); // Ga
        assert_eq!(
            ElementCategory::from_atomic_number(36),
            ElementCategory::PBlock
        ); // Kr

        // Period 5
        assert_eq!(
            ElementCategory::from_atomic_number(37),
            ElementCategory::SBlock
        ); // Rb
        assert_eq!(
            ElementCategory::from_atomic_number(38),
            ElementCategory::SBlock
        ); // Sr
        assert_eq!(
            ElementCategory::from_atomic_number(39),
            ElementCategory::DBlock
        ); // Y
        assert_eq!(
            ElementCategory::from_atomic_number(48),
            ElementCategory::DBlock
        ); // Cd
        assert_eq!(
            ElementCategory::from_atomic_number(49),
            ElementCategory::PBlock
        ); // In
        assert_eq!(
            ElementCategory::from_atomic_number(54),
            ElementCategory::PBlock
        ); // Xe

        // Period 6
        assert_eq!(
            ElementCategory::from_atomic_number(55),
            ElementCategory::SBlock
        ); // Cs
        assert_eq!(
            ElementCategory::from_atomic_number(56),
            ElementCategory::SBlock
        ); // Ba
        assert_eq!(
            ElementCategory::from_atomic_number(57),
            ElementCategory::FBlock
        ); // La
        assert_eq!(
            ElementCategory::from_atomic_number(71),
            ElementCategory::FBlock
        ); // Lu
        assert_eq!(
            ElementCategory::from_atomic_number(72),
            ElementCategory::DBlock
        ); // Hf
        assert_eq!(
            ElementCategory::from_atomic_number(80),
            ElementCategory::DBlock
        ); // Hg
        assert_eq!(
            ElementCategory::from_atomic_number(81),
            ElementCategory::PBlock
        ); // Tl
        assert_eq!(
            ElementCategory::from_atomic_number(86),
            ElementCategory::PBlock
        ); // Rn

        // Period 7
        assert_eq!(
            ElementCategory::from_atomic_number(87),
            ElementCategory::SBlock
        ); // Fr
        assert_eq!(
            ElementCategory::from_atomic_number(88),
            ElementCategory::SBlock
        ); // Ra
        assert_eq!(
            ElementCategory::from_atomic_number(89),
            ElementCategory::FBlock
        ); // Ac
        assert_eq!(
            ElementCategory::from_atomic_number(94),
            ElementCategory::FBlock
        ); // Pu
    }

    #[test]
    fn test_element_category_block_char() {
        assert_eq!(ElementCategory::SBlock.block_char(), 's');
        assert_eq!(ElementCategory::PBlock.block_char(), 'p');
        assert_eq!(ElementCategory::DBlock.block_char(), 'd');
        assert_eq!(ElementCategory::FBlock.block_char(), 'f');
    }
}
