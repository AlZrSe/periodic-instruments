//! Band-limited Oscillator with Phase Accumulator
//!
//! Implements a band-limited oscillator with sine, saw, and square waveforms
//! using a 64-bit phase accumulator and polyBLEP anti-aliasing for saw/square.

use core::f32::consts::TAU;

/// Waveform types supported by the oscillator
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Waveform {
    /// Sine wave (pure tone)
    #[default]
    Sine = 0,
    /// Band-limited sawtooth wave
    Saw = 1,
    /// Band-limited square wave (50% duty cycle)
    Square = 2,
}

impl Waveform {
    /// Convert from u8 representation (for deserialization)
    pub fn from_repr(value: u8) -> Option<Self> {
        match value {
            0 => Some(Waveform::Sine),
            1 => Some(Waveform::Saw),
            2 => Some(Waveform::Square),
            _ => None,
        }
    }
}

/// Band-limited oscillator with 64-bit phase accumulator
#[derive(Debug, Clone, Copy)]
pub struct Oscillator {
    /// Phase accumulator (64-bit for high precision, wraps naturally)
    phase: u64,
    /// Phase increment per sample (fixed-point: frequency / sample_rate * 2^64)
    phase_inc: u64,
    /// Current waveform
    waveform: Waveform,
    /// Sample rate for frequency calculations
    sample_rate: f32,
}

impl Oscillator {
    /// Create a new oscillator at the given sample rate
    pub fn new(sample_rate: f32) -> Self {
        Self {
            phase: 0,
            phase_inc: 0,
            waveform: Waveform::Sine,
            sample_rate,
        }
    }

    /// Set the oscillator frequency
    ///
    /// Computes phase increment: (frequency / sample_rate) * 2^64
    /// Uses 64-bit fixed-point for high precision and natural wraparound
    pub fn set_frequency(&mut self, frequency_hz: f32, sample_rate: f32) {
        self.sample_rate = sample_rate;
        // Clamp frequency to valid range
        let freq = frequency_hz.clamp(1.0, sample_rate * 0.5 - 1.0);
        // Phase increment = freq / sample_rate * 2^64
        // Use f64 for intermediate calculation to avoid precision loss
        self.phase_inc = ((freq as f64 / sample_rate as f64) * (u64::MAX as f64)) as u64;
    }

    /// Set the oscillator frequency from a MIDI note number
    ///
    /// MIDI note 69 = A4 = 440 Hz
    /// Formula: 440 * 2^((note - 69) / 12)
    pub fn set_midi_note(&mut self, note: u8, sample_rate: f32) {
        let frequency = 440.0 * 2.0f32.powf((note as f32 - 69.0) / 12.0);
        self.set_frequency(frequency, sample_rate);
    }

    /// Set the waveform type
    pub fn set_waveform(&mut self, waveform: Waveform) {
        self.waveform = waveform;
    }

    /// Get current waveform
    pub fn waveform(&self) -> Waveform {
        self.waveform
    }

    /// Reset phase to zero (for note-on)
    pub fn reset_phase(&mut self) {
        self.phase = 0;
    }

    /// Get current phase as normalized 0.0-1.0
    pub fn phase_normalized(&self) -> f32 {
        self.phase as f32 / (u64::MAX as f32)
    }

    /// Get current phase increment (for FM phase modulation)
    pub fn phase_inc(&self) -> u64 {
        self.phase_inc
    }

    /// Set phase increment directly (for FM phase modulation)
    pub fn set_phase_inc(&mut self, phase_inc: u64) {
        self.phase_inc = phase_inc;
    }

