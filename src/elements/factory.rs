//! Element Factory — per-element definitions and category mapping
//!
//! Provides 10 chemical group categories (per docs/elements.md) mapped to synthesis engine kinds.

use super::category::ElementCategory as BlockCategory;
use crate::core::engine::EngineKind;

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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
        21..=30 => ElementCategory::TransitionMetal,    // Sc-Zn
        39..=48 => ElementCategory::TransitionMetal,    // Y-Cd
        72..=80 => ElementCategory::TransitionMetal,    // Hf-Hg
        104..=112 => ElementCategory::TransitionMetal,  // Rf-Cn (not in 1-94)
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
        BlockCategory::FBlock => ElementCategory::Lanthanide,  // Simplified
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_element_category_all() {
        // Group 1: Alkali Metals
        assert_eq!(get_element_category(1), ElementCategory::AlkaliMetal);   // H
        assert_eq!(get_element_category(3), ElementCategory::AlkaliMetal);   // Li
        assert_eq!(get_element_category(11), ElementCategory::AlkaliMetal);  // Na
        assert_eq!(get_element_category(19), ElementCategory::AlkaliMetal);  // K
        assert_eq!(get_element_category(37), ElementCategory::AlkaliMetal);  // Rb
        assert_eq!(get_element_category(55), ElementCategory::AlkaliMetal);  // Cs
        assert_eq!(get_element_category(87), ElementCategory::AlkaliMetal);  // Fr

        // Group 2: Alkaline Earth Metals
        assert_eq!(get_element_category(4), ElementCategory::AlkalineEarthMetal);   // Be
        assert_eq!(get_element_category(12), ElementCategory::AlkalineEarthMetal);  // Mg
        assert_eq!(get_element_category(20), ElementCategory::AlkalineEarthMetal);  // Ca
        assert_eq!(get_element_category(38), ElementCategory::AlkalineEarthMetal);  // Sr
        assert_eq!(get_element_category(56), ElementCategory::AlkalineEarthMetal);  // Ba
        assert_eq!(get_element_category(88), ElementCategory::AlkalineEarthMetal);  // Ra

        // Transition Metals
        assert_eq!(get_element_category(21), ElementCategory::TransitionMetal);  // Sc
        assert_eq!(get_element_category(30), ElementCategory::TransitionMetal);  // Zn
        assert_eq!(get_element_category(39), ElementCategory::TransitionMetal);  // Y
        assert_eq!(get_element_category(48), ElementCategory::TransitionMetal);  // Cd
        assert_eq!(get_element_category(72), ElementCategory::TransitionMetal);  // Hf
        assert_eq!(get_element_category(80), ElementCategory::TransitionMetal);  // Hg

        // Post-transition metals (excluding metalloids Sb=51, Po=84)
        assert_eq!(get_element_category(13), ElementCategory::PostTransitionMetal);  // Al
        assert_eq!(get_element_category(31), ElementCategory::PostTransitionMetal);  // Ga
        assert_eq!(get_element_category(49), ElementCategory::PostTransitionMetal);  // In
        assert_eq!(get_element_category(50), ElementCategory::PostTransitionMetal);  // Sn
        assert_eq!(get_element_category(81), ElementCategory::PostTransitionMetal);  // Tl
        assert_eq!(get_element_category(82), ElementCategory::PostTransitionMetal);  // Pb
        assert_eq!(get_element_category(83), ElementCategory::PostTransitionMetal);  // Bi

        // Metalloids
        assert_eq!(get_element_category(5), ElementCategory::Metalloid);   // B
        assert_eq!(get_element_category(14), ElementCategory::Metalloid);  // Si
        assert_eq!(get_element_category(32), ElementCategory::Metalloid);  // Ge
        assert_eq!(get_element_category(33), ElementCategory::Metalloid);  // As
        assert_eq!(get_element_category(51), ElementCategory::Metalloid);  // Sb
        assert_eq!(get_element_category(52), ElementCategory::Metalloid);  // Te
        assert_eq!(get_element_category(84), ElementCategory::Metalloid);  // Po

        // Nonmetals
        assert_eq!(get_element_category(6), ElementCategory::Nonmetal);   // C
        assert_eq!(get_element_category(7), ElementCategory::Nonmetal);   // N
        assert_eq!(get_element_category(8), ElementCategory::Nonmetal);   // O
        assert_eq!(get_element_category(15), ElementCategory::Nonmetal);  // P
        assert_eq!(get_element_category(16), ElementCategory::Nonmetal);  // S
        assert_eq!(get_element_category(34), ElementCategory::Nonmetal);  // Se

        // Halogens
        assert_eq!(get_element_category(9), ElementCategory::Halogen);   // F
        assert_eq!(get_element_category(17), ElementCategory::Halogen);  // Cl
        assert_eq!(get_element_category(35), ElementCategory::Halogen);  // Br
        assert_eq!(get_element_category(53), ElementCategory::Halogen);  // I
        assert_eq!(get_element_category(85), ElementCategory::Halogen);  // At

        // Noble Gases
        assert_eq!(get_element_category(2), ElementCategory::NobleGas);   // He
        assert_eq!(get_element_category(10), ElementCategory::NobleGas);  // Ne
        assert_eq!(get_element_category(18), ElementCategory::NobleGas);  // Ar
        assert_eq!(get_element_category(36), ElementCategory::NobleGas);  // Kr
        assert_eq!(get_element_category(54), ElementCategory::NobleGas);  // Xe
        assert_eq!(get_element_category(86), ElementCategory::NobleGas);  // Rn

        // Lanthanides
        assert_eq!(get_element_category(57), ElementCategory::Lanthanide);  // La
        assert_eq!(get_element_category(71), ElementCategory::Lanthanide);  // Lu

        // Actinides
        assert_eq!(get_element_category(89), ElementCategory::Actinide);  // Ac
        assert_eq!(get_element_category(94), ElementCategory::Actinide);  // Pu
    }
}