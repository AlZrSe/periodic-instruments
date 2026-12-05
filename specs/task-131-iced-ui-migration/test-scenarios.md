# Task 131: UI — Migrate Plugin Editor to iced Framework with Host-Safe Audio Control Integration — Test Scenarios

**Source Issue:** #131 (UI: Migrate plugin editor to iced framework with host-safe audio control integration)  
**Status:** GROOMED — Ready for QA Verification  
**Dependencies:** Task 003, Task 008, Task 010 (all DONE ✅)

---

## Test Scenario Overview

| ID | Scenario | Type | Priority | Related AC |
|----|----------|------|----------|------------|
| TS-001 | iced Editor Rendering in Host | Integration | P0 | AC-001 |
| TS-002 | Editor Parenting & Embedding | Unit/Integration | P0 | AC-002 |
| TS-003 | Element Selector Parameter Sync | Integration | P0 | AC-003 |
| TS-004 | Macro Knob Parameter Sync | Integration | P0 | AC-004 |
| TS-005 | Master Gain Parameter Sync | Integration | P0 | AC-005 |
| TS-006 | Periodic Table Functionality Regression | Integration | P0 | AC-006 |
| TS-007 | Screen Routing Architecture | Unit | P1 | AC-007 |
| TS-008 | Threading & Event Loop Isolation | Integration | P0 | AC-008 |
| TS-009 | Renderer Fallback | Unit | P1 | AC-009 |
| TS-010 | Full Parameter Automation | Integration | P0 | AC-010 |
| TS-011 | Win32 Fallback Compatibility | Integration | P1 | AC-011 |
| TS-012 | Code Quality & Build | Static | P0 | AC-012 |
| TS-013 | Test Coverage Verification | Meta | P0 | AC-013 |

---

## TS-001: iced Editor Rendering in Host

**Objective:** Verify iced-based editor renders in supported hosts without crashes

**Preconditions:**
- VST3 plugin built with iced editor feature
- Headless host test harness available (Task 021)
- FL Studio trial or test environment for manual verification

**Test Steps:**
1. Load plugin in headless host
2. Call `editor.spawn(parent_handle, gui_context, host_methods)`
3. Verify editor initializes within 500ms
4. Verify iced application renders periodic table view
5. Close editor, repeat open/close cycle 10 times
6. Verify no crashes, hangs, or GPU driver resets
7. (Manual) Load in FL Studio 21+ on Windows 10/11, open/close editor 20 times

**Expected Results:**
- Editor renders successfully in headless host
- Cold start < 500ms (including wgpu init)
- 10 open/close cycles: no crashes, no memory leaks
- FL Studio: 20 open/close cycles stable, no host instability

**Verification:**
- Integration test: `test_editor_render_in_hosts` with headless host
- Manual verification log for FL Studio

**Automation:** `cargo test --features headless test_editor_render_in_hosts`

---

## TS-002: Editor Parenting & Embedding

**Objective:** Verify editor is properly embedded as child of host window

**Preconditions:**
- Headless host providing parent window handle
- `EditorHandle::set_parent` implemented

**Test Steps:**
1. Spawn editor with parent HWND from host
2. Verify iced window created with `parent_window: Some(raw_handle)`
3. Host sends resize event → call `EditorHandle::set_parent(new_parent, new_window)`
4. Verify editor resizes to match host plugin window bounds
5. Host moves editor to different parent window → verify reparenting works
6. Close editor → verify no orphaned windows

**Expected Results:**
- Editor window is child of provided parent handle
- Resize handling: editor matches host window size
- Reparenting: editor moves to new parent without artifacts
- No top-level unmanaged windows created

**Verification:**
- Unit test: `test_editor_parenting` with mock parent handle
- Integration test: headless host resize/reparent sequence

**Automation:** `cargo test --features headless test_editor_parenting`

---

## TS-003: Element Selector Parameter Sync

**Objective:** Verify bidirectional sync of Element Selector parameter (1–94)

**Preconditions:**
- Headless host with parameter automation capability
- Periodic table rendered in editor
- Mock or real parameter receiver

**Test Steps:**
1. UI → Host: Click element Z=26 (Iron) in periodic table
2. Verify `EditorMessage::ElementSelected(26)` sent
3. Verify `EditorState.current_element == 26`
4. Verify host reads Element Selector parameter = 26 (normalized 25/93)
5. Host → UI: Host writes Element Selector = 79 (Gold)
6. Verify `EditorHandle::param_value_changed(ElementSelector, 78/93)` called
7. Verify UI updates: Gold highlighted, header shows "Gold (Au) — 79"
8. Test idempotent: click Gold again → parameter NOT re-triggered
9. Test rapid clicks: 10 clicks on different elements in 100ms → last wins
10. Test automation: Host automates 1→6→26→79→94 → UI follows each <16ms
11. Verify no feedback loop: Host→UI change doesn't trigger UI→Host

