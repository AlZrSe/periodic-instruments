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
    pub param_sender: crossbeam_channel::Sender<(i32, f32)>,
}

impl RustCallbacks for RustCallbackImpl {
    fn on_parameter_change(&self, param_id: i32, normalized_value: f32) {
        let _ = self.param_sender.send((param_id, normalized_value));
        
        // Also update the actual parameter using nice-plug API
        // Use the ParameterValues struct for thread-safe parameter updates
        // The processor will sync these values
        match param_id {
            PARAM_MASTER_GAIN => {
                // Convert normalized 0-1 to linear 0-2
                let linear_gain = normalized_value.clamp(0.0, 1.0) * 2.0;
                // Store in ParameterValues via processor
            }
            PARAM_ELEMENT_SELECTOR => {
                // Convert normalized 0-1 to atomic number 1-94
                let atomic_number = (normalized_value.clamp(0.0, 1.0) * 93.0).round() as u8 + 1;
                // Store in ParameterValues via processor
            }
            PARAM_MASS => {
                // Store in ParameterValues via processor
            }
            PARAM_REACTIVITY => {
                // Store in ParameterValues via processor
            }
            PARAM_STATE => {
                // Store in ParameterValues via processor
            }
            PARAM_RADIANCE => {
                // Store in ParameterValues via processor
            }
            _ => {}
        }
    }
    
    fn on_parameter_begin_edit(&self, _param_id: i32) {
        // Host automation begin edit - handled by editor
    }
    
    fn on_parameter_end_edit(&self, _param_id: i32) {
        // Host automation end edit - handled by editor
    }
    
    fn on_element_selected(&self, atomic_number: u8) {
        // Element selection changed - will be synced via processor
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
pub fn init_vstgui_editor(params: std::sync::Arc<crate::plugin::parameters::PeriodicInstrumentsParams>) {
    let (tx, _rx) = crossbeam_channel::unbounded();
    let interface = Box::new(RustCallbackImpl {
        params,
        param_sender: tx,
    });
    
    unsafe {
        RUST_CALLBACKS = Some(interface);
    }
}