//! CXX FFI bridge for VSTGUI editor integration
//!
//! This module defines the Rust callback interface that C++ code can call.
//! The C++ editor lifecycle functions are declared as extern "C" and called directly.

use crate::plugin::parameters::{ParameterId, ParameterValues, PeriodicInstrumentsParams};
use crate::plugin::processor::ParamEvent;
use crossbeam_channel::Sender;
use std::sync::{Arc, Mutex};

// Trait for the plugin to implement
trait RustCallbacks: Send + Sync {
    fn on_parameter_change(&self, param_id: i32, normalized_value: f32);
    fn on_parameter_begin_edit(&self, param_id: i32);
    fn on_parameter_end_edit(&self, param_id: i32);
    fn on_element_selected(&self, atomic_number: u8);
    fn on_screen_changed(&self, screen_id: i32);
    fn get_parameter_value(&self, param_id: i32) -> f32;
}

// Implementation of RustCallbacks using the plugin's parameter system
struct VstguiCallbacks {
    _params: Arc<PeriodicInstrumentsParams>,
    param_values: Arc<ParameterValues>,
    param_sender: Sender<ParamEvent>,
}

impl RustCallbacks for VstguiCallbacks {
    fn on_parameter_change(&self, param_id: i32, normalized_value: f32) {
        if let Some(param) = ParameterId::from_index(param_id as usize) {
            self.param_values
                .set_parameter(param.index(), normalized_value);
            let _ = self.param_sender.send(ParamEvent::ParameterChanged {
                index: param_id as usize,
                value: normalized_value,
            });
        }
    }

    fn on_parameter_begin_edit(&self, _param_id: i32) {
        // No begin edit event in ParamEvent, handled by host
    }

    fn on_parameter_end_edit(&self, _param_id: i32) {
        // No end edit event in ParamEvent, handled by host
    }

    fn on_element_selected(&self, atomic_number: u8) {
        let old = self.param_values.element_selector();
        self.param_values.set_element_selector(atomic_number);
        let _ = self.param_sender.send(ParamEvent::ElementChanged {
            old,
            new: atomic_number,
        });
    }

    fn on_screen_changed(&self, _screen_id: i32) {
        // Screen changes don't need to be sent to audio thread
    }

    fn get_parameter_value(&self, param_id: i32) -> f32 {
        if let Some(param) = ParameterId::from_index(param_id as usize) {
            match param {
                ParameterId::MasterGain => {
                    // Convert linear gain (0.0-2.0) to normalized (0.0-1.0)
                    self.param_values
                        .master_gain
                        .load(std::sync::atomic::Ordering::Relaxed)
                        / 2.0
                }
                ParameterId::ElementSelector => self.param_values.element_selector_normalized(),
                ParameterId::Mass => self
                    .param_values
                    .mass
                    .load(std::sync::atomic::Ordering::Relaxed),
                ParameterId::Reactivity => self
                    .param_values
                    .reactivity
                    .load(std::sync::atomic::Ordering::Relaxed),
                ParameterId::State => self
                    .param_values
                    .state
                    .load(std::sync::atomic::Ordering::Relaxed),
                ParameterId::Radiance => self
                    .param_values
                    .radiance
                    .load(std::sync::atomic::Ordering::Relaxed),
            }
        } else {
            0.0
        }
    }
}

// Global callback instance
static RUST_CALLBACKS: Mutex<Option<Arc<dyn RustCallbacks>>> = Mutex::new(None);

/// Initialize the VSTGUI editor callbacks (called from plugin editor creation)
pub fn init_vstgui_editor(
    params: Arc<PeriodicInstrumentsParams>,
    param_values: Arc<ParameterValues>,
    param_sender: Sender<ParamEvent>,
) {
    let callbacks = Arc::new(VstguiCallbacks {
        _params: params,
        param_values,
        param_sender,
    });
    *RUST_CALLBACKS.lock().unwrap() = Some(callbacks);
}

/// Clear the Rust callbacks (called on plugin deinit)
pub fn clear_rust_callbacks() {
    *RUST_CALLBACKS.lock().unwrap() = None;
}

// C-compatible callback functions that C++ can call via extern "C"

#[no_mangle]
pub extern "C" fn on_parameter_change(param_id: i32, normalized_value: f32) {
    if let Some(cb) = RUST_CALLBACKS.lock().unwrap().as_ref() {
        cb.on_parameter_change(param_id, normalized_value);
    }
}

#[no_mangle]
pub extern "C" fn on_parameter_begin_edit(param_id: i32) {
    if let Some(cb) = RUST_CALLBACKS.lock().unwrap().as_ref() {
        cb.on_parameter_begin_edit(param_id);
    }
}

#[no_mangle]
pub extern "C" fn on_parameter_end_edit(param_id: i32) {
    if let Some(cb) = RUST_CALLBACKS.lock().unwrap().as_ref() {
        cb.on_parameter_end_edit(param_id);
    }
}

#[no_mangle]
pub extern "C" fn on_element_selected(atomic_number: u8) {
    if let Some(cb) = RUST_CALLBACKS.lock().unwrap().as_ref() {
        cb.on_element_selected(atomic_number);
    }
}

#[no_mangle]
pub extern "C" fn on_screen_changed(screen_id: i32) {
    if let Some(cb) = RUST_CALLBACKS.lock().unwrap().as_ref() {
        cb.on_screen_changed(screen_id);
    }
}

#[no_mangle]
pub extern "C" fn get_parameter_value(param_id: i32) -> f32 {
    if let Some(cb) = RUST_CALLBACKS.lock().unwrap().as_ref() {
        cb.get_parameter_value(param_id)
    } else {
        0.0
    }
}

// Parameter indices (matching Rust PeriodicInstrumentsParams)
pub const PARAM_MASTER_GAIN: i32 = 0;
pub const PARAM_ELEMENT_SELECTOR: i32 = 1;
pub const PARAM_MASS: i32 = 2;
pub const PARAM_REACTIVITY: i32 = 3;
pub const PARAM_STATE: i32 = 4;
pub const PARAM_RADIANCE: i32 = 5;

// C functions for editor lifecycle (implemented in C++, called from Rust via extern "C")
extern "C" {
    // Editor lifecycle
    pub fn periodic_instruments_editor_create(
        parent_window: *mut std::ffi::c_void,
        width: i32,
        height: i32,
        scale_factor: f64,
    ) -> usize;

    pub fn periodic_instruments_editor_destroy(handle: usize);

    // Parameter sync
    pub fn periodic_instruments_editor_set_parameter(
        handle: usize,
        param_id: i32,
        normalized_value: f32,
    );

    // Screen management
    pub fn periodic_instruments_editor_get_screen(handle: usize) -> i32;
    pub fn periodic_instruments_editor_set_screen(handle: usize, screen_id: i32);

    // Element selection
    pub fn periodic_instruments_editor_get_selected_element(handle: usize) -> u8;
    pub fn periodic_instruments_editor_set_selected_element(handle: usize, atomic_number: u8);

    // Scale factor
    pub fn periodic_instruments_editor_set_scale_factor(handle: usize, factor: f64);
}
