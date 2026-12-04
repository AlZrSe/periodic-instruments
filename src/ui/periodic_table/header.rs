use crate::elements::factory::get_element_category;
use crate::elements::registry::ElementRegistry;
use crate::ui::periodic_table::colors::CategoryColors;
use iced::{
    widget::{container, row, text, Container, Row, Text},
    Color, Element, Length,
};

/// Build the header as an iced Element
pub fn header_view<'a, Message>(
    current_element: u8,
    hydrogen_mode: bool,
) -> Element<'a, Message, iced::Theme, iced::Renderer>
where
    Message: Clone + 'static,
{
    let spec =
        ElementRegistry::get(current_element).unwrap_or_else(|| ElementRegistry::get(1).unwrap());
    let category = get_element_category(current_element);
    let category_color = CategoryColors::for_category(category);

    let main_text = format!("{} ({}) — {}", spec.name, spec.symbol, spec.atomic_number);

    let mut content = Row::new().spacing(16).padding(12).width(Length::Fill);

    let color_bar = Container::new(text("").size(1))
        .width(Length::Fixed(4.0))
        .height(Length::Fixed(36.0))
        .style(move |_theme: &iced::Theme| container::Appearance {
            background: Some(iced::Background::Color(category_color)),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 2.0.into(),
            },
            ..Default::default()
        });

    content = content.push(color_bar);

    let info_column = iced::widget::Column::new()
        .spacing(2)
        .push(
            text(main_text)
                .size(20)
                .font(iced::Font::MONOSPACE)
                .style(iced::theme::Text::Color(CategoryColors::TEXT_PRIMARY)),
        )
        .push(
            text(spec.sound_description)
                .size(11)
                .style(iced::theme::Text::Color(CategoryColors::TEXT_SECONDARY)),
        );

    content = content.push(info_column);

    if spec.atomic_number == 1 {
        let mode_text = if hydrogen_mode {
            "Alkali Mode"
        } else {
            "Halogen Mode"
        };
        let mode_color = if hydrogen_mode {
            Color::from_rgb(0.0, 0.7, 0.0)
        } else {
            Color::from_rgb(0.9, 0.3, 0.3)
        };

        let mode_indicator = Container::new(
            Row::new()
                .spacing(6)
                .push(
                    text(if hydrogen_mode { "⬤" } else { "◯" })
                        .size(14)
                        .style(iced::theme::Text::Color(mode_color)),
                )
                .push(
                    text(mode_text)
                        .size(12)
                        .font(iced::Font::MONOSPACE)
                        .style(iced::theme::Text::Color(mode_color)),
                ),
        )
        .padding(6)
        .style(move |_theme: &iced::Theme| container::Appearance {
            background: Some(iced::Background::Color(Color::from_rgba(
                mode_color.r,
                mode_color.g,
                mode_color.b,
                0.15,
            ))),
            border: iced::Border {
                color: mode_color,
                width: 1.0,
                radius: 4.0.into(),
            },
            ..Default::default()
        });

        content = content
            .push(iced::widget::horizontal_space())
            .push(mode_indicator);
    } else {
        content = content.push(iced::widget::horizontal_space()).push(
            Container::new(
                text(format!("{:?}", category))
                    .size(12)
                    .font(iced::Font::MONOSPACE)
                    .style(iced::theme::Text::Color(CategoryColors::TEXT_SECONDARY)),
            )
            .padding(6)
            .style(|_theme: &iced::Theme| container::Appearance {
                background: Some(iced::Background::Color(Color::from_rgba(
                    0.2, 0.2, 0.2, 0.8,
                ))),
                border: iced::Border {
                    color: CategoryColors::BORDER_DEFAULT,
                    width: 1.0,
                    radius: 4.0.into(),
                },
                ..Default::default()
            }),
        );
    }

    Container::new(content)
        .width(Length::Fill)
        .height(Length::Fixed(60.0))
        .style(|_theme: &iced::Theme| container::Appearance {
            background: Some(iced::Background::Color(Color::from_rgba(
                0.12, 0.12, 0.12, 0.95,
            ))),
            border: iced::Border {
                color: CategoryColors::BORDER_DEFAULT,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::registry::ElementRegistry;

    #[test]
    fn test_header_content_hydrogen() {
        let spec = ElementRegistry::get(1).unwrap();
        assert_eq!(spec.symbol, "H");
        assert_eq!(spec.name, "Hydrogen");
        assert_eq!(spec.atomic_number, 1);
        assert!(spec.dual_mode);
    }

    #[test]
    fn test_header_content_iron() {
        let spec = ElementRegistry::get(26).unwrap();
        assert_eq!(spec.symbol, "Fe");
        assert_eq!(spec.name, "Iron");
        assert_eq!(spec.atomic_number, 26);
        assert!(!spec.dual_mode);
    }

    #[test]
    fn test_header_format() {
        let spec = ElementRegistry::get(79).unwrap();
        let formatted = format!("{} ({}) — {}", spec.name, spec.symbol, spec.atomic_number);
        assert_eq!(formatted, "Gold (Au) — 79");
    }

    #[test]
    fn test_category_for_element() {
        use crate::elements::factory::get_element_category;
        use crate::elements::factory::ElementCategory as FactoryElementCategory;

        assert_eq!(get_element_category(1), FactoryElementCategory::AlkaliMetal);
        assert_eq!(
            get_element_category(26),
            FactoryElementCategory::TransitionMetal
        );
        assert_eq!(
            get_element_category(79),
            FactoryElementCategory::TransitionMetal
        );
        assert_eq!(get_element_category(58), FactoryElementCategory::Lanthanide);
        assert_eq!(get_element_category(94), FactoryElementCategory::Actinide);
    }

    #[test]
    fn test_header_view_creation() {
        let _header: Element<()> = header_view(26, true);
        let _header: Element<()> = header_view(26, false);
        let _header: Element<()> = header_view(1, true);
        let _header: Element<()> = header_view(1, false);
        let _header: Element<()> = header_view(79, true);
    }
}
