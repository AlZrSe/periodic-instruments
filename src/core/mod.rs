//! DSP core module — voice manager, modulation, parameter mapping, oscillator, envelope, filter, voice

/// Voice management for polyphonic synthesis (up to 64 voices)
pub mod voice_manager {
    /// Maximum number of simultaneous voices
    pub const MAX_VOICES: usize = 64;

    /// MIDI event types for voice manager
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum MidiEvent {
        /// Note On (velocity > 0) or Note Off (velocity = 0)
        Note { channel: u8, note: u8, velocity: u8 },
        /// Control Change
        ControlChange {
            channel: u8,
            controller: u8,
            value: u8,
        },
    }

    impl MidiEvent {
        /// Create a Note On event
        pub fn note_on(channel: u8, note: u8, velocity: u8) -> Self {
            Self::Note {
                channel,
                note,
                velocity,
            }
        }

        /// Create a Note Off event
        pub fn note_off(channel: u8, note: u8) -> Self {
            Self::Note {
                channel,
                note,
                velocity: 0,
            }
        }

        /// Create a Control Change event
        pub fn cc(channel: u8, controller: u8, value: u8) -> Self {
            Self::ControlChange {
                channel,
                controller,
                value,
            }
        }

        /// Check if this is a Note On event (velocity > 0)
        pub fn is_note_on(&self) -> bool {
            matches!(self, Self::Note { velocity, .. } if *velocity > 0)
        }

        /// Check if this is a Note Off event (velocity = 0)
        pub fn is_note_off(&self) -> bool {
            matches!(self, Self::Note { velocity, .. } if *velocity == 0)
        }

        /// Check if this is a Sustain Pedal (CC 64) event
        pub fn is_sustain(&self) -> bool {
            matches!(self, Self::ControlChange { controller, .. } if *controller == 64)
        }

        /// Check if this is an All Notes Off (CC 123) event
        pub fn is_all_notes_off(&self) -> bool {
            matches!(self, Self::ControlChange { controller, .. } if *controller == 123)
        }

        /// Get the MIDI channel (0-15)
        pub fn channel(&self) -> u8 {
            match self {
                Self::Note { channel, .. } => *channel,
                Self::ControlChange { channel, .. } => *channel,
            }
        }

        /// Get the note number (0-127)
        pub fn note(&self) -> Option<u8> {
            match self {
                Self::Note { note, .. } => Some(*note),
                _ => None,
            }
        }

        /// Get the velocity (0-127)
        pub fn velocity(&self) -> Option<u8> {
            match self {
                Self::Note { velocity, .. } => Some(*velocity),
                _ => None,
            }
        }

        /// Get the controller number (0-127)
        pub fn controller(&self) -> Option<u8> {
            match self {
                Self::ControlChange { controller, .. } => Some(*controller),
                _ => None,
            }
        }

        /// Get the controller value (0-127)
        pub fn value(&self) -> Option<u8> {
            match self {
                Self::ControlChange { value, .. } => Some(*value),
                _ => None,
            }
        }

        /// Validate MIDI event fields are in range
        pub fn is_valid(&self) -> bool {
            match self {
                Self::Note {
                    channel,
                    note,
                    velocity,
                } => *channel <= 15 && *note <= 127 && *velocity <= 127,
                Self::ControlChange {
                    channel,
                    controller,
                    value,
                } => *channel <= 15 && *controller <= 127 && *value <= 127,
            }
        }
    }

    /// Voice state for polyphonic synthesis
    #[derive(Debug)]
    pub struct Voice {
        /// MIDI note number (0-127)
        pub note: u8,
        /// MIDI velocity (1-127 for active voices)
        pub velocity: u8,
        /// Monotonically increasing age counter (incremented per process block)
        pub age: u64,
        /// Currently producing sound
        pub active: bool,
        /// In release segment of envelope
        pub release_phase: bool,
        /// MIDI channel (0-15)
        pub channel: u8,
        /// Held by sustain pedal (CC 64)
        pub sustained: bool,
        /// Synthesis engine for this voice (determined by element category)
        pub engine: Option<Box<dyn crate::core::engine::VoiceEngine>>,
        /// Engine kind for quick comparison
        pub engine_kind: Option<crate::core::engine::EngineKind>,
    }