**Expected Results:**
- UI→Host: Click → parameter updated correctly (1–94)
- Host→UI: Parameter change → UI updates within 16ms
- Idempotent: duplicate clicks suppressed
- Rapid clicks: last click wins, no crashes
- Automation: UI tracks host changes accurately
- No feedback oscillation

**Verification:**
- Integration test: `test_element_selector_param_sync` with headless host
- Unit test: `test_element_selection_idempotent` and `test_element_selection_rapid`

**Automation:** `cargo test --features headless test_element_selector_param_sync`

---

## TS-004: Macro Knob Parameter Sync

**Objective:** Verify bidirectional sync for all 4 macro knobs (Mass, Reactivity, State, Radiance)

**Preconditions:**
- Headless host with 4 macro parameters
- Editor UI with macro knob widgets

**Test Steps:**
For each macro (Mass, Reactivity, State, Radiance):
1. UI → Host: Drag macro knob to 0.0, 0.25, 0.5, 0.75, 1.0
2. Verify host parameter receives correct normalized value
3. Host → UI: Host writes parameter = 0.0, 0.33, 0.66, 1.0
4. Verify `EditorHandle::param_value_changed` called with correct values
5. Verify UI knob position updates to match
6. Test automation: Host automates full 0.0→1.0 sweep → UI knob animates smoothly
7. Verify no double-normalization (UI 0.0–1.0 ↔ Host 0.0–1.0 directly)

**Expected Results:**
- All 4 macros: UI→Host and Host→UI sync correctly
- Normalized 0.0–1.0 range preserved bidirectionally
- Automation playback moves UI knobs in real-time
- No parameter value distortion

**Verification:**
- Integration test: `test_macro_knob_param_sync` parameterized over 4 macros
- Unit test: `test_macro_normalization` verifies conversion

**Automation:** `cargo test --features headless test_macro_knob_param_sync`

---

## TS-005: Master Gain Parameter Sync

**Objective:** Verify Master Gain slider/knob syncs with host parameter (0.0–2.0 linear, dB display)

**Preconditions:**
- Headless host with Master Gain parameter (0.0–2.0)
- Editor UI with gain control showing dB

**Test Steps:**
1. UI → Host: Set gain slider to 0.0, 0.5, 1.0, 1.5, 2.0
2. Verify host parameter receives correct linear value
3. Verify UI displays dB: -∞, -6dB, 0dB, +3.5dB, +6dB
4. Host → UI: Host writes 0.0, 0.5, 1.0, 2.0
5. Verify UI slider position and dB display update
6. Test automation: Host automates gain envelope → UI follows

**Expected Results:**
- Linear 0.0–2.0 ↔ Host parameter sync
- dB display correct: 0.0=-∞, 1.0=0dB, 2.0=+6dB
- Automation tracked in UI

**Verification:**
- Integration test: `test_master_gain_param_sync`

**Automation:** `cargo test --features headless test_master_gain_param_sync`

---

## TS-006: Periodic Table Functionality Regression

**Objective:** Verify all Task 010 Periodic Table View functionality preserved

**Preconditions:**
- Editor with iced-based periodic table open
- All Task 010 test infrastructure available

**Test Steps:**
Run all Task 010 test scenarios (TS-001 through TS-016) against new iced editor:
1. Layout validation: all 94 elements correct IUPAC positions
2. Cell rendering: symbol, Z, category colors
3. Selection via click: parameter sync, idempotent, rapid clicks
4. Visual feedback: highlight, header update
5. Category legend: 10 entries, colors match, color-blind safe
6. Hydrogen dual-mode toggle
7. f-block rendering and scrolling (wide/narrow)
8. Responsive layout: 800×600 through 1920×1080
9. Keyboard navigation: all key combos
10. Parameter automation sync (Element Selector)
11. Tooltips: content, timing, positioning
12. Color-blind palette verification
13. 60 FPS performance benchmarks
14. Full integration: open, select, navigate, close, reopen
15. Code quality: build, clippy, fmt, no unsafe
16. Test coverage: all tests pass

**Expected Results:**
- All 16 Task 010 test scenarios PASS
- No regressions in periodic table functionality

**Verification:**
- Run Task 010 test suite against new editor implementation
- Compare results with Task 010 baseline

**Automation:** `cargo test --features headless periodic_table` (full suite)

---

## TS-007: Screen Routing Architecture

**Objective:** Verify EditorState/EditorMessage support screen navigation for future expansion

**Preconditions:**
- `EditorState` with screen enum
- `EditorMessage` with navigation variants

