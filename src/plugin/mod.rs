//! VST3 plugin entry point and implementation
//!
//! This module contains the complete VST3 plugin implementation including:
//! - Plugin trait implementation
//! - Parameter definitions (6 parameters)
//! - Audio processing (allocation-free)
//! - GUI editor via nice-plug editor() method

pub mod parameters;
pub mod processor;

// Re-export processor for external use
pub use processor::PeriodicInstrumentsProcessor;

use crate::core::voice_manager::MidiEvent;
use crate::ui::{EditorState, DEFAULT_HEIGHT, DEFAULT_WIDTH};
use nice_plug::context::gui::GuiContext;
use nice_plug::editor::dpi::PhysicalSize;
use nice_plug::editor::{EditorHandle, HostMethods, SpawnedEditor};
use nice_plug::prelude::ParentWindowHandle;
use nice_plug::prelude::*;
use nice_plug::wrapper::vst3::Vst3Plugin;
use std::sync::Arc;
use std::thread::JoinHandle;

/// Plugin metadata constants
pub const PLUGIN_NAME: &str = "Periodic Instruments";
pub const PLUGIN_VENDOR: &str = "AlZrSe";
pub const PLUGIN_VERSION: &str = "0.1.0";
pub const PLUGIN_CATEGORY: &str = "Instrument|Synth";
pub const PLUGIN_UNIQUE_ID: &str = "com.alzrse.periodicinstruments";
/// FUID: "periodicInstrume" (16 bytes = 128-bit class ID)
/// Note: moduleinfo.json uses "periodicInstruments\0" (20 bytes) for display; this is the actual 16-byte FUID
pub const PLUGIN_CLASS_ID: [u8; 16] = [
    0x70, 0x65, 0x72, 0x69, // "peri"
    0x6F, 0x64, 0x69, 0x63, // "odic"
    0x49, 0x6E, 0x73, 0x74, // "Inst"
    0x72, 0x75, 0x6D, 0x65, // "rume"
];

/// Handle to the spawned editor window thread.
pub struct PeriodicInstrumentsEditorHandle {
    _thread: Option<JoinHandle<()>>,
}

