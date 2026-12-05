# Task 131: UI — Migrate Plugin Editor to iced Framework with Host-Safe Audio Control Integration — Acceptance Criteria

**Source Issue:** #131 (UI: Migrate plugin editor to iced framework with host-safe audio control integration)  
**Status:** GROOMED — Ready for SWE Implementation

---

## Acceptance Criteria

### AC-001: iced Editor Renders in Supported Hosts Without Crashes
- [ ] Plugin editor renders using iced in FL Studio (Windows), Ableton Live, Reaper, Bitwig, Cubase
- [ ] No crashes, hangs, or GPU driver resets when opening/closing editor repeatedly
- [ ] Editor initializes within 500ms cold start (including wgpu renderer setup)
- [ ] Graceful fallback if GPU/renderer initialization fails (software renderer or error UI)
- [ ] Integration test: `test_editor_render_in_hosts` with headless host harness

---

### AC-002: Editor Embedded in DAW Plugin Window (Host-Safe Parenting)
- [ ] Editor is a child of the host-provided parent HWND (Windows) / NSView (macOS) / X11 window (Linux)
- [ ] No separate unmanaged top-level windows created by iced/winit
- [ ] Editor resizes with host plugin window (host-driven resize events handled)
- [ ] Reparenting works when host moves editor between windows
- [ ] `EditorHandle::set_parent(parent, window)` implemented and functional
- [ ] Unit test: `test_editor_parenting` verifies parent handle propagation

---

### AC-003: Element Selector Parameter Sync (UI ↔ Host)
- [ ] Clicking element in periodic table → updates Element Selector parameter (1–94)
- [ ] Host automation/parameter change → UI selection highlight and header update within 16ms
- [ ] Discrete parameter steps (1–94) reflected correctly in DAW automation lane
- [ ] No feedback loops: DAW→UI change doesn't re-trigger UI→DAW
- [ ] Idempotent: clicking same element twice does not re-trigger parameter change
- [ ] Integration test: `test_element_selector_param_sync` with headless host

---

### AC-004: Macro Knob Parameter Sync (UI ↔ Host)
- [ ] Four macro knobs (Mass, Reactivity, State, Radiance) in UI update corresponding host parameters
- [ ] UI knob range: normalized 0.0–1.0; host parameter range matches parameter definition
- [ ] Host automation playback moves UI knobs in real-time
- [ ] Bidirectional sync verified for all 4 macros
- [ ] Parameter value conversion: UI normalized ↔ host normalized (no double-normalization)
- [ ] Integration test: `test_macro_knob_param_sync` for all 4 macros

---

### AC-005: Master Gain Parameter Sync (UI ↔ Host)
- [ ] Master Gain slider/knob in UI syncs with host parameter (0.0–2.0 linear, displayed as dB)
- [ ] Host automation updates UI gain control; UI changes update host parameter
- [ ] dB display: -∞ dB at 0.0, 0 dB at 1.0, +6 dB at 2.0
- [ ] Integration test: `test_master_gain_param_sync`

---

### AC-006: Existing Periodic Table Functionality Preserved
- [ ] All 94 elements in correct IUPAC positions (Groups 1–18, Periods 1–7 + f-block)
- [ ] Element cell rendering: symbol, atomic number, category color coding
- [ ] Category legend with 10 categories, color-blind safe palette
- [ ] Hydrogen dual-mode toggle (alkali/halogen) with visual indicator
- [ ] f-block rendering (Lanthanides Ce–Lu, Actinides Ac–Pu) with labels
- [ ] Responsive layout: minimum 800×600, default 1200×800, scales to 1920×1080+
- [ ] Keyboard navigation: arrows, Ctrl+Up/Down, Shift+Left/Right, Enter/Space, Escape, Tab
- [ ] Tooltips on hover (300ms delay): name, Z, category, engine type, signature FX
- [ ] Selection visual feedback: 3px accent border/glow, header update "Name (Symbol) — Z"
- [ ] 60 FPS rendering: initial < 100ms, selection < 16ms, hover < 5ms
- [ ] All ACs from Task 010 (Periodic Table View) remain satisfied

---

### AC-007: Screen Routing Architecture for Future Expansion
- [ ] `EditorState` supports screen enum: `PeriodicTable`, `ElementDetail`, `PresetBrowser`, `Settings`
- [ ] `EditorMessage` includes navigation messages: `NavigateTo(screen)`, `NavigateBack`
- [ ] Periodic table is "screen 0" (default/root screen)
- [ ] Navigation stack supports push/pop for drill-down/back
- [ ] Unit test: `test_screen_routing` verifies navigation messages and state transitions

---

### AC-008: Host-Safe Threading and Event Loop Integration
- [ ] iced runs on dedicated UI thread (spawned by `editor().spawn()`), NOT audio thread
- [ ] Audio thread never blocks on UI; UI never blocks audio thread
- [ ] `ParamEvent` channel (crossbeam) used for UI↔audio parameter communication (already exists)
- [ ] `EditorHandle::param_value_changed(id, normalized_value)` implemented for host→UI updates
- [ ] UI→host parameter changes via `GuiContext::set_parameter` / `ParamSetter`
- [ ] No winit event loop running inside DAW process (embedded mode only)
- [ ] Integration test: `test_threading_isolation` verifies no audio thread blocking

