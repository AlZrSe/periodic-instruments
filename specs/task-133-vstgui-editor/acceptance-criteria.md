# Acceptance Criteria — Task 133: VSTGUI-based Plugin Editor for VST3 Embedded Windowing

## Overview
Each criterion is traceable to a User Story (US-133-XXX) and must be verifiable by QA with objective evidence (build logs, DAW screenshots, parameter dumps, video captures).

---

## AC-133-001: VSTGUI4 Build Integration
**Traceability:** US-133-001 (VSTGUI4 Build Integration)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-133-001.1 | `CMakeLists.txt` for VSTGUI4 exists (submodule or FetchContent) | File inspection | `cat CMakeLists.txt` / `cat vstgui/CMakeLists.txt` |
| AC-133-001.2 | `build.rs` or build script invokes CMake to build VSTGUI4 static lib | File inspection | `cat build.rs` or build script |
| AC-133-001.3 | VSTGUI4 links statically into plugin (no runtime VSTGUI DLL/SO dependency) | Build inspection / `ldd` / `dumpbin` | `dumpbin /DEPENDENCIES target/release/*.dll` (Win) / `ldd target/release/*.so` (Linux) |
| AC-133-001.4 | `cargo build --release` completes on Windows (MSVC) with VSTGUI4 | Command execution | Build log showing `Finished release [optimized]` |
| AC-133-001.5 | `cargo build --release` completes on macOS (Xcode) with VSTGUI4 | Command execution (CI) | CI pipeline log |
| AC-133-001.6 | `cargo build --release` completes on Linux (GCC/Clang) with VSTGUI4 | Command execution (CI) | CI pipeline log |
| AC-133-001.7 | VST3 SDK headers found and used by VSTGUI CMake configure | Build log inspection | CMake configure output showing VST3 SDK path |

---

## AC-133-002: VST3 Embedded Windowing — Windows (HWND)
**Traceability:** US-133-002 (Windows Embedded Windowing)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-133-002.1 | Editor creates child HWND via `Win32Frame` with parent HWND from host | Code inspection + DAW test | `Win32Frame::create(parentHWND)` usage; DAW screenshot |
| AC-133-002.2 | `WM_PAINT` handled by VSTGUI (no custom paint code needed) | Code inspection | No `WM_PAINT` handler in plugin code |
| AC-133-002.3 | `WM_ERASEBKGND` returns `TRUE` (VSTGUI handles background) | Code inspection | VSTGUI internal handling verified |
| AC-133-002.4 | `WM_SIZE` triggers VSTGUI resize (editor resizes with DAW window) | DAW test (resize plugin window) | Screenshot/video of smooth resize |
| AC-133-002.5 | Focus handling: `WM_SETFOCUS`/`WM_KILLFOCUS` forwarded to VSTGUI | DAW test (click in/out of editor) | No focus loss glitches; keyboard works |
| AC-133-002.6 | No separate message pump (host message loop integration) | Code inspection | No `GetMessage`/`DispatchMessage` loop in plugin |
| AC-133-002.7 | Default editor size 1200×800, min 800×600 enforced | DAW test + code inspection | Screenshot with dimensions; `sizeHint` in code |
| AC-133-002.8 | High-DPI (Per-Monitor DPI v2) — editor scales correctly at 100%, 125%, 150%, 200% | DAW test on multi-DPI setup | Screenshots at each DPI; no blurry text |

---

## AC-133-003: VST3 Embedded Windowing — macOS (NSView)
**Traceability:** US-133-003 (macOS Embedded Windowing)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-133-003.1 | Editor creates child NSView via `CocoaFrame`/`MacFrame` with parent from host | Code inspection + DAW test | `CocoaFrame::create(parentNSView)` usage; DAW screenshot |
| AC-133-003.2 | `drawRect:` handled by VSTGUI (layer-backed or custom) | Code inspection | VSTGUI `CFrame::drawRect` usage |
| AC-133-003.3 | `resizeWithOldSuperviewSize:` triggers VSTGUI resize | DAW test (resize plugin window) | Screenshot/video of smooth resize |
| AC-133-003.4 | `viewDidMoveToWindow` handles window attachment correctly | DAW test (open/close editor) | No crashes on open/close cycles |
| AC-133-003.5 | Universal binary (x86_64 + arm64) builds and runs | Build inspection / `lipo -info` | `lipo -info target/release/*.dylib` shows both archs |
| AC-133-003.6 | Works in sandboxed hosts (Logic Pro, GarageBand) | DAW test in Logic Pro | Screenshot in Logic Pro |
| AC-133-003.7 | Metal layer backing enabled for performance | Code inspection | `wantsLayer = true`, `layerContentsRedrawPolicy` set |

---

