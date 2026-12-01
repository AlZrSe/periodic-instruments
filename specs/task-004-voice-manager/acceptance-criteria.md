# Acceptance Criteria — Task 004: Voice Manager and Polyphony (up to 64 voices)

## Overview
Each criterion is traceable to a User Story (US-XXX) and must be verifiable by QA with objective evidence (unit test output, headless host logs, profiler data).

---

## AC-001: Voice Struct and State Machine
**Traceability:** US-001, US-005, US-009

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-001.1 | `Voice` struct exists with fields: `note: u8`, `velocity: f32`, `age: u64`, `active: bool`, `state: VoiceState`, `channel: u8`, `pitch_bend: f32`, `cc74: f32`, `pressure: f32` | Code inspection | `src/core/voice_manager.rs` |
| AC-001.2 | `VoiceState` enum: `Idle`, `Attack`, `Decay`, `Sustain`, `Release` | Code inspection | `src/core/voice_manager.rs` |
| AC-001.3 | Voice state transitions correctly on NoteOn/NoteOff/Sustain/Release-complete | Unit test | Test output: `voice_state_machine` |
| AC-001.4 | Age counter increments each process block while voice is active | Unit test | Test output: `voice_age_increment` |

---

## AC-002: VoiceManager Core API
**Traceability:** US-001, US-002, US-003, US-004, US-005, US-009

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-002.1 | `VoiceManager::new(sample_rate: f32)` creates manager with 64 voice slots | Code inspection + unit test | `VoiceManager::new()` compiles; `test_voice_manager_creation` |
| AC-002.2 | `process_midi_event(event: MidiEvent)` handles NoteOn, NoteOff, CC64, CC123, CC120 | Unit test | `test_midi_event_handling` passes |
| AC-002.3 | `process_block(block_size: usize, output: &mut [f32; 2])` renders all active voices | Unit test + integration | `test_process_block_renders` |
| AC-002.4 | `active_voice_count()` returns current active voice count (≤ 64) | Unit test | `test_active_voice_count` |
| AC-002.5 | `reset()` silences all voices and returns to clean state | Unit test | `test_reset` |

---

## AC-003: Polyphony Limit (64 Voices)
**Traceability:** US-001, US-002

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-003.1 | 64 simultaneous NoteOn events → all 64 voices active | Unit test | `test_64_voice_polyphony` |
| AC-003.2 | 65th NoteOn steals a voice (oldest/lowest velocity) | Unit test | `test_voice_stealing_65th_note` |
| AC-003.3 | Stolen voice enters Release state immediately | Unit test | `test_stolen_voice_releases` |
| AC-003.4 | Active voice count never exceeds 64 under any MIDI sequence | Property test | `proptest_random_midi_never_exceeds_64` |

---

## AC-004: Voice Stealing Policy
**Traceability:** US-002

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-004.1 | Stealing selects oldest voice (by note-on age/sample count) | Unit test | `test_steal_oldest_voice` |
| AC-004.2 | Tie-break: lowest velocity (normalized) when ages equal | Unit test | `test_steal_lowest_velocity_tiebreak` |
| AC-004.3 | Stolen voice's release phase begins at next process block | Unit test | `test_stolen_voice_release_timing` |
| AC-004.4 | No audio glitch (click/pop) on voice steal | Headless host + audio analysis | `test_no_glitch_on_steal` |

---

## AC-005: Note-Off and Release Handling
**Traceability:** US-005

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-005.1 | NoteOff transitions voice from Sustain → Release | Unit test | `test_noteoff_triggers_release` |
| AC-005.2 | NoteOn with velocity 0 treated as NoteOff | Unit test | `test_noteon_vel0_is_noteoff` |
| AC-005.3 | Voice remains active (counts toward 64) during Release | Unit test | `test_voice_active_during_release` |
| AC-005.4 | Voice returns to Idle and frees slot after Release completes | Unit test | `test_voice_frees_after_release` |

---

