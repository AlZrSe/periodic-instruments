use crate::ui::periodic_table::layout::PeriodicTableLayout;
use iced::{keyboard::key::Named, keyboard::Key, keyboard::Modifiers};

/// Navigation context (main table or f-block)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationContext {
    MainTable,
    FBlock,
}

/// Keyboard navigation state
#[derive(Debug, Clone)]
pub struct KeyboardNavigationState {
    pub context: NavigationContext,
    pub focused_element: u8,
    pub main_table_focus: u8,
    pub fblock_focus: u8,
}

impl KeyboardNavigationState {
    pub fn new() -> Self {
        Self {
            context: NavigationContext::MainTable,
            focused_element: 1,
            main_table_focus: 1,
            fblock_focus: 58,
        }
    }

    /// Handle a keyboard event, return new focused element if changed
    pub fn handle_key(&mut self, key: Key, modifiers: Modifiers) -> Option<u8> {
        match (key.clone(), self.context) {
            (Key::Named(Named::Tab), _) => {
                self.switch_context();
                Some(self.focused_element)
            }

            (Key::Named(Named::ArrowRight), NavigationContext::MainTable) => {
                self.move_right_main(modifiers)
            }
            (Key::Named(Named::ArrowLeft), NavigationContext::MainTable) => {
                self.move_left_main(modifiers)
            }
            (Key::Named(Named::ArrowDown), NavigationContext::MainTable) => {
                self.move_down_main(modifiers)
            }
            (Key::Named(Named::ArrowUp), NavigationContext::MainTable) => {
                self.move_up_main(modifiers)
            }

            (Key::Named(Named::ArrowRight), NavigationContext::FBlock) => {
                self.move_right_fblock(modifiers)
            }
            (Key::Named(Named::ArrowLeft), NavigationContext::FBlock) => {
                self.move_left_fblock(modifiers)
            }
            (Key::Named(Named::ArrowDown), NavigationContext::FBlock) => self.move_down_fblock(),
            (Key::Named(Named::ArrowUp), NavigationContext::FBlock) => self.move_up_fblock(),

            (Key::Named(Named::Enter), _) => Some(self.focused_element),
            (Key::Character(c), _) if c == " " => Some(self.focused_element),

            (Key::Named(Named::Escape), _) => None,

            _ => None,
        }
    }

    fn switch_context(&mut self) {
        self.context = match self.context {
            NavigationContext::MainTable => {
                self.main_table_focus = self.focused_element;
                self.focused_element = self.fblock_focus;
                NavigationContext::FBlock
            }
            NavigationContext::FBlock => {
                self.fblock_focus = self.focused_element;
                self.focused_element = self.main_table_focus;
                NavigationContext::MainTable
            }
        };
    }

    fn move_right_main(&mut self, modifiers: Modifiers) -> Option<u8> {
        if modifiers.shift() {
            return self.jump_group_main(1);
        }

        let pos = PeriodicTableLayout::calculate_position(self.focused_element);
        if pos.is_fblock {
            return None;
        }

        let mut next_z = self.focused_element;
        loop {
            next_z = next_z % 94 + 1;
            let next_pos = PeriodicTableLayout::calculate_position(next_z);
            if !next_pos.is_fblock && next_pos.period == pos.period && next_pos.group > pos.group {
                break;
            }
            if next_z == self.focused_element {
                break;
            }
        }

        if next_z != self.focused_element {
            self.focused_element = next_z;
            self.main_table_focus = next_z;
            Some(next_z)
        } else {
            None
        }
    }

