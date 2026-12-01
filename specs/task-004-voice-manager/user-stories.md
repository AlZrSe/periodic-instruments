# User Stories — Task 004: Voice Manager and Polyphony (up to 64 voices)

## Context
This task implements the polyphonic voice management system for the Periodic Instruments VST3 plugin. The voice manager handles MIDI note on/off events, sustain pedal (CC64), all-notes-off (CC123), voice stealing when the 64-voice limit is reached, and provides an allocation-free render loop for the DSP engine (which will be implemented in Task 005). This is the core polyphony infrastructure that all synthesis engines will depend on.

---

## User Stories

### US-001: Play Polyphonic Chords and Melodies (Core Polyphony)
**As a** musician using the plugin in a DAW  
**I want** to play chords with up to 64 simultaneous notes  
**So that** I can perform complex polyphonic passages without notes cutting out unexpectedly

**Details:**
- Playing a 10-note chord should sustain all 10 notes
- Playing rapid melodic runs should not drop notes due to voice limits
- Each active note consumes one voice until its envelope completes release

---

### US-002: Voice Stealing Behavior Under High Load
**As a** musician playing dense passages  
**I want** predictable voice stealing when exceeding 64 simultaneous notes  
**So that** the most musically appropriate notes continue sounding

**Details:**
- 65th simultaneous note steals the oldest active voice (by note-on time)
- If multiple voices have the same age, steal the one with lowest velocity
- Voice stealing must be instantaneous and glitch-free (no clicks/pops)
- Stolen voice's envelope immediately enters release phase

---

### US-003: Sustain Pedal (CC64) Support
**As a** pianist/keyboardist  
**I want** the sustain pedal to hold notes after key release  
**So that** I can perform legato passages and piano-style sustain

**Details:**
- CC64 value ≥ 64 = sustain ON; value < 64 = sustain OFF
- Notes played while sustain is ON are "sustained" — they don't release on NoteOff
- When sustain goes OFF, all sustained notes begin their release phase
- Sustain pedal state is per-channel (supports multi-channel/MPE)

---

### US-004: Panic / All Notes Off (CC123)
**As a** live performer or DAW user  
**I want** a "panic" button (All Notes Off) to immediately silence all voices  
**So that** I can recover from stuck notes or emergency-stop the plugin

**Details:**
- CC123 (All Notes Off) immediately releases all active voices
- Voices enter release phase (not hard-killed) to avoid clicks
- Works regardless of sustain pedal state
- Also responds to CC120 (All Sound Off) for immediate hard stop

---

### US-005: Note-Off Envelope Release
**As a** sound designer  
**I want** notes to fade out naturally according to their release envelope after NoteOff  
**So that** patches sound natural and don't cut abruptly

**Details:**
- NoteOff triggers the voice's release phase (not immediate silence)
- Voice remains active (counts toward 64-voice limit) until release completes
- Release time is determined by the DSP engine per-element; voice manager tracks state only
- Released voices are freed and available for new notes

---

### US-006: MPE (MIDI Polyphonic Expression) Readiness
**As a** MPE controller user (Seaboard, LinnStrument, etc.)  
**I want** each note to have independent pitch bend, timbre, and pressure  
**So that** I can use per-note expression for expressive performances

**Details:**
- Voice manager assigns each note to a unique voice with its own MIDI channel
- MPE zone management (lower/upper) handled by host; plugin receives per-note channel messages
- Voice struct stores per-voice pitch bend, CC74 (timbre), and pressure
- Foundation for MPE — full MPE support comes in later task

---

### US-007: Allocation-Free Audio Rendering
**As a** plugin developer  
**I want** the voice render loop to allocate zero heap memory on the audio thread  
**So that** the plugin meets real-time audio constraints and never glitches

**Details:**
- Fixed-size voice array of 64 pre-allocated slots
- Pre-allocated mix buffers (stereo, max block size 4096)
- No `Vec`, `Box`, `String`, or `format!` in the process callback
- Voice iteration uses simple indexed loop over active voice indices

---

### US-008: Robust MIDI Event Handling
**As a** plugin developer  
**I want** malformed MIDI events to be ignored safely  
**So that** the plugin never crashes from bad host/DAW data

**Details:**
- Validate MIDI channel (1–16), note number (0–127), velocity (0–127)
- NoteOn with velocity 0 treated as NoteOff
- Ignore events for disabled MIDI channels
- Log (debug only) invalid events for diagnostics

---

### US-009: Voice Age and Priority Tracking
**As a** DSP engineer  
**I want** each voice to track its note-on timestamp and velocity  
**So that** voice stealing and modulation can use age/velocity as criteria

**Details:**
- Voice age: sample-accurate counter incremented each process block
- Velocity: stored as normalized 0.0–1.0 for DSP scaling
- Active flag: true while voice is in attack/decay/sustain/release
- Voice index: fixed slot ID (0–63) for buffer addressing

---

## Non-Functional Requirements

| Requirement | Detail |
|-------------|--------|
| **Max polyphony** | 64 simultaneous voices |
| **Audio thread safety** | Zero allocations; fixed-size arrays; lock-free |
| **Sample rate support** | 44.1k–192k Hz (handled by process block size) |
| **Block size support** | 1–4096 samples (pre-allocated buffers) |
| **MIDI config** | `MidiConfig::Basic` (host delivers events to process()) |
| **Voice state machine** | Idle → Attack → Decay → Sustain → Release → Idle |
| **Thread safety** | All MIDI processing on audio thread only |

---

## Out of Scope for This Task
- Actual DSP synthesis engines (oscillators, filters, envelopes) — Task 005
- Per-element voice parameter mapping — Task 005
- Effects chain processing — Task 006
- MPE zone configuration UI — Task 007+
- Preset management — Task 008+
- Voice unison/multi-timbral — future enhancement

---

## Dependencies
- **Depends on:** Task 002 (VST3 Foundation — MIDI input configured), Task 003 (Parameter System — macro knobs exist)
- **Blocks:** Task 005 (DSP Engine), Task 006 (FX Chain), all sound-producing tasks

---

## Definition of Ready (for SWE)
- [ ] This spec is reviewed and approved
- [ ] Current `main` branch builds and passes tests
- [ ] VST3 SDK available in build environment
- [ ] Headless host test infrastructure working (`cargo test --test headless_host`)