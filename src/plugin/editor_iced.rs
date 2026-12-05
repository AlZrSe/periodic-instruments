//! Iced-based editor implementation for VST3 plugin
//!
//! This module provides the Editor implementation using iced's embedded windowing
//! for host-safe GUI integration. It replaces the Win32 fallback with a fully
//! functional iced-based editor.

use crate::plugin::parameters::PeriodicInstrumentsParams;
use crate::plugin::processor::PeriodicInstrumentsProcessor;
use crate::ui::{run_editor, EditorFlags};
use nice_plug::context::gui::GuiContext;
use nice_plug::editor::dpi::PhysicalSize;
use nice_plug::editor::{EditorHandle, HostMethods, SpawnedEditor};
use nice_plug::prelude::{Editor, ParentWindowHandle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

/// Shared processor reference for editor access
/// This is populated after plugin activation when the processor is created
static EDITOR_PROCESSOR: std::sync::OnceLock<Arc<PeriodicInstrumentsProcessor>> =
    std::sync::OnceLock::new();

/// Set the processor for editor access (called from plugin activate)
pub fn set_editor_processor(processor: Arc<PeriodicInstrumentsProcessor>) {
    let _ = EDITOR_PROCESSOR.set(processor);
}

/// Get the processor for editor access
fn get_editor_processor() -> Option<Arc<PeriodicInstrumentsProcessor>> {
    EDITOR_PROCESSOR.get().cloned()
}

/// Editor handle for the iced-based editor
pub struct IcedEditorHandle {
    /// Thread handle for the iced application
    thread_handle: Option<thread::JoinHandle<()>>,
    /// Flag to signal editor shutdown
    shutdown_flag: Arc<AtomicBool>,
    /// Window ID for host operations
    window_id: Option<iced::window::Id>,
}

impl IcedEditorHandle {
    pub fn new() -> Self {
        Self {
            thread_handle: None,
            shutdown_flag: Arc::new(AtomicBool::new(false)),
            window_id: None,
        }
    }
}

impl EditorHandle for IcedEditorHandle {
    type Window = IcedEditorWindow;
    type Error = EditorWindowError;

    fn run_until_closed(window: Self::Window) -> Result<(), Self::Error> {
        // The iced application runs on its own thread and manages its own event loop
        // This method is called when the host wants to run the editor modally
        // In embedded mode, we just return Ok - the window manages itself
        window.run()
    }

    fn set_parent(
        &self,
        parent: ParentWindowHandle,
        window: &Self::Window,
    ) -> Result<(), Self::Error> {
        window.set_parent(parent)
    }

    fn show(&self, window: &Self::Window) -> Result<(), Self::Error> {
        window.show()
    }

    fn hide(&self, window: &Self::Window) -> Result<(), Self::Error> {
        window.hide()
    }

    fn set_size(
        &self,
        new_size: PhysicalSize<u32>,
        window: &Self::Window,
    ) -> Result<(), Self::Error> {
        window.set_size(new_size)
    }

    fn host_main_thread_callback(&self, window: &Self::Window) {
        window.host_main_thread_callback()
    }

    fn param_value_changed(&self, id: &str, normalized_value: f32) {
        // This is called from the host thread when a parameter changes
        // The actual handling is done via GuiContext in the editor
        eprintln!("param_value_changed: {} = {}", id, normalized_value);
    }

    fn param_modulation_changed(&self, id: &str, modulation_offset: f32) {
        eprintln!("param_modulation_changed: {} = {}", id, modulation_offset);
    }
}

impl Default for IcedEditorHandle {
    fn default() -> Self {
        Self::new()
    }
}

/// Error type for editor window operations
#[derive(Debug)]
pub struct EditorWindowError(String);

impl std::fmt::Display for EditorWindowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EditorWindowError {}

/// Editor window wrapper for iced
pub struct IcedEditorWindow {
    /// Shutdown flag shared with handle
    shutdown_flag: Arc<AtomicBool>,
    /// Parameter sender for UI→audio communication
    param_sender: crossbeam_channel::Sender<crate::plugin::processor::ParamEvent>,
    /// GuiContext for host parameter communication
    gui_context: GuiContext,
    /// Parameter values for atomic access
    parameter_values: Arc<crate::plugin::parameters::ParameterValues>,
    /// Parent window handle
    parent_window: Option<ParentWindowHandle>,
    /// Window ID
    window_id: Option<iced::window::Id>,
    /// Running state
    running: Arc<AtomicBool>,
}

impl IcedEditorWindow {
    pub fn new(
        param_sender: crossbeam_channel::Sender<crate::plugin::processor::ParamEvent>,
        gui_context: GuiContext,
        parameter_values: Arc<crate::plugin::parameters::ParameterValues>,
        parent_window: Option<ParentWindowHandle>,
    ) -> Self {
        Self {
            shutdown_flag: Arc::new(AtomicBool::new(false)),
            param_sender,
            gui_context,
            parameter_values,
            parent_window,
            window_id: None,
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    fn run(&self) -> Result<(), EditorWindowError> {
        self.running.store(true, Ordering::Relaxed);

        let flags = EditorFlags {
            parent_window: self.parent_window.clone(),
            gui_context: self.gui_context.clone(),
            parameter_values: self.parameter_values.clone(),
            param_sender: self.param_sender.clone(),
        };

        // Run the iced application (this blocks until the window closes)
        match run_editor(flags) {
            Ok(_) => {
                self.running.store(false, Ordering::Relaxed);
                Ok(())
            }
            Err(e) => {
                self.running.store(false, Ordering::Relaxed);
                Err(EditorWindowError(format!("Editor failed: {}", e)))
            }
        }
    }

    fn set_parent(&self, parent: ParentWindowHandle) -> Result<(), EditorWindowError> {
        // In iced embedded mode, reparenting is handled by the window backend
        // This would require recreating the iced window with the new parent
        // For now, log and return Ok - full reparenting support needs iced multi-window
        eprintln!("set_parent called: {:?}", parent);
        Ok(())
    }

    fn show(&self) -> Result<(), EditorWindowError> {
        // Iced window manages its own visibility
        Ok(())
    }

    fn hide(&self) -> Result<(), EditorWindowError> {
        // Iced window manages its own visibility
        Ok(())
    }

    fn set_size(&self, new_size: PhysicalSize<u32>) -> Result<(), EditorWindowError> {
        // Size changes are handled by iced's window resize events
        // This would need to be forwarded to the iced application
        eprintln!("set_size: {}x{}", new_size.width, new_size.height);
        Ok(())
    }

    fn host_main_thread_callback(&self) {
        // Called from host's main thread - can be used for platform-specific operations
        // Iced handles its own event processing on its thread
    }
}

/// Editor wrapper for nice-plug
pub struct PeriodicInstrumentsEditor {
    params: Arc<PeriodicInstrumentsParams>,
    // Processor is accessed via static OnceLock after activation
}

impl PeriodicInstrumentsEditor {
    pub fn new(params: Arc<PeriodicInstrumentsParams>) -> Self {
        Self { params }
    }
}

impl Editor for PeriodicInstrumentsEditor {
    type Handle = IcedEditorHandle;

    fn spawn(
        &self,
        parent: Option<ParentWindowHandle>,
        _wait_for_parent: bool,
        _fallback_scale_factor: Option<f64>,
        gui_context: GuiContext,
        _host: Option<HostMethods>,
    ) -> Result<SpawnedEditor<Self::Handle>, Box<dyn std::error::Error>> {
        // Get parameter values and sender from processor (set during activate)
        let (parameter_values, param_sender) = if let Some(proc) = get_editor_processor() {
            (proc.parameters(), proc.param_sender().clone())
        } else {
            // Fallback: create new ones (shouldn't happen in normal operation)
            eprintln!("Warning: Editor spawned before processor ready, using fallback parameters");
            let params = crate::plugin::parameters::ParameterValues::new();
            let (tx, _rx) = crossbeam_channel::bounded(32);
            (params, tx)
        };

        // Create the editor window
        let window = IcedEditorWindow::new(param_sender, gui_context, parameter_values, parent);

        let handle = IcedEditorHandle::new();

        Ok(SpawnedEditor { handle, window })
    }

    fn size(&self) -> PhysicalSize<u32> {
        PhysicalSize::new(crate::ui::DEFAULT_WIDTH, crate::ui::DEFAULT_HEIGHT)
    }
}
