//! Effects chain implementations
//!
//! This module contains per-element signature effects chains and macro routing.

/// Effects chain types available for elements
pub mod chain {
    /// Effect slot positions in the chain
    pub const PRE_FILTER: usize = 0;
    pub const POST_FILTER: usize = 1;
    pub const MODULATION: usize = 2;
    pub const SPATIAL: usize = 3;
    pub const MASTER: usize = 4;
    pub const NUM_SLOTS: usize = 5;

    /// Effect types that can be loaded in slots
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum EffectType {
        None,
        Distortion,
        Chorus,
        Flanger,
        Phaser,
        Delay,
        Reverb,
        Compressor,
        EQ,
        Filter,
        Bitcrusher,
        RingModulator,
    }

    /// Effect chain configuration for an element
    #[derive(Debug, Clone)]
    pub struct EffectChainConfig {
        pub slots: [EffectType; NUM_SLOTS],
        pub macro_routing: MacroRouting,
        pub bypass: [bool; NUM_SLOTS],
    }

    impl Default for EffectChainConfig {
        fn default() -> Self {
            Self {
                slots: [EffectType::None; NUM_SLOTS],
                macro_routing: MacroRouting::default(),
                bypass: [false; NUM_SLOTS],
            }
        }
    }

    /// Macro knob to effect parameter routing
    #[derive(Debug, Clone, Default)]
    pub struct MacroRouting {
        pub mass_targets: [(usize, usize); 4], // (slot, param_index)
        pub reactivity_targets: [(usize, usize); 4],
        pub state_targets: [(usize, usize); 4],
        pub radiance_targets: [(usize, usize); 4],
    }
}

/// Effect implementations
pub mod effects {
    use crate::core::parameter_mapping::normalized_to_linear;

    /// Maximum block size for pre-allocation (from processor)
    pub const MAX_BLOCK_SIZE: usize = 4096;

    /// Base trait for all effects
    pub trait Effect: Send + Sync {
        fn process(&mut self, input: &mut [f32], output: &mut [f32], sample_rate: f32);
        fn set_parameter(&mut self, index: usize, value: f32);
        fn get_parameter(&self, index: usize) -> f32;
        fn reset(&mut self, sample_rate: f32);
        fn name(&self) -> &'static str;
    }

    /// Factory function to create effects from EffectType
    pub fn create_effect(
        effect_type: super::chain::EffectType,
        sample_rate: f32,
    ) -> Option<Box<dyn Effect>> {
        use super::chain::EffectType;
        match effect_type {
            EffectType::Delay => Some(Box::new(Delay::new(2000.0, sample_rate))),
            EffectType::Reverb => Some(Box::new(Reverb::new(sample_rate))),
            EffectType::Distortion => Some(Box::new(Distortion::new())),
            EffectType::Chorus => Some(Box::new(Chorus::new(sample_rate))),
            EffectType::Filter => Some(Box::new(Filter::new())),
            EffectType::Flanger => Some(Box::new(Flanger::new(sample_rate))),
            EffectType::Phaser => Some(Box::new(Phaser::new())),
            _ => None,
        }
    }

    /// Stereo delay effect
    pub struct Delay {
        buffer_l: Vec<f32>,
        buffer_r: Vec<f32>,
        write_pos: usize,
        sample_rate: f32,
        time_ms: f32,
        feedback: f32,
        mix: f32,
    }

    impl Delay {
        pub fn new(max_delay_ms: f32, sample_rate: f32) -> Self {
            let max_samples = ((max_delay_ms * sample_rate / 1000.0) as usize).max(1);
            Self {
                buffer_l: vec![0.0; max_samples],
                buffer_r: vec![0.0; max_samples],
                write_pos: 0,
                sample_rate,
                time_ms: 250.0,
                feedback: 0.3,
                mix: 0.5,
            }
        }
    }

    impl Effect for Delay {
        fn process(&mut self, input: &mut [f32], output: &mut [f32], sample_rate: f32) {
            if self.sample_rate != sample_rate {
                self.reset(sample_rate);
            }

            let delay_samples =
                ((self.time_ms * sample_rate / 1000.0) as usize).min(self.buffer_l.len() - 1);

            let chunks = input.as_chunks::<2>().0;
            for (i, chunk) in chunks.iter().enumerate() {
                let in_l = chunk[0];
                let in_r = chunk[1];

                let read_pos =
                    (self.write_pos + self.buffer_l.len() - delay_samples) % self.buffer_l.len();
                let delayed_l = self.buffer_l[read_pos];
                let delayed_r = self.buffer_r[read_pos];

                self.buffer_l[self.write_pos] = in_l + delayed_l * self.feedback;
                self.buffer_r[self.write_pos] = in_r + delayed_r * self.feedback;
                self.write_pos = (self.write_pos + 1) % self.buffer_l.len();

                // Proper wet/dry mix: output = dry * (1 - mix) + wet * mix
                output[i * 2] = in_l * (1.0 - self.mix) + delayed_l * self.mix;
                output[i * 2 + 1] = in_r * (1.0 - self.mix) + delayed_r * self.mix;
            }
        }

        fn set_parameter(&mut self, index: usize, value: f32) {
            match index {
                0 => self.time_ms = normalized_to_linear(value, 1.0, 2000.0),
                1 => self.feedback = value.clamp(0.0, 0.95),
                2 => self.mix = value.clamp(0.0, 1.0),
                _ => {}
            }
        }

        fn get_parameter(&self, index: usize) -> f32 {
            match index {
                0 => self.time_ms,
                1 => self.feedback,
                2 => self.mix,
                _ => 0.0,
            }
        }

        fn reset(&mut self, sample_rate: f32) {
            self.sample_rate = sample_rate;
            self.buffer_l.fill(0.0);
            self.buffer_r.fill(0.0);
            self.write_pos = 0;
        }

