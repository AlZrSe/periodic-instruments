//! Periodic Table View Module
//!
//! Provides the main periodic table UI component for element selection.

pub mod cell;
pub mod colors;
pub mod header;
pub mod keyboard;
pub mod layout;
pub mod legend;
pub mod tooltips;

use crate::elements::factory::get_element_category;
use crate::elements::registry::ElementRegistry;
use crate::ui::periodic_table::{
    cell::{element_cell_button, ElementCellParams},
    colors::CategoryColors,
    header::header_view,
    keyboard::{KeyboardNavigationState, NavigationContext},
    layout::PeriodicTableLayout,
    legend::{legend_view, legend_view_compact},
    tooltips::{tooltip_view, TooltipState},
};
use iced::{
    widget::{column, container, row, scrollable, text, Column, Container, Row, Scrollable, Space},
    Color, Element, Length, Point, Rectangle, Size,
};

/// Main messages for the periodic table view
#[derive(Debug, Clone)]
pub enum PeriodicTableMessage {
    ElementSelected(u8),
    HydrogenModeToggled,
    HoverChanged(Option<u8>),
    FocusChanged(u8),
    TooltipDismissed,
    ParameterSync(u8),
    /// Request to save current state as a preset
    SavePresetRequested,
    /// Request to load a preset (with optional element number for factory preset)
    LoadPresetRequested(Option<u8>),
    /// Preset loaded successfully - update UI
    PresetLoaded(u8),
}

/// Periodic table view state
#[derive(Debug, Clone)]
pub struct PeriodicTableView {
    pub current_element: u8,
    pub hydrogen_mode: bool,
    pub hover_element: Option<u8>,
    pub focused_element: u8,
    pub keyboard_state: KeyboardNavigationState,
    pub tooltip_state: TooltipState,
    pub needs_parameter_sync: bool,
    pub container_width: f32,
    pub container_height: f32,
}

impl PeriodicTableView {
    pub fn new() -> Self {
        Self {
            current_element: 1,
            hydrogen_mode: true,
            hover_element: None,
            focused_element: 1,
            keyboard_state: KeyboardNavigationState::new(),
            tooltip_state: TooltipState::new(),
            needs_parameter_sync: false,
            container_width: 1200.0,
            container_height: 800.0,
        }
    }

    pub fn sync_from_parameter(&mut self, element: u8) {
        if element != self.current_element && !self.needs_parameter_sync {
            self.current_element = element.clamp(1, 94);
            self.focused_element = self.current_element;
            self.keyboard_state.set_focus(self.current_element);
            if let Some(spec) = ElementRegistry::get(self.current_element) {
                if spec.dual_mode {
                    // Keep current mode
                }
            }
        }
    }

    pub fn parameter_value(&self) -> u8 {
        self.current_element
    }

    pub fn update(&mut self, message: PeriodicTableMessage) {
        match message {
            PeriodicTableMessage::ElementSelected(z) => {
                if z != self.current_element {
                    self.current_element = z.clamp(1, 94);
                    self.focused_element = self.current_element;
                    self.keyboard_state.set_focus(self.current_element);
                    self.needs_parameter_sync = true;
                }
                if let Some(spec) = ElementRegistry::get(z) {
                    if spec.dual_mode {
                        self.hydrogen_mode = spec.dual_mode;
                    }
                }
            }
            PeriodicTableMessage::HydrogenModeToggled => {
                if self.current_element == 1 {
                    self.hydrogen_mode = !self.hydrogen_mode;
                    self.needs_parameter_sync = true;
                }
            }
            PeriodicTableMessage::HoverChanged(element) => {
                self.hover_element = element;
                if let Some(z) = element {
                    self.tooltip_state.start_hover(z, Point::new(0.0, 0.0));
                } else {
                    self.tooltip_state.cancel();
                }
            }
            PeriodicTableMessage::FocusChanged(z) => {
                self.focused_element = z.clamp(1, 94);
                self.keyboard_state.set_focus(z);
            }
            PeriodicTableMessage::TooltipDismissed => {
                self.tooltip_state.dismiss();
            }
            PeriodicTableMessage::ParameterSync(z) => {
                self.sync_from_parameter(z);
            }
            PeriodicTableMessage::SavePresetRequested => {
                // Signal that preset save was requested
                // Actual save is handled by the plugin processor via parameter system
                self.needs_parameter_sync = true;
            }
            PeriodicTableMessage::LoadPresetRequested(element_opt) => {
                if let Some(z) = element_opt {
                    // Load factory preset for specific element
                    self.current_element = z.clamp(1, 94);
                    self.focused_element = self.current_element;
                    self.keyboard_state.set_focus(self.current_element);
                    self.needs_parameter_sync = true;
                }
                // For user presets, would need file dialog integration
            }
            PeriodicTableMessage::PresetLoaded(z) => {
                self.current_element = z.clamp(1, 94);
                self.focused_element = self.current_element;
                self.keyboard_state.set_focus(self.current_element);
            }
        }
    }

