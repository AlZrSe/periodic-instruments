# Acceptance Criteria — Task 003: Parameter System and DAW Automation

## Overview
Each criterion is traceable to a User Story (US-XXX) and must be verifiable by QA with objective evidence (code inspection, headless test output, DAW screenshots, benchmark logs). Criteria already satisfied by Task 002 are marked **[VERIFIED IN TASK 002]**; new criteria require implementation + verification.

---

## AC-001: Six-Parameter Set with Master Gain
**Traceability:** US-001 (Master Gain Parameter)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-001.1 | Parameter count = 6 (Master Gain + Element Selector + 4 macros) | Code inspection + headless test | `params.rs` struct + TS-H07.1: "Parameter count: 6" |
| AC-001.2 | Param 0: Master Gain — FloatParam, range 0.0–2.0, default 1.0, label "Master Gain", unit "dB" | Code inspection + headless test | `params.rs` + TS-H07.2 shows min=0, max=2, default=1 |
| AC-001.3 | Param 1: Element Selector — EnumParam (or IntParam with 94 discrete steps), labels "1 H"…"94 Pu", default 1 | Code inspection + headless test | `params.rs` + TS-H07.3 shows 94 steps, labels |
| AC-001.4 | Param 2: Mass — FloatParam 0.0–1.0, default 0.5, label "Mass" | Code inspection + headless test | `params.rs` + TS-H07.4 |
| AC-001.5 | Param 3: Reactivity — FloatParam 0.0–1.0, default 0.5, label "Reactivity" | Code inspection + headless test | `params.rs` + TS-H07.5 |
| AC-001.6 | Param 4: State — FloatParam 0.0–1.0, default 0.5, label "State" | Code inspection + headless test | `params.rs` + TS-H07.6 |
| AC-001.7 | Param 5: Radiance — FloatParam 0.0–1.0, default 0.5, label "Radiance" | Code inspection + headless test | `params.rs` + TS-H07.7 |
| AC-001.8 | All 6 parameters: `AUTOMATABLE | CAN_RAMP` flags set | Code inspection | `FloatParam::new().automatable(true).can_ramp(true)` |
| AC-001.9 | Parameter indices shifted: Master Gain=0, Element=1, Mass=2, Reactivity=3, State=4, Radiance=5 | Code inspection | `ParameterId` enum matches above |

---

## AC-002: Element Selector as Enum Parameter with Labels
**Traceability:** US-002 (Element Selector as Enum)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-002.1 | Element Selector uses `EnumParam` (or nice-plug equivalent supporting discrete labels) | Code inspection | `parameters.rs` shows `EnumParam` usage |
| AC-002.2 | 94 discrete values with labels: index 0="1 H", 1="2 He", … 93="94 Pu" | Headless test + DAW verification | TS-H07.3 shows step_count=94; DAW automation lane shows labels |
| AC-002.3 | Default value = index 0 (Hydrogen) | Headless test | TS-H08.1: default normalized = 0/93 |
| AC-002.4 | Normalized automation 0.0–1.0 maps correctly to 94 steps (quantized) | Headless test | TS-H08.9: fractional inputs snap to nearest integer |
| AC-002.5 | DAW displays element names/symbols in automation lane, not raw integers | DAW test (Reaper/Bitwig) | Screenshot of automation lane showing "1 H", "79 Au", etc. |

---

