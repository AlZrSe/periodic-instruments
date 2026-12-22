//! Patch/Preset Data Structures
//!
//! Complete preset structure for runtime element switching and patch loading.
//! Supports both JSON (for file storage) and VST3 IBStream (for DAW integration).

use crate::core::engine::EngineKind;
use crate::elements::mapping::{
    ElementPatch, EnvelopePatch, FilterPatch, FxChainPatch, MacroKnobs, MacroModRanges,
    MassModDepths, OscillatorPatch, RadianceModDepths, ReactivityModDepths, StateModDepths,
};
use crate::plugin::parameters::MidiCCBinding;
use serde::{Deserialize, Serialize};

/// Patch data for subtractive engine.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SubtractivePatch {
    /// Oscillator waveform override (None = use element default)
    pub waveform: Option<u8>,
    /// Filter type override
    pub filter_type: Option<u8>,
    /// Additional engine-specific parameters (extensible)
    #[serde(default)]
    pub extra: std::collections::HashMap<String, f32>,
}

/// Patch data for FM engine.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FMPatch {
    /// Fixed ratio override (None = use Radiance macro)
    pub ratio: Option<f32>,
    /// Fixed modulation index override (None = use Reactivity macro)
    pub mod_index: Option<f32>,
    /// Operator waveform overrides (both sine for classic FM)
    pub carrier_waveform: Option<u8>,
    pub modulator_waveform: Option<u8>,
    #[serde(default)]
    pub extra: std::collections::HashMap<String, f32>,
}

/// Patch data for Granular engine.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GranularPatch {
    /// Grain size in ms
    pub grain_size_ms: Option<f32>,
    /// Grain density (grains per second)
    pub density: Option<f32>,
    /// Pitch jitter range in cents
    pub pitch_jitter_cents: Option<f32>,
    #[serde(default)]
    pub extra: std::collections::HashMap<String, f32>,
}

/// Patch data for Wavetable engine.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WavetablePatch {
    /// Wavetable index
    pub wavetable_index: Option<u32>,
    /// Wavetable position (0.0-1.0)
    pub position: Option<f32>,
    #[serde(default)]
    pub extra: std::collections::HashMap<String, f32>,
}

/// Patch data for Physical Modeling engine.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PhysicalModelingPatch {
    /// Model type
    pub model_type: Option<u8>,
    /// Excitation parameters
    pub excitation: Option<f32>,
    #[serde(default)]
    pub extra: std::collections::HashMap<String, f32>,
}

/// Serializable version of OscillatorPatch
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SerializableOscillatorPatch {
    pub waveform: u8,
    pub pitch_offset_semitones: f32,
    pub harmonic_count: u8,
    pub layer_count: u8,
    pub sub_gain: f32,
}

/// Serializable version of FilterPatch
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SerializableFilterPatch {
    pub base_cutoff: f32,
    pub base_resonance: f32,
    pub formant_shift_hz: f32,
    pub spectral_tilt: f32,
    pub brightness: f32,
}

/// Serializable version of EnvelopePatch
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SerializableEnvelopePatch {
    pub base_attack: f32,
    pub base_decay: f32,
    pub base_sustain: f32,
    pub base_release: f32,
    pub speed_mult: f32,
    pub decay_release_mult: f32,
}

/// Serializable version of FxChainPatch
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SerializableFxChainPatch {
    pub chain_type: String,
    pub granular_amount: f32,
    pub lfo_rate_hz: f32,
    pub pitch_instability_cents: f32,
    pub resonance_boost: f32,
    pub glide_time_ms: f32,
    pub harmonic_pull: f32,
}

