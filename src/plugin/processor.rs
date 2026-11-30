//! Audio processor — allocation-free process callback
//!
//! Implements the VST3 audio processing callback with:
//! - Silence output (stub implementation)
//! - Allocation-free on audio thread
//! - Variable block size and sample rate support
//! - Bypass handling
//! - Parameter smoothing via nice-plug Smoother
//! - Lock-free parameter change queue
//! - Host parameter synchronization

<<<<<<< HEAD
use crossbeam_channel::{bounded, Receiver, Sender, TryRecvError};
use nice_plug::prelude::*;
=======
use std::sync::Arc;
>>>>>>> master
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Maximum supported block size
pub const MAX_BLOCK_SIZE: usize = 4096;

/// Parameter change events for lock-free queue
#[derive(Debug, Clone, Copy)]
pub enum ParamEvent {
    /// Continuous parameter changed (index, normalized value)
    ParameterChanged { index: usize, value: f32 },
    /// Element selector changed (old atomic number, new atomic number)
    ElementChanged { old: u8, new: u8 },
}

/// Queue capacity for parameter change events
const PARAM_QUEUE_CAPACITY: usize = 32;

/// Previous parameter values for change detection
#[derive(Debug, Clone, Copy, Default)]
struct PreviousParamValues {
    master_gain: f32,
    element_selector: u8,
    mass: f32,
    reactivity: f32,
    state: f32,
    radiance: f32,
}

impl PreviousParamValues {
    fn new() -> Self {
        Self {
            master_gain: 1.0,
            element_selector: 1,
            mass: 0.5,
            reactivity: 0.5,
            state: 0.5,
            radiance: 0.5,
        }
    }
}

/// Audio processor state
pub struct PeriodicInstrumentsProcessor {
<<<<<<< HEAD
    /// Shared parameter values (atomic, for audio thread reads)
    parameters: Arc<crate::plugin::parameters::ParameterValues>,
    /// Host-facing parameters (for reading current values from DAW/automation)
    host_params: Arc<crate::plugin::parameters::PeriodicInstrumentsParams>,
    /// Bypass state
    bypassed: AtomicBool,
    /// Sample rate for smoothing calculations
    sample_rate: f32,
    /// Smoother for Master Gain (linear 0.0–2.0)
    gain_smoother: Smoother<f32>,
    /// Smoother for Mass (0.0–1.0)
    mass_smoother: Smoother<f32>,
    /// Smoother for Reactivity (0.0–1.0)
    reactivity_smoother: Smoother<f32>,
    /// Smoother for State (0.0–1.0)
    state_smoother: Smoother<f32>,
    /// Smoother for Radiance (0.0–1.0)
    radiance_smoother: Smoother<f32>,
    /// Sender for parameter change events (host thread)
    param_sender: Sender<ParamEvent>,
    /// Receiver for parameter change events (audio thread)
    param_receiver: Receiver<ParamEvent>,
    /// Current element (for detecting changes)
    current_element: u8,
    /// Previous parameter values for change detection
    prev_params: PreviousParamValues,
=======
    /// Shared parameter values
    parameters: Arc<crate::plugin::parameters::ParameterValues>,
    /// Current sample rate
    sample_rate: f32,
    /// Current maximum block size
    max_block_size: u32,
    /// Bypass state
    bypassed: AtomicBool,
    /// Processing active flag
    active: AtomicBool,
>>>>>>> master
}

impl PeriodicInstrumentsProcessor {
    /// Create new processor instance
<<<<<<< HEAD
    pub fn new(
        sample_rate: f32,
        _max_block_size: u32,
        host_params: Arc<crate::plugin::parameters::PeriodicInstrumentsParams>,
    ) -> Self {
        let parameters = crate::plugin::parameters::ParameterValues::new();
        let (param_sender, param_receiver) = bounded(PARAM_QUEUE_CAPACITY);

        let mut processor = Self {
            parameters,
            host_params,
            bypassed: AtomicBool::new(false),
            sample_rate,
            gain_smoother: Smoother::none(),
            mass_smoother: Smoother::none(),
            reactivity_smoother: Smoother::none(),
            state_smoother: Smoother::none(),
            radiance_smoother: Smoother::none(),
            param_sender,
            param_receiver,
            current_element: 1, // Hydrogen default
            prev_params: PreviousParamValues::new(),
        };

        // Initialize smoothers with default values and 10ms time constant
        processor.init_smoothers(sample_rate);
        processor
    }

