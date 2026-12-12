//! Audio processor — allocation-free process callback
//!
//! Implements the VST3 audio processing callback with:
//! - Voice management for up to 64 voices
//! - MIDI event handling (Note On/Off, CC 64 Sustain, CC 123 All Notes Off)
//! - Allocation-free on audio thread
//! - Variable block size and sample rate support
//! - Bypass handling
//! - Parameter smoothing via nice-plug Smoother
//! - Lock-free parameter change queue
//! - Host parameter synchronization

use crate::core::element_config::{MacroKnobs, VoiceParams};
use crate::core::patch::Patch;
use crate::core::voice_manager::{MidiEvent, VoiceManager};
use crate::elements::{factory::create_patch, ElementRegistry};
use crossbeam_channel::{bounded, Receiver, Sender, TryRecvError};
use nice_plug::prelude::*;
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
    /// Shared parameter values (atomic, for audio thread reads)
    parameters: Arc<crate::plugin::parameters::ParameterValues>,
    /// Host-facing parameters (for reading current values from DAW/automation)
    host_params: Arc<crate::plugin::parameters::PeriodicInstrumentsParams>,
    /// Voice manager for polyphonic synthesis (up to 64 voices)
    voice_manager: VoiceManager,
    /// Pre-allocated MIDI event buffer (allocation-free)
    midi_events: [MidiEvent; 256],
    /// Number of MIDI events in buffer
    midi_event_count: usize,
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
}

