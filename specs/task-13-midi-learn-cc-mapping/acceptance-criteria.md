# Acceptance Criteria — Task 013: MIDI Learn and CC Mapping

## Overview
Each criterion is traceable to a User Story (US-XXX) and must be verifiable by QA with objective evidence (code inspection, headless test output, DAW screenshots, benchmark logs).

---

## AC-001: Learn Mode Toggle
**Traceability:** US-001 (MIDI Learn Mode Toggle)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-001.1 | Per-parameter learn mode: each of 6 parameters has independent learn state | Code inspection + headless test | `MidiLearnState` struct with `learn_active: [bool; 6]` |
| AC-001.2 | Only one parameter can be in learn mode at a time (mutual exclusion) | Headless test | TS-H16.2: activating learn on param 1 deactivates param 0 |
| AC-001.3 | Learn mode captures next valid CC (controller 0–127, channel 0–15) | Headless test | TS-H16.3: send CC 74 → binding created for that param |
| AC-001.4 | Learn mode auto-exits after capture | Headless test | TS-H16.4: `learn_active` false after binding |
| AC-001.5 | Learn mode cancellable (click again / Escape) | Headless test + UI test | TS-H16.5: learn_active returns to false, no binding created |
| AC-001.6 | Learn button exposed via parameter extension or UI-only state | Code inspection | UI parameter extension or separate learn state in processor |

---

## AC-002: CC to Parameter Binding Storage
**Traceability:** US-002 (CC to Parameter Binding Storage)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-002.1 | Binding struct: `channel: u8 (0–15), controller: u8 (0–127), param_index: usize (0–5)` | Code inspection | `MidiCCBinding` struct in `parameters.rs` or `processor.rs` |
| AC-002.2 | Max 128 bindings (16 channels × 128 controllers) — stored as fixed array or HashMap | Code inspection | `MidiLearnBindings` with storage for all bindings |
| AC-002.3 | Multiple CCs can map to same parameter (many-to-one) | Headless test | TS-H17.1: CC 1 and CC 74 both bound to Master Gain |
| AC-002.4 | One CC maps to at most one parameter (one-to-one) | Headless test | TS-H17.2: binding CC 1 to Mass overwrites CC 1 → Gain |
| AC-002.5 | Clear/unlearn removes specific binding | Headless test | TS-H17.3: `clear_binding(param_idx)` removes binding |
| AC-002.6 | Clear All removes all bindings | Headless test | TS-H17.4: `clear_all_bindings()` empties storage |

---

## AC-003: CC Value Application with Smoothing
**Traceability:** US-003 (CC Value Application with Smoothing)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-003.1 | CC value 0–127 normalized to 0.0–1.0, scaled to parameter range | Code inspection + headless test | TS-H18.1: CC 64 → Master Gain 1.0 (normalized 0.5) |
| AC-003.2 | Master Gain: CC 0–127 → linear gain 0.0–2.0 | Headless test | TS-H18.2: CC 127 → gain 2.0; CC 0 → gain 0.0 |
| AC-003.3 | Element Selector: CC 0–127 → discrete 1–94 (quantized) | Headless test | TS-H18.3: CC 0→H, CC 63→~47, CC 127→Pu |
| AC-003.4 | Macro knobs: CC 0–127 → 0.0–1.0 | Headless test | TS-H18.4: CC 100 → macro ~0.787 |
| AC-003.5 | Smoothing applied via existing `SmoothedParam` infrastructure (Task 003) | Code inspection | `processor.rs` uses same smoothers for CC-driven params |
| AC-003.6 | Smoothing time constant configurable, default ~10 ms | Code inspection | `SmoothingStyle::Linear(0.01)` or similar |
| AC-003.7 | Audio thread reads smoothed CC values — no zipper noise | DAW test + audio render | TS-009.5: CC sweep renders smooth, no clicks |

---

## AC-004: MIDI Learn UI Integration
**Traceability:** US-004 (MIDI Learn UI Integration)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-004.1 | Learn button per parameter in UI (6 buttons total) | UI inspection | VSTGUI editor shows "Learn" next to each knob |
| AC-004.2 | Binding display shows assigned CC (e.g., "CC 1 Mod Wheel") | UI inspection | Label updates after learn capture |
| AC-004.3 | Clear button per parameter removes its binding | UI test | Click Clear → binding removed, display updates |
| AC-004.4 | Clear All button removes all bindings | UI test | Click Clear All → all bindings removed |
| AC-004.5 | Learn mode visual indicator (pulsing / "Listening...") | UI test | Button changes state when learn active |
| AC-004.6 | Current CC value display when bound (read-only) | UI test | Knob shows incoming CC value in real-time |

---

## AC-005: MIDI Channel Handling and Validation
**Traceability:** US-005 (MIDI Channel Handling)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-005.1 | MIDI channel validated: 0–15 accepted, 16+ rejected | Headless test | TS-H19.1: CC on ch 16 ignored |
| AC-005.2 | Controller number validated: 0–127 accepted, 128+ rejected | Headless test | TS-H19.2: CC 128 ignored |
| AC-005.3 | Reserved controllers (0, 32, 38, 121–127) allowed but documented | Code inspection + docs | `docs/midi_learn.md` lists reserved CCs |
| AC-005.4 | Learn captures channel of incoming message (channel-specific binding) | Headless test | TS-H19.3: learn on ch 2 → binding ch=2 |
| AC-005.5 | Binding matches specific channel OR omni (configurable) | Headless test | TS-H19.4: omni binding responds to all channels |

