//! Element Configuration — per-element DSP parameter definitions
//!
//! Defines the base configuration for each element (H–Pu) including
//! waveform, filter settings, and envelope times.
//!
//! Macro mapping formulas per `docs/elements.md` DSP Parameter Mapping table.

use super::oscillator::Waveform;

/// Element configuration containing base synthesis parameters
#[derive(Debug, Clone, Copy)]
pub struct ElementConfig {
    /// Base oscillator waveform
    pub waveform: Waveform,
    /// Base filter cutoff frequency (Hz)
    pub base_cutoff: f32,
    /// Base filter resonance (Q factor)
    pub base_resonance: f32,
    /// Base attack time (seconds)
    pub base_attack: f32,
    /// Base decay time (seconds)
    pub base_decay: f32,
    /// Base sustain level (0.0-1.0)
    pub base_sustain: f32,
    /// Base release time (seconds)
    pub base_release: f32,
}

impl ElementConfig {
    /// Create default configuration (Hydrogen-like)
    pub fn default_hydrogen() -> Self {
        Self {
            waveform: Waveform::Sine,
            base_cutoff: 8000.0,
            base_resonance: 0.7,
            base_attack: 0.001,
            base_decay: 0.5,
            base_sustain: 0.1,
            base_release: 1.0,
        }
    }

    /// Create configuration for Carbon (element 6)
    pub fn default_carbon() -> Self {
        Self {
            waveform: Waveform::Saw,
            base_cutoff: 3000.0,
            base_resonance: 1.0,
            base_attack: 0.01,
            base_decay: 0.3,
            base_sustain: 0.5,
            base_release: 0.5,
        }
    }

    /// Create configuration for Gold (element 79)
    pub fn default_gold() -> Self {
        Self {
            waveform: Waveform::Sine,
            base_cutoff: 2000.0,
            base_resonance: 1.5,
            base_attack: 0.1,
            base_decay: 1.0,
            base_sustain: 0.7,
            base_release: 2.0,
        }
    }

    /// Get element config by atomic number (1-94)
    ///
    /// Returns Hydrogen config for unknown elements
    pub fn from_atomic_number(atomic_number: u8) -> Self {
        match atomic_number {
            1 => Self::default_hydrogen(), // H
            6 => Self::default_carbon(),   // C
            79 => Self::default_gold(),    // Au
            // Add more element-specific configs as needed
            _ => Self::default_hydrogen(), // Default to Hydrogen
        }
    }
}

impl Default for ElementConfig {
    fn default() -> Self {
        Self::default_hydrogen()
    }
}

/// Voice parameters passed to render function
/// Contains smoothed macro values and element config snapshot
#[derive(Debug, Clone, Copy)]
pub struct VoiceParams {
    /// Smoothed master gain (linear 0.0-2.0)
    pub master_gain: f32,
    /// Smoothed Mass macro (0.0-1.0)
    pub mass: f32,
    /// Smoothed Reactivity macro (0.0-1.0)
    pub reactivity: f32,
    /// Smoothed State macro (0.0-1.0)
    pub state: f32,
    /// Smoothed Radiance macro (0.0-1.0)
    pub radiance: f32,
    /// Current element configuration (snapshot at note-on)
    pub element: ElementConfig,
}

impl Default for VoiceParams {
    fn default() -> Self {
        Self {
            master_gain: 1.0,
            mass: 0.5,
            reactivity: 0.5,
            state: 0.5,
            radiance: 0.5,
            element: ElementConfig::default(),
        }
    }
}

impl VoiceParams {
    /// Compute effective filter cutoff from base + macro modulation
    ///
    /// Mapping per docs/elements.md:
    /// - Reactivity → filter brightness/cutoff
    /// - Radiance → spectral shift (cutoff offset)
    /// - Mass → low-end weight (inverse cutoff)
    pub fn effective_cutoff(&self) -> f32 {
        let base = self.element.base_cutoff;

        // Reactivity: 0.0-1.0 maps to cutoff multiplier ~0.1 to 10.0
        // Exponential mapping for musical response
        let reactivity_mult =
            (0.1_f32).powf(1.0 - self.reactivity) * (10.0_f32).powf(self.reactivity);

        // Radiance: shifts cutoff up (brighter) or down (darker)
        // 0.0 = -2 octaves, 0.5 = no shift, 1.0 = +2 octaves
        let radiance_shift = 2.0_f32.powf((self.radiance - 0.5) * 4.0);

        // Mass: adds low-end weight (lowers cutoff slightly at high mass)
        let mass_factor = 1.0 - self.mass * 0.3; // Up to -30% cutoff

        let cutoff = base * reactivity_mult * radiance_shift * mass_factor;

        // Clamp to valid range
        cutoff.clamp(20.0, 20000.0)
    }

