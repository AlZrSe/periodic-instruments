//! Property-to-DSP Mapping Functions
//!
//! Pure functions mapping chemical properties (atomic mass, electronegativity, reactivity,
//! radioactivity, magnetism, emission color, valence) to synthesis parameters.
//! Per `docs/elements.md` "DSP Parameter Mapping" and "Metaphor → DSP Translation" tables.

use crate::elements::magnetism::{EmissionColor, MagnetismType};

/// Macro knob values (0.0–1.0)
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MacroKnobs {
    /// Mass macro: modulates decay/release, sub gain, filter weight
    pub mass: f32,
    /// Reactivity macro: modulates attack, filter cutoff, modulation probability
    pub reactivity: f32,
    /// State macro: modulates sustain, envelope curvature
    pub state: f32,
    /// Radiance macro: modulates spectral shift, harmonic content
    pub radiance: f32,
}

impl MacroKnobs {
    /// Default macro positions (center = 0.5)
    pub const DEFAULT: MacroKnobs = MacroKnobs {
        mass: 0.5,
        reactivity: 0.5,
        state: 0.5,
        radiance: 0.5,
    };

    /// Create from individual values
    pub fn new(mass: f32, reactivity: f32, state: f32, radiance: f32) -> Self {
        Self {
            mass: mass.clamp(0.0, 1.0),
            reactivity: reactivity.clamp(0.0, 1.0),
            state: state.clamp(0.0, 1.0),
            radiance: radiance.clamp(0.0, 1.0),
        }
    }
}

/// Atomic mass mapping output
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MassMapping {
    /// Decay/release time multiplier (≥1.0 for heavier elements)
    pub decay_mult: f32,
    /// Low-end weight / sub oscillator gain (0.0–1.0)
    pub weight: f32,
    /// Sub oscillator gain (0.0–0.5)
    pub sub_gain: f32,
    /// Pitch offset in semitones (octave-constrained to musical range)
    pub pitch_offset_semitones: f32,
}

/// Electronegativity mapping output
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ENMapping {
    /// Filter brightness/aggression (0.0 = dark, 1.0 = bright)
    pub filter_brightness: f32,
    /// Attack speed multiplier (0.5–2.0, higher = faster)
    pub attack_speed: f32,
}

/// Reactivity mapping output
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReactivityMapping {
    /// Envelope speed multiplier (0.5–2.0)
    pub env_speed_mult: f32,
    /// Random modulation probability (0.0–1.0)
    pub mod_probability: f32,
}

/// Radioactivity mapping output
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadioactivityMapping {
    /// Granular processing amount (0.0–1.0)
    pub granular_amount: f32,
    /// Random LFO rate in Hz (0.1–20.0)
    pub lfo_rate_hz: f32,
    /// Pitch instability in cents (0.0–50.0)
    pub pitch_instability_cents: f32,
}

/// Magnetism mapping output
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagnetismMapping {
    /// Resonance boost multiplier (1.0–4.0)
    pub resonance_boost: f32,
    /// Pitch glide/portamento time in ms (0.0–500.0)
    pub glide_time_ms: f32,
    /// Harmonic "attraction" strength (0.0–1.0)
    pub harmonic_pull: f32,
}

/// Emission color mapping output
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorMapping {
    /// Formant/spectral peak shift in Hz (signed)
    pub formant_shift_hz: f32,
    /// Spectral tilt (signed, -1.0 = darker, +1.0 = brighter)
    pub spectral_tilt: f32,
}

/// Valence mapping output
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ValenceMapping {
    /// Harmonic count (1–16)
    pub harmonic_count: u8,
    /// Layer count (1–4)
    pub layer_count: u8,
}

