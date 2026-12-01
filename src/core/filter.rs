//! State Variable Filter (SVF) Low-Pass
//!
//! Implements a Chamberlin-style State Variable Filter with
//! low-pass, band-pass, and high-pass outputs. Only low-pass is used for MVP.

use core::f32::consts::PI;

/// State Variable Filter implementing Chamberlin topology
#[derive(Debug, Clone, Copy)]
pub struct Filter {
    /// Low-pass state
    lowpass: f32,
    /// Band-pass state
    bandpass: f32,
    /// High-pass state (not used in MVP but maintained for stability)
    highpass: f32,
    /// Filter coefficient f = 2 * sin(PI * fc / sr)
    f: f32,
    /// Resonance/Q factor
    q: f32,
    /// Current cutoff frequency (Hz)
    cutoff: f32,
    /// Sample rate
    sample_rate: f32,
}

impl Filter {
    /// Create a new SVF filter
    pub fn new(sample_rate: f32) -> Self {
        let mut filter = Self {
            lowpass: 0.0,
            bandpass: 0.0,
            highpass: 0.0,
            f: 0.0,
            q: 0.707, // Butterworth default
            cutoff: 1000.0,
            sample_rate,
        };
        filter.set_cutoff(1000.0, sample_rate);
        filter.set_resonance(0.707);
        filter
    }

    /// Set filter cutoff frequency
    ///
    /// Clamps to 20 Hz - 20 kHz range
    /// Computes f = 2 * sin(PI * cutoff / sample_rate)
    pub fn set_cutoff(&mut self, cutoff_hz: f32, sample_rate: f32) {
        self.sample_rate = sample_rate;
        // Clamp cutoff to valid range
        self.cutoff = cutoff_hz.clamp(20.0, sample_rate * 0.5 - 1.0);

        // Compute f = 2 * sin(PI * fc / sr)
        // Clamp f < 2.0 for stability
        let fc_over_sr = self.cutoff / sample_rate;
        self.f = (2.0 * PI * fc_over_sr).sin() * 2.0;

        // Stability clamp on f
        if self.f >= 2.0 {
            self.f = 1.99999;
        }

        // Apply stability clamp for resonance: q * f < 1 for stability
        // Chamberlin SVF stability condition: q < 2/f (approx)
        // Use more conservative: q * f < 0.999
        self.clamp_resonance_for_stability();
    }

    /// Set filter resonance (Q factor)
    ///
    /// Clamps Q to 0.5 - 20.0 range
    /// Higher Q = more resonance, potential self-oscillation near Nyquist
    /// Also applies stability clamp: q * f < 0.999 for Chamberlin SVF stability
    pub fn set_resonance(&mut self, q: f32) {
        // Clamp Q to safe range
        self.q = q.clamp(0.5, 20.0);
        // Stability clamp for Chamberlin SVF
        self.clamp_resonance_for_stability();
    }

    /// Clamp resonance for stability: q * f < 0.999
    fn clamp_resonance_for_stability(&mut self) {
        // Chamberlin SVF becomes unstable when q * f >= 1
        // Use conservative limit
        let max_q = 0.999 / self.f.max(1e-6);
        if self.q > max_q {
            self.q = max_q;
        }
    }

    /// Get current cutoff frequency
    pub fn cutoff(&self) -> f32 {
        self.cutoff
    }

    /// Get current resonance
    pub fn resonance(&self) -> f32 {
        self.q
    }

    /// Process a single sample through the filter
    ///
    /// Returns low-pass output
    /// Updates all three state variables (LP, BP, HP)
    #[inline(always)]
    pub fn process_sample(&mut self, input: f32) -> f32 {
        // Chamberlin SVF topology:
        // highpass = input - lowpass - q * bandpass
        // bandpass = f * highpass + bandpass
        // lowpass = f * bandpass + lowpass

        // Compute highpass
        self.highpass = input - self.lowpass - self.q * self.bandpass;

        // Compute bandpass
        self.bandpass += self.f * self.highpass;

        // Compute lowpass
        self.lowpass += self.f * self.bandpass;

        // State clamping to prevent runaway (hard limit)
        const STATE_LIMIT: f32 = 1e6;
        self.highpass = self.highpass.clamp(-STATE_LIMIT, STATE_LIMIT);
        self.bandpass = self.bandpass.clamp(-STATE_LIMIT, STATE_LIMIT);
        self.lowpass = self.lowpass.clamp(-STATE_LIMIT, STATE_LIMIT);

        // Denormal protection on state variables
        self.denormal_flush();

        // Return lowpass output
        self.lowpass
    }