    /// Compute effective resonance from base + macro modulation
    pub fn effective_resonance(&self) -> f32 {
        let base = self.element.base_resonance;

        // Reactivity increases resonance
        // Mass adds resonance (density)
        let reactivity_boost = 1.0 + self.reactivity * 3.0; // Up to 4x
        let mass_boost = 1.0 + self.mass * 1.0; // Up to 2x

        (base * reactivity_boost * mass_boost).clamp(0.5, 20.0)
    }

    /// Compute effective attack time from base + macro modulation
    ///
    /// Reactivity → faster attack
    /// State → envelope curvature
    pub fn effective_attack(&self) -> f32 {
        let base = self.element.base_attack;

        // Reactivity: higher = faster attack (shorter time)
        // 0.0 = base * 10, 1.0 = base * 0.1
        let reactivity_factor = 10.0_f32.powf(-self.reactivity);

        // State: affects attack curve
        let state_factor = 1.0 + self.state * 0.5;

        (base * reactivity_factor * state_factor).clamp(0.001, 10.0)
    }

    /// Compute effective decay time from base + macro modulation
    ///
    /// Mass → longer decay (heavier elements decay slower)
    pub fn effective_decay(&self) -> f32 {
        let base = self.element.base_decay;

        // Mass: higher = longer decay
        // 0.0 = base, 1.0 = base * 10
        let mass_factor = 10.0_f32.powf(self.mass);

        // State: affects decay curve
        let state_factor = 1.0 + self.state * 0.5;

        (base * mass_factor * state_factor).clamp(0.001, 30.0)
    }

    /// Compute effective sustain level from base + macro modulation
    ///
    /// State → sustain level
    pub fn effective_sustain(&self) -> f32 {
        let base = self.element.base_sustain;

        // State: 0.0 = low sustain, 1.0 = high sustain
        // Map to 0.0-1.0 range around base
        let state_mod = (self.state - 0.5) * 0.5; // ±0.25

        (base + state_mod).clamp(0.0, 1.0)
    }