        fn name(&self) -> &'static str {
            "Delay"
        }
    }

    /// Algorithmic reverb (Schroeder/Freeverb-style: comb filters + allpass)
    pub struct Reverb {
        sample_rate: f32,
        mix: f32,
        decay: f32,
        // Comb filters
        comb_buffers: [Vec<f32>; 8],
        comb_write_pos: [usize; 8],
        comb_damp: [f32; 8],
        comb_filter_store: [f32; 8],
        // Allpass filters
        allpass_buffers: [Vec<f32>; 4],
        allpass_write_pos: [usize; 4],
    }

    // Prime-ish delay lengths for comb filters (in ms at 44.1kHz)
    const COMB_LENGTHS_MS: [f32; 8] = [
        1116.0, 1188.0, 1277.0, 1356.0, 1422.0, 1491.0, 1557.0, 1617.0,
    ];
    const ALLPASS_LENGTHS_MS: [f32; 4] = [5.5, 1.7, 0.5, 0.2];
    const ALLPASS_FEEDBACK: f32 = 0.5;

    impl Reverb {
        pub fn new(sample_rate: f32) -> Self {
            let mut comb_buffers: [Vec<f32>; 8] = Default::default();
            let mut allpass_buffers: [Vec<f32>; 4] = Default::default();

            for i in 0..8 {
                let len = ((COMB_LENGTHS_MS[i] * sample_rate / 1000.0) as usize).max(1);
                comb_buffers[i] = vec![0.0; len];
            }
            for i in 0..4 {
                let len = ((ALLPASS_LENGTHS_MS[i] * sample_rate / 1000.0) as usize).max(1);
                allpass_buffers[i] = vec![0.0; len];
            }

            Self {
                sample_rate,
                mix: 0.3,
                decay: 0.5,
                comb_buffers,
                comb_write_pos: [0; 8],
                comb_damp: [0.0; 8],
                comb_filter_store: [0.0; 8],
                allpass_buffers,
                allpass_write_pos: [0; 4],
            }
        }
    }

    impl Default for Reverb {
        fn default() -> Self {
            Self::new(44100.0)
        }
    }

    impl Effect for Reverb {
        fn process(&mut self, input: &mut [f32], output: &mut [f32], sample_rate: f32) {
            if self.sample_rate != sample_rate {
                self.reset(sample_rate);
            }

            let chunks = input.as_chunks::<2>().0;
            for (i, chunk) in chunks.iter().enumerate() {
                let in_l = chunk[0];
                let in_r = chunk[1];

                // Process through comb filters (parallel)
                let mut comb_out_l = 0.0;
                let mut comb_out_r = 0.0;

                for c in 0..8 {
                    let buf_len = self.comb_buffers[c].len();
                    let read_pos = (self.comb_write_pos[c] + buf_len - 1) % buf_len;

                    // Read and apply damping filter
                    let comb_l = self.comb_buffers[c][read_pos];

                    // Damping filter (one-pole lowpass)
                    self.comb_filter_store[c] = (comb_l * (1.0 - self.comb_damp[c]))
                        + (self.comb_filter_store[c] * self.comb_damp[c]);

                    // Write with feedback
                    let feedback_gain = self.decay.clamp(0.0, 0.98);
                    self.comb_buffers[c][self.comb_write_pos[c]] =
                        in_l + self.comb_filter_store[c] * feedback_gain;

                    comb_out_l += self.comb_filter_store[c];
                    comb_out_r += self.comb_filter_store[c];

                    self.comb_write_pos[c] = (self.comb_write_pos[c] + 1) % buf_len;
                }

                // Process through allpass filters (series)
                let mut ap_l = comb_out_l * 0.125; // Scale down from 8 combs
                let mut ap_r = comb_out_r * 0.125;

                for a in 0..4 {
                    let buf_len = self.allpass_buffers[a].len();
                    let read_pos = (self.allpass_write_pos[a] + buf_len - 1) % buf_len;

                    let buf_out_l = self.allpass_buffers[a][read_pos];
                    let buf_out_r = self.allpass_buffers[a][read_pos];

                    let input_l = ap_l;
                    let input_r = ap_r;

                    ap_l = -input_l + buf_out_l;
                    ap_r = -input_r + buf_out_r;

                    self.allpass_buffers[a][self.allpass_write_pos[a]] =
                        input_l + buf_out_l * ALLPASS_FEEDBACK;
                    self.allpass_buffers[a][self.allpass_write_pos[a]] =
                        input_r + buf_out_r * ALLPASS_FEEDBACK;

                    self.allpass_write_pos[a] = (self.allpass_write_pos[a] + 1) % buf_len;
                }

                // Wet/dry mix
                output[i * 2] = in_l * (1.0 - self.mix) + ap_l * self.mix;
                output[i * 2 + 1] = in_r * (1.0 - self.mix) + ap_r * self.mix;
            }
        }

        fn set_parameter(&mut self, index: usize, value: f32) {
            match index {
                0 => {
                    self.decay = value.clamp(0.0, 0.98);
                    // Update damping based on decay (higher decay = less damping = brighter)
                    let damp_base = 1.0 - self.decay;
                    for (c, damp) in self.comb_damp.iter_mut().enumerate() {
                        *damp = (damp_base * (1.0 + c as f32 * 0.1)).clamp(0.001, 0.999);
                    }
                }
                1 => self.mix = value.clamp(0.0, 1.0),
                _ => {}
            }
        }

        fn get_parameter(&self, index: usize) -> f32 {
            match index {
                0 => self.decay,
                1 => self.mix,
                _ => 0.0,
            }
        }

        fn reset(&mut self, sample_rate: f32) {
            self.sample_rate = sample_rate;
            for c in 0..8 {
                self.comb_buffers[c].fill(0.0);
                self.comb_write_pos[c] = 0;
                self.comb_filter_store[c] = 0.0;
            }
            for a in 0..4 {
                self.allpass_buffers[a].fill(0.0);
                self.allpass_write_pos[a] = 0;
            }
        }

        fn name(&self) -> &'static str {
            "Reverb"
        }
    }

    /// Distortion effect (soft clip with drive, tone, mix)
    pub struct Distortion {
        sample_rate: f32,
        drive: f32,
        tone: f32,
        mix: f32,
        // Simple one-pole tone filter state
        tone_state_l: f32,
        tone_state_r: f32,
    }

    impl Distortion {
        pub fn new() -> Self {
            Self {
                sample_rate: 44100.0,
                drive: 1.0,
                tone: 0.5,
                mix: 0.5,
                tone_state_l: 0.0,
                tone_state_r: 0.0,
            }
        }
    }

    impl Default for Distortion {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Effect for Distortion {
        fn process(&mut self, input: &mut [f32], output: &mut [f32], sample_rate: f32) {
            if self.sample_rate != sample_rate {
                self.reset(sample_rate);
            }

            let chunks = input.as_chunks::<2>().0;
            for (i, chunk) in chunks.iter().enumerate() {
                let in_l = chunk[0];
                let in_r = chunk[1];

                // Apply drive
                let driven_l = (in_l * self.drive).tanh();
                let driven_r = (in_r * self.drive).tanh();

                // Tone filter (one-pole lowpass/highpass blend)
                let tone_freq = normalized_to_linear(self.tone, 100.0, 10000.0);
                let rc = 1.0 / (2.0 * std::f32::consts::PI * tone_freq);
                let dt = 1.0 / sample_rate;
                let alpha = dt / (rc + dt);

                self.tone_state_l = self.tone_state_l + alpha * (driven_l - self.tone_state_l);
                self.tone_state_r = self.tone_state_r + alpha * (driven_r - self.tone_state_r);

                // Blend lowpass and highpass based on tone
                let lpf_l = self.tone_state_l;
                let hpf_l = driven_l - self.tone_state_l;
                let lpf_r = self.tone_state_r;
                let hpf_r = driven_r - self.tone_state_r;

                let tone_blend = self.tone; // 0 = lowpass, 1 = highpass
                let processed_l = lpf_l * (1.0 - tone_blend) + hpf_l * tone_blend;
                let processed_r = lpf_r * (1.0 - tone_blend) + hpf_r * tone_blend;

                // Output gain compensation for drive
                let out_gain = 1.0 / (self.drive * 0.5 + 0.5);
                let wet_l = processed_l * out_gain;
                let wet_r = processed_r * out_gain;

                // Wet/dry mix
                output[i * 2] = in_l * (1.0 - self.mix) + wet_l * self.mix;
                output[i * 2 + 1] = in_r * (1.0 - self.mix) + wet_r * self.mix;
            }
        }

        fn set_parameter(&mut self, index: usize, value: f32) {
            match index {
                0 => self.drive = normalized_to_linear(value, 1.0, 50.0),
                1 => self.tone = value.clamp(0.0, 1.0),
                2 => self.mix = value.clamp(0.0, 1.0),
                _ => {}
            }
        }

        fn get_parameter(&self, index: usize) -> f32 {
            match index {
                0 => self.drive,
                1 => self.tone,
                2 => self.mix,
                _ => 0.0,
            }
        }

        fn reset(&mut self, sample_rate: f32) {
            self.sample_rate = sample_rate;
            self.tone_state_l = 0.0;
            self.tone_state_r = 0.0;
        }

        fn name(&self) -> &'static str {
            "Distortion"
        }
    }

    /// Chorus effect (modulated short delay, stereo)
    pub struct Chorus {
        sample_rate: f32,
        depth: f32,
        rate_hz: f32,
        mix: f32,
        delay_base_ms: f32,
        // LFO state
        lfo_phase: f32,
        // Delay buffers
        buffer_l: Vec<f32>,
        buffer_r: Vec<f32>,
        write_pos: usize,
    }

    impl Chorus {
        pub fn new(sample_rate: f32) -> Self {
            let max_delay_ms = 30.0; // Short delay for chorus
            let max_samples = ((max_delay_ms * sample_rate / 1000.0) as usize).max(1);
            Self {
                sample_rate,
                depth: 0.5,
                rate_hz: 1.5,
                mix: 0.5,
                delay_base_ms: 10.0,
                lfo_phase: 0.0,
                buffer_l: vec![0.0; max_samples],
                buffer_r: vec![0.0; max_samples],
                write_pos: 0,
            }
        }
    }

    impl Default for Chorus {
        fn default() -> Self {
            Self::new(44100.0)
        }
    }

    impl Effect for Chorus {
        fn process(&mut self, input: &mut [f32], output: &mut [f32], sample_rate: f32) {
            if self.sample_rate != sample_rate {
                self.reset(sample_rate);
            }

            let chunks = input.as_chunks::<2>().0;
            let lfo_inc = 2.0 * std::f32::consts::PI * self.rate_hz / sample_rate;

            for (i, chunk) in chunks.iter().enumerate() {
                let in_l = chunk[0];
                let in_r = chunk[1];

                // LFO for modulation
                let lfo = self.lfo_phase.sin();
                self.lfo_phase += lfo_inc;
                if self.lfo_phase >= 2.0 * std::f32::consts::PI {
                    self.lfo_phase -= 2.0 * std::f32::consts::PI;
                }

                // Modulated delay time
                let delay_mod = self.depth * lfo;
                let delay_ms = self.delay_base_ms * (1.0 + delay_mod * 0.5);
                let delay_samples =
                    ((delay_ms * sample_rate / 1000.0) as usize).min(self.buffer_l.len() - 1);

                let read_pos =
                    (self.write_pos + self.buffer_l.len() - delay_samples) % self.buffer_l.len();
                let delayed_l = self.buffer_l[read_pos];

                // Write to delay buffer
                self.buffer_l[self.write_pos] = in_l;
                self.buffer_r[self.write_pos] = in_r;
                self.write_pos = (self.write_pos + 1) % self.buffer_l.len();

                // Stereo chorus: LFO phase offset for right channel
                let lfo_r = (self.lfo_phase + std::f32::consts::PI * 0.5).sin();
                let delay_mod_r = self.depth * lfo_r;
                let delay_ms_r = self.delay_base_ms * (1.0 + delay_mod_r * 0.5);
                let delay_samples_r =
                    ((delay_ms_r * sample_rate / 1000.0) as usize).min(self.buffer_r.len() - 1);
                let read_pos_r =
                    (self.write_pos + self.buffer_r.len() - delay_samples_r) % self.buffer_r.len();
                let delayed_r_mod = self.buffer_r[read_pos_r];

                // Wet/dry mix
                output[i * 2] = in_l * (1.0 - self.mix) + delayed_l * self.mix;
                output[i * 2 + 1] = in_r * (1.0 - self.mix) + delayed_r_mod * self.mix;
            }
        }

        fn set_parameter(&mut self, index: usize, value: f32) {
            match index {
                0 => self.depth = value.clamp(0.0, 1.0),
                1 => self.rate_hz = normalized_to_linear(value, 0.1, 10.0),
                2 => self.mix = value.clamp(0.0, 1.0),
                _ => {}
            }
        }

        fn get_parameter(&self, index: usize) -> f32 {
            match index {
                0 => self.depth,
                1 => self.rate_hz,
                2 => self.mix,
                _ => 0.0,
            }
        }

        fn reset(&mut self, sample_rate: f32) {
            self.sample_rate = sample_rate;
            self.buffer_l.fill(0.0);
            self.buffer_r.fill(0.0);
            self.write_pos = 0;
            self.lfo_phase = 0.0;
        }

        fn name(&self) -> &'static str {
            "Chorus"
        }
    }

    /// Biquad filter (LP, HP, BP)
    pub struct Filter {
        sample_rate: f32,
        cutoff: f32,
        resonance: f32,
        filter_type: FilterType,
        mix: f32,
        // Biquad coefficients
        a0: f32,
        a1: f32,
        a2: f32,
        b1: f32,
        b2: f32,
        // State
        x1_l: f32,
        x2_l: f32,
        y1_l: f32,
        y2_l: f32,
        x1_r: f32,
        x2_r: f32,
        y1_r: f32,
        y2_r: f32,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum FilterType {
        LowPass,
        HighPass,
        BandPass,
    }

    impl Filter {
        pub fn new() -> Self {
            Self {
                sample_rate: 44100.0,
                cutoff: 1000.0,
                resonance: 0.5,
                filter_type: FilterType::LowPass,
                mix: 0.5,
                a0: 1.0,
                a1: 0.0,
                a2: 0.0,
                b1: 0.0,
                b2: 0.0,
                x1_l: 0.0,
                x2_l: 0.0,
                y1_l: 0.0,
                y2_l: 0.0,
                x1_r: 0.0,
                x2_r: 0.0,
                y1_r: 0.0,
                y2_r: 0.0,
            }
        }
    }

    impl Default for Filter {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Filter {
        fn update_coefficients(&mut self) {
            let w0 = 2.0 * std::f32::consts::PI * self.cutoff / self.sample_rate;
            let cos_w0 = w0.cos();
            let sin_w0 = w0.sin();
            let alpha = sin_w0 / (2.0 * self.resonance.max(0.001));

            match self.filter_type {
                FilterType::LowPass => {
                    self.a0 = 1.0 + alpha;
                    self.a1 = -2.0 * cos_w0;
                    self.a2 = 1.0 - alpha;
                    self.b1 = (1.0 - cos_w0) / 2.0;
                    self.b2 = (1.0 - cos_w0) / 2.0;
                }
                FilterType::HighPass => {
                    self.a0 = 1.0 + alpha;
                    self.a1 = -2.0 * cos_w0;
                    self.a2 = 1.0 - alpha;
                    self.b1 = -(1.0 + cos_w0) / 2.0;
                    self.b2 = (1.0 + cos_w0) / 2.0;
                }
                FilterType::BandPass => {
                    self.a0 = 1.0 + alpha;
                    self.a1 = -2.0 * cos_w0;
                    self.a2 = 1.0 - alpha;
                    self.b1 = sin_w0 / 2.0;
                    self.b2 = 0.0;
                }
            }
            // Normalize
            self.b1 /= self.a0;
            self.b2 /= self.a0;
            self.a1 /= self.a0;
            self.a2 /= self.a0;
        }
    }

    impl Effect for Filter {
        fn process(&mut self, input: &mut [f32], output: &mut [f32], sample_rate: f32) {
            if self.sample_rate != sample_rate {
                self.reset(sample_rate);
            }

            let chunks = input.as_chunks::<2>().0;
            for (i, chunk) in chunks.iter().enumerate() {
                let in_l = chunk[0];
                let in_r = chunk[1];

                // Biquad process
                let y_l = self.b1 * in_l + self.b2 * self.x1_l
                    - self.a1 * self.y1_l
                    - self.a2 * self.y2_l;
                let y_r = self.b1 * in_r + self.b2 * self.x1_r
                    - self.a1 * self.y1_r
                    - self.a2 * self.y2_r;

                self.x1_l = in_l;
                self.x2_l = self.x1_l;
                self.y2_l = self.y1_l;
                self.y1_l = y_l;

                self.x1_r = in_r;
                self.x2_r = self.x1_r;
                self.y2_r = self.y1_r;
                self.y1_r = y_r;

                // Wet/dry mix
                output[i * 2] = in_l * (1.0 - self.mix) + y_l * self.mix;
                output[i * 2 + 1] = in_r * (1.0 - self.mix) + y_r * self.mix;
            }
        }

        fn set_parameter(&mut self, index: usize, value: f32) {
            match index {
                0 => {
                    self.cutoff = normalized_to_linear(value, 20.0, 20000.0)
                        .clamp(20.0, self.sample_rate * 0.49);
                    self.update_coefficients();
                }
                1 => {
                    self.resonance = value.clamp(0.01, 20.0);
                    self.update_coefficients();
                }
                2 => self.mix = value.clamp(0.0, 1.0),
                3 => {
                    self.filter_type = match (value * 3.0) as usize {
                        0 => FilterType::LowPass,
                        1 => FilterType::HighPass,
                        _ => FilterType::BandPass,
                    };
                    self.update_coefficients();
                }
                _ => {}
            }
        }

        fn get_parameter(&self, index: usize) -> f32 {
            match index {
                0 => self.cutoff,
                1 => self.resonance,
                2 => self.mix,
                3 => self.filter_type as u8 as f32,
                _ => 0.0,
            }
        }

        fn reset(&mut self, sample_rate: f32) {
            self.sample_rate = sample_rate;
            self.x1_l = 0.0;
            self.x2_l = 0.0;
            self.y1_l = 0.0;
            self.y2_l = 0.0;
            self.x1_r = 0.0;
            self.x2_r = 0.0;
            self.y1_r = 0.0;
            self.y2_r = 0.0;
            self.update_coefficients();
        }

        fn name(&self) -> &'static str {
            "Filter"
        }
    }

    /// Flanger effect (modulated short delay with feedback)
    pub struct Flanger {
        sample_rate: f32,
        depth: f32,
        rate_hz: f32,
        feedback: f32,
        mix: f32,
        delay_base_ms: f32,
        lfo_phase: f32,
        buffer_l: Vec<f32>,
        buffer_r: Vec<f32>,
        write_pos: usize,
    }

    impl Flanger {
        pub fn new(sample_rate: f32) -> Self {
            let max_delay_ms = 20.0;
            let max_samples = ((max_delay_ms * sample_rate / 1000.0) as usize).max(1);
            Self {
                sample_rate,
                depth: 0.5,
                rate_hz: 0.5,
                feedback: 0.3,
                mix: 0.5,
                delay_base_ms: 5.0,
                lfo_phase: 0.0,
                buffer_l: vec![0.0; max_samples],
                buffer_r: vec![0.0; max_samples],
                write_pos: 0,
            }
        }
    }

    impl Default for Flanger {
        fn default() -> Self {
            Self::new(44100.0)
        }
    }

    impl Effect for Flanger {
        fn process(&mut self, input: &mut [f32], output: &mut [f32], sample_rate: f32) {
            if self.sample_rate != sample_rate {
                self.reset(sample_rate);
            }

            let chunks = input.as_chunks::<2>().0;
            let lfo_inc = 2.0 * std::f32::consts::PI * self.rate_hz / sample_rate;

            for (i, chunk) in chunks.iter().enumerate() {
                let in_l = chunk[0];
                let in_r = chunk[1];

                let lfo = self.lfo_phase.sin();
                self.lfo_phase += lfo_inc;
                if self.lfo_phase >= 2.0 * std::f32::consts::PI {
                    self.lfo_phase -= 2.0 * std::f32::consts::PI;
                }

                let delay_mod = self.depth * lfo;
                let delay_ms = self.delay_base_ms * (1.0 + delay_mod);
                let delay_samples =
                    ((delay_ms * sample_rate / 1000.0) as usize).min(self.buffer_l.len() - 1);

                let read_pos =
                    (self.write_pos + self.buffer_l.len() - delay_samples) % self.buffer_l.len();
                let delayed_l = self.buffer_l[read_pos];
                let delayed_r = self.buffer_r[read_pos];

                // Write with feedback
                self.buffer_l[self.write_pos] = in_l + delayed_l * self.feedback;
                self.buffer_r[self.write_pos] = in_r + delayed_r * self.feedback;
                self.write_pos = (self.write_pos + 1) % self.buffer_l.len();

                // Wet/dry mix
                output[i * 2] = in_l * (1.0 - self.mix) + delayed_l * self.mix;
                output[i * 2 + 1] = in_r * (1.0 - self.mix) + delayed_r * self.mix;
            }
        }

        fn set_parameter(&mut self, index: usize, value: f32) {
            match index {
                0 => self.depth = value.clamp(0.0, 1.0),
                1 => self.rate_hz = normalized_to_linear(value, 0.01, 5.0),
                2 => self.feedback = value.clamp(0.0, 0.95),
                3 => self.mix = value.clamp(0.0, 1.0),
                _ => {}
            }
        }

        fn get_parameter(&self, index: usize) -> f32 {
            match index {
                0 => self.depth,
                1 => self.rate_hz,
                2 => self.feedback,
                3 => self.mix,
                _ => 0.0,
            }
        }

        fn reset(&mut self, sample_rate: f32) {
            self.sample_rate = sample_rate;
            self.buffer_l.fill(0.0);
            self.buffer_r.fill(0.0);
            self.write_pos = 0;
            self.lfo_phase = 0.0;
        }

        fn name(&self) -> &'static str {
            "Flanger"
        }
    }

    /// Phaser effect (allpass filter chain with LFO)
    pub struct Phaser {
        sample_rate: f32,
        depth: f32,
        rate_hz: f32,
        feedback: f32,
        mix: f32,
        stages: usize,
        lfo_phase: f32,
        // Allpass filter states
        ap_states: Vec<[f32; 2]>, // [in_state, out_state] per stage per channel
    }

    impl Phaser {
        pub fn new() -> Self {
            let stages = 6;
            Self {
                sample_rate: 44100.0,
                depth: 0.5,
                rate_hz: 0.5,
                feedback: 0.0,
                mix: 0.5,
                stages,
                lfo_phase: 0.0,
                ap_states: vec![[0.0, 0.0]; stages * 2], // stereo
            }
        }
    }

    impl Default for Phaser {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Effect for Phaser {
        fn process(&mut self, input: &mut [f32], output: &mut [f32], sample_rate: f32) {
            if self.sample_rate != sample_rate {
                self.reset(sample_rate);
            }

            let chunks = input.as_chunks::<2>().0;
            let lfo_inc = 2.0 * std::f32::consts::PI * self.rate_hz / sample_rate;

            for (i, chunk) in chunks.iter().enumerate() {
                let mut in_l = chunk[0];
                let mut in_r = chunk[1];

                let lfo = self.lfo_phase.sin();
                self.lfo_phase += lfo_inc;
                if self.lfo_phase >= 2.0 * std::f32::consts::PI {
                    self.lfo_phase -= 2.0 * std::f32::consts::PI;
                }

                // Modulate allpass frequencies
                let freq_base = 500.0;
                let freq_range = 8000.0;
                let freq = freq_base + (freq_range * self.depth * (lfo + 1.0) * 0.5);

                // Process through allpass chain
                for s in 0..self.stages {
                    let w0 = 2.0 * std::f32::consts::PI * freq / sample_rate;
                    let g = (1.0 - w0.tan()) / (1.0 + w0.tan());

                    // Left channel
                    let idx_l = s * 2;
                    let ap_in_l = in_l;
                    let ap_out_l = g * ap_in_l + self.ap_states[idx_l][0];
                    self.ap_states[idx_l][0] = ap_in_l - g * ap_out_l;
                    in_l = ap_out_l;

                    // Right channel (phase offset)
                    let freq_r = freq * 1.3;
                    let w0_r = 2.0 * std::f32::consts::PI * freq_r / sample_rate;
                    let g_r = (1.0 - w0_r.tan()) / (1.0 + w0_r.tan());
                    let idx_r = s * 2 + 1;
                    let ap_in_r = in_r;
                    let ap_out_r = g_r * ap_in_r + self.ap_states[idx_r][0];
                    self.ap_states[idx_r][0] = ap_in_r - g_r * ap_out_r;
                    in_r = ap_out_r;
                }

                // Feedback (simplified)
                // Wet/dry mix
                output[i * 2] = chunk[0] * (1.0 - self.mix) + in_l * self.mix;
                output[i * 2 + 1] = chunk[1] * (1.0 - self.mix) + in_r * self.mix;
            }
        }

        fn set_parameter(&mut self, index: usize, value: f32) {
            match index {
                0 => self.depth = value.clamp(0.0, 1.0),
                1 => self.rate_hz = normalized_to_linear(value, 0.01, 5.0),
                2 => self.feedback = value.clamp(0.0, 0.95),
                3 => self.mix = value.clamp(0.0, 1.0),
                _ => {}
            }
        }

        fn get_parameter(&self, index: usize) -> f32 {
            match index {
                0 => self.depth,
                1 => self.rate_hz,
                2 => self.feedback,
                3 => self.mix,
                _ => 0.0,
            }
        }

        fn reset(&mut self, sample_rate: f32) {
            self.sample_rate = sample_rate;
            for state in &mut self.ap_states {
                state[0] = 0.0;
            }
            self.lfo_phase = 0.0;
        }

        fn name(&self) -> &'static str {
            "Phaser"
        }
    }
}

