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
        /// Pitch Bend (14-bit, 0-16383) - MPE per-note on member channels
        PitchBend { channel: u8, value: u16 },
        /// Channel Pressure (0-127) - MPE per-note on member channels
        ChannelPressure { channel: u8, value: u8 },
        /// Polyphonic Pressure (0-127) - MPE per-note on member channels
        PolyPressure { channel: u8, note: u8, value: u8 },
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

        /// Create a Pitch Bend event (14-bit value 0-16383)
        pub fn pitch_bend(channel: u8, value: u16) -> Self {
            Self::PitchBend { channel, value }
        }

        /// Create a Channel Pressure event (0-127)
        pub fn channel_pressure(channel: u8, value: u8) -> Self {
            Self::ChannelPressure { channel, value }
        }

        /// Create a Polyphonic Pressure event (0-127)
        pub fn poly_pressure(channel: u8, note: u8, value: u8) -> Self {
            Self::PolyPressure {
                channel,
                note,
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

        /// Check if this is a Pitch Bend event
        pub fn is_pitch_bend(&self) -> bool {
            matches!(self, Self::PitchBend { .. })
        }

        /// Check if this is a Channel Pressure event
        pub fn is_channel_pressure(&self) -> bool {
            matches!(self, Self::ChannelPressure { .. })
        }

        /// Check if this is a Polyphonic Pressure event
        pub fn is_poly_pressure(&self) -> bool {
            matches!(self, Self::PolyPressure { .. })
        }

        /// Check if this is an MPE expression event (pitch bend, channel pressure, poly pressure, or CC 74)
        pub fn is_mpe_expression(&self) -> bool {
            match self {
                Self::PitchBend { .. } => true,
                Self::ChannelPressure { .. } => true,
                Self::PolyPressure { .. } => true,
                Self::ControlChange { controller, .. } => *controller == 74,
                _ => false,
            }
        }

        /// Get the MIDI channel (0-15)
        pub fn channel(&self) -> u8 {
            match self {
                Self::Note { channel, .. } => *channel,
                Self::ControlChange { channel, .. } => *channel,
                Self::PitchBend { channel, .. } => *channel,
                Self::ChannelPressure { channel, .. } => *channel,
                Self::PolyPressure { channel, .. } => *channel,
            }
        }

        /// Get the note number (0-127)
        pub fn note(&self) -> Option<u8> {
            match self {
                Self::Note { note, .. } => Some(*note),
                Self::PolyPressure { note, .. } => Some(*note),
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
                Self::ChannelPressure { value, .. } => Some(*value),
                Self::PolyPressure { value, .. } => Some(*value),
                _ => None,
            }
        }

        /// Get the pitch bend value (0-16383)
        pub fn pitch_bend_value(&self) -> Option<u16> {
            match self {
                Self::PitchBend { value, .. } => Some(*value),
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
                Self::PitchBend { channel, value } => *channel <= 15 && *value <= 16383,
                Self::ChannelPressure { channel, value } => *channel <= 15 && *value <= 127,
                Self::PolyPressure {
                    channel,
                    note,
                    value,
                } => *channel <= 15 && *note <= 127 && *value <= 127,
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
        // MPE per-voice expression state
        /// MPE pitch bend in semitones (default 0, range ±48 for MPE, ±2 for non-MPE)
        pub mpe_bend: f32,
        /// MPE channel pressure (0.0-1.0)
        pub mpe_pressure: f32,
        /// MPE slide / CC 74 (0.0-1.0)
        pub mpe_slide: f32,
        /// MPE member channel this voice is assigned to (0-15, 255 if not MPE)
        pub mpe_channel: u8,
        /// MPE bend range in semitones (configurable, default 48 for MPE, 2 for non-MPE)
        pub mpe_bend_range: f32,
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
                // MPE defaults
                mpe_bend: 0.0,
                mpe_pressure: 0.0,
                mpe_slide: 0.0,
                mpe_channel: 255,    // 255 = not assigned to MPE channel
                mpe_bend_range: 2.0, // Default non-MPE bend range ±2 semitones
            }
        }

        /// Create a new inactive voice with MPE configuration
        pub fn new_with_mpe(mpe_enabled: bool) -> Self {
            let mut voice = Self::new();
            if mpe_enabled {
                voice.mpe_bend_range = 48.0; // MPE default ±48 semitones
            }
            voice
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
            // Reset MPE state
            self.mpe_bend = 0.0;
            self.mpe_pressure = 0.0;
            self.mpe_slide = 0.0;
            self.mpe_channel = 255;
            // Keep mpe_bend_range as configured
        }

        /// Reset voice MPE expression state (called when voice is reallocated)
        pub fn reset_mpe_state(&mut self) {
            self.mpe_bend = 0.0;
            self.mpe_pressure = 0.0;
            self.mpe_slide = 0.0;
            self.mpe_channel = 255;
        }

        /// Initialize MPE state for a new note on an MPE channel
        pub fn init_mpe(&mut self, channel: u8, mpe_enabled: bool) {
            if mpe_enabled && (2..=15).contains(&channel) {
                self.mpe_channel = channel;
                self.mpe_bend_range = 48.0; // MPE default ±48 semitones
            } else {
                self.mpe_channel = 255;
                self.mpe_bend_range = 2.0; // Non-MPE default ±2 semitones
            }
            self.mpe_bend = 0.0;
            self.mpe_pressure = 0.0;
            self.mpe_slide = 0.0;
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
        /// MPE mode enabled (set via RPN 6 or user setting)
        mpe_enabled: bool,
        /// O(1) lookup: MPE member channel (2-15) -> voice index (MAX_VOICES = no voice)
        channel_to_voice: [usize; 16],
    }

    impl VoiceManager {
        /// Create a new voice manager with all voices free (default 48kHz)
        pub fn new() -> Self {
            Self::with_sample_rate(48000.0)
        }

        /// Create a voice manager with specific sample rate
        pub fn with_sample_rate(sample_rate: f32) -> Self {
            // Initialize free list as a queue (allocate from index 0 first)
            // Store in reverse so popping from end gives 0, 1, 2, ...
            let mut free_list = [0; MAX_VOICES];
            for i in 0..MAX_VOICES {
                free_list[MAX_VOICES - 1 - i] = i;
            }

            // Default to Hydrogen (element 1, AlkaliMetal -> Subtractive)
            let current_element = 1;
            let current_category = crate::elements::factory::ElementCategory::AlkaliMetal;

            // Initialize channel-to-voice lookup (MAX_VOICES = no voice assigned)
            let mut channel_to_voice = [MAX_VOICES; 16];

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
                mpe_enabled: false,
                channel_to_voice,
            }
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
                } else if event.is_pitch_bend() {
                    if let Some(value) = event.pitch_bend_value() {
                        self.handle_pitch_bend(channel, value);
                    }
                } else if event.is_channel_pressure() {
                    if let Some(value) = event.value() {
                        self.handle_channel_pressure(channel, value);
                    }
                } else if event.is_poly_pressure() {
                    if let (Some(note), Some(value)) = (event.note(), event.value()) {
                        self.handle_poly_pressure(channel, note, value);
                    }
                } else if let Some(controller) = event.controller() {
                    // Handle CC 74 (slide) for MPE
                    if controller == 74 {
                        if let Some(value) = event.value() {
                            self.handle_slide(channel, value);
                        }
                    }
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

            // Initialize MPE state for this voice
            self.voices[voice_idx].init_mpe(channel as u8, self.mpe_enabled);

            // Assign MPE channel mapping for O(1) lookup
            self.assign_mpe_channel(voice_idx, channel as u8);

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

        /// Handle MPE Pitch Bend event
        /// Maps channel to voice and updates bend in semitones
        fn handle_pitch_bend(&mut self, channel: usize, value: u16) {
            if !self.mpe_enabled || !(2..=15).contains(&channel) {
                return; // Ignore in non-MPE mode or on master channel (0) / reserved (1)
            }

            let voice_idx = self.channel_to_voice[channel];
            if voice_idx >= MAX_VOICES {
                return; // No voice assigned to this channel
            }

            // Convert 14-bit pitch bend (0-16383) to semitones
            // Center (8192) = 0 semitones
            // Range: ±mpe_bend_range semitones
            let voice = &mut self.voices[voice_idx];
            let center = 8192.0;
            let range = voice.mpe_bend_range;
            let bend_semitones = ((value as f32 - center) / center) * range;
            voice.mpe_bend = bend_semitones.clamp(-range, range);
        }

        /// Handle MPE Channel Pressure event
        /// Maps channel to voice and updates pressure (0.0-1.0)
        fn handle_channel_pressure(&mut self, channel: usize, value: u8) {
            if !self.mpe_enabled || !(2..=15).contains(&channel) {
                return;
            }

            let voice_idx = self.channel_to_voice[channel];
            if voice_idx >= MAX_VOICES {
                return;
            }

            let voice = &mut self.voices[voice_idx];
            voice.mpe_pressure = (value as f32 / 127.0).clamp(0.0, 1.0);
        }

        /// Handle MPE Polyphonic Pressure event
        /// Maps (channel, note) to voice and updates pressure (0.0-1.0)
        fn handle_poly_pressure(&mut self, channel: usize, note: u8, value: u8) {
            if !self.mpe_enabled || !(2..=15).contains(&channel) {
                return;
            }

            // Find voice by channel AND note (for poly pressure)
            for voice in self.voices.iter_mut() {
                if voice.active && voice.channel == channel as u8 && voice.note == note {
                    voice.mpe_pressure = (value as f32 / 127.0).clamp(0.0, 1.0);
                    return;
                }
            }
        }

        /// Handle MPE Slide (CC 74) event
        /// Maps channel to voice and updates slide (0.0-1.0)
        fn handle_slide(&mut self, channel: usize, value: u8) {
            if !self.mpe_enabled || !(2..=15).contains(&channel) {
                return;
            }

            let voice_idx = self.channel_to_voice[channel];
            if voice_idx >= MAX_VOICES {
                return;
            }

            let voice = &mut self.voices[voice_idx];
            voice.mpe_slide = (value as f32 / 127.0).clamp(0.0, 1.0);
        }

        /// Assign a voice to an MPE member channel (O(1) lookup)
        fn assign_mpe_channel(&mut self, voice_idx: usize, channel: u8) {
            if self.mpe_enabled && (2..=15).contains(&channel) {
                self.channel_to_voice[channel as usize] = voice_idx;
            }
        }

        /// Release MPE channel assignment for a voice
        fn release_mpe_channel(&mut self, voice_idx: usize) {
            if voice_idx >= MAX_VOICES {
                return;
            }
            let channel = self.voices[voice_idx].mpe_channel;
            if (2..=15).contains(&channel) {
                // Only clear if this voice is still the one assigned
                if self.channel_to_voice[channel as usize] == voice_idx {
                    self.channel_to_voice[channel as usize] = MAX_VOICES;
                }
            }
        }

        /// Find voice index by MPE channel (O(1) lookup)
        pub fn find_voice_by_mpe_channel(&self, channel: u8) -> Option<usize> {
            if !(2..=15).contains(&channel) {
                return None;
            }
            let idx = self.channel_to_voice[channel as usize];
            if idx < MAX_VOICES && self.voices[idx].active {
                Some(idx)
            } else {
                None
            }
        }

        /// Enable or disable MPE mode
        /// When enabled, channels 2-15 are treated as MPE member channels
        pub fn set_mpe_enabled(&mut self, enabled: bool) {
            self.mpe_enabled = enabled;
            if !enabled {
                // Clear channel mapping when disabling MPE
                self.channel_to_voice = [MAX_VOICES; 16];
                // Reset MPE state on all voices
                for voice in &mut self.voices {
                    if voice.active {
                        voice.reset_mpe_state();
                    }
                }
            }
        }

        /// Check if MPE mode is enabled
        pub fn is_mpe_enabled(&self) -> bool {
            self.mpe_enabled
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
                // Release MPE channel assignment
                self.release_mpe_channel(index);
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
            // Reset MPE state
            self.mpe_enabled = false;
            self.channel_to_voice = [MAX_VOICES; 16];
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

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_mpe_event_creation() {
            let pb = MidiEvent::pitch_bend(2, 8192);
            assert!(matches!(
                pb,
                MidiEvent::PitchBend {
                    channel: 2,
                    value: 8192
                }
            ));

            let cp = MidiEvent::channel_pressure(3, 100);
            assert!(matches!(
                cp,
                MidiEvent::ChannelPressure {
                    channel: 3,
                    value: 100
                }
            ));

            let pp = MidiEvent::poly_pressure(4, 60, 80);
            assert!(matches!(
                pp,
                MidiEvent::PolyPressure {
                    channel: 4,
                    note: 60,
                    value: 80
                }
            ));
        }

        #[test]
        fn test_mpe_event_validation() {
            // Valid events
            assert!(MidiEvent::pitch_bend(2, 8192).is_valid());
            assert!(MidiEvent::channel_pressure(3, 100).is_valid());
            assert!(MidiEvent::poly_pressure(4, 60, 80).is_valid());
            assert!(MidiEvent::cc(5, 74, 64).is_valid()); // CC 74 = slide

            // Invalid channel
            assert!(!MidiEvent::pitch_bend(16, 8192).is_valid());
            assert!(!MidiEvent::channel_pressure(16, 100).is_valid());
            assert!(!MidiEvent::poly_pressure(16, 60, 80).is_valid());

            // Invalid pitch bend value
            assert!(!MidiEvent::pitch_bend(2, 16384).is_valid());

            // Invalid pressure value
            assert!(!MidiEvent::channel_pressure(2, 128).is_valid());
            assert!(!MidiEvent::poly_pressure(2, 60, 128).is_valid());

            // Invalid note
            assert!(!MidiEvent::poly_pressure(2, 128, 80).is_valid());
        }

        #[test]
        fn test_mpe_expression_detection() {
            assert!(MidiEvent::pitch_bend(2, 8192).is_mpe_expression());
            assert!(MidiEvent::channel_pressure(3, 100).is_mpe_expression());
            assert!(MidiEvent::poly_pressure(4, 60, 80).is_mpe_expression());
            assert!(MidiEvent::cc(5, 74, 64).is_mpe_expression()); // CC 74 = slide
            assert!(!MidiEvent::cc(5, 7, 64).is_mpe_expression()); // CC 7 = volume (not MPE)
            assert!(!MidiEvent::note_on(2, 60, 100).is_mpe_expression());
        }

        #[test]
        fn test_mpe_enabled_disabled() {
            let mut vm = VoiceManager::new();
            assert!(!vm.is_mpe_enabled());

            vm.set_mpe_enabled(true);
            assert!(vm.is_mpe_enabled());

            vm.set_mpe_enabled(false);
            assert!(!vm.is_mpe_enabled());
        }

        #[test]
        fn test_pitch_bend_routing_mpe_mode() {
            let mut vm = VoiceManager::new();
            vm.set_mpe_enabled(true);

            // Allocate voice on MPE channel 2
            vm.handle_midi_events(&[MidiEvent::note_on(2, 60, 100)]);
            assert_eq!(vm.active_count(), 1);

            // Find voice index
            let voice_idx = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 2)
                .unwrap();
            assert_eq!(vm.voices[voice_idx].mpe_channel, 2);
            assert_eq!(vm.voices[voice_idx].mpe_bend_range, 48.0);

            // Send pitch bend on channel 2 (center = no bend)
            vm.handle_midi_events(&[MidiEvent::pitch_bend(2, 8192)]);
            assert_eq!(vm.voices[voice_idx].mpe_bend, 0.0);

            // Send pitch bend up (max = +48 semitones)
            vm.handle_midi_events(&[MidiEvent::pitch_bend(2, 16383)]);
            assert!((vm.voices[voice_idx].mpe_bend - 48.0).abs() < 0.01);

            // Send pitch bend down (min = -48 semitones)
            vm.handle_midi_events(&[MidiEvent::pitch_bend(2, 0)]);
            assert!((vm.voices[voice_idx].mpe_bend - (-48.0)).abs() < 0.01);
        }

        #[test]
        fn test_pitch_bend_ignored_non_mpe_mode() {
            let mut vm = VoiceManager::new();
            vm.set_mpe_enabled(false); // Explicitly disable

            vm.handle_midi_events(&[MidiEvent::note_on(2, 60, 100)]);
            let voice_idx = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 2)
                .unwrap();

            // Pitch bend should be ignored in non-MPE mode
            vm.handle_midi_events(&[MidiEvent::pitch_bend(2, 16383)]);
            assert_eq!(vm.voices[voice_idx].mpe_bend, 0.0);
        }

        #[test]
        fn test_pitch_bend_ignored_master_channel() {
            let mut vm = VoiceManager::new();
            vm.set_mpe_enabled(true);

            vm.handle_midi_events(&[MidiEvent::note_on(2, 60, 100)]);
            let voice_idx = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 2)
                .unwrap();

            // Pitch bend on master channel (0) should be ignored
            vm.handle_midi_events(&[MidiEvent::pitch_bend(0, 16383)]);
            assert_eq!(vm.voices[voice_idx].mpe_bend, 0.0);

            // Pitch bend on reserved channel (1) should be ignored
            vm.handle_midi_events(&[MidiEvent::pitch_bend(1, 16383)]);
            assert_eq!(vm.voices[voice_idx].mpe_bend, 0.0);
        }

        #[test]
        fn test_channel_pressure_routing() {
            let mut vm = VoiceManager::new();
            vm.set_mpe_enabled(true);

            vm.handle_midi_events(&[MidiEvent::note_on(3, 60, 100)]);
            let voice_idx = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 3)
                .unwrap();

            // Channel pressure 0-127 maps to 0.0-1.0
            vm.handle_midi_events(&[MidiEvent::channel_pressure(3, 0)]);
            assert_eq!(vm.voices[voice_idx].mpe_pressure, 0.0);

            vm.handle_midi_events(&[MidiEvent::channel_pressure(3, 127)]);
            assert!((vm.voices[voice_idx].mpe_pressure - 1.0).abs() < 0.01);

            vm.handle_midi_events(&[MidiEvent::channel_pressure(3, 64)]);
            assert!((vm.voices[voice_idx].mpe_pressure - 0.5).abs() < 0.01);
        }

        #[test]
        fn test_poly_pressure_routing() {
            let mut vm = VoiceManager::new();
            vm.set_mpe_enabled(true);

            // Two voices on same channel, different notes
            vm.handle_midi_events(&[MidiEvent::note_on(4, 60, 100)]);
            vm.handle_midi_events(&[MidiEvent::note_on(4, 62, 100)]);

            let voice_60_idx = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 4 && v.note == 60)
                .unwrap();
            let voice_62_idx = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 4 && v.note == 62)
                .unwrap();

            // Poly pressure on note 60 only
            vm.handle_midi_events(&[MidiEvent::poly_pressure(4, 60, 127)]);
            assert!((vm.voices[voice_60_idx].mpe_pressure - 1.0).abs() < 0.01);
            assert_eq!(vm.voices[voice_62_idx].mpe_pressure, 0.0); // Unaffected

            // Poly pressure on note 62 only
            vm.handle_midi_events(&[MidiEvent::poly_pressure(4, 62, 64)]);
            assert!((vm.voices[voice_62_idx].mpe_pressure - 0.5).abs() < 0.01);
            assert!((vm.voices[voice_60_idx].mpe_pressure - 1.0).abs() < 0.01); // Still 1.0
        }

        #[test]
        fn test_slide_cc74_routing() {
            let mut vm = VoiceManager::new();
            vm.set_mpe_enabled(true);

            vm.handle_midi_events(&[MidiEvent::note_on(5, 60, 100)]);
            let voice_idx = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 5)
                .unwrap();

            // CC 74 (slide) 0-127 maps to 0.0-1.0
            vm.handle_midi_events(&[MidiEvent::cc(5, 74, 0)]);
            assert_eq!(vm.voices[voice_idx].mpe_slide, 0.0);

            vm.handle_midi_events(&[MidiEvent::cc(5, 74, 127)]);
            assert!((vm.voices[voice_idx].mpe_slide - 1.0).abs() < 0.01);

            vm.handle_midi_events(&[MidiEvent::cc(5, 74, 64)]);
            assert!((vm.voices[voice_idx].mpe_slide - 0.5).abs() < 0.01);

            // Other CCs should not affect slide
            vm.handle_midi_events(&[MidiEvent::cc(5, 7, 127)]);
            assert!((vm.voices[voice_idx].mpe_slide - 0.5).abs() < 0.01); // Unchanged
        }

        #[test]
        fn test_mpe_per_voice_isolation() {
            let mut vm = VoiceManager::new();
            vm.set_mpe_enabled(true);

            // Three-note chord on MPE channels 2, 3, 4
            vm.handle_midi_events(&[
                MidiEvent::note_on(2, 60, 100), // C4
                MidiEvent::note_on(3, 64, 100), // E4
                MidiEvent::note_on(4, 67, 100), // G4
            ]);

            let voice_2 = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 2)
                .unwrap();
            let voice_3 = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 3)
                .unwrap();
            let voice_4 = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 4)
                .unwrap();

            // Apply pitch bend only on channel 2
            vm.handle_midi_events(&[MidiEvent::pitch_bend(2, 16383)]); // Max bend

            // Only voice on channel 2 should be affected
            assert!((vm.voices[voice_2].mpe_bend - 48.0).abs() < 0.01);
            assert_eq!(vm.voices[voice_3].mpe_bend, 0.0);
            assert_eq!(vm.voices[voice_4].mpe_bend, 0.0);

            // Apply pressure only on channel 3
            vm.handle_midi_events(&[MidiEvent::channel_pressure(3, 127)]);

            assert_eq!(vm.voices[voice_2].mpe_pressure, 0.0);
            assert!((vm.voices[voice_3].mpe_pressure - 1.0).abs() < 0.01);
            assert_eq!(vm.voices[voice_4].mpe_pressure, 0.0);

            // Apply slide only on channel 4
            vm.handle_midi_events(&[MidiEvent::cc(4, 74, 127)]);

            assert_eq!(vm.voices[voice_2].mpe_slide, 0.0);
            assert_eq!(vm.voices[voice_3].mpe_slide, 0.0);
            assert!((vm.voices[voice_4].mpe_slide - 1.0).abs() < 0.01);
        }

        #[test]
        fn test_mpe_state_reset_on_voice_free() {
            let mut vm = VoiceManager::new();
            vm.set_mpe_enabled(true);

            vm.handle_midi_events(&[MidiEvent::note_on(2, 60, 100)]);
            let voice_idx = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 2)
                .unwrap();

            // Apply MPE expression
            vm.handle_midi_events(&[
                MidiEvent::pitch_bend(2, 16383),
                MidiEvent::channel_pressure(2, 127),
                MidiEvent::cc(2, 74, 127),
            ]);

            assert!((vm.voices[voice_idx].mpe_bend - 48.0).abs() < 0.01);
            assert!((vm.voices[voice_idx].mpe_pressure - 1.0).abs() < 0.01);
            assert!((vm.voices[voice_idx].mpe_slide - 1.0).abs() < 0.01);

            // Free the voice
            vm.mark_voice_free(voice_idx);

            // MPE state should be reset
            assert_eq!(vm.voices[voice_idx].mpe_bend, 0.0);
            assert_eq!(vm.voices[voice_idx].mpe_pressure, 0.0);
            assert_eq!(vm.voices[voice_idx].mpe_slide, 0.0);
            assert_eq!(vm.voices[voice_idx].mpe_channel, 255);

            // Channel mapping should be cleared
            assert_eq!(vm.channel_to_voice[2], MAX_VOICES);
        }

        #[test]
        fn test_mpe_disabled_clears_state() {
            let mut vm = VoiceManager::new();
            vm.set_mpe_enabled(true);

            vm.handle_midi_events(&[MidiEvent::note_on(2, 60, 100)]);
            let voice_idx = vm
                .voices
                .iter()
                .position(|v| v.active && v.channel == 2)
                .unwrap();

            vm.handle_midi_events(&[
                MidiEvent::pitch_bend(2, 16383),
                MidiEvent::channel_pressure(2, 127),
            ]);

            assert!((vm.voices[voice_idx].mpe_bend - 48.0).abs() < 0.01);
            assert!((vm.voices[voice_idx].mpe_pressure - 1.0).abs() < 0.01);

            // Disable MPE
            vm.set_mpe_enabled(false);

            // MPE state should be cleared
            assert_eq!(vm.voices[voice_idx].mpe_bend, 0.0);
            assert_eq!(vm.voices[voice_idx].mpe_pressure, 0.0);
            assert_eq!(vm.channel_to_voice[2], MAX_VOICES);
        }

        #[test]
        fn test_voice_stealing_clears_mpe_state() {
            let mut vm = VoiceManager::new();
            vm.set_mpe_enabled(true);

            // Fill all 64 voices
            for i in 0..64 {
                vm.handle_midi_events(&[MidiEvent::note_on(2 + (i % 14) as u8, 60 + i as u8, 100)]);
            }
            assert_eq!(vm.active_count(), 64);

            // Apply MPE to all voices
            for ch in 2..16 {
                if vm.channel_to_voice[ch] < MAX_VOICES {
                    let idx = vm.channel_to_voice[ch];
                    vm.handle_midi_events(&[MidiEvent::pitch_bend(ch as u8, 16383)]);
                    assert!((vm.voices[idx].mpe_bend - 48.0).abs() < 0.01);
                }
            }

            // Force steal by adding one more voice
            vm.handle_midi_events(&[MidiEvent::note_on(2, 127, 100)]);
            assert_eq!(vm.active_count(), 64);

            // The stolen voice's MPE state should not leak to the new voice
            // Find the new voice (note 127)
            let new_voice_idx = vm
                .voices
                .iter()
                .position(|v| v.active && v.note == 127)
                .unwrap();
            assert_eq!(vm.voices[new_voice_idx].mpe_bend, 0.0); // Should start clean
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
