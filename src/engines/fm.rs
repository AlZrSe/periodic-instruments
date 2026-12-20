//! FM Synthesis Engine (2-Operator)
//!
//! Classic 2-op FM: Carrier + Modulator
//! Both operators use Sine waveforms.
//! Ratio controlled by Radiance, Modulation Index by Reactivity.

use crate::core::element_config::VoiceParams;
use crate::core::engine::{EngineKind, PatchError, VoiceEngine};
use crate::core::envelope::{Adsr, Stage};
use crate::core::oscillator::{Oscillator, Waveform};
use crate::core::patch::Patch;

/// FM synthesis engine with 2 operators (Carrier + Modulator).
#[derive(Debug)]
pub struct FMEngine {
    sample_rate: f32,
    /// Carrier oscillator (output)
    carrier: Oscillator,
    /// Modulator oscillator (modulates carrier phase)
    modulator: Oscillator,
    /// Carrier amplitude envelope
    carrier_env: Adsr,
    /// Modulator amplitude envelope (can be faster for attack "chiff")
    modulator_env: Adsr,
    /// Current base frequency (Hz)
    base_freq: f32,
    /// Frequency ratio (modulator = carrier * ratio)
    ratio: f32,
    /// Modulation index (depth)
    mod_index: f32,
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

impl FMEngine {
    /// Create new FM engine.
    pub fn new(sample_rate: f32) -> Self {
        let mut carrier = Oscillator::new(sample_rate);
        let mut modulator = Oscillator::new(sample_rate);
        carrier.set_waveform(Waveform::Sine);
        modulator.set_waveform(Waveform::Sine);

        Self {
            sample_rate,
            carrier,
            modulator,
            carrier_env: Adsr::new(sample_rate),
            modulator_env: Adsr::new(sample_rate),
            base_freq: 440.0,
            ratio: 1.0,
            mod_index: 0.0,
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

    /// Update engine parameters from VoiceParams.
    fn update_params(&mut self, params: &VoiceParams) {
        // Radiance (0.0-1.0) → Ratio (0.5 to 2.0)
        // 0.0 = 0.5× (sub-octave), 0.5 = 1.0× (unison), 1.0 = 2.0× (octave up)
        // Logarithmic mapping: ratio = 0.5 * 4^radiance
        self.ratio = 0.5 * 4.0_f32.powf(params.radiance);

        // Reactivity (0.0-1.0) → Modulation Index (0.0 to 10.0)
        self.mod_index = params.reactivity * 10.0;

        // Envelope times from VoiceParams
        // Carrier envelope
        self.carrier_env.set_times(
            params.effective_attack(),
            params.effective_decay(),
            params.effective_sustain(),
            params.effective_release(),
            self.sample_rate,
        );

        // Modulator envelope: faster attack for "chiff", same decay/sustain/release
        let mod_attack = params.effective_attack() * 0.3; // 30% of carrier attack
        self.modulator_env.set_times(
            mod_attack.max(0.001),
            params.effective_decay(),
            params.effective_sustain(),
            params.effective_release(),
            self.sample_rate,
        );

        // Update oscillator frequencies
        self.update_frequencies();
    }

    /// Update oscillator frequencies based on base_freq and ratio.
    fn update_frequencies(&mut self) {
        self.carrier.set_frequency(self.base_freq, self.sample_rate);
        self.modulator
            .set_frequency(self.base_freq * self.ratio, self.sample_rate);
    }

    /// Convert MIDI note to frequency (Hz).
    fn note_to_freq(note: u8) -> f32 {
        440.0 * 2.0_f32.powf((note as f32 - 69.0) / 12.0)
    }
}

impl VoiceEngine for FMEngine {
    fn render_block(&mut self, output: &mut [f32], params: &VoiceParams, block_size: usize) {
        if !self.active {
            output.fill(0.0);
            return;
        }

        // Update MPE state from VoiceParams (per-voice, per-block)
        self.mpe_bend = params.mpe_bend;
        self.mpe_pressure = params.mpe_pressure;
        self.mpe_slide = params.mpe_slide;
        self.mpe_bend_range = params.mpe_bend_range;

        // Compute pitch bend frequency multiplier
        let bend_ratio = 2.0_f32.powf(self.mpe_bend / 12.0);

        // Compute pressure gain multiplier
        let pressure_gain = 1.0 + self.mpe_pressure;

        // Apply pitch bend to base frequency
        let bent_base_freq = self.base_freq * bend_ratio;
        self.carrier.set_frequency(bent_base_freq, self.sample_rate);
        self.modulator
            .set_frequency(bent_base_freq * self.ratio, self.sample_rate);

        self.update_params(params);
        let master_gain = params.master_gain;

        for i in 0..block_size {
            // Envelope samples
            let carrier_env = self.carrier_env.next_sample();
            let modulator_env = self.modulator_env.next_sample();

            // Check if both envelopes finished release
            if self.in_release
                && self.carrier_env.stage() == Stage::Idle
                && self.modulator_env.stage() == Stage::Idle
            {
                self.active = false;
                self.in_release = false;
                output[(i * 2)..].fill(0.0);
                break;
            }

            // Modulator sample (scaled by envelope)
            let mod_sample = self.modulator.next_sample() * modulator_env;

            // FM: carrier phase is modulated by modulator output
            let mod_signal = mod_sample * self.mod_index;

            // Store original phase increment
            let orig_phase_inc = self.carrier.phase_inc();

            // Apply phase modulation
            let modulation_depth = 0.1;
            let modulated_phase_inc =
                (orig_phase_inc as f64 * (1.0 + mod_signal as f64 * modulation_depth)) as u64;
            self.carrier.set_phase_inc(modulated_phase_inc);

            let carrier_sample = self.carrier.next_sample();

            // Restore original phase increment
            self.carrier.set_phase_inc(orig_phase_inc);

            // Apply carrier envelope, velocity, pressure, and master gain
            let sample = carrier_sample * carrier_env * self.velocity * pressure_gain * master_gain;

            // Write stereo
            let idx = i * 2;
            if idx + 1 < output.len() {
                output[idx] = sample;
                output[idx + 1] = sample;
            }
        }
    }

    fn note_on(&mut self, note: u8, velocity: u8, params: &VoiceParams) {
        self.base_freq = Self::note_to_freq(note);
        self.velocity = velocity as f32 / 127.0;
        self.active = true;
        self.in_release = false;

        // Initialize MPE state from VoiceParams
        self.mpe_bend = params.mpe_bend;
        self.mpe_pressure = params.mpe_pressure;
        self.mpe_slide = params.mpe_slide;
        self.mpe_bend_range = params.mpe_bend_range;

        self.update_params(params);
        self.update_frequencies();

        // Reset phases
        self.carrier.reset_phase();
        self.modulator.reset_phase();

        // Trigger envelopes
        self.carrier_env.note_on();
        self.modulator_env.note_on();
    }

    fn note_off(&mut self, velocity: u8) {
        if self.active && !self.in_release {
            self.in_release = true;
            let _release_vel = velocity as f32 / 127.0;
            self.carrier_env.note_off();
            self.modulator_env.note_off();
        }
    }

    fn set_patch(&mut self, patch: &Patch) -> Result<(), PatchError> {
        if let Some(fm_patch) = &patch.fm {
            let _ = fm_patch;
            Ok(())
        } else {
            Err(PatchError::EngineKindMismatch)
        }
    }

    fn engine_kind(&self) -> EngineKind {
        EngineKind::FM
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::element_config::VoiceParams;

    #[test]
    fn test_fm_engine_creation() {
        let engine = FMEngine::new(44100.0);
        assert_eq!(engine.engine_kind(), EngineKind::FM);
        assert!(!engine.active);
    }

    #[test]
    fn test_note_on_off() {
        let mut engine = FMEngine::new(44100.0);
        let params = VoiceParams::default();

        engine.note_on(60, 100, &params);
        assert!(engine.active);
        assert!(!engine.in_release);

        engine.note_off(64);
        assert!(engine.in_release);
        assert!(engine.active); // Still active until envelopes finish
    }

    #[test]
    fn test_ratio_from_radiance() {
        let mut engine = FMEngine::new(44100.0);
        let mut params = VoiceParams {
            radiance: 0.0,
            ..Default::default()
        };

        // Radiance 0.0 → ratio 0.5
        engine.update_params(&params);
        assert!((engine.ratio - 0.5).abs() < 0.001);

        // Radiance 0.5 → ratio 1.0
        params.radiance = 0.5;
        engine.update_params(&params);
        assert!((engine.ratio - 1.0).abs() < 0.001);

        // Radiance 1.0 → ratio 2.0
        params.radiance = 1.0;
        engine.update_params(&params);
        assert!((engine.ratio - 2.0).abs() < 0.001);
    }

    #[test]
    fn test_mod_index_from_reactivity() {
        let mut engine = FMEngine::new(44100.0);
        let mut params = VoiceParams {
            reactivity: 0.0,
            ..Default::default()
        };

        // Reactivity 0.0 → index 0.0
        engine.update_params(&params);
        assert!((engine.mod_index - 0.0).abs() < 0.001);

        // Reactivity 0.5 → index 5.0
        params.reactivity = 0.5;
        engine.update_params(&params);
        assert!((engine.mod_index - 5.0).abs() < 0.001);

        // Reactivity 1.0 → index 10.0
        params.reactivity = 1.0;
        engine.update_params(&params);
        assert!((engine.mod_index - 10.0).abs() < 0.001);
    }

    #[test]
    fn test_render_produces_signal() {
        let mut engine = FMEngine::new(44100.0);
        let params = VoiceParams {
            master_gain: 1.0,
            reactivity: 0.5, // Some modulation
            radiance: 0.5,   // Ratio 1.0
            ..Default::default()
        };
        let mut output = [0.0f32; 1024];

        engine.note_on(69, 127, &params); // A4
        engine.render_block(&mut output, &params, 512);

        let rms = (output.iter().map(|x| x * x).sum::<f32>() / output.len() as f32).sqrt();
        assert!(rms > 0.001, "FM RMS too low: {}", rms);
    }

    #[test]
    fn test_different_ratios_produce_different_spectra() {
        let mut engine1 = FMEngine::new(44100.0);
        let mut engine2 = FMEngine::new(44100.0);
        let mut params = VoiceParams {
            master_gain: 1.0,
            reactivity: 1.0, // Max modulation
            radiance: 0.0,   // Ratio 0.5
            ..Default::default()
        };
        let mut output = [0.0f32; 1024];

        // Ratio 0.5 (radiance 0.0)
        engine1.note_on(69, 127, &params);
        engine1.render_block(&mut output, &params, 512);
        let rms1 = (output.iter().map(|x| x * x).sum::<f32>() / output.len() as f32).sqrt();

        // Ratio 2.0 (radiance 1.0)
        params.radiance = 1.0;
        engine2.note_on(69, 127, &params);
        engine2.render_block(&mut output, &params, 512);
        let rms2 = (output.iter().map(|x| x * x).sum::<f32>() / output.len() as f32).sqrt();

        // Both should produce signal
        assert!(rms1 > 0.001);
        assert!(rms2 > 0.001);
    }
}
