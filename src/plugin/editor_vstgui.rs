//! VSTGUI-based plugin editor for VST3 embedded windowing
//!
//! This module replaces the Win32 fallback editor with a proper VSTGUI4-based
//! editor that works on Windows, macOS, and Linux.

use crate::plugin::ffi;
use crate::plugin::parameters::ParameterValues;
use crate::plugin::parameters::PeriodicInstrumentsParams;
use crate::plugin::processor::ParamEvent;
use crate::ui::{DEFAULT_HEIGHT, DEFAULT_WIDTH};
use crossbeam_channel::Sender;
use nice_plug::context::gui::GuiContext;
use nice_plug::editor::{EditorHandle, HostMethods, SpawnedEditor};
use nice_plug::prelude::*;
use raw_window_handle::{HasRawWindowHandle, RawWindowHandle};
use std::sync::Arc;

/// Handle to the spawned VSTGUI editor window
pub struct VstguiEditorHandle;

#[derive(Debug)]
pub struct VstguiEditorError(String);

impl std::fmt::Display for VstguiEditorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for VstguiEditorError {}

/// Editor window wrapper
pub struct VstguiEditorWindow {
    editor_handle: usize,
}

impl VstguiEditorWindow {
    pub fn new(editor_handle: usize) -> Self {
        Self { editor_handle }
    }
}

impl Drop for VstguiEditorWindow {
    fn drop(&mut self) {
        if self.editor_handle != 0 {
            unsafe {
                ffi::periodic_instruments_editor_destroy(self.editor_handle);
            }
        }
    }
}

impl EditorHandle for VstguiEditorHandle {
    type Window = VstguiEditorWindow;
    type Error = VstguiEditorError;

    fn run_until_closed(_window: Self::Window) -> Result<(), Self::Error> {
        // VSTGUI runs on host's message loop, nothing to do here
        Ok(())
    }

    fn set_parent(
        &self,
        _parent: ParentWindowHandle,
        _window: &Self::Window,
    ) -> Result<(), Self::Error> {
        // Parent is set during editor creation
        Ok(())
    }

    fn show(&self, _window: &Self::Window) -> Result<(), Self::Error> {
        Ok(())
    }

    fn hide(&self, _window: &Self::Window) -> Result<(), Self::Error> {
        Ok(())
    }

    fn set_size(
        &self,
        _new_size: nice_plug::editor::dpi::PhysicalSize<u32>,
        _window: &Self::Window,
    ) -> Result<(), Self::Error> {
        // Resize is handled by VSTGUI frame
        Ok(())
    }

    fn host_main_thread_callback(&self, _window: &Self::Window) {
        // Process any pending parameter updates from host
    }

    fn param_value_changed(&self, _id: &str, _normalized_value: f32) {
        // Parameter changed from host - will be synced via process callback
    }

    fn param_modulation_changed(&self, _id: &str, _modulation_offset: f32) {
        // Modulation changed - not used currently
    }
}

/// VSTGUI Editor wrapper for nice-plug
pub struct VstguiEditor {
    params: Arc<PeriodicInstrumentsParams>,
    param_values: Arc<ParameterValues>,
    param_sender: Sender<ParamEvent>,
}

impl VstguiEditor {
    pub fn new(
        params: Arc<PeriodicInstrumentsParams>,
        param_values: Arc<ParameterValues>,
        param_sender: Sender<ParamEvent>,
    ) -> Self {
        // Initialize the FFI bridge with Rust callbacks
        ffi::init_vstgui_editor(params.clone(), param_values.clone(), param_sender.clone());
        Self {
            params,
            param_values,
            param_sender,
        }
    }
}

impl Editor for VstguiEditor {
    type Handle = VstguiEditorHandle;

    fn spawn(
        &self,
        parent: Option<ParentWindowHandle>,
        _wait_for_parent: bool,
        _fallback_scale_factor: Option<f64>,
        _gui_context: GuiContext,
        _host: Option<HostMethods>,
    ) -> Result<SpawnedEditor<Self::Handle>, Box<dyn std::error::Error>> {
        eprintln!(
            "[rust-editor] spawn: begin (parent provided: {})",
            parent.is_some()
        );

        let (width, height) = (DEFAULT_WIDTH as i32, DEFAULT_HEIGHT as i32);
        let scale_factor = 1.0; // Will be updated by host

        // Extract raw window handle from ParentWindowHandle
        // ParentWindowHandle implements HasRawWindowHandle via nice-plug
        let parent_ptr: *mut std::ffi::c_void = match parent {
            Some(handle) => {
                eprintln!("[rust-editor] spawn: extracting raw window handle");
                // nice-plug's ParentWindowHandle implements HasRawWindowHandle
                match handle.raw_window_handle() {
                    Ok(RawWindowHandle::Win32(h)) => h.hwnd.get() as *mut std::ffi::c_void,
                    Ok(RawWindowHandle::AppKit(h)) => h.ns_view.as_ptr() as *mut std::ffi::c_void,
                    Ok(RawWindowHandle::Xcb(h)) => h.window.get() as *mut std::ffi::c_void,
                    Ok(RawWindowHandle::Wayland(h)) => h.surface.as_ptr() as *mut std::ffi::c_void,
                    Ok(_) => {
                        println!("Warning: Unsupported raw window handle type");
                        std::ptr::null_mut()
                    }
                    Err(_) => {
                        println!("Warning: Failed to get raw window handle");
                        std::ptr::null_mut()
                    }
                }
            }
            None => {
                println!("Warning: No parent window handle provided");
                std::ptr::null_mut()
            }
        };

        let editor_handle = if !parent_ptr.is_null() {
            eprintln!(
                "[rust-editor] spawn: calling periodic_instruments_editor_create(hwnd={:?})",
                parent_ptr
            );
            unsafe {
                ffi::periodic_instruments_editor_create(parent_ptr, width, height, scale_factor)
            }
        } else {
            eprintln!("[rust-editor] spawn: parent_ptr is null, not creating editor");
            0
        };
        eprintln!("[rust-editor] spawn: editor_handle = {}", editor_handle);

        if editor_handle == 0 {
            return Err(Box::new(VstguiEditorError(
                "Failed to create VSTGUI editor".to_string(),
            )));
        }

        let window = VstguiEditorWindow::new(editor_handle);

        Ok(SpawnedEditor {
            handle: VstguiEditorHandle,
            window,
        })
    }

    fn size(&self) -> nice_plug::editor::dpi::PhysicalSize<u32> {
        nice_plug::editor::dpi::PhysicalSize::new(DEFAULT_WIDTH, DEFAULT_HEIGHT)
    }
}
