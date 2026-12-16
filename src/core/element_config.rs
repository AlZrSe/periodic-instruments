//! Element Configuration — per-element DSP parameter definitions
//!
//! Defines the base configuration for each element (H–Pu) including
//! waveform, filter settings, and envelope times.
//!
//! Macro mapping formulas per `docs/elements.md` DSP Parameter Mapping table.

use super::oscillator::Waveform;
use crate::elements::mapping::{ElementPatch, MacroModRanges};

pub use crate::elements::mapping::MacroKnobs;

/// Element configuration containing base synthesis parameters (legacy, kept for compatibility)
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

    /// Get element config by atomic number (1-94) - legacy fallback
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

    /// Convert from ElementPatch (for integration with new patch system)
    pub fn from_patch(patch: &ElementPatch) -> Self {
        Self {
            waveform: patch.oscillator.waveform,
            base_cutoff: patch.filter.base_cutoff,
            base_resonance: patch.filter.base_resonance,
            base_attack: patch.envelope.base_attack,
            base_decay: patch.envelope.base_decay,
            base_sustain: patch.envelope.base_sustain,
            base_release: patch.envelope.base_release,
        }
    }
}

impl Default for ElementConfig {
    fn default() -> Self {
        Self::default_hydrogen()
    }
}

/// Voice parameters passed to render function
/// Contains smoothed macro values, element patch snapshot, and per-voice MPE state
#[derive(Debug, Clone)]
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
    /// Current element patch (snapshot at note-on)
    pub patch: ElementPatch,
    // MPE per-voice expression state
    /// MPE pitch bend in semitones (default 0, range ±48 for MPE, ±2 for non-MPE)
    pub mpe_bend: f32,
    /// MPE channel pressure (0.0-1.0)
    pub mpe_pressure: f32,
    /// MPE slide / CC 74 (0.0-1.0)
    pub mpe_slide: f32,
    /// MPE bend range in semitones (configurable, default 48 for MPE, 2 for non-MPE)
    pub mpe_bend_range: f32,
}

impl Default for VoiceParams {
    fn default() -> Self {
        // Create a minimal default patch for Hydrogen
        let patch = ElementPatch {
            oscillator: crate::elements::mapping::OscillatorPatch {
                waveform: Waveform::Sine,
                pitch_offset_semitones: 0.0,
                harmonic_count: 2,
                layer_count: 1,
                sub_gain: 0.0,
            },
            filter: crate::elements::mapping::FilterPatch {
                base_cutoff: 8000.0,
                base_resonance: 0.7,
                formant_shift_hz: 0.0,
                spectral_tilt: 0.0,
                brightness: 0.5,
            },
            envelope: crate::elements::mapping::EnvelopePatch {
                base_attack: 0.001,
                base_decay: 0.5,
                base_sustain: 0.1,
                base_release: 1.0,
                speed_mult: 1.0,
                decay_release_mult: 1.0,
            },
            fx_chain: crate::elements::mapping::FxChainPatch::default(),
            macro_mod: MacroModRanges::default(),
        };

        Self {
            master_gain: 1.0,
            mass: 0.5,
            reactivity: 0.5,
            state: 0.5,
            radiance: 0.5,
            patch,
            // MPE defaults (non-MPE mode)
            mpe_bend: 0.0,
            mpe_pressure: 0.0,
            mpe_slide: 0.0,
            mpe_bend_range: 2.0,
        }
    }
}

impl VoiceParams {
    /// Create VoiceParams from an ElementPatch and macro values
    pub fn from_patch(patch: ElementPatch, macros: MacroKnobs) -> Self {
        Self {
            master_gain: 1.0,
            mass: macros.mass,
            reactivity: macros.reactivity,
            state: macros.state,
            radiance: macros.radiance,
            patch,
            // MPE defaults (will be overridden per-voice in processor)
            mpe_bend: 0.0,
            mpe_pressure: 0.0,
            mpe_slide: 0.0,
            mpe_bend_range: 2.0,
        }
    }