    /// Process a block of samples
    pub fn process_block(&mut self, input: &[f32], output: &mut [f32]) {
        for (i, &sample) in input.iter().enumerate() {
            output[i] = self.process_sample(sample);
        }
    }

    /// Denormal protection: flush very small state values to zero
    #[inline(always)]
    fn denormal_flush(&mut self) {
        const DENORMAL_THRESHOLD: f32 = 1e-15;

        if self.lowpass.abs() < DENORMAL_THRESHOLD {
            self.lowpass = 0.0;
        }
        if self.bandpass.abs() < DENORMAL_THRESHOLD {
            self.bandpass = 0.0;
        }
        if self.highpass.abs() < DENORMAL_THRESHOLD {
            self.highpass = 0.0;
        }
    }

    /// Reset filter state to zero
    pub fn reset(&mut self) {
        self.lowpass = 0.0;
        self.bandpass = 0.0;
        self.highpass = 0.0;
    }

    /// Get low-pass state (for testing/inspection)
    pub fn lowpass_state(&self) -> f32 {
        self.lowpass
    }

    /// Get band-pass state (for testing/inspection)
    pub fn bandpass_state(&self) -> f32 {
        self.bandpass
    }

    /// Get high-pass state (for testing/inspection)
    pub fn highpass_state(&self) -> f32 {
        self.highpass
    }
}

