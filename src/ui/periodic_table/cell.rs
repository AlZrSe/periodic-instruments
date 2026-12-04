use crate::elements::factory::ElementCategory as FactoryElementCategory;
use crate::elements::spec::ElementSpec;
use crate::ui::periodic_table::colors::CategoryColors;
use crate::ui::periodic_table::layout::ElementPosition;
use iced::{
    widget::{container, mouse_area, text, Container, MouseArea},
    Border, Color, Element, Length, Shadow, Theme,
};

/// Parameters for building an element cell
#[derive(Debug, Clone)]
pub struct ElementCellParams<'a, Message> {
    pub spec: &'a ElementSpec,
    pub position: ElementPosition,
    pub category: FactoryElementCategory,
    pub is_selected: bool,
    pub is_focused: bool,
    pub is_hovered: bool,
    pub hydrogen_mode: bool,
    pub on_press: Option<Message>,
    pub on_hydrogen_toggle: Option<Message>,
}

/// Build an element cell using mouse_area for interaction
pub fn element_cell_button<'a, Message>(
    params: ElementCellParams<'a, Message>,
) -> Element<'a, Message, Theme, iced::Renderer>
where
    Message: Clone + 'static,
{
    let ElementCellParams {
        spec,
        position: _position,
        category,
        is_selected,
        is_focused,
        is_hovered,
        hydrogen_mode,
        on_press,
        on_hydrogen_toggle: _on_hydrogen_toggle,
    } = params;

    let bg_color = CategoryColors::light_variant(category);
    let border_color = CategoryColors::dark_variant(category);

    // Determine colors based on state
    let (background, border_color_final, border_width, shadow) = if is_selected {
        (
            bg_color,
            CategoryColors::SELECTION_ACCENT,
            3.0,
            Shadow {
                color: CategoryColors::SELECTION_GLOW,
                offset: iced::Vector::new(0.0, 0.0),
                blur_radius: 8.0,
            },
        )
    } else if is_focused {
        (
            bg_color,
            CategoryColors::FOCUS_ACCENT,
            2.0,
            Shadow::default(),
        )
    } else if is_hovered {
        (
            Color {
                r: (bg_color.r + CategoryColors::HOVER_ACCENT.r) * 0.5,
                g: (bg_color.g + CategoryColors::HOVER_ACCENT.g) * 0.5,
                b: (bg_color.b + CategoryColors::HOVER_ACCENT.b) * 0.5,
                a: bg_color.a,
            },
            CategoryColors::HOVER_ACCENT,
            2.0,
            Shadow::default(),
        )
    } else {
        (bg_color, border_color, 1.0, Shadow::default())
    };

    let content = iced::widget::Column::new()
        .spacing(2)
        .width(Length::Fill)
        .height(Length::Fill)
        .push(
            iced::widget::Row::new()
                .spacing(4)
                .width(Length::Fill)
                .push(
                    text(spec.atomic_number.to_string())
                        .size(10)
                        .font(iced::Font::MONOSPACE)
                        .style(iced::theme::Text::Color(CategoryColors::TEXT_SECONDARY)),
                )
                .push(iced::widget::horizontal_space())
                .push(if spec.atomic_number == 1 {
                    text(if hydrogen_mode { "⬤" } else { "◯" }).size(10).style(
                        iced::theme::Text::Color(if hydrogen_mode {
                            Color::from_rgb(0.0, 0.8, 0.0)
                        } else {
                            Color::from_rgb(0.8, 0.0, 0.0)
                        }),
                    )
                } else {
                    text("").size(10)
                }),
        )
        .push(iced::widget::vertical_space())
        .push(
            text(spec.symbol)
                .size(22)
                .font(iced::Font::MONOSPACE)
                .style(iced::theme::Text::Color(CategoryColors::TEXT_PRIMARY)),
        )
        .push(iced::widget::vertical_space());

    let cell_container = Container::new(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme: &Theme| container::Appearance {
            background: Some(iced::Background::Color(background)),
            border: Border {
                color: border_color_final,
                width: border_width,
                radius: 4.0.into(),
            },
            shadow,
            ..Default::default()
        });

    let mouse_area = MouseArea::new(cell_container);

    let mouse_area = if let Some(msg) = on_press {
        mouse_area.on_press(msg)
    } else {
        mouse_area
    };

    Container::new(mouse_area)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::registry::ElementRegistry;

    #[test]
    fn test_element_spec_retrieval() {
        let h = ElementRegistry::get(1).unwrap();
        assert_eq!(h.symbol, "H");
        assert_eq!(h.name, "Hydrogen");
        assert!(h.dual_mode);

        let fe = ElementRegistry::get(26).unwrap();
        assert_eq!(fe.symbol, "Fe");
        assert_eq!(fe.name, "Iron");
        assert!(!fe.dual_mode);
    }
}