## AC-133-004: VST3 Embedded Windowing — Linux (X11/Wayland)
**Traceability:** US-133-004 (Linux Embedded Windowing)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-133-004.1 | Editor embeds via X11 `XReparentWindow` (X11Frame) or Wayland subsurface | Code inspection + DAW test | `X11Frame`/`WaylandFrame` usage; DAW screenshot |
| AC-133-004.2 | Works on X11 (Reaper, Bitwig, Ardour on X11) | DAW test on X11 session | Screenshots in 2+ DAWs on X11 |
| AC-133-004.3 | Works on Wayland (Reaper, Bitwig on Wayland) | DAW test on Wayland session | Screenshots in 2+ DAWs on Wayland |
| AC-133-004.4 | Focus, resize, expose events handled correctly | DAW test (resize, focus in/out) | No visual glitches; keyboard works |
| AC-133-004.5 | GTK3/GTK4 host compatibility (hosts using GTK embedding) | DAW test in GTK-based host | Screenshot in host if available |

---

## AC-133-005: Periodic Table View — All 94 Elements
**Traceability:** US-133-005 (Periodic Table View)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-133-005.1 | 18 groups × 7 periods rendered correctly | Visual inspection | Screenshot of full table |
| AC-133-005.2 | Lanthanides (La–Lu, 57–71) in separate f-block row | Visual inspection | Screenshot showing f-block |
| AC-133-005.3 | Actinides (Ac–Pu, 89–94) in separate f-block row | Visual inspection | Screenshot showing f-block |
| AC-133-005.4 | Each cell shows: symbol, atomic number, group color | Visual inspection | Close-up screenshot of cells |
| AC-133-005.5 | Selected element highlighted (distinct from hover/focus) | Interaction test | Screenshot before/after selection |
| AC-133-005.6 | Hydrogen shows dual-mode indicator (alkali/halogen toggle) | Visual inspection | Screenshot of H cell with indicator |
| AC-133-005.7 | Group family colors match `docs/elements.md` (alkali=red, alkaline-earth=orange, transition=blue, post-transition=purple, metalloid=green, nonmetal=yellow, halogen=pink, noble=cyan) | Visual inspection + spec comparison | Side-by-side with docs color key |
| AC-133-005.8 | Smooth scrolling/zooming at high-DPI (no pixelation) | Interaction test | Video of scroll/zoom at 200% DPI |

---

## AC-133-006: Element Selection → Host Parameter Sync
**Traceability:** US-133-006 (Element Selection Sync)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-133-006.1 | Click element → Parameter 0 (Element Selector) = atomic number - 1 / 93 | DAW parameter display | Screenshot: click He (Z=2) → param shows 1/93 ≈ 0.01075 |
| AC-133-006.2 | Host automation of Parameter 0 → UI selection updates in real-time | DAW automation lane + UI | Video: draw automation curve → UI follows |
| AC-133-006.3 | Arrow key navigation updates Parameter 0 | Keyboard test + DAW param | Video: arrow keys → param updates |
| AC-133-006.4 | Visual feedback on selection change (brief highlight) | Interaction test | Video showing highlight animation |
| AC-133-006.5 | Parameter remains automatable and MIDI-learnable | DAW test (automation + MIDI learn) | Screenshot of automation lane + MIDI learn working |

---

## AC-133-007: Macro Knobs + Master Gain — Bidirectional Sync
**Traceability:** US-133-007 (Macro Knobs + Master Gain)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-133-007.1 | Parameter 1 (Master Gain): 0.0–1.0, default 0.5, dB display (-∞ to +6dB) | DAW param list + UI | Screenshot: param list + knob with dB label |
| AC-133-007.2 | Parameter 2 (Mass): 0.0–1.0, default 0.5 | DAW param list + UI | Screenshot |
| AC-133-007.3 | Parameter 3 (Reactivity): 0.0–1.0, default 0.5 | DAW param list + UI | Screenshot |
| AC-133-007.4 | Parameter 4 (State): 0.0–1.0, default 0.5 | DAW param list + UI | Screenshot |
| AC-133-007.5 | Parameter 5 (Radiance): 0.0–1.0, default 0.5 | DAW param list + UI | Screenshot |
| AC-133-007.6 | Rotary knob interaction: vertical drag, horizontal drag, Shift=fine, Ctrl=reset | Interaction test | Video demonstrating all interactions |
| AC-133-007.7 | Host automation → UI updates in real-time (no lag, no jumping) | DAW automation + UI | Video: automation playback → knobs follow smoothly |
| AC-133-007.8 | UI interaction → host parameter change (beginEdit/performEdit/endEdit) | DAW automation recording | Record automation by moving knobs → plays back |
| AC-133-007.9 | Parameter smoothing on UI side only (visual interpolation) | Code inspection + test | Knob animation smooth; param value sent instantly |

---