/// Serializable version of MacroModRanges
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SerializableMacroModRanges {
    pub mass: SerializableMassModDepths,
    pub reactivity: SerializableReactivityModDepths,
    pub state: SerializableStateModDepths,
    pub radiance: SerializableRadianceModDepths,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SerializableMassModDepths {
    pub decay_mult: f32,
    pub sub_gain: f32,
    pub cutoff_weight: f32,
    pub resonance_boost: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SerializableReactivityModDepths {
    pub attack_speed: f32,
    pub cutoff_brightness: f32,
    pub mod_probability: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SerializableStateModDepths {
    pub sustain_level: f32,
    pub envelope_curvature: f32,
    pub decay_shape: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SerializableRadianceModDepths {
    pub cutoff_shift_octaves: f32,
    pub spectral_tilt: f32,
    pub harmonic_boost: f32,
}

/// Serializable version of ElementPatch for preset storage
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SerializableElementPatch {
    pub oscillator: SerializableOscillatorPatch,
    pub filter: SerializableFilterPatch,
    pub envelope: SerializableEnvelopePatch,
    pub fx_chain: SerializableFxChainPatch,
    pub macro_mod: SerializableMacroModRanges,
}

/// Complete preset structure for runtime element switching and patch loading.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Patch {
    /// Plugin version that created this preset (for migration)
    #[serde(default = "default_preset_version")]
    pub preset_version: u32,
    /// Element atomic number (1-94)
    pub element_atomic_number: u8,
    /// Hydrogen dual mode (alkali=true / halogen=false) - only for Z=1
    #[serde(default)]
    pub hydrogen_dual_mode: bool,
    /// Macro knob values
    #[serde(default = "default_macro_knobs")]
    pub macro_knobs: SerializableMacroKnobs,
    /// Engine kind this patch is for (overrides category-derived kind)
    pub engine_kind: Option<u8>, // EngineKind as u8 for serialization
    /// Full element patch data (base DSP parameters from element properties)
    #[serde(default)]
    pub element_patch: Option<SerializableElementPatch>,
    /// Subtractive engine parameters (override/augment element_patch)
    pub subtractive: Option<SubtractivePatch>,
    /// FM engine parameters
    pub fm: Option<FMPatch>,
    /// Granular engine parameters
    pub granular: Option<GranularPatch>,
    /// Wavetable engine parameters
    pub wavetable: Option<WavetablePatch>,
    /// Physical Modeling engine parameters
    pub physical_modeling: Option<PhysicalModelingPatch>,
    /// MIDI Learn CC bindings
    #[serde(default)]
    pub midi_learn_bindings: Vec<MidiCCBinding>,
    /// Global patch metadata
    pub name: String,
    pub author: String,
    pub version: u32,
}

fn default_preset_version() -> u32 {
    1
}

fn default_macro_knobs() -> SerializableMacroKnobs {
    SerializableMacroKnobs::DEFAULT
}

/// Serializable macro knobs
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SerializableMacroKnobs {
    pub mass: f32,
    pub reactivity: f32,
    pub state: f32,
    pub radiance: f32,
}

impl Default for SerializableMacroKnobs {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl SerializableMacroKnobs {
    pub const DEFAULT: SerializableMacroKnobs = SerializableMacroKnobs {
        mass: 0.5,
        reactivity: 0.5,
        state: 0.5,
        radiance: 0.5,
    };

    pub fn from_macro_knobs(macros: &MacroKnobs) -> Self {
        Self {
            mass: macros.mass,
            reactivity: macros.reactivity,
            state: macros.state,
            radiance: macros.radiance,
        }
    }

    pub fn to_macro_knobs(&self) -> MacroKnobs {
        MacroKnobs::new(self.mass, self.reactivity, self.state, self.radiance)
    }
}

impl From<&MacroKnobs> for SerializableMacroKnobs {
    fn from(macros: &MacroKnobs) -> Self {
        Self::from_macro_knobs(macros)
    }
}

impl From<SerializableMacroKnobs> for MacroKnobs {
    fn from(s: SerializableMacroKnobs) -> Self {
        s.to_macro_knobs()
    }
}

impl Patch {
    /// Create empty patch for given element and engine kind.
    pub fn new(element_atomic_number: u8, engine_kind: EngineKind) -> Self {
        Self {
            preset_version: 1,
            element_atomic_number,
            hydrogen_dual_mode: element_atomic_number == 1,
            macro_knobs: SerializableMacroKnobs::DEFAULT,
            engine_kind: Some(engine_kind as u8),
            element_patch: None,
            name: "New Patch".to_string(),
            author: "".to_string(),
            version: 1,
            ..Default::default()
        }
    }

    /// Create patch from current plugin state (element, macros, element_patch, midi learn bindings)
    pub fn from_state(
        element_atomic_number: u8,
        hydrogen_dual_mode: bool,
        macro_knobs: &MacroKnobs,
        engine_kind: EngineKind,
        element_patch: &ElementPatch,
        midi_learn_bindings: Vec<MidiCCBinding>,
    ) -> Self {
        Self {
            preset_version: 1,
            element_atomic_number,
            hydrogen_dual_mode,
            macro_knobs: SerializableMacroKnobs::from_macro_knobs(macro_knobs),
            engine_kind: Some(engine_kind as u8),
            element_patch: Some(element_patch.into()),
            midi_learn_bindings,
            name: "Current State".to_string(),
            author: "".to_string(),
            version: 1,
            ..Default::default()
        }
    }

    /// Check if patch is compatible with engine kind.
    pub fn compatible_with(&self, kind: EngineKind) -> bool {
        self.engine_kind.is_none_or(|k| k == kind as u8)
    }

    /// Get engine kind from patch, or None if not specified
    pub fn get_engine_kind(&self) -> Option<EngineKind> {
        self.engine_kind.and_then(EngineKind::from_repr)
    }

    /// Serialize to JSON string
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Deserialize from JSON string
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Serialize to VST3 IBStream format (binary)
    /// Returns bytes that can be written to IBStream
    pub fn to_vst3_bytes(&self) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        // Use bincode for compact binary serialization
        Ok(bincode::serialize(self)?)
    }

    /// Deserialize from VST3 IBStream format (binary)
    pub fn from_vst3_bytes(bytes: &[u8]) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(bincode::deserialize(bytes)?)
    }
}

// Conversion implementations for ElementPatch -> SerializableElementPatch

impl From<&ElementPatch> for SerializableElementPatch {
    fn from(patch: &ElementPatch) -> Self {
        Self {
            oscillator: (&patch.oscillator).into(),
            filter: (&patch.filter).into(),
            envelope: (&patch.envelope).into(),
            fx_chain: (&patch.fx_chain).into(),
            macro_mod: (&patch.macro_mod).into(),
        }
    }
}

impl From<&OscillatorPatch> for SerializableOscillatorPatch {
    fn from(patch: &OscillatorPatch) -> Self {
        Self {
            waveform: patch.waveform as u8,
            pitch_offset_semitones: patch.pitch_offset_semitones,
            harmonic_count: patch.harmonic_count,
            layer_count: patch.layer_count,
            sub_gain: patch.sub_gain,
        }
    }
}

impl From<&FilterPatch> for SerializableFilterPatch {
    fn from(patch: &FilterPatch) -> Self {
        Self {
            base_cutoff: patch.base_cutoff,
            base_resonance: patch.base_resonance,
            formant_shift_hz: patch.formant_shift_hz,
            spectral_tilt: patch.spectral_tilt,
            brightness: patch.brightness,
        }
    }
}

impl From<&EnvelopePatch> for SerializableEnvelopePatch {
    fn from(patch: &EnvelopePatch) -> Self {
        Self {
            base_attack: patch.base_attack,
            base_decay: patch.base_decay,
            base_sustain: patch.base_sustain,
            base_release: patch.base_release,
            speed_mult: patch.speed_mult,
            decay_release_mult: patch.decay_release_mult,
        }
    }
}

impl From<&FxChainPatch> for SerializableFxChainPatch {
    fn from(patch: &FxChainPatch) -> Self {
        Self {
            chain_type: patch.chain_type.clone(),
            granular_amount: patch.granular_amount,
            lfo_rate_hz: patch.lfo_rate_hz,
            pitch_instability_cents: patch.pitch_instability_cents,
            resonance_boost: patch.resonance_boost,
            glide_time_ms: patch.glide_time_ms,
            harmonic_pull: patch.harmonic_pull,
        }
    }
}

impl From<&MacroModRanges> for SerializableMacroModRanges {
    fn from(ranges: &MacroModRanges) -> Self {
        Self {
            mass: (&ranges.mass).into(),
            reactivity: (&ranges.reactivity).into(),
            state: (&ranges.state).into(),
            radiance: (&ranges.radiance).into(),
        }
    }
}

impl From<&MassModDepths> for SerializableMassModDepths {
    fn from(d: &MassModDepths) -> Self {
        Self {
            decay_mult: d.decay_mult,
            sub_gain: d.sub_gain,
            cutoff_weight: d.cutoff_weight,
            resonance_boost: d.resonance_boost,
        }
    }
}

impl From<&ReactivityModDepths> for SerializableReactivityModDepths {
    fn from(d: &ReactivityModDepths) -> Self {
        Self {
            attack_speed: d.attack_speed,
            cutoff_brightness: d.cutoff_brightness,
            mod_probability: d.mod_probability,
        }
    }
}

impl From<&StateModDepths> for SerializableStateModDepths {
    fn from(d: &StateModDepths) -> Self {
        Self {
            sustain_level: d.sustain_level,
            envelope_curvature: d.envelope_curvature,
            decay_shape: d.decay_shape,
        }
    }
}

impl From<&RadianceModDepths> for SerializableRadianceModDepths {
    fn from(d: &RadianceModDepths) -> Self {
        Self {
            cutoff_shift_octaves: d.cutoff_shift_octaves,
            spectral_tilt: d.spectral_tilt,
            harmonic_boost: d.harmonic_boost,
        }
    }
}

// Reverse conversions: SerializableElementPatch -> ElementPatch

impl From<SerializableElementPatch> for ElementPatch {
    fn from(s: SerializableElementPatch) -> Self {
        Self {
            oscillator: s.oscillator.into(),
            filter: s.filter.into(),
            envelope: s.envelope.into(),
            fx_chain: s.fx_chain.into(),
            macro_mod: s.macro_mod.into(),
        }
    }
}

impl From<SerializableOscillatorPatch> for OscillatorPatch {
    fn from(s: SerializableOscillatorPatch) -> Self {
        Self {
            waveform: crate::core::oscillator::Waveform::from_repr(s.waveform)
                .unwrap_or(crate::core::oscillator::Waveform::Sine),
            pitch_offset_semitones: s.pitch_offset_semitones,
            harmonic_count: s.harmonic_count,
            layer_count: s.layer_count,
            sub_gain: s.sub_gain,
        }
    }
}

impl From<SerializableFilterPatch> for FilterPatch {
    fn from(s: SerializableFilterPatch) -> Self {
        Self {
            base_cutoff: s.base_cutoff,
            base_resonance: s.base_resonance,
            formant_shift_hz: s.formant_shift_hz,
            spectral_tilt: s.spectral_tilt,
            brightness: s.brightness,
        }
    }
}

impl From<SerializableEnvelopePatch> for EnvelopePatch {
    fn from(s: SerializableEnvelopePatch) -> Self {
        Self {
            base_attack: s.base_attack,
            base_decay: s.base_decay,
            base_sustain: s.base_sustain,
            base_release: s.base_release,
            speed_mult: s.speed_mult,
            decay_release_mult: s.decay_release_mult,
        }
    }
}

impl From<SerializableFxChainPatch> for FxChainPatch {
    fn from(s: SerializableFxChainPatch) -> Self {
        Self {
            chain_type: s.chain_type,
            granular_amount: s.granular_amount,
            lfo_rate_hz: s.lfo_rate_hz,
            pitch_instability_cents: s.pitch_instability_cents,
            resonance_boost: s.resonance_boost,
            glide_time_ms: s.glide_time_ms,
            harmonic_pull: s.harmonic_pull,
        }
    }
}

impl From<SerializableMacroModRanges> for MacroModRanges {
    fn from(s: SerializableMacroModRanges) -> Self {
        Self {
            mass: s.mass.into(),
            reactivity: s.reactivity.into(),
            state: s.state.into(),
            radiance: s.radiance.into(),
        }
    }
}

impl From<SerializableMassModDepths> for MassModDepths {
    fn from(s: SerializableMassModDepths) -> Self {
        Self {
            decay_mult: s.decay_mult,
            sub_gain: s.sub_gain,
            cutoff_weight: s.cutoff_weight,
            resonance_boost: s.resonance_boost,
        }
    }
}

impl From<SerializableReactivityModDepths> for ReactivityModDepths {
    fn from(s: SerializableReactivityModDepths) -> Self {
        Self {
            attack_speed: s.attack_speed,
            cutoff_brightness: s.cutoff_brightness,
            mod_probability: s.mod_probability,
        }
    }
}

impl From<SerializableStateModDepths> for StateModDepths {
    fn from(s: SerializableStateModDepths) -> Self {
        Self {
            sustain_level: s.sustain_level,
            envelope_curvature: s.envelope_curvature,
            decay_shape: s.decay_shape,
        }
    }
}

impl From<SerializableRadianceModDepths> for RadianceModDepths {
    fn from(s: SerializableRadianceModDepths) -> Self {
        Self {
            cutoff_shift_octaves: s.cutoff_shift_octaves,
            spectral_tilt: s.spectral_tilt,
            harmonic_boost: s.harmonic_boost,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::engine::EngineKind;
    use crate::elements::mapping::{ElementPatch, MacroKnobs};

    #[test]
    fn test_patch_creation() {
        let patch = Patch::new(1, EngineKind::Subtractive);
        assert_eq!(patch.element_atomic_number, 1);
        assert_eq!(patch.get_engine_kind(), Some(EngineKind::Subtractive));
        assert!(patch.compatible_with(EngineKind::Subtractive));
        assert!(!patch.compatible_with(EngineKind::FM));
    }

    #[test]
    fn test_patch_from_state() {
        let macro_knobs = MacroKnobs::new(0.3, 0.7, 0.2, 0.8);
        let element_patch = ElementPatch::default(); // Uses Default impl
        let patch = Patch::from_state(
            79,
            false,
            &macro_knobs,
            EngineKind::Subtractive,
            &element_patch,
            Vec::new(),
        );

        assert_eq!(patch.element_atomic_number, 79);
        assert_eq!(patch.macro_knobs.mass, 0.3);
        assert_eq!(patch.macro_knobs.reactivity, 0.7);
        assert_eq!(patch.macro_knobs.state, 0.2);
        assert_eq!(patch.macro_knobs.radiance, 0.8);
        assert!(patch.element_patch.is_some());
        assert!(patch.midi_learn_bindings.is_empty());
    }

    #[test]
    fn test_patch_json_roundtrip() {
        let macro_knobs = MacroKnobs::new(0.3, 0.7, 0.2, 0.8);
        let element_patch = ElementPatch::default();
        let patch = Patch::from_state(
            26,
            false,
            &macro_knobs,
            EngineKind::Subtractive,
            &element_patch,
            Vec::new(),
        );

        let json = patch.to_json().unwrap();
        let restored = Patch::from_json(&json).unwrap();

        assert_eq!(patch.element_atomic_number, restored.element_atomic_number);
        assert_eq!(patch.macro_knobs, restored.macro_knobs);
        assert_eq!(patch.engine_kind, restored.engine_kind);
        assert_eq!(patch.name, restored.name);
        assert_eq!(patch.midi_learn_bindings, restored.midi_learn_bindings);
    }

    #[test]
    fn test_patch_vst3_bytes_roundtrip() {
        let macro_knobs = MacroKnobs::new(0.3, 0.7, 0.2, 0.8);
        let element_patch = ElementPatch::default();
        let patch = Patch::from_state(
            6,
            false,
            &macro_knobs,
            EngineKind::Subtractive,
            &element_patch,
            Vec::new(),
        );

        let bytes = patch.to_vst3_bytes().unwrap();
        let restored = Patch::from_vst3_bytes(&bytes).unwrap();

        assert_eq!(patch.element_atomic_number, restored.element_atomic_number);
        assert_eq!(patch.macro_knobs, restored.macro_knobs);
        assert_eq!(patch.engine_kind, restored.engine_kind);
        assert_eq!(patch.midi_learn_bindings, restored.midi_learn_bindings);
    }

    #[test]
    fn test_subtractive_patch() {
        let sub = SubtractivePatch {
            waveform: Some(1),
            filter_type: Some(0),
            ..Default::default()
        };

        let patch = Patch {
            engine_kind: Some(EngineKind::Subtractive as u8),
            subtractive: Some(sub),
            ..Default::default()
        };

        assert!(patch.subtractive.is_some());
        assert_eq!(patch.subtractive.unwrap().waveform, Some(1));
    }

    #[test]
    fn test_fm_patch() {
        let fm = FMPatch {
            ratio: Some(2.0),
            mod_index: Some(5.0),
            ..Default::default()
        };

        let patch = Patch {
            engine_kind: Some(EngineKind::FM as u8),
            fm: Some(fm),
            ..Default::default()
        };

        assert!(patch.fm.is_some());
        assert_eq!(patch.fm.unwrap().ratio, Some(2.0));
    }

    #[test]
    fn test_granular_patch() {
        let gran = GranularPatch {
            grain_size_ms: Some(50.0),
            density: Some(100.0),
            ..Default::default()
        };

        let patch = Patch {
            engine_kind: Some(EngineKind::Granular as u8),
            granular: Some(gran),
            ..Default::default()
        };

        assert!(patch.granular.is_some());
        assert_eq!(patch.granular.unwrap().grain_size_ms, Some(50.0));
    }

    #[test]
    fn test_serializable_macro_knobs_conversion() {
        let macros = MacroKnobs::new(0.25, 0.75, 0.1, 0.9);
        let serializable: SerializableMacroKnobs = (&macros).into();
        let restored: MacroKnobs = serializable.into();

        assert_eq!(macros.mass, restored.mass);
        assert_eq!(macros.reactivity, restored.reactivity);
        assert_eq!(macros.state, restored.state);
        assert_eq!(macros.radiance, restored.radiance);
    }

    #[test]
    fn test_default_macro_knobs() {
        let macros = SerializableMacroKnobs::DEFAULT;
        assert_eq!(macros.mass, 0.5);
        assert_eq!(macros.reactivity, 0.5);
        assert_eq!(macros.state, 0.5);
        assert_eq!(macros.radiance, 0.5);
    }
}