    fn move_left_main(&mut self, modifiers: Modifiers) -> Option<u8> {
        if modifiers.shift() {
            return self.jump_group_main(-1);
        }

        let pos = PeriodicTableLayout::calculate_position(self.focused_element);
        if pos.is_fblock {
            return None;
        }

        let mut prev_z = self.focused_element;
        let mut wrapped = false;
        loop {
            prev_z = if prev_z == 1 { 94 } else { prev_z - 1 };
            let prev_pos = PeriodicTableLayout::calculate_position(prev_z);
            if !prev_pos.is_fblock && prev_pos.period == pos.period {
                if prev_pos.group < pos.group {
                    break;
                }
                // If we wrapped around and are back at the same period, check if we're at group 18
                if wrapped && prev_pos.group == 18 {
                    break;
                }
            }
            if prev_z == self.focused_element {
                break;
            }
            if prev_z == 94 {
                wrapped = true;
            }
        }

        if prev_z != self.focused_element {
            self.focused_element = prev_z;
            self.main_table_focus = prev_z;
            Some(prev_z)
        } else {
            None
        }
    }

    fn move_down_main(&mut self, modifiers: Modifiers) -> Option<u8> {
        if modifiers.control() {
            return self.jump_period_main(1);
        }

        let pos = PeriodicTableLayout::calculate_position(self.focused_element);
        if pos.is_fblock || pos.period >= 7 {
            return None;
        }

        let target_group = pos.group;
        let target_period = pos.period + 1;

        for z in 1..=94 {
            let p = PeriodicTableLayout::calculate_position(z);
            if !p.is_fblock && p.group == target_group && p.period == target_period {
                self.focused_element = z;
                self.main_table_focus = z;
                return Some(z);
            }
        }
        None
    }

    fn move_up_main(&mut self, modifiers: Modifiers) -> Option<u8> {
        if modifiers.control() {
            return self.jump_period_main(-1);
        }

        let pos = PeriodicTableLayout::calculate_position(self.focused_element);
        if pos.is_fblock || pos.period <= 1 {
            return None;
        }

        let target_group = pos.group;
        let target_period = pos.period - 1;

        for z in 1..=94 {
            let p = PeriodicTableLayout::calculate_position(z);
            if !p.is_fblock && p.group == target_group && p.period == target_period {
                self.focused_element = z;
                self.main_table_focus = z;
                return Some(z);
            }
        }
        None
    }

    fn jump_group_main(&mut self, direction: i8) -> Option<u8> {
        let pos = PeriodicTableLayout::calculate_position(self.focused_element);
        if pos.is_fblock {
            return None;
        }

        let mut target_group = pos.group as i16 + direction as i16;
        if target_group < 1 {
            target_group = 18;
        } else if target_group > 18 {
            target_group = 1;
        }

        for z in 1..=94 {
            let p = PeriodicTableLayout::calculate_position(z);
            if !p.is_fblock && p.group == target_group as u8 && p.period == pos.period {
                self.focused_element = z;
                self.main_table_focus = z;
                return Some(z);
            }
        }
        None
    }

    fn jump_period_main(&mut self, direction: i8) -> Option<u8> {
        let pos = PeriodicTableLayout::calculate_position(self.focused_element);
        if pos.is_fblock {
            return None;
        }

        let mut target_period = pos.period as i16 + direction as i16;
        if target_period < 1 {
            target_period = 7;
        } else if target_period > 7 {
            target_period = 1;
        }

        for z in 1..=94 {
            let p = PeriodicTableLayout::calculate_position(z);
            if !p.is_fblock && p.group == pos.group && p.period == target_period as u8 {
                self.focused_element = z;
                self.main_table_focus = z;
                return Some(z);
            }
        }
        None
    }

    fn move_right_fblock(&mut self, _modifiers: Modifiers) -> Option<u8> {
        let pos = PeriodicTableLayout::calculate_position(self.focused_element);
        if !pos.is_fblock {
            return None;
        }

        let row = pos.fblock_row.unwrap();
        let col = pos.fblock_col.unwrap();

        let next_col = if col == 13 { 0 } else { col + 1 };
        let target_z = Self::fblock_z_at(row, next_col);

        if target_z != self.focused_element {
            self.focused_element = target_z;
            self.fblock_focus = target_z;
            Some(target_z)
        } else {
            None
        }
    }

    fn move_left_fblock(&mut self, _modifiers: Modifiers) -> Option<u8> {
        let pos = PeriodicTableLayout::calculate_position(self.focused_element);
        if !pos.is_fblock {
            return None;
        }

        let row = pos.fblock_row.unwrap();
        let col = pos.fblock_col.unwrap();

        let prev_col = if col == 0 { 13 } else { col - 1 };
        let target_z = Self::fblock_z_at(row, prev_col);

        if target_z != self.focused_element {
            self.focused_element = target_z;
            self.fblock_focus = target_z;
            Some(target_z)
        } else {
            None
        }
    }

    fn move_down_fblock(&mut self) -> Option<u8> {
        let pos = PeriodicTableLayout::calculate_position(self.focused_element);
        if !pos.is_fblock {
            return None;
        }

        let row = pos.fblock_row.unwrap();
        let col = pos.fblock_col.unwrap();

        if row == 0 {
            let target_z = Self::fblock_z_at(1, col);
            self.focused_element = target_z;
            self.fblock_focus = target_z;
            Some(target_z)
        } else {
            let target_z = Self::fblock_z_at(0, col);
            self.focused_element = target_z;
            self.fblock_focus = target_z;
            Some(target_z)
        }
    }

    fn move_up_fblock(&mut self) -> Option<u8> {
        let pos = PeriodicTableLayout::calculate_position(self.focused_element);
        if !pos.is_fblock {
            return None;
        }

        let row = pos.fblock_row.unwrap();
        let col = pos.fblock_col.unwrap();

        if row == 1 {
            let target_z = Self::fblock_z_at(0, col);
            self.focused_element = target_z;
            self.fblock_focus = target_z;
            Some(target_z)
        } else {
            let target_z = Self::fblock_z_at(1, col);
            self.focused_element = target_z;
            self.fblock_focus = target_z;
            Some(target_z)
        }
    }

    fn fblock_z_at(row: u8, col: u8) -> u8 {
        match (row, col) {
            (0, 0..=13) => 58 + col,
            (1, 0..=5) => 90 + col,
            (1, 6..=13) => 94,
            _ => 58,
        }
    }

    /// Set focused element directly (e.g., from click)
    pub fn set_focus(&mut self, z: u8) {
        let pos = PeriodicTableLayout::calculate_position(z);
        if pos.is_fblock {
            self.context = NavigationContext::FBlock;
            self.fblock_focus = z;
        } else {
            self.context = NavigationContext::MainTable;
            self.main_table_focus = z;
        }
        self.focused_element = z;
    }

    /// Get current focused element
    pub fn focused(&self) -> u8 {
        self.focused_element
    }

    /// Get current context
    pub fn context(&self) -> NavigationContext {
        self.context
    }
}