## AC-133-008: Keyboard Navigation
**Traceability:** US-133-008 (Keyboard Navigation)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-133-008.1 | Arrow keys navigate periodic table (wrap within row/col) | Keyboard test | Video: navigate full table with arrows |
| AC-133-008.2 | Enter/Space confirms selection (same as click) | Keyboard test | Video: Enter on element → selects |
| AC-133-008.3 | Escape returns to periodic table from ElementDetail | Keyboard test | Video: Enter ElementDetail → Esc → back to table |
| AC-133-008.4 | Tab/Shift+Tab cycles focus: table → knobs → gain → nav bar → table | Keyboard test | Video: Tab cycle through all focusable |
| AC-133-008.5 | Home/End jumps to first/last element in row | Keyboard test | Video: Home/End in period 4 |
| AC-133-008.6 | Page Up/Down jumps between periods | Keyboard test | Video: PgUp/PgDn |
| AC-133-008.7 | Ctrl/Cmd+1–7 jumps to period 1–7 | Keyboard test | Video: shortcuts |
| AC-133-008.8 | Focus indicator visible (WCAG AA contrast ≥ 4.5:1) | Visual inspection + color picker | Screenshot with focus; contrast ratio measurement |

---

## AC-133-009: Screen Routing
**Traceability:** US-133-009 (Screen Routing)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-133-009.1 | PeriodicTable screen: full table + 5 knobs + gain + nav bar | Visual inspection | Screenshot |
| AC-133-009.2 | ElementDetail screen: element spec from `docs/elements.md` + enlarged knobs + Back | Visual inspection | Screenshot for 3+ elements (H, Fe, Au) |
| AC-133-009.3 | PresetBrowser screen: factory presets per element, save/load, category filter | Visual inspection | Screenshot (placeholder OK for presets) |
| AC-133-009.4 | Settings screen: MIDI learn, MPE, UI scaling, theme, audio settings | Visual inspection | Screenshot |
| AC-133-009.5 | Nav bar with 4 buttons/icons switches screens | Interaction test | Video: click each nav button |
| AC-133-009.6 | Ctrl+1–4 switches screens | Keyboard test | Video: shortcuts |
| AC-133-009.7 | State preserved when switching (scroll, knob values, selection) | Interaction test | Video: adjust knobs → switch screen → back → values retained |
| AC-133-009.8 | Transitions < 100ms, smooth (cross-fade or slide) | Interaction test | Video: transitions at 60fps |

---

## AC-133-010: Parameter Automation & MIDI Learn
**Traceability:** US-133-010 (Automation & MIDI Learn)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-133-010.1 | All 6 params: `canAutomate = true`, `isAutomatable = true` | Code inspection + DAW | DAW automation lane shows all 6 |
| AC-133-010.2 | Parameter info: min, max, default, step count (Element Selector=94), units, flags | Code inspection | `ParameterInfo` struct for each param |
| AC-133-010.3 | MIDI learn from DAW works (right-click → Learn → move controller) | DAW test | Video: MIDI learn on all 6 params |
| AC-133-010.4 | MIDI CC movement updates UI in real-time | DAW test + MIDI controller | Video: hardware knob → UI knob follows |
| AC-133-010.5 | NRPN/CC mapping persists across sessions (saved in plugin state) | DAW test: learn → save project → reload | Screenshot: mapping retained after reload |

---

## AC-133-011: Cross-Platform CI Build Verification
**Traceability:** US-133-011 (CI Build)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-133-011.1 | GitHub Actions workflow builds on Windows (MSVC) | CI pipeline | Green check on Windows job |
| AC-133-011.2 | GitHub Actions workflow builds on macOS (Xcode, universal) | CI pipeline | Green check on macOS job |
| AC-133-011.3 | GitHub Actions workflow builds on Linux (GCC/Clang) | CI pipeline | Green check on Linux job |
| AC-133-011.4 | Build produces valid `.vst3` bundle on all platforms | CI artifact inspection | Artifacts uploaded: `.vst3` for each platform |
| AC-133-011.5 | Smoke test: `vst3plugininspector` validates plugin on each platform | CI test step | Test output showing plugin valid |
| AC-133-011.6 | No CMake configure/build warnings treated as errors | CI log | Clean CMake output |

---

## Non-Functional Acceptance Criteria

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| NF-AC-133-001 | Editor visible < 500ms from `createView` call | Profiling / timestamp logs | Timestamp log: `createView` → first paint < 500ms |
| NF-AC-133-002 | Editor RAM < 50 MB (excluding VSTGUI internal) | Memory profiler | `heaptrack` / Instruments / Task Manager |
| NF-AC-133-003 | 60 FPS idle, 30 FPS during interaction | Frame time measurement | `gpuview` / Instruments / manual frame timing |
| NF-AC-133-004 | No audio-thread allocations from UI code | Code inspection + clippy | `cargo clippy -D clippy::allocation_free` |
| NF-AC-133-005 | All UI on main thread; parameter updates via thread-safe queue | Code inspection | No UI code on audio thread; `crossbeam-channel` or similar for param queue |
| NF-AC-133-006 | `cargo clippy --all-targets --all-features -- -D warnings` passes | Command execution | Clippy output |
| NF-AC-133-007 | `cargo fmt --check` passes | Command execution | fmt output |
| NF-AC-133-008 | No `unsafe` outside VST3 FFI / VSTGUI FFI boundaries | Code inspection | `grep -r unsafe src/` — only in FFI modules |

---

## Definition of Done (Task 133)
All AC-133-XXX and NF-AC-133-XXX criteria **must pass** for QA to mark this task as verified. PM acceptance review follows QA verification.