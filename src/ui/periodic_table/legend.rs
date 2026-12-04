use crate::ui::periodic_table::colors::CategoryColors;
use iced::{
    widget::{column, container, row, text, Column, Container, Row},
    Color, Element, Length,
};

/// Build the legend as an iced Element (vertical layout)
pub fn legend_view<'a, Message>() -> Element<'a, Message, iced::Theme, iced::Renderer>
where
    Message: Clone + 'static,
{
    let categories = CategoryColors::all_categories();

    let mut col = Column::new().spacing(8).padding(12).width(Length::Fill);

    col = col.push(
        text("Element Categories")
            .size(14)
            .font(iced::Font::MONOSPACE)
            .style(iced::theme::Text::Color(CategoryColors::TEXT_PRIMARY)),
    );

    let mut row = Row::new().spacing(16).width(Length::Fill);

    for (i, (_, color, name)) in categories.iter().enumerate() {
        let color_val = *color;
        let swatch = Container::new(text("").size(1))
            .width(Length::Fixed(24.0))
            .height(Length::Fixed(24.0))
            .style(move |_theme: &iced::Theme| container::Appearance {
                background: Some(iced::Background::Color(color_val)),
                border: iced::Border {
                    color: CategoryColors::BORDER_LIGHT,
                    width: 1.0,
                    radius: 4.0.into(),
                },
                ..Default::default()
            });

        let entry = Row::new().spacing(8).push(swatch).push(
            text(*name)
                .size(12)
                .style(iced::theme::Text::Color(CategoryColors::TEXT_PRIMARY)),
        );

        row = row.push(entry);

        if i % 2 == 1 || i == categories.len() - 1 {
            col = col.push(row);
            row = Row::new().spacing(16).width(Length::Fill);
        }
    }

    Container::new(col)
        .width(Length::Fill)
        .style(|_theme: &iced::Theme| container::Appearance {
            background: Some(iced::Background::Color(Color::from_rgba(
                0.1, 0.1, 0.1, 0.8,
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

/// Compact horizontal legend for wide layouts
pub fn legend_view_compact<'a, Message>() -> Element<'a, Message, iced::Theme, iced::Renderer>
where
    Message: Clone + 'static,
{
    let categories = CategoryColors::all_categories();

    let mut row = Row::new().spacing(16).padding(8).width(Length::Fill);

    row = row.push(
        text("Categories:")
            .size(12)
            .font(iced::Font::MONOSPACE)
            .style(iced::theme::Text::Color(CategoryColors::TEXT_SECONDARY)),
    );

    for (_, color, name) in categories {
        let color_val = color;
        let swatch = Container::new(text("").size(1))
            .width(Length::Fixed(16.0))
            .height(Length::Fixed(16.0))
            .style(move |_theme: &iced::Theme| container::Appearance {
                background: Some(iced::Background::Color(color_val)),
                border: iced::Border {
                    color: CategoryColors::BORDER_LIGHT,
                    width: 1.0,
                    radius: 3.0.into(),
                },
                ..Default::default()
            });

        let entry = Row::new().spacing(4).push(swatch).push(
            text(name)
                .size(11)
                .style(iced::theme::Text::Color(CategoryColors::TEXT_PRIMARY)),
        );

        row = row.push(entry);
    }

    Container::new(row)
        .width(Length::Fill)
        .style(|_theme: &iced::Theme| container::Appearance {
            background: Some(iced::Background::Color(Color::from_rgba(
                0.1, 0.1, 0.1, 0.8,
            ))),
            border: iced::Border {
                color: CategoryColors::BORDER_DEFAULT,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..Default::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::factory::ElementCategory as FactoryElementCategory;
    use crate::ui::periodic_table::colors::CategoryColors;

    #[test]
    fn test_all_categories_present() {
        let categories = CategoryColors::all_categories();
        assert_eq!(categories.len(), 10);

        let expected_categories = [
            FactoryElementCategory::AlkaliMetal,
            FactoryElementCategory::AlkalineEarthMetal,
            FactoryElementCategory::TransitionMetal,
            FactoryElementCategory::PostTransitionMetal,
            FactoryElementCategory::Metalloid,
            FactoryElementCategory::Nonmetal,
            FactoryElementCategory::Halogen,
            FactoryElementCategory::NobleGas,
            FactoryElementCategory::Lanthanide,
            FactoryElementCategory::Actinide,
        ];

        for (i, expected) in expected_categories.iter().enumerate() {
            assert_eq!(categories[i].0, *expected);
            assert!(!categories[i].2.is_empty());
        }
    }

    #[test]
    fn test_category_colors_match_factory() {
        use crate::elements::factory::get_element_category;

        let test_cases = [
            (1, FactoryElementCategory::AlkaliMetal),
            (4, FactoryElementCategory::AlkalineEarthMetal),
            (21, FactoryElementCategory::TransitionMetal),
            (13, FactoryElementCategory::PostTransitionMetal),
            (5, FactoryElementCategory::Metalloid),
            (6, FactoryElementCategory::Nonmetal),
            (9, FactoryElementCategory::Halogen),
            (2, FactoryElementCategory::NobleGas),
            (58, FactoryElementCategory::Lanthanide),
            (90, FactoryElementCategory::Actinide),
        ];

        for (z, expected_category) in test_cases {
            let actual_category = get_element_category(z);
            assert_eq!(
                actual_category, expected_category,
                "Z={} category mismatch",
                z
            );

            let color = CategoryColors::for_category(expected_category);
            assert!(
                color.r > 0.0 || color.g > 0.0 || color.b > 0.0,
                "Color is black for {:?}",
                expected_category
            );
        }
    }

    #[test]
    fn test_legend_colors_match_cells() {
        let categories = CategoryColors::all_categories();

        for (category, legend_color, _) in categories {
            let cell_color = CategoryColors::for_category(category);
            assert_eq!(
                legend_color, cell_color,
                "Legend color mismatch for {:?}",
                category
            );
        }
    }
}