**Test Steps:**
1. Verify `EditorState::screen` enum exists: `PeriodicTable`, `ElementDetail`, `PresetBrowser`, `Settings`
2. Verify default screen = `PeriodicTable`
3. Send `EditorMessage::NavigateTo(ElementDetail(26))` → verify state transitions
4. Send `EditorMessage::NavigateTo(PresetBrowser)` → verify push to stack
5. Send `EditorMessage::NavigateBack` → verify pop to previous screen
6. Send `EditorMessage::NavigateTo(Settings)` → verify push
7. Send `EditorMessage::NavigateBack` twice → verify back to PeriodicTable
8. Verify periodic table is "screen 0" (root, not on stack)

**Expected Results:**
- Screen enum with 4 variants defined
- Navigation stack push/pop works
- PeriodicTable is root screen
- No invalid transitions (e.g., back from root)

**Verification:**
- Unit test: `test_screen_routing` covers all transitions

**Automation:** `cargo test test_screen_routing`

---

## TS-008: Threading & Event Loop Isolation

**Objective:** Verify iced runs on UI thread, never blocks audio thread

**Preconditions:**
- Plugin with audio processing running
- Editor spawned on UI thread
- Parameter event channels (UI↔audio) established

**Test Steps:**
1. Spawn editor → verify runs on dedicated thread (not audio thread)
2. Run audio processing loop generating parameter events
3. UI thread processes iced events, sends ParamEvents to audio
4. Audio thread receives ParamEvents, processes without blocking
5. Host automation → `EditorHandle::param_value_changed` called from host thread
6. Verify UI thread receives and processes host param changes
7. Stress test: 1000 param events/sec from UI → audio, 1000 from host → UI
8. Verify no deadlocks, no audio thread stalls > 1ms
9. Verify no winit event loop running in DAW process

**Expected Results:**
- iced on separate UI thread
- Audio thread never blocks on UI
- ParamEvent channel handles bidirectional traffic
- Host→UI via `param_value_changed` works cross-thread
- No winit event loop in-process

**Verification:**
- Integration test: `test_threading_isolation` with timing assertions
- Thread ID logging to verify separation

**Automation:** `cargo test --features headless test_threading_isolation`

---

## TS-009: Renderer Fallback

**Objective:** Verify graceful fallback when GPU/renderer initialization fails

**Preconditions:**
- Ability to simulate wgpu backend failure (env var or mock)
- Plugin built with iced editor

**Test Steps:**
1. Set `WGPU_BACKEND=none` or mock backend failure
2. Spawn editor
3. Verify error logged (not panic/crash)
4. Verify fallback to software renderer attempted
5. If software renderer works: editor renders with software backend
6. If all backends fail: error UI displayed ("Renderer unavailable")
7. Verify audio processing continues unaffected
8. Close editor → verify clean shutdown

**Expected Results:**
- No process crash on renderer init failure
- Fallback attempted and logged
- Error UI shown if all backends fail
- Audio thread unaffected

**Verification:**
- Unit test: `test_renderer_fallback` with mocked backend failure
- Integration test: headless host with `WGPU_BACKEND=none`

**Automation:** `cargo test test_renderer_fallback`

---

## TS-010: Full Parameter Automation

**Objective:** Verify all 6 parameters support DAW automation recording & playback

**Preconditions:**
- Headless host with automation recording
- All 6 parameters: Master Gain, Element Selector, Mass, Reactivity, State, Radiance

**Test Steps:**
1. Host starts automation recording
2. UI interactions: select elements, adjust all 4 macros, change master gain
3. Host stops recording → verify automation lanes have data for all 6 params
4. Host plays back automation → verify UI state follows for all 6 params
5. Verify `param_value_changed` callback fired for each parameter change
6. Verify no feedback loops during playback

**Expected Results:**
- All 6 parameters recordable and playable
- Automation lanes show correct curves/steps
- UI tracks playback accurately
- No parameter oscillation

**Verification:**
- Integration test: `test_full_param_automation` with headless host
- Pluginval automation test

**Automation:** `cargo test --features headless test_full_param_automation`

---

## TS-011: Win32 Fallback Compatibility

**Objective:** Verify Win32 fallback still compiles and can be selected

**Preconditions:**
- Both editor implementations in codebase
- Feature flag or runtime switch mechanism

**Test Steps:**
1. Build with default features → iced editor compiled
2. Build with `--no-default-features --features win32-editor` → Win32 editor compiled
3. Runtime: spawn Win32 editor → verify periodic table renders
4. Runtime: spawn iced editor → verify periodic table renders
5. Switch between editors at runtime (if supported) → verify clean transition

**Expected Results:**
- Both editors compile independently
- Win32 editor functional as fallback
- No compile errors when either feature selected

