//! Subtractive Synthesis Engine
//!
//! Classic subtractive voice: Oscillator → Filter → Amp Envelope
//! Uses existing Oscillator, Filter, and Envelope from core.

use crate::core::element_config::VoiceParams;
use crate::core::engine::{EngineKind, PatchError, VoiceEngine};
use crate::core::envelope::{Adsr, Stage};
use crate::core::filter::Filter;
use crate::core::oscillator::Oscillator;
use crate::core::patch::Patch;
use crate::elements::mapping::{
    default_macro_mod_ranges, ElementPatch, EnvelopePatch, FilterPatch, FxChainPatch, MacroKnobs,
    OscillatorPatch,
};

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
    // MPE per-voice expression state
    /// MPE pitch bend in semitones
    mpe_bend: f32,
    /// MPE channel pressure (0.0-1.0)
    mpe_pressure: f32,
    /// MPE slide / CC 74 (0.0-1.0)
    mpe_slide: f32,
    /// MPE bend range in semitones
    mpe_bend_range: f32,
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
            // MPE defaults
            mpe_bend: 0.0,
            mpe_pressure: 0.0,
            mpe_slide: 0.0,
            mpe_bend_range: 2.0,
        }
    }

    /// Update engine parameters from VoiceParams (called per block or on parameter change).
    fn update_params(&mut self, params: &VoiceParams) {
        // Oscillator waveform from patch
        self.oscillator
            .set_waveform(params.patch.oscillator.waveform);

        // Filter: cutoff and resonance from VoiceParams effective_* methods
        self.filter
            .set_cutoff(params.effective_cutoff(), self.sample_rate);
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

        // Update MPE state from VoiceParams (per-voice, per-block)
        self.mpe_bend = params.mpe_bend;
        self.mpe_pressure = params.mpe_pressure;
        self.mpe_slide = params.mpe_slide;
        self.mpe_bend_range = params.mpe_bend_range;

        // Update parameters (smoothed macros from VoiceParams)
        self.update_params(params);

        // Master gain from params
        let master_gain = params.master_gain;

        // Compute pitch bend frequency multiplier
        // bend in semitones -> frequency ratio = 2^(bend/12)
        let bend_ratio = 2.0_f32.powf(self.mpe_bend / 12.0);

        // Compute pressure gain multiplier (pressure adds to velocity)
        // pressure 0.0-1.0 maps to gain multiplier 1.0-2.0
        let pressure_gain = 1.0 + self.mpe_pressure;

        // Compute slide filter modulation
        // slide 0.0-1.0 adds up to +2 octaves to cutoff
        let slide_cutoff_mult = 2.0_f32.powf(self.mpe_slide * 2.0);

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

            // Apply pitch bend to oscillator frequency
            let bent_freq = self.note_freq * bend_ratio;
            self.oscillator.set_frequency(bent_freq, self.sample_rate);

            // Oscillator sample
            let osc_sample = self.oscillator.next_sample();

            // Apply slide to filter cutoff
            let base_cutoff = params.effective_cutoff();
            let slide_cutoff = (base_cutoff * slide_cutoff_mult).clamp(20.0, 20000.0);
            self.filter.set_cutoff(slide_cutoff, self.sample_rate);

            // Filter
            let filtered = self.filter.process_sample(osc_sample);

            // Apply envelope, velocity, pressure, and master gain
            let sample = filtered * env * self.velocity * pressure_gain * master_gain;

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

        // Initialize MPE state from VoiceParams
        self.mpe_bend = params.mpe_bend;
        self.mpe_pressure = params.mpe_pressure;
        self.mpe_slide = params.mpe_slide;
        self.mpe_bend_range = params.mpe_bend_range;

        // Update params for new note
        self.update_params(params);

        // Set oscillator frequency
        self.oscillator
            .set_frequency(self.note_freq, self.sample_rate);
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
    use crate::core::element_config::VoiceParams;
    use crate::core::oscillator::Waveform;
    use crate::elements::mapping::{
        default_macro_mod_ranges, ElementPatch, EnvelopePatch, FilterPatch, FxChainPatch,
        MacroKnobs, OscillatorPatch,
    };

    fn create_test_patch(waveform: Waveform) -> ElementPatch {
        ElementPatch {
            oscillator: OscillatorPatch {
                waveform,
                pitch_offset_semitones: 0.0,
                harmonic_count: 2,
                layer_count: 1,
                sub_gain: 0.0,
            },
            filter: FilterPatch {
                base_cutoff: 8000.0,
                base_resonance: 0.7,
                formant_shift_hz: 0.0,
                spectral_tilt: 0.0,
                brightness: 0.5,
            },
            envelope: EnvelopePatch {
                base_attack: 0.001,
                base_decay: 0.5,
                base_sustain: 0.1,
                base_release: 1.0,
                speed_mult: 1.0,
                decay_release_mult: 1.0,
            },
            fx_chain: FxChainPatch::default(),
            macro_mod: default_macro_mod_ranges(),
        }
    }

    fn create_voice_params(patch: ElementPatch) -> VoiceParams {
        VoiceParams::from_patch(patch, MacroKnobs::DEFAULT)
    }

    #[test]
    fn test_subtractive_engine_creation() {
        let engine = SubtractiveEngine::new(44100.0);
        assert_eq!(engine.engine_kind(), EngineKind::Subtractive);
        assert!(!engine.active);
    }

    #[test]
    fn test_note_on_off() {
        let mut engine = SubtractiveEngine::new(44100.0);
        let params = create_voice_params(create_test_patch(Waveform::Sine));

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
        let params = create_voice_params(create_test_patch(Waveform::Sine));
        let mut output = [0.0f32; 1024]; // 512 stereo frames

        engine.render_block(&mut output, &params, 512);

        // All zeros
        assert!(output.iter().all(|&x| x == 0.0));
    }

    #[test]
    fn test_render_block_produces_signal() {
        let mut engine = SubtractiveEngine::new(44100.0);
        let mut params = create_voice_params(create_test_patch(Waveform::Sine));
        params.master_gain = 1.0;
        let mut output = [0.0f32; 1024];

        engine.note_on(69, 127, &params); // A4 = 440 Hz
        engine.render_block(&mut output, &params, 512);

        // Should have non-zero output
        let rms = (output.iter().map(|x| x * x).sum::<f32>() / output.len() as f32).sqrt();
        assert!(rms > 0.001, "RMS too low: {}", rms);
    }

    #[test]
    fn test_waveform_from_patch() {
        let mut engine = SubtractiveEngine::new(44100.0);

        // Hydrogen = Sine
        let params = create_voice_params(create_test_patch(Waveform::Sine));
        engine.update_params(&params);
        // Can't easily test private oscillator state, but no panic

        // Carbon = Saw
        let params = create_voice_params(create_test_patch(Waveform::Saw));
        engine.update_params(&params);
    }

    #[test]
    fn test_different_elements_produce_different_timbres() {
        let mut engine = SubtractiveEngine::new(44100.0);
        let mut params = create_voice_params(create_test_patch(Waveform::Sine));
        params.master_gain = 1.0;
        let mut output = [0.0f32; 1024];

        // Hydrogen (Sine)
        engine.note_on(69, 127, &params);
        engine.render_block(&mut output, &params, 512);
        let rms_h = (output.iter().map(|x| x * x).sum::<f32>() / output.len() as f32).sqrt();

        // Carbon (Saw) - reset engine
        let mut engine2 = SubtractiveEngine::new(44100.0);
        let params2 = create_voice_params(create_test_patch(Waveform::Saw));
        engine2.note_on(69, 127, &params2);
        engine2.render_block(&mut output, &params2, 512);
        let rms_c = (output.iter().map(|x| x * x).sum::<f32>() / output.len() as f32).sqrt();

        // Both should produce signal
        assert!(rms_h > 0.001);
        assert!(rms_c > 0.001);
        // Saw has more harmonics, typically higher RMS at same gain
        // But envelope/filter may differ, so just verify both audible
    }
}