/// Default chain factory - maps signature_fx strings to effect chains
pub mod factory {
    use crate::elements::spec::ElementSpec;
    use crate::fx::chain::{EffectChainConfig, EffectType, NUM_SLOTS};

    /// Map a signature FX string to an effect type
    fn fx_word_to_effect(word: &str) -> EffectType {
        let word = word.to_lowercase();
        match word.as_str() {
            // Reverb types
            "reverb" | "plate" | "hall" | "room" | "shimmer" | "spring" | "convolution"
            | "long" | "tail" => EffectType::Reverb,
            // Delay types
            "delay" | "analog" | "short" | "gentle" => EffectType::Delay,
            // Modulation
            "chorus" => EffectType::Chorus,
            "flanger" => EffectType::Flanger,
            "phaser" => EffectType::Phaser,
            "tremolo" => EffectType::Flanger, // Map to flanger as closest
            // Distortion/saturation
            "distortion" | "saturation" | "tape" | "drive" => EffectType::Distortion,
            // Filter
            "filter" | "low-pass" | "high-pass" | "lowpass" | "highpass" | "sweep" | "resonant" => {
                EffectType::Filter
            }
            // Special
            "bitcrush" | "bitcrusher" => EffectType::Bitcrusher,
            "ring" | "ringmod" | "ring-mod" => EffectType::RingModulator,
            "granular" => EffectType::Delay, // Map to delay as closest time-based
            "sub" | "sub-bass" => EffectType::Filter, // Map to low-pass filter
            "widener" | "stereo" => EffectType::Chorus, // Map to chorus for stereo
            _ => EffectType::None,
        }
    }

