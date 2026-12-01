//! Per-Voice DSP Render Engine
//!
//! Combines Oscillator, ADSR Envelope, and Filter into a complete voice
//! with render function: osc → filter → amp envelope → output

use super::element_config::{ElementConfig, VoiceParams};
use super::envelope::{Adsr, Stage};
use super::filter::Filter;
use super::oscillator::Oscillator;
use super::voice_manager::Voice as VoiceManagerVoice;

/// Complete synthesis voice with oscillator, filter, and envelope
#[derive(Debug, Clone)]
pub struct Voice {
    /// Band-limited oscillator
    oscillator: Oscillator,
    /// ADSR amplitude envelope
    adsr: Adsr,
    /// State variable filter (low-pass)
    filter: Filter,
    /// MIDI note number (0-127)
    note: u8,
    /// MIDI velocity (0-127)
    velocity: u8,
    /// Normalized velocity (0.0-1.0)
    velocity_norm: f32,
    /// Voice is active (producing sound)
    active: bool,
    /// Current element configuration (captured at note-on)
    element_config: ElementConfig,
    /// Sample rate
    sample_rate: f32,
}

impl Voice {
    /// Create a new voice at the given sample rate
    pub fn new(sample_rate: f32) -> Self {
        Self {
            oscillator: Oscillator::new(sample_rate),
            adsr: Adsr::new(sample_rate),
            filter: Filter::new(sample_rate),
            note: 0,
            velocity: 0,
            velocity_norm: 0.0,
            active: false,
            element_config: ElementConfig::default(),
            sample_rate,
        }
    }

    /// Trigger note on
    ///
    /// Resets oscillator phase, starts ADSR attack, captures element config
    pub fn note_on(&mut self, note: u8, velocity: u8, element_config: ElementConfig) {
        self.note = note;
        self.velocity = velocity;
        self.velocity_norm = velocity as f32 / 127.0;
        self.active = true;
        self.element_config = element_config;

        // Set oscillator frequency from MIDI note
        self.oscillator.set_midi_note(note, self.sample_rate);
        // Set waveform from element config
        self.oscillator.set_waveform(element_config.waveform);
        // Reset phase for clean attack
        self.oscillator.reset_phase();

        // Configure filter from element config
        self.filter
            .set_cutoff(element_config.base_cutoff, self.sample_rate);
        self.filter.set_resonance(element_config.base_resonance);

        // Configure ADSR from element config
        self.adsr.set_times(
            element_config.base_attack,
            element_config.base_decay,
            element_config.base_sustain,
            element_config.base_release,
            self.sample_rate,
        );

        // Trigger envelope
        self.adsr.note_on();
    }

    /// Trigger note off
    pub fn note_off(&mut self) {
        self.adsr.note_off();
    }

    /// Check if voice is active (producing sound or in release)
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Check if voice is in release phase
    pub fn is_in_release(&self) -> bool {
        self.adsr.stage() == Stage::Release
    }

    /// Get current MIDI note
    pub fn note(&self) -> u8 {
        self.note
    }

    /// Get current velocity
    pub fn velocity(&self) -> u8 {
        self.velocity
    }

    /// Get current envelope stage
    pub fn envelope_stage(&self) -> Stage {
        self.adsr.stage()
    }

    /// Render audio into the provided block
    ///
    /// Signal chain: Oscillator → Filter → ADSR → Gain (velocity × master_gain)
    /// Writes stereo interleaved output (L=R for mono source)
    ///
    /// # Arguments
    /// * `block` - Output buffer (stereo interleaved, length = 2 * frames)
    /// * `params` - Voice parameters (smoothed macros, master gain, element config)
    pub fn render(&mut self, block: &mut [f32], params: &VoiceParams) {
        if !self.active {
            // Clear block if voice not active
            for sample in block.iter_mut() {
                *sample = 0.0;
            }
            return;
        }

        // Compute effective DSP parameters from macros + element config
        let cutoff = params.effective_cutoff();
        let resonance = params.effective_resonance();
        let attack = params.effective_attack();
        let decay = params.effective_decay();
        let sustain = params.effective_sustain();
        let release = params.effective_release();

        // Update filter coefficients if changed (per-block update is fine for MVP)
        self.filter.set_cutoff(cutoff, self.sample_rate);
        self.filter.set_resonance(resonance);

        // Update ADSR times if changed
        self.adsr
            .set_times(attack, decay, sustain, release, self.sample_rate);

        // Render each frame
        let frames = block.len() / 2;
        for i in 0..frames {
            // 1. Oscillator
            let osc_out = self.oscillator.next_sample();

            // 2. Filter
            let filtered = self.filter.process_sample(osc_out);

            // 3. ADSR envelope
            let env = self.adsr.next_sample();

            // 4. Apply gain: envelope * velocity * master_gain
            let gain = env * self.velocity_norm * params.master_gain;
            let out = filtered * gain;

            // Denormal flush on final output
            let out = if out.abs() < 1e-15 { 0.0 } else { out };

            // 5. Write stereo interleaved (L = R for mono source)
            block[i * 2] = out;
            block[i * 2 + 1] = out;
        }

        // Check if envelope completed release
        if self.adsr.is_idle() {
            self.active = false;
        }
    }

