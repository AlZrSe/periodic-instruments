//! Physical state at Standard Temperature and Pressure (STP)

use serde::{Deserialize, Serialize};

/// Physical state at Standard Temperature and Pressure (STP: 0°C, 1 atm)
///
/// Used for envelope character mapping (State macro):
/// - Solid: percussive/plucky
/// - Liquid: flowing/portamento
/// - Gas: airy/slow-attack
/// - Synthetic: unstable/granular (no stable isotopes)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PhysicalState {
    /// Solid at STP (most metals, metalloids, nonmetals like C, S, P, Se, I)
    Solid,
    /// Liquid at STP (Hg, Br)
    Liquid,
    /// Gas at STP (H, N, O, F, Cl, noble gases)
    Gas,
    /// Synthetic/unstable — no stable isotopes (Tc, Pm, and all transuranics Am+)
    ///
    /// Also includes Po, At, Rn, Fr, Ra, Ac, Th, Pa, U, Np, Pu which are radioactive
    /// with no stable isotopes.
    Synthetic,
}

impl PhysicalState {
    /// Determine physical state from atomic number (1–94)
    ///
    /// This is a const fn for compile-time evaluation.
    pub const fn from_atomic_number(z: u8) -> Self {
        match z {
            // Gases at STP
            1 => PhysicalState::Gas,  // H
            7 => PhysicalState::Gas,  // N
            8 => PhysicalState::Gas,  // O
            9 => PhysicalState::Gas,  // F
            17 => PhysicalState::Gas, // Cl
            2 => PhysicalState::Gas,  // He
            10 => PhysicalState::Gas, // Ne
            18 => PhysicalState::Gas, // Ar
            36 => PhysicalState::Gas, // Kr
            54 => PhysicalState::Gas, // Xe

            // Liquids at STP
            35 => PhysicalState::Liquid, // Br
            80 => PhysicalState::Liquid, // Hg

            // Synthetic (no stable isotopes)
            43 => PhysicalState::Synthetic, // Tc
            61 => PhysicalState::Synthetic, // Pm
            84 => PhysicalState::Synthetic, // Po
            85 => PhysicalState::Synthetic, // At
            86 => PhysicalState::Synthetic, // Rn
            87 => PhysicalState::Synthetic, // Fr
            88 => PhysicalState::Synthetic, // Ra
            89 => PhysicalState::Synthetic, // Ac
            90 => PhysicalState::Synthetic, // Th
            91 => PhysicalState::Synthetic, // Pa
            92 => PhysicalState::Synthetic, // U
            93 => PhysicalState::Synthetic, // Np
            94 => PhysicalState::Synthetic, // Pu

            // Everything else is Solid at STP
            _ => PhysicalState::Solid,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_known_gases() {
        assert_eq!(PhysicalState::from_atomic_number(1), PhysicalState::Gas); // H
        assert_eq!(PhysicalState::from_atomic_number(7), PhysicalState::Gas); // N
        assert_eq!(PhysicalState::from_atomic_number(8), PhysicalState::Gas); // O
        assert_eq!(PhysicalState::from_atomic_number(9), PhysicalState::Gas); // F
        assert_eq!(PhysicalState::from_atomic_number(17), PhysicalState::Gas); // Cl
        assert_eq!(PhysicalState::from_atomic_number(2), PhysicalState::Gas); // He
        assert_eq!(PhysicalState::from_atomic_number(10), PhysicalState::Gas); // Ne
        assert_eq!(PhysicalState::from_atomic_number(18), PhysicalState::Gas); // Ar
        assert_eq!(PhysicalState::from_atomic_number(36), PhysicalState::Gas); // Kr
        assert_eq!(PhysicalState::from_atomic_number(54), PhysicalState::Gas); // Xe
    }

    #[test]
    fn test_known_liquids() {
        assert_eq!(PhysicalState::from_atomic_number(35), PhysicalState::Liquid); // Br
        assert_eq!(PhysicalState::from_atomic_number(80), PhysicalState::Liquid);
        // Hg
    }

    #[test]
    fn test_known_synthetics() {
        let synthetics = [43, 61, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94];
        for &z in &synthetics {
            assert_eq!(
                PhysicalState::from_atomic_number(z),
                PhysicalState::Synthetic,
                "Z={}",
                z
            );
        }
    }

    #[test]
    fn test_ga_is_solid() {
        // Ga melts at 302.9 K but STP is 273.15 K, so it's Solid
        assert_eq!(PhysicalState::from_atomic_number(31), PhysicalState::Solid);
    }

    #[test]
    fn test_most_metals_are_solid() {
        // Spot check some metals
        assert_eq!(PhysicalState::from_atomic_number(3), PhysicalState::Solid); // Li
        assert_eq!(PhysicalState::from_atomic_number(6), PhysicalState::Solid); // C
        assert_eq!(PhysicalState::from_atomic_number(26), PhysicalState::Solid); // Fe
        assert_eq!(PhysicalState::from_atomic_number(79), PhysicalState::Solid);
        // Au
    }
}
