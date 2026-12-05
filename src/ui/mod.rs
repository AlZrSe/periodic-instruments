//! Plugin UI module — periodic-table view, preset browser, macro knobs, iced editor
//!
//! This module contains the UI state types for the iced-based plugin GUI.

pub mod editor;
pub mod macro_knob;
pub mod message;
pub mod param_sync;
pub mod periodic_table;
pub mod screen;
pub mod state;

// Re-export main types for plugin module
pub use editor::{run_editor, spawn_editor, EditorFlags};
pub use editor::{DEFAULT_HEIGHT, DEFAULT_WIDTH, MIN_HEIGHT, MIN_WIDTH};
pub use message::EditorMessage;
pub use periodic_table::{PeriodicTableMessage, PeriodicTableView};
pub use screen::{EditorScreen, NavigationStack};
pub use state::EditorState;