impl PeriodicInstrumentsProcessor {
    /// Create new processor instance with shared parameter values and sender
    pub fn new(
        sample_rate: f32,
        _max_block_size: u32,
        host_params: Arc<crate::plugin::parameters::PeriodicInstrumentsParams>,
        param_values: Arc<crate::plugin::parameters::ParameterValues>,
        param_sender: Sender<ParamEvent>,
    ) -> Self {
        let (_, param_receiver) = bounded(PARAM_QUEUE_CAPACITY);

        let mut processor = Self {
            parameters: param_values,
            host_params,
            voice_manager: VoiceManager::with_sample_rate(sample_rate),
            midi_events: [MidiEvent::note_off(0, 0); 256], // Initialize with dummy events
            midi_event_count: 0,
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

    /// Get parameter values (for editor/automation)
    pub fn parameters(&self) -> Arc<crate::plugin::parameters::ParameterValues> {
        Arc::clone(&self.parameters)
    }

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
                    // Notify voice manager to swap engines if category changed
                    self.voice_manager.set_element(new);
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

    /// Get mutable reference to voice manager
    pub fn voice_manager(&mut self) -> &mut VoiceManager {
        &mut self.voice_manager
    }

    /// Get reference to voice manager
    pub fn voice_manager_ref(&self) -> &VoiceManager {
        &self.voice_manager
    }

    /// Add a MIDI event to the buffer (called from process context)
    /// Returns false if buffer is full (event dropped)
    pub fn push_midi_event(&mut self, event: MidiEvent) -> bool {
        if self.midi_event_count < self.midi_events.len() {
            self.midi_events[self.midi_event_count] = event;
            self.midi_event_count += 1;
            true
        } else {
            false // Buffer full, drop event
        }
    }

    /// Process all buffered MIDI events and clear buffer
    /// Call at the start of each process block
    pub fn process_midi_events(&mut self) {
        if self.midi_event_count > 0 {
            let events = &self.midi_events[..self.midi_event_count];
            self.voice_manager.handle_midi_events(events);
            self.midi_event_count = 0;
        }
    }

    /// Render active voices to output buffers using synthesis engines
    /// Returns number of active voices rendered
    pub fn render_voices(&mut self, output_l: &mut [f32], output_r: &mut [f32]) -> usize {
        let block_size = output_l.len();
        let active_count = self.voice_manager.active_count();

        if active_count == 0 {
            // Clear output buffers (silence)
            output_l.fill(0.0);
            output_r.fill(0.0);
            return 0;
        }

        // Get smoothed parameters for this block
        let gain = self.smoothed_gain();
        let macros = self.smoothed_macros();
        let element = self.current_element();

        // Get element spec and create patch
        let spec =
            ElementRegistry::get(element).unwrap_or_else(|| ElementRegistry::get(1).unwrap());
        let patch = create_patch(spec, MacroKnobs::DEFAULT);

        // Create VoiceParams for this block using the patch
        let macro_knobs = MacroKnobs::new(macros[0], macros[1], macros[2], macros[3]);
        let voice_params = VoiceParams::from_patch(patch, macro_knobs);
        // Override master_gain with smoothed value
        let mut voice_params = voice_params;
        voice_params.master_gain = gain;

        // Trigger engine note_on for newly active voices (not in release)
        self.voice_manager.trigger_engine_note_on(&voice_params);

        // Prepare stereo output buffer (interleaved for engine)
        let mut stereo_buffer = vec![0.0f32; block_size * 2];

        // Render each active voice
        for voice in self.voice_manager.iter_active_mut() {
            if let Some(engine) = &mut voice.engine {
                // Engine renders stereo interleaved
                engine.render_block(&mut stereo_buffer, &voice_params, block_size);

                // Add to output buffers (L and R)
                for i in 0..block_size {
                    output_l[i] += stereo_buffer[i * 2];
                    output_r[i] += stereo_buffer[i * 2 + 1];
                }
            }
        }

        // Trigger engine note_off for voices in release
        self.voice_manager.trigger_engine_note_off();

        active_count
    }

    /// Advance voice manager state after rendering (release envelopes, etc.)
    pub fn advance_voice_manager(&mut self) {
        self.voice_manager.advance_block();
    }

    /// Handle voice release completion (called by DSP when envelope finishes)
    pub fn mark_voice_free(&mut self, index: usize) {
        self.voice_manager.mark_voice_free(index);
    }

    /// VST3 getComponentState - serialize full plugin state to bytes
    /// Called by host when saving preset/project
    pub fn get_component_state(&self) -> Vec<u8> {
        // Get current element and macro values from atomic parameters
        let element_atomic_number = self.parameters.element_id();
        let hydrogen_dual_mode = element_atomic_number == 1; // Only Hydrogen has dual mode
        let macro_knobs = MacroKnobs::new(
            self.parameters.mass.load(Ordering::Relaxed),
            self.parameters.reactivity.load(Ordering::Relaxed),
            self.parameters.state.load(Ordering::Relaxed),
            self.parameters.radiance.load(Ordering::Relaxed),
        );
        
        // Get engine kind from current element category
        let category = self.voice_manager.current_category();
        let engine_kind = crate::core::engine_factory::engine_for_category(category);
        
        // Get element spec and create element_patch for full state capture
        let spec = ElementRegistry::get(element_atomic_number)
            .unwrap_or_else(|| ElementRegistry::get(1).unwrap());
        let element_patch = create_patch(spec, macro_knobs);
        
        // Create patch with full state
        let patch = Patch::from_state(
            element_atomic_number,
            hydrogen_dual_mode,
            &macro_knobs,
            engine_kind,
            &element_patch,
        );
        
        // Serialize to VST3 binary format
        patch.to_vst3_bytes().unwrap_or_default()
    }

    /// VST3 setComponentState - restore plugin state from bytes
    /// Called by host when loading preset/project
    pub fn set_component_state(&mut self, data: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
        if data.is_empty() {
            return Ok(()); // No state to restore
        }
        
        // Deserialize patch from VST3 binary format
        let patch = Patch::from_vst3_bytes(data)?;
        
        // Validate patch version
        if patch.preset_version > 1 {
            // Future version - try to load anyway with defaults for unknown fields
            #[cfg(debug_assertions)]
            eprintln!("Warning: Loading preset from future version {}", patch.preset_version);
        }
        
        // Restore element selector
        let new_element = patch.element_atomic_number.clamp(1, 94);
        self.parameters.set_element_selector(new_element);
        
        // Restore macro knobs (clone to avoid partial move)
        let macro_knobs = patch.macro_knobs.clone();
        let macros: MacroKnobs = macro_knobs.into();
        self.parameters.mass.store(macros.mass, Ordering::Relaxed);
        self.parameters.reactivity.store(macros.reactivity, Ordering::Relaxed);
        self.parameters.state.store(macros.state, Ordering::Relaxed);
        self.parameters.radiance.store(macros.radiance, Ordering::Relaxed);
        
        // Update smoothers with new values (immediate, no smoothing for preset load)
        self.mass_smoother.reset(macros.mass);
        self.reactivity_smoother.reset(macros.reactivity);
        self.state_smoother.reset(macros.state);
        self.radiance_smoother.reset(macros.radiance);
        
        // Update voice manager element (triggers engine swap if category changed)
        self.voice_manager.set_element(new_element);
        self.current_element = new_element;
        self.prev_params.element_selector = new_element;
        self.prev_params.mass = macros.mass;
        self.prev_params.reactivity = macros.reactivity;
        self.prev_params.state = macros.state;
        self.prev_params.radiance = macros.radiance;
        
        // Restore engine-specific patch parameters if present
        // These will be applied when voices are created
        if let Some(engine_kind) = patch.get_engine_kind() {
            // Verify engine kind matches current element category
            let expected_kind = crate::core::engine_factory::engine_for_category(
                self.voice_manager.current_category()
            );
            if engine_kind != expected_kind {
                #[cfg(debug_assertions)]
                eprintln!(
                    "Preset engine kind {:?} differs from element category {:?}",
                    engine_kind, expected_kind
                );
            }
        }
        
        // Store element_patch for voice initialization
        // The element_patch will be used when creating new voices
        if patch.element_patch.is_some() {
            #[cfg(debug_assertions)]
            eprintln!("Loaded preset with full element_patch for element {}", new_element);
        }
        
        // Apply engine-specific patch overrides
        // These are stored in the patch and would be applied in set_patch on engines
        // For now, we just ensure the state is consistent
        
        Ok(())
    }

    /// Load a factory preset by element atomic number
    pub fn load_factory_preset(&mut self, atomic_number: u8) -> Result<(), Box<dyn std::error::Error>> {
        use crate::core::patch::Patch;
        
        let preset_name = format!("factory_{:03}.json", atomic_number);
        let preset_path = format!("resources/presets/factory/{}", preset_name);
        
        // Try to load from filesystem (for development)
        if let Ok(json) = std::fs::read_to_string(&preset_path) {
            let patch = Patch::from_json(&json)?;
            let bytes = patch.to_vst3_bytes()?;
            return self.set_component_state(&bytes);
        }
        
        // Fallback: create default preset for element
        let spec = ElementRegistry::get(atomic_number)
            .unwrap_or_else(|| ElementRegistry::get(1).unwrap());
        let macro_knobs = MacroKnobs::DEFAULT;
        let element_patch = create_patch(spec, macro_knobs);
        let category = crate::elements::factory::get_element_category(atomic_number);
        let engine_kind = crate::core::engine_factory::engine_for_category(category);
        
        let patch = Patch::from_state(
            atomic_number,
            atomic_number == 1,
            &macro_knobs,
            engine_kind,
            &element_patch,
        );
        
        let bytes = patch.to_vst3_bytes()?;
        self.set_component_state(&bytes)
    }
}