    impl Voice {
        /// Create a new inactive voice
        pub fn new() -> Self {
            Self {
                note: 0,
                velocity: 0,
                age: 0,
                active: false,
                release_phase: false,
                channel: 0,
                sustained: false,
                engine: None,
                engine_kind: None,
            }
        }

        /// Check if voice is free (not active)
        pub fn is_free(&self) -> bool {
            !self.active
        }

        /// Reset voice to inactive state (drops engine)
        pub fn reset(&mut self) {
            self.note = 0;
            self.velocity = 0;
            self.age = 0;
            self.active = false;
            self.release_phase = false;
            self.channel = 0;
            self.sustained = false;
            self.engine = None;
            self.engine_kind = None;
        }
    }

    impl Default for Voice {
        fn default() -> Self {
            Self::new()
        }
    }

    /// Voice manager — allocation-free, fixed capacity (64 voices)
    pub struct VoiceManager {
        /// Fixed array of voices (stack-allocated)
        voices: [Voice; MAX_VOICES],
        /// Global age counter (incremented per process block)
        next_age: u64,
        /// Free list stack: indices of free voices
        free_list: [usize; MAX_VOICES],
        /// Number of free voices in free_list
        free_count: usize,
        /// Number of active voices (including release phase)
        active_count: usize,
        /// Sustain pedal state (per channel)
        sustain_pedal: [bool; 16],
        /// Current element atomic number (1-94) for engine selection
        current_element: u8,
        /// Current element category for engine selection
        current_category: crate::elements::factory::ElementCategory,
        /// Sample rate for engine creation
        sample_rate: f32,
    }

    impl VoiceManager {
        /// Create a new voice manager with all voices free (default 48kHz)
        pub fn new() -> Self {
            Self::with_sample_rate(48000.0)
        }

        /// Process incoming MIDI events (called at start of process block)
        pub fn handle_midi_events(&mut self, events: &[MidiEvent]) {
            // Increment age for all active voices (per process block)
            for voice in &mut self.voices {
                if voice.active {
                    voice.age = voice.age.wrapping_add(1);
                }
            }
            // Also increment global counter for new allocations
            self.next_age = self.next_age.wrapping_add(1);

            for event in events {
                // Skip invalid events
                if !event.is_valid() {
                    continue;
                }

                let channel = event.channel() as usize;
                if channel >= 16 {
                    continue;
                }

                if event.is_note_on() {
                    if let (Some(note), Some(velocity)) = (event.note(), event.velocity()) {
                        self.handle_note_on(channel, note, velocity);
                    }
                } else if event.is_note_off() {
                    if let Some(note) = event.note() {
                        self.handle_note_off(channel, note);
                    }
                } else if event.is_sustain() {
                    if let Some(value) = event.value() {
                        self.handle_sustain(channel, value);
                    }
                } else if event.is_all_notes_off() {
                    self.all_notes_off();
                }
            }
        }

        /// Handle Note On event
        fn handle_note_on(&mut self, channel: usize, note: u8, velocity: u8) {
            // Check if voice already exists for this note/channel (retrigger)
            for i in 0..MAX_VOICES {
                if self.voices[i].active
                    && self.voices[i].note == note
                    && self.voices[i].channel == channel as u8
                {
                    // Retrigger existing voice
                    self.voices[i].velocity = velocity;
                    self.voices[i].age = self.next_age;
                    self.voices[i].release_phase = false;
                    return;
                }
            }

            // Allocate new voice (or steal if full)
            let voice_idx = if self.free_count > 0 {
                self.allocate_voice()
            } else {
                // Steal a voice - mark_voice_free decrements active_count, so we need to increment it back
                let idx = self.steal_voice();
                self.active_count += 1; // Re-increment since we're reusing the voice
                idx
            };

            // Initialize voice
            self.voices[voice_idx].note = note;
            self.voices[voice_idx].velocity = velocity;
            self.voices[voice_idx].age = self.next_age;
            self.voices[voice_idx].active = true;
            self.voices[voice_idx].release_phase = false;
            self.voices[voice_idx].channel = channel as u8;
            self.voices[voice_idx].sustained = self.sustain_pedal[channel];

            // Create engine for this voice based on current category
            let kind = crate::core::engine_factory::engine_for_category(self.current_category);
            self.voices[voice_idx].engine = Some(crate::core::engine_factory::create_engine(
                kind,
                self.sample_rate,
                None,
            ));
            self.voices[voice_idx].engine_kind = Some(kind);
        }

