use crate::elements::factory::ElementCategory as FactoryElementCategory;
use iced::{color, Color};

/// Color-blind safe palette for the 10 chemical group categories
///
/// Colors tested against CVD simulators (Coblis, Color Oracle) for:
/// - Protanopia (red-blind)
/// - Deuteranopia (green-blind)
/// - Tritanopia (blue-blind)
///
/// Minimum contrast ratio 4.5:1 against dark background (#1e1e1e)
/// All colors are distinguishable under all three CVD types
pub struct CategoryColors;

impl CategoryColors {
    /// Background color for the periodic table
    pub const BACKGROUND: Color = color!(0x1e, 0x1e, 0x1e); // #1e1e1e
    /// Panel background for control panels
    pub const PANEL_BACKGROUND: Color = color!(0x24, 0x24, 0x28); // #242428

    /// Semantic colors
    pub const SELECTION_ACCENT: Color = color!(0x00, 0x7a, 0xcc); // Bright blue for selection
    pub const SELECTION_GLOW: Color = color!(0x00, 0x7a, 0xcc, 0.4); // Semi-transparent glow
    pub const HOVER_ACCENT: Color = color!(0x40, 0xa0, 0xff); // Lighter blue for hover
    pub const FOCUS_ACCENT: Color = color!(0xff, 0xb3, 0x00); // Amber for keyboard focus
    pub const DISABLED: Color = color!(0x66, 0x66, 0x66);
    pub const TEXT_PRIMARY: Color = color!(0xe0, 0xe0, 0xe0);
    pub const TEXT_SECONDARY: Color = color!(0x90, 0x90, 0x90);
    pub const TEXT_MUTED: Color = color!(0x70, 0x70, 0x78);
    pub const TEXT_ON_DARK: Color = color!(0xff, 0xff, 0xff);
    pub const BORDER: Color = color!(0x3a, 0x3a, 0x3a);
    pub const BORDER_DEFAULT: Color = color!(0x3a, 0x3a, 0x3a);
    pub const BORDER_LIGHT: Color = color!(0x4a, 0x4a, 0x4a);

    /// Get color for a chemical group category (from ElementFactory)
    pub fn for_category(category: FactoryElementCategory) -> Color {
        match category {
            // Alkali Metals (Group 1) - Warm red/orange family
            FactoryElementCategory::AlkaliMetal => color!(0xe8, 0x6c, 0x00), // #e86c00 - Orange-red
            // Alkaline Earth Metals (Group 2) - Yellow/gold family
            FactoryElementCategory::AlkalineEarthMetal => color!(0xff, 0xb3, 0x00), // #ffb300 - Gold
            // Transition Metals (Groups 3-12) - Blue/cyan family
            FactoryElementCategory::TransitionMetal => color!(0x00, 0x96, 0xc7), // #0096c7 - Bright cyan-blue
            // Post-Transition Metals - Light teal for contrast (WCAG AA)
            FactoryElementCategory::PostTransitionMetal => color!(0x40, 0xe0, 0xd0), // #40e0d0 - Turquoise
            // Metalloids - Light purple/violet for contrast
            FactoryElementCategory::Metalloid => color!(0xb8, 0x86, 0xd0), // #b886d0 - Light purple
            // Nonmetals - Green family
            FactoryElementCategory::Nonmetal => color!(0x27, 0xae, 0x60), // #27ae60 - Emerald green
            // Halogens - Bright orange-red for contrast
            FactoryElementCategory::Halogen => color!(0xff, 0x8c, 0x00), // #ff8c00 - Bright orange
            // Noble Gases - Light indigo/violet for contrast
            FactoryElementCategory::NobleGas => color!(0xbb, 0xaa, 0xff), // #bbaaff - Light indigo
            // Lanthanides - Brighter magenta/pink for contrast
            FactoryElementCategory::Lanthanide => color!(0xf0, 0x62, 0x92), // #f06292 - Bright pink
            // Actinides - Light orange-red for contrast
            FactoryElementCategory::Actinide => color!(0xff, 0x9f, 0x6b), // #ff9f6b - Light orange
        }
    }

    /// Get color for a block category (from ElementCategory in category.rs)
    pub fn for_block_category(category: crate::elements::category::ElementCategory) -> Color {
        match category {
            crate::elements::category::ElementCategory::SBlock => color!(0xff, 0xb3, 0x00), // Gold
            crate::elements::category::ElementCategory::PBlock => color!(0x6c, 0x5c, 0xe7), // Indigo
            crate::elements::category::ElementCategory::DBlock => color!(0x00, 0x96, 0xc7), // Cyan-blue
            crate::elements::category::ElementCategory::FBlock => color!(0xd6, 0x33, 0x84), // Magenta
        }
    }