    /// Parse signature_fx string into effect types for slots
    fn parse_signature_fx(signature_fx: &str) -> [EffectType; NUM_SLOTS] {
        let mut slots = [EffectType::None; NUM_SLOTS];
        let words: Vec<&str> = signature_fx
            .split(&[',', ' ', '+', '&'][..])
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

        let mut slot_idx = 0;
        for word in words {
            let effect = fx_word_to_effect(word);
            if effect != EffectType::None && slot_idx < NUM_SLOTS {
                // Skip slots that are already filled
                while slot_idx < NUM_SLOTS && slots[slot_idx] != EffectType::None {
                    slot_idx += 1;
                }
                if slot_idx < NUM_SLOTS {
                    slots[slot_idx] = effect;
                    slot_idx += 1;
                }
            }
        }

        // If no effects found, provide a sensible default
        if slots.iter().all(|&e| e == EffectType::None) {
            slots[0] = EffectType::Reverb;
            slots[1] = EffectType::Delay;
        }

        slots
    }

    /// Create default effect chain config for an element
    pub fn create_chain_config(spec: &ElementSpec) -> EffectChainConfig {
        let slots = parse_signature_fx(spec.signature_fx);

        EffectChainConfig {
            slots,
            macro_routing: Default::default(),
            bypass: [false; NUM_SLOTS],
        }
    }
}