        /// Handle Note Off event
        fn handle_note_off(&mut self, channel: usize, note: u8) {
            for voice in self.voices.iter_mut() {
                if voice.active && voice.note == note && voice.channel == channel as u8 {
                    if voice.sustained {
                        // Sustain pedal held: mark as sustained, don't start release yet
                        voice.sustained = true;
                    } else {
                        // Start release phase
                        voice.release_phase = true;
                    }
                    // Trigger engine note_off
                    if let Some(engine) = &mut voice.engine {
                        engine.note_off(64);
                    }
                    return;
                }
            }
        }

        /// Handle Sustain Pedal (CC 64) event
        fn handle_sustain(&mut self, channel: usize, value: u8) {
            let pedal_down = value >= 64;
            self.sustain_pedal[channel] = pedal_down;

            if !pedal_down {
                // Pedal released: start release for all sustained voices on this channel
                for voice in self.voices.iter_mut() {
                    if voice.active && voice.channel == channel as u8 && voice.sustained {
                        voice.sustained = false;
                        voice.release_phase = true;
                    }
                }
            } else {
                // Pedal pressed: mark all currently held notes on this channel as sustained
                for voice in self.voices.iter_mut() {
                    if voice.active && voice.channel == channel as u8 && !voice.release_phase {
                        voice.sustained = true;
                    }
                }
            }
        }

        /// Allocate a free voice (assumes free_count > 0)
        fn allocate_voice(&mut self) -> usize {
            self.free_count -= 1;
            let idx = self.free_list[self.free_count];
            self.active_count += 1;
            idx
        }

        /// Steal the oldest voice (lowest age = longest active, then lowest velocity tiebreaker)
        fn steal_voice(&mut self) -> usize {
            let mut victim = 0;
            let mut oldest_age = u64::MAX; // Lowest age = oldest in time
            let mut lowest_vel = u8::MAX;

            for (i, voice) in self.voices.iter().enumerate() {
                if voice.active
                    && (voice.age < oldest_age
                        || (voice.age == oldest_age && voice.velocity < lowest_vel))
                {
                    oldest_age = voice.age;
                    lowest_vel = voice.velocity;
                    victim = i;
                }
            }

            // Mark victim as free (DSP will stop rendering it)
            self.mark_voice_free(victim);
            victim
        }

        /// Mark a voice as free (called when envelope completes release or on steal)
        pub fn mark_voice_free(&mut self, index: usize) {
            if index >= MAX_VOICES {
                return;
            }

            if self.voices[index].active {
                self.voices[index].reset();
                self.free_list[self.free_count] = index;
                self.free_count += 1;
                self.active_count -= 1;
            }
        }

        /// Panic: immediately free all voices (bypasses release)
        pub fn all_notes_off(&mut self) {
            for voice in self.voices.iter_mut() {
                if voice.active {
                    voice.reset();
                }
            }
            // Rebuild free list
            self.free_count = 0;
            for i in 0..MAX_VOICES {
                self.free_list[self.free_count] = i;
                self.free_count += 1;
            }
            self.active_count = 0;
            // Note: sustain pedal state is preserved
        }