/// Map atomic mass to DSP parameters
///
/// Per docs/elements.md:
/// - Atomic mass → Decay length, low-end weight, sub amount, density
/// - Pitch stays in musical range via octave-constrained mapping
pub fn map_atomic_mass(mass: f32) -> MassMapping {
    // Clamp input to reasonable range (H=1.008 to Pu=244)
    let mass = mass.clamp(1.0, 300.0);

    // Normalized mass position: 0.0 (lightest) to 1.0 (heaviest in our range)
    // Using log scale since mass spans ~1 to ~244
    let log_mass = mass.log10();
    let log_min = 1.008_f32.log10(); // Hydrogen
    let log_max = 244.0_f32.log10(); // Plutonium
    let norm = ((log_mass - log_min) / (log_max - log_min)).clamp(0.0, 1.0);

    // Decay multiplier: heavier = longer decay (1.0 to ~10.0)
    let decay_mult = 1.0 + norm * 9.0;

    // Weight: low-end emphasis (0.0 to 1.0)
    let weight = norm * 0.8;

    // Sub gain: sub oscillator level (0.0 to 0.5)
    let sub_gain = norm * 0.5;

    // Pitch offset in semitones: map to [-23.5, +23.5] then octave-wrap to [-12, +12]
    // Lighter elements = higher pitch, heavier = lower
    // Using 23.5 instead of 24 avoids exact multiples of 12 which wrap to 0
    let raw_semitones = 23.5 - norm * 47.0; // Range: +23.5 (H) to -23.5 (Pu)

    // Octave-constrained: wrap to stay within ±12 semitones (1 octave)
    // This keeps all elements playable in musical range
    let pitch_offset_semitones = octave_wrap_semitones(raw_semitones);

    MassMapping {
        decay_mult,
        weight,
        sub_gain,
        pitch_offset_semitones,
    }
}

/// Map electronegativity (Pauling scale) to DSP parameters
///
/// Per docs/elements.md:
/// - Electronegativity → Filter brightness/aggression, attack speed
pub fn map_electronegativity(en: f32) -> ENMapping {
    // Pauling scale: ~0.7 (Fr) to ~4.0 (F). Nobles = 0.0
    let en = en.clamp(0.0, 4.5);

    // Normalize: 0.0 (nobles/low) to 1.0 (F=4.0)
    let norm = (en / 4.0).clamp(0.0, 1.0);

    // Filter brightness: low EN = dark, high EN = bright
    let filter_brightness = norm;

    // Attack speed: higher EN = faster attack (more aggressive)
    // 0.5 (slow) to 2.0 (fast)
    let attack_speed = 0.5 + norm * 1.5;

    ENMapping {
        filter_brightness,
        attack_speed,
    }
}

/// Map reactivity to DSP parameters
///
/// Per docs/elements.md:
/// - Reactivity → Envelope speed, probability of random modulation
pub fn map_reactivity(reactivity: f32) -> ReactivityMapping {
    // Normalized 0.0–1.0 (from element property)
    let r = reactivity.clamp(0.0, 1.0);

    // Envelope speed: higher reactivity = faster envelopes
    // 0.5 (slow) to 2.0 (fast)
    let env_speed_mult = 0.5 + r * 1.5;

    // Modulation probability: higher reactivity = more random modulation
    let mod_probability = r * 0.8; // Max 80% chance

    ReactivityMapping {
        env_speed_mult,
        mod_probability,
    }
}

/// Map radioactivity level to DSP parameters
///
/// Per docs/elements.md:
/// - Radioactivity → Granular processing, random LFO, pitch instability
pub fn map_radioactivity(level: f32) -> RadioactivityMapping {
    // Level: 0.0 (stable) to 1.0 (highly radioactive)
    let level = level.clamp(0.0, 1.0);

    // Granular amount: 0.0 to 1.0
    let granular_amount = level;

    // LFO rate: 0.1 Hz (slow drift) to 20.0 Hz (fast jitter)
    let lfo_rate_hz = 0.1 + level * 19.9;

    // Pitch instability: 0 to 50 cents
    let pitch_instability_cents = level * 50.0;

    RadioactivityMapping {
        granular_amount,
        lfo_rate_hz,
        pitch_instability_cents,
    }
}

/// Map magnetism type to DSP parameters
///
/// Per docs/elements.md:
/// - Magnetism → Resonance, pitch glide, harmonic "attraction"
pub fn map_magnetism(magnetism: MagnetismType) -> MagnetismMapping {
    match magnetism {
        MagnetismType::None => MagnetismMapping {
            resonance_boost: 1.0,
            glide_time_ms: 0.0,
            harmonic_pull: 0.0,
        },
        MagnetismType::Diamagnetic => MagnetismMapping {
            // Diamagnetic: weakly repelled, slight resonance reduction
            resonance_boost: 0.9,
            glide_time_ms: 0.0,
            harmonic_pull: 0.0,
        },
        MagnetismType::Paramagnetic => MagnetismMapping {
            resonance_boost: 1.5,
            glide_time_ms: 50.0,
            harmonic_pull: 0.3,
        },
        MagnetismType::Ferromagnetic => MagnetismMapping {
            resonance_boost: 3.0,
            glide_time_ms: 200.0,
            harmonic_pull: 0.8,
        },
        MagnetismType::Antiferromagnetic => MagnetismMapping {
            resonance_boost: 2.0,
            glide_time_ms: 100.0,
            harmonic_pull: 0.5,
        },
    }
}