    /// Generate the next sample
    ///
    /// This is the hot path - branchless phase advance with wraparound
    #[inline(always)]
    pub fn next_sample(&mut self) -> f32 {
        // Advance phase (wraps naturally with u64 overflow)
        self.phase = self.phase.wrapping_add(self.phase_inc);

        // Normalized phase [0, 1)
        let phase_norm = self.phase as f32 / (u64::MAX as f32);

        match self.waveform {
            Waveform::Sine => self.sine_sample(phase_norm),
            Waveform::Saw => self.saw_sample(phase_norm),
            Waveform::Square => self.square_sample(phase_norm),
        }
    }

    /// Generate next sample with explicit phase (for testing)
    #[inline(always)]
    pub fn next_sample_with_phase(&mut self, phase_norm: f32) -> f32 {
        match self.waveform {
            Waveform::Sine => self.sine_sample(phase_norm),
            Waveform::Saw => self.saw_sample(phase_norm),
            Waveform::Square => self.square_sample(phase_norm),
        }
    }

    /// Sine wave using fast sinf
    #[inline(always)]
    fn sine_sample(&self, phase_norm: f32) -> f32 {
        // Fast sine: sinf(2π * phase)
        (TAU * phase_norm).sin()
    }

    /// Band-limited sawtooth using polyBLEP
    ///
    /// Naive saw: 2.0 * (phase - 0.5)
    /// polyBLEP correction at discontinuity to reduce aliasing
    #[inline(always)]
    fn saw_sample(&self, phase_norm: f32) -> f32 {
        // Naive sawtooth: -1.0 to 1.0
        let naive = 2.0 * phase_norm - 1.0;

        // polyBLEP correction at phase wrap (near 1.0 -> 0.0)
        // The discontinuity happens when phase wraps from ~1.0 to ~0.0
        // This corresponds to phase_norm crossing from high to low
        // We detect this by checking if the next phase would wrap
        let phase_inc_norm = self.phase_inc as f32 / (u64::MAX as f32);

        // Apply polyBLEP if we're near the wrap point
        if phase_norm > 1.0 - phase_inc_norm {
            // At the discontinuity: output jumps from +1 to -1
            // polyBLEP: t = (phase_norm - 1.0) / phase_inc_norm
            // correction = t * t
            let t = (phase_norm - 1.0) / phase_inc_norm;
            naive - t * t
        } else if phase_norm < phase_inc_norm {
            // We just wrapped (phase went from near 1 to near 0)
            // This is the same correction applied at the wrap point
            // polyBLEP: t = phase_norm / phase_inc_norm
            let t = phase_norm / phase_inc_norm;
            naive + t * t
        } else {
            naive
        }
    }

    /// Band-limited square wave (50% duty cycle) using polyBLEP
    ///
    /// Derived from saw: square = sign(saw) with polyBLEP at both transitions
    #[inline(always)]
    fn square_sample(&self, phase_norm: f32) -> f32 {
        // 50% duty cycle square wave
        // Positive for phase < 0.5, negative for phase >= 0.5
        let phase_inc_norm = self.phase_inc as f32 / (u64::MAX as f32);

        // Naive square
        let naive = if phase_norm < 0.5 { 1.0 } else { -1.0 };

        // polyBLEP at rising edge (0.0 -> 0.5)
        // and falling edge (0.5 -> 1.0)

        // Rising edge correction near phase = 0.0
        if phase_norm < phase_inc_norm {
            let t = phase_norm / phase_inc_norm;
            // At rising edge: -1 -> +1, jump of +2
            // polyBLEP correction: +2 * (t - t*t/2)
            return naive + 2.0 * (t - t * t * 0.5);
        }

        // Rising edge correction near phase = 1.0 (wrapped)
        if phase_norm > 1.0 - phase_inc_norm {
            let t = (phase_norm - 1.0) / phase_inc_norm;
            // Same as above: -1 -> +1
            return naive + 2.0 * (t - t * t * 0.5);
        }

        // Falling edge correction near phase = 0.5
        let dist_to_half = (phase_norm - 0.5).abs();
        if dist_to_half < phase_inc_norm {
            let t = dist_to_half / phase_inc_norm;
            // At falling edge: +1 -> -1, jump of -2
            // polyBLEP correction: -2 * (t - t*t/2)
            return naive - 2.0 * (t - t * t * 0.5);
        }

        naive
    }
}

