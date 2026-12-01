//! ADSR Envelope Generator with Retrigger Handling
//!
//! Implements an ADSR envelope with exponential (RC-style) curves,
//! proper retrigger behavior, and denormal protection.

/// ADSR envelope stages
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stage {
    /// Envelope is idle (not active)
    #[default]
    Idle,
    /// Attack stage: rising from 0 to 1.0
    Attack,
    /// Decay stage: falling from 1.0 to sustain level
    Decay,
    /// Sustain stage: holding at sustain level
    Sustain,
    /// Release stage: falling from current level to 0
    Release,
}

/// ADSR Envelope Generator
#[derive(Debug, Clone, Copy)]
pub struct Adsr {
    /// Current envelope stage
    stage: Stage,
    /// Current envelope level (0.0 to 1.0)
    level: f32,
    /// Target level for current stage
    target: f32,
    /// Exponential coefficient for current stage
    coeff: f32,
    /// Attack time in seconds
    attack_time: f32,
    /// Decay time in seconds
    decay_time: f32,
    /// Sustain level (0.0 to 1.0)
    sustain_level: f32,
    /// Release time in seconds
    release_time: f32,
    /// Sample rate
    sample_rate: f32,
    /// Precomputed attack coefficient
    attack_coeff: f32,
    /// Precomputed decay coefficient
    decay_coeff: f32,
    /// Precomputed release coefficient
    release_coeff: f32,
    /// Whether note is currently held
    note_on: bool,
}

impl Adsr {
    /// Create a new ADSR envelope generator
    pub fn new(sample_rate: f32) -> Self {
        let mut adsr = Self {
            stage: Stage::Idle,
            level: 0.0,
            target: 0.0,
            coeff: 0.0,
            attack_time: 0.01,
            decay_time: 0.1,
            sustain_level: 0.7,
            release_time: 0.2,
            sample_rate,
            attack_coeff: 0.0,
            decay_coeff: 0.0,
            release_coeff: 0.0,
            note_on: false,
        };
        adsr.recompute_coefficients();
        adsr
    }

    /// Set envelope times and recompute coefficients
    ///
    /// Times are clamped to minimum 0.001 seconds
    /// Sustain level is clamped to 0.0-1.0
    /// NaN/Inf inputs are replaced with defaults
    pub fn set_times(
        &mut self,
        attack: f32,
        decay: f32,
        sustain: f32,
        release: f32,
        sample_rate: f32,
    ) {
        self.sample_rate = sample_rate;

        // Clamp and sanitize inputs
        self.attack_time = Self::clamp_time(attack);
        self.decay_time = Self::clamp_time(decay);
        self.sustain_level = sustain.clamp(0.0, 1.0);
        self.release_time = Self::clamp_time(release);

        // Handle NaN/Inf for sustain
        if !self.sustain_level.is_finite() {
            self.sustain_level = 0.7;
        }

        self.recompute_coefficients();
    }

    /// Clamp time to minimum 0.001s, handle NaN/Inf
    fn clamp_time(time: f32) -> f32 {
        if !time.is_finite() || time < 0.001 {
            0.001
        } else {
            time
        }
    }

    /// Recompute exponential coefficients from times
    ///
    /// coeff = 1.0 - exp(-1.0 / (time * sample_rate))
    /// This gives the RC-style exponential approach: level += (target - level) * coeff
    fn recompute_coefficients(&mut self) {
        self.attack_coeff = Self::time_to_coeff(self.attack_time, self.sample_rate);
        self.decay_coeff = Self::time_to_coeff(self.decay_time, self.sample_rate);
        self.release_coeff = Self::time_to_coeff(self.release_time, self.sample_rate);
    }

    /// Convert time constant to exponential coefficient
    fn time_to_coeff(time: f32, sample_rate: f32) -> f32 {
        // coeff = 1 - e^(-1/(time * sr))
        // For small time*sr, this approaches 1.0
        // For large time*sr, this approaches 0.0
        let denominator = time * sample_rate;
        if denominator <= 0.0 {
            return 1.0; // Instant
        }
        1.0 - (-1.0 / denominator).exp()
    }

    /// Trigger note on (enter Attack stage)
    ///
    /// Retriggers from any stage including Release
    pub fn note_on(&mut self) {
        self.note_on = true;
        self.stage = Stage::Attack;
        self.target = 1.0;
        self.coeff = self.attack_coeff;
        // Level continues from current value (retrigger)
    }

    /// Trigger note off (enter Release stage)
    pub fn note_off(&mut self) {
        self.note_on = false;
        self.stage = Stage::Release;
        self.target = 0.0;
        self.coeff = self.release_coeff;
        // Level continues from current value
    }