    /// Compute effective filter cutoff from patch base + macro modulation
    ///
    /// Mapping per docs/elements.md:
    /// - Reactivity → filter brightness/cutoff
    /// - Radiance → spectral shift (cutoff offset)
    /// - Mass → low-end weight (inverse cutoff)
    pub fn effective_cutoff(&self) -> f32 {
        let base = self.patch.filter.base_cutoff;

        // Reactivity: 0.0-1.0 maps to cutoff multiplier ~0.1 to 10.0
        // Exponential mapping for musical response
        let reactivity_mult =
            (0.1_f32).powf(1.0 - self.reactivity) * (10.0_f32).powf(self.reactivity);

        // Radiance: shifts cutoff up (brighter) or down (darker)
        // 0.0 = -2 octaves, 0.5 = no shift, 1.0 = +2 octaves
        let radiance_shift = 2.0_f32.powf((self.radiance - 0.5) * 4.0);

        // Mass: adds low-end weight (lowers cutoff slightly at high mass)
        let mass_factor = 1.0 - self.mass * 0.3; // Up to -30% cutoff

        // Brightness from patch (electronegativity mapping)
        let brightness_factor = 0.5 + self.patch.filter.brightness * 0.5;

        // Formant shift from emission color
        let formant_mult = if self.patch.filter.formant_shift_hz != 0.0 {
            2.0_f32.powf(self.patch.filter.formant_shift_hz / 1200.0) // Convert Hz to semitone ratio
        } else {
            1.0
        };

        let cutoff = base
            * reactivity_mult
            * radiance_shift
            * mass_factor
            * brightness_factor
            * formant_mult;

        // Clamp to valid range
        cutoff.clamp(20.0, 20000.0)
    }

    /// Compute effective resonance from patch base + macro modulation
    pub fn effective_resonance(&self) -> f32 {
        let base = self.patch.filter.base_resonance;

        // Reactivity increases resonance
        let reactivity_boost = 1.0 + self.reactivity * 3.0; // Up to 4x

        // Mass adds resonance (density)
        let mass_boost = 1.0 + self.mass * 1.0; // Up to 2x

        // Magnetism resonance boost from patch
        let magnetism_boost = self.patch.fx_chain.resonance_boost;

        (base * reactivity_boost * mass_boost * magnetism_boost).clamp(0.5, 20.0)
    }

    /// Compute effective attack time from patch base + macro modulation
    ///
    /// Reactivity → faster attack
    /// State → envelope curvature
    pub fn effective_attack(&self) -> f32 {
        let base = self.patch.envelope.base_attack;

        // Reactivity: higher = faster attack (shorter time)
        // 0.0 = base * 10, 1.0 = base * 0.1
        let reactivity_factor = 10.0_f32.powf(-self.reactivity);

        // Reactivity speed multiplier from patch
        let speed_factor = self.patch.envelope.speed_mult;

        // State: affects attack curve
        let state_factor = 1.0 + self.state * 0.5;

        (base * reactivity_factor * speed_factor * state_factor).clamp(0.0001, 10.0)
    }

    /// Compute effective decay time from patch base + macro modulation
    ///
    /// Mass → longer decay (heavier elements decay slower)
    pub fn effective_decay(&self) -> f32 {
        let base = self.patch.envelope.base_decay;

        // Mass: higher = longer decay
        // 0.0 = base, 1.0 = base * 10
        let mass_factor = 10.0_f32.powf(self.mass);

        // Decay/release multiplier from patch (mass mapping)
        let decay_mult = self.patch.envelope.decay_release_mult;

        // State: affects decay curve
        let state_factor = 1.0 + self.state * 0.5;

        (base * mass_factor * decay_mult * state_factor).clamp(0.001, 30.0)
    }

