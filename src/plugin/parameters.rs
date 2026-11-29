//! Parameter definitions and management
//!
//! Defines the 5 plugin parameters:
//! 0: Element Selector (1-94, default 1)
//! 1: Mass (0.0-1.0, default 0.5)
//! 2: Reactivity (0.0-1.0, default 0.5)
//! 3: State (0.0-1.0, default 0.5)
//! 4: Radiance (0.0-1.0, default 0.5)

use nice_plug::prelude::*;
use std::sync::Arc;

/// Total number of parameters
pub const PARAMETER_COUNT: usize = 5;

/// Parameter indices
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum ParameterId {
    ElementSelector = 0,
    Mass = 1,
    Reactivity = 2,
    State = 3,
    Radiance = 4,
}

impl ParameterId {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(ParameterId::ElementSelector),
            1 => Some(ParameterId::Mass),
            2 => Some(ParameterId::Reactivity),
            3 => Some(ParameterId::State),
            4 => Some(ParameterId::Radiance),
            _ => None,
        }
    }

    pub fn index(&self) -> usize {
        *self as usize
    }
}

/// Plugin parameters struct
#[derive(Params)]
pub struct PeriodicInstrumentsParams {
    #[id = "element"]
    pub element_selector: IntParam,

    #[id = "mass"]
    pub mass: FloatParam,

    #[id = "reactivity"]
    pub reactivity: FloatParam,

    #[id = "state"]
    pub state: FloatParam,

    #[id = "radiance"]
    pub radiance: FloatParam,
}

impl Default for PeriodicInstrumentsParams {
    fn default() -> Self {
        Self {
            element_selector: IntParam::new(
                "Element Selector",
                1,
                IntRange::Linear { min: 1, max: 94 },
            ),
            mass: FloatParam::new("Mass", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 }),
            reactivity: FloatParam::new(
                "Reactivity",
                0.5,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            ),
            state: FloatParam::new("State", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 }),
            radiance: FloatParam::new("Radiance", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 }),
        }
    }
}

/// Thread-safe parameter storage (kept for compatibility)
#[derive(Debug)]
pub struct ParameterValues {
    pub element_selector: std::sync::atomic::AtomicU8,
    pub mass: atomic_float::AtomicF32,
    pub reactivity: atomic_float::AtomicF32,
    pub state: atomic_float::AtomicF32,
    pub radiance: atomic_float::AtomicF32,
}

impl Default for ParameterValues {
    fn default() -> Self {
        Self {
            element_selector: std::sync::atomic::AtomicU8::new(1),
            mass: atomic_float::AtomicF32::new(0.5),
            reactivity: atomic_float::AtomicF32::new(0.5),
            state: atomic_float::AtomicF32::new(0.5),
            radiance: atomic_float::AtomicF32::new(0.5),
        }
    }
}

impl ParameterValues {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn element_selector_normalized(&self) -> f32 {
        (self
            .element_selector
            .load(std::sync::atomic::Ordering::Relaxed) as f32
            - 1.0)
            / 93.0
    }

    pub fn set_element_selector_normalized(&self, normalized: f32) {
        let value = (normalized * 93.0).round().clamp(0.0, 93.0) as u8 + 1;
        self.element_selector
            .store(value, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn macro_values(&self) -> [f32; 4] {
        [
            self.mass.load(std::sync::atomic::Ordering::Relaxed),
            self.reactivity.load(std::sync::atomic::Ordering::Relaxed),
            self.state.load(std::sync::atomic::Ordering::Relaxed),
            self.radiance.load(std::sync::atomic::Ordering::Relaxed),
        ]
    }

    pub fn set_parameter(&self, index: usize, value: f32) {
        match ParameterId::from_index(index) {
            Some(ParameterId::ElementSelector) => self.set_element_selector_normalized(value),
            Some(ParameterId::Mass) => self
                .mass
                .store(value.clamp(0.0, 1.0), std::sync::atomic::Ordering::Relaxed),
            Some(ParameterId::Reactivity) => self
                .reactivity
                .store(value.clamp(0.0, 1.0), std::sync::atomic::Ordering::Relaxed),
            Some(ParameterId::State) => self
                .state
                .store(value.clamp(0.0, 1.0), std::sync::atomic::Ordering::Relaxed),
            Some(ParameterId::Radiance) => self
                .radiance
                .store(value.clamp(0.0, 1.0), std::sync::atomic::Ordering::Relaxed),
            None => {}
        }
    }

    pub fn get_parameter(&self, index: usize) -> f32 {
        match ParameterId::from_index(index) {
            Some(ParameterId::ElementSelector) => self.element_selector_normalized(),
            Some(ParameterId::Mass) => self.mass.load(std::sync::atomic::Ordering::Relaxed),
            Some(ParameterId::Reactivity) => {
                self.reactivity.load(std::sync::atomic::Ordering::Relaxed)
            }
            Some(ParameterId::State) => self.state.load(std::sync::atomic::Ordering::Relaxed),
            Some(ParameterId::Radiance) => self.radiance.load(std::sync::atomic::Ordering::Relaxed),
            None => 0.0,
        }
    }
}

/// Parameter info function for tests
pub fn parameter_info(index: usize) -> Option<ParameterInfoCompat> {
    match ParameterId::from_index(index) {
        Some(ParameterId::ElementSelector) => Some(ParameterInfoCompat {
            name: "Element Selector".to_string(),
            min_value: 1.0,
            max_value: 94.0,
            default_value: 1.0,
            step_count: Some(94),
        }),
        Some(ParameterId::Mass) => Some(ParameterInfoCompat {
            name: "Mass".to_string(),
            min_value: 0.0,
            max_value: 1.0,
            default_value: 0.5,
            step_count: None,
        }),
        Some(ParameterId::Reactivity) => Some(ParameterInfoCompat {
            name: "Reactivity".to_string(),
            min_value: 0.0,
            max_value: 1.0,
            default_value: 0.5,
            step_count: None,
        }),
        Some(ParameterId::State) => Some(ParameterInfoCompat {
            name: "State".to_string(),
            min_value: 0.0,
            max_value: 1.0,
            default_value: 0.5,
            step_count: None,
        }),
        Some(ParameterId::Radiance) => Some(ParameterInfoCompat {
            name: "Radiance".to_string(),
            min_value: 0.0,
            max_value: 1.0,
            default_value: 0.5,
            step_count: None,
        }),
        None => None,
    }
}

/// Compatibility struct for tests
#[derive(Debug, Clone)]
pub struct ParameterInfoCompat {
    /// Parameter name
    pub name: String,
    /// Minimum value
    pub min_value: f32,
    /// Maximum value
    pub max_value: f32,
    /// Default value
    pub default_value: f32,
    /// Step count for discrete parameters
    pub step_count: Option<i32>,
}
