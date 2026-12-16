//! VST3 plugin entry point and implementation
//!
//! This module contains the complete VST3 plugin implementation including:
//! - Plugin trait implementation
//! - Parameter definitions (6 parameters)
//! - Audio processing (allocation-free)
//! - GUI editor via VSTGUI4 for cross-platform embedded windowing

pub mod ffi;
pub mod parameters;
pub mod processor;

#[cfg(not(feature = "headless"))]
pub mod editor_vstgui;

// Re-export processor for external use
pub use processor::PeriodicInstrumentsProcessor;

use crate::core::voice_manager::MidiEvent;
#[cfg(not(feature = "headless"))]
use crate::plugin::editor_vstgui::VstguiEditor;
#[cfg(not(feature = "headless"))]
use crate::ui::{DEFAULT_HEIGHT, DEFAULT_WIDTH};
use crossbeam_channel::Sender;
#[cfg(not(feature = "headless"))]
use nice_plug::context::gui::GuiContext;
#[cfg(not(feature = "headless"))]
use nice_plug::editor::dpi::PhysicalSize;
use nice_plug::prelude::*;
use nice_plug::wrapper::vst3::Vst3Plugin;
use std::sync::Arc;

/// Plugin metadata constants
pub const PLUGIN_NAME: &str = "Periodic Instruments";
pub const PLUGIN_VENDOR: &str = "AlZrSe";
pub const PLUGIN_VERSION: &str = "0.1.0";
pub const PLUGIN_CATEGORY: &str = "Instrument|Synth";
pub const PLUGIN_UNIQUE_ID: &str = "com.alzrse.periodicinstruments";
/// FUID: "periodicInstrume" (16 bytes = 128-bit class ID)
/// moduleinfo.json uses the same 16-byte FUID: 70657269-6f64-6963-496e-737472756d65
pub const PLUGIN_CLASS_ID: [u8; 16] = [
    0x70, 0x65, 0x72, 0x69, // "peri"
    0x6F, 0x64, 0x69, 0x63, // "odic"
    0x49, 0x6E, 0x73, 0x74, // "Inst"
    0x72, 0x75, 0x6D, 0x65, // "rume"
];

/// Plugin struct
pub struct PeriodicInstrumentsPlugin {
    params: Arc<crate::plugin::parameters::PeriodicInstrumentsParams>,
    param_values: Arc<crate::plugin::parameters::ParameterValues>,
    param_sender: Sender<crate::plugin::processor::ParamEvent>,
    processor: Option<PeriodicInstrumentsProcessor>,
    // Store host params for processor access
    host_params: Option<Arc<crate::plugin::parameters::PeriodicInstrumentsParams>>,
}

impl Default for PeriodicInstrumentsPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl PeriodicInstrumentsPlugin {
    pub fn new() -> Self {
        let params = Arc::new(crate::plugin::parameters::PeriodicInstrumentsParams::default());
        let param_values = crate::plugin::parameters::ParameterValues::new();
        let (param_sender, _param_receiver) = crossbeam_channel::bounded(32);

        Self {
            params,
            param_values,
            param_sender,
            processor: None,
            host_params: None,
        }
    }
}

impl Plugin for PeriodicInstrumentsPlugin {
    const NAME: &'static str = PLUGIN_NAME;
    const VENDOR: &'static str = PLUGIN_VENDOR;
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = PLUGIN_VERSION;
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: std::num::NonZeroU32::new(2),
        aux_input_ports: &[],
        aux_output_ports: &[],
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::None;