**Verification:**
- Build test: `cargo build --release` and `cargo build --release --no-default-features --features win32-editor`
- Integration test: `test_win32_fallback` (if runtime switch exists)

**Automation:** CI builds both feature combinations

---

## TS-012: Code Quality & Build

**Objective:** Verify code quality standards met

**Test Steps:**
1. `cargo build --release` (Windows MSVC)
2. `cargo build --release` (Linux GNU)
3. `cargo clippy --all-targets --all-features -- -D warnings`
4. `cargo fmt --check`
5. Verify no `unsafe` in `src/plugin/editor_iced.rs` or `src/ui/`
6. Verify module structure matches specification
7. Verify Cargo.toml has iced features: `wgpu`, `multi-window`, `core`

**Expected Results:**
- Both platform builds succeed
- Clippy clean (zero warnings)
- Fmt clean
- No unsafe in editor/UI code (except FFI boundaries in nice-plug)
- Module structure correct
- iced features enabled

**Verification:**
- CI pipeline runs all checks
- Local verification before PR

**Automation:** CI pipeline (GitHub Actions)

---

## TS-013: Test Coverage Verification

**Objective:** Verify all test types pass and cover requirements

**Test Steps:**
1. Run all unit tests: `cargo test --lib editor_iced` and `cargo test --lib ui`
2. Run integration tests: `cargo test --features headless --test headless_host editor`
3. Run benchmarks: `cargo bench ui_render` (if applicable)
4. Verify test count ≥ 15 (unit + integration)
5. Verify all 13 ACs have at least one test

**Expected Results:**
- All tests pass (green)
- Coverage: editor spawn, parenting, param sync (6 params), screen routing, threading, fallback, regression
- Benchmarks recorded (if criterion configured)

**Verification:**
- Test summary in CI logs
- QA report includes test matrix

**Automation:** `cargo test --all` + `cargo bench`

---

## Test Execution Summary

| Phase | Command | Expected Duration |
|-------|---------|-------------------|
| Unit Tests | `cargo test editor_iced` + `cargo test ui` | ~60s |
| Integration Tests | `cargo test --features headless --test headless_host editor` | ~90s |
| Regression (Task 010) | `cargo test --features headless periodic_table` | ~60s |
| Benchmarks | `cargo bench ui_render` | ~120s |
| Static Checks | `cargo clippy && cargo fmt --check` | ~60s |
| Manual (FL Studio) | FL Studio open/close × 20 | ~10 min |

---

## Evidence Collection for QA Report

| Test | Evidence Format | Location |
|------|-----------------|----------|
| TS-001 | Integration test log + FL Studio manual log | `target/test-results/`, `reports/manual/` |
| TS-002 | Unit/integration test log + screenshot | `target/test-results/`, `reports/screenshots/` |
| TS-003 | Integration test log | `target/test-results/` |
| TS-004 | Integration test log (4 macros) | `target/test-results/` |
| TS-005 | Integration test log | `target/test-results/` |
| TS-006 | Full Task 010 test suite results | `target/test-results/` |
| TS-007 | Unit test log | `target/test-results/` |
| TS-008 | Integration test log + thread timing | `target/test-results/` |
| TS-009 | Unit test log (mocked failure) | `target/test-results/` |
| TS-010 | Integration test log (6 params) | `target/test-results/` |
| TS-011 | Build logs (both feature sets) | CI logs |
| TS-012 | CI logs (build, clippy, fmt) | GitHub Actions |
| TS-013 | Test summary + coverage report | `reports/test-summary.md` |

---

## Pass/Fail Criteria

**Task 131 PASSES if:**
- All 13 test scenarios PASS
- All 13 acceptance criteria (AC-001 through AC-013) satisfied
- CI pipeline green on Windows MSVC + Linux GNU
- No critical/severe defects
- FL Studio manual verification: 20 open/close cycles stable
- Task 010 regression: all 16 test scenarios still PASS

**Task 131 FAILS if:**
- Any P0 test scenario FAILS
- Any AC-001 through AC-013 not satisfied
- CI pipeline fails
- Critical defect found (crash, host instability, audio thread block, wrong parameter sync)
- FL Studio crashes or destabilizes
- Task 010 regression: any P0 test fails

---

## Related Documents

- **User Stories:** `specs/task-131-iced-ui-migration/user-stories.md`
- **Acceptance Criteria:** `specs/task-131-iced-ui-migration/acceptance-criteria.md`
- **Source Issue:** GitHub #131
- **Reference Data:** `docs/elements.md`
- **Dependencies:** Task 003 (Parameter System), Task 008 (Property-to-DSP Mapping), Task 010 (Periodic Table View)