## AC-003: Smoothed Parameter Reads on Audio Thread
**Traceability:** US-003 (Smoothed Parameter Reads)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-003.1 | `SmoothedParam` struct (or equivalent) implemented for continuous params (Master Gain, 4 macros) | Code inspection | `processor.rs` or `parameters.rs` shows smoothing implementation |
| AC-003.2 | One-pole smoothing with configurable time constant (default ~10 ms) | Code inspection | Smoothing coefficient calculation: `coeff = exp(-1.0 / (time_constant * sample_rate))` |
| AC-003.3 | Coefficients precomputed in `setupProcessing()` / `initialize()`; stored in processor state | Code inspection | No math in `process()`; `smoothed_coeff` field in processor |
| AC-003.4 | Zero allocations on audio thread (no `Vec`, `Box`, `format!` in smoothing) | Code inspection + clippy | `cargo clippy` clean; `allocation_free` lints pass |
| AC-003.5 | Audio thread reads smoothed value via `smoothed.next(target)` per block (or per sample) | Code inspection | `processor.rs` `process()` calls `gain_smoothed.next(target_gain)` |
| AC-003.6 | Element Selector (discrete) reads current value directly — no smoothing | Code inspection | `element_selector` accessed via atomic load, not `SmoothedParam` |
| AC-003.7 | Smoothing converges: step from 0→1 reaches 99% within ~5× time constant | Unit test | Test: `smoothed.next(1.0)` × N blocks → value > 0.99 at N ≈ 5×TC |
| AC-003.8 | Sample rate change updates smoothing coefficients correctly | Headless test | TS-H05 (sample rates) + parameter automation at each rate |

---

## AC-004: Parameter Change Notifications via Lock-Free Queue
**Traceability:** US-004 (Parameter Change Notifications)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-004.1 | Lock-free queue implemented (e.g., `crossbeam::channel::bounded(32)`) for param events | Code inspection | `processor.rs` or `parameters.rs` shows queue field + sender/receiver |
| AC-004.2 | Event types: `ParameterChanged { index, value }` and `ElementChanged { old, new }` | Code inspection | Enum `ParamEvent` with variants |
| AC-004.3 | UI/automation thread sends via `try_send()` (non-blocking, drops if full) | Code inspection | `sender.try_send(event).ok()` or similar |
| AC-004.4 | Audio thread drains queue at start of `process()` via `try_recv()` loop | Code inspection | `while let Ok(event) = receiver.try_recv() { handle(event) }` |
| AC-004.5 | Element Selector changes trigger `ElementChanged` event with old/new values | Code inspection + headless test | Parameter setter for index 1 sends `ElementChanged` |
| AC-004.6 | Queue capacity ≥ 32; no panic on overflow (silent drop acceptable) | Code inspection | `bounded(32)` or larger |
| AC-004.7 | No mutex/lock on audio thread path | Code inspection + clippy | `cargo clippy` — no `Mutex`/`RwLock` in `process()` |

---

## AC-005: Comprehensive Parameter Range Validation and Clamping
**Traceability:** US-005 (Range Validation)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-005.1 | Master Gain: input clamped to [0.0, 2.0]; NaN/Inf → 1.0 | Headless test (TS-H08 extended) | Set 2.5 → readback 2.0; set NaN → readback 1.0 |
| AC-005.2 | Macros (Mass, Reactivity, State, Radiance): clamped to [0.0, 1.0]; NaN/Inf → 0.5 | Headless test | Set 1.5 → 1.0; set -0.5 → 0.0; set Inf → 0.5 |
| AC-005.3 | Element Selector: clamped to [1, 94] integer; NaN/Inf → 1 | Headless test | Set 95 → 94; set 0 → 1; set NaN → 1 |
| AC-005.4 | Validation in both `PeriodicInstrumentsParams` setters and `ParameterValues::set_parameter()` | Code inspection | Both paths clamp/validate |
| AC-005.5 | Debug assertions for invalid inputs in debug builds; silent clamping in release | Code inspection | `debug_assert!` + `clamp()` in release |

---

## AC-006: Clean DSP API Boundary
**Traceability:** US-006 (DSP Engine Integration Ready)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-006.1 | Processor exposes `get_smoothed_gain() -> f32`, `get_smoothed_macros() -> [f32; 4]`, `get_element() -> u8` | Code inspection | `processor.rs` public methods |
| AC-006.2 | DSP code never accesses `Arc<ParameterValues>` directly | Code inspection | `processor.rs` `process()` uses only smoothed getters |
| AC-006.3 | Parameter change queue drained in `process()`; engine notified via callback/trait | Code inspection | `drain_param_events(&mut engine)` or similar |
| AC-006.4 | Parameter→DSP mapping documented (links to `docs/elements.md` metaphor table) | Documentation | `README.md` or `docs/parameters.md` updated |

