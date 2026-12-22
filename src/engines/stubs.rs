//! Stub Synthesis Engines (MVP Placeholders)
//!
//! These engines return silence but are fully selectable and tested.
//! They implement VoiceEngine trait for architectural completeness.

use crate::core::element_config::VoiceParams;
use crate::core::engine::{EngineKind, PatchError, VoiceEngine};
use crate::core::patch::Patch;

/// Wavetable synthesis engine (stub).
#[derive(Debug)]
pub struct WavetableEngine {
    _sample_rate: f32,
    active: bool,
    // MPE state (stored but not used in stub)
    mpe_bend: f32,
    mpe_pressure: f32,
    mpe_slide: f32,
    mpe_bend_range: f32,
}

impl WavetableEngine {
    pub fn new(sample_rate: f32) -> Self {
        #[cfg(debug_assertions)]
        eprintln!("[stub] WavetableEngine created at {} Hz", sample_rate);
        Self {
            _sample_rate: sample_rate,
            active: false,
            mpe_bend: 0.0,
            mpe_pressure: 0.0,
            mpe_slide: 0.0,
            mpe_bend_range: 2.0,
        }
    }
}

impl VoiceEngine for WavetableEngine {
    fn render_block(&mut self, output: &mut [f32], params: &VoiceParams, _block_size: usize) {
        // Update MPE state (stored but not used in stub)
        self.mpe_bend = params.mpe_bend;
        self.mpe_pressure = params.mpe_pressure;
        self.mpe_slide = params.mpe_slide;
        self.mpe_bend_range = params.mpe_bend_range;

        // Return silence
        output.fill(0.0);
        #[cfg(debug_assertions)]
        if self.active {
            eprintln!("[stub] WavetableEngine.render_block called");
        }
    }

    fn note_on(&mut self, _note: u8, _velocity: u8, params: &VoiceParams) {
        self.active = true;
        // Initialize MPE state
        self.mpe_bend = params.mpe_bend;
        self.mpe_pressure = params.mpe_pressure;
        self.mpe_slide = params.mpe_slide;
        self.mpe_bend_range = params.mpe_bend_range;
        #[cfg(debug_assertions)]
        eprintln!("[stub] WavetableEngine.note_on");
    }

    fn note_off(&mut self, _velocity: u8) {
        self.active = false;
        #[cfg(debug_assertions)]
        eprintln!("[stub] WavetableEngine.note_off");
    }

    fn set_patch(&mut self, _patch: &Patch) -> Result<(), PatchError> {
        Err(PatchError::NotSupported)
    }

    fn engine_kind(&self) -> EngineKind {
        EngineKind::Wavetable
    }
}

/// Granular synthesis engine (stub).
#[derive(Debug)]
pub struct GranularEngine {
    _sample_rate: f32,
    active: bool,
    // MPE state (stored but not used in stub)
    mpe_bend: f32,
    mpe_pressure: f32,
    mpe_slide: f32,
    mpe_bend_range: f32,
}

impl GranularEngine {
    pub fn new(sample_rate: f32) -> Self {
        #[cfg(debug_assertions)]
        eprintln!("[stub] GranularEngine created at {} Hz", sample_rate);
        Self {
            _sample_rate: sample_rate,
            active: false,
            mpe_bend: 0.0,
            mpe_pressure: 0.0,
            mpe_slide: 0.0,
            mpe_bend_range: 2.0,
        }
    }
}

impl VoiceEngine for GranularEngine {
    fn render_block(&mut self, output: &mut [f32], params: &VoiceParams, _block_size: usize) {
        // Update MPE state (stored but not used in stub)
        self.mpe_bend = params.mpe_bend;
        self.mpe_pressure = params.mpe_pressure;
        self.mpe_slide = params.mpe_slide;
        self.mpe_bend_range = params.mpe_bend_range;

        output.fill(0.0);
        #[cfg(debug_assertions)]
        if self.active {
            eprintln!("[stub] GranularEngine.render_block called");
        }
    }

    fn note_on(&mut self, _note: u8, _velocity: u8, params: &VoiceParams) {
        self.active = true;
        // Initialize MPE state
        self.mpe_bend = params.mpe_bend;
        self.mpe_pressure = params.mpe_pressure;
        self.mpe_slide = params.mpe_slide;
        self.mpe_bend_range = params.mpe_bend_range;
        #[cfg(debug_assertions)]
        eprintln!("[stub] GranularEngine.note_on");
    }

    fn note_off(&mut self, _velocity: u8) {
        self.active = false;
        #[cfg(debug_assertions)]
        eprintln!("[stub] GranularEngine.note_off");
    }

