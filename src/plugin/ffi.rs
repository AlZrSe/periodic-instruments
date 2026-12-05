//! CXX FFI bridge for VSTGUI editor integration
//!
//! This module defines the Rust callback interface that C++ code can call.
//! The C++ editor lifecycle functions are declared as extern "C" and called directly.

#[cxx::bridge]
mod ffi {
    // Rust callbacks that C++ can call
    extern "Rust" {
        fn on_parameter_change(param_id: i32, normalized_value: f32);
        fn on_parameter_begin_edit(param_id: i32);
        fn on_parameter_end_edit(param_id: i32);
        fn on_element_selected(atomic_number: u8);
        fn on_screen_changed(screen_id: i32);
        fn get_parameter_value(param_id: i32) -> f32;
    }
}

// C functions for editor lifecycle (implemented in C++, called from Rust via extern "C")
extern "C" {
    // Editor lifecycle
    pub fn periodic_instruments_editor_create(
        parent_window: *mut std::ffi::c_void,
        width: i32,
        height: i32,
        scale_factor: f64
    ) -> usize;
    
    pub fn periodic_instruments_editor_destroy(handle: usize);
    
    // Parameter sync
    pub fn periodic_instruments_editor_set_parameter(
        handle: usize,
        param_id: i32,
        normalized_value: f32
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

// Parameter indices (matching Rust PeriodicInstrumentsParams)
const PARAM_MASTER_GAIN: i32 = 0;
const PARAM_ELEMENT_SELECTOR: i32 = 1;
const PARAM_MASS: i32 = 2;
const PARAM_REACTIVITY: i32 = 3;
const PARAM_STATE: i32 = 4;
const PARAM_RADIANCE: i32 = 5;

// Global callback instance
static mut RUST_CALLBACKS: Option<Box<dyn RustCallbacks>> = None;

trait RustCallbacks: Send + Sync {
    fn on_parameter_change(&self, param_id: i32, normalized_value: f32);
    fn on_parameter_begin_edit(&self, param_id: i32);
    fn on_parameter_end_edit(&self, param_id: i32);
    fn on_element_selected(&self, atomic_number: u8);
    fn on_screen_changed(&self, screen_id: i32);
    fn get_parameter_value(&self, param_id: i32) -> f32;
}

// Implement the cxx bridge callbacks
fn on_parameter_change(param_id: i32, normalized_value: f32) {
    unsafe {
        if let Some(cb) = &RUST_CALLBACKS {
            cb.on_parameter_change(param_id, normalized_value);
        }
    }
}

fn on_parameter_begin_edit(param_id: i32) {
    unsafe {
        if let Some(cb) = &RUST_CALLBACKS {
            cb.on_parameter_begin_edit(param_id);
        }
    }
}

fn on_parameter_end_edit(param_id: i32) {
    unsafe {
        if let Some(cb) = &RUST_CALLBACKS {
            cb.on_parameter_end_edit(param_id);
        }
    }
}

fn on_element_selected(atomic_number: u8) {
    unsafe {
        if let Some(cb) = &RUST_CALLBACKS {
            cb.on_element_selected(atomic_number);
        }
    }
}

fn on_screen_changed(screen_id: i32) {
    unsafe {
        if let Some(cb) = &RUST_CALLBACKS {
            cb.on_screen_changed(screen_id);
        }
    }
}

fn get_parameter_value(param_id: i32) -> f32 {
    unsafe {
        if let Some(cb) = &RUST_CALLBACKS {
            cb.get_parameter_value(param_id)
        } else {
            0.0
        }
    }
}

// Rust implementation of the callback interface
pub struct RustCallbackImpl {
    pub params: std::sync::Arc<crate::plugin::parameters::PeriodicInstrumentsParams>,
    pub param_values: std::sync::Arc<crate::plugin::parameters::ParameterValues>,
    pub param_sender: crossbeam_channel::Sender<crate::plugin::processor::ParamEvent>,
}

impl RustCallbacks for RustCallbackImpl {
    fn on_parameter_change(&self, param_id: i32, normalized_value: f32) {
        // Update ParameterValues (thread-safe atomic storage for audio thread)
        self.param_values.set_parameter(param_id as usize, normalized_value);
        
        // Send ParamEvent to processor for change detection and smoothing
        let event = match param_id {
            PARAM_MASTER_GAIN => crate::plugin::processor::ParamEvent::ParameterChanged {
                index: 0,
                value: normalized_value,
            },
            PARAM_ELEMENT_SELECTOR => crate::plugin::processor::ParamEvent::ElementChanged {
                old: self.param_values.element_id(),
                new: ((normalized_value.clamp(0.0, 1.0) * 93.0).round() as u8 + 1).clamp(1, 94),
            },
            PARAM_MASS => crate::plugin::processor::ParamEvent::ParameterChanged {
                index: 2,
                value: normalized_value,
            },
            PARAM_REACTIVITY => crate::plugin::processor::ParamEvent::ParameterChanged {
                index: 3,
                value: normalized_value,
            },
            PARAM_STATE => crate::plugin::processor::ParamEvent::ParameterChanged {
                index: 4,
                value: normalized_value,
            },
            PARAM_RADIANCE => crate::plugin::processor::ParamEvent::ParameterChanged {
                index: 5,
                value: normalized_value,
            },
            _ => return,
        };
        
        let _ = self.param_sender.try_send(event);
    }
    
    fn on_parameter_begin_edit(&self, param_id: i32) {
        // Host automation begin edit - handled by editor
        // Could send a begin-edit event if needed
        let _ = param_id;
    }
    
    fn on_parameter_end_edit(&self, param_id: i32) {
        // Host automation end edit - handled by editor
        let _ = param_id;
    }
    
    fn on_element_selected(&self, atomic_number: u8) {
        // Element selection changed - update ParameterValues
        self.param_values.set_element_selector(atomic_number);
        
        // Send element change event to processor
        let event = crate::plugin::processor::ParamEvent::ElementChanged {
            old: self.param_values.element_id(),
            new: atomic_number,
        };
        let _ = self.param_sender.try_send(event);
    }
    
    fn on_screen_changed(&self, screen_id: i32) {
        println!("Screen changed to: {}", screen_id);
    }
    
    fn get_parameter_value(&self, param_id: i32) -> f32 {
        // Return normalized values for initial sync
        match param_id {
            PARAM_MASTER_GAIN => 0.5, // Default
            PARAM_ELEMENT_SELECTOR => 0.0, // Hydrogen
            PARAM_MASS => 0.5,
            PARAM_REACTIVITY => 0.5,
            PARAM_STATE => 0.5,
            PARAM_RADIANCE => 0.5,
            _ => 0.0,
        }
    }
}

// Initialize the C++ editor with Rust callbacks
pub fn init_vstgui_editor(
    params: std::sync::Arc<crate::plugin::parameters::PeriodicInstrumentsParams>,
    param_values: std::sync::Arc<crate::plugin::parameters::ParameterValues>,
    param_sender: crossbeam_channel::Sender<crate::plugin::processor::ParamEvent>,
) {
    let interface = Box::new(RustCallbackImpl {
        params,
        param_values,
        param_sender,
    });
    
    unsafe {
        RUST_CALLBACKS = Some(interface);
    }
}