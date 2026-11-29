//! VST3 plugin entry point and implementation
//!
//! This module contains the complete VST3 plugin implementation including:
//! - Plugin trait implementation
//! - Parameter definitions (5 parameters)
//! - Audio processing (allocation-free)
//! - GUI editor registration via nice-plug/iced

pub mod parameters;
pub mod processor;

use nice_plug::prelude::*;
use nice_plug::wrapper::vst3::Vst3Plugin;
use std::sync::Arc;

/// Crash injection state (only compiled with `crash-injection` feature)
#[cfg(feature = "crash-injection")]
use std::sync::atomic::AtomicU32;

// Re-export main types
pub use parameters::{ParameterId, ParameterValues, PARAMETER_COUNT};
pub use processor::PeriodicInstrumentsProcessor;

/// Crash injection state (only compiled with `crash-injection` feature)
#[cfg(feature = "crash-injection")]
#[derive(Default)]
struct CrashInjectionState {
    /// Process call counter (for abort on 3rd call)
    process_count: AtomicU32,
}

#[cfg(not(feature = "crash-injection"))]
#[derive(Default)]
struct CrashInjectionState;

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

/// Plugin struct
#[derive(Default)]
pub struct PeriodicInstrumentsPlugin {
    params: Arc<crate::plugin::parameters::PeriodicInstrumentsParams>,
    /// Crash injection state for headless testing
    #[allow(dead_code)]
    crash_state: CrashInjectionState,
}

impl PeriodicInstrumentsPlugin {
    pub fn new() -> Self {
        Self {
            params: Arc::new(crate::plugin::parameters::PeriodicInstrumentsParams::default()),
            crash_state: Default::default(),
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
        // Crash injection handling (only compiled with crash-injection feature)
        #[cfg(feature = "crash-injection")]
        {
            use std::sync::atomic::Ordering;

            // Increment process counter and check for abort on 3rd call
            let count = self
                .crash_state
                .process_count
                .fetch_add(1, Ordering::Relaxed)
                + 1;
            if count == 3 {
                // Abort on 3rd process() call (TS-H13.1)
                std::process::abort();
            }

            // Read element selector value directly from parameter
            // The element_selector is an IntParam with range 1-94
            // We'll check its raw value to determine crash injection mode
            let element_val = self.params.element_selector.value();

            // Check for hang injection (Element Selector = 95)
            if element_val == 95 {
                // Infinite loop to simulate hang (TS-H13.3)
                loop {
                    std::hint::spin_loop();
                }
            }

            // Check for panic injection (Element Selector = 0)
            // Panic triggers when a macro parameter (1-4) is changed while panic mode is active
            // We'll check if any macro parameter value changed from default
            let panic_mode = element_val == 0;

            // Simple panic injection: if panic mode is active and any macro param != default (0.5), panic
            // This is a simplified approach since we can't easily hook parameter changes
            if panic_mode {
                let mass = self.params.mass.value();
                let reactivity = self.params.reactivity.value();
                let state = self.params.state.value();
                let radiance = self.params.radiance.value();

                // If any macro parameter differs from default (0.5), trigger panic
                if (mass - 0.5).abs() > f32::EPSILON
                    || (reactivity - 0.5).abs() > f32::EPSILON
                    || (state - 0.5).abs() > f32::EPSILON
                    || (radiance - 0.5).abs() > f32::EPSILON
                {
                    panic!(
                        "Crash injection: panic triggered by macro parameter change in panic mode"
                    );
                }
            }
        }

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
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}
