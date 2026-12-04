use crate::core::engine::EngineKind;
use crate::core::engine_factory::engine_for_category;
use crate::elements::factory::ElementCategory as FactoryElementCategory;
use crate::elements::registry::ElementRegistry;
use crate::ui::periodic_table::colors::CategoryColors;
use iced::{
    widget::{column, container, row, text, Column, Container, Row},
    Color, Element, Length, Point, Rectangle,
};

/// Tooltip content for an element
#[derive(Debug, Clone)]
pub struct TooltipContent {
    pub name: &'static str,
    pub symbol: &'static str,
    pub atomic_number: u8,
    pub category: FactoryElementCategory,
    pub engine_type: EngineKind,
    pub signature_fx: &'static str,
}

impl TooltipContent {
    pub fn from_atomic_number(z: u8) -> Option<Self> {
        let spec = ElementRegistry::get(z)?;
        let category = crate::elements::factory::get_element_category(z);
        let engine_type = engine_for_category(category);

        Some(Self {
            name: spec.name,
            symbol: spec.symbol,
            atomic_number: spec.atomic_number,
            category,
            engine_type,
            signature_fx: spec.signature_fx,
        })
    }
}

/// Tooltip state for hover handling
#[derive(Debug, Clone, Default)]
pub struct TooltipState {
    pub visible: bool,
    pub content: Option<TooltipContent>,
    pub position: Point,
    pub delay_timer: Option<std::time::Instant>,
    pub hover_element: Option<u8>,
}

impl TooltipState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start_hover(&mut self, element: u8, position: Point) {
        if self.hover_element == Some(element) && self.visible {
            return;
        }
        self.hover_element = Some(element);
        self.position = position;
        self.delay_timer = Some(std::time::Instant::now());
        self.visible = false;
        self.content = None;
    }

    pub fn update(&mut self) {
        if let Some(timer) = self.delay_timer {
            if timer.elapsed().as_millis() >= 300 {
                if let Some(z) = self.hover_element {
                    self.content = TooltipContent::from_atomic_number(z);
                    self.visible = true;
                }
                self.delay_timer = None;
            }
        }
    }

    pub fn cancel(&mut self) {
        self.hover_element = None;
        self.delay_timer = None;
        self.visible = false;
        self.content = None;
    }

    pub fn dismiss(&mut self) {
        self.visible = false;
        self.content = None;
    }
}

pub fn calculate_tooltip_position(
    cursor: Point,
    tooltip_size: iced::Size,
    viewport: Rectangle,
) -> Point {
    let mut x = cursor.x + 16.0;
    let mut y = cursor.y + 16.0;

    if x + tooltip_size.width > viewport.width {
        x = cursor.x - tooltip_size.width - 16.0;
    }

    if y + tooltip_size.height > viewport.height {
        y = cursor.y - tooltip_size.height - 16.0;
    }

    x = x.clamp(8.0, viewport.width - tooltip_size.width - 8.0);
    y = y.clamp(8.0, viewport.height - tooltip_size.height - 8.0);

    Point::new(x, y)
}

pub fn tooltip_view<'a, Message>(
    content: &TooltipContent,
) -> Element<'a, Message, iced::Theme, iced::Renderer>
where
    Message: Clone + 'static,
{
    let category_color = CategoryColors::for_category(content.category);

    let mut col = Column::new().spacing(4).padding(12).width(Length::Shrink);

    col = col.push(
        Row::new()
            .spacing(8)
            .push(
                text(format!("{} {}", content.atomic_number, content.symbol))
                    .size(16)
                    .font(iced::Font::MONOSPACE)
                    .style(iced::theme::Text::Color(category_color)),
            )
            .push(
                text(content.name)
                    .size(16)
                    .font(iced::Font::MONOSPACE)
                    .style(iced::theme::Text::Color(CategoryColors::TEXT_PRIMARY)),
            ),
    );

    col = col.push(
        Row::new()
            .spacing(6)
            .push(
                Container::new(text("").size(1))
                    .width(Length::Fixed(12.0))
                    .height(Length::Fixed(12.0))
                    .style(move |_theme: &iced::Theme| container::Appearance {
                        background: Some(iced::Background::Color(category_color)),
                        border: iced::Border {
                            color: CategoryColors::BORDER_LIGHT,
                            width: 1.0,
                            radius: 2.0.into(),
                        },
                        ..Default::default()
                    }),
            )
            .push(
                text(format!("{:?}", content.category))
                    .size(12)
                    .style(iced::theme::Text::Color(CategoryColors::TEXT_SECONDARY)),
            ),
    );

    col = col.push(
        Row::new()
            .spacing(6)
            .push(
                text("Engine:")
                    .size(12)
                    .style(iced::theme::Text::Color(CategoryColors::TEXT_SECONDARY)),
            )
            .push(
                text(format!("{:?}", content.engine_type))
                    .size(12)
                    .font(iced::Font::MONOSPACE)
                    .style(iced::theme::Text::Color(CategoryColors::TEXT_PRIMARY)),
            ),
    );

    col = col.push(
        Row::new()
            .spacing(6)
            .push(
                text("FX:")
                    .size(12)
                    .style(iced::theme::Text::Color(CategoryColors::TEXT_SECONDARY)),
            )
            .push(
                text(content.signature_fx)
                    .size(12)
                    .style(iced::theme::Text::Color(CategoryColors::TEXT_PRIMARY)),
            ),
    );

    Container::new(col)
        .width(Length::Shrink)
        .style(|_theme: &iced::Theme| container::Appearance {
            background: Some(iced::Background::Color(Color::from_rgba(
                0.15, 0.15, 0.15, 0.98,
            ))),
            border: iced::Border {
                color: CategoryColors::BORDER_LIGHT,
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: iced::Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.5),
                offset: iced::Vector::new(0.0, 4.0),
                blur_radius: 12.0,
            },
            ..Default::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::engine::EngineKind;
    use crate::core::engine_factory::engine_for_category;
    use crate::elements::factory::ElementCategory as FactoryElementCategory;
    use crate::elements::registry::ElementRegistry;

    #[test]
    fn test_tooltip_content_iron() {
        let content = TooltipContent::from_atomic_number(26).unwrap();
        assert_eq!(content.name, "Iron");
        assert_eq!(content.symbol, "Fe");
        assert_eq!(content.atomic_number, 26);
        assert_eq!(content.category, FactoryElementCategory::TransitionMetal);
        assert_eq!(content.engine_type, EngineKind::Subtractive);
        assert_eq!(content.signature_fx, "Distortion, convolution reverb");
    }

    #[test]
    fn test_tooltip_content_hydrogen() {
        let content = TooltipContent::from_atomic_number(1).unwrap();
        assert_eq!(content.name, "Hydrogen");
        assert_eq!(content.symbol, "H");
        assert_eq!(content.atomic_number, 1);
        assert_eq!(content.category, FactoryElementCategory::AlkaliMetal);
        assert_eq!(content.engine_type, EngineKind::Subtractive);
    }

    #[test]
    fn test_tooltip_content_cerium() {
        let content = TooltipContent::from_atomic_number(58).unwrap();
        assert_eq!(content.name, "Cerium");
        assert_eq!(content.symbol, "Ce");
        assert_eq!(content.atomic_number, 58);
        assert_eq!(content.category, FactoryElementCategory::Lanthanide);
        assert_eq!(content.engine_type, EngineKind::FM);
    }

    #[test]
    fn test_tooltip_content_plutonium() {
        let content = TooltipContent::from_atomic_number(94).unwrap();
        assert_eq!(content.name, "Plutonium");
        assert_eq!(content.symbol, "Pu");
        assert_eq!(content.atomic_number, 94);
        assert_eq!(content.category, FactoryElementCategory::Actinide);
        assert_eq!(content.engine_type, EngineKind::Granular);
    }

    #[test]
    fn test_tooltip_content_all_elements() {
        for z in 1..=94 {
            let content = TooltipContent::from_atomic_number(z);
            assert!(content.is_some(), "Missing tooltip for Z={}", z);
            let c = content.unwrap();
            assert_eq!(c.atomic_number, z);
            assert!(!c.name.is_empty());
            assert!(!c.symbol.is_empty());
            assert!(!c.signature_fx.is_empty());
        }
    }

    #[test]
    fn test_tooltip_state_transitions() {
        let mut state = TooltipState::new();
        let pos = Point::new(100.0, 100.0);

        state.start_hover(26, pos);
        assert_eq!(state.hover_element, Some(26));
        assert!(!state.visible);
        assert!(state.delay_timer.is_some());

        state.update();
        assert!(!state.visible);

        state.cancel();
        assert!(!state.visible);
        assert!(state.hover_element.is_none());
    }

    #[test]
    fn test_calculate_tooltip_position() {
        let viewport = Rectangle::new(Point::ORIGIN, iced::Size::new(800.0, 600.0));
        let tooltip_size = iced::Size::new(200.0, 100.0);

        let pos = calculate_tooltip_position(Point::new(100.0, 100.0), tooltip_size, viewport);
        assert_eq!(pos.x, 116.0);
        assert_eq!(pos.y, 116.0);

        let pos = calculate_tooltip_position(Point::new(700.0, 100.0), tooltip_size, viewport);
        assert!(pos.x < 700.0);

        let pos = calculate_tooltip_position(Point::new(100.0, 550.0), tooltip_size, viewport);
        assert!(pos.y < 550.0);

        let pos = calculate_tooltip_position(Point::new(750.0, 550.0), tooltip_size, viewport);
        assert!(pos.x < 750.0);
        assert!(pos.y < 550.0);
    }
}