    #[cfg(not(feature = "headless"))]
    type Editor = VstguiEditor;
    #[cfg(feature = "headless")]
    type Editor = ();

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone() as Arc<dyn Params>
    }

    #[cfg(not(feature = "headless"))]
    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        Some(VstguiEditor::new(
            self.params.clone(),
            self.param_values.clone(),
            self.param_sender.clone(),
        ))
    }

    #[cfg(feature = "headless")]
    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        None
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

        // Create processor with sample rate, block size, host params, and shared parameter values/sender
        let processor = PeriodicInstrumentsProcessor::new(
            sample_rate,
            max_block_size,
            self.host_params.clone().unwrap(),
            self.param_values.clone(),
            self.param_sender.clone(),
        );

        self.processor = Some(processor);
        true
    }

    fn reset(&mut self) {
        if let Some(processor) = &mut self.processor {
            processor.reset_smoothers();
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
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

            // Collect MIDI events from host using next_event()
            while let Some(event) = context.next_event() {
                if let Some(our_event) = convert_note_event(&event) {
                    let _ = processor.push_midi_event(our_event);
                }
            }

            // Process MIDI events (handles voice allocation, stealing, sustain, etc.)
            processor.process_midi_events();

            // Render active voices to output buffers
            let channels = buffer.as_slice();
            if channels.len() >= 2 {
                let (output_l, rest) = channels.split_first_mut().unwrap();
                let output_r = &mut rest[0];
                processor.render_voices(output_l, output_r);
            }

            // Advance voice manager state (release envelopes, etc.)
            processor.advance_voice_manager();
        } else {
            // No processor - output silence
            let num_samples = buffer.samples();
            for channel in buffer.as_slice() {
                for sample in channel.iter_mut().take(num_samples) {
                    *sample = 0.0;
                }
            }
        }
        ProcessStatus::Normal
    }

    fn deactivate(&mut self) {
        self.processor = None;
    }

    fn filter_state(state: &mut nice_plug::prelude::PluginState) {
        // Handle state migration if needed based on version
        let current_version = env!("CARGO_PKG_VERSION");
        if state.version != current_version {
            tracing::info!(
                "Migrating plugin state from version {} to {}",
                state.version,
                current_version
            );
            state.version = current_version.to_string();
        }
    }
}

/// Convert nice-plug NoteEvent to internal MidiEvent
fn convert_note_event(event: &nice_plug::prelude::NoteEvent<()>) -> Option<MidiEvent> {
    use crate::core::MidiEvent as OurMidiEvent;
    use nice_plug::prelude::NoteEvent as NiceNoteEvent;

    match event {
        NiceNoteEvent::NoteOn {
            channel,
            note,
            velocity,
            ..
        } => {
            if *channel <= 15 && *note <= 127 {
                // Convert velocity from f32 [0, 1] to u8 [0, 127]
                let vel = (velocity * 127.0).clamp(0.0, 127.0) as u8;
                if vel > 0 {
                    Some(OurMidiEvent::note_on(*channel, *note, vel))
                } else {
                    // Velocity 0 is NoteOff
                    Some(OurMidiEvent::note_off(*channel, *note))
                }
            } else {
                None
            }
        }
        NiceNoteEvent::NoteOff { channel, note, .. } => {
            if *channel <= 15 && *note <= 127 {
                Some(OurMidiEvent::note_off(*channel, *note))
            } else {
                None
            }
        }
        NiceNoteEvent::MidiCC {
            channel, cc, value, ..
        } => {
            if *channel <= 15 && *cc <= 127 {
                // Convert value from f32 [0, 1] to u8 [0, 127]
                let val = (value * 127.0).clamp(0.0, 127.0) as u8;
                Some(OurMidiEvent::cc(*channel, *cc, val))
            } else {
                None
            }
        }
        NiceNoteEvent::MidiPitchBend { channel, value, .. } => {
            if *channel <= 15 {
                // Convert pitch bend from f32 [-1, 1] to u16 [0, 16383]
                // value 0.0 = center (8192), -1.0 = 0, 1.0 = 16383
                let pb_value = ((value + 1.0) * 8192.0).clamp(0.0, 16383.0) as u16;
                Some(OurMidiEvent::pitch_bend(*channel, pb_value))
            } else {
                None
            }
        }
        NiceNoteEvent::MidiChannelPressure {
            channel, pressure, ..
        } => {
            if *channel <= 15 {
                // Convert channel pressure from f32 [0, 1] to u8 [0, 127]
                let pressure_val = (pressure * 127.0).clamp(0.0, 127.0) as u8;
                Some(OurMidiEvent::channel_pressure(*channel, pressure_val))
            } else {
                None
            }
        }
        NiceNoteEvent::PolyPressure {
            channel,
            note,
            pressure,
            ..
        } => {
            if *channel <= 15 && *note <= 127 {
                // Convert poly pressure from f32 [0, 1] to u8 [0, 127]
                let pressure_val = (pressure * 127.0).clamp(0.0, 127.0) as u8;
                Some(OurMidiEvent::poly_pressure(*channel, *note, pressure_val))
            } else {
                None
            }
        }
        _ => None,
    }
}

impl Vst3Plugin for PeriodicInstrumentsPlugin {
    const VST3_CLASS_ID: [u8; 16] = PLUGIN_CLASS_ID;
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}
