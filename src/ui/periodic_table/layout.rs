//! IUPAC periodic table layout calculations

/// Position of an element in the periodic table layout
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementPosition {
    /// Group (1–18) for main table, column (1–14) for f-block
    pub group: u8,
    /// Period (1–7) for main table, f-block row (1 or 2)
    pub period: u8,
    /// True if this element is in the f-block (lanthanides/actinides)
    pub is_fblock: bool,
    /// For f-block elements: row index (0 = lanthanides, 1 = actinides)
    pub fblock_row: Option<u8>,
    /// For f-block elements: column index (0–13)
    pub fblock_col: Option<u8>,
}

/// IUPAC periodic table layout calculator
///
/// Handles positioning of all 94 elements (H–Pu) in the standard IUPAC layout:
/// - Main table: 18 groups × 7 periods
/// - f-block: 2 rows × 14 columns (lanthanides row 0, actinides row 1)
pub struct PeriodicTableLayout;

impl PeriodicTableLayout {
    /// Calculate the position of an element by atomic number (1–94)
    ///
    /// Returns `ElementPosition` with group, period, and f-block info.
    /// Uses standard IUPAC periodic table positions.
    pub fn calculate_position(z: u8) -> ElementPosition {
        match z {
            // Period 1
            1 => ElementPosition {
                group: 1,
                period: 1,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // H
            2 => ElementPosition {
                group: 18,
                period: 1,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // He

            // Period 2
            3 => ElementPosition {
                group: 1,
                period: 2,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Li
            4 => ElementPosition {
                group: 2,
                period: 2,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Be
            5 => ElementPosition {
                group: 13,
                period: 2,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // B
            6 => ElementPosition {
                group: 14,
                period: 2,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // C
            7 => ElementPosition {
                group: 15,
                period: 2,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // N
            8 => ElementPosition {
                group: 16,
                period: 2,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // O
            9 => ElementPosition {
                group: 17,
                period: 2,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // F
            10 => ElementPosition {
                group: 18,
                period: 2,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ne

            // Period 3
            11 => ElementPosition {
                group: 1,
                period: 3,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Na
            12 => ElementPosition {
                group: 2,
                period: 3,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Mg
            13 => ElementPosition {
                group: 13,
                period: 3,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Al
            14 => ElementPosition {
                group: 14,
                period: 3,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Si
            15 => ElementPosition {
                group: 15,
                period: 3,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // P
            16 => ElementPosition {
                group: 16,
                period: 3,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // S
            17 => ElementPosition {
                group: 17,
                period: 3,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Cl
            18 => ElementPosition {
                group: 18,
                period: 3,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ar

            // Period 4
            19 => ElementPosition {
                group: 1,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // K
            20 => ElementPosition {
                group: 2,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ca
            21 => ElementPosition {
                group: 3,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Sc
            22 => ElementPosition {
                group: 4,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ti
            23 => ElementPosition {
                group: 5,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // V
            24 => ElementPosition {
                group: 6,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Cr
            25 => ElementPosition {
                group: 7,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Mn
            26 => ElementPosition {
                group: 8,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Fe
            27 => ElementPosition {
                group: 9,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Co
            28 => ElementPosition {
                group: 10,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ni
            29 => ElementPosition {
                group: 11,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Cu
            30 => ElementPosition {
                group: 12,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Zn
            31 => ElementPosition {
                group: 13,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ga
            32 => ElementPosition {
                group: 14,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ge
            33 => ElementPosition {
                group: 15,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // As
            34 => ElementPosition {
                group: 16,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Se
            35 => ElementPosition {
                group: 17,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Br
            36 => ElementPosition {
                group: 18,
                period: 4,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Kr

            // Period 5
            37 => ElementPosition {
                group: 1,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Rb
            38 => ElementPosition {
                group: 2,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Sr
            39 => ElementPosition {
                group: 3,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Y
            40 => ElementPosition {
                group: 4,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Zr
            41 => ElementPosition {
                group: 5,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Nb
            42 => ElementPosition {
                group: 6,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Mo
            43 => ElementPosition {
                group: 7,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Tc
            44 => ElementPosition {
                group: 8,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ru
            45 => ElementPosition {
                group: 9,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Rh
            46 => ElementPosition {
                group: 10,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Pd
            47 => ElementPosition {
                group: 11,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ag
            48 => ElementPosition {
                group: 12,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Cd
            49 => ElementPosition {
                group: 13,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // In
            50 => ElementPosition {
                group: 14,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Sn
            51 => ElementPosition {
                group: 15,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Sb
            52 => ElementPosition {
                group: 16,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Te
            53 => ElementPosition {
                group: 17,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // I
            54 => ElementPosition {
                group: 18,
                period: 5,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Xe

            // Period 6
            55 => ElementPosition {
                group: 1,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Cs
            56 => ElementPosition {
                group: 2,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ba
            57 => ElementPosition {
                group: 3,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // La (d-block position)
            // Lanthanides (Ce–Lu) in f-block row 0
            58 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(0),
            }, // Ce
            59 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(1),
            }, // Pr
            60 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(2),
            }, // Nd
            61 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(3),
            }, // Pm
            62 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(4),
            }, // Sm
            63 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(5),
            }, // Eu
            64 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(6),
            }, // Gd
            65 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(7),
            }, // Tb
            66 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(8),
            }, // Dy
            67 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(9),
            }, // Ho
            68 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(10),
            }, // Er
            69 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(11),
            }, // Tm
            70 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(12),
            }, // Yb
            71 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(0),
                fblock_col: Some(13),
            }, // Lu
            // Post-lanthanides (Hf–Rn)
            72 => ElementPosition {
                group: 4,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Hf
            73 => ElementPosition {
                group: 5,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ta
            74 => ElementPosition {
                group: 6,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // W
            75 => ElementPosition {
                group: 7,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Re
            76 => ElementPosition {
                group: 8,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Os
            77 => ElementPosition {
                group: 9,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ir
            78 => ElementPosition {
                group: 10,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Pt
            79 => ElementPosition {
                group: 11,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Au
            80 => ElementPosition {
                group: 12,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Hg
            81 => ElementPosition {
                group: 13,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Tl
            82 => ElementPosition {
                group: 14,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Pb
            83 => ElementPosition {
                group: 15,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Bi
            84 => ElementPosition {
                group: 16,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Po
            85 => ElementPosition {
                group: 17,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // At
            86 => ElementPosition {
                group: 18,
                period: 6,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Rn

            // Period 7
            87 => ElementPosition {
                group: 1,
                period: 7,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Fr
            88 => ElementPosition {
                group: 2,
                period: 7,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ra
            89 => ElementPosition {
                group: 3,
                period: 7,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            }, // Ac (d-block position)
            // Actinides (Th–Pu) in f-block row 1
            90 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(1),
                fblock_col: Some(0),
            }, // Th
            91 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(1),
                fblock_col: Some(1),
            }, // Pa
            92 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(1),
                fblock_col: Some(2),
            }, // U
            93 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(1),
                fblock_col: Some(3),
            }, // Np
            94 => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: true,
                fblock_row: Some(1),
                fblock_col: Some(4),
            }, // Pu
            // Elements 95+ not in our range
            _ => ElementPosition {
                group: 0,
                period: 0,
                is_fblock: false,
                fblock_row: None,
                fblock_col: None,
            },
        }
    }

    /// Calculate positions for all 94 elements at once
    pub fn calculate_all_positions() -> [ElementPosition; 94] {
        let mut positions = [ElementPosition {
            group: 0,
            period: 0,
            is_fblock: false,
            fblock_row: None,
            fblock_col: None,
        }; 94];

        for z in 1..=94 {
            positions[(z - 1) as usize] = Self::calculate_position(z);
        }
        positions
    }

    /// Get the main table dimensions (groups × periods)
    pub const MAIN_TABLE_GROUPS: u8 = 18;
    pub const MAIN_TABLE_PERIODS: u8 = 7;

    /// Get f-block dimensions
    pub const FBLOCK_ROWS: u8 = 2;
    pub const FBLOCK_COLS: u8 = 14;

    /// Calculate responsive cell size based on available width
    ///
    /// Returns the cell size (width, height) in pixels for a given container width.
    /// Ensures minimum 44×44px touch target at 800px width.
    pub fn calculate_cell_size(container_width: f32) -> (f32, f32) {
        // Main table has 18 groups, f-block has 14 columns
        // We need to fit the wider of the two (main table at 18 groups)
        let min_cell_size = 44.0;
        let padding = 2.0; // gap between cells
        let horizontal_padding = 20.0; // left/right margins

        let available_for_cells = container_width - horizontal_padding;
        let max_cells_per_row = 18.0; // main table groups
        let cell_size = ((available_for_cells - (max_cells_per_row - 1.0) * padding)
            / max_cells_per_row)
            .max(min_cell_size);

        (cell_size, cell_size)
    }

    /// Calculate layout bounds for the main table grid
    pub fn main_table_bounds(container_width: f32, _container_height: f32) -> (f32, f32, f32, f32) {
        let (cell_size, _) = Self::calculate_cell_size(container_width);
        let padding = 2.0;

        let table_width = 18.0 * cell_size + 17.0 * padding;
        let table_height = 7.0 * cell_size + 6.0 * padding;

        let x = (container_width - table_width) / 2.0;
        let y = 60.0; // Below header

        (x, y, table_width, table_height)
    }

    /// Calculate layout bounds for the f-block
    pub fn fblock_bounds(container_width: f32, main_table_bottom: f32) -> (f32, f32, f32, f32) {
        let (cell_size, _) = Self::calculate_cell_size(container_width);
        let padding = 2.0;

        let fblock_width = 14.0 * cell_size + 13.0 * padding;
        let fblock_height = 2.0 * cell_size + 1.0 * padding + 40.0; // +40 for labels

        let x = (container_width - fblock_width) / 2.0;
        let y = main_table_bottom + 20.0; // Gap below main table

        (x, y, fblock_width, fblock_height)
    }

    /// Check if f-block needs horizontal scrolling at given width
    pub fn fblock_needs_scroll(container_width: f32) -> bool {
        let (cell_size, _) = Self::calculate_cell_size(container_width);
        let padding = 2.0;
        // f-block has 14 cells + padding (label handled separately in view)
        let fblock_width = 14.0 * cell_size + 13.0 * padding + 40.0; // +40 for scrollbar/margin
        fblock_width > container_width - 20.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hydrogen_position() {
        let pos = PeriodicTableLayout::calculate_position(1);
        assert_eq!(pos.group, 1);
        assert_eq!(pos.period, 1);
        assert!(!pos.is_fblock);
    }

    #[test]
    fn test_helium_position() {
        let pos = PeriodicTableLayout::calculate_position(2);
        assert_eq!(pos.group, 18);
        assert_eq!(pos.period, 1);
        assert!(!pos.is_fblock);
    }

    #[test]
    fn test_scandium_position() {
        let pos = PeriodicTableLayout::calculate_position(21);
        assert_eq!(pos.group, 3);
        assert_eq!(pos.period, 4);
        assert!(!pos.is_fblock);
    }

    #[test]
    fn test_zinc_position() {
        let pos = PeriodicTableLayout::calculate_position(30);
        assert_eq!(pos.group, 12);
        assert_eq!(pos.period, 4);
        assert!(!pos.is_fblock);
    }

    #[test]
    fn test_lanthanum_position() {
        let pos = PeriodicTableLayout::calculate_position(57);
        assert_eq!(pos.group, 3);
        assert_eq!(pos.period, 6);
        assert!(!pos.is_fblock); // La is in d-block position
    }

    #[test]
    fn test_cerium_fblock_position() {
        let pos = PeriodicTableLayout::calculate_position(58);
        assert!(pos.is_fblock);
        assert_eq!(pos.fblock_row, Some(0));
        assert_eq!(pos.fblock_col, Some(0));
    }

    #[test]
    fn test_lutetium_fblock_position() {
        let pos = PeriodicTableLayout::calculate_position(71);
        assert!(pos.is_fblock);
        assert_eq!(pos.fblock_row, Some(0));
        assert_eq!(pos.fblock_col, Some(13));
    }

    #[test]
    fn test_actinium_position() {
        let pos = PeriodicTableLayout::calculate_position(89);
        assert_eq!(pos.group, 3);
        assert_eq!(pos.period, 7);
        assert!(!pos.is_fblock); // Ac is in d-block position
    }

    #[test]
    fn test_plutonium_fblock_position() {
        let pos = PeriodicTableLayout::calculate_position(94);
        assert!(pos.is_fblock);
        assert_eq!(pos.fblock_row, Some(1));
        assert_eq!(pos.fblock_col, Some(4));
    }

    #[test]
    fn test_all_94_elements_have_positions() {
        let positions = PeriodicTableLayout::calculate_all_positions();
        assert_eq!(positions.len(), 94);

        // Verify no element has default (0,0) position except invalid ones
        for (i, pos) in positions.iter().enumerate() {
            let z = (i + 1) as u8;
            if z <= 94 {
                // All valid elements should have meaningful positions
                if pos.is_fblock {
                    assert!(pos.fblock_row.is_some());
                    assert!(pos.fblock_col.is_some());
                    assert!(pos.fblock_row.unwrap() < 2);
                    assert!(pos.fblock_col.unwrap() < 14);
                } else {
                    assert!(pos.group >= 1 && pos.group <= 18);
                    assert!(pos.period >= 1 && pos.period <= 7);
                }
            }
        }
    }

    #[test]
    fn test_no_duplicate_main_table_positions() {
        let positions = PeriodicTableLayout::calculate_all_positions();
        let mut seen = std::collections::HashSet::new();

        for pos in positions.iter() {
            if !pos.is_fblock {
                let key = (pos.group, pos.period);
                assert!(
                    seen.insert(key),
                    "Duplicate position: group={}, period={}",
                    pos.group,
                    pos.period
                );
            }
        }
    }

    #[test]
    fn test_no_duplicate_fblock_positions() {
        let positions = PeriodicTableLayout::calculate_all_positions();
        let mut seen = std::collections::HashSet::new();

        for pos in positions.iter() {
            if pos.is_fblock {
                let key = (pos.fblock_row.unwrap(), pos.fblock_col.unwrap());
                assert!(
                    seen.insert(key),
                    "Duplicate f-block position: row={}, col={}",
                    pos.fblock_row.unwrap(),
                    pos.fblock_col.unwrap()
                );
            }
        }
    }

    #[test]
    fn test_responsive_cell_size_minimum() {
        // At minimum width 800px
        let (w, h) = PeriodicTableLayout::calculate_cell_size(800.0);
        assert!(w >= 44.0);
        assert!(h >= 44.0);
    }

    #[test]
    fn test_responsive_cell_size_scales() {
        let (w1, _) = PeriodicTableLayout::calculate_cell_size(800.0);
        let (w2, _) = PeriodicTableLayout::calculate_cell_size(1200.0);
        let (w3, _) = PeriodicTableLayout::calculate_cell_size(1920.0);

        assert!(w2 > w1);
        assert!(w3 > w2);
    }

    #[test]
    fn test_fblock_needs_scroll_at_narrow_width() {
        assert!(!PeriodicTableLayout::fblock_needs_scroll(800.0));
        assert!(!PeriodicTableLayout::fblock_needs_scroll(1200.0));
    }
}
