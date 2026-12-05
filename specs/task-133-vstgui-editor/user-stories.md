# User Stories — Task 133: VSTGUI-based Plugin Editor for VST3 Embedded Windowing

## Context
Issue #131 (iced-based editor) is blocked because iced/winit's event loop is fundamentally incompatible with VST3 embedded windowing. VSTGUI is the industry-standard GUI framework designed specifically for VST3 embedded windowing and is used by major DAW plugin developers. This task replaces the iced-based editor with a VSTGUI4-based implementation that properly integrates with host message loops on Windows, macOS, and Linux.

---

## User Stories

### US-133-001: VSTGUI4 Build Integration
**As a** developer  
**I want** VSTGUI4 integrated into the build system via CMake  
**So that** the plugin can be built on Windows (MSVC), macOS (Xcode), and Linux (GCC/Clang) with a single build configuration

**Details:**
- Add CMakeLists.txt for VSTGUI4 (v4.10+) as a submodule or fetched via FetchContent
- VSTGUI must be built as a static library and linked into the plugin
- Build must work on all three platforms without manual VSTGUI installation
- CMake integration must be driven from `build.rs` or a dedicated build script
- VST3 SDK headers must be available for VSTGUI compilation (VSTGUI depends on VST3 SDK)

---

### US-133-002: VST3 Embedded Windowing — Windows (HWND)
**As a** plugin user on Windows  
**I want** the plugin editor to embed properly as a child HWND in the DAW's plugin window  
**So that** the editor appears inside the DAW's plugin frame without floating/detaching issues

**Details:**
- VSTGUI's `Win32Frame` must be used with proper parent HWND handling
- Must handle `WM_PAINT`, `WM_ERASEBKGND`, `WM_SIZE`, `WM_SETFOCUS`, `WM_KILLFOCUS` correctly
- Must integrate with host message loop (no separate message pump)
- Editor size must be configurable (default 1200×800, min 800×600, max 1920×1200)
- High-DPI awareness (Per-Monitor DPI v2) must be supported

---

### US-133-003: VST3 Embedded Windowing — macOS (NSView)
**As a** plugin user on macOS  
**I want** the plugin editor to embed properly as a child NSView in the DAW's plugin window  
**So that** the editor appears inside the DAW's plugin frame on macOS (Logic Pro, Ableton, Reaper, Bitwig)

**Details:**
- VSTGUI's `MacFrame` / `CocoaFrame` must be used with proper parent NSView handling
- Must handle `drawRect:`, `resizeWithOldSuperviewSize:`, `viewDidMoveToWindow` correctly
- Must support both Intel and Apple Silicon (universal binary)
- Must work with sandboxed and non-sandboxed hosts
- Metal layer backing must be configurable (default: layer-backed for performance)

---

### US-133-004: VST3 Embedded Windowing — Linux (X11/Wayland)
**As a** plugin user on Linux  
**I want** the plugin editor to embed properly in the DAW's plugin window on X11 and Wayland  
**So that** the editor works in Reaper, Bitwig, Ardour, and other Linux DAWs

**Details:**
- VSTGUI's `X11Frame` / `WaylandFrame` must be used
- Must handle X11 embedding (XReparentWindow) or Wayland subsurfaces
- Must work with both X11 and Wayland display servers
- Must handle focus, resize, and expose events correctly
- GTK3/GTK4 compatibility for hosts that use GTK embedding

---

### US-133-005: Periodic Table View — All 94 Elements
**As a** musician  
**I want** to see a periodic table with all 94 elements (H–Pu) rendered in the plugin editor  
**So that** I can visually browse and select elements by their chemical group and period

**Details:**
- 18 groups × 7 periods + 2 f-block rows (lanthanides, actinides)
- Each cell shows element symbol, atomic number, and group color coding
- Selected element highlighted with distinct visual state
- Hydrogen shows dual-mode indicator (alkali/halogen toggle)
- f-block elements (La–Lu, Ac–Pu) rendered in separate detachable rows below main table
- Smooth scrolling/zooming for high-DPI displays
- Color scheme matches `docs/elements.md` group families (alkali=red, alkaline-earth=orange, transition=blue, etc.)

---

### US-133-006: Element Selection → Host Parameter Sync
**As a** musician  
**I want** clicking an element in the periodic table to update the host's "Element Selector" parameter (1–94)  
**So that** the DSP engine switches to the selected element's sound immediately

**Details:**
- Click/tap on element cell → sends parameter change to host (Parameter ID 0, value = atomic number - 1 normalized)
- Host automation of Element Selector updates UI selection in real-time
- Keyboard navigation (arrow keys) also updates selection and parameter
- Visual feedback during parameter change (brief highlight animation)
- No MIDI learn conflict — parameter remains automatable and MIDI-learnable

---

### US-133-007: Macro Knobs + Master Gain — Bidirectional Sync
**As a** musician  
**I want** four macro knobs (Mass, Reactivity, State, Radiance) and a Master Gain knob/fader that sync bidirectionally with host parameters  
**So that** I can shape the sound from the UI and have DAW automation drive the UI

**Details:**
- Parameter mapping:
  - Parameter 1: Master Gain (0.0–1.0, default 0.5, dB display)
  - Parameter 2: Mass (0.0–1.0, default 0.5)
  - Parameter 3: Reactivity (0.0–1.0, default 0.5)
  - Parameter 4: State (0.0–1.0, default 0.5)
  - Parameter 5: Radiance (0.0–1.0, default 0.5)