    /// Get current stage
    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// Get current level
    pub fn level(&self) -> f32 {
        self.level
    }

    /// Check if envelope is idle (release completed)
    pub fn is_idle(&self) -> bool {
        self.stage == Stage::Idle
    }

    /// Check if note is currently held
    pub fn is_note_on(&self) -> bool {
        self.note_on
    }

    /// Generate next envelope sample
    ///
    /// Returns current level and advances stage if needed
    #[inline(always)]
    pub fn next_sample(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => {
                self.level = 0.0;
                0.0
            }
            Stage::Attack => {
                self.level += (self.target - self.level) * self.coeff;
                // Check if we've reached target (1.0) - use 0.99 as practical threshold
                if self.level >= 0.99 {
                    self.level = 1.0;
                    self.enter_decay();
                }
                self.denormal_flush();
                self.level
            }
            Stage::Decay => {
                self.level += (self.target - self.level) * self.coeff;
                // Check if we've reached sustain level
                if (self.level - self.sustain_level).abs() < 1e-4 {
                    self.level = self.sustain_level;
                    self.enter_sustain();
                }
                self.denormal_flush();
                self.level
            }
            Stage::Sustain => {
                // Hold at sustain level
                self.level = self.sustain_level;
                self.denormal_flush();
                self.level
            }
            Stage::Release => {
                self.level += (self.target - self.level) * self.coeff;
                // Check if release completed (level <= 0.001 ≈ -60dB)
                if self.level <= 0.001 {
                    self.level = 0.0;
                    self.stage = Stage::Idle;
                }
                self.denormal_flush();
                self.level
            }
        }
    }

    /// Transition from Attack to Decay
    #[inline(always)]
    fn enter_decay(&mut self) {
        self.stage = Stage::Decay;
        self.target = self.sustain_level;
        self.coeff = self.decay_coeff;
    }

    /// Transition from Decay to Sustain
    #[inline(always)]
    fn enter_sustain(&mut self) {
        self.stage = Stage::Sustain;
        // target and coeff not used in sustain
    }

    /// Denormal protection: flush very small values to zero
    #[inline(always)]
    fn denormal_flush(&mut self) {
        if self.level.abs() < 1e-15 {
            self.level = 0.0;
        }
    }

    /// Process a block of samples (for efficiency)
    pub fn process_block(&mut self, output: &mut [f32]) {
        for sample in output.iter_mut() {
            *sample = self.next_sample();
        }
    }

    /// Reset envelope to idle state
    pub fn reset(&mut self) {
        self.stage = Stage::Idle;
        self.level = 0.0;
        self.target = 0.0;
        self.coeff = 0.0;
        self.note_on = false;
    }
}

