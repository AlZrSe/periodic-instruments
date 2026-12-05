# User Stories — Task 131: Iced UI Migration with Host-Safe Integration

## Overview
Migrate the plugin editor from a dummy Win32 fallback to a fully functional iced-based UI that embeds safely in DAW plugin windows (especially FL Studio on Windows) with bidirectional parameter synchronization.

---

## User Stories

### US-131.1: Plugin User — Open Editor in DAW
**As a** music producer using a DAW (FL Studio, Ableton, Reaper, Bitwig, etc.)  
**I want to** open the Periodic Instruments plugin editor and see the periodic table UI  
**So that** I can select elements and adjust macro knobs to shape my sound

**Acceptance Criteria:**
- Editor opens without crashing the DAW
- Periodic table renders correctly with all 94 elements
- Element cells are clickable and show visual feedback
- Window is embedded in the DAW's plugin frame (not a separate top-level window)

### US-131.2: Plugin User — Select Element from Periodic Table
**As a** music producer  
**I want to** click on an element in the periodic table to select it  
**So that** the plugin's synthesis engine changes to that element's voice

**Acceptance Criteria:**
- Clicking an element cell updates the Element Selector parameter (1-94)
- Parameter change is reflected in DAW automation immediately
- Selected element is visually highlighted
- Hydrogen dual-mode toggle works when Hydrogen (Z=1) is selected

### US-131.3: Plugin User — Adjust Macro Knobs and Master Gain
**As a** music producer  
**I want to** adjust the four macro knobs (Mass, Reactivity, State, Radiance) and Master Gain  
**So that** I can shape the timbre of the selected element in real-time

**Acceptance Criteria:**
- All 5 continuous parameters (Master Gain, Mass, Reactivity, State, Radiance) have UI controls
- Knob/slider adjustments update host parameters in real-time
- DAW automation recording captures parameter changes
- Parameter values display with appropriate units (dB for gain, 0-100% for macros)

### US-131.4: Plugin User — DAW Automation Playback Updates UI
**As a** music producer  
**I want to** play back a project with recorded automation for Periodic Instruments parameters  
**So that** the UI reflects the automated parameter values in real-time

**Acceptance Criteria:**
- When DAW plays back automation, UI controls move to match automated values
- Periodic table selection updates when Element Selector is automated
- Macro knobs animate smoothly during automation playback
- No parameter desynchronization between UI and audio engine

### US-131.5: DAW Host (FL Studio Windows) — Stable Editor Embedding
**As a** DAW host (particularly FL Studio on Windows)  
**I want to** embed the plugin editor in my plugin window frame  
**So that** the editor is managed by my window hierarchy and message loop

**Acceptance Criteria:**
- Editor uses the parent window handle provided by the host
- No separate winit event loop runs on the audio/UI thread
- No GPU context conflicts with host's rendering
- Editor resizes correctly when host resizes plugin window
- No crashes or hangs when opening/closing editor multiple times

### US-131.6: Plugin Developer — Safe Fallback on GPU/Renderer Failure
**As a** plugin developer  
**I want to** have a graceful fallback if iced/wgpu initialization fails  
**So that** users still see a functional editor (even if simplified) instead of a crash

**Acceptance Criteria:**
- If wgpu backend unavailable, fall back to CPU rendering or minimal UI
- Clear error logging for diagnostics
- Plugin remains functional (audio processing unaffected)
- User sees informative message instead of blank/crashed editor

### US-131.7: Plugin User — Keyboard Navigation and Accessibility
**As a** music producer  
**I want to** navigate the periodic table using keyboard (arrows, Enter, Escape)  
**So that** I can select elements without a mouse

**Acceptance Criteria:**
- Arrow keys move focus between elements
- Enter/Space selects focused element
- Escape dismisses tooltips
- Focus indicator is clearly visible

### US-131.8: Plugin User — Tooltips and Element Information
**As a** music producer  
**I want to** hover over an element to see its name, atomic number, and category  
**So that** I can identify elements without memorizing the table

**Acceptance Criteria:**
- Tooltip appears on hover with element info
- Tooltip dismisses on mouse leave or Escape key
- Tooltip content matches `docs/elements.md` data

---

## Non-Functional Requirements

### NFR-131.1: Host Compatibility
- Must work in FL Studio 20+ on Windows (primary target)
- Must work in Ableton Live 10+ on Windows/macOS
- Must work in Reaper, Bitwig, Cubase, Studio One
- No top-level window creation; must use host-provided parent handle

### NFR-131.2: Performance
- Editor initialization < 500ms
- 60 FPS rendering during interaction
- Zero audio thread blockage from UI operations
- Memory usage < 100MB for editor

### NFR-131.3: Thread Safety
- UI runs on host's UI thread (not audio thread)
- Parameter changes use lock-free atomic operations
- No deadlocks between UI and audio threads

### NFR-131.4: Rendering Backend
- Primary: wgpu (Vulkan/Metal/DX12/WebGPU) via iced
- Fallback: CPU software rendering if GPU unavailable
- Must not assume specific GPU vendor or API availability