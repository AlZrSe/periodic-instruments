//! Iced-based plugin editor with host-safe embedding
//!
//! This module implements the main editor application using iced's embedded windowing
//! (multi-window feature) for VST3 plugin GUI. The editor runs on the UI thread and
//! communicates bidirectionally with the audio processor via parameter events.

use crate::ui::state::EditorState;
use iced::Settings;
use nice_plug::context::gui::GuiContext;
use nice_plug::prelude::ParentWindowHandle;
use std::sync::Arc;

/// Default editor dimensions
pub const DEFAULT_WIDTH: u32 = 1200;
pub const DEFAULT_HEIGHT: u32 = 800;
pub const MIN_WIDTH: u32 = 800;
pub const MIN_HEIGHT: u32 = 600;

/// Iced application settings for embedded editor
pub fn iced_settings(flags: EditorFlags) -> Settings<EditorFlags> {
    Settings {
        flags,
        id: Some("periodic-instruments-editor".to_string()),
        window: iced::window::Settings {
            size: iced::Size::new(DEFAULT_WIDTH as f32, DEFAULT_HEIGHT as f32),
            min_size: Some(iced::Size::new(MIN_WIDTH as f32, MIN_HEIGHT as f32)),
            max_size: None,
            resizable: true,
            decorations: false,
            transparent: false,
            position: iced::window::Position::Default,
            visible: true,
            icon: None,
            platform_specific: Default::default(),
            exit_on_close_request: false,
            level: iced::window::Level::Normal,
        },
        default_font: iced::Font::MONOSPACE,
        antialiasing: true,
        fonts: Vec::new(),
        default_text_size: iced::Pixels(14.0),
    }
}

/// Flags passed to the iced application on startup
#[derive(Clone)]
pub struct EditorFlags {
    /// Parent window handle from host (for embedded windowing)
    pub parent_window: Option<ParentWindowHandle>,
    /// GuiContext for parameter communication with host
    pub gui_context: GuiContext,
    /// Shared parameter values (atomics) for UI↔audio sync
    pub parameter_values: Arc<crate::plugin::parameters::ParameterValues>,
    /// Parameter event sender (UI → audio thread)
    pub param_sender: crossbeam_channel::Sender<crate::plugin::processor::ParamEvent>,
}

/// Run the iced editor application with the given flags.
/// This is called from the plugin's editor spawn method.
pub fn run_editor(flags: EditorFlags) -> Result<(), Box<dyn std::error::Error>> {
    let settings = iced_settings(flags.clone());

    // Run with default wgpu backend
    match EditorState::run(settings) {
        Ok(_) => Ok(()),
        Err(e) => {
            // Log error and try software fallback
            eprintln!(
                "iced wgpu backend failed: {}, attempting software fallback",
                e
            );
            run_editor_software_fallback(flags)
        }
    }
}

/// Run editor with software renderer fallback
fn run_editor_software_fallback(flags: EditorFlags) -> Result<(), Box<dyn std::error::Error>> {
    // Set environment variable for software rendering
    std::env::set_var("WGPU_BACKEND", "vulkan");
    std::env::set_var("WGPU_ADAPTER", "software");

    let settings = iced_settings(flags);

    EditorState::run(settings).map_err(|e| {
        eprintln!("iced software fallback also failed: {}", e);
        e.into()
    })
}

/// Entry point for creating the editor window (used by Plugin::editor())
pub fn spawn_editor(
    parent: Option<ParentWindowHandle>,
    gui_context: GuiContext,
    parameter_values: Arc<crate::plugin::parameters::ParameterValues>,
    param_sender: crossbeam_channel::Sender<crate::plugin::processor::ParamEvent>,
) -> Result<(), Box<dyn std::error::Error>> {
    let flags = EditorFlags {
        parent_window: parent,
        gui_context,
        parameter_values,
        param_sender,
    };
    run_editor(flags)
}
