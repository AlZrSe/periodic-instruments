# User Stories — Task 003: Parameter System and DAW Automation

## Context
This task extends the parameter system from Tasks 001/002 to meet the full MVP-03 requirements. The current implementation has 5 parameters (Element Selector + 4 macros) with basic thread-safe atomic storage. Task 003 adds: **MasterGain parameter**, **smoothed parameter reads** for the audio thread, **parameter change notifications** via lock-free queue, and **comprehensive range validation**. This enables glitch-free automation, DAW integration, and prepares the parameter system for DSP engine integration in subsequent tasks.

---

## User Stories

### US-001: Master Gain Parameter for Output Level Control
**As a** plugin user / sound designer  
**I want** a Master Gain parameter (0.0–2.0, default 1.0 = 0 dB)  
**So that** I can control the overall output level of the instrument from the DAW, automate gain changes, and prevent clipping

**Details:**
- Parameter index 0 (shifting existing parameters by +1)
- Range: 0.0 (–∞ dB) to 2.0 (+6 dB), default 1.0 (0 dB)
- Label: "Master Gain", short label: "Gain", unit: "dB" (display conversion in UI)
- Continuous float with `CAN_RAMP` flag for smooth automation
- Must be automatable and support MIDI learn
- Value stored as linear gain (not dB) for DSP efficiency; UI converts for display

---

### US-002: Element Selector as Enum Parameter with 94 Discrete Steps
**As a** plugin user  
**I want** the Element Selector to be an enum-style parameter showing element names (H, He, Li… Pu) in the DAW  
**So that** I can select elements by name/symbol instead of atomic number, improving usability

**Details:**
- Change from `IntParam` to `EnumParam` (or equivalent nice-plug type supporting discrete labels)
- 94 values: indices 0–93 mapping to atomic numbers 1–94
- Each step has a label: "1 H", "2 He", "3 Li" … "94 Pu"
- Default: index 0 (Hydrogen)
- DAW automation lane shows element names, not just numbers
- Backward compatibility: normalized 0.0–1.0 still maps correctly for automation

---

### US-003: Smoothed Parameter Reads on Audio Thread (Zero Glitches)
**As an** audio engine developer  
**I want** all continuous parameters (Master Gain, Mass, Reactivity, State, Radiance) to be read via one-pole smoothing on the audio thread  
**So that** rapid automation changes don't cause zipper noise, clicks, or parameter discontinuities

**Details:**
- Implement `SmoothedParam` wrapper or manual one-pole filter per parameter
- Smoothing time constant: configurable, default ~10 ms (≈ 441 samples at 44.1 kHz)
- Precompute smoothing coefficients at sample rate changes (`setupProcessing`)
- Zero allocations on audio thread — coefficients stored in processor state
- Discrete parameter (Element Selector) reads current value directly (no smoothing)
- Audio thread reads `smoothed.next()` per block or per sample (block-level OK for macros)

---

### US-004: Parameter Change Notifications via Lock-Free Queue
**As an** audio engine developer  
**I want** parameter changes from the UI/automation thread to notify the DSP engine via a lock-free queue  
**So that** the engine can react to structural changes (e.g., element switch) without audio-thread locks or polling

**Details:**
- Use `crossbeam::channel::bounded` or `std::sync::mpsc` (non-blocking send) for parameter change events
- Event types: `ParameterChanged { index, value }`, `ElementChanged { old, new }`
- UI/automation thread: `try_send()` — never blocks, drops if full (non-critical)
- Audio thread: `try_recv()` in `process()` — processes all pending events before rendering
- Queue capacity: 32 events (sufficient for burst automation)
- Element Selector changes trigger `ElementChanged` for engine reconfiguration

---

### US-005: Comprehensive Parameter Range Validation and Clamping
**As a** plugin developer  
**I want** all parameter values validated and clamped at the host boundary  
**So that** NaN/Inf/out-of-range values from buggy hosts or automation cannot corrupt DSP state

**Details:**
- Master Gain: clamp to [0.0, 2.0], reject NaN/Inf → clamp to 1.0
- Macros (Mass, Reactivity, State, Radiance): clamp to [0.0, 1.0], reject NaN/Inf → clamp to 0.5
- Element Selector: clamp to [1, 94] (integer), reject NaN/Inf → clamp to 1
- Validation in `ParameterValues::set_parameter()` and `PeriodicInstrumentsParams` setters
- Debug assertions in development; silent clamping in release

---

### US-006: Parameter System Ready for DSP Engine Integration
**As a** DSP developer (Task 004+)  
**I want** the parameter system to provide clean, typed, smoothed parameter access  
**So that** I can implement synthesis engines without worrying about thread safety or parameter plumbing

**Details:**
- Processor exposes `get_smoothed_gain()`, `get_smoothed_macros()`, `get_element()` methods
- Returns `f32` values ready for direct DSP use (linear gain, 0–1 macros, 1–94 element)
- Parameter change queue drained at start of `process()`; engine notified via callback/trait
- No `Arc<ParameterValues>` exposure to DSP — clean API boundary
- Documentation of parameter→DSP mapping for each element (links to `docs/elements.md`)

---

## Non-Functional Requirements

| Requirement | Detail |
|-------------|--------|
| **Real-time safety** | Zero allocations in `process()`; no locks; smoothing coefficients precomputed |
| **Thread safety** | Host-thread writes via atomics/queue; audio-thread reads via smoothed values |
| **DAW compatibility** | All 6 parameters visible, automatable, MIDI-learnable in Reaper, Bitwig, Ableton, Cubase |
| **Parameter ramping** | `CAN_RAMP` flag on all continuous params; host interpolates for block-level automation |
| **State persistence** | Controller/component state save/restore includes all 6 parameters |
| **Performance** | Smoothing cost < 0.01% CPU per voice per block (precomputed coefficients) |
| **Build** | `cargo build --release` passes; clippy clean; fmt clean |

---

## Dependencies
- **Task 002 (DONE ✅)**: VST3 plugin skeleton, 5-parameter system, headless tests, DAW integration verified
- **Blocks**: Task 004 (DSP Core — needs smoothed params + change notifications), Task 005 (Elements), Task 006 (FX)

---

## Out of Scope for This Task
- Actual DSP engines (synthesis, effects) — Task 004+
- Per-element parameter mappings — Task 005
- UI controls for parameters (knobs, periodic table) — Task 007
- Preset browser / factory presets — Task 007
- MPE parameter extensions — Task 008
- Resource loading (samples, wavetables) — Task 009+

---

## Definition of Ready (for SWE)
- [ ] This spec is reviewed and approved
- [ ] Task 002 code review complete (all ACs verified)
- [ ] `crossbeam` or equivalent lock-free queue crate selected and added to `Cargo.toml`
- [ ] Nice-plug `EnumParam` capability confirmed for Element Selector
- [ ] Target DAWs for automation testing identified (min 2)