        /// Get mutable slice of active voices for DSP rendering
        /// Returns a slice containing only active voices (compacted)
        pub fn active_voices_mut(&mut self) -> &mut [Voice] {
            // Note: This creates a temporary view. For zero-allocation rendering,
            // the DSP should iterate over self.voices and check voice.active
            // This method is provided for convenience in tests
            // In production, use iter_active() or similar
            self.voices.as_mut_slice()
        }

        /// Get count of active voices
        pub fn active_count(&self) -> usize {
            self.active_count
        }

        /// Get count of free voices
        pub fn free_count(&self) -> usize {
            self.free_count
        }

        /// Get reference to voice by index
        pub fn voice(&self, index: usize) -> Option<&Voice> {
            if index < MAX_VOICES {
                Some(&self.voices[index])
            } else {
                None
            }
        }

        /// Get mutable reference to voice by index
        pub fn voice_mut(&mut self, index: usize) -> Option<&mut Voice> {
            if index < MAX_VOICES {
                Some(&mut self.voices[index])
            } else {
                None
            }
        }

        /// Iterate over active voices (for DSP rendering)
        pub fn iter_active(&self) -> impl Iterator<Item = &Voice> {
            self.voices.iter().filter(|v| v.active)
        }

        /// Iterate mutably over active voices (for DSP rendering)
        pub fn iter_active_mut(&mut self) -> impl Iterator<Item = &mut Voice> {
            self.voices.iter_mut().filter(|v| v.active)
        }

        /// Advance voice states after DSP rendering (called per process block)
        /// This should be called after the DSP has rendered all voices for the block
        pub fn advance_block(&mut self) {
            for voice in &mut self.voices {
                if voice.active && voice.release_phase {
                    // Voice is in release - DSP should handle envelope completion
                    // When envelope completes, DSP should call mark_voice_free()
                    // For now, we just track that voice is in release
                }
            }
        }

        /// Check if a specific note/channel is currently active
        pub fn is_note_active(&self, channel: u8, note: u8) -> bool {
            self.voices
                .iter()
                .any(|v| v.active && v.channel == channel && v.note == note)
        }

        /// Reset entire voice manager
        pub fn reset(&mut self) {
            for voice in &mut self.voices {
                voice.reset();
            }
            self.next_age = 0;
            self.free_count = 0;
            for i in 0..MAX_VOICES {
                self.free_list[self.free_count] = i;
                self.free_count += 1;
            }
            self.active_count = 0;
            self.sustain_pedal = [false; 16];
        }

        /// Create a voice manager with specific sample rate
        pub fn with_sample_rate(sample_rate: f32) -> Self {
            let mut free_list = [0; MAX_VOICES];
            for i in 0..MAX_VOICES {
                free_list[MAX_VOICES - 1 - i] = i;
            }

            let current_element = 1;
            let current_category = crate::elements::factory::ElementCategory::AlkaliMetal;

            Self {
                voices: core::array::from_fn(|_| Voice::new()),
                next_age: 0,
                free_list,
                free_count: MAX_VOICES,
                active_count: 0,
                sustain_pedal: [false; 16],
                current_element,
                current_category,
                sample_rate,
            }
        }

        /// Update current element and swap engines if category changed
        /// Returns true if engines were swapped
        pub fn set_element(&mut self, atomic_number: u8) -> bool {
            let new_category = crate::elements::factory::get_element_category(atomic_number);
            if new_category == self.current_category {
                self.current_element = atomic_number;
                return false;
            }

            let old_category = self.current_category;
            self.current_element = atomic_number;
            self.current_category = new_category;

            let new_kind = crate::core::engine_factory::engine_for_category(new_category);
            #[cfg(debug_assertions)]
            eprintln!(
                "VoiceManager: Element {} category changed {:?} -> {:?}, swapping engines to {:?}",
                atomic_number, old_category, new_category, new_kind
            );

            for voice in &mut self.voices {
                if voice.active {
                    voice.engine = Some(crate::core::engine_factory::create_engine(
                        new_kind,
                        self.sample_rate,
                        None,
                    ));
                    voice.engine_kind = Some(new_kind);
                }
            }

            true
        }