impl Default for Adsr {
    fn default() -> Self {
        Self::new(48000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adsr_creation() {
        let adsr = Adsr::new(48000.0);
        assert_eq!(adsr.stage(), Stage::Idle);
        assert_eq!(adsr.level(), 0.0);
        assert!(adsr.is_idle());
        assert!(!adsr.is_note_on());
    }

    #[test]
    fn test_set_times_parameter_clamping() {
        let mut adsr = Adsr::new(48000.0);

        // Test negative attack clamped
        adsr.set_times(-0.1, 0.1, 0.5, 0.1, 48000.0);
        assert_eq!(adsr.attack_time, 0.001);

        // Test sustain > 1 clamped
        adsr.set_times(0.1, 0.1, 1.5, 0.1, 48000.0);
        assert_eq!(adsr.sustain_level, 1.0);

        // Test sustain < 0 clamped
        adsr.set_times(0.1, 0.1, -0.5, 0.1, 48000.0);
        assert_eq!(adsr.sustain_level, 0.0);

        // Test NaN attack -> default
        adsr.set_times(f32::NAN, 0.1, 0.5, 0.1, 48000.0);
        assert_eq!(adsr.attack_time, 0.001);

        // Test Inf release -> clamped
        adsr.set_times(0.1, 0.1, 0.5, f32::INFINITY, 48000.0);
        assert_eq!(adsr.release_time, 0.001); // Inf is not finite, gets clamped to min
    }

    #[test]
    fn test_note_on_enters_attack() {
        let mut adsr = Adsr::new(48000.0);
        adsr.set_times(0.1, 0.1, 0.7, 0.2, 48000.0);

        adsr.note_on();
        assert_eq!(adsr.stage(), Stage::Attack);
        assert_eq!(adsr.target, 1.0);
        assert!(adsr.is_note_on());
    }

    #[test]
    fn test_note_off_enters_release() {
        let mut adsr = Adsr::new(48000.0);
        // Use fast attack/decay to reach sustain quickly
        adsr.set_times(0.001, 0.005, 0.7, 0.2, 48000.0);

        adsr.note_on();
        // Advance to sustain (fast times) - need ~2200 + ~2000 = ~4200 samples
        for _ in 0..5000 {
            adsr.next_sample();
        }
        assert_eq!(adsr.stage(), Stage::Sustain);

        adsr.note_off();
        assert_eq!(adsr.stage(), Stage::Release);
        assert_eq!(adsr.target, 0.0);
        assert!(!adsr.is_note_on());
    }

    #[test]
    fn test_retrigger_during_attack() {
        let mut adsr = Adsr::new(48000.0);
        // Use slower attack to have a measurable mid-attack level
        adsr.set_times(0.05, 0.1, 0.7, 0.2, 48000.0);

        adsr.note_on();
        // Render ~10ms (mid-attack for 50ms attack)
        for _ in 0..480 {
            adsr.next_sample();
        }
        let level_at_retrigger = adsr.level();
        assert!(level_at_retrigger > 0.0 && level_at_retrigger < 1.0);

        // Retrigger
        adsr.note_on();
        assert_eq!(adsr.stage(), Stage::Attack);
        assert_eq!(adsr.target, 1.0);
        // Level should continue from current value
        assert!((adsr.level() - level_at_retrigger).abs() < 1e-6);
    }

    #[test]
    fn test_retrigger_during_release() {
        let mut adsr = Adsr::new(48000.0);
        // Use fast attack/decay, slow release
        adsr.set_times(0.001, 0.005, 0.7, 0.1, 48000.0);

        adsr.note_on();
        for _ in 0..2000 {
            adsr.next_sample();
        }
        adsr.note_off();
        // Render ~10ms into release
        for _ in 0..480 {
            adsr.next_sample();
        }
        let level_at_retrigger = adsr.level();
        assert!(level_at_retrigger > 0.0 && level_at_retrigger < 0.7);

        // Retrigger from release
        adsr.note_on();
        assert_eq!(adsr.stage(), Stage::Attack);
        assert_eq!(adsr.target, 1.0);
        assert!((adsr.level() - level_at_retrigger).abs() < 1e-6);
    }

    #[test]
    fn test_attack_timing() {
        let mut adsr = Adsr::new(48000.0);
        // Use faster attack for test (0.01s = 10ms)
        adsr.set_times(0.01, 0.1, 0.7, 0.2, 48000.0);

        adsr.note_on();

        let mut samples_to_99 = 0;
        // Need enough samples: ~4.6 * 0.01 * 48000 = ~2208 samples
        for i in 0..5000 {
            let level = adsr.next_sample();
            if level >= 0.99 {
                samples_to_99 = i;
                break;
            }
        }

        // Expected: ~4.6 * time_constant * sample_rate
        // time_constant = attack_time = 0.01s
        // 4.6 * 0.01 * 48000 = 2208 samples
        let expected = 4.6 * 0.01 * 48000.0;
        let tolerance = expected * 0.1; // 10% tolerance

        assert!(
            (samples_to_99 as f32 - expected).abs() < tolerance,
            "Attack timing: got {} samples, expected ~{}",
            samples_to_99,
            expected
        );
    }

    #[test]
    fn test_decay_accuracy() {
        let mut adsr = Adsr::new(48000.0);
        // Use faster times for test
        adsr.set_times(0.005, 0.02, 0.5, 0.1, 48000.0);

        adsr.note_on();
        // Get through attack (fast attack)
        for _ in 0..500 {
            adsr.next_sample();
        }
        // Now in decay, measure when it reaches sustain
        for _ in 0..20000 {
            adsr.next_sample();
            if adsr.stage() == Stage::Sustain {
                break;
            }
        }

        // Should reach sustain level within tolerance
        assert!(
            (adsr.level() - 0.5).abs() < 0.02,
            "Sustain level: {}",
            adsr.level()
        );
    }

    #[test]
    fn test_sustain_hold() {
        let mut adsr = Adsr::new(48000.0);
        // Use fast attack/decay to reach sustain quickly
        adsr.set_times(0.001, 0.005, 0.5, 0.1, 48000.0);

        adsr.note_on();
        // Get through attack and decay - need ~4200 samples
        for _ in 0..5000 {
            adsr.next_sample();
        }
        assert_eq!(adsr.stage(), Stage::Sustain);

        // Hold for 1000 samples
        let mut levels = Vec::new();
        for _ in 0..1000 {
            levels.push(adsr.next_sample());
        }

        // All levels should be the same (sustain level)
        for &level in &levels {
            assert!(
                (level - 0.5).abs() < 0.001,
                "Sustain level drifted: {}",
                level
            );
        }
    }

    #[test]
    fn test_release_completion_and_idle() {
        let mut adsr = Adsr::new(48000.0);
        // Use fast release for test
        adsr.set_times(0.001, 0.005, 0.7, 0.01, 48000.0);

        adsr.note_on();
        // Advance to sustain
        for _ in 0..5000 {
            adsr.next_sample();
        }
        adsr.note_off();

        let mut release_samples = 0;
        for i in 0..10000 {
            let _level = adsr.next_sample();
            if adsr.is_idle() {
                release_samples = i;
                break;
            }
        }

        // Expected release time: starting from sustain (0.7) with release=0.01s
        // Level = 0.7 * exp(-t / (0.01 * 48000))
        // Want level <= 0.001: 0.7 * exp(-t/480) <= 0.001
        // exp(-t/480) <= 0.001/0.7 = 0.00143
        // t >= 480 * ln(0.7/0.001) = 480 * 6.55 = 3144 samples
        let expected = 480.0 * (0.7_f32 / 0.001_f32).ln(); // ~3144
        let tolerance = expected * 0.1; // 10% tolerance

        assert!(
            (release_samples as f32 - expected).abs() < tolerance,
            "Release completed in {} samples, expected ~{}",
            release_samples,
            expected
        );

        assert!(adsr.is_idle());
        assert_eq!(adsr.level(), 0.0);
    }

    #[test]
    fn test_is_idle_after_release() {
        let mut adsr = Adsr::new(48000.0);
        adsr.set_times(0.01, 0.05, 0.7, 0.01, 48000.0); // Fast release

        adsr.note_on();
        for _ in 0..1000 {
            adsr.next_sample();
        }
        adsr.note_off();

        // Should not be idle immediately
        assert!(!adsr.is_idle());

        // Render until idle
        for _ in 0..5000 {
            adsr.next_sample();
            if adsr.is_idle() {
                break;
            }
        }

        assert!(adsr.is_idle());
    }

    #[test]
    fn test_denormal_flush() {
        let mut adsr = Adsr::new(48000.0);
        adsr.set_times(0.01, 0.05, 0.7, 0.1, 48000.0);

        adsr.note_on();
        for _ in 0..1000 {
            adsr.next_sample();
        }
        adsr.note_off();

        // Run release until very small values
        for _ in 0..100000 {
            let level = adsr.next_sample();
            if adsr.is_idle() {
                break;
            }
            // Should never produce denormals
            if level != 0.0 && level.abs() < 1e-30 {
                panic!("Denormal detected: {}", level);
            }
        }

        // After idle, should output exactly 0.0
        assert_eq!(adsr.next_sample(), 0.0);
    }

    #[test]
    fn test_sample_rate_independence() {
        let sample_rates = [44100.0, 48000.0, 88200.0, 96000.0, 192000.0];
        let attack_time = 0.1;

        for &sr in &sample_rates {
            let mut adsr = Adsr::new(sr);
            adsr.set_times(attack_time, 0.1, 0.7, 0.2, sr);

            adsr.note_on();
            let mut samples = 0;
            for _ in 0..100000 {
                adsr.next_sample();
                samples += 1;
                if adsr.stage() != Stage::Attack {
                    break;
                }
            }

            let actual_time = samples as f32 / sr;
            // Attack exits at ~0.99 which takes ~4.6 * attack_time
            let expected_time = 4.6 * attack_time;
            assert!(
                (actual_time - expected_time).abs() < expected_time * 0.1,
                "SR {}: attack time {}s (expected ~{}s)",
                sr,
                actual_time,
                expected_time
            );
        }
    }

    #[test]
    fn test_copy_clone() {
        let mut adsr1 = Adsr::new(48000.0);
        adsr1.set_times(0.1, 0.1, 0.7, 0.2, 48000.0);
        adsr1.note_on();
        for _ in 0..100 {
            adsr1.next_sample();
        }

        let mut adsr2 = adsr1;
        let level1 = adsr1.next_sample();
        let level2 = adsr2.next_sample();

        assert_eq!(level1, level2);
        assert_eq!(adsr1.stage(), adsr2.stage());

        // Advance one more
        adsr1.next_sample();
        assert_ne!(adsr1.next_sample(), adsr2.next_sample());
    }

    #[test]
    fn test_process_block() {
        let mut adsr = Adsr::new(48000.0);
        adsr.set_times(0.01, 0.05, 0.7, 0.2, 48000.0);
        adsr.note_on();

        let mut block = [0.0f32; 256];
        adsr.process_block(&mut block);

        // First sample should be > 0
        assert!(block[0] > 0.0);
        // Last sample should be > first (attack rising)
        assert!(block[255] > block[0]);
    }
}