    /// Compute effective release time from base + macro modulation
    ///
    /// Mass → longer release (heavier elements)
    pub fn effective_release(&self) -> f32 {
        let base = self.element.base_release;

        // Mass: higher = longer release
        let mass_factor = 10.0_f32.powf(self.mass * 0.5); // Up to ~3x

        (base * mass_factor).clamp(0.001, 30.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_element_config_hydrogen() {
        let config = ElementConfig::default_hydrogen();
        assert_eq!(config.waveform, Waveform::Sine);
        assert_eq!(config.base_cutoff, 8000.0);
        assert_eq!(config.base_attack, 0.001);
    }

    #[test]
    fn test_element_config_carbon() {
        let config = ElementConfig::default_carbon();
        assert_eq!(config.waveform, Waveform::Saw);
        assert_eq!(config.base_cutoff, 3000.0);
    }

    #[test]
    fn test_element_config_gold() {
        let config = ElementConfig::default_gold();
        assert_eq!(config.waveform, Waveform::Sine);
        assert_eq!(config.base_cutoff, 2000.0);
    }

    #[test]
    fn test_element_config_from_atomic_number() {
        let h = ElementConfig::from_atomic_number(1);
        assert_eq!(h.waveform, Waveform::Sine);

        let c = ElementConfig::from_atomic_number(6);
        assert_eq!(c.waveform, Waveform::Saw);

        let au = ElementConfig::from_atomic_number(79);
        assert_eq!(au.waveform, Waveform::Sine);

        // Unknown falls back to Hydrogen
        let unknown = ElementConfig::from_atomic_number(99);
        assert_eq!(unknown.waveform, Waveform::Sine);
    }

    #[test]
    fn test_voice_params_default() {
        let params = VoiceParams::default();
        assert_eq!(params.master_gain, 1.0);
        assert_eq!(params.mass, 0.5);
        assert_eq!(params.reactivity, 0.5);
        assert_eq!(params.state, 0.5);
        assert_eq!(params.radiance, 0.5);
    }

    #[test]
    fn test_effective_cutoff_mapping() {
        let mut params = VoiceParams::default();
        params.element = ElementConfig::default_hydrogen(); // base_cutoff = 8000

        // At default macros (0.5), cutoff should be near base
        let cutoff_neutral = params.effective_cutoff();
        assert!((cutoff_neutral - 8000.0).abs() < 2000.0);

        // High reactivity = higher cutoff
        params.reactivity = 1.0;
        let cutoff_high_react = params.effective_cutoff();
        assert!(cutoff_high_react > cutoff_neutral);

        // Low reactivity = lower cutoff
        params.reactivity = 0.0;
        let cutoff_low_react = params.effective_cutoff();
        assert!(cutoff_low_react < cutoff_neutral);

        // High radiance = higher cutoff
        params.reactivity = 0.5;
        params.radiance = 1.0;
        let cutoff_high_rad = params.effective_cutoff();
        assert!(cutoff_high_rad > cutoff_neutral);

        // High mass = lower cutoff (more low-end)
        params.radiance = 0.5;
        params.mass = 1.0;
        let cutoff_high_mass = params.effective_cutoff();
        assert!(cutoff_high_mass < cutoff_neutral);
    }

    #[test]
    fn test_effective_resonance_mapping() {
        let mut params = VoiceParams::default();
        params.element = ElementConfig::default_hydrogen(); // base_resonance = 0.7

        let res_neutral = params.effective_resonance();

        // High reactivity = higher resonance
        params.reactivity = 1.0;
        let res_high = params.effective_resonance();
        assert!(res_high > res_neutral);

        // High mass = higher resonance
        params.reactivity = 0.5;
        params.mass = 1.0;
        let res_mass = params.effective_resonance();
        assert!(res_mass > res_neutral);
    }

    #[test]
    fn test_effective_attack_mapping() {
        let mut params = VoiceParams::default();
        params.element = ElementConfig::default_carbon(); // base_attack = 0.01

        let attack_neutral = params.effective_attack();

        // High reactivity = faster attack (shorter)
        params.reactivity = 1.0;
        let attack_fast = params.effective_attack();
        assert!(attack_fast < attack_neutral);

        // Low reactivity = slower attack
        params.reactivity = 0.0;
        let attack_slow = params.effective_attack();
        assert!(attack_slow > attack_neutral);
    }

    #[test]
    fn test_effective_decay_mapping() {
        let mut params = VoiceParams::default();
        params.element = ElementConfig::default_carbon(); // base_decay = 0.3

        let decay_neutral = params.effective_decay();

        // High mass = longer decay
        params.mass = 1.0;
        let decay_long = params.effective_decay();
        assert!(decay_long > decay_neutral);

        // Low mass = shorter decay
        params.mass = 0.0;
        let decay_short = params.effective_decay();
        assert!(decay_short < decay_neutral);
    }

    #[test]
    fn test_effective_sustain_mapping() {
        let mut params = VoiceParams::default();
        params.element = ElementConfig::default_carbon(); // base_sustain = 0.5

        let sustain_neutral = params.effective_sustain();

        // High state = higher sustain
        params.state = 1.0;
        let sustain_high = params.effective_sustain();
        assert!(sustain_high > sustain_neutral);

        // Low state = lower sustain
        params.state = 0.0;
        let sustain_low = params.effective_sustain();
        assert!(sustain_low < sustain_neutral);
    }

    #[test]
    fn test_effective_release_mapping() {
        let mut params = VoiceParams::default();
        params.element = ElementConfig::default_carbon(); // base_release = 0.5

        let release_neutral = params.effective_release();

        // High mass = longer release
        params.mass = 1.0;
        let release_long = params.effective_release();
        assert!(release_long > release_neutral);
    }

    #[test]
    fn test_parameter_clamping() {
        let mut params = VoiceParams::default();
        params.element = ElementConfig::default_hydrogen();

        // Test extreme values don't cause NaN/Inf
        params.reactivity = 1.0;
        params.radiance = 1.0;
        params.mass = 1.0;
        params.state = 1.0;

        let cutoff = params.effective_cutoff();
        assert!(cutoff.is_finite());
        assert!((20.0..=20000.0).contains(&cutoff));

        let res = params.effective_resonance();
        assert!(res.is_finite());
        assert!((0.5..=20.0).contains(&res));

        let attack = params.effective_attack();
        assert!(attack.is_finite());
        assert!((0.001..=10.0).contains(&attack));

        let decay = params.effective_decay();
        assert!(decay.is_finite());
        assert!((0.001..=30.0).contains(&decay));

        let sustain = params.effective_sustain();
        assert!(sustain.is_finite());
        assert!((0.0..=1.0).contains(&sustain));

        let release = params.effective_release();
        assert!(release.is_finite());
        assert!((0.001..=30.0).contains(&release));
    }

    #[test]
    fn test_copy_clone() {
        let params1 = VoiceParams::default();
        let params2 = params1;

        assert_eq!(params1.master_gain, params2.master_gain);
        assert_eq!(params1.element.waveform, params2.element.waveform);
    }
}
