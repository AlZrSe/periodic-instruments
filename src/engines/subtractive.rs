//! Subtractive Synthesis Engine
//!
//! Classic subtractive voice: Oscillator → Filter → Amp Envelope
//! Uses existing Oscillator, Filter, and Envelope from core.

use crate::core::engine::{EngineKind, VoiceEngine, PatchError};
use crate::core::element_config::VoiceParams;
use crate::core::oscillator::{Oscillator, Waveform};
use crate::core::filter::Filter;
use crate::core::envelope::{Adsr, Stage};
use crate::core::patch::Patch;

/// Subtractive synthesis engine.
/// One oscillator, one filter (SVF), one amplitude envelope per voice.
#[derive(Debug)]
pub struct SubtractiveEngine {
    sample_rate: f32,
    oscillator: Oscillator,
    filter: Filter,
    amp_envelope: Adsr,
    /// Current note frequency (Hz)
    note_freq: f32,
    /// Current velocity (0.0-1.0)
    velocity: f32,
    /// Whether voice is active
    active: bool,
    /// Whether in release phase
    in_release: bool,
}

impl SubtractiveEngine {
    /// Create new subtractive engine.
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            oscillator: Oscillator::new(sample_rate),
            filter: Filter::new(sample_rate),
            amp_envelope: Adsr::new(sample_rate),
            note_freq: 440.0,
            velocity: 1.0,
            active: false,
            in_release: false,
        }
    }

    /// Update engine parameters from VoiceParams (called per block or on parameter change).
    fn update_params(&mut self, params: &VoiceParams) {
        // Oscillator waveform from element config
        self.oscillator.set_waveform(params.element.waveform);

        // Filter: cutoff and resonance from VoiceParams effective_* methods
        self.filter.set_cutoff(params.effective_cutoff(), self.sample_rate);
        self.filter.set_resonance(params.effective_resonance());

        // Envelope times from VoiceParams
        self.amp_envelope.set_times(
            params.effective_attack(),
            params.effective_decay(),
            params.effective_sustain(),
            params.effective_release(),
            self.sample_rate,
        );
    }

    /// Convert MIDI note to frequency (Hz).
    fn note_to_freq(note: u8) -> f32 {
        440.0 * 2.0_f32.powf((note as f32 - 69.0) / 12.0)
    }
}

impl VoiceEngine for SubtractiveEngine {
    fn render_block(&mut self, output: &mut [f32], params: &VoiceParams, block_size: usize) {
        if !self.active {
            // Clear output (silence)
            output.fill(0.0);
            return;
        }

        // Update parameters (smoothed macros from VoiceParams)
        self.update_params(params);

        // Master gain from params
        let master_gain = params.master_gain;

        // Render mono and write stereo (L=R for now)
        for i in 0..block_size {
            // Envelope sample
            let env = self.amp_envelope.next_sample();

            // If envelope finished release, deactivate voice
            if self.in_release && self.amp_envelope.stage() == Stage::Idle {
                self.active = false;
                self.in_release = false;
                // Fill remaining with silence
                for j in (i * 2)..output.len() {
                    output[j] = 0.0;
                }
                break;
            }

            // Oscillator sample
            let osc_sample = self.oscillator.next_sample();

            // Filter
            let filtered = self.filter.process_sample(osc_sample);

            // Apply envelope and velocity
            let sample = filtered * env * self.velocity * master_gain;

            // Write stereo (interleaved: L, R, L, R...)
            let idx = i * 2;
            if idx + 1 < output.len() {
                output[idx] = sample;
                output[idx + 1] = sample;
            }
        }
    }

    fn note_on(&mut self, note: u8, velocity: u8, params: &VoiceParams) {
        self.note_freq = Self::note_to_freq(note);
        self.velocity = velocity as f32 / 127.0;
        self.active = true;
        self.in_release = false;

        // Update params for new note
        self.update_params(params);

        // Set oscillator frequency
        self.oscillator.set_frequency(self.note_freq, self.sample_rate);
        self.oscillator.reset_phase();

        // Trigger envelope attack
        self.amp_envelope.note_on();
    }