---

## AC-006: Parameter Update Thread Safety
**Traceability:** US-006 (Thread Safety)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-006.1 | CC values stored in atomic/lock-free structure readable by audio thread | Code inspection | `AtomicU8` or `AtomicF32` per binding in `ParameterValues` |
| AC-006.2 | Audio thread reads CC atomics in `process()` before render — no locks | Code inspection + clippy | No `Mutex`/`RwLock` in `process()` CC path |
| AC-006.3 | Host thread (UI) writes binding config; audio thread reads snapshot | Code inspection | Binding config `Arc<Mutex<MidiLearnBindings>>` for UI, snapshot for audio |
| AC-006.4 | Binding lookup O(1) — fixed array indexed by (channel × 128 + controller) | Code inspection | `[Option<ParamIndex>; 2048]` or similar |

---

## AC-007: MIDI Learn State in Preset/State Serialization
**Traceability:** US-007 (State Serialization)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-007.1 | `Patch` struct extended with `midi_learn_bindings` field | Code inspection | `patch.rs` includes `Vec<MidiCCBinding>` or fixed array |
| AC-007.2 | VST3 `getComponentState` serializes bindings | Headless test | TS-H20.1: state chunk non-empty with bindings |
| AC-007.3 | VST3 `setComponentState` restores bindings | Headless test | TS-H20.2: restored bindings match saved |
| AC-007.4 | JSON preset serialization includes bindings | Headless test | TS-H20.3: JSON round-trip preserves bindings |
| AC-007.5 | Old presets without MIDI learn data load gracefully (defaults) | Headless test | TS-H20.4: factory presets load without bindings |

---

## AC-008: Headless Test Coverage for MIDI Learn
**Traceability:** US-001 through US-007 (Verification)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-008.1 | Headless tests for learn mode activation/capture/cancel (TS-H16) | Headless test run | JUnit XML: TS-H16.1–16.5 pass |
| AC-008.2 | Headless tests for binding storage/clear (TS-H17) | Headless test run | JUnit XML: TS-H17.1–17.4 pass |
| AC-008.3 | Headless tests for CC value scaling/smoothing (TS-H18) | Headless test run | JUnit XML: TS-H18.1–18.5 pass |
| AC-008.4 | Headless tests for channel/CC validation (TS-H19) | Headless test run | JUnit XML: TS-H19.1–19.4 pass |
| AC-008.5 | Headless tests for state save/restore with bindings (TS-H20) | Headless test run | JUnit XML: TS-H20.1–20.4 pass |
| AC-008.6 | All existing headless tests (TS-H03–H15) still pass | Headless test run | JUnit XML: full suite green |

---

## AC-009: DAW Integration Verification
**Traceability:** US-001, US-003, US-004, US-007 (DAW Integration)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-009.1 | Learn mode works in Reaper: click Learn → move controller → binding created | DAW test (Reaper) | Screen recording |
| AC-009.2 | Learn mode works in Bitwig: same flow | DAW test (Bitwig) | Screen recording |
| AC-009.3 | CC control smooth in both DAWs (no zipper noise) | DAW test + audio render | Rendered audio analysis |
| AC-009.4 | Project save/load restores MIDI learn bindings | DAW test | Before/after binding list matches |
| AC-009.5 | Preset save/load (factory/user) includes bindings | DAW test | User preset with bindings loads correctly |
| AC-009.6 | Clear/Unlearn works from UI in DAW | DAW test | Click Clear → binding removed |

---

## Non-Functional Acceptance Criteria

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| NF-AC-001 | `cargo build --release` succeeds on Windows MSVC and Linux GNU | CI + local build | Build logs |
| NF-AC-002 | `cargo clippy --all-targets --all-features -- -D warnings` passes | Command execution | Clippy output |
| NF-AC-003 | `cargo fmt --check` passes | Command execution | fmt output |
| NF-AC-004 | Zero `unsafe` outside VST3 FFI boundaries | Code inspection | `grep -r unsafe src/` |
| NF-AC-005 | Process callback CPU < 1% at 48kHz/512 (including CC handling) | Benchmark (TS-010) | Benchmark log: ms/block |
| NF-AC-006 | MIDI CC processing cost < 0.01% CPU per block | Profiler | Profile report |
| NF-AC-007 | Plugin version consistent in Cargo.toml, metadata, bundle | File inspection | All locations show same version |

---

## Definition of Done (Task 013)

All AC-XXX and NF-AC-XXX criteria **must pass** for QA to mark this task as verified. PM acceptance review follows QA verification.

### QA Sign-off Checklist
- [ ] All headless test scenarios (TS-H16 through TS-H20 + regression TS-H03–H15) pass → JUnit XML green
- [ ] Build passes on Windows MSVC and Linux GNU (CI)
- [ ] Clippy clean, fmt clean
- [ ] Performance: process callback < 1% CPU at 48k/512 (with CC handling)
- [ ] Plugin loads in ≥2 DAWs (Reaper + Bitwig minimum)
- [ ] Learn mode works: click Learn → move controller → binding created
- [ ] CC control smooth (no zipper noise — verified by audio render)
- [ ] Project save/load restores all MIDI learn bindings
- [ ] Preset save/load (JSON + VST3) includes bindings
- [ ] Clear/Unlearn/Clear All work from UI
- [ ] No memory leaks in 20× load/unload cycles (valgrind/Dr. Memory)
- [ ] PM acceptance review complete