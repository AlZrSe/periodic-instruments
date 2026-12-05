//! Editor state management

use crate::ui::editor::{EditorFlags, DEFAULT_HEIGHT, DEFAULT_WIDTH};
use crate::ui::macro_knob::MacroKnob;
use crate::ui::message::EditorMessage;
use crate::ui::param_sync::ParamSync;
use crate::ui::periodic_table::PeriodicTableView;
use crate::ui::screen::{EditorScreen, NavigationStack};
use iced::widget::{
    button, column, container, row, scrollable, slider, text, Column, Container, Row, Scrollable,
    Space,
};
use iced::{
    window, Alignment, Application, Command, Element, Length, Settings, Subscription, Theme,
};
use nice_plug::context::gui::GuiContext;
use nice_plug::prelude::ParentWindowHandle;
use std::sync::Arc;
use std::time::Instant;

/// Main editor state for the iced-based plugin GUI
pub struct EditorState {
    // Core UI components
    periodic_table: PeriodicTableView,
    macro_knobs: [MacroKnob; 4],
    master_gain_knob: MacroKnob,

    // Navigation
    current_screen: EditorScreen,
    nav_stack: NavigationStack,

    // Parameter synchronization
    param_sync: ParamSync,

    // Runtime state
    gui_context: GuiContext,
    parameter_values: Arc<crate::plugin::parameters::ParameterValues>,
    param_sender: crossbeam_channel::Sender<crate::plugin::processor::ParamEvent>,
    parent_window: Option<ParentWindowHandle>,

    // Window state
    width: u32,
    height: u32,
    renderer_ready: bool,
    renderer_failed: bool,
    init_time: Instant,

    // Dirty flags for optimization
    needs_param_sync: bool,
    last_element_sync: u8,
    last_macro_sync: [f32; 4],
    last_gain_sync: f32,
}

impl EditorState {
    /// Create new editor state from startup flags
    pub fn new(flags: EditorFlags) -> Self {
        let macro_knobs = [
            MacroKnob::new("Mass", 0),
            MacroKnob::new("Reactivity", 1),
            MacroKnob::new("State", 2),
            MacroKnob::new("Radiance", 3),
        ];

        let mut master_gain_knob = MacroKnob::new("Gain", 4);
        master_gain_knob.set_range(0.0, 1.0); // Normalized 0-1 (maps to 0-2 linear)
        master_gain_knob.set_display_format(|v| {
            if v <= 0.0 {
                "-∞ dB".to_string()
            } else {
                let linear = v * 2.0;
                let db = 20.0 * linear.log10();
                format!("{:.1} dB", db)
            }
        });

        Self {
            periodic_table: PeriodicTableView::new(),
            macro_knobs,
            master_gain_knob,
            current_screen: EditorScreen::PeriodicTable,
            nav_stack: NavigationStack::new(),
            param_sync: ParamSync::new(),
            gui_context: flags.gui_context,
            parameter_values: flags.parameter_values,
            param_sender: flags.param_sender,
            parent_window: flags.parent_window,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            renderer_ready: false,
            renderer_failed: false,
            init_time: Instant::now(),
            needs_param_sync: false,
            last_element_sync: 1,
            last_macro_sync: [0.5, 0.5, 0.5, 0.5],
            last_gain_sync: 0.5,
        }
    }

    /// Run the iced application
    pub fn run(settings: Settings<EditorFlags>) -> Result<(), Box<dyn std::error::Error>> {
        <Self as Application>::run(settings).map_err(|e| Box::new(e) as Box<dyn std::error::Error>)
    }

    /// Initialize parameter values from host
    pub fn init_from_host(&mut self) {
        // Sync element selector
        let element = self.parameter_values.element_id();
        self.periodic_table.sync_from_parameter(element);
        self.last_element_sync = element;

        // Sync macro knobs
        let macros = self.parameter_values.macro_values();
        for (i, knob) in self.macro_knobs.iter_mut().enumerate() {
            knob.set_value(macros[i]);
            self.last_macro_sync[i] = macros[i];
        }

        // Sync master gain
        let gain_normalized = self.parameter_values.get_parameter(0) * 0.5; // MasterGain index 0
        self.master_gain_knob.set_value(gain_normalized);
        self.last_gain_sync = gain_normalized;

        self.needs_param_sync = false;
    }

