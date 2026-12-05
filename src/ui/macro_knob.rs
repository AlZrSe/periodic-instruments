//! Custom macro knob widget for the editor
//!
//! Uses iced's slider with custom styling to create a knob-like control.

use iced::widget::{container, slider, text, Column, Container, Row, Space, Text};
use iced::{Alignment, Color, Element, Length, Pixels};

/// A macro knob control using a vertical slider
pub struct MacroKnob {
    label: String,
    param_index: usize,
    value: f32, // Normalized 0.0-1.0
    min: f32,
    max: f32,
    display_format: Option<Box<dyn Fn(f32) -> String + Send + Sync>>,
}

impl MacroKnob {
    pub fn new(label: &str, param_index: usize) -> Self {
        Self {
            label: label.to_string(),
            param_index,
            value: 0.5,
            min: 0.0,
            max: 1.0,
            display_format: None,
        }
    }

    pub fn set_value(&mut self, value: f32) {
        self.value = value.clamp(self.min, self.max);
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn set_range(&mut self, min: f32, max: f32) {
        self.min = min;
        self.max = max;
        self.value = self.value.clamp(min, max);
    }

    pub fn set_display_format<F>(&mut self, f: F)
    where
        F: Fn(f32) -> String + Send + Sync + 'static,
    {
        self.display_format = Some(Box::new(f));
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn param_index(&self) -> usize {
        self.param_index
    }

    /// Render the knob as an iced element using a vertical slider
    pub fn view(&self) -> Element<'_, f32> {
        let value_display = if let Some(fmt) = &self.display_format {
            fmt(self.value)
        } else {
            format!("{:.0}%", self.value * 100.0)
        };

        Container::new(
            Column::new()
                .spacing(8)
                .width(Length::Fixed(120.0))
                .align_items(Alignment::Center)
                .push(
                    text(&self.label)
                        .size(14)
                        .style(Color::from_rgb8(200, 200, 210)),
                )
                .push(
                    Container::new(
                        text(value_display)
                            .size(16)
                            .style(Color::from_rgb8(240, 240, 240)),
                    )
                    .width(Length::Fixed(80.0))
                    .center_x(),
                )
                .push(
                    slider(self.min..=self.max, self.value, |v| v)
                        .width(Length::Fixed(60.0))
                        .height(Pixels(100.0)),
                ),
        )
        .width(Length::Fixed(120.0))
        .height(Length::Fixed(160.0))
        .center_x()
        .into()
    }
}