    /// Compute effective sustain level from patch base + macro modulation
    ///
    /// State → sustain level
    pub fn effective_sustain(&self) -> f32 {
        let base = self.patch.envelope.base_sustain;

        // State: 0.0 = low sustain, 1.0 = high sustain
        // Map to 0.0-1.0 range around base
        let state_mod = (self.state - 0.5) * 0.5; // ±0.25

        (base + state_mod).clamp(0.0, 1.0)
    }

    /// Compute effective release time from patch base + macro modulation
    ///
    /// Mass → longer release (heavier elements)
    pub fn effective_release(&self) -> f32 {
        let base = self.patch.envelope.base_release;

        // Mass: higher = longer release
        let mass_factor = 10.0_f32.powf(self.mass * 0.5); // Up to ~3x

        // Decay/release multiplier from patch
        let decay_mult = self.patch.envelope.decay_release_mult;

        (base * mass_factor * decay_mult).clamp(0.001, 30.0)
    }

    /// Get effective formant shift (Hz) from emission color + radiance macro
    pub fn effective_formant_shift(&self) -> f32 {
        let base = self.patch.filter.formant_shift_hz;

        // Radiance modulates formant shift
        let radiance_factor = 1.0 + (self.radiance - 0.5) * 2.0; // 0.0–2.0

        base * radiance_factor
    }

    /// Get effective spectral tilt from emission color + radiance macro
    pub fn effective_spectral_tilt(&self) -> f32 {
        let base = self.patch.filter.spectral_tilt;

        // Radiance modulates spectral tilt
        let radiance_factor = 1.0 + (self.radiance - 0.5) * 2.0; // 0.0–2.0

        (base * radiance_factor).clamp(-1.0, 1.0)
    }

    /// Get granular amount from radioactivity + reactivity macro
    pub fn effective_granular_amount(&self) -> f32 {
        let base = self.patch.fx_chain.granular_amount;

        // Reactivity increases granular probability
        let reactivity_factor = 1.0 + self.reactivity * 2.0; // Up to 3x

        (base * reactivity_factor).clamp(0.0, 1.0)
    }

    /// Get LFO rate from radioactivity + state macro
    pub fn effective_lfo_rate(&self) -> f32 {
        let base = self.patch.fx_chain.lfo_rate_hz;

        // State modulates LFO rate
        let state_factor = 0.5 + self.state * 1.5; // 0.5–2.0x

        (base * state_factor).clamp(0.01, 100.0)
    }

    /// Get pitch instability from radioactivity + mass macro
    pub fn effective_pitch_instability(&self) -> f32 {
        let base = self.patch.fx_chain.pitch_instability_cents;

        // Mass adds weight to instability
        let mass_factor = 1.0 + self.mass * 2.0; // Up to 3x

        (base * mass_factor).clamp(0.0, 100.0)
    }

    /// Get glide/portamento time from magnetism + reactivity macro
    pub fn effective_glide_time(&self) -> f32 {
        let base = self.patch.fx_chain.glide_time_ms;

        // Reactivity speeds up glide
        let reactivity_factor = 1.0 / (1.0 + self.reactivity * 4.0); // Down to 0.2x

        base * reactivity_factor
    }

    /// Get harmonic pull from magnetism + radiance macro
    pub fn effective_harmonic_pull(&self) -> f32 {
        let base = self.patch.fx_chain.harmonic_pull;

        // Radiance enhances harmonic attraction
        let radiance_factor = 1.0 + self.radiance * 2.0; // Up to 3x

        (base * radiance_factor).clamp(0.0, 1.0)
    }

    /// Get sub oscillator gain from mass mapping + mass macro
    pub fn effective_sub_gain(&self) -> f32 {
        let base = self.patch.oscillator.sub_gain;

        // Mass macro directly controls sub gain
        (base * self.mass).clamp(0.0, 0.5)
    }

    /// Get pitch offset in semitones (octave-wrapped)
    pub fn effective_pitch_offset(&self) -> f32 {
        self.patch.oscillator.pitch_offset_semitones
    }

    /// Get harmonic count from valence mapping
    pub fn effective_harmonic_count(&self) -> u8 {
        self.patch.oscillator.harmonic_count
    }

