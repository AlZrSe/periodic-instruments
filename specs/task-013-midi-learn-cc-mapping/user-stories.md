# User Stories — Task 013: MIDI learn and CC mapping

**Source issue:** #13 (`MVP-13`)
**Status:** GROOMED
**Labels:** `mvp`
**Code today:** `src/plugin/parameters.rs` defines the 6 parameters and `ParameterValues` (atomics). `src/plugin/mod.rs` has `MIDI_INPUT: MidiConfig = MidiConfig::Basic` and `convert_note_event()` maps Note On/Off and `MidiCC`. `src/core/voice_manager.rs` consumes CC 64 (sustain) and CC 123 (all notes off). There is no learn mode, no binding storage, and no MIDI mapping persistence.

## Context

nice-plug's `MidiConfig::Basic` only delivers notes and pressure; **full CCs and pitch bend require `MidiConfig::MidiCCs`** (see `nice-plug-core` `midi.rs`). Persistence for non-parameter data is available through `PluginState::fields` (`BTreeMap<String, String>`) or `#[persist = "..."]` fields on the `Params` struct.

## User Stories

### US-013-001: Learn mode
**As a** producer
**I want** to arm one parameter and have the next incoming CC bind to it
**So that** I can map my controller without editing config files.

**Details:**
- Learn is per-parameter: `begin_learn(param_index)` / `cancel_learn()`.
- The next `ControlChange` event binds `(channel, cc)` to the parameter and exits learn mode.
- Reserved CCs cannot be learned: CC 64 (sustain) and CC 123 (all notes off) are consumed by the voice manager; document and reject them (also CC 120/121 if handled later).
- Learn state must be visible to the UI (atomic flag + parameter index).

### US-013-002: CC drives the bound parameter with smoothing
**As a** musician
**I want** moving the mapped knob to change the parameter smoothly
**So that** there is no zipper noise and the feel matches host automation.

**Details:**
- 7-bit CC (0..127) is normalized to the parameter's range (Element Selector: 94 steps; others 0..1; Master Gain 0..2).
- Use the existing `Smoother` infrastructure in the processor; do not bypass parameter smoothing.
- A CC must feed the same path as host automation (atomic storage + `ParamEvent`), not a second parallel path.
- Optional pickup/takeover mode: document whether jumps are immediate or require pass-through.

### US-013-003: Persistence in plugin state
**As a** producer
**I want** my MIDI bindings to survive project save/reload
**So that** I don't have to re-learn every session.

**Details:**
- Serialize bindings (e.g. JSON `[{"channel":0,"cc":1,"param":0}]`) into `PluginState::fields["midi_learn_bindings"]` or a `#[persist]` field.
- Version the format; unknown/invalid entries are ignored on load with a warning.
- Round-trip must be tested.

### US-013-004: Clear / unlearn
**As a** producer
**I want** to remove one binding or all bindings
**So that** stale mappings don't surprise me.

**Details:**
- `clear_binding(param)`, `clear_all_bindings()`; persisted like US-003.

### US-013-005: Thread-safe binding updates
**As a** plugin architect
**I want** the host thread to write bindings while the audio thread reads them
**So that** there is no mutex or data race on the audio path.

**Details:**
- Binding table written on the host thread, read on the audio thread via an atomic snapshot (e.g. `ArcSwap`, seqlock, or a pre-allocated double buffer).
- Fixed capacity (e.g. 16 bindings); no allocation on the audio thread.
- MIDI channel and CC validated (`channel ≤ 15`, `cc ≤ 127`); malformed events ignored.

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Audio thread | No allocation, no locks, bounded work per event. |
| Compatibility | Existing sustain/all-notes-off behavior unchanged. |
| CPU | MIDI processing cost measured by the #16 harness. |
| Determinism | Same CC stream ⇒ same parameter values. |

## Out of Scope

- MPE (covered by #14).
- A full MIDI mapping UI (minimal learn indicator only; the VSTGUI editor wiring can be a follow-up).
- NRPN / 14-bit CC (optional stretch; document if added).

## Dependencies

- Depends on #3 (parameter system, done), #4 (voice manager, done).
- Blocks #17 (audit).

## Definition of Ready (for SWE)

- [ ] This spec approved.
- [ ] Decision: `MidiConfig` switched to `MidiCCs` (needed for full CC input in VST3).
- [ ] Decision: persistence mechanism (`PluginState::fields` vs `#[persist]`).
- [ ] Decision: pickup vs. immediate jump.