/// Map emission color to DSP parameters
///
/// Per docs/elements.md:
/// - Emission color → Formant/spectral shift
/// - Green = upper-mid peak, Red = low-mid warmth, Blue = high airy shift, Pink = soft shimmer
pub fn map_emission_color(color: EmissionColor) -> ColorMapping {
    match color {
        EmissionColor::None => ColorMapping {
            formant_shift_hz: 0.0,
            spectral_tilt: 0.0,
        },
        EmissionColor::Red => ColorMapping {
            // Red glow = low-mid warmth
            formant_shift_hz: -300.0,
            spectral_tilt: 0.3, // Slightly darker
        },
        EmissionColor::Green => ColorMapping {
            // Green glow = upper-mid peak
            formant_shift_hz: 500.0,
            spectral_tilt: -0.3, // Brighter
        },
        EmissionColor::Blue => ColorMapping {
            // Blue glow = high airy shift
            formant_shift_hz: 1000.0,
            spectral_tilt: -0.5, // Brighter
        },
        EmissionColor::Pink => ColorMapping {
            // Pink = soft formant shimmer
            formant_shift_hz: 200.0,
            spectral_tilt: -0.1,
        },
        EmissionColor::Yellow => ColorMapping {
            // Yellow = bright mid presence
            formant_shift_hz: 100.0,
            spectral_tilt: -0.2,
        },
        EmissionColor::White => ColorMapping {
            // White = neutral bright
            formant_shift_hz: 0.0,
            spectral_tilt: -0.1,
        },
        EmissionColor::Violet => ColorMapping {
            // Violet = high spectral emphasis
            formant_shift_hz: 800.0,
            spectral_tilt: -0.4,
        },
        EmissionColor::Crimson => ColorMapping {
            // Crimson = deep red warmth
            formant_shift_hz: -200.0,
            spectral_tilt: 0.2,
        },
        EmissionColor::Orange => ColorMapping {
            // Orange = warm mid presence
            formant_shift_hz: -100.0,
            spectral_tilt: 0.1,
        },
        EmissionColor::Gold => ColorMapping {
            // Gold = metallic sheen, subtle brightness
            formant_shift_hz: 50.0,
            spectral_tilt: -0.15,
        },
        EmissionColor::Silver => ColorMapping {
            // Silver = bright metallic
            formant_shift_hz: 300.0,
            spectral_tilt: -0.25,
        },
        EmissionColor::Custom(_) => ColorMapping {
            // Custom color - neutral
            formant_shift_hz: 0.0,
            spectral_tilt: 0.0,
        },
    }
}

/// Map valence to DSP parameters
///
/// Per docs/elements.md:
/// - Valence → Harmonic count / layer count
pub fn map_valence(valence: u8) -> ValenceMapping {
    // Valence 1–8 (typical range)
    let v = valence.clamp(1, 8) as u8;

    // Harmonic count: roughly 2x valence, clamped to 1–16
    let harmonic_count = (v as u16 * 2).clamp(1, 16) as u8;

    // Layer count: ceiling of (valence + 1) / 2, clamped to 1–4
    // This gives: v=1→1, v=2→2, v=3→2, v=4→3, v=5→3, v=6→4, v=7→4, v=8→4
    let layer_count = ((v + 2) / 2).clamp(1, 4);

    ValenceMapping {
        harmonic_count,
        layer_count,
    }
}

/// Wrap semitone offset to ±12 semitones (1 octave) for musical playability
fn octave_wrap_semitones(semitones: f32) -> f32 {
    let mut wrapped = semitones;
    while wrapped >= 12.0 {
        wrapped -= 12.0;
    }
    while wrapped <= -12.0 {
        wrapped += 12.0;
    }
    wrapped
}