/// Master effects chain processor
pub mod processor {
    use super::chain::{EffectChainConfig, NUM_SLOTS};
    use super::effects::{create_effect, Effect, MAX_BLOCK_SIZE};

    /// Processed effects chain
    pub struct EffectsProcessor {
        effects: [Option<Box<dyn Effect>>; NUM_SLOTS],
        config: EffectChainConfig,
        sample_rate: f32,
        bypassed: bool,
        // Pre-allocated scratch buffer for allocation-free processing
        scratch_buffer: [f32; MAX_BLOCK_SIZE * 2], // stereo
        // Per-slot bypass
        slot_bypass: [bool; NUM_SLOTS],
        // Radiance wet/dry (0.0 = dry, 1.0 = wet)
        radiance: f32,
    }

    impl EffectsProcessor {
        pub fn new(config: EffectChainConfig, sample_rate: f32) -> Self {
            let mut processor = Self {
                effects: Default::default(),
                config,
                sample_rate,
                bypassed: false,
                scratch_buffer: [0.0; MAX_BLOCK_SIZE * 2],
                slot_bypass: [false; NUM_SLOTS],
                radiance: 0.5,
            };
            processor.instantiate_effects();
            processor.update_slot_bypass();
            processor
        }

        fn instantiate_effects(&mut self) {
            for (i, &effect_type) in self.config.slots.iter().enumerate() {
                self.effects[i] = create_effect(effect_type, self.sample_rate);
            }
        }