    pub fn handle_keyboard(
        &mut self,
        key: iced::keyboard::Key,
        modifiers: iced::keyboard::Modifiers,
    ) -> Option<PeriodicTableMessage> {
        let key_for_match = key.clone();
        if let Some(new_focus) = self.keyboard_state.handle_key(key, modifiers) {
            use iced::keyboard::key::Named;
            match key_for_match {
                iced::keyboard::Key::Named(Named::Enter) => {
                    return Some(PeriodicTableMessage::ElementSelected(new_focus));
                }
                iced::keyboard::Key::Character(c) if c == " " => {
                    return Some(PeriodicTableMessage::ElementSelected(new_focus));
                }
                iced::keyboard::Key::Named(Named::Escape) => {
                    return Some(PeriodicTableMessage::TooltipDismissed);
                }
                _ => {
                    return Some(PeriodicTableMessage::FocusChanged(new_focus));
                }
            }
        }
        None
    }

    pub fn update_tooltip(&mut self) {
        self.tooltip_state.update();
    }

    pub fn set_size(&mut self, width: f32, height: f32) {
        self.container_width = width;
        self.container_height = height;
    }

    fn build_main_table(&self) -> Element<'_, PeriodicTableMessage> {
        let cell_size = PeriodicTableLayout::calculate_cell_size(self.container_width).0;
        let padding = 2.0;

        let mut rows: Vec<Row<'_, PeriodicTableMessage>> = Vec::new();

        for period in 1..=7 {
            let mut row = Row::new().spacing(padding);

            for group in 1..=18 {
                let mut element_z = None;
                for z in 1..=94 {
                    let pos = PeriodicTableLayout::calculate_position(z);
                    if !pos.is_fblock && pos.group == group && pos.period == period {
                        element_z = Some(z);
                        break;
                    }
                }

                if let Some(z) = element_z {
                    let spec = ElementRegistry::get(z).unwrap();
                    let category = get_element_category(z);
                    let pos = PeriodicTableLayout::calculate_position(z);
                    let is_selected = z == self.current_element;
                    let is_focused = z == self.focused_element
                        && self.keyboard_state.context == NavigationContext::MainTable;
                    let is_hovered = self.hover_element == Some(z);

                    let cell = element_cell_button(ElementCellParams {
                        spec,
                        position: pos,
                        category,
                        is_selected,
                        is_focused,
                        is_hovered,
                        hydrogen_mode: self.hydrogen_mode,
                        on_press: Some(PeriodicTableMessage::ElementSelected(z)),
                        on_hydrogen_toggle: if z == 1 {
                            Some(PeriodicTableMessage::HydrogenModeToggled)
                        } else {
                            None
                        },
                    });

                    row = row.push(
                        Container::new(cell)
                            .width(Length::Fixed(cell_size))
                            .height(Length::Fixed(cell_size)),
                    );
                } else {
                    row = row.push(
                        Container::new(Space::new(
                            Length::Fixed(cell_size),
                            Length::Fixed(cell_size),
                        ))
                        .width(Length::Fixed(cell_size))
                        .height(Length::Fixed(cell_size)),
                    );
                }
            }

            rows.push(row);
        }

        let mut col = Column::new().spacing(padding);
        for row in rows {
            col = col.push(row);
        }