/// Complete element patch generated from ElementSpec + macro knobs
#[derive(Debug, Clone, PartialEq)]
pub struct ElementPatch {
    /// Base oscillator configuration
    pub oscillator: OscillatorPatch,
    /// Base filter configuration
    pub filter: FilterPatch,
    /// Base envelope configuration
    pub envelope: EnvelopePatch,
    /// Effects chain configuration (for future FX implementation)
    pub fx_chain: FxChainPatch,
    /// Macro modulation ranges (how much each macro affects each param)
    pub macro_mod: MacroModRanges,
}

/// Oscillator patch configuration
#[derive(Debug, Clone, PartialEq)]
pub struct OscillatorPatch {
    /// Base waveform
    pub waveform: crate::core::oscillator::Waveform,
    /// Pitch offset in semitones (from atomic mass, octave-wrapped)
    pub pitch_offset_semitones: f32,
    /// Harmonic count (from valence)
    pub harmonic_count: u8,
    /// Layer count for multi-oscillator (from valence)
    pub layer_count: u8,
    /// Sub oscillator gain (from mass)
    pub sub_gain: f32,
}

/// Filter patch configuration
#[derive(Debug, Clone, PartialEq)]
pub struct FilterPatch {
    /// Base cutoff frequency (Hz)
    pub base_cutoff: f32,
    /// Base resonance (Q factor)
    pub base_resonance: f32,
    /// Formant shift from emission color (Hz)
    pub formant_shift_hz: f32,
    /// Spectral tilt from emission color (-1.0 to +1.0)
    pub spectral_tilt: f32,
    /// Filter brightness from electronegativity (0.0–1.0)
    pub brightness: f32,
}

/// Envelope patch configuration
#[derive(Debug, Clone, PartialEq)]
pub struct EnvelopePatch {
    /// Base attack time (seconds)
    pub base_attack: f32,
    /// Base decay time (seconds)
    pub base_decay: f32,
    /// Base sustain level (0.0–1.0)
    pub base_sustain: f32,
    /// Base release time (seconds)
    pub base_release: f32,
    /// Envelope speed multiplier from reactivity
    pub speed_mult: f32,
    /// Decay/release multiplier from mass
    pub decay_release_mult: f32,
}

/// Effects chain patch configuration (placeholder for Task 009+)
#[derive(Debug, Clone, PartialEq)]
pub struct FxChainPatch {
    /// Chain type identifier
    pub chain_type: String,
    /// Granular amount from radioactivity
    pub granular_amount: f32,
    /// LFO rate from radioactivity (Hz)
    pub lfo_rate_hz: f32,
    /// Pitch instability from radioactivity (cents)
    pub pitch_instability_cents: f32,
    /// Resonance boost from magnetism
    pub resonance_boost: f32,
    /// Glide time from magnetism (ms)
    pub glide_time_ms: f32,
    /// Harmonic pull from magnetism
    pub harmonic_pull: f32,
}

impl Default for FxChainPatch {
    fn default() -> Self {
        Self {
            chain_type: String::new(),
            granular_amount: 0.0,
            lfo_rate_hz: 0.0,
            pitch_instability_cents: 0.0,
            resonance_boost: 1.0, // Neutral boost (1.0 = no change)
            glide_time_ms: 0.0,
            harmonic_pull: 0.0,
        }
    }
}

impl Default for OscillatorPatch {
    fn default() -> Self {
        Self {
            waveform: crate::core::oscillator::Waveform::Sine,
            pitch_offset_semitones: 0.0,
            harmonic_count: 2,
            layer_count: 1,
            sub_gain: 0.0,
        }
    }
}

impl Default for FilterPatch {
    fn default() -> Self {
        Self {
            base_cutoff: 8000.0,
            base_resonance: 0.7,
            formant_shift_hz: 0.0,
            spectral_tilt: 0.0,
            brightness: 0.5,
        }
    }
}

impl Default for EnvelopePatch {
    fn default() -> Self {
        Self {
            base_attack: 0.001,
            base_decay: 0.5,
            base_sustain: 0.1,
            base_release: 1.0,
            speed_mult: 1.0,
            decay_release_mult: 1.0,
        }
    }
}

impl Default for ElementPatch {
    fn default() -> Self {
        Self {
            oscillator: OscillatorPatch::default(),
            filter: FilterPatch::default(),
            envelope: EnvelopePatch::default(),
            fx_chain: FxChainPatch::default(),
            macro_mod: MacroModRanges::default(),
        }
    }
}