## AC-006: Sustain Pedal (CC64)
**Traceability:** US-003

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-006.1 | CC64 ≥ 64 enables sustain; CC64 < 64 disables sustain | Unit test | `test_sustain_pedal_on_off` |
| AC-006.2 | Notes held with sustain ON do not release on NoteOff | Unit test | `test_sustain_holds_notes` |
| AC-006.3 | Sustain OFF → all sustained notes enter Release | Unit test | `test_sustain_off_releases_all` |
| AC-006.4 | Sustain state tracked per MIDI channel (1–16) | Unit test | `test_sustain_per_channel` |

---

## AC-007: Panic / All Notes Off
**Traceability:** US-004

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-007.1 | CC123 (All Notes Off) → all active voices enter Release | Unit test | `test_cc123_all_notes_off` |
| AC-007.2 | CC120 (All Sound Off) → all voices hard-stop (Idle immediately) | Unit test | `test_cc120_all_sound_off` |
| AC-007.3 | Panic works regardless of sustain pedal state | Unit test | `test_panic_overrides_sustain` |
| AC-007.4 | Active voice count = 0 after panic completes | Unit test | `test_voice_count_zero_after_panic` |

---

## AC-008: MPE Readiness (Per-Voice Expression)
**Traceability:** US-006

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-008.1 | Voice stores `pitch_bend` (normalized -1.0 to 1.0) | Code inspection + unit test | `test_voice_pitch_bend_storage` |
| AC-008.2 | Voice stores `cc74` (timbre, 0.0–1.0) | Code inspection + unit test | `test_voice_cc74_storage` |
| AC-008.3 | Voice stores `pressure` (0.0–1.0) | Code inspection + unit test | `test_voice_pressure_storage` |
| AC-008.4 | MIDI events on different channels assign to different voices | Unit test | `test_mpe_channel_per_voice` |

---

## AC-009: Allocation-Free Audio Thread
**Traceability:** US-007

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-009.1 | No `Vec`, `Box`, `String`, `format!`, `alloc` in `process_block` | Code inspection + `cargo clippy` | Clippy clean on `allocation_free` lints |
| AC-009.2 | Fixed-size voice array: `[Voice; 64]` (no heap) | Code inspection | `src/core/voice_manager.rs` |
| AC-009.3 | Pre-allocated mix buffers: `[[f32; MAX_BLOCK_SIZE]; 2]` | Code inspection | `src/core/voice_manager.rs` |
| AC-009.4 | Voice iteration uses indexed loop over active indices (not filter/collect) | Code inspection | `src/core/voice_manager.rs` |

---

## AC-010: MIDI Event Validation and Robustness
**Traceability:** US-008

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-010.1 | Invalid channel (< 1 or > 16) ignored silently | Unit test | `test_invalid_channel_ignored` |
| AC-010.2 | Invalid note number (> 127) ignored silently | Unit test | `test_invalid_note_ignored` |
| AC-010.3 | Invalid velocity (> 127) clamped to 127 | Unit test | `test_invalid_velocity_clamped` |
| AC-010.4 | NoteOn velocity 0 treated as NoteOff | Unit test | `test_noteon_vel0_as_noteoff` |

---

## AC-011: Integration with Plugin Processor
**Traceability:** US-001, US-007

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-011.1 | `PeriodicInstrumentsProcessor` owns `VoiceManager` instance | Code inspection | `src/plugin/processor.rs` |
| AC-011.2 | Processor's `process()` calls `voice_manager.process_block()` | Code inspection | `src/plugin/processor.rs` |
| AC-011.3 | Processor's `process()` passes MIDI events to `voice_manager.process_midi_event()` | Code inspection | `src/plugin/processor.rs` |
| AC-011.4 | Plugin still produces silence (no DSP yet) but processes MIDI correctly | Headless host test | `headless_host` MIDI tests pass |

---

## Performance Acceptance Criteria

| # | Criterion | Target | Verification Method |
|---|-----------|--------|---------------------|
| PERF-001 | Voice iteration cost (64 voices, 512 block, 48kHz) | < 50 µs/block | Criterion benchmark |
| PERF-002 | Memory usage (voice manager + buffers) | < 256 KB | `cargo bloat` / manual calc |
| PERF-003 | Zero allocations in 10M process blocks | 0 allocations | `dhat` / `alloc_counter` |

---

## Definition of Done (Task 004)
All AC-XXX and PERF-XXX criteria **must pass** for QA to mark this task as verified. PM acceptance review follows QA verification.