    fn set_patch(&mut self, _patch: &Patch) -> Result<(), PatchError> {
        Err(PatchError::NotSupported)
    }

    fn engine_kind(&self) -> EngineKind {
        EngineKind::Granular
    }
}

/// Physical modeling engine (stub).
#[derive(Debug)]
pub struct PhysicalModelingEngine {
    _sample_rate: f32,
    active: bool,
    // MPE state (stored but not used in stub)
    mpe_bend: f32,
    mpe_pressure: f32,
    mpe_slide: f32,
    mpe_bend_range: f32,
}

impl PhysicalModelingEngine {
    pub fn new(sample_rate: f32) -> Self {
        #[cfg(debug_assertions)]
        eprintln!(
            "[stub] PhysicalModelingEngine created at {} Hz",
            sample_rate
        );
        Self {
            _sample_rate: sample_rate,
            active: false,
            mpe_bend: 0.0,
            mpe_pressure: 0.0,
            mpe_slide: 0.0,
            mpe_bend_range: 2.0,
        }
    }
}

impl VoiceEngine for PhysicalModelingEngine {
    fn render_block(&mut self, output: &mut [f32], params: &VoiceParams, _block_size: usize) {
        // Update MPE state (stored but not used in stub)
        self.mpe_bend = params.mpe_bend;
        self.mpe_pressure = params.mpe_pressure;
        self.mpe_slide = params.mpe_slide;
        self.mpe_bend_range = params.mpe_bend_range;

        output.fill(0.0);
        #[cfg(debug_assertions)]
        if self.active {
            eprintln!("[stub] PhysicalModelingEngine.render_block called");
        }
    }

    fn note_on(&mut self, _note: u8, _velocity: u8, params: &VoiceParams) {
        self.active = true;
        // Initialize MPE state
        self.mpe_bend = params.mpe_bend;
        self.mpe_pressure = params.mpe_pressure;
        self.mpe_slide = params.mpe_slide;
        self.mpe_bend_range = params.mpe_bend_range;
        #[cfg(debug_assertions)]
        eprintln!("[stub] PhysicalModelingEngine.note_on");
    }

    fn note_off(&mut self, _velocity: u8) {
        self.active = false;
        #[cfg(debug_assertions)]
        eprintln!("[stub] PhysicalModelingEngine.note_off");
    }

    fn set_patch(&mut self, _patch: &Patch) -> Result<(), PatchError> {
        Err(PatchError::NotSupported)
    }

    fn engine_kind(&self) -> EngineKind {
        EngineKind::PhysicalModeling
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wavetable_stub() {
        let mut engine = WavetableEngine::new(44100.0);
        assert_eq!(engine.engine_kind(), EngineKind::Wavetable);
        assert!(!engine.active);

        let mut output = [0.0f32; 1024];
        engine.render_block(&mut output, &VoiceParams::default(), 512);
        assert!(output.iter().all(|&x| x == 0.0));

        engine.note_on(60, 100, &VoiceParams::default());
        assert!(engine.active);
        engine.note_off(64);
        assert!(!engine.active);
    }

    #[test]
    fn test_granular_stub() {
        let mut engine = GranularEngine::new(44100.0);
        assert_eq!(engine.engine_kind(), EngineKind::Granular);
        assert!(!engine.active);

        let mut output = [0.0f32; 1024];
        engine.render_block(&mut output, &VoiceParams::default(), 512);
        assert!(output.iter().all(|&x| x == 0.0));

        engine.note_on(60, 100, &VoiceParams::default());
        assert!(engine.active);
        engine.note_off(64);
        assert!(!engine.active);
    }

    #[test]
    fn test_physical_modeling_stub() {
        let mut engine = PhysicalModelingEngine::new(44100.0);
        assert_eq!(engine.engine_kind(), EngineKind::PhysicalModeling);
        assert!(!engine.active);

        let mut output = [0.0f32; 1024];
        engine.render_block(&mut output, &VoiceParams::default(), 512);
        assert!(output.iter().all(|&x| x == 0.0));

        engine.note_on(60, 100, &VoiceParams::default());
        assert!(engine.active);
        engine.note_off(64);
        assert!(!engine.active);
    }

    #[test]
    fn test_stubs_set_patch_not_supported() {
        let patch = Patch::default();
        let mut wavetable = WavetableEngine::new(44100.0);
        let mut granular = GranularEngine::new(44100.0);
        let mut physical = PhysicalModelingEngine::new(44100.0);

        assert_eq!(wavetable.set_patch(&patch), Err(PatchError::NotSupported));
        assert_eq!(granular.set_patch(&patch), Err(PatchError::NotSupported));
        assert_eq!(physical.set_patch(&patch), Err(PatchError::NotSupported));
    }
}