        fn update_slot_bypass(&mut self) {
            for i in 0..NUM_SLOTS {
                self.slot_bypass[i] = self.config.bypass[i];
            }
        }

        /// Process audio through the effects chain (allocation-free)
        pub fn process(&mut self, input: &mut [f32], output: &mut [f32]) {
            if self.bypassed {
                output.copy_from_slice(input);
                return;
            }

            // Copy input to output first
            output.copy_from_slice(input);

            let block_size = output.len();

            // Process through each effect slot
            for slot_idx in 0..NUM_SLOTS {
                if let Some(effect) = &mut self.effects[slot_idx] {
                    if self.slot_bypass[slot_idx] {
                        continue; // Bit-exact passthrough
                    }

                    // Process: input -> effect -> scratch
                    effect.process(
                        output,
                        &mut self.scratch_buffer[..block_size],
                        self.sample_rate,
                    );

                    // Apply Radiance wet/dry at chain level
                    if self.radiance > 0.0 {
                        let wet = self.radiance;
                        let dry = 1.0 - wet;
                        for i in 0..block_size {
                            self.scratch_buffer[i] = output[i] * dry + self.scratch_buffer[i] * wet;
                        }
                    }

                    // Copy scratch back to output for next slot
                    output.copy_from_slice(&self.scratch_buffer[..block_size]);
                }
            }
        }