#[derive(Debug)]
pub struct EditorWindowError(&'static str);

impl std::fmt::Display for EditorWindowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for EditorWindowError {}

impl EditorHandle for PeriodicInstrumentsEditorHandle {
    type Window = Option<JoinHandle<()>>;
    type Error = EditorWindowError;

    fn run_until_closed(window: Self::Window) -> Result<(), Self::Error> {
        if let Some(thread) = window {
            let _ = thread.join();
        }
        Ok(())
    }

    fn set_parent(
        &self,
        _parent: ParentWindowHandle,
        _window: &Self::Window,
    ) -> Result<(), Self::Error> {
        // Standalone/top-level window for now; embedding not implemented.
        Ok(())
    }

    fn show(&self, _window: &Self::Window) -> Result<(), Self::Error> {
        Ok(())
    }

    fn hide(&self, _window: &Self::Window) -> Result<(), Self::Error> {
        Ok(())
    }

    fn set_size(
        &self,
        _new_size: PhysicalSize<u32>,
        _window: &Self::Window,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn host_main_thread_callback(&self, _window: &Self::Window) {}

    fn param_value_changed(&self, _id: &str, _normalized_value: f32) {}

    fn param_modulation_changed(&self, _id: &str, _modulation_offset: f32) {}
}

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

#[derive(Clone, Copy)]
enum ParentHandleSend {
    Win32(isize),
    Xlib(u64),
    Xcb(u32),
    AppKit(usize),
}

fn to_send_parent(parent: ParentWindowHandle) -> ParentHandleSend {
    match parent {
        ParentWindowHandle::Win32Hwnd(hwnd) => ParentHandleSend::Win32(hwnd.get()),
        ParentWindowHandle::AppKitNsView(ns_view) => ParentHandleSend::AppKit(ns_view.as_ptr() as usize),
        ParentWindowHandle::XlibWindow(window) => ParentHandleSend::Xlib(window as u64),
        ParentWindowHandle::XcbWindow(window) => ParentHandleSend::Xcb(window.get()),
    }
}

fn to_raw_parent(
    parent: ParentHandleSend,
) -> Option<iced::window::raw_window_handle::RawWindowHandle> {
    use iced::window::raw_window_handle as rwh;
    use std::num::{NonZeroIsize, NonZeroU32};
    use std::ptr::NonNull;

    Some(match parent {
        ParentHandleSend::Win32(hwnd) => {
            rwh::RawWindowHandle::Win32(rwh::Win32WindowHandle::new(NonZeroIsize::new(hwnd)?))
        }
        ParentHandleSend::AppKit(ns_view) => {
            let ptr = NonNull::new(ns_view as *mut std::ffi::c_void)?;
            rwh::RawWindowHandle::AppKit(rwh::AppKitWindowHandle::new(ptr))
        }
        ParentHandleSend::Xlib(window) => {
            rwh::RawWindowHandle::Xlib(rwh::XlibWindowHandle::new(window as std::ffi::c_ulong))
        }
        ParentHandleSend::Xcb(window) => {
            rwh::RawWindowHandle::Xcb(rwh::XcbWindowHandle::new(NonZeroU32::new(window)?))
        }
    })
}

impl Editor for PeriodicInstrumentsEditor {
    type Handle = PeriodicInstrumentsEditorHandle;

    fn spawn(
        &self,
        parent: Option<ParentWindowHandle>,
        _wait_for_parent: bool,
        _fallback_scale_factor: Option<f64>,
        _gui_context: GuiContext,
        _host: Option<HostMethods>,
    ) -> Result<SpawnedEditor<Self::Handle>, Box<dyn std::error::Error>> {
        let send_parent = parent.map(to_send_parent);
        let embedded = send_parent.is_some();

        // Spawn the iced UI in its own thread so the host call returns immediately.
        // When a parent HWND is provided (VST3 on Windows), embed the window as a child.
        let thread = std::thread::Builder::new()
            .name("periodic-instruments-ui".to_string())
            .spawn(move || {
                // NOTE: Embedding into the DAW parent HWND via winit/iced can be unreliable
                // (event loop thread constraints, child-window behavior). For now open a
                // visible top-level window so the UI is accessible.
                let _ = send_parent;
                let settings = iced::Settings {
                    window: iced::window::Settings {
                        size: iced::Size::new(DEFAULT_WIDTH as f32, DEFAULT_HEIGHT as f32),
                        position: iced::window::Position::Default,
                        visible: true,
                        resizable: true,
                        decorations: true,
                        transparent: false,
                        exit_on_close_request: true,
                        ..iced::window::Settings::default()
                    },
                    ..iced::Settings::default()
                };

                if let Err(err) = <EditorState as iced::Sandbox>::run(settings) {
                    eprintln!("Periodic Instruments UI failed to start: {err}");
                }
            })
            .map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) })?;

        Ok(SpawnedEditor {
            handle: PeriodicInstrumentsEditorHandle { _thread: None },
            window: Some(thread),
        })
    }

    fn size(&self) -> PhysicalSize<u32> {
        PhysicalSize::new(DEFAULT_WIDTH, DEFAULT_HEIGHT)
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

impl PeriodicInstrumentsPlugin {
    pub fn new() -> Self {
        Self {
            params: Arc::new(crate::plugin::parameters::PeriodicInstrumentsParams::default()),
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
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::None;
    type Editor = PeriodicInstrumentsEditor;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone() as Arc<dyn Params>
    }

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
}

/// Convert nice-plug NoteEvent to internal MidiEvent
fn convert_note_event(event: &nice_plug::prelude::NoteEvent<()>) -> Option<MidiEvent> {
    use crate::core::voice_manager::MidiEvent as OurMidiEvent;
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
        _ => None, // Ignore other event types (poly pressure, channel pressure, pitch bend, etc.)
    }
}

impl Vst3Plugin for PeriodicInstrumentsPlugin {
    const VST3_CLASS_ID: [u8; 16] = PLUGIN_CLASS_ID;
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}
