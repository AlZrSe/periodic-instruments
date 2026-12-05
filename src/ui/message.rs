//! Editor messages for UI communication

use crate::ui::periodic_table::PeriodicTableMessage;
use crate::ui::screen::{EditorScreen, NavigationStack};

/// Messages the editor UI can send/receive
#[derive(Debug, Clone)]
pub enum EditorMessage {
    // Periodic table messages (forwarded to PeriodicTableView)
    PeriodicTable(PeriodicTableMessage),

    // Parameter sync from host (DAW automation, host parameter changes)
    ParameterSync {
        index: usize,
        normalized_value: f32,
    },

    // Macro knob changes from UI
    MacroChanged {
        index: usize, // 0=Mass, 1=Reactivity, 2=State, 3=Radiance
        normalized_value: f32,
    },

    // Master Gain change from UI
    GainChanged {
        normalized_value: f32, // 0.0-1.0 (maps to 0.0-2.0 linear)
    },

    // Element selector change from UI (via periodic table)
    ElementSelected(u8),

    // Hydrogen mode toggle
    HydrogenModeToggled,

    // Screen navigation (for future expansion)
    NavigateTo(EditorScreen),
    NavigateBack,

    // Window events
    WindowResized(u32, u32),
    WindowCloseRequested,

    // Renderer/initialization
    RendererInitialized(bool),
    RendererFallback,

    // Periodic tick for polling host parameter changes
    Tick,

    // No-op for placeholder/wiring
    None,
}

impl EditorMessage {
    /// Create a parameter sync message from host
    pub fn from_param_change(index: usize, normalized_value: f32) -> Self {
        EditorMessage::ParameterSync {
            index,
            normalized_value: normalized_value.clamp(0.0, 1.0),
        }
    }

    /// Create a macro knob change message
    pub fn macro_changed(index: usize, value: f32) -> Self {
        EditorMessage::MacroChanged {
            index: index.clamp(0, 3),
            normalized_value: value.clamp(0.0, 1.0),
        }
    }

    /// Create a gain change message
    pub fn gain_changed(value: f32) -> Self {
        EditorMessage::GainChanged {
            normalized_value: value.clamp(0.0, 1.0),
        }
    }
}

/// Convert EditorMessage to PeriodicTableMessage for forwarding
impl From<PeriodicTableMessage> for EditorMessage {
    fn from(msg: PeriodicTableMessage) -> Self {
        EditorMessage::PeriodicTable(msg)
    }
}
