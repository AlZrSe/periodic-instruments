# User Stories — Task 014: MPE support

**Source issue:** #14 (`MVP-14`)
**Status:** GROOMED
**Labels:** `mvp`
**Code today:** `src/core/voice_manager.rs` `MidiEvent` only carries `Note` and `ControlChange`. `src/plugin/mod.rs::convert_note_event()` handles NoteOn/NoteOff/MidiCC and **ignores pitch bend, poly pressure, channel pressure**. `MIDI_INPUT` is `MidiConfig::Basic`.

## Context

MPE (MIDI Polyphonic Expression) uses one channel per note: channel 1 (master) for global messages and channels 2–16 for per-note pitch bend, pressure and slide (CC 74). nice-plug's `MidiConfig::Basic` delivers notes and pressure; **pitch bend and full CCs require `MidiConfig::MidiCCs`** (see `nice-plug-core` `midi.rs`). Each voice must own its modulation state so one note's expression never leaks to another.

## User Stories

### US-014-001: MPE message model and parsing
**As a** DSP developer
**I want** the plugin to understand MPE messages (per-note pitch bend, channel pressure, poly pressure, slide CC 74)
**So that** expressive controllers and DAWs can drive the instrument.

**Details:**
- Extend `MidiEvent` (or add a parallel `MpeEvent`) with: `PitchBend { channel, value }`, `ChannelPressure { channel, value }`, `PolyPressure { channel, note, value }`, and keep `ControlChange` for slide (CC 74).
- Map nice-plug `NoteEvent` variants (`PitchBend`, `ChannelPressure`, `PolyPressure`, `MidiCC`) into the internal events; `MidiConfig` must be raised to `MidiCCs`.
- Validate ranges (channel 0..15, value 0..127 or normalized); ignore malformed messages.

### US-014-002: Per-voice routing
**As a** musician
**I want** pitch bend, pressure and slide to affect only the note that received them
**So that** chords remain independent.

**Details:**
- Each voice stores its own modulation state: `bend (semitones)`, `pressure`, `slide`.
- Routing key: `(channel, note)` for MPE member channels; a pressure/bend on channel N applies to the voice playing on channel N.
- Pitch bend range configurable (default ±48 semitones for MPE, ±2 for non-MPE); clamp.
- Apply to voice modulation: bend → pitch, pressure → amplitude/filter, slide → filter/spectral parameter.
- Voices are released with their state; no global mutable expression state shared across voices.

### US-014-003: Channel-mode fallback
**As a** user with a normal keyboard
**I want** non-MPE hosts to keep working
**So that** there is no regression.

**Details:**
- If no MPE configuration is received (or MPE disabled), behave as today: channel-wide pitch bend (optional) and normal note handling.
- A configuration flag `mpe_enabled` is set when the host/controller sends an MPE configuration message (RPN 6) or via a user setting; document the detection policy.

### US-014-004: Allocation-free, bounded processing
**As a** plugin architect
**I want** MPE processing on the audio thread without allocation or unbounded work
**So that** CPU stays predictable.

**Details:**
- Fixed per-voice state; no heap use in the event path.
- Only the target voice is updated on an expression event (O(1) lookup by channel → voice slot).

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Voices | Works with the 64-voice manager. |
| Determinism | Same MPE stream ⇒ same output. |
| Ranges | All values validated and clamped. |
| CPU | Per-voice modulation cost measured by the #16 harness. |

## Out of Scope

- MPE configuration UI (settings screen in #130).
- MPE recording/automation in the DAW.
- New synthesis engines.

## Dependencies

- Depends on #4 (voice manager, done), #5 (DSP voice engine, done).
- Related: #13 (MIDI learn) shares the `MidiConfig` change and MIDI event path.

## Definition of Ready (for SWE)

- [ ] This spec approved.
- [ ] `MidiConfig` raised to `MidiCCs` (shared decision with #13).
- [ ] Pitch-bend range defaults agreed.
- [ ] MPE detection policy agreed.