    /// Update periodic table size
    pub fn update_table_size(&mut self, width: f32, height: f32) {
        self.periodic_table.set_size(width, height);
    }

    /// Handle parameter change from host (DAW automation)
    pub fn handle_host_param_change(&mut self, index: usize, normalized_value: f32) {
        use crate::plugin::parameters::ParameterId;

        match ParameterId::from_index(index) {
            Some(ParameterId::ElementSelector) => {
                let element = ((normalized_value * 93.0).round().clamp(0.0, 93.0) as u8) + 1;
                if element != self.last_element_sync {
                    self.periodic_table.sync_from_parameter(element);
                    self.last_element_sync = element;
                    self.needs_param_sync = true;
                }
            }
            Some(ParameterId::MasterGain) => {
                let gain_norm = normalized_value * 0.5; // Host stores 0-2, normalize to 0-1
                if (gain_norm - self.last_gain_sync).abs() > 0.001 {
                    self.master_gain_knob.set_value(gain_norm);
                    self.last_gain_sync = gain_norm;
                }
            }
            Some(ParameterId::Mass) => {
                if (normalized_value - self.last_macro_sync[0]).abs() > 0.001 {
                    self.macro_knobs[0].set_value(normalized_value);
                    self.last_macro_sync[0] = normalized_value;
                }
            }
            Some(ParameterId::Reactivity) => {
                if (normalized_value - self.last_macro_sync[1]).abs() > 0.001 {
                    self.macro_knobs[1].set_value(normalized_value);
                    self.last_macro_sync[1] = normalized_value;
                }
            }
            Some(ParameterId::State) => {
                if (normalized_value - self.last_macro_sync[2]).abs() > 0.001 {
                    self.macro_knobs[2].set_value(normalized_value);
                    self.last_macro_sync[2] = normalized_value;
                }
            }
            Some(ParameterId::Radiance) => {
                if (normalized_value - self.last_macro_sync[3]).abs() > 0.001 {
                    self.macro_knobs[3].set_value(normalized_value);
                    self.last_macro_sync[3] = normalized_value;
                }
            }
            None => {}
        }
    }

    /// Send parameter change to host (UI → Host)
    fn send_param_to_host(&self, index: usize, normalized_value: f32) {
        // Use ParamSetter to update host parameter
        // Note: param_setter().set_parameter takes a parameter reference and value
        // For simplicity, we use the parameter index directly
        let _ =
            self.param_sender
                .try_send(crate::plugin::processor::ParamEvent::ParameterChanged {
                    index,
                    value: normalized_value,
                });
    }

    /// Send element change to host
    fn send_element_to_host(&self, element: u8) {
        let normalized = (element as f32 - 1.0) / 93.0;
        self.send_param_to_host(1, normalized); // ElementSelector index 1

        // Send element changed event
        let _ = self
            .param_sender
            .try_send(crate::plugin::processor::ParamEvent::ElementChanged {
                old: self.last_element_sync,
                new: element,
            });
    }

    /// View for Periodic Table screen
    fn view_periodic_table(&self) -> Element<'_, EditorMessage> {
        // Left panel: Periodic table
        let table_view = self.periodic_table.view().map(EditorMessage::PeriodicTable);

        // Right panel: Macro knobs and Master Gain
        let controls = self.view_controls();