---

### AC-009: Graceful Renderer Fallback
- [ ] Renderer initialization failure logs error (not crash)
- [ ] Falls back to software renderer (wgpu `Backends::VULKAN | Backends::GL` with software)
- [ ] If all backends fail: displays error UI with "Renderer unavailable" message
- [ ] Plugin remains functional (audio processing continues) even if editor UI fails
- [ ] Unit test: `test_renderer_fallback` simulates backend failure

---

### AC-010: Parameter Automation Recording & Playback (All 6 Parameters)
- [ ] All 6 parameters automatable: Master Gain, Element Selector, Mass, Reactivity, State, Radiance
- [ ] DAW automation lane captures UI interactions for all 6 parameters
- [ ] Playback reproduces UI state changes accurately
- [ ] `param_value_changed` reported to host for all parameter changes
- [ ] Integration test: `test_full_param_automation` with headless host

---

### AC-011: Win32 Fallback Retained Until Validation Complete
- [ ] `src/plugin/editor_win32.rs` kept as fallback during transition
- [ ] Feature flag or runtime switch to select iced vs Win32 editor
- [ ] Win32 fallback removed only after iced editor verified stable in target hosts
- [ ] Build passes with both editor implementations available

---

### AC-012: Code Quality and Build
- [ ] `cargo build --release` passes (Windows MSVC + Linux GNU)
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` clean
- [ ] `cargo fmt --check` clean
- [ ] No `unsafe` in `src/plugin/editor_iced.rs` or `src/ui/` (except FFI boundaries)
- [ ] Module structure:
  ```
  src/plugin/
  ├── mod.rs                    # Editor entry point, handle, spawn
  ├── editor_iced.rs            # NEW: iced application, window settings, host integration
  ├── editor_win32.rs           # Fallback (kept temporarily)
  └── parameters.rs             # Existing parameter definitions
  src/ui/
  ├── mod.rs                    # Extended: EditorState, EditorMessage, screen routing
  ├── periodic_table/           # Existing (unchanged functionality)
  └── ...
  ```
- [ ] Cargo.toml: iced features `wgpu`, `multi-window`, `core` enabled

---

### AC-013: Test Coverage
- [ ] Unit tests: editor spawn/parenting, parameter sync, screen routing, renderer fallback
- [ ] Integration tests: headless host open/select/close, full param automation, threading
- [ ] Headless editor tests: open editor, select element via click/keys, verify params, close
- [ ] Performance benchmarks: render time, selection latency, memory
- [ ] All tests pass: `cargo test --all` (including UI tests with headless backend)

---

## Definition of Done (Task 131)

- [ ] All AC-001 through AC-013 satisfied
- [ ] All unit tests pass (`cargo test --all`)
- [ ] Headless editor tests pass (open, select via click/keys, close)
- [ ] Build passes Windows MSVC + Linux GNU (CI)
- [ ] Clippy clean, fmt clean, no `unsafe` in `src/plugin/editor_iced.rs` or `src/ui/`
- [ ] 60 FPS verified at default size; <16ms selection latency
- [ ] Color-blind palette verified (from Task 010)
- [ ] `docs/elements.md` not modified (source of truth unchanged)
- [ ] PM acceptance review complete

---

## QA Verification Evidence Required

| Criterion | Evidence Format |
|-----------|-----------------|
| AC-001 | Integration test log: `test_editor_render_in_hosts` + manual FL Studio verification |
| AC-002 | Unit test log: `test_editor_parenting` + screenshot of embedded editor |
| AC-003 | Integration test log: `test_element_selector_param_sync` |
| AC-004 | Integration test log: `test_macro_knob_param_sync` (4 macros) |
| AC-005 | Integration test log: `test_master_gain_param_sync` |
| AC-006 | Regression test: all Task 010 ACs still pass |
| AC-007 | Unit test log: `test_screen_routing` |
| AC-008 | Integration test log: `test_threading_isolation` |
| AC-009 | Unit test log: `test_renderer_fallback` |
| AC-010 | Integration test log: `test_full_param_automation` |
| AC-011 | Build log showing both editors compile; feature flag test |
| AC-012 | CI logs: build, clippy, fmt (both platforms) |
| AC-013 | Test summary: all unit + integration + headless tests green |

---

## Related Specifications

- **User Stories:** `specs/task-131-iced-ui-migration/user-stories.md`
- **Test Scenarios:** `specs/task-131-iced-ui-migration/test-scenarios.md`
- **Source Issue:** GitHub #131
- **Reference Data:** `docs/elements.md` (element roster, 10 categories)
- **Dependencies:** Task 003 (Parameter System — DONE ✅), Task 008 (Property-to-DSP Mapping — DONE ✅), Task 010 (UI: Periodic Table View — DONE ✅)