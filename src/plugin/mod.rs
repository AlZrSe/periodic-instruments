//! VST3 plugin entry point and implementation
//!
//! This module contains the complete VST3 plugin implementation including:
//! - Plugin trait implementation
<<<<<<< HEAD
//! - Parameter definitions (6 parameters)
//! - Audio processing (allocation-free)
//! - GUI editor via nice-plug editor() method
=======
//! - Parameter definitions (5 parameters)
//! - Audio processing (allocation-free)
//! - GUI editor registration via nice-plug/iced
>>>>>>> master

pub mod parameters;
pub mod processor;

<<<<<<< HEAD
// Re-export processor for external use
pub use processor::PeriodicInstrumentsProcessor;

use nice_plug::context::gui::GuiContext;
use nice_plug::editor::dpi::PhysicalSize;
use nice_plug::editor::HostMethods;
use nice_plug::editor::SpawnedEditor;
use nice_plug::prelude::ParentWindowHandle;
use nice_plug::prelude::*;
use nice_plug::wrapper::vst3::Vst3Plugin;
use std::sync::Arc;
=======
use nice_plug::prelude::*;
use nice_plug::wrapper::vst3::Vst3Plugin;
use std::sync::Arc;

// Re-export main types
pub use parameters::{ParameterId, PARAMETER_COUNT, ParameterValues};
pub use processor::PeriodicInstrumentsProcessor;
>>>>>>> master

/// Plugin metadata constants
pub const PLUGIN_NAME: &str = "Periodic Instruments";
pub const PLUGIN_VENDOR: &str = "AlZrSe";
pub const PLUGIN_VERSION: &str = "0.1.0";
pub const PLUGIN_CATEGORY: &str = "Instrument|Synth";
pub const PLUGIN_UNIQUE_ID: &str = "com.alzrse.periodicinstruments";
<<<<<<< HEAD
/// FUID: "periodicInstrume" (16 bytes = 128-bit class ID)
/// Note: moduleinfo.json uses "periodicInstruments\0" (20 bytes) for display; this is the actual 16-byte FUID
pub const PLUGIN_CLASS_ID: [u8; 16] = [
    0x70, 0x65, 0x72, 0x69, // "peri"
    0x6F, 0x64, 0x69, 0x63, // "odic"
    0x49, 0x6E, 0x73, 0x74, // "Inst"
    0x72, 0x75, 0x6D, 0x65, // "rume"
];

/// Editor wrapper for nice-plug
pub struct PeriodicInstrumentsEditor {
    #[expect(dead_code)]
    params: Arc<crate::plugin::parameters::PeriodicInstrumentsParams>,
}

impl PeriodicInstrumentsEditor {
    pub fn new(params: Arc<crate::plugin::parameters::PeriodicInstrumentsParams>) -> Self {
        Self { params }
    }
}

impl Editor for PeriodicInstrumentsEditor {
    type Handle = ();

    fn spawn(
        &self,
        _parent: Option<ParentWindowHandle>,
        _wait_for_parent: bool,
        _fallback_scale_factor: Option<f64>,
        _gui_context: GuiContext,
        _host: Option<HostMethods>,
    ) -> Result<SpawnedEditor<Self::Handle>, Box<dyn std::error::Error>> {
        // For now, return a dummy editor handle
        // The actual UI implementation will be in Task 007
        // SpawnedEditor is a struct with public fields
        Ok(SpawnedEditor {
            handle: (),
            window: (), // Window type for () handle is also ()
        })
    }

    fn size(&self) -> PhysicalSize<u32> {
        PhysicalSize::new(1200, 800)
    }
}

/// Plugin struct
#[derive(Default)]
pub struct PeriodicInstrumentsPlugin {
    params: Arc<crate::plugin::parameters::PeriodicInstrumentsParams>,
    processor: Option<PeriodicInstrumentsProcessor>,
    // Store host params for processor access
    host_params: Option<Arc<crate::plugin::parameters::PeriodicInstrumentsParams>>,
}

=======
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

>>>>>>> master
impl PeriodicInstrumentsPlugin {
    pub fn new() -> Self {
        Self {
            params: Arc::new(crate::plugin::parameters::PeriodicInstrumentsParams::default()),
<<<<<<< HEAD
            processor: None,
            host_params: None,
=======
>>>>>>> master
        }
    }
}

impl Plugin for PeriodicInstrumentsPlugin {
    const NAME: &'static str = PLUGIN_NAME;
    const VENDOR: &'static str = PLUGIN_VENDOR;
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = PLUGIN_VERSION;
<<<<<<< HEAD
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: std::num::NonZeroU32::new(2),
        aux_input_ports: &[],
        aux_output_ports: &[],
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::None;
    type Editor = PeriodicInstrumentsEditor;
=======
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
>>>>>>> master
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone() as Arc<dyn Params>
    }

<<<<<<< HEAD
    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        Some(PeriodicInstrumentsEditor::new(self.params.clone()))
    }

    fn activate(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl ActivateContext<Self>,
    ) -> bool {
        let sample_rate = buffer_config.sample_rate;
        let max_block_size = buffer_config.max_buffer_size;

        // Store host params for processor access
        self.host_params = Some(self.params.clone());

        // Create processor with sample rate, block size, and host params
        let processor = PeriodicInstrumentsProcessor::new(
            sample_rate,
            max_block_size,
            self.host_params.clone().unwrap(),
        );

        // The parameter sender is already part of the processor
        // No global sender needed

        self.processor = Some(processor);
        true
    }

    fn reset(&mut self) {
        if let Some(processor) = &mut self.processor {
            processor.reset_smoothers();
        }
    }

=======
>>>>>>> master
    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
<<<<<<< HEAD
        // Synchronize host parameters and drain parameter change events at start of process block
        if let Some(processor) = &mut self.processor {
            // Sync host-facing params to atomic storage and queue
            processor.sync_host_params();

            // Drain parameter change queue (events sent by sync_host_params)
            processor.drain_param_events();

            // Update smoother targets from atomic parameter values
            processor.update_smoother_targets();

            // Update element if changed
            processor.update_element_if_changed();
        }

        // Output silence (stub - DSP engine comes in Task 004)
=======
        // Output silence
>>>>>>> master
        let num_samples = buffer.samples();
        for channel in buffer.as_slice() {
            for sample in channel.iter_mut().take(num_samples) {
                *sample = 0.0;
            }
        }
        ProcessStatus::Normal
    }
<<<<<<< HEAD

    fn deactivate(&mut self) {
        self.processor = None;
    }
=======
>>>>>>> master
}

impl Vst3Plugin for PeriodicInstrumentsPlugin {
    const VST3_CLASS_ID: [u8; 16] = PLUGIN_CLASS_ID;
<<<<<<< HEAD
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}
=======
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}
>>>>>>> master