        // Main layout: table on left, controls on right
        let main_content = Row::new()
            .spacing(16)
            .padding(16)
            .width(Length::Fill)
            .height(Length::Fill)
            .push(
                Container::new(table_view)
                    .width(Length::FillPortion(3))
                    .height(Length::Fill),
            )
            .push(
                Container::new(controls)
                    .width(Length::FillPortion(1))
                    .height(Length::Fill)
                    .style(|_theme: &Theme| container::Appearance {
                        background: Some(iced::Background::Color(
                            crate::ui::periodic_table::colors::CategoryColors::PANEL_BACKGROUND,
                        )),
                        border: iced::Border {
                            color: crate::ui::periodic_table::colors::CategoryColors::BORDER,
                            width: 1.0,
                            radius: 8.0.into(),
                        },
                        ..Default::default()
                    })
                    .padding(16),
            );

        // If renderer failed, show error overlay
        if self.renderer_failed {
            let error_content = Column::new()
                .spacing(16)
                .padding(32)
                .align_items(Alignment::Center)
                .push(text("Renderer Unavailable").size(28))
                .push(text("GPU rendering failed. Displaying simplified UI.").size(16))
                .push(
                    button(text("Retry Initialization").size(16))
                        .on_press(EditorMessage::RendererInitialized(false)),
                );

            Container::new(error_content)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x()
                .center_y()
                .into()
        } else {
            Container::new(main_content)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|_theme: &Theme| container::Appearance {
                    background: Some(iced::Background::Color(
                        crate::ui::periodic_table::colors::CategoryColors::BACKGROUND,
                    )),
                    ..Default::default()
                })
                .into()
        }
    }

    /// View for controls panel
    fn view_controls(&self) -> Element<'_, EditorMessage> {
        let mut col = Column::new()
            .spacing(20)
            .width(Length::Fill)
            .height(Length::Shrink)
            .align_items(Alignment::Center);

        // Header
        col = col.push(
            text("Macro Controls")
                .size(20)
                .style(crate::ui::periodic_table::colors::CategoryColors::TEXT_PRIMARY),
        );

        col = col.push(Space::new(Length::Fill, Length::Fixed(8.0)));

        // Macro knobs
        for (i, knob) in self.macro_knobs.iter().enumerate() {
            col = col.push(knob.view().map(move |v| EditorMessage::MacroChanged {
                index: i,
                normalized_value: v,
            }));
            col = col.push(Space::new(Length::Fill, Length::Fixed(8.0)));
        }

        col = col.push(Space::new(Length::Fill, Length::Fixed(16.0)));

        // Master Gain
        col = col.push(
            text("Master Gain")
                .size(16)
                .style(crate::ui::periodic_table::colors::CategoryColors::TEXT_SECONDARY),
        );
        col = col.push(Space::new(Length::Fill, Length::Fixed(4.0)));
        col = col.push(
            self.master_gain_knob
                .view()
                .map(|v| EditorMessage::GainChanged {
                    normalized_value: v,
                }),
        );

        // Current element info
        col = col.push(Space::new(Length::Fill, Length::Fixed(24.0)));
        if let Some(spec) =
            crate::elements::registry::ElementRegistry::get(self.periodic_table.current_element)
        {
            col = col.push(
                text(format!(
                    "{} ({}) — Z={}",
                    spec.name, spec.symbol, spec.atomic_number
                ))
                .size(14)
                .style(crate::ui::periodic_table::colors::CategoryColors::TEXT_SECONDARY),
            );
        }

        col = col.push(Space::new(Length::Fill, Length::Fixed(8.0)));
        col = col.push(
            text(format!(
                "Mode: {}",
                if self.periodic_table.hydrogen_mode {
                    "Alkali"
                } else {
                    "Halogen"
                }
            ))
            .size(12)
            .style(crate::ui::periodic_table::colors::CategoryColors::TEXT_MUTED),
        );

        Container::new(Scrollable::new(col))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// View for Element Detail screen
    fn view_element_detail(&self, z: u8) -> Element<'_, EditorMessage> {
        let spec = crate::elements::registry::ElementRegistry::get(z)
            .unwrap_or_else(|| crate::elements::registry::ElementRegistry::get(1).unwrap());

        let content = Column::new()
            .spacing(24)
            .padding(32)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_items(Alignment::Center)
            .push(text(format!("{} ({})", spec.name, spec.symbol)).size(36))
            .push(text(format!("Atomic Number: {}", z)).size(18))
            .push(
                text(format!(
                    "Category: {:?}",
                    crate::elements::factory::get_element_category(z)
                ))
                .size(16),
            )
            .push(Space::new(Length::Fill, Length::Fixed(16.0)))
            .push(
                button(text("Back to Periodic Table").size(16))
                    .on_press(EditorMessage::NavigateBack),
            );

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .style(|_theme: &Theme| container::Appearance {
                background: Some(iced::Background::Color(
                    crate::ui::periodic_table::colors::CategoryColors::BACKGROUND,
                )),
                ..Default::default()
            })
            .into()
    }

    /// View for Preset Browser screen
    fn view_preset_browser(&self) -> Element<'_, EditorMessage> {
        let content = Column::new()
            .spacing(24)
            .padding(32)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_items(Alignment::Center)
            .push(text("Preset Browser").size(36))
            .push(text("Coming soon...").size(18))
            .push(Space::new(Length::Fill, Length::Fixed(16.0)))
            .push(
                button(text("Back to Periodic Table").size(16))
                    .on_press(EditorMessage::NavigateBack),
            );

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .style(|_theme: &Theme| container::Appearance {
                background: Some(iced::Background::Color(
                    crate::ui::periodic_table::colors::CategoryColors::BACKGROUND,
                )),
                ..Default::default()
            })
            .into()
    }

    /// View for Settings screen
    fn view_settings(&self) -> Element<'_, EditorMessage> {
        let content = Column::new()
            .spacing(24)
            .padding(32)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_items(Alignment::Center)
            .push(text("Settings").size(36))
            .push(text("Coming soon...").size(18))
            .push(Space::new(Length::Fill, Length::Fixed(16.0)))
            .push(
                button(text("Back to Periodic Table").size(16))
                    .on_press(EditorMessage::NavigateBack),
            );

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .style(|_theme: &Theme| container::Appearance {
                background: Some(iced::Background::Color(
                    crate::ui::periodic_table::colors::CategoryColors::BACKGROUND,
                )),
                ..Default::default()
            })
            .into()
    }
}