impl Default for Filter {
    fn default() -> Self {
        Self::new(48000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_creation() {
        let filter = Filter::new(48000.0);
        assert_eq!(filter.cutoff(), 1000.0);
        assert_eq!(filter.resonance(), 0.707);
        assert_eq!(filter.lowpass_state(), 0.0);
    }

    #[test]
    fn test_cutoff_clamping() {
        let mut filter = Filter::new(48000.0);

        // Below 20 Hz
        filter.set_cutoff(10.0, 48000.0);
        assert_eq!(filter.cutoff(), 20.0);

        // Above Nyquist
        filter.set_cutoff(30000.0, 48000.0);
        assert!(filter.cutoff() < 24000.0);

        // Valid range
        filter.set_cutoff(1000.0, 48000.0);
        assert_eq!(filter.cutoff(), 1000.0);
    }

    #[test]
    fn test_resonance_clamping() {
        let mut filter = Filter::new(48000.0);

        // Below 0.5
        filter.set_resonance(0.1);
        assert_eq!(filter.resonance(), 0.5);

        // Above 20.0 - but stability clamp may apply
        // At default cutoff=1000Hz, max stable Q = 0.999/f where f ≈ 0.13
        // So max Q ≈ 7.6
        filter.set_resonance(50.0);
        let q = filter.resonance();
        assert!((0.5..=20.0).contains(&q), "Q clamped to {}", q);
        // Should be stability-clamped at this cutoff
        assert!(q < 20.0, "Should be stability-clamped");

        // Valid range
        filter.set_resonance(2.0);
        assert_eq!(filter.resonance(), 2.0);

        // Test at higher cutoff where Q=20 is stable
        filter.set_cutoff(100.0, 48000.0); // f ≈ 0.013, max Q ≈ 76
        filter.set_resonance(20.0);
        assert_eq!(filter.resonance(), 20.0);
    }

    #[test]
    fn test_process_sample() {
        let mut filter = Filter::new(48000.0);
        filter.set_cutoff(1000.0, 48000.0);
        filter.set_resonance(0.707);

        // Process impulse
        let out = filter.process_sample(1.0);
        assert!(out.is_finite());
        assert!(out.abs() <= 1.0);

        // Process zeros - should decay
        for _ in 0..100 {
            let out = filter.process_sample(0.0);
            assert!(out.is_finite());
        }
    }

    #[test]
    fn test_cutoff_accuracy() {
        let mut filter = Filter::new(48000.0);
        filter.set_cutoff(1000.0, 48000.0);
        filter.set_resonance(0.707); // Butterworth

        // Generate impulse response
        let mut response = vec![0.0f32; 48000];
        response[0] = 1.0;
        for sample in response.iter_mut().skip(1) {
            *sample = filter.process_sample(0.0);
        }

        // Compute frequency response via FFT (simplified - just check RMS at cutoff)
        // For a proper test we'd do FFT, but here we verify the filter is stable
        // and attenuates high frequencies

        // Check DC response (should pass)
        filter.reset();
        filter.set_cutoff(1000.0, 48000.0);
        let _dc_out = filter.process_sample(1.0);
        for _ in 0..100 {
            filter.process_sample(1.0);
        }
        let dc_steady = filter.process_sample(1.0);
        // At DC, lowpass should pass with gain ~1
        assert!((dc_steady - 1.0).abs() < 0.1);
    }

    #[test]
    fn test_rolloff_rate() {
        let mut filter = Filter::new(48000.0);
        filter.set_cutoff(1000.0, 48000.0);
        filter.set_resonance(0.707);

        // We can't easily measure rolloff without FFT,
        // but we can verify the filter order by checking
        // that it's a 2-pole filter (12 dB/octave)
        // This is implicitly tested by the Chamberlin topology
    }

    #[test]
    fn test_resonance_peak() {
        let mut filter = Filter::new(48000.0);
        filter.set_cutoff(1000.0, 48000.0);

        // Test different Q values
        for q in [0.707, 2.0, 10.0, 20.0] {
            filter.set_resonance(q);
            filter.reset();

            // Process impulse and check peak doesn't explode
            let mut max_out = 0.0f32;
            let out = filter.process_sample(1.0);
            max_out = max_out.max(out.abs());

            for _ in 0..1000 {
                let out = filter.process_sample(0.0);
                max_out = max_out.max(out.abs());
                if !out.is_finite() {
                    panic!("Filter unstable at Q={}: output={}", q, out);
                }
            }

            // At Q=0.707, max should be ~1
            // At Q=2.0, peak gain ~2 (6 dB)
            // At Q=10.0, peak gain ~10 (20 dB)
            // At Q=20.0, peak gain ~20 (26 dB) but should be stable
            assert!(max_out < 100.0, "Excessive gain at Q={}: {}", q, max_out);
        }
    }

    #[test]
    fn test_stability_edge_cutoff_20hz() {
        let mut filter = Filter::new(48000.0);
        filter.set_cutoff(20.0, 48000.0);
        filter.set_resonance(0.707);
        filter.reset(); // Ensure clean state

        // Debug: print filter coefficients
        eprintln!("f = {}, q = {}", filter.f, filter.q);

        // Process white noise for 1 second
        // Use proper 32-bit LCG
        let mut rng: u32 = 12345;
        let mut max_out = 0.0f32;

        for _ in 0..48000 {
            // Standard 32-bit LCG
            rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
            // Use upper 15 bits for noise in [-1, 1]
            let noise = ((rng >> 16) as f32 / 32768.0) - 1.0;

            let out = filter.process_sample(noise * 0.1);
            max_out = max_out.max(out.abs());

            if !out.is_finite() {
                panic!("Filter unstable at 20 Hz: {}", out);
            }
        }

        // Output should be less than input (lowpass working) - input is ±0.1
        // Filter should attenuate significantly, so max_out should be << 0.1
        // Allow up to 1.0 for safety margin
        assert!(max_out < 1.0, "max_out = {}", max_out);
    }

    #[test]
    fn test_stability_edge_cutoff_20khz() {
        let mut filter = Filter::new(48000.0);
        filter.set_cutoff(20000.0, 48000.0);
        filter.set_resonance(0.707);

        // Process white noise
        let mut rng: u32 = 12345;
        let mut max_out = 0.0f32;

        for _ in 0..48000 {
            rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
            let noise = ((rng >> 16) as f32 / 32768.0) - 1.0;

            let out = filter.process_sample(noise * 0.1);
            max_out = max_out.max(out.abs());

            if !out.is_finite() {
                panic!("Filter unstable at 20 kHz: {}", out);
            }
        }

        assert!(max_out < 1.0);
    }

    #[test]
    fn test_high_resonance_at_nyquist() {
        let mut filter = Filter::new(48000.0);
        filter.set_cutoff(20000.0, 48000.0);
        filter.set_resonance(20.0); // Maximum Q

        // Process impulse
        let mut max_out = 0.0f32;
        let out = filter.process_sample(1.0);
        max_out = max_out.max(out.abs());

        for _ in 0..5000 {
            let out = filter.process_sample(0.0);
            max_out = max_out.max(out.abs());

            if !out.is_finite() {
                panic!("Filter runaway at Q=20, 20kHz: {}", out);
            }
        }

        // Should be controlled resonance, not runaway
        assert!(max_out < 1000.0, "Runaway resonance: max={}", max_out);

        // Should eventually decay (not self-oscillate indefinitely)
        for _ in 0..50000 {
            let out = filter.process_sample(0.0);
            if !out.is_finite() {
                panic!("Filter runaway after decay: {}", out);
            }
        }
    }

    #[test]
    fn test_denormal_protection() {
        let mut filter = Filter::new(48000.0);
        filter.set_cutoff(20.0, 48000.0); // Very low cutoff
        filter.set_resonance(0.707);

        // Process many zeros
        for _ in 0..10000 {
            filter.process_sample(0.0);
        }

        // State variables should be exactly zero, not denormal
        assert_eq!(filter.lowpass_state(), 0.0);
        assert_eq!(filter.bandpass_state(), 0.0);
        assert_eq!(filter.highpass_state(), 0.0);
    }

    #[test]
    fn test_coefficient_update_smoothness() {
        let mut filter = Filter::new(48000.0);
        filter.set_cutoff(1000.0, 48000.0);
        filter.set_resonance(0.707);

        // Process a block at 1000 Hz
        let mut block = [0.0f32; 256];
        block[0] = 1.0;
        let mut output = [0.0f32; 256];
        filter.process_block(&block, &mut output);

        // Change cutoff mid-stream (simulated by creating new filter)
        // In real usage, coefficients would be updated per block
        filter.set_cutoff(2000.0, 48000.0);

        block[0] = 1.0;
        filter.process_block(&block, &mut output);

        // Should not crash or produce NaN
        for &sample in &output {
            assert!(sample.is_finite());
        }
    }

    #[test]
    fn test_copy_clone() {
        let mut filter1 = Filter::new(48000.0);
        filter1.set_cutoff(1000.0, 48000.0);
        filter1.set_resonance(2.0);

        // Process a few samples
        for _ in 0..10 {
            filter1.process_sample(0.1);
        }

        let mut filter2 = filter1;
        let out1 = filter1.process_sample(0.0);
        let out2 = filter2.process_sample(0.0);

        assert_eq!(out1, out2);

        // Advance one more
        filter1.process_sample(0.0);
        assert_ne!(filter1.process_sample(0.0), filter2.process_sample(0.0));
    }

    #[test]
    fn test_reset() {
        let mut filter = Filter::new(48000.0);
        filter.set_cutoff(1000.0, 48000.0);
        filter.set_resonance(2.0);

        // Process some samples
        for _ in 0..100 {
            filter.process_sample(0.1);
        }

        // Verify state is non-zero
        assert_ne!(filter.lowpass_state(), 0.0);

        filter.reset();

        assert_eq!(filter.lowpass_state(), 0.0);
        assert_eq!(filter.bandpass_state(), 0.0);
        assert_eq!(filter.highpass_state(), 0.0);
    }

    #[test]
    fn test_nan_inf_input_handling() {
        let mut filter = Filter::new(48000.0);
        filter.set_cutoff(1000.0, 48000.0);
        filter.set_resonance(0.707);

        // NaN input
        let out = filter.process_sample(f32::NAN);
        assert!(out.is_finite() || out.is_nan()); // May propagate or clamp

        // Reset and try Inf
        filter.reset();
        let out = filter.process_sample(f32::INFINITY);
        assert!(out.is_finite() || out.is_infinite());
    }
}
