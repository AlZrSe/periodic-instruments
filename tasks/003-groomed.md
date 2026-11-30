# Task 003: Parameter System and DAW Automation — Groomed Specification

## Status: GROOMED — Ready for SWE Implementation

**Groomed by:** Product Manager  
**Date:** 2026-11-30  
**Source Issue:** #3 (MVP-03: Parameter system and DAW automation)  
**Dependency:** Task 002 (DONE ✅ — QA verified, headless tests pass, DAW integration confirmed)

---

## Summary

Task 002 delivered a working VST3 plugin with 5 parameters (Element Selector + 4 macros), headless test coverage, and verified DAW integration. Task 003 extends this to the **full MVP-03 parameter system** by adding:

1. **Master Gain parameter** (index 0, range 0.0–2.0, default 1.0) — shifts existing indices by +1
2. **Element Selector as EnumParam** with 94 labeled steps ("1 H"…"94 Pu") for DAW usability
3. **Smoothed parameter reads** on audio thread via one-pole filtering (precomputed coefficients, zero allocations)
4. **Lock-free parameter change queue** for engine notifications (`ParameterChanged`, `ElementChanged`)
5. **Comprehensive range validation/clamping** for all 6 parameters (NaN/Inf handling)
6. **Clean DSP API boundary** — processor exposes typed getters, no direct `Arc<ParameterValues>` exposure

---

## Specification Documents Created

| Document | Path |
|----------|------|
| User Stories | `specs/task-003-parameter-system/user-stories.md` |
| Acceptance Criteria | `specs/task-003-parameter-system/acceptance-criteria.md` |
| Test Scenarios | `specs/task-003-parameter-system/test-scenarios.md` |

All documents follow the template format established in Tasks 001/002.

---

## Gap Analysis: Current Implementation vs. Issue #3 Requirements