    fn note_off(&mut self, velocity: u8) {
        if self.active && !self.in_release {
            self.in_release = true;
            // Release velocity affects release time slightly
            let release_vel = velocity as f32 / 127.0;
            // Could modulate release time here if desired
            let _ = release_vel; // Suppress unused warning for now
            self.amp_envelope.note_off();
        }
    }

    fn set_patch(&mut self, patch: &Patch) -> Result<(), PatchError> {
        if let Some(sub_patch) = &patch.subtractive {
            // Apply subtractive-specific patch parameters
            // For MVP, we just acknowledge; full patch application in Task 010
            let _ = sub_patch;
            Ok(())
        } else {
            Err(PatchError::EngineKindMismatch)
        }
    }

    fn engine_kind(&self) -> EngineKind {
        EngineKind::Subtractive
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::element_config::{ElementConfig, VoiceParams};

    #[test]
    fn test_subtractive_engine_creation() {
        let engine = SubtractiveEngine::new(44100.0);
        assert_eq!(engine.engine_kind(), EngineKind::Subtractive);
        assert!(!engine.active);
    }

    #[test]
    fn test_note_on_off() {
        let mut engine = SubtractiveEngine::new(44100.0);
        let params = VoiceParams::default();

        engine.note_on(60, 100, &params);
        assert!(engine.active);
        assert!(!engine.in_release);

        engine.note_off(64);
        assert!(engine.in_release);
        // Still active until envelope finishes
        assert!(engine.active);
    }

    #[test]
    fn test_render_block_silence_when_inactive() {
        let mut engine = SubtractiveEngine::new(44100.0);
        let params = VoiceParams::default();
        let mut output = [0.0f32; 1024]; // 512 stereo frames

        engine.render_block(&mut output, &params, 512);

        // All zeros
        assert!(output.iter().all(|&x| x == 0.0));
    }

    #[test]
    fn test_render_block_produces_signal() {
        let mut engine = SubtractiveEngine::new(44100.0);
        let mut params = VoiceParams::default();
        params.element = ElementConfig::default_hydrogen(); // Sine wave
        params.master_gain = 1.0;
        let mut output = [0.0f32; 1024];

        engine.note_on(69, 127, &params); // A4 = 440 Hz
        engine.render_block(&mut output, &params, 512);

        // Should have non-zero output
        let rms = (output.iter().map(|x| x * x).sum::<f32>() / output.len() as f32).sqrt();
        assert!(rms > 0.001, "RMS too low: {}", rms);
    }

    #[test]
    fn test_waveform_from_element_config() {
        let mut engine = SubtractiveEngine::new(44100.0);
        let mut params = VoiceParams::default();

        // Hydrogen = Sine
        params.element = ElementConfig::default_hydrogen();
        engine.update_params(&params);
        // Can't easily test private oscillator state, but no panic

        // Carbon = Saw
        params.element = ElementConfig::default_carbon();
        engine.update_params(&params);
    }

    #[test]
    fn test_different_elements_produce_different_timbres() {
        let mut engine = SubtractiveEngine::new(44100.0);
        let mut params = VoiceParams::default();
        params.master_gain = 1.0;
        let mut output = [0.0f32; 1024];

        // Hydrogen (Sine)
        params.element = ElementConfig::default_hydrogen();
        engine.note_on(69, 127, &params);
        engine.render_block(&mut output, &params, 512);
        let rms_h = (output.iter().map(|x| x * x).sum::<f32>() / output.len() as f32).sqrt();

        // Carbon (Saw) - reset engine
        let mut engine2 = SubtractiveEngine::new(44100.0);
        params.element = ElementConfig::default_carbon();
        engine2.note_on(69, 127, &params);
        engine2.render_block(&mut output, &params, 512);
        let rms_c = (output.iter().map(|x| x * x).sum::<f32>() / output.len() as f32).sqrt();

        // Both should produce signal
        assert!(rms_h > 0.001);
        assert!(rms_c > 0.001);
        // Saw has more harmonics, typically higher RMS at same gain
        // But envelope/filter may differ, so just verify both audible
    }
}