    /// Initialize smoothers with default values and time constant
    fn init_smoothers(&mut self, sample_rate: f32) {
        // Default smoothing time constant: 10 ms
        let time_constant = 0.01; // seconds

        self.gain_smoother = Smoother::new(SmoothingStyle::Linear(time_constant));
        self.mass_smoother = Smoother::new(SmoothingStyle::Linear(time_constant));
        self.reactivity_smoother = Smoother::new(SmoothingStyle::Linear(time_constant));
        self.state_smoother = Smoother::new(SmoothingStyle::Linear(time_constant));
        self.radiance_smoother = Smoother::new(SmoothingStyle::Linear(time_constant));

        // Set initial target values from host params
        let gain = self.host_params.master_gain.value();
        let macros = [
            self.host_params.mass.value(),
            self.host_params.reactivity.value(),
            self.host_params.state.value(),
            self.host_params.radiance.value(),
        ];
        let element = self.host_params.element_selector.value().atomic_number();

        self.gain_smoother.set_target(sample_rate, gain);
        self.mass_smoother.set_target(sample_rate, macros[0]);
        self.reactivity_smoother.set_target(sample_rate, macros[1]);
        self.state_smoother.set_target(sample_rate, macros[2]);
        self.radiance_smoother.set_target(sample_rate, macros[3]);

        // Reset to current values (no smoothing on init)
        self.gain_smoother.reset(gain);
        self.mass_smoother.reset(macros[0]);
        self.reactivity_smoother.reset(macros[1]);
        self.state_smoother.reset(macros[2]);
        self.radiance_smoother.reset(macros[3]);

        // Initialize atomic parameter values and previous values
        self.parameters.master_gain.store(gain, Ordering::Relaxed);
        self.parameters.mass.store(macros[0], Ordering::Relaxed);
        self.parameters
            .reactivity
            .store(macros[1], Ordering::Relaxed);
        self.parameters.state.store(macros[2], Ordering::Relaxed);
        self.parameters.radiance.store(macros[3], Ordering::Relaxed);
        self.parameters.set_element_selector(element);

        self.prev_params.master_gain = gain;
        self.prev_params.mass = macros[0];
        self.prev_params.reactivity = macros[1];
        self.prev_params.state = macros[2];
        self.prev_params.radiance = macros[3];
        self.prev_params.element_selector = element;
        self.current_element = element;
    }

=======
    pub fn new(sample_rate: f32, max_block_size: u32) -> Self {
        let max_block = max_block_size as usize;
        assert!(max_block <= MAX_BLOCK_SIZE, "Block size exceeds maximum");

        Self {
            parameters: crate::plugin::parameters::ParameterValues::new(),
            sample_rate,
            max_block_size,
            bypassed: AtomicBool::new(false),
            active: AtomicBool::new(false),
        }
    }

>>>>>>> master
    /// Get parameter values (for editor/automation)
    pub fn parameters(&self) -> Arc<crate::plugin::parameters::ParameterValues> {
        Arc::clone(&self.parameters)
    }
<<<<<<< HEAD

    /// Get the parameter event sender (for host thread)
    pub fn param_sender(&self) -> &Sender<ParamEvent> {
        &self.param_sender
    }

    /// Get the parameter event receiver (for audio thread)
    pub fn param_receiver(&self) -> &Receiver<ParamEvent> {
        &self.param_receiver
    }

    /// Set bypass state
    pub fn set_bypass(&mut self, bypassed: bool) {
        self.bypassed.store(bypassed, Ordering::Relaxed);
    }

    /// Get smoothed Master Gain (linear 0.0–2.0)
    pub fn smoothed_gain(&mut self) -> f32 {
        self.gain_smoother.next()
    }

    /// Get smoothed macro knobs [Mass, Reactivity, State, Radiance] (0.0–1.0 each)
    pub fn smoothed_macros(&mut self) -> [f32; 4] {
        [
            self.mass_smoother.next(),
            self.reactivity_smoother.next(),
            self.state_smoother.next(),
            self.radiance_smoother.next(),
        ]
    }

    /// Get current element (atomic number 1–94) — no smoothing for discrete parameter
    pub fn current_element(&self) -> u8 {
        self.current_element
    }

    /// Reset smoothers to current parameter values
    pub fn reset_smoothers(&mut self) {
        self.gain_smoother
            .reset(self.parameters.master_gain_linear());
        let macros = self.parameters.macro_values();
        self.mass_smoother.reset(macros[0]);
        self.reactivity_smoother.reset(macros[1]);
        self.state_smoother.reset(macros[2]);
        self.radiance_smoother.reset(macros[3]);
        self.current_element = self.parameters.element_id();
    }

    /// Update smoother targets from atomic parameter values
    pub fn update_smoother_targets(&mut self) {
        self.gain_smoother
            .set_target(self.sample_rate, self.parameters.master_gain_linear());
        let macros = self.parameters.macro_values();
        self.mass_smoother.set_target(self.sample_rate, macros[0]);
        self.reactivity_smoother
            .set_target(self.sample_rate, macros[1]);
        self.state_smoother.set_target(self.sample_rate, macros[2]);
        self.radiance_smoother
            .set_target(self.sample_rate, macros[3]);
    }

    /// Update element if changed
    pub fn update_element_if_changed(&mut self) {
        let new_element = self.parameters.element_id();
        if new_element != self.current_element {
            let _old = self.current_element;
            self.current_element = new_element;
            // Notify engine of element change (would go to DSP in Task 004)
            #[cfg(debug_assertions)]
            eprintln!(
                "Element changed (from atomics): {} -> {}",
                _old, new_element
            );
        }
    }