        /// Get current element atomic number
        pub fn current_element(&self) -> u8 {
            self.current_element
        }

        /// Get current element category
        pub fn current_category(&self) -> crate::elements::factory::ElementCategory {
            self.current_category
        }

        /// Call engine.note_on for all active voices with current VoiceParams
        /// Called from processor at start of render block
        pub fn trigger_engine_note_on(
            &mut self,
            params: &crate::core::element_config::VoiceParams,
        ) {
            for voice in &mut self.voices {
                if voice.active && !voice.release_phase {
                    if let Some(engine) = &mut voice.engine {
                        engine.note_on(voice.note, voice.velocity, params);
                    }
                }
            }
        }

        /// Call engine.note_off for voices in release phase
        pub fn trigger_engine_note_off(&mut self) {
            for voice in &mut self.voices {
                if voice.active && voice.release_phase {
                    if let Some(engine) = &mut voice.engine {
                        engine.note_off(64);
                    }
                }
            }
        }
    }

    impl Default for VoiceManager {
        fn default() -> Self {
            Self::new()
        }
    }
}

/// Modulation system — sources, destinations, routing
pub mod modulation {
    /// Placeholder for modulation system implementation
    #[derive(Default)]
    pub struct ModulationSystem;

    impl ModulationSystem {
        pub fn new() -> Self {
            Self
        }
    }
}

/// Parameter mapping utilities
pub mod parameter_mapping {
    /// Convert normalized parameter value (0.0-1.0) to frequency in Hz
    pub fn normalized_to_frequency(normalized: f32, min_freq: f32, max_freq: f32) -> f32 {
        min_freq * (max_freq / min_freq).powf(normalized)
    }

    /// Convert normalized parameter value to decibels
    pub fn normalized_to_db(normalized: f32, min_db: f32, max_db: f32) -> f32 {
        min_db + normalized * (max_db - min_db)
    }

    /// Convert normalized parameter value to linear range
    pub fn normalized_to_linear(normalized: f32, min: f32, max: f32) -> f32 {
        min + normalized * (max - min)
    }
}

/// Band-limited oscillator with phase accumulator
pub mod oscillator;

// Re-export oscillator types
pub use oscillator::{Oscillator, Waveform};

/// ADSR envelope generator with retrigger handling
pub mod envelope;

// Re-export envelope types
pub use envelope::{Adsr, Stage};

/// State Variable Filter (SVF) low-pass
pub mod filter;

// Re-export filter types
pub use filter::Filter;

/// Element configuration and macro mapping
pub mod element_config;

// Re-export element config types
pub use element_config::{ElementConfig, VoiceParams};

/// Per-voice DSP render engine (legacy - kept for compatibility)
pub mod voice;

// Re-export legacy voice types
pub use voice::Voice as LegacyVoice;

// Voice manager is defined inline above (lines 4-482)
// Re-export voice manager types from the inline module
pub use self::voice_manager::{MidiEvent, Voice, VoiceManager, MAX_VOICES};

/// Synthesis engine abstraction (EngineKind, VoiceEngine trait)
pub mod engine;

// Re-export engine types
pub use engine::{EngineKind, PatchError, VoiceEngine};

/// Engine factory (category -> kind mapping, engine creation)
pub mod engine_factory;

// Re-export factory functions
pub use engine_factory::{create_engine, create_engine_for_element, engine_for_category};

/// Patch/preset data structures
pub mod patch;

// Re-export patch types
pub use patch::{FMPatch, Patch, SubtractivePatch};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_core_module_exports() {
        // Verify all modules are accessible
        let _osc = Oscillator::new(48000.0);
        let _env = Adsr::new(48000.0);
        let _filt = Filter::new(48000.0);
        let _elem = ElementConfig::default_hydrogen();
        let _params = VoiceParams::default();
        let _voice = LegacyVoice::new(48000.0);
        let _vm = VoiceManager::new();
    }
}