---

## AC-007: Headless Test Coverage for New Features
**Traceability:** US-001 through US-006 (Verification)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-007.1 | Headless tests extended for 6-parameter enumeration (TS-H07 updated) | Headless test run | JUnit XML: TS-H07.1–7.7 all pass |
| AC-007.2 | Headless tests for smoothed parameter convergence (new TS-H14) | Headless test run | JUnit XML: TS-H14.1–14.3 pass |
| AC-007.3 | Headless tests for parameter change queue (new TS-H15) | Headless test run | JUnit XML: TS-H15.1–15.3 pass |
| AC-007.4 | Headless tests for range validation/clamping (TS-H08 extended) | Headless test run | JUnit XML: TS-H08.7–8.12 pass |
| AC-007.5 | All existing headless tests (TS-H03–H13) still pass | Headless test run | JUnit XML: full suite green |

---

## AC-008: DAW Integration Verification
**Traceability:** US-001, US-002, US-003 (DAW Automation)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-008.1 | All 6 parameters visible and automatable in Reaper | DAW test | Screenshot: automation lanes for all 6 params |
| AC-008.2 | All 6 parameters visible and automatable in Bitwig | DAW test | Screenshot: automation lanes for all 6 params |
| AC-008.3 | Element Selector shows element names (H, He, Li… Pu) in automation lane | DAW test | Screenshot: lane shows "1 H", "79 Au", not "1", "79" |
| AC-008.4 | Master Gain automation (0→2→0) produces smooth gain change, no zipper noise | DAW test + audio render | Rendered audio: no clicks; gain curve smooth |
| AC-008.5 | Macro automation (simultaneous 4 params) works without glitches | DAW test | Automation recording plays back correctly |
| AC-008.6 | MIDI learn works for all 6 parameters | DAW test | Video: CC mapped to each param responds |
| AC-008.7 | Project save/load restores all 6 parameter values | DAW test | Before/after screenshots match |

---

## Non-Functional Acceptance Criteria

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| NF-AC-001 | `cargo build --release` succeeds on Windows MSVC and Linux GNU | CI + local build | Build logs |
| NF-AC-002 | `cargo clippy --all-targets --all-features -- -D warnings` passes | Command execution | Clippy output |
| NF-AC-003 | `cargo fmt --check` passes | Command execution | fmt output |
| NF-AC-004 | Zero `unsafe` outside VST3 FFI boundaries | Code inspection | `grep -r unsafe src/` |
| NF-AC-005 | Process callback CPU < 1% at 48kHz/512 (including smoothing) | Benchmark (TS-012) | Benchmark log: ms/block |
| NF-AC-006 | Smoothing cost per voice per block < 0.01% CPU (profiled) | Profiler (heaptrack/dhat) | Profile report |
| NF-AC-007 | Plugin version 0.1.0 consistent in Cargo.toml, metadata, bundle | File inspection | All locations show 0.1.0 |

---

## Definition of Done (Task 003)

All AC-XXX and NF-AC-XXX criteria **must pass** for QA to mark this task as verified. PM acceptance review follows QA verification.

### QA Sign-off Checklist
- [ ] All headless test scenarios (TS-H03 through TS-H15) pass → JUnit XML green
- [ ] Build passes on Windows MSVC and Linux GNU (CI)
- [ ] Clippy clean, fmt clean
- [ ] Performance: process callback < 1% CPU at 48k/512 (with smoothing)
- [ ] Plugin loads in ≥2 DAWs (Reaper + Bitwig minimum)
- [ ] All 6 parameters visible, automatable, MIDI learn works
- [ ] Element Selector shows element names in DAW automation lane
- [ ] Master Gain automation smooth (no zipper noise)
- [ ] Parameter change queue tested under load (concurrent automation)
- [ ] No memory leaks in 20× load/unload cycles (valgrind/Dr. Memory)
- [ ] PM acceptance review complete