    /// Render mono block (for testing)
    pub fn render_mono(&mut self, block: &mut [f32], params: &VoiceParams) {
        if !self.active {
            for sample in block.iter_mut() {
                *sample = 0.0;
            }
            return;
        }

        let cutoff = params.effective_cutoff();
        let resonance = params.effective_resonance();
        let attack = params.effective_attack();
        let decay = params.effective_decay();
        let sustain = params.effective_sustain();
        let release = params.effective_release();

        self.filter.set_cutoff(cutoff, self.sample_rate);
        self.filter.set_resonance(resonance);
        self.adsr
            .set_times(attack, decay, sustain, release, self.sample_rate);

        for sample in block.iter_mut() {
            let osc_out = self.oscillator.next_sample();
            let filtered = self.filter.process_sample(osc_out);
            let env = self.adsr.next_sample();
            let gain = env * self.velocity_norm * params.master_gain;
            let out = filtered * gain;
            *sample = if out.abs() < 1e-15 { 0.0 } else { out };
        }

        if self.adsr.is_idle() {
            self.active = false;
        }
    }

    /// Reset voice to inactive state
    pub fn reset(&mut self) {
        self.active = false;
        self.note = 0;
        self.velocity = 0;
        self.velocity_norm = 0.0;
        self.oscillator.reset_phase();
        self.adsr.reset();
        self.filter.reset();
    }

    /// Set sample rate (call when sample rate changes)
    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate;
        self.oscillator = Oscillator::new(sample_rate);
        self.adsr = Adsr::new(sample_rate);
        self.filter = Filter::new(sample_rate);
    }
}

impl Default for Voice {
    fn default() -> Self {
        Self::new(48000.0)
    }
}

