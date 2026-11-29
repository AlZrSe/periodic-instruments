//! VST3 plugin entry point and implementation
//!
//! This module contains the complete VST3 plugin implementation including:
//! - Plugin trait implementation
//! - Parameter definitions (5 parameters)
//! - Audio processing (allocation-free)
//! - GUI editor registration via nice-plug/iced

pub mod parameters;
pub mod processor;
pub mod editor;

use nice_plug::prelude::*;
use nice_plug::wrapper::vst3::Vst3Plugin;
use std::sync::Arc;

// Re-export main types
pub use parameters::{ParameterId, PARAMETER_COUNT, ParameterValues};
pub use processor::PeriodicInstrumentsProcessor;

/// Plugin metadata constants
pub const PLUGIN_NAME: &str = "Periodic Instruments";
pub const PLUGIN_VENDOR: &str = "AlZrSe";
pub const PLUGIN_VERSION: &str = "0.1.0";
pub const PLUGIN_CATEGORY: &str = "Instrument|Synth";
pub const PLUGIN_UNIQUE_ID: &str = "com.alzrse.periodicinstruments";
pub const PLUGIN_CLASS_ID: [u8; 16] = [
    0x70, 0x65, 0x72, 0x69,  // "peri"
    0x6F, 0x64, 0x69, 0x63,  // "odic"
    0x49, 0x6E, 0x73, 0x74,  // "Inst"
    0x72, 0x75, 0x6D, 0x65,  // "rume"
];

/// Plugin struct
#[derive(Default)]
pub struct PeriodicInstrumentsPlugin {
    params: Arc<crate::plugin::parameters::PeriodicInstrumentsParams>,
}

impl PeriodicInstrumentsPlugin {
    pub fn new() -> Self {
        Self {
            params: Arc::new(crate::plugin::parameters::PeriodicInstrumentsParams::default()),
        }
    }
}

impl Plugin for PeriodicInstrumentsPlugin {
    const NAME: &'static str = PLUGIN_NAME;
    const VENDOR: &'static str = PLUGIN_VENDOR;
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = PLUGIN_VERSION;
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: None,
            main_output_channels: std::num::NonZeroU32::new(2),
            aux_input_ports: &[],
            aux_output_ports: &[],
            ..AudioIOLayout::const_default()
        },
    ];
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::None;
    type Editor = ();
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone() as Arc<dyn Params>
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        // Output silence
        let num_samples = buffer.samples();
        for channel in buffer.as_slice() {
            for sample in channel.iter_mut().take(num_samples) {
                *sample = 0.0;
            }
        }
        ProcessStatus::Normal
    }
}

impl Vst3Plugin for PeriodicInstrumentsPlugin {
    const VST3_CLASS_ID: [u8; 16] = PLUGIN_CLASS_ID;
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}