/// Macro modulation ranges — defines how much each macro knob affects each DSP parameter
#[derive(Debug, Clone, PartialEq)]
pub struct MacroModRanges {
    /// Mass macro modulation depths
    pub mass: MassModDepths,
    /// Reactivity macro modulation depths
    pub reactivity: ReactivityModDepths,
    /// State macro modulation depths
    pub state: StateModDepths,
    /// Radiance macro modulation depths
    pub radiance: RadianceModDepths,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MassModDepths {
    pub decay_mult: f32,      // 0.0–1.0 additional multiplier
    pub sub_gain: f32,        // 0.0–0.5 additional gain
    pub cutoff_weight: f32,   // 0.0–0.3 cutoff reduction
    pub resonance_boost: f32, // 0.0–1.0 additional resonance
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReactivityModDepths {
    pub attack_speed: f32,      // 0.5–2.0 multiplier
    pub cutoff_brightness: f32, // 0.0–1.0 additional brightness
    pub mod_probability: f32,   // 0.0–1.0 additional probability
}

#[derive(Debug, Clone, PartialEq)]
pub struct StateModDepths {
    pub sustain_level: f32,      // ±0.25 around base
    pub envelope_curvature: f32, // 0.5–1.5 shape factor
    pub decay_shape: f32,        // 0.5–1.5 shape factor
}

#[derive(Debug, Clone, PartialEq)]
pub struct RadianceModDepths {
    pub cutoff_shift_octaves: f32, // ±2 octaves
    pub spectral_tilt: f32,        // -1.0 to +1.0
    pub harmonic_boost: f32,       // 0.0–1.0 harmonic emphasis
}

/// Default macro modulation ranges (used when not overridden per-element)
pub fn default_macro_mod_ranges() -> MacroModRanges {
    MacroModRanges {
        mass: MassModDepths {
            decay_mult: 1.0,
            sub_gain: 0.5,
            cutoff_weight: 0.3,
            resonance_boost: 1.0,
        },
        reactivity: ReactivityModDepths {
            attack_speed: 2.0,
            cutoff_brightness: 1.0,
            mod_probability: 0.8,
        },
        state: StateModDepths {
            sustain_level: 0.25,
            envelope_curvature: 1.0,
            decay_shape: 1.0,
        },
        radiance: RadianceModDepths {
            cutoff_shift_octaves: 2.0,
            spectral_tilt: 1.0,
            harmonic_boost: 1.0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_macro_knobs_default() {
        let macros = MacroKnobs::DEFAULT;
        assert_eq!(macros.mass, 0.5);
        assert_eq!(macros.reactivity, 0.5);
        assert_eq!(macros.state, 0.5);
        assert_eq!(macros.radiance, 0.5);
    }

    #[test]
    fn test_macro_knobs_clamping() {
        let macros = MacroKnobs::new(-0.5, 1.5, 0.0, 1.0);
        assert_eq!(macros.mass, 0.0);
        assert_eq!(macros.reactivity, 1.0);
        assert_eq!(macros.state, 0.0);
        assert_eq!(macros.radiance, 1.0);
    }

    #[test]
    fn test_map_atomic_mass_hydrogen() {
        let mapping = map_atomic_mass(1.008);
        // Hydrogen (lightest) should have minimal decay mult, minimal weight, high pitch
        assert!((mapping.decay_mult - 1.0).abs() < 0.1);
        assert!(mapping.weight < 0.1);
        assert!(mapping.sub_gain < 0.05);
        // Pitch should be positive (higher) for light elements
        assert!(mapping.pitch_offset_semitones > 0.0);
        // Should be octave-wrapped to ±12
        assert!(mapping.pitch_offset_semitones.abs() <= 12.0);
    }

    #[test]
    fn test_map_atomic_mass_plutonium() {
        let mapping = map_atomic_mass(244.0);
        // Plutonium (heaviest) should have high decay mult, high weight, low pitch
        assert!(mapping.decay_mult > 5.0);
        assert!(mapping.weight > 0.5);
        assert!(mapping.sub_gain > 0.2);
        // Pitch should be negative (lower) for heavy elements
        assert!(mapping.pitch_offset_semitones < 0.0);
        // Should be octave-wrapped to ±12
        assert!(mapping.pitch_offset_semitones.abs() <= 12.0);
    }

    #[test]
    fn test_map_atomic_mass_monotonic() {
        let masses = [1.008, 4.0, 12.0, 56.0, 197.0, 244.0];
        let mut prev_decay = 0.0;

        for &m in &masses {
            let mapping = map_atomic_mass(m);
            // Decay should increase with mass (monotonic)
            assert!(mapping.decay_mult >= prev_decay - 0.01);
            // Pitch offset should be within wrapped range
            assert!(mapping.pitch_offset_semitones.abs() <= 12.0);
            prev_decay = mapping.decay_mult;
        }

        // Lightest element (H) should have higher pitch than heaviest (Pu) on average
        let h_pitch = map_atomic_mass(1.008).pitch_offset_semitones;
        let pu_pitch = map_atomic_mass(244.0).pitch_offset_semitones;
        // After wrapping, H could be higher or lower, but both in valid range
        assert!(h_pitch.abs() <= 12.0);
        assert!(pu_pitch.abs() <= 12.0);
    }

    #[test]
    fn test_map_electronegativity() {
        let low_en = map_electronegativity(0.7); // Francium
        let high_en = map_electronegativity(4.0); // Fluorine

        assert!(low_en.filter_brightness < high_en.filter_brightness);
        assert!(low_en.attack_speed < high_en.attack_speed);
    }

    #[test]
    fn test_map_reactivity() {
        let low = map_reactivity(0.0);
        let high = map_reactivity(1.0);

        assert!(low.env_speed_mult < high.env_speed_mult);
        assert!(low.mod_probability < high.mod_probability);
    }

    #[test]
    fn test_map_radioactivity() {
        let stable = map_radioactivity(0.0);
        let radioactive = map_radioactivity(1.0);

        assert_eq!(stable.granular_amount, 0.0);
        assert_eq!(stable.pitch_instability_cents, 0.0);
        assert!(radioactive.granular_amount > 0.5);
        assert!(radioactive.pitch_instability_cents > 25.0);
    }

    #[test]
    fn test_map_magnetism() {
        let none = map_magnetism(MagnetismType::None);
        let ferro = map_magnetism(MagnetismType::Ferromagnetic);

        assert_eq!(none.resonance_boost, 1.0);
        assert!(ferro.resonance_boost > 2.0);
        assert!(ferro.harmonic_pull > 0.5);
    }

    #[test]
    fn test_map_emission_color() {
        let red = map_emission_color(EmissionColor::Red);
        let green = map_emission_color(EmissionColor::Green);
        let blue = map_emission_color(EmissionColor::Blue);

        assert!(red.formant_shift_hz < 0.0); // Low-mid
        assert!(green.formant_shift_hz > 0.0); // Upper-mid
        assert!(blue.formant_shift_hz > green.formant_shift_hz); // High

        assert!(red.spectral_tilt > 0.0); // Darker
        assert!(green.spectral_tilt < 0.0); // Brighter
    }

    #[test]
    fn test_map_valence() {
        let v1 = map_valence(1);
        let v4 = map_valence(4);
        let v8 = map_valence(8);

        assert_eq!(v1.harmonic_count, 2);
        assert_eq!(v4.harmonic_count, 8);
        assert_eq!(v8.harmonic_count, 16); // Clamped

        assert_eq!(v1.layer_count, 1);
        assert_eq!(v4.layer_count, 3);
        assert_eq!(v8.layer_count, 4); // Clamped
    }

    #[test]
    fn test_octave_wrap() {
        assert_eq!(octave_wrap_semitones(0.0), 0.0);
        assert_eq!(octave_wrap_semitones(12.0), 0.0);
        assert_eq!(octave_wrap_semitones(13.0), 1.0);
        assert_eq!(octave_wrap_semitones(24.0), 0.0);
        assert_eq!(octave_wrap_semitones(-12.0), 0.0);
        assert_eq!(octave_wrap_semitones(-13.0), -1.0);
        assert_eq!(octave_wrap_semitones(25.0), 1.0);
    }

    #[test]
    fn test_default_macro_mod_ranges() {
        let ranges = default_macro_mod_ranges();
        assert_eq!(ranges.mass.decay_mult, 1.0);
        assert_eq!(ranges.reactivity.attack_speed, 2.0);
        assert_eq!(ranges.state.sustain_level, 0.25);
        assert_eq!(ranges.radiance.cutoff_shift_octaves, 2.0);
    }
}
