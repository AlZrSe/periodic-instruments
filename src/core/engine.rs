//! Synthesis Engine Abstraction
//!
//! Defines the EngineKind enum and VoiceEngine trait for pluggable synthesis engines.
//! Each element category maps to an EngineKind; each voice owns a Box<dyn VoiceEngine>.

use crate::core::element_config::VoiceParams;
use crate::core::patch::Patch;

/// Synthesis engine kind — determines timbral family per element category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum EngineKind {
    /// Classic subtractive: Oscillator → Filter → Amp Envelope
    Subtractive = 0,
    /// Frequency Modulation: Carrier + Modulator operators
    FM = 1,
    /// Wavetable synthesis (stub for MVP)
    Wavetable = 2,
    /// Granular synthesis (stub for MVP)
    Granular = 3,
    /// Physical modeling (stub for MVP)
    PhysicalModeling = 4,
}

impl EngineKind {
    /// All engine kinds for iteration
    pub const ALL: [EngineKind; 5] = [
        EngineKind::Subtractive,
        EngineKind::FM,
        EngineKind::Wavetable,
        EngineKind::Granular,
        EngineKind::PhysicalModeling,
    ];

    /// Human-readable name
    pub fn name(&self) -> &'static str {
        match self {
            EngineKind::Subtractive => "Subtractive",
            EngineKind::FM => "FM",
            EngineKind::Wavetable => "Wavetable",
            EngineKind::Granular => "Granular",
            EngineKind::PhysicalModeling => "Physical Modeling",
        }
    }

    /// Convert from u8 representation (for deserialization)
    pub fn from_repr(value: u8) -> Option<Self> {
        match value {
            0 => Some(EngineKind::Subtractive),
            1 => Some(EngineKind::FM),
            2 => Some(EngineKind::Wavetable),
            3 => Some(EngineKind::Granular),
            4 => Some(EngineKind::PhysicalModeling),
            _ => None,
        }
    }
}

/// Trait implemented by all synthesis engines.
/// All methods must be real-time safe (no allocations, no locks).
pub trait VoiceEngine: Send + Sync + std::fmt::Debug {
    /// Render one block of audio for this voice.
    /// `output` is stereo interleaved or separate L/R — implementation handles both.
    /// For stereo, output length = block_size * 2 (L, R, L, R...)
    fn render_block(&mut self, output: &mut [f32], params: &VoiceParams, block_size: usize);

    /// Trigger note on: initialize engine state for new note.
    /// `note` is MIDI note number (0-127), `velocity` is 1-127.
    fn note_on(&mut self, note: u8, velocity: u8, params: &VoiceParams);

    /// Trigger note off: start release phase.
    /// `velocity` is release velocity (0-127, typically 64).
    fn note_off(&mut self, velocity: u8);

    /// Apply patch parameters (from preset/patch system).
    /// Returns error if patch is incompatible with this engine kind.
    fn set_patch(&mut self, patch: &Patch) -> Result<(), PatchError>;

    /// Return this engine's kind.
    fn engine_kind(&self) -> EngineKind;
}

/// Error returned by `set_patch` when patch is incompatible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchError {
    /// Patch engine_kind doesn't match this engine
    EngineKindMismatch,
    /// Patch data corrupted or invalid
    InvalidData,
    /// Engine doesn't support patches yet
    NotSupported,
}

impl core::fmt::Display for PatchError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PatchError::EngineKindMismatch => write!(f, "Patch engine kind mismatch"),
            PatchError::InvalidData => write!(f, "Invalid patch data"),
            PatchError::NotSupported => write!(f, "Patches not supported by this engine"),
        }
    }
}

impl std::error::Error for PatchError {}