- Knobs: rotary encoders with value display, mouse drag (vertical/horizontal), modifier keys for fine adjustment
- Host automation → UI updates in real-time (no lag, no jumping)
- UI interaction → host parameter change (beginEdit/performEdit/endEdit sequence)
- Parameter smoothing on UI side (visual interpolation) but not on parameter value sent to host

---

### US-133-008: Keyboard Navigation
**As a** musician  
**I want** full keyboard navigation of the periodic table and controls  
**So that** I can use the plugin without a mouse (accessibility, live performance)

**Details:**
- Arrow keys (←→↑↓): navigate periodic table cells (wraps within row/column)
- Enter/Space: confirm selection (same as click)
- Escape: return to periodic table from element detail screen
- Tab / Shift+Tab: cycle focus between periodic table, macro knobs, master gain, screen navigation buttons
- Home/End: jump to first/last element in current row
- Page Up/Down: jump between periods
- Ctrl/Cmd + number (1–7): jump to period
- Focus indicator clearly visible (WCAG AA contrast)

---

### US-133-009: Screen Routing — PeriodicTable ↔ ElementDetail ↔ PresetBrowser ↔ Settings
**As a** musician  
**I want** to navigate between four screens: Periodic Table (main), Element Detail, Preset Browser, Settings  
**So that** I can access all plugin features without cluttering the main view

**Details:**
- **PeriodicTable** (default): full periodic table, macro knobs, master gain, screen nav bar
- **ElementDetail**: shows selected element's full spec (sound description, signature FX, orchestral color, DSP mapping from `docs/elements.md`), enlarged macro knobs for that element, "Back" button
- **PresetBrowser**: factory presets per element, user preset save/load, category filter
- **Settings**: global settings (MIDI learn, MPE, UI scaling, theme, audio settings)
- Navigation: top/bottom nav bar with 4 icons/buttons, keyboard shortcuts (Ctrl+1–4)
- State preserved when switching screens (scroll position, knob values, selection)
- Smooth transitions (cross-fade or slide, <100ms)

---

### US-133-010: Parameter Automation & MIDI Learn
**As a** producer  
**I want** all 6 parameters (Element Selector + 5 macros) to be fully automatable and MIDI-learnable  
**So that** I can record automation and map hardware controllers

**Details:**
- All parameters expose `canAutomate = true`, `isAutomatable = true` to host
- Parameter info includes: min, max, default, step count (Element Selector = 94 steps), units, flags
- MIDI learn works from DAW's MIDI learn workflow (right-click parameter → Learn)
- Parameter changes from MIDI learn update UI in real-time
- NRPN/CC mapping persistence across sessions (saved in plugin state)

---

### US-133-011: Cross-Platform CI Build Verification
**As a** developer  
**I want** the VSTGUI-based editor to build and pass CI on Windows, macOS, and Linux  
**So that** regressions are caught automatically

**Details:**
- GitHub Actions workflow (or existing CI) builds on:
  - Windows: `windows-latest`, MSVC, VST3 SDK 3.7+
  - macOS: `macos-latest`, Xcode, VST3 SDK 3.7+ (Intel + Apple Silicon via universal binary)
  - Linux: `ubuntu-latest`, GCC/Clang, VST3 SDK 3.7+
- Build produces valid `.vst3` bundle on all platforms
- Smoke test: plugin loads in headless host (e.g., `vst3plugininspector` or custom test host)
- Artifact upload for manual DAW testing

---

## Non-Functional Requirements

| Requirement | Detail |
|-------------|--------|
| **VSTGUI Version** | 4.10+ (latest stable at project start) |
| **VST3 SDK** | 3.7+ (official Steinberg SDK) |
| **Build System** | CMake 3.20+ integrated via `build.rs` / `cmake` crate |
| **Rust FFI** | `cxx` bridge or manual FFI (C++ editor, Rust DSP/core) |
| **Editor Size** | Default 1200×800, Min 800×600, Max 1920×1200, resizable |
| **High-DPI** | Per-Monitor DPI v2 (Win), Retina (macOS), fractional scaling (Linux) |
| **Color Depth** | 32-bit RGBA, sRGB color space |
| **Frame Rate** | 60 FPS idle, 30 FPS during interaction (host-dependent) |
| **Memory** | Editor < 50 MB RAM (excluding VSTGUI internal) |
| **Startup Time** | Editor visible < 500ms from `createView` call |
| **Thread Safety** | All UI on main thread; parameter updates via thread-safe queue |
| **Accessibility** | WCAG AA contrast, keyboard navigation, screen reader labels (where VSTGUI supports) |

---

## Out of Scope for This Task
- Actual DSP synthesis engines (handled in separate tasks)
- Per-element sound definitions beyond UI display of `docs/elements.md` data
- Preset file format design (UI only, persistence in later task)
- MPE configuration UI (settings screen placeholder only)
- Advanced theme editor (Settings screen shows theme selector only)
- Resource loading (samples, wavetables, IRs) — UI shows placeholders
- A/B comparison, undo/redo in UI

---

## Dependencies
- **Blocks:** Issue #131 (iced migration) — will be superseded/closed
- **Requires:** VST3 SDK for VSTGUI compilation
- **Requires:** CMake build system integration
- **Requires:** Existing parameter system (Parameters 0–5) from Task 001
- **Requires:** Element data from `docs/elements.md` (for ElementDetail screen)

---

## Definition of Ready (for SWE)
- [ ] This spec is reviewed and approved
- [ ] VST3 SDK is available in the build environment (CI and local)
- [ ] CMake 3.20+ is available
- [ ] VSTGUI4 submodule/FetchContent strategy decided
- [ ] FFI approach (`cxx` vs manual) decided
- [ ] Target DAWs for testing identified (minimum: Reaper + Bitwig on Windows, Reaper on Linux)