    /// Drain parameter change queue and update smoothers
    /// Call at the start of each process() block
    pub fn drain_param_events(&mut self) {
        loop {
            match self.param_receiver.try_recv() {
                Ok(ParamEvent::ParameterChanged { index, value }) => {
                    self.handle_parameter_changed(index, value);
                }
                Ok(ParamEvent::ElementChanged { old: _old, new }) => {
                    self.current_element = new;
                    // Element change notification would go to DSP engine here
                    #[cfg(debug_assertions)]
                    eprintln!("Element changed: {} -> {}", _old, new);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    // Sender dropped - shouldn't happen in normal operation
                    break;
                }
            }
        }
    }

    /// Handle a parameter change event from the queue
    fn handle_parameter_changed(&mut self, index: usize, value: f32) {
        use crate::plugin::parameters::ParameterId;

        match ParameterId::from_index(index) {
            Some(ParameterId::MasterGain) => {
                // Value is normalized 0.0–1.0, convert to linear 0.0–2.0
                let linear_gain = value * 2.0;
                self.gain_smoother.set_target(self.sample_rate, linear_gain);
            }
            Some(ParameterId::ElementSelector) => {
                // Element selector is handled via ElementChanged event
                // This path shouldn't be hit for element selector
            }
            Some(ParameterId::Mass) => {
                self.mass_smoother.set_target(self.sample_rate, value);
            }
            Some(ParameterId::Reactivity) => {
                self.reactivity_smoother.set_target(self.sample_rate, value);
            }
            Some(ParameterId::State) => {
                self.state_smoother.set_target(self.sample_rate, value);
            }
            Some(ParameterId::Radiance) => {
                self.radiance_smoother.set_target(self.sample_rate, value);
            }
            None => {}
        }
    }

    /// Synchronize host-facing parameters to atomic storage and queue
    /// Call at the start of each process() block before draining the queue
    pub fn sync_host_params(&mut self) {
        use crate::plugin::parameters::ParameterId;

        // Read current values from host params
        let gain = self.host_params.master_gain.value();
        let mass = self.host_params.mass.value();
        let reactivity = self.host_params.reactivity.value();
        let state = self.host_params.state.value();
        let radiance = self.host_params.radiance.value();
        let element = self.host_params.element_selector.value().atomic_number();

        // Check for changes and update atomic storage + send queue events
        // Master Gain (index 0)
        if (gain - self.prev_params.master_gain).abs() > f32::EPSILON {
            self.parameters.master_gain.store(gain, Ordering::Relaxed);
            let _ = self.param_sender.try_send(ParamEvent::ParameterChanged {
                index: ParameterId::MasterGain.index(),
                value: gain * 0.5, // Normalize 0.0–2.0 to 0.0–1.0
            });
            self.prev_params.master_gain = gain;
        }

        // Mass (index 2)
        if (mass - self.prev_params.mass).abs() > f32::EPSILON {
            self.parameters.mass.store(mass, Ordering::Relaxed);
            let _ = self.param_sender.try_send(ParamEvent::ParameterChanged {
                index: ParameterId::Mass.index(),
                value: mass,
            });
            self.prev_params.mass = mass;
        }

        // Reactivity (index 3)
        if (reactivity - self.prev_params.reactivity).abs() > f32::EPSILON {
            self.parameters
                .reactivity
                .store(reactivity, Ordering::Relaxed);
            let _ = self.param_sender.try_send(ParamEvent::ParameterChanged {
                index: ParameterId::Reactivity.index(),
                value: reactivity,
            });
            self.prev_params.reactivity = reactivity;
        }

        // State (index 4)
        if (state - self.prev_params.state).abs() > f32::EPSILON {
            self.parameters.state.store(state, Ordering::Relaxed);
            let _ = self.param_sender.try_send(ParamEvent::ParameterChanged {
                index: ParameterId::State.index(),
                value: state,
            });
            self.prev_params.state = state;
        }

        // Radiance (index 5)
        if (radiance - self.prev_params.radiance).abs() > f32::EPSILON {
            self.parameters.radiance.store(radiance, Ordering::Relaxed);
            let _ = self.param_sender.try_send(ParamEvent::ParameterChanged {
                index: ParameterId::Radiance.index(),
                value: radiance,
            });
            self.prev_params.radiance = radiance;
        }

        // Element Selector (index 1) - discrete, no smoothing
        if element != self.prev_params.element_selector {
            self.parameters.set_element_selector(element);
            let _ = self.param_sender.try_send(ParamEvent::ElementChanged {
                old: self.prev_params.element_selector,
                new: element,
            });
            self.prev_params.element_selector = element;
        }
    }

    /// Update sample rate (called from activate)
    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate;
        // Reinitialize smoothers with new sample rate
        self.init_smoothers(sample_rate);
    }
}
=======

    /// Set bypass state
    pub fn set_bypass(&mut self, bypassed: bool) {
        self.bypassed.store(bypassed, Ordering::Relaxed);
    }
}
>>>>>>> master
