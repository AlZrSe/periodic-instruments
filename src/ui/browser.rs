//! Preset Browser UI for iced (minimal placeholder)
//!
//! This is a minimal placeholder for the iced-based browser UI.
//! The primary UI is VSTGUI-based (see vstgui/preset_browser_view.h/.cpp).
//! This exists to keep the iced UI compilable for headless testing.

use crate::elements::factory::ElementCategory as GroupCategory;
use iced::widget::{button, column, container, row, scrollable, text, text_input, Space};
use iced::{Element, Length};

/// Browser tab selection
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrowserTab {
    #[default]
    Factory,
    User,
    All,
}

/// Browser messages
#[derive(Debug, Clone)]
pub enum BrowserViewMessage {
    SearchChanged(String),
    CategoryFilterChanged(String),
    GroupFilterChanged(String),
    PeriodFilterChanged(String),
    BlockFilterChanged(String),
    FactoryFilterChanged(String),
    PresetSelected(String),
    PresetLoadRequested(String),
    SaveRequested,
    SaveConfirmed(String, String, Vec<String>),
    SaveCancelled,
    DeleteRequested(String),
    RefreshRequested,
}

/// Minimal browser view state (placeholder)
#[derive(Debug, Clone, Default)]
pub struct BrowserView {
    active_tab: BrowserTab,
    search_input: String,
    selected_category: String,
    selected_group: String,
    selected_period: String,
    selected_block: String,
    show_factory: String,
    pending_load: Option<String>,
    error_message: Option<String>,
    success_message: Option<String>,
}

impl BrowserView {
    /// Create a new browser view
    pub fn new() -> Self {
        Self::default()
    }

    /// Update the browser view with a message
    pub fn update(&mut self, message: BrowserViewMessage) {
        match message {
            BrowserViewMessage::SearchChanged(query) => {
                self.search_input = query;
            }
            BrowserViewMessage::CategoryFilterChanged(cat) => {
                self.selected_category = cat;
            }
            BrowserViewMessage::GroupFilterChanged(group) => {
                self.selected_group = group;
            }
            BrowserViewMessage::PeriodFilterChanged(period) => {
                self.selected_period = period;
            }
            BrowserViewMessage::BlockFilterChanged(block) => {
                self.selected_block = block;
            }
            BrowserViewMessage::FactoryFilterChanged(factory) => {
                self.show_factory = factory;
            }
            BrowserViewMessage::PresetSelected(name) => {
                self.pending_load = Some(name);
            }
            BrowserViewMessage::PresetLoadRequested(name) => {
                self.pending_load = Some(name);
            }
            BrowserViewMessage::SaveRequested => {
                // Would show save dialog
            }
            BrowserViewMessage::SaveConfirmed(name, author, tags) => {
                // Would save preset
                let _ = (name, author, tags);
            }
            BrowserViewMessage::SaveCancelled => {}
            BrowserViewMessage::DeleteRequested(file) => {
                // Would delete preset
                let _ = file;
            }
            BrowserViewMessage::RefreshRequested => {
                // Would refresh preset list
            }
        }
    }

    /// Take pending load action
    pub fn take_pending_load(&mut self) -> Option<String> {
        self.pending_load.take()
    }

    /// Get mutable browser reference (for advanced operations)
    pub fn browser_mut(&mut self) -> &mut Self {
        self
    }

    /// Load preview (placeholder)
    pub fn load_preview(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// Render the browser view
    pub fn view(&self) -> Element<'_, BrowserViewMessage> {
        let search_bar = row![
            text_input("Search presets...", &self.search_input)
                .on_input(BrowserViewMessage::SearchChanged)
                .padding(8)
                .size(14)
                .width(Length::Fill),
        ]
        .spacing(8)
        .padding(8);

        let filter_bar = row![
            text("Category:").size(12),
            text_input("Filter...", &self.selected_category)
                .on_input(BrowserViewMessage::CategoryFilterChanged)
                .padding(8)
                .size(12)
                .width(Length::FillPortion(1)),
            text("Group:").size(12),
            text_input("Filter...", &self.selected_group)
                .on_input(BrowserViewMessage::GroupFilterChanged)
                .padding(8)
                .size(12)
                .width(Length::FillPortion(1)),
            text("Period:").size(12),
            text_input("Filter...", &self.selected_period)
                .on_input(BrowserViewMessage::PeriodFilterChanged)
                .padding(8)
                .size(12)
                .width(Length::FillPortion(1)),
        ]
        .spacing(8)
        .padding(8);

        let preset_list = scrollable(
            column![
                text("No presets loaded in this placeholder UI").size(14),
                text("The VSTGUI editor provides the full preset browser.").size(12),
                Space::with_height(Length::Fill),
            ]
            .spacing(8)
            .padding(16)
        );

        let save_button = button(text("Save Preset").size(14))
            .on_press(BrowserViewMessage::SaveRequested)
            .padding([8, 16]);

        let content = column![
            search_bar,
            filter_bar,
            preset_list,
            row![save_button].spacing(8).padding(8),
        ]
        .spacing(4);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_browser_view_creation() {
        let browser = BrowserView::new();
        assert_eq!(browser.active_tab, BrowserTab::Factory);
    }
}