/// Convert from VoiceManager Voice to DSP Voice
/// Used by voice manager to initialize DSP voice
impl From<&VoiceManagerVoice> for Voice {
    fn from(vm_voice: &VoiceManagerVoice) -> Self {
        let mut voice = Voice::new(48000.0);
        voice.note = vm_voice.note;
        voice.velocity = vm_voice.velocity;
        voice.velocity_norm = vm_voice.velocity as f32 / 127.0;
        voice.active = vm_voice.active;
        // Note: oscillator, filter, adsr need to be configured separately
        voice
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::element_config::{ElementConfig, VoiceParams};

    fn create_test_voice() -> Voice {
        let mut voice = Voice::new(48000.0);
        let element = ElementConfig::default_hydrogen();
        voice.note_on(60, 100, element); // Middle C, velocity 100
        voice
    }

    #[test]
    fn test_voice_creation() {
        let voice = Voice::new(48000.0);
        assert!(!voice.is_active());
        assert_eq!(voice.note(), 0);
        assert_eq!(voice.velocity(), 0);
    }

    #[test]
    fn test_note_on() {
        let mut voice = Voice::new(48000.0);
        let element = ElementConfig::default_hydrogen();

        voice.note_on(60, 100, element);

        assert!(voice.is_active());
        assert_eq!(voice.note(), 60);
        assert_eq!(voice.velocity(), 100);
        assert!((voice.velocity_norm - 100.0 / 127.0).abs() < 0.001);
        assert_eq!(voice.envelope_stage(), Stage::Attack);
    }

    #[test]
    fn test_note_off() {
        let mut voice = create_test_voice();

        voice.note_off();

        assert!(voice.is_active()); // Still active during release
        assert_eq!(voice.envelope_stage(), Stage::Release);
    }

    #[test]
    fn test_basic_render() {
        let mut voice = create_test_voice();
        let params = VoiceParams::default();

        // Render 1 block (256 frames = 512 samples stereo)
        let mut block = [0.0f32; 512];
        voice.render(&mut block, &params);

        // Should produce non-zero output
        let mut has_signal = false;
        for &sample in &block {
            if sample != 0.0 {
                has_signal = true;
                break;
            }
        }
        assert!(has_signal, "Voice produced no output");

        // Check stereo: L == R
        for i in 0..256 {
            assert_eq!(
                block[i * 2],
                block[i * 2 + 1],
                "Stereo channels differ at frame {}",
                i
            );
        }
    }

    #[test]
    fn test_velocity_scaling() {
        let mut voice_low = Voice::new(48000.0);
        let mut voice_high = Voice::new(48000.0);
        let element = ElementConfig::default_hydrogen();

        voice_low.note_on(60, 64, element); // velocity 64 (~0.5)
        voice_high.note_on(60, 127, element); // velocity 127 (~1.0)

        let params = VoiceParams::default();

        let mut block_low = [0.0f32; 512];
        let mut block_high = [0.0f32; 512];

        voice_low.render(&mut block_low, &params);
        voice_high.render(&mut block_high, &params);

        // Measure RMS
        let rms_low: f32 = block_low.iter().map(|x| x * x).sum::<f32>().sqrt();
        let rms_high: f32 = block_high.iter().map(|x| x * x).sum::<f32>().sqrt();

        // High velocity should be ~2x low velocity (6 dB)
        let ratio = rms_high / rms_low;
        assert!((ratio - 2.0).abs() < 0.2, "Velocity ratio: {}", ratio);
    }

    #[test]
    fn test_master_gain_application() {
        let mut voice = create_test_voice();

        let mut params_unity = VoiceParams::default();
        params_unity.master_gain = 1.0;

        let mut params_half = VoiceParams::default();
        params_half.master_gain = 0.5;

        let mut block_unity = [0.0f32; 512];
        let mut block_half = [0.0f32; 512];

        voice.render(&mut block_unity, &params_unity);

        // Reset voice for second render
        let mut voice2 = create_test_voice();
        voice2.render(&mut block_half, &params_half);

        let rms_unity: f32 = block_unity.iter().map(|x| x * x).sum::<f32>().sqrt();
        let rms_half: f32 = block_half.iter().map(|x| x * x).sum::<f32>().sqrt();

        let ratio = rms_half / rms_unity;
        assert!((ratio - 0.5).abs() < 0.05, "Gain ratio: {}", ratio);
    }

    #[test]
    fn test_stereo_output_interleaved() {
        let mut voice = create_test_voice();
        let params = VoiceParams::default();

        let mut block = [0.0f32; 512];
        voice.render(&mut block, &params);

        // Verify interleaved stereo: L=R
        for i in 0..256 {
            assert_eq!(
                block[i * 2],
                block[i * 2 + 1],
                "Frame {}: L={}, R={}",
                i,
                block[i * 2],
                block[i * 2 + 1]
            );
        }
    }

    #[test]
    fn test_voice_inactive_after_release() {
        let mut voice = Voice::new(48000.0);
        let element = ElementConfig {
            base_attack: 0.001,
            base_decay: 0.001,
            base_sustain: 0.0,
            base_release: 0.001,
            ..ElementConfig::default_hydrogen()
        };
        voice.note_on(60, 100, element);
        voice.note_off();

        let params = VoiceParams::default();

        // Render until voice becomes inactive
        let mut block = [0.0f32; 512];
        let mut became_inactive = false;

        for _ in 0..100 {
            voice.render(&mut block, &params);
            if !voice.is_active() {
                became_inactive = true;
                break;
            }
        }

        assert!(
            became_inactive,
            "Voice did not become inactive after release"
        );
        assert!(voice.adsr.is_idle());
    }

    #[test]
    fn test_variable_block_size() {
        let mut voice = create_test_voice();
        let params = VoiceParams::default();

        // Test various block sizes
        for &size in &[1, 16, 64, 128, 256, 512, 1024, 4096] {
            let mut block = vec![0.0f32; size * 2]; // stereo
            voice.render(&mut block, &params);

            // Verify stereo
            for i in 0..size {
                assert_eq!(block[i * 2], block[i * 2 + 1]);
            }
        }
    }

    #[test]
    fn test_variable_sample_rate() {
        for &sr in &[44100.0, 48000.0, 88200.0, 96000.0, 192000.0] {
            let mut voice = Voice::new(sr);
            let element = ElementConfig::default_hydrogen();
            voice.note_on(60, 100, element);

            let params = VoiceParams::default();
            let mut block = [0.0f32; 512];
            voice.render(&mut block, &params);

            // Should produce valid output
            let has_signal = block.iter().any(|&x| x != 0.0);
            assert!(has_signal, "No signal at sample rate {}", sr);
        }
    }

    #[test]
    fn test_deterministic_rendering() {
        let mut voice1 = Voice::new(48000.0);
        let mut voice2 = Voice::new(48000.0);
        let element = ElementConfig::default_hydrogen();

        voice1.note_on(60, 100, element);
        voice2.note_on(60, 100, element);

        let params = VoiceParams::default();

        let mut block1 = [0.0f32; 48000]; // 1 second
        let mut block2 = [0.0f32; 48000];

        voice1.render(&mut block1, &params);
        voice2.render(&mut block2, &params);

        // Should be bit-identical
        for i in 0..block1.len() {
            assert_eq!(
                block1[i], block2[i],
                "Sample {} differs: {} vs {}",
                i, block1[i], block2[i]
            );
        }
    }

    #[test]
    fn test_denormal_flush_in_render() {
        let mut voice = Voice::new(48000.0);
        let element = ElementConfig {
            base_attack: 0.001,
            base_decay: 0.001,
            base_sustain: 0.0,
            base_release: 0.001,
            ..ElementConfig::default_hydrogen()
        };
        voice.note_on(60, 100, element);
        voice.note_off();

        let params = VoiceParams::default();
        let mut block = [0.0f32; 512];

        // Render through release tail
        for _ in 0..200 {
            voice.render(&mut block, &params);

            // Check no denormals in output
            for &sample in &block {
                if sample != 0.0 && sample.abs() < 1e-30 {
                    panic!("Denormal in output: {}", sample);
                }
            }
        }
    }

    #[test]
    fn test_macro_mapping_affects_sound() {
        let mut voice = create_test_voice();
        let element = ElementConfig::default_hydrogen();
        voice.note_on(60, 100, element);

        // Render with different macro values
        let mut params_low = VoiceParams::default();
        params_low.mass = 0.0;
        params_low.reactivity = 0.0;
        params_low.state = 0.0;
        params_low.radiance = 0.0;

        let mut params_high = VoiceParams::default();
        params_high.mass = 1.0;
        params_high.reactivity = 1.0;
        params_high.state = 1.0;
        params_high.radiance = 1.0;

        let mut block_low = [0.0f32; 512];
        let mut block_high = [0.0f32; 512];

        voice.render(&mut block_low, &params_low);

        // Reset and render with high macros
        let mut voice2 = create_test_voice();
        voice2.render(&mut block_high, &params_high);

        // They should produce different output
        let mut different = false;
        for i in 0..512 {
            if (block_low[i] - block_high[i]).abs() > 1e-6 {
                different = true;
                break;
            }
        }
        assert!(different, "Macro changes should affect output");
    }

    #[test]
    fn test_copy_clone() {
        let mut voice1 = create_test_voice();
        let params = VoiceParams::default();

        // Clone BEFORE any rendering
        let mut voice2 = voice1.clone();

        let mut block1 = [0.0f32; 512];
        let mut block2 = [0.0f32; 512];

        // Both should produce identical output from same initial state
        voice1.render(&mut block1, &params);
        voice2.render(&mut block2, &params);

        for i in 0..512 {
            assert_eq!(block1[i], block2[i], "Clone mismatch at sample {}", i);
        }

        // Advance both one more block
        voice1.render(&mut block1, &params);
        voice2.render(&mut block2, &params);

        for i in 0..512 {
            assert_eq!(
                block1[i], block2[i],
                "Clone mismatch at sample {} (2nd block)",
                i
            );
        }
    }

    #[test]
    fn test_reset() {
        let mut voice = create_test_voice();
        assert!(voice.is_active());

        voice.reset();

        assert!(!voice.is_active());
        assert_eq!(voice.note(), 0);
        assert_eq!(voice.velocity(), 0);
    }

    #[test]
    fn test_set_sample_rate() {
        let mut voice = Voice::new(48000.0);
        let element = ElementConfig::default_hydrogen();
        voice.note_on(60, 100, element);

        voice.set_sample_rate(96000.0);
        // Re-trigger note after sample rate change
        voice.note_on(60, 100, element);

        // Should still work at new sample rate
        let params = VoiceParams::default();
        let mut block = [0.0f32; 512];
        voice.render(&mut block, &params);

        let has_signal = block.iter().any(|&x| x != 0.0);
        assert!(has_signal);
    }
}
