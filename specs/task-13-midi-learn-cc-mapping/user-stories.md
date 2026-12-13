# User Stories — Task 013: MIDI Learn and CC Mapping

## Context
This task implements MIDI learn functionality for mapping incoming MIDI CC messages to plugin parameters (Master Gain, Element Selector, and 4 Macro knobs). The feature must persist bindings in plugin state (save/restore with project/preset) and apply CC values to bound parameters with smoothing. This builds on the parameter system (Task 003), voice manager (Task 004), and patch state serialization (Task 011).

---

## User Stories

### US-001: MIDI Learn Mode Toggle
**As a** plugin user / sound designer  
**I want** a learn mode that captures the next incoming MIDI CC and binds it to a selected parameter  
**So that** I can quickly map my hardware controller to plugin parameters without menu diving

**Details:**
- Learn mode is a per-parameter state (not global) — user clicks "Learn" on a specific parameter
- When learn mode is active for a parameter, the **next valid CC message** (controller 0–127, channel 0–15) on any channel binds to that parameter
- Learn mode automatically exits after a binding is captured
- Visual indicator in UI when learn mode is active (e.g., "Listening..." or pulsing button)
- Cancel learn mode by clicking the learn button again or pressing Escape
- Only one parameter can be in learn mode at a time (exclusive)

---

### US-002: CC to Parameter Binding Storage
**As a** plugin user  
**I want** my CC-to-parameter bindings to persist across DAW project save/load and plugin preset changes  
**So that** my controller mappings survive session restarts

**Details:**
- Bindings stored in plugin state (VST3 `getComponentState` / `setComponentState`)
- Each binding maps: `MIDI Channel (0–15) + Controller Number (0–127) → Parameter Index (0–5)`
- Multiple CCs can map to the same parameter (many-to-one); one CC maps to one parameter (one-to-one)
- Maximum 128 bindings (one per controller per channel) — but practically limited by UI
- Binding data structure serialized as part of `Patch` struct (extends Task 011 state)
- Clear/unlearn removes specific binding; "Clear All" removes all bindings

---

### US-003: CC Value Application with Smoothing
**As a** plugin user  
**I want** incoming CC values (0–127) to smoothly control the bound parameter  
**So that** knob movements don't cause zipper noise or parameter jumps

**Details:**
- CC value 0–127 normalized to 0.0–1.0, then scaled to parameter's native range
- Master Gain: CC 0–127 → 0.0–2.0 (linear gain)
- Element Selector: CC 0–127 → discrete steps 1–94 (quantized)
- Macro knobs (Mass, Reactivity, State, Radiance): CC 0–127 → 0.0–1.0
- Use same smoothing infrastructure as parameter automation (Task 003) — one-pole filter, ~10 ms default
- Audio thread reads smoothed CC values via existing `SmoothedParam` mechanism
- CC updates applied at control rate (per block or per sample); no allocations

---

### US-004: MIDI Learn UI Integration
**As a** plugin user  
**I want** to manage MIDI learn bindings from the plugin UI  
**So that** I can see, edit, and clear mappings without using DAW-specific MIDI learn workflows

**Details:**
- Per-parameter "Learn" button in UI (next to each knob/control)
- Binding display: shows assigned CC (e.g., "CC 1 (Mod Wheel)" or "Ch 1 CC 74")
- "Clear" button per parameter to remove binding
- "Clear All" button to remove all bindings
- Learn mode indicator (visual feedback when listening)
- Read-only display of current CC value when bound (for verification)

---

### US-005: MIDI Channel Handling and Validation
**As a** plugin developer  
**I want** robust MIDI channel and controller validation  
**So that** malformed MIDI cannot corrupt state or cause crashes

**Details:**
- Validate MIDI channel: 0–15 (16 channels)
- Validate controller number: 0–127 (128 controllers)
- Ignore reserved controllers (CC 0, 32, 38, 121–127) — or allow with warning?
- Channel 0 = "Omni" (respond to all channels) or specific channel? Default: Omni (accept any channel)
- Per-binding channel specificity: binding can be "Ch 1 CC 1" or "Any Ch CC 1"
- For learn mode: capture channel of incoming message; binding is channel-specific by default

---

### US-006: Parameter Update Thread Safety
**As an** audio engine developer  
**I want** CC parameter updates to be thread-safe between MIDI input (host thread) and audio processing (audio thread)  
**So that** no data races or glitches occur

**Details:**
- MIDI CC events arrive on audio thread (via `process()` MIDI event buffer, Task 004)
- CC value updates stored in atomic/lock-free structure readable by audio thread
- Reuse existing `ParameterValues` atomic storage or extend with CC-specific atomics
- Parameter smoothing targets updated from atomic CC values in `process()` before render
- No mutex/lock on audio thread
- Host thread (UI) reads/writes binding configuration; audio thread only reads bindings snapshot

---

### US-007: MIDI Learn State in Preset/State Serialization
**As a** plugin user  
**I want** my MIDI learn bindings saved with presets and DAW projects  
**So that** I don't have to re-map controllers every session

**Details:**
- Extend `Patch` struct (Task 011) with `midi_learn_bindings` field
- Serialize to VST3 binary format (`getComponentState`/`setComponentState`)
- Also serialize to JSON for factory/user presets
- On load: restore bindings, update UI, apply to audio thread atomics
- Version migration: handle old presets without MIDI learn data gracefully

---

## Non-Functional Requirements

| Requirement | Detail |
|-------------|--------|
| **Real-time safety** | Zero allocations in `process()`; CC handling in existing MIDI event loop |
| **Thread safety** | Bindings config: host thread (UI) writes; audio thread reads snapshot via atomics |
| **State persistence** | Full save/restore via VST3 component state + JSON presets |
| **Performance** | CC processing cost < 0.01% CPU per block (simple lookup + atomic store) |
| **Build** | `cargo build --release` passes; clippy clean; fmt clean |
| **Compatibility** | Works with any MIDI controller sending standard CC messages |

---

## Dependencies
- **Task 003 (DONE ✅)**: Parameter system with smoothing, atomics, change queue
- **Task 004 (DONE ✅)**: Voice manager, MIDI event handling (Note On/Off, CC 64, CC 123)
- **Task 011 (DONE ✅)**: Patch state serialization (VST3 binary + JSON)

---

## Out of Scope for This Task
- MPE (MIDI Polyphonic Expression) — separate task
- NRPN/RPN support
- MIDI learn via DAW "MIDI Learn" menu (host-specific) — we provide our own UI
- Sysex messages
- Per-note CC (MPE zone) — only global CC mapping

---

## Definition of Ready (for SWE)
- [ ] This spec is reviewed and approved
- [ ] Task 003/004/011 code review complete (all ACs verified)
- [ ] `Patch` struct extension design confirmed for MIDI learn bindings
- [ ] UI learn button placement confirmed with UI design
- [ ] Decision on CC channel handling: Omni vs. specific per binding