impl Default for KeyboardNavigationState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::Modifiers;

    #[test]
    fn test_initial_state() {
        let state = KeyboardNavigationState::new();
        assert_eq!(state.focused_element, 1);
        assert_eq!(state.context, NavigationContext::MainTable);
    }

    #[test]
    fn test_arrow_right_main_table() {
        let mut state = KeyboardNavigationState::new();
        state.set_focus(1);

        let result = state.handle_key(Key::Named(Named::ArrowRight), Modifiers::empty());
        assert_eq!(result, Some(2));
        assert_eq!(state.focused_element, 2);
    }

    #[test]
    fn test_arrow_left_wraps_main_table() {
        let mut state = KeyboardNavigationState::new();
        state.set_focus(3); // Lithium (Group 1, Period 2)

        let result = state.handle_key(Key::Named(Named::ArrowLeft), Modifiers::empty());
        // Should wrap to Neon (Group 18, Period 2) = Z=10
        assert_eq!(result, Some(10));
        assert_eq!(state.focused_element, 10);
    }

    #[test]
    fn test_arrow_down_main_table() {
        let mut state = KeyboardNavigationState::new();
        state.set_focus(3); // Lithium (Group 1, Period 2)

        // Move down to Sodium (Group 1, Period 3) = Z=11
        let result = state.handle_key(Key::Named(Named::ArrowDown), Modifiers::empty());
        assert_eq!(result, Some(11));
        assert_eq!(state.focused_element, 11);
    }

    #[test]
    fn test_ctrl_down_jumps_period() {
        let mut state = KeyboardNavigationState::new();
        state.set_focus(3); // Lithium (Group 1, Period 2)

        // Ctrl+Down to Sodium (Group 1, Period 3) = Z=11 (1 period down)
        let modifiers = Modifiers::CTRL;
        let result = state.handle_key(Key::Named(Named::ArrowDown), modifiers);
        assert_eq!(result, Some(11));
        assert_eq!(state.focused_element, 11);
    }

    #[test]
    fn test_shift_right_jumps_group() {
        let mut state = KeyboardNavigationState::new();
        state.set_focus(3); // Lithium (Group 1, Period 2)

        // Shift+Right to Beryllium (Group 2, Period 2) = Z=4
        let modifiers = Modifiers::SHIFT;
        let result = state.handle_key(Key::Named(Named::ArrowRight), modifiers);
        assert_eq!(result, Some(4));
        assert_eq!(state.focused_element, 4);
    }

    #[test]
    fn test_tab_switches_context() {
        let mut state = KeyboardNavigationState::new();
        state.set_focus(26);

        let result = state.handle_key(Key::Named(Named::Tab), Modifiers::empty());
        assert_eq!(state.context, NavigationContext::FBlock);
        assert_eq!(state.focused_element, 58);
    }

    #[test]
    fn test_tab_switches_back() {
        let mut state = KeyboardNavigationState::new();
        state.set_focus(26);
        state.handle_key(Key::Named(Named::Tab), Modifiers::empty()); // To f-block
        state.set_focus(90); // Thorium in f-block

        // Tab back to main table
        let result = state.handle_key(Key::Named(Named::Tab), Modifiers::empty());
        assert_eq!(state.context, NavigationContext::MainTable);
        assert_eq!(state.focused_element, 26); // Back to Iron
    }

    #[test]
    fn test_fblock_navigation() {
        let mut state = KeyboardNavigationState::new();
        state.set_focus(58); // Cerium (f-block row 0, col 0)

        // Right to Praseodymium
        let result = state.handle_key(Key::Named(Named::ArrowRight), Modifiers::empty());
        assert_eq!(result, Some(59));
        assert_eq!(state.focused_element, 59);

        // Down to Protactinium (row 1, col 1) = Z=91
        let result = state.handle_key(Key::Named(Named::ArrowDown), Modifiers::empty());
        assert_eq!(result, Some(91));
        assert_eq!(state.focused_element, 91);
    }

    #[test]
    fn test_fblock_wrap_columns() {
        let mut state = KeyboardNavigationState::new();
        state.set_focus(71); // Lutetium (f-block row 0, col 13)

        // Right should wrap to Cerium
        let result = state.handle_key(Key::Named(Named::ArrowRight), Modifiers::empty());
        assert_eq!(result, Some(58));
        assert_eq!(state.focused_element, 58);
    }

    #[test]
    fn test_enter_confirms_selection() {
        let mut state = KeyboardNavigationState::new();
        state.set_focus(79);

        let result = state.handle_key(Key::Named(Named::Enter), Modifiers::empty());
        assert_eq!(result, Some(79));

        let result = state.handle_key(Key::Character(" ".into()), Modifiers::empty());
        assert_eq!(result, Some(79));
    }

    #[test]
    fn test_escape_returns_none() {
        let mut state = KeyboardNavigationState::new();
        let result = state.handle_key(Key::Named(Named::Escape), Modifiers::empty());
        assert_eq!(result, None);
    }

    #[test]
    fn test_set_focus_updates_context() {
        let mut state = KeyboardNavigationState::new();

        state.set_focus(26);
        assert_eq!(state.context, NavigationContext::MainTable);
        assert_eq!(state.main_table_focus, 26);

        state.set_focus(58);
        assert_eq!(state.context, NavigationContext::FBlock);
        assert_eq!(state.fblock_focus, 58);
    }
}