    /// Get layer count from valence mapping
    pub fn effective_layer_count(&self) -> u8 {
        self.patch.oscillator.layer_count
    }
}

// Implement Default for MacroModRanges
impl Default for MacroModRanges {
    fn default() -> Self {
        crate::elements::mapping::default_macro_mod_ranges()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::mapping::{
        default_macro_mod_ranges, ElementPatch, EnvelopePatch, FilterPatch, FxChainPatch,
        MacroKnobs, OscillatorPatch,
    };

    fn create_test_patch() -> ElementPatch {
        ElementPatch {
            oscillator: OscillatorPatch {
                waveform: Waveform::Sine,
                pitch_offset_semitones: 0.0,
                harmonic_count: 2,
                layer_count: 1,
                sub_gain: 0.1,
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
    fn test_element_config_from_patch() {
        let patch = create_test_patch();
        let config = ElementConfig::from_patch(&patch);
        assert_eq!(config.waveform, Waveform::Sine);
        assert_eq!(config.base_cutoff, 8000.0);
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
    fn test_voice_params_from_patch() {
        let patch = create_test_patch();
        let macros = MacroKnobs::new(0.3, 0.7, 0.2, 0.8);
        let params = VoiceParams::from_patch(patch, macros);
        assert_eq!(params.mass, 0.3);
        assert_eq!(params.reactivity, 0.7);
        assert_eq!(params.state, 0.2);
        assert_eq!(params.radiance, 0.8);
    }

    #[test]
    fn test_effective_cutoff_mapping() {
        let patch = create_test_patch();
        let params = VoiceParams::from_patch(patch, MacroKnobs::DEFAULT);

        // At default macros (0.5), cutoff should be in valid range
        let cutoff_neutral = params.effective_cutoff();
        assert!((20.0..=20000.0).contains(&cutoff_neutral));

        // High reactivity = higher cutoff
        let params_high_react =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(0.5, 1.0, 0.5, 0.5));
        let cutoff_high_react = params_high_react.effective_cutoff();

        let params_neutral = VoiceParams::from_patch(create_test_patch(), MacroKnobs::DEFAULT);
        let cutoff_neutral = params_neutral.effective_cutoff();
        assert!(cutoff_high_react > cutoff_neutral);

        // Low reactivity = lower cutoff
        let params_low_react =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(0.5, 0.0, 0.5, 0.5));
        let cutoff_low_react = params_low_react.effective_cutoff();
        assert!(cutoff_low_react < cutoff_neutral);

        // High radiance = higher cutoff
        let params_high_rad =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(0.5, 0.5, 0.5, 1.0));
        let cutoff_high_rad = params_high_rad.effective_cutoff();
        assert!(cutoff_high_rad > cutoff_neutral);

        // High mass = lower cutoff (more low-end)
        let params_high_mass =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(1.0, 0.5, 0.5, 0.5));
        let cutoff_high_mass = params_high_mass.effective_cutoff();
        assert!(cutoff_high_mass < cutoff_neutral);
    }

    #[test]
    fn test_effective_resonance_mapping() {
        let patch = create_test_patch();
        let params = VoiceParams::from_patch(patch, MacroKnobs::DEFAULT);

        let res_neutral = params.effective_resonance();

        // High reactivity = higher resonance
        let mut params =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(0.5, 1.0, 0.5, 0.5));
        let res_high = params.effective_resonance();
        assert!(res_high > res_neutral);

        // High mass = higher resonance
        let mut params =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(1.0, 0.5, 0.5, 0.5));
        let res_mass = params.effective_resonance();
        assert!(res_mass > res_neutral);
    }

    #[test]
    fn test_effective_attack_mapping() {
        let patch = create_test_patch();
        let params = VoiceParams::from_patch(patch, MacroKnobs::DEFAULT);

        let attack_neutral = params.effective_attack();

        // High reactivity = faster attack (shorter)
        let mut params =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(0.5, 1.0, 0.5, 0.5));
        let attack_fast = params.effective_attack();
        assert!(attack_fast < attack_neutral);

        // Low reactivity = slower attack
        let mut params =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(0.5, 0.0, 0.5, 0.5));
        let attack_slow = params.effective_attack();
        assert!(attack_slow > attack_neutral);
    }

    #[test]
    fn test_effective_decay_mapping() {
        let patch = create_test_patch();
        let params = VoiceParams::from_patch(patch, MacroKnobs::DEFAULT);

        let decay_neutral = params.effective_decay();

        // High mass = longer decay
        let mut params =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(1.0, 0.5, 0.5, 0.5));
        let decay_long = params.effective_decay();
        assert!(decay_long > decay_neutral);

        // Low mass = shorter decay
        let mut params =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(0.0, 0.5, 0.5, 0.5));
        let decay_short = params.effective_decay();
        assert!(decay_short < decay_neutral);
    }

    #[test]
    fn test_effective_sustain_mapping() {
        let patch = create_test_patch();
        let params = VoiceParams::from_patch(patch, MacroKnobs::DEFAULT);

        let sustain_neutral = params.effective_sustain();

        // High state = higher sustain
        let mut params =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(0.5, 0.5, 1.0, 0.5));
        let sustain_high = params.effective_sustain();
        assert!(sustain_high > sustain_neutral);

        // Low state = lower sustain
        let mut params =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(0.5, 0.5, 0.0, 0.5));
        let sustain_low = params.effective_sustain();
        assert!(sustain_low < sustain_neutral);
    }

    #[test]
    fn test_effective_release_mapping() {
        let patch = create_test_patch();
        let params = VoiceParams::from_patch(patch, MacroKnobs::DEFAULT);

        let release_neutral = params.effective_release();

        // High mass = longer release
        let mut params =
            VoiceParams::from_patch(create_test_patch(), MacroKnobs::new(1.0, 0.5, 0.5, 0.5));
        let release_long = params.effective_release();
        assert!(release_long > release_neutral);
    }

    #[test]
    fn test_parameter_clamping() {
        let patch = create_test_patch();
        let mut params = VoiceParams::from_patch(patch, MacroKnobs::new(1.0, 1.0, 1.0, 1.0));

        // Test extreme values don't cause NaN/Inf
        let cutoff = params.effective_cutoff();
        assert!(cutoff.is_finite());
        assert!((20.0..=20000.0).contains(&cutoff));

        let res = params.effective_resonance();
        assert!(res.is_finite());
        assert!((0.5..=20.0).contains(&res));

        let attack = params.effective_attack();
        assert!(attack.is_finite());
        assert!((0.0001..=10.0).contains(&attack));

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
    fn test_new_patch_methods() {
        let patch = create_test_patch();
        let params = VoiceParams::from_patch(patch, MacroKnobs::DEFAULT);

        // Test new accessor methods
        assert_eq!(params.effective_harmonic_count(), 2);
        assert_eq!(params.effective_layer_count(), 1);
        assert_eq!(params.effective_pitch_offset(), 0.0);
        assert!(params.effective_sub_gain() >= 0.0);
        assert!(params.effective_formant_shift().is_finite());
        assert!(params.effective_spectral_tilt().is_finite());
        assert!(params.effective_granular_amount().is_finite());
        assert!(params.effective_lfo_rate().is_finite());
        assert!(params.effective_pitch_instability().is_finite());
        assert!(params.effective_glide_time().is_finite());
        assert!(params.effective_harmonic_pull().is_finite());
    }

    #[test]
    fn test_copy_clone() {
        let patch = create_test_patch();
        let params1 = VoiceParams::from_patch(patch, MacroKnobs::DEFAULT);
        let params2 = params1.clone();

        assert_eq!(params1.master_gain, params2.master_gain);
        assert_eq!(
            params1.patch.oscillator.waveform,
            params2.patch.oscillator.waveform
        );
    }
}