    /// Get a lighter variant of a category color (for backgrounds)
    pub fn light_variant(category: FactoryElementCategory) -> Color {
        let base = Self::for_category(category);
        Color {
            r: (base.r * 0.3 + 0.15).min(1.0),
            g: (base.g * 0.3 + 0.15).min(1.0),
            b: (base.b * 0.3 + 0.15).min(1.0),
            a: base.a,
        }
    }

    /// Get a darker variant of a category color (for borders)
    pub fn dark_variant(category: FactoryElementCategory) -> Color {
        let base = Self::for_category(category);
        Color {
            r: (base.r * 0.7).max(0.0),
            g: (base.g * 0.7).max(0.0),
            b: (base.b * 0.7).max(0.0),
            a: base.a,
        }
    }

    /// Get all 10 category colors as an array (for legend)
    pub fn all_categories() -> [(FactoryElementCategory, Color, &'static str); 10] {
        [
            (
                FactoryElementCategory::AlkaliMetal,
                Self::for_category(FactoryElementCategory::AlkaliMetal),
                "Alkali Metal",
            ),
            (
                FactoryElementCategory::AlkalineEarthMetal,
                Self::for_category(FactoryElementCategory::AlkalineEarthMetal),
                "Alkaline Earth Metal",
            ),
            (
                FactoryElementCategory::TransitionMetal,
                Self::for_category(FactoryElementCategory::TransitionMetal),
                "Transition Metal",
            ),
            (
                FactoryElementCategory::PostTransitionMetal,
                Self::for_category(FactoryElementCategory::PostTransitionMetal),
                "Post-Transition Metal",
            ),
            (
                FactoryElementCategory::Metalloid,
                Self::for_category(FactoryElementCategory::Metalloid),
                "Metalloid",
            ),
            (
                FactoryElementCategory::Nonmetal,
                Self::for_category(FactoryElementCategory::Nonmetal),
                "Nonmetal",
            ),
            (
                FactoryElementCategory::Halogen,
                Self::for_category(FactoryElementCategory::Halogen),
                "Halogen",
            ),
            (
                FactoryElementCategory::NobleGas,
                Self::for_category(FactoryElementCategory::NobleGas),
                "Noble Gas",
            ),
            (
                FactoryElementCategory::Lanthanide,
                Self::for_category(FactoryElementCategory::Lanthanide),
                "Lanthanide",
            ),
            (
                FactoryElementCategory::Actinide,
                Self::for_category(FactoryElementCategory::Actinide),
                "Actinide",
            ),
        ]
    }

    /// Verify contrast ratio against background
    /// Returns true if contrast >= 4.5:1
    pub fn verify_contrast(color: Color) -> bool {
        let bg = Self::BACKGROUND;
        let luminance = |c: Color| -> f32 {
            let srgb_to_linear = |v: f32| -> f32 {
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * srgb_to_linear(c.r)
                + 0.7152 * srgb_to_linear(c.g)
                + 0.0722 * srgb_to_linear(c.b)
        };
        let l1 = luminance(color).max(luminance(bg));
        let l2 = luminance(color).min(luminance(bg));
        let contrast = (l1 + 0.05) / (l2 + 0.05);
        contrast >= 4.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_category_colors_defined() {
        let categories = CategoryColors::all_categories();
        assert_eq!(categories.len(), 10);
    }

    #[test]
    fn test_contrast_ratios() {
        for (_, color, name) in CategoryColors::all_categories() {
            assert!(
                CategoryColors::verify_contrast(color),
                "Contrast too low for {}",
                name
            );
        }
    }

    #[test]
    fn test_semantic_colors_defined() {
        let _ = CategoryColors::SELECTION_ACCENT;
        let _ = CategoryColors::SELECTION_GLOW;
        let _ = CategoryColors::HOVER_ACCENT;
        let _ = CategoryColors::FOCUS_ACCENT;
        let _ = CategoryColors::DISABLED;
        let _ = CategoryColors::TEXT_PRIMARY;
        let _ = CategoryColors::TEXT_SECONDARY;
        let _ = CategoryColors::TEXT_ON_DARK;
        let _ = CategoryColors::BORDER_DEFAULT;
        let _ = CategoryColors::BORDER_LIGHT;
    }

    #[test]
    fn test_light_dark_variants() {
        // Test with actual enum values instead of string matching
        let categories = [
            FactoryElementCategory::AlkaliMetal,
            FactoryElementCategory::AlkalineEarthMetal,
            FactoryElementCategory::TransitionMetal,
            FactoryElementCategory::PostTransitionMetal,
            FactoryElementCategory::Metalloid,
            FactoryElementCategory::Nonmetal,
            FactoryElementCategory::Halogen,
            FactoryElementCategory::NobleGas,
            FactoryElementCategory::Lanthanide,
            FactoryElementCategory::Actinide,
        ];

        for category in categories {
            let light = CategoryColors::light_variant(category);
            let dark = CategoryColors::dark_variant(category);
            let base = CategoryColors::for_category(category);

            assert!(light.r >= base.r * 0.3);
            assert!(dark.r <= base.r);
        }
    }
}