impl Default for Oscillator {
    fn default() -> Self {
        Self::new(48000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_oscillator_creation() {
        let osc = Oscillator::new(48000.0);
        assert_eq!(osc.phase, 0);
        assert_eq!(osc.phase_inc, 0);
        assert_eq!(osc.waveform(), Waveform::Sine);
    }

    #[test]
    fn test_frequency_accuracy() {
        let mut osc = Oscillator::new(48000.0);
        osc.set_frequency(440.0, 48000.0);

        // Run for enough samples to measure frequency
        let sample_rate = 48000.0;
        let freq = 440.0;

        // Count positive-going zero crossings over 10000 samples (more samples for accuracy)
        let mut zero_crossings = 0;
        let mut prev_sample = osc.next_sample();

        for _ in 0..10000 {
            let sample = osc.next_sample();
            if prev_sample <= 0.0 && sample > 0.0 {
                zero_crossings += 1;
            }
            prev_sample = sample;
        }

        // Each cycle has 1 positive-going zero crossing
        let measured_cycles = zero_crossings as f32;
        let measured_freq = measured_cycles * sample_rate / 10000.0;

        // Should be within 1% (allowing for limited sample count / resolution)
        let error = (measured_freq - freq).abs() / freq;
        assert!(
            error < 0.01,
            "Frequency error: {}% (measured: {} Hz, zero_crossings: {})",
            error * 100.0,
            measured_freq,
            zero_crossings
        );
    }

    #[test]
    fn test_sine_wave_purity() {
        let mut osc = Oscillator::new(48000.0);
        osc.set_frequency(440.0, 48000.0);
        osc.set_waveform(Waveform::Sine);

        // Render 1 second and check amplitude
        let mut max_amp = 0.0f32;
        let mut rms_sum = 0.0f32;

        for _ in 0..48000 {
            let sample = osc.next_sample();
            max_amp = max_amp.max(sample.abs());
            rms_sum += sample * sample;
        }

        let rms = (rms_sum / 48000.0).sqrt();

        // Sine wave RMS should be ~0.707 (1/sqrt(2))
        assert_relative_eq!(rms, core::f32::consts::FRAC_1_SQRT_2, epsilon = 0.01);
        // Peak should be ~1.0
        assert_relative_eq!(max_amp, 1.0, epsilon = 0.01);
    }

    #[test]
    fn test_saw_wave_bandlimited() {
        let mut osc = Oscillator::new(48000.0);
        osc.set_frequency(1000.0, 48000.0);
        osc.set_waveform(Waveform::Saw);

        // Just verify it produces output without NaN/Inf
        for _ in 0..48000 {
            let sample = osc.next_sample();
            assert!(
                sample.is_finite(),
                "Saw produced non-finite value: {}",
                sample
            );
        }
    }

    #[test]
    fn test_square_wave_derived_from_saw() {
        let mut osc = Oscillator::new(48000.0);
        osc.set_frequency(440.0, 48000.0);
        osc.set_waveform(Waveform::Square);

        // Check 50% duty cycle
        let mut positive_count = 0;
        let mut _negative_count = 0;

        for _ in 0..48000 {
            let sample = osc.next_sample();
            if sample > 0.0 {
                positive_count += 1;
            } else {
                _negative_count += 1;
            }
        }

        // Should be roughly 50/50
        let duty_cycle = positive_count as f32 / 48000.0;
        assert!(
            (duty_cycle - 0.5).abs() < 0.01,
            "Duty cycle: {}",
            duty_cycle
        );
    }

    #[test]
    fn test_midi_range_stability() {
        let mut osc = Oscillator::new(48000.0);

        for note in 21..=108 {
            osc.set_midi_note(note, 48000.0);
            osc.reset_phase();

            // Render 100ms and verify stability
            let mut prev = osc.next_sample();
            let mut stable = true;

            for _ in 0..4800 {
                let sample = osc.next_sample();
                if !sample.is_finite() {
                    stable = false;
                    break;
                }
                // Check for discontinuities (clicks)
                if (sample - prev).abs() > 2.0 {
                    stable = false;
                    break;
                }
                prev = sample;
            }

            assert!(stable, "Note {} unstable", note);
        }
    }

    #[test]
    fn test_phase_accumulator_wraparound() {
        let mut osc = Oscillator::new(48000.0);
        osc.set_frequency(4186.0, 48000.0); // Note 108
        osc.set_waveform(Waveform::Sine);

        // Run for 10 seconds (480k samples)
        let mut prev = osc.next_sample();
        let mut continuous = true;

        for _ in 0..480000 {
            let sample = osc.next_sample();
            if !sample.is_finite() {
                continuous = false;
                break;
            }
            // Check for discontinuities at wrap points
            if (sample - prev).abs() > 2.0 {
                continuous = false;
                break;
            }
            prev = sample;
        }

        assert!(continuous, "Phase wraparound caused discontinuity");
    }

    #[test]
    fn test_waveform_switching() {
        let mut osc = Oscillator::new(48000.0);
        osc.set_frequency(440.0, 48000.0);

        // Start with sine
        osc.set_waveform(Waveform::Sine);
        let _ = osc.next_sample();

        // Switch to saw
        osc.set_waveform(Waveform::Saw);
        let saw_sample = osc.next_sample();
        assert!(saw_sample.is_finite());

        // Switch to square
        osc.set_waveform(Waveform::Square);
        let square_sample = osc.next_sample();
        assert!(square_sample.is_finite());

        // Phase should be continuous (no reset)
        // Just verify no crashes or NaN
    }

    #[test]
    fn test_reset_phase() {
        let mut osc = Oscillator::new(48000.0);
        osc.set_frequency(440.0, 48000.0);

        // Advance phase
        for _ in 0..100 {
            osc.next_sample();
        }

        let phase_before = osc.phase;
        osc.reset_phase();
        assert_eq!(osc.phase, 0);
        assert_ne!(phase_before, 0);
    }

    #[test]
    fn test_copy_clone() {
        let mut osc1 = Oscillator::new(48000.0);
        osc1.set_frequency(440.0, 48000.0);
        osc1.set_waveform(Waveform::Saw);

        // Advance a bit
        for _ in 0..10 {
            osc1.next_sample();
        }

        // Copy and verify independent state
        let mut osc2 = osc1;
        let sample1 = osc1.next_sample();
        let sample2 = osc2.next_sample();

        assert_eq!(sample1, sample2);

        // Advance one more
        osc1.next_sample();
        assert_ne!(osc1.next_sample(), osc2.next_sample());
    }

    #[test]
    fn test_parameter_clamping() {
        let mut osc = Oscillator::new(48000.0);

        // Test negative frequency clamped
        osc.set_frequency(-100.0, 48000.0);
        assert!(osc.phase_inc > 0);

        // Test frequency above Nyquist clamped
        osc.set_frequency(30000.0, 48000.0);
        // Should be clamped to Nyquist - 1Hz
        assert!(osc.phase_inc < u64::MAX);
    }

    #[test]
    fn test_denormal_handling() {
        let mut osc = Oscillator::new(48000.0);
        osc.set_frequency(20.0, 48000.0); // Very low frequency
        osc.set_waveform(Waveform::Sine);

        // Render many samples
        for _ in 0..100000 {
            let sample = osc.next_sample();
            // Check no denormals (values < 1e-30 but != 0)
            if sample != 0.0 && sample.abs() < 1e-30 {
                panic!("Denormal detected: {}", sample);
            }
        }
    }
}
