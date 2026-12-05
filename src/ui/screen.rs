//! Screen routing for the editor UI

use serde::{Deserialize, Serialize};

/// Main screen enum for editor navigation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditorScreen {
    /// Periodic table view (root screen)
    PeriodicTable,
    /// Element detail view (future expansion)
    ElementDetail(u8),
    /// Preset browser (future expansion)
    PresetBrowser,
    /// Settings screen (future expansion)
    Settings,
}

impl Default for EditorScreen {
    fn default() -> Self {
        EditorScreen::PeriodicTable
    }
}

impl EditorScreen {
    /// Check if this is the root screen (PeriodicTable)
    pub fn is_root(&self) -> bool {
        matches!(self, EditorScreen::PeriodicTable)
    }

    /// Get the element number for ElementDetail screen
    pub fn element_number(&self) -> Option<u8> {
        match self {
            EditorScreen::ElementDetail(z) => Some(*z),
            _ => None,
        }
    }
}

/// Navigation stack entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavEntry {
    pub screen: EditorScreen,
    pub timestamp: u64,
}

/// Navigation stack for drill-down/back navigation
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NavigationStack {
    stack: Vec<NavEntry>,
}

impl NavigationStack {
    pub fn new() -> Self {
        Self { stack: Vec::new() }
    }

    /// Push a new screen onto the stack
    pub fn push(&mut self, screen: EditorScreen) {
        self.stack.push(NavEntry {
            screen,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
        });
    }

    /// Pop the top screen and return it
    pub fn pop(&mut self) -> Option<EditorScreen> {
        self.stack.pop().map(|e| e.screen)
    }

    /// Get current screen (top of stack or root)
    pub fn current(&self) -> EditorScreen {
        self.stack.last().map(|e| e.screen).unwrap_or_default()
    }

    /// Check if we can go back
    pub fn can_go_back(&self) -> bool {
        !self.stack.is_empty()
    }

    /// Clear the stack (return to root)
    pub fn clear(&mut self) {
        self.stack.clear();
    }

    /// Get stack depth
    pub fn depth(&self) -> usize {
        self.stack.len()
    }
}