| Requirement (Issue #3) | Current (Task 002) | Gap | Resolution |
|------------------------|-------------------|-----|------------|
| **6 params**: MasterGain, ElementId, Mass, Reactivity, State, Radiance | 5 params: Element Selector (1–94), Mass, Reactivity, State, Radiance | **Missing MasterGain** | Add as param 0, shift others |
| **Parameter types**: `FloatParam`, `IntParam`, `EnumParam` | `IntParam` (Element), `FloatParam` (macros) | Element should be `EnumParam` | Use nice-plug `EnumParam` with 94 labels |
| **Smoothed params** for audio thread (SmoothedParam/one-pole) | Direct atomic reads, no smoothing | **Missing smoothing** | Implement `SmoothedParam` wrapper |
| **Param change callbacks** (lock-free queue) | Shared `Arc<ParameterValues>` only | **Missing queue** | Add `crossbeam::channel` bounded queue |
| **Range validation**: gain 0..2, macros 0..1, element 1..94 | Macros 0..1, element 1..94 | **Missing gain 0..2 + NaN/Inf clamping** | Extend validation in setters |
| **Thread safety**: no mutex on audio thread, atomic/lock-free | `Arc<Params>` + atomics | Need to ensure smoothing + queue are lock-free | Precompute coeffs; `try_send`/`try_recv` |

---

## SWE Work Items

### Phase 1: Parameter Definitions (`src/plugin/parameters.rs`)
- [ ] Add `Master Gain` as `FloatParam` at index 0 (range 0.0–2.0, default 1.0, label "Master Gain", unit "dB")
- [ ] Change `Element Selector` from `IntParam` to `EnumParam` with 94 labels ("1 H"…"94 Pu")
- [ ] Shift existing parameter indices: Mass=2, Reactivity=3, State=4, Radiance=5
- [ ] Update `ParameterId` enum and `PARAMETER_COUNT = 6`
- [ ] Update `ParameterValues` struct: add `master_gain: AtomicF32`, shift others
- [ ] Update `parameter_info()` function for 6 params with correct metadata
- [ ] Ensure all continuous params have `AUTOMATABLE | CAN_RAMP` flags

### Phase 2: Smoothed Parameter Implementation
- [ ] Create `SmoothedParam` struct (or use nice-plug equivalent) with:
  - `current: f32` — current smoothed value
  - `target: f32` — target value (updated from atomics)
  - `coeff: f32` — precomputed smoothing coefficient
  - `next(target: f32) -> f32` — one-pole step: `current + coeff * (target - current)`
- [ ] Add `SmoothedParam` fields to `PeriodicInstrumentsProcessor` for: Master Gain, Mass, Reactivity, State, Radiance (5 total)
- [ ] Precompute coefficients in `setupProcessing()` / `initialize()` based on sample rate
  - Default time constant: 10 ms → `coeff = 1.0 - exp(-1.0 / (0.01 * sample_rate))`
- [ ] In `process()`: read atomic target → call `smoothed.next(target)` → use smoothed value
- [ ] Element Selector: read directly from atomic (no smoothing)

### Phase 3: Lock-Free Parameter Change Queue
- [ ] Add `crossbeam-channel` to `Cargo.toml` dependencies
- [ ] Define `ParamEvent` enum:
  ```rust
  enum ParamEvent {
      ParameterChanged { index: usize, value: f32 },
      ElementChanged { old: u8, new: u8 },
  }
  ```
- [ ] Add `sender: crossbeam::channel::Sender<ParamEvent>` to `PeriodicInstrumentsPlugin` (UI thread)
- [ ] Add `receiver: crossbeam::channel::Receiver<ParamEvent>` to `PeriodicInstrumentsProcessor` (audio thread)
- [ ] In `PeriodicInstrumentsParams` setters (or parameter change callback): `sender.try_send(event).ok()`
- [ ] In `process()`: drain queue at start:
  ```rust
  while let Ok(event) = receiver.try_recv() {
      match event {
          ParamEvent::ParameterChanged { index, value } => { /* notify engine */ }
          ParamEvent::ElementChanged { old, new } => { /* notify engine reconfig */ }
      }
  }
  ```
- [ ] Queue capacity: 32 (bounded)

### Phase 4: Range Validation & Clamping
- [ ] Extend `ParameterValues::set_parameter()` with clamping:
  - Index 0 (Master Gain): `value.clamp(0.0, 2.0)`, NaN/Inf → 1.0
  - Indices 2–5 (Macros): `value.clamp(0.0, 1.0)`, NaN/Inf → 0.5
  - Index 1 (Element): `((value * 93.0).round().clamp(0.0, 93.0) as u8 + 1)`, NaN/Inf → 1
- [ ] Add `debug_assert!` for invalid inputs in debug builds
- [ ] Ensure `PeriodicInstrumentsParams` FloatParam/EnumParam ranges match

### Phase 5: Clean DSP API Boundary
- [ ] Add to `PeriodicInstrumentsProcessor`:
  - `fn smoothed_gain(&self) -> f32`
  - `fn smoothed_macros(&self) -> [f32; 4]`
  - `fn current_element(&self) -> u8`
- [ ] Remove direct `Arc<ParameterValues>` exposure from processor public API
- [ ] Document parameter→DSP mapping (link to `docs/elements.md` metaphor table)

### Phase 6: Headless Test Extensions
- [ ] Update `tests/headless_host.rs` for 6-parameter enumeration (TS-H07)
- [ ] Add TS-H14: Smoothing convergence tests (step response, ramp tracking, sample rate coeff update)
- [ ] Add TS-H15: Parameter change queue tests (event queuing, drain, overflow, no locks)
- [ ] Extend TS-H08: Clamping tests for Master Gain + NaN/Inf
- [ ] Verify all existing TS-H03–H13 still pass

### Phase 7: Build & Code Quality
- [ ] `cargo build --release` on Windows MSVC
- [ ] `cargo build --release` on Linux GNU (CI)
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` clean
- [ ] `cargo fmt --check` clean
- [ ] Fix any new clippy warnings from smoothing/queue code

### Phase 8: Performance Verification
- [ ] Run process callback benchmark (TS-012.1): target < 1% CPU at 48k/512
- [ ] Profile smoothing cost per voice per block (TS-012.2): target < 0.01% CPU
- [ ] Run allocation profile: verify zero allocations in `process()`

### Phase 9: DAW Integration Testing (Manual — Min 2 DAWs)
- [ ] Reaper: load, verify 6 params, Element Selector labels, Master Gain automation smoothness, editor, save/load, bypass
- [ ] Bitwig Studio: same tests
- [ ] MIDI learn verification for all 6 params
- [ ] Collect screenshots/recordings as evidence

---

## QA Verification Plan

QA will execute the test scenarios in `specs/task-003-parameter-system/test-scenarios.md`:

1. **Automated (Headless):** TS-001 through TS-008 → JUnit XML evidence
2. **Manual (DAW):** TS-009 → Screenshots + recordings
3. **Build/CI:** TS-010 → CI logs
4. **Code Quality:** TS-011 → Tool outputs

**Pass Criteria:** All headless tests green + build passes both platforms + clippy/fmt clean + performance target met + ≥2 DAWs verified + Element Selector shows labels + Master Gain automation smooth + no memory leaks.

---

## PM Acceptance Criteria (Post-QA)

PM will perform final acceptance review verifying:
- [ ] Plugin solves the user problem: "6 params visible in DAW, smooth automation, element names shown, engine notified of changes"
- [ ] No regressions from Task 002 (all previous ACs still pass)
- [ ] All user stories (US-001 through US-006) satisfied
- [ ] Documentation (README, `docs/elements.md`) updated if any user-facing changes
- [ ] Parameter→DSP mapping documented for Task 004 DSP developers
- [ ] Ready for merge to `main` via PR

---

## Branch Strategy

- **Feature branch:** `task/003-parameter-system` (created from `main`)
- **SWE commits to feature branch only** — never directly to `main`
- **Merge to `main` only via PR** after:
  1. All CI checks pass
  2. QA verification complete
  3. PM acceptance review complete

---

## Related Issues/Tasks

- **Depends on:** Task 002 (DONE ✅)
- **Blocks:** Task 004 (DSP Core — needs smoothed params + change notifications), Task 005 (Elements), Task 006 (FX)
- **Integration testing:** Task 020 (Pluginval + DAW integration matrix)

---

## Notes for SWE

1. **Parameter index shift is breaking** — update all references: `ParameterId` enum, `ParameterValues` methods, headless tests, processor, DAW automation expectations.
2. **Nice-plug `EnumParam`**: Check `nice_plug::prelude::EnumParam` API. If not available, `IntParam` with `step_count=94` and custom label provider is acceptable — but `EnumParam` is preferred for DAW label support.
3. **Smoothing coefficient formula**: `coeff = 1.0 - (-1.0 / (time_constant * sample_rate)).exp()` — precompute once per sample rate change. Default `time_constant = 0.01` (10 ms).
4. **Queue sizing**: 32 events is sufficient for burst automation. If drops occur under extreme load, increase to 64.
5. **ElementChanged event**: Critical for Task 004 — engine must reconfigure voice/oscillator when element changes. Include both old and new values.
6. **No `Arc<ParameterValues>` in DSP**: Processor should own smoothing state; DSP gets values via getters. This decouples parameter plumbing from synthesis.
7. **Headless tests are your friend** — run `cargo test --features headless --test headless_host` after each phase.
8. **Performance target is tight** for 64 voices × 5 smoothed params. Profile early. One-pole smoothing is ~5 FLOPs/param/block — negligible, but verify.
9. **DAW testing is manual but required**. At minimum Reaper + Bitwig. Document versions.

---

## Definition of Done (Task 003)

- [ ] All 6 parameters defined with correct ranges, labels, flags
- [ ] Element Selector shows element names ("1 H"…"94 Pu") in DAW automation lane
- [ ] Master Gain parameter (0.0–2.0) works and automates smoothly
- [ ] Smoothed parameter reads implemented for 5 continuous params (precomputed coeffs, zero allocations)
- [ ] Smoothing converges within expected time constant (verified by TS-H14)
- [ ] Lock-free parameter change queue operational (ParameterChanged + ElementChanged events)
- [ ] Queue drained in `process()` without locks; overflow handled gracefully
- [ ] All range validation/clamping works (including NaN/Inf)
- [ ] Clean DSP API: `smoothed_gain()`, `smoothed_macros()`, `current_element()`
- [ ] All headless tests pass (TS-H03 through TS-H15) → JUnit XML green
- [ ] Build passes Windows MSVC + Linux GNU
- [ ] Clippy clean, fmt clean
- [ ] Performance: process callback < 1% CPU at 48k/512; smoothing < 0.01% CPU/voice/block
- [ ] Plugin loads in ≥2 DAWs (Reaper + Bitwig)
- [ ] All 6 parameters visible, automatable, MIDI learn works
- [ ] Element Selector shows element names (not raw integers)
- [ ] Master Gain automation smooth (no zipper noise)
- [ ] No memory leaks (20× load/unload)
- [ ] PM acceptance review complete

**Then:** Orchestrator merges `task/003-parameter-system` → `main` via PR, closes GitHub Issue #3.

---

*Grooming complete. Ready for SWE phase.*