impl Application for EditorState {
    type Executor = iced::executor::Default;
    type Message = EditorMessage;
    type Theme = Theme;
    type Flags = EditorFlags;

    fn new(flags: EditorFlags) -> (Self, Command<EditorMessage>) {
        let mut state = Self::new(flags);
        state.init_from_host();

        (
            state,
            Command::batch(vec![
                // Request initial parameter sync from host
                Command::perform(async {}, |_| EditorMessage::RendererInitialized(true)),
            ]),
        )
    }

    fn title(&self) -> String {
        "Periodic Instruments".to_string()
    }

    fn update(&mut self, message: EditorMessage) -> Command<EditorMessage> {
        match message {
            EditorMessage::PeriodicTable(msg) => {
                // Check if we need to sync parameter to host
                let needs_sync_before = self.periodic_table.needs_parameter_sync;
                let old_element = self.periodic_table.current_element;

                // Handle parameter sync from periodic table BEFORE updating
                let should_sync_element = matches!(msg, crate::ui::periodic_table::PeriodicTableMessage::ElementSelected(z) if z != self.last_element_sync && !needs_sync_before);
                let should_sync_hydrogen = matches!(msg, crate::ui::periodic_table::PeriodicTableMessage::HydrogenModeToggled if self.periodic_table.needs_parameter_sync);
                let element_sync_value =
                    if let crate::ui::periodic_table::PeriodicTableMessage::ElementSelected(z) = msg
                    {
                        Some(z)
                    } else {
                        None
                    };
                let parameter_sync_value =
                    if let crate::ui::periodic_table::PeriodicTableMessage::ParameterSync(z) = msg {
                        Some(z)
                    } else {
                        None
                    };

                self.periodic_table.update(msg);

                // Handle parameter sync from periodic table
                if should_sync_element {
                    if let Some(z) = element_sync_value {
                        self.send_element_to_host(z);
                        self.last_element_sync = z;
                    }
                }
                if should_sync_hydrogen {
                    self.send_element_to_host(self.periodic_table.current_element);
                    self.last_element_sync = self.periodic_table.current_element;
                }
                if let Some(z) = parameter_sync_value {
                    // External parameter sync request - already handled by update()
                    self.last_element_sync = z;
                }

                // Update tooltip state
                self.periodic_table.update_tooltip();

                Command::none()
            }

            EditorMessage::ParameterSync {
                index,
                normalized_value,
            } => {
                self.handle_host_param_change(index, normalized_value);
                Command::none()
            }

            EditorMessage::MacroChanged {
                index,
                normalized_value,
            } => {
                if index < 4 {
                    self.macro_knobs[index].set_value(normalized_value);
                    self.last_macro_sync[index] = normalized_value;
                    self.send_param_to_host(index + 2, normalized_value); // Mass=2, Reactivity=3, State=4, Radiance=5
                }
                Command::none()
            }

            EditorMessage::GainChanged { normalized_value } => {
                self.master_gain_knob.set_value(normalized_value);
                self.last_gain_sync = normalized_value;
                self.send_param_to_host(0, normalized_value * 2.0); // MasterGain index 0, host expects 0-2
                Command::none()
            }

            EditorMessage::ElementSelected(z) => {
                if z != self.last_element_sync {
                    self.periodic_table.sync_from_parameter(z);
                    self.last_element_sync = z;
                    self.send_element_to_host(z);
                }
                Command::none()
            }

            EditorMessage::HydrogenModeToggled => {
                // Handled via periodic table
                if self.periodic_table.current_element == 1 {
                    self.periodic_table.update(
                        crate::ui::periodic_table::PeriodicTableMessage::HydrogenModeToggled,
                    );
                    self.send_element_to_host(1);
                }
                Command::none()
            }

            EditorMessage::NavigateTo(screen) => {
                if screen != EditorScreen::PeriodicTable {
                    self.nav_stack.push(screen);
                }
                self.current_screen = screen;
                Command::none()
            }

            EditorMessage::NavigateBack => {
                if let Some(prev) = self.nav_stack.pop() {
                    self.current_screen = prev;
                } else {
                    self.current_screen = EditorScreen::PeriodicTable;
                }
                Command::none()
            }

            EditorMessage::WindowResized(w, h) => {
                self.width = w;
                self.height = h;
                self.update_table_size(w as f32, h as f32);
                Command::none()
            }

            EditorMessage::WindowCloseRequested => {
                // Host will handle close
                Command::none()
            }

            EditorMessage::RendererInitialized(success) => {
                self.renderer_ready = success;
                self.renderer_failed = !success;
                if !success {
                    eprintln!("Renderer initialization failed, attempting fallback");
                }
                Command::none()
            }

            EditorMessage::RendererFallback => {
                self.renderer_failed = true;
                Command::none()
            }

            EditorMessage::None => Command::none(),
            EditorMessage::Tick => Command::none(),
        }
    }

    fn view(&self) -> Element<'_, EditorMessage> {
        match self.current_screen {
            EditorScreen::PeriodicTable => self.view_periodic_table(),
            EditorScreen::ElementDetail(z) => self.view_element_detail(z),
            EditorScreen::PresetBrowser => self.view_preset_browser(),
            EditorScreen::Settings => self.view_settings(),
        }
    }

    fn subscription(&self) -> Subscription<EditorMessage> {
        // Window event subscription for resize/close
        iced::event::listen_with(|event, _status| match event {
            iced::Event::Window(window_id, window_event) => match window_event {
                iced::window::Event::Resized { width, height } => {
                    Some(EditorMessage::WindowResized(width, height))
                }
                iced::window::Event::CloseRequested => Some(EditorMessage::WindowCloseRequested),
                _ => None,
            },
            _ => None,
        })
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}
