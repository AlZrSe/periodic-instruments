//! Plugin UI module — periodic-table view, preset browser, macro knobs
//!
//! This module contains the UI state types for the iced-based plugin GUI.

pub mod periodic_table;

use crate::ui::periodic_table::{PeriodicTableMessage, PeriodicTableView};
use iced::widget::{container, text, Column};
use iced::{Element, Length, Sandbox, Theme};

/// Main editor state for the plugin UI
#[derive(Default)]
pub struct EditorState {
    periodic_table: PeriodicTableView,
}

/// Messages the UI can send
#[derive(Debug, Clone)]
pub enum EditorMessage {
    PeriodicTable(PeriodicTableMessage),
    /// No-op message used for wiring/placeholder events.
    None,
}

/// Plugin editor view backed by the periodic table.
impl Sandbox for EditorState {
    type Message = EditorMessage;

    fn new() -> Self {
        Self::default()
    }

    fn title(&self) -> String {
        "Periodic Instruments".to_string()
    }

    fn update(&mut self, message: EditorMessage) {
        match message {
            EditorMessage::PeriodicTable(msg) => self.periodic_table.update(msg),
            EditorMessage::None => {}
        }
    }

    fn view(&self) -> Element<'_, EditorMessage> {
        let content = Column::new()
            .spacing(8)
            .push(text("Periodic Instruments").size(24))
            .push(self.periodic_table.view().map(EditorMessage::PeriodicTable));

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(8)
            .into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

/// Default editor dimensions
pub const DEFAULT_WIDTH: u32 = 1200;
pub const DEFAULT_HEIGHT: u32 = 800;
pub const MIN_WIDTH: u32 = 800;
pub const MIN_HEIGHT: u32 = 600;
