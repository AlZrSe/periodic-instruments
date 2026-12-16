//! Plugin UI module — periodic-table view, preset browser, macro knobs
//!
//! This module contains the UI state types for the iced-based plugin GUI.

pub mod browser;
pub mod periodic_table;

use crate::ui::browser::{BrowserView, BrowserViewMessage};
use crate::ui::periodic_table::{PeriodicTableMessage, PeriodicTableView};
use iced::widget::{button, column, container, row, text};
use iced::{Element, Length, Sandbox, Theme};

/// Main editor state for the plugin UI
#[derive(Default)]
pub struct EditorState {
    periodic_table: PeriodicTableView,
    browser: BrowserView,
    active_tab: EditorTab,
}

/// Editor tab selection
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditorTab {
    #[default]
    Elements,
    Browser,
}

/// Messages the UI can send
#[derive(Debug, Clone)]
pub enum EditorMessage {
    PeriodicTable(PeriodicTableMessage),
    Browser(BrowserViewMessage),
    TabSelected(EditorTab),
    /// Load a preset from the browser (handled by plugin)
    LoadPreset(String),
    /// No-op message used for wiring/placeholder events.
    None,
}

/// Plugin editor view with periodic table and preset browser tabs.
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
            EditorMessage::Browser(msg) => {
                self.browser.update(msg);
                // Handle browser actions that need plugin coordination
                if let Some(action) = self.browser.take_pending_load() {
                    if action.starts_with("export:") {
                        // Export handled externally
                    } else if action == "import" {
                        // Import handled externally
                    } else {
                        // Load preset
                        self.browser.browser_mut().load_preview().ok();
                    }
                }
            }
            EditorMessage::TabSelected(tab) => {
                self.active_tab = tab;
            }
            EditorMessage::LoadPreset(name) => {
                // Forward to browser
                self.browser.update(BrowserViewMessage::PresetSelected(name));
            }
            EditorMessage::None => {}
        }
    }

    fn view(&self) -> Element<'_, EditorMessage> {
        let tab_bar = row![
            tab_button("Elements", EditorTab::Elements, self.active_tab),
            tab_button("Presets", EditorTab::Browser, self.active_tab),
        ]
        .spacing(4);

        let content = match self.active_tab {
            EditorTab::Elements => self.periodic_table.view().map(EditorMessage::PeriodicTable),
            EditorTab::Browser => self.browser.view().map(EditorMessage::Browser),
        };

        let layout = column![
            text("Periodic Instruments").size(24),
            tab_bar,
            content,
        ]
        .spacing(8)
        .padding(8);

        container(layout)
            .width(Length::Fill)
            .height(Length::Fill)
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

/// Helper for tab buttons
fn tab_button<'a>(
    label: &'a str,
    tab: EditorTab,
    active: EditorTab,
) -> Element<'a, EditorMessage> {
    let is_active = tab == active;

    button(text(label).size(14))
        .on_press(EditorMessage::TabSelected(tab))
        .padding([6, 16])
        .into()
}