        Scrollable::new(col)
            .width(Length::Fill)
            .height(Length::Shrink)
            .into()
    }

    fn build_fblock(&self) -> Element<'_, PeriodicTableMessage> {
        let cell_size = PeriodicTableLayout::calculate_cell_size(self.container_width).0;
        let padding = 2.0;
        let needs_scroll = PeriodicTableLayout::fblock_needs_scroll(self.container_width);

        let mut rows: Vec<Row<'_, PeriodicTableMessage>> = Vec::new();

        // Lanthanides row
        let mut lantanides_row = Row::new().spacing(padding);
        lantanides_row = lantanides_row.push(
            Container::new(
                text("Lanthanides")
                    .size(12)
                    .font(iced::Font::MONOSPACE)
                    .style(iced::theme::Text::Color(CategoryColors::TEXT_SECONDARY)),
            )
            .width(Length::Fixed(100.0))
            .height(Length::Fixed(cell_size))
            .center_x()
            .center_y(),
        );

        for col_idx in 0..14 {
            let z = 58 + col_idx;
            if z <= 71 {
                let spec = ElementRegistry::get(z).unwrap();
                let category = get_element_category(z);
                let pos = PeriodicTableLayout::calculate_position(z);
                let is_selected = z == self.current_element;
                let is_focused = z == self.focused_element
                    && self.keyboard_state.context == NavigationContext::FBlock;
                let is_hovered = self.hover_element == Some(z);

                let cell = element_cell_button(ElementCellParams {
                    spec,
                    position: pos,
                    category,
                    is_selected,
                    is_focused,
                    is_hovered,
                    hydrogen_mode: false,
                    on_press: Some(PeriodicTableMessage::ElementSelected(z)),
                    on_hydrogen_toggle: None,
                });

                lantanides_row = lantanides_row.push(
                    Container::new(cell)
                        .width(Length::Fixed(cell_size))
                        .height(Length::Fixed(cell_size)),
                );
            } else {
                lantanides_row = lantanides_row.push(
                    Container::new(Space::new(
                        Length::Fixed(cell_size),
                        Length::Fixed(cell_size),
                    ))
                    .width(Length::Fixed(cell_size))
                    .height(Length::Fixed(cell_size)),
                );
            }
        }

        rows.push(lantanides_row);

        // Actinides row
        let mut actinides_row = Row::new().spacing(padding);
        actinides_row = actinides_row.push(
            Container::new(
                text("Actinides")
                    .size(12)
                    .font(iced::Font::MONOSPACE)
                    .style(iced::theme::Text::Color(CategoryColors::TEXT_SECONDARY)),
            )
            .width(Length::Fixed(100.0))
            .height(Length::Fixed(cell_size))
            .center_x()
            .center_y(),
        );

        for col_idx in 0..14 {
            let z = 90 + col_idx;
            if z <= 94 {
                let spec = ElementRegistry::get(z).unwrap();
                let category = get_element_category(z);
                let pos = PeriodicTableLayout::calculate_position(z);
                let is_selected = z == self.current_element;
                let is_focused = z == self.focused_element
                    && self.keyboard_state.context == NavigationContext::FBlock;
                let is_hovered = self.hover_element == Some(z);

                let cell = element_cell_button(ElementCellParams {
                    spec,
                    position: pos,
                    category,
                    is_selected,
                    is_focused,
                    is_hovered,
                    hydrogen_mode: false,
                    on_press: Some(PeriodicTableMessage::ElementSelected(z)),
                    on_hydrogen_toggle: None,
                });

                actinides_row = actinides_row.push(
                    Container::new(cell)
                        .width(Length::Fixed(cell_size))
                        .height(Length::Fixed(cell_size)),
                );
            } else {
                actinides_row = actinides_row.push(
                    Container::new(Space::new(
                        Length::Fixed(cell_size),
                        Length::Fixed(cell_size),
                    ))
                    .width(Length::Fixed(cell_size))
                    .height(Length::Fixed(cell_size)),
                );
            }
        }

        rows.push(actinides_row);

        let mut col = Column::new()
            .spacing(12)
            .push(Space::new(Length::Shrink, Length::Fixed(16.0)));
        for row in rows {
            col = col.push(row);
        }

        if needs_scroll {
            Scrollable::new(col)
                .width(Length::Fill)
                .height(Length::Shrink)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Properties::new(),
                ))
                .into()
        } else {
            col.into()
        }
    }

    pub fn view(&self) -> Element<'_, PeriodicTableMessage> {
        let use_compact_legend = self.container_width >= 1200.0;

        let header = header_view(self.current_element, self.hydrogen_mode);
        let main_table = self.build_main_table();
        let fblock = self.build_fblock();
        let legend = if use_compact_legend {
            legend_view_compact()
        } else {
            legend_view()
        };

        let mut content = Column::new()
            .spacing(16)
            .padding(16)
            .width(Length::Fill)
            .height(Length::Fill)
            .push(header)
            .push(main_table)
            .push(fblock)
            .push(legend);

        if self.tooltip_state.visible {
            if let Some(ref content_data) = self.tooltip_state.content {
                let tooltip = tooltip_view(content_data);
                content = content
                    .push(Space::new(Length::Shrink, Length::Fixed(8.0)))
                    .push(tooltip);
            }
        }

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme: &iced::Theme| container::Appearance {
                background: Some(iced::Background::Color(CategoryColors::BACKGROUND)),
                ..Default::default()
            })
            .into()
    }
}

impl Default for PeriodicTableView {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::registry::ElementRegistry;

    #[test]
    fn test_periodic_table_view_creation() {
        let view = PeriodicTableView::new();
        assert_eq!(view.current_element, 1);
        assert_eq!(view.focused_element, 1);
        assert!(view.hydrogen_mode);
        assert_eq!(view.hover_element, None);
    }

    #[test]
    fn test_sync_from_parameter() {
        let mut view = PeriodicTableView::new();
        view.sync_from_parameter(26);
        assert_eq!(view.current_element, 26);
        assert_eq!(view.focused_element, 26);
    }

    #[test]
    fn test_parameter_value() {
        let mut view = PeriodicTableView::new();
        view.current_element = 79;
        assert_eq!(view.parameter_value(), 79);
    }

    #[test]
    fn test_update_element_selected() {
        let mut view = PeriodicTableView::new();
        view.update(PeriodicTableMessage::ElementSelected(6));
        assert_eq!(view.current_element, 6);
        assert!(view.needs_parameter_sync);
    }

    #[test]
    fn test_update_hydrogen_mode_toggle() {
        let mut view = PeriodicTableView::new();
        view.current_element = 1;
        assert!(view.hydrogen_mode);
        view.update(PeriodicTableMessage::HydrogenModeToggled);
        assert!(!view.hydrogen_mode);
        assert!(view.needs_parameter_sync);
    }

    #[test]
    fn test_update_hover() {
        let mut view = PeriodicTableView::new();
        view.update(PeriodicTableMessage::HoverChanged(Some(26)));
        assert_eq!(view.hover_element, Some(26));
        view.update(PeriodicTableMessage::HoverChanged(None));
        assert_eq!(view.hover_element, None);
    }

    #[test]
    fn test_keyboard_navigation_integration() {
        let mut view = PeriodicTableView::new();

        let msg = view.handle_keyboard(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowRight),
            iced::keyboard::Modifiers::empty(),
        );
        assert!(msg.is_some());
        if let Some(PeriodicTableMessage::FocusChanged(z)) = msg {
            assert_eq!(z, 2);
        }

        let msg = view.handle_keyboard(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Enter),
            iced::keyboard::Modifiers::empty(),
        );
        assert!(msg.is_some());
        if let Some(PeriodicTableMessage::ElementSelected(z)) = msg {
            assert_eq!(z, 2);
        }
    }

    #[test]
    fn test_responsive_size() {
        let mut view = PeriodicTableView::new();
        view.set_size(800.0, 600.0);
        assert_eq!(view.container_width, 800.0);
        view.set_size(1200.0, 800.0);
        assert_eq!(view.container_width, 1200.0);
    }

    #[test]
    fn test_all_elements_in_main_table() {
        let mut found = std::collections::HashSet::new();
        for period in 1..=7 {
            for group in 1..=18 {
                for z in 1..=94 {
                    let pos = PeriodicTableLayout::calculate_position(z);
                    if !pos.is_fblock && pos.group == group && pos.period == period {
                        found.insert(z);
                        break;
                    }
                }
            }
        }

        let fblock_elements: std::collections::HashSet<u8> = (58..=71).chain(90..=94).collect();
        for z in 1..=94 {
            if !fblock_elements.contains(&z) {
                assert!(
                    found.contains(&z),
                    "Element Z={} not found in main table",
                    z
                );
            }
        }
    }

    #[test]
    fn test_fblock_elements() {
        for col in 0..14 {
            let z = 58 + col;
            let pos = PeriodicTableLayout::calculate_position(z);
            assert!(pos.is_fblock);
            assert_eq!(pos.fblock_row, Some(0));
            assert_eq!(pos.fblock_col, Some(col));
        }

        for col in 0..5 {
            let z = 90 + col;
            let pos = PeriodicTableLayout::calculate_position(z);
            assert!(pos.is_fblock);
            assert_eq!(pos.fblock_row, Some(1));
            assert_eq!(pos.fblock_col, Some(col));
        }
    }
}