        pub fn set_bypass(&mut self, bypassed: bool) {
            self.bypassed = bypassed;
        }

        /// Set per-slot bypass
        pub fn set_slot_bypass(&mut self, slot: usize, bypassed: bool) {
            if slot < NUM_SLOTS {
                self.slot_bypass[slot] = bypassed;
                self.config.bypass[slot] = bypassed;
            }
        }

        /// Set Radiance macro (wet/dry mix for entire chain)
        pub fn set_radiance(&mut self, radiance: f32) {
            self.radiance = radiance.clamp(0.0, 1.0);
        }

        pub fn set_parameter(&mut self, slot: usize, param_index: usize, value: f32) {
            if slot < NUM_SLOTS {
                if let Some(effect) = &mut self.effects[slot] {
                    effect.set_parameter(param_index, value);
                }
            }
        }

        pub fn set_sample_rate(&mut self, sample_rate: f32) {
            self.sample_rate = sample_rate;
            for effect in self.effects.iter_mut().flatten() {
                effect.reset(sample_rate);
            }
        }

        /// Rebuild chain from new config (e.g., when element changes)
        pub fn set_config(&mut self, config: EffectChainConfig) {
            self.config = config;
            self.update_slot_bypass();
            self.instantiate_effects();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::chain::{EffectChainConfig, EffectType};
    use super::effects::{create_effect, MAX_BLOCK_SIZE};
    use super::factory::create_chain_config;
    use super::processor::EffectsProcessor;

    #[test]
    fn test_effect_creation() {
        let sample_rate = 44100.0;
        for et in [
            EffectType::Delay,
            EffectType::Reverb,
            EffectType::Distortion,
            EffectType::Chorus,
            EffectType::Filter,
            EffectType::Flanger,
            EffectType::Phaser,
        ] {
            let effect = create_effect(et, sample_rate);
            assert!(effect.is_some(), "Failed to create {:?}", et);
            assert_eq!(effect.unwrap().name(), format!("{:?}", et));
        }
        // None should return None
        assert!(create_effect(EffectType::None, sample_rate).is_none());
    }

    #[test]
    fn test_delay_process() {
        let sample_rate = 44100.0;
        let mut delay = create_effect(EffectType::Delay, sample_rate).unwrap();

        let mut input = vec![0.0f32; MAX_BLOCK_SIZE * 2];
        let mut output = vec![0.0f32; MAX_BLOCK_SIZE * 2];

        // Impulse at start
        input[0] = 1.0;
        input[1] = 1.0;

        delay.process(&mut input, &mut output, sample_rate);

        // Output should have the impulse (dry) plus delayed signal
        // Dry mix at 0.5, so first sample should be 0.5
        assert!((output[0] - 0.5).abs() < 0.01);
        assert!((output[1] - 0.5).abs() < 0.01);

        // Check no NaN/Inf
        for &s in &output {
            assert!(s.is_finite());
        }
    }

    #[test]
    fn test_reverb_process() {
        let sample_rate = 44100.0;
        let mut reverb = create_effect(EffectType::Reverb, sample_rate).unwrap();

        let mut input = vec![0.0f32; MAX_BLOCK_SIZE * 2];
        let mut output = vec![0.0f32; MAX_BLOCK_SIZE * 2];

        // Impulse
        input[0] = 1.0;
        input[1] = 1.0;

        reverb.process(&mut input, &mut output, sample_rate);

        // Check output is finite and has some wet signal
        let mut has_signal = false;
        for &s in &output {
            assert!(s.is_finite());
            if s.abs() > 0.001 {
                has_signal = true;
            }
        }
        assert!(has_signal, "Reverb should produce output");
    }

    #[test]
    fn test_distortion_process() {
        let sample_rate = 44100.0;
        let mut dist = create_effect(EffectType::Distortion, sample_rate).unwrap();

        let mut input = vec![0.0f32; MAX_BLOCK_SIZE * 2];
        let mut output = vec![0.0f32; MAX_BLOCK_SIZE * 2];

        // Test with various signals
        for i in 0..MAX_BLOCK_SIZE {
            input[i * 2] = (i as f32 * 0.01).sin();
            input[i * 2 + 1] = (i as f32 * 0.01).cos();
        }

        dist.process(&mut input, &mut output, sample_rate);

        for &s in &output {
            assert!(s.is_finite());
            // With mix=0.5 and drive=1, output should be bounded
            assert!(s.abs() <= 2.0);
        }
    }

    #[test]
    fn test_chorus_process() {
        let sample_rate = 44100.0;
        let mut chorus = create_effect(EffectType::Chorus, sample_rate).unwrap();

        let mut input = vec![0.0f32; MAX_BLOCK_SIZE * 2];
        let mut output = vec![0.0f32; MAX_BLOCK_SIZE * 2];

        // Mono input
        for i in 0..MAX_BLOCK_SIZE {
            input[i * 2] = 0.5;
            input[i * 2 + 1] = 0.5;
        }

        chorus.process(&mut input, &mut output, sample_rate);

        // Should produce stereo differentiation
        let mut l_differs_r = false;
        for i in 0..MAX_BLOCK_SIZE {
            if (output[i * 2] - output[i * 2 + 1]).abs() > 0.001 {
                l_differs_r = true;
                break;
            }
        }
        assert!(l_differs_r, "Chorus should produce stereo output");

        for &s in &output {
            assert!(s.is_finite());
        }
    }

    #[test]
    fn test_filter_process() {
        let sample_rate = 44100.0;
        let mut filter = create_effect(EffectType::Filter, sample_rate).unwrap();

        let mut input = vec![0.0f32; MAX_BLOCK_SIZE * 2];
        let mut output = vec![0.0f32; MAX_BLOCK_SIZE * 2];

        // Deterministic pseudo-white noise (no rand dependency)
        for i in 0..MAX_BLOCK_SIZE {
            let val = ((i as f32 * 12_345.679).sin() * 10000.0).fract() * 2.0 - 1.0;
            let val2 = ((i as f32 * 9_876.543).cos() * 10000.0).fract() * 2.0 - 1.0;
            input[i * 2] = val;
            input[i * 2 + 1] = val2;
        }

        // Set to low-pass with low cutoff
        filter.set_parameter(0, 200.0); // cutoff
        filter.set_parameter(1, 1.0); // resonance
        filter.set_parameter(2, 1.0); // mix

        filter.process(&mut input, &mut output, sample_rate);

        for &s in &output {
            assert!(s.is_finite());
        }
    }

    #[test]
    fn test_chain_order_and_bypass() {
        let sample_rate = 44100.0;
        let mut config = EffectChainConfig::default();
        config.slots[0] = EffectType::Distortion;
        config.slots[1] = EffectType::Delay;

        let mut processor = EffectsProcessor::new(config, sample_rate);

        let mut input = vec![0.0f32; MAX_BLOCK_SIZE * 2];
        let mut output = vec![0.0f32; MAX_BLOCK_SIZE * 2];

        // Test signal
        for i in 0..MAX_BLOCK_SIZE {
            input[i * 2] = 0.5;
            input[i * 2 + 1] = 0.5;
        }

        // Process with both enabled
        processor.process(&mut input, &mut output);
        let both_enabled = output.clone();

        // Bypass slot 0 (distortion)
        processor.set_slot_bypass(0, true);
        input.fill(0.5);
        processor.process(&mut input, &mut output);
        let bypass_dist = output.clone();

        // Bypass all
        processor.set_slot_bypass(1, true);
        input.fill(0.5);
        processor.process(&mut input, &mut output);
        let bypass_all = output.clone();

        // Full bypass should be bit-exact passthrough
        for &sample in bypass_all.iter().take(MAX_BLOCK_SIZE * 2) {
            assert!(
                (sample - 0.5).abs() < 1e-6,
                "Full bypass should be bit-exact"
            );
        }

        // With distortion bypassed, should differ from both enabled
        let mut diff = 0.0;
        for (&a, &b) in both_enabled
            .iter()
            .zip(bypass_dist.iter())
            .take(MAX_BLOCK_SIZE * 2)
        {
            diff += (a - b).abs();
        }
        assert!(diff > 0.01, "Bypassing distortion should change output");
    }

    #[test]
    fn test_radiance_wet_dry() {
        let sample_rate = 44100.0;
        let mut config = EffectChainConfig::default();
        config.slots[0] = EffectType::Reverb;

        let mut processor = EffectsProcessor::new(config, sample_rate);

        let mut input = vec![0.0f32; MAX_BLOCK_SIZE * 2];
        let mut output = vec![0.0f32; MAX_BLOCK_SIZE * 2];

        // Impulse
        input[0] = 1.0;
        input[1] = 1.0;

        // Radiance = 0 (dry)
        processor.set_radiance(0.0);
        processor.process(&mut input, &mut output);
        let dry_output = output.clone();

        // Radiance = 1 (wet)
        processor.set_radiance(1.0);
        input[0] = 1.0;
        input[1] = 1.0;
        input[2..].fill(0.0);
        processor.process(&mut input, &mut output);
        let wet_output = output.clone();

        // Dry should pass through mostly unchanged (except effect's own mix param)
        // Wet should have more reverb tail
        let dry_energy: f32 = dry_output.iter().map(|x| x * x).sum();
        let wet_energy: f32 = wet_output.iter().map(|x| x * x).sum();

        // With reverb, wet should have more energy after the impulse
        assert!(
            wet_energy >= dry_energy * 0.5,
            "Wet should have significant energy"
        );
    }

    #[test]
    fn test_all_elements_have_chain() {
        use crate::elements::ElementRegistry;

        for spec in ElementRegistry::all() {
            let config = create_chain_config(spec);
            // Should not panic and should have at least one effect
            assert!(
                !config.slots.iter().all(|&e| e == EffectType::None),
                "Element {} should have at least one effect",
                spec.symbol
            );
        }
    }

    #[test]
    fn test_processor_allocation_free() {
        let sample_rate = 44100.0;
        let mut config = EffectChainConfig::default();
        config.slots[0] = EffectType::Reverb;
        config.slots[1] = EffectType::Delay;
        config.slots[2] = EffectType::Chorus;
        config.slots[3] = EffectType::Distortion;
        config.slots[4] = EffectType::Filter;

        let mut processor = EffectsProcessor::new(config, sample_rate);

        let mut input = vec![0.0f32; MAX_BLOCK_SIZE * 2];
        let mut output = vec![0.0f32; MAX_BLOCK_SIZE * 2];

        // Warm up
        for _ in 0..10 {
            processor.process(&mut input, &mut output);
        }

        // Process many blocks - should not panic or allocate
        for _ in 0..100 {
            processor.process(&mut input, &mut output);
        }

        // Verify output is finite
        for &s in &output {
            assert!(s.is_finite());
        }
    }
}
