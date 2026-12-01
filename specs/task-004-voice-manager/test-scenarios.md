# Test Scenarios — Task 004: Voice Manager and Polyphony (up to 64 voices)

Each scenario is a **specific, executable test case** for QA verification. Scenarios are grouped by acceptance criterion.

---

## TS-001: Voice Struct and State Machine Tests

### TS-001.1: Voice Struct Creation and Defaults
**Precondition:** VoiceManager module compiled  
**Steps:**
1. Create a `Voice::new()` instance
2. Inspect all fields
**Expected:**
- `note = 0`, `velocity = 0.0`, `age = 0`, `active = false`
- `state = VoiceState::Idle`
- `channel = 0`, `pitch_bend = 0.0`, `cc74 = 0.0`, `pressure = 0.0`
**Evidence:** Unit test output showing field values

### TS-001.2: Voice State Transitions
**Precondition:** Voice instance available  
**Steps:**
1. Call `voice.note_on(note: 60, velocity: 100, channel: 1, sample_rate: 44100.0)`
2. Verify state = `Attack`
3. Call `voice.note_off()`
4. Verify state = `Release`
5. Advance age past release time
6. Verify state = `Idle`, `active = false`
**Expected:** State transitions follow: Idle → Attack → Decay → Sustain → Release → Idle
**Evidence:** Unit test `voice_state_machine` passes

### TS-001.3: Voice Age Increment
**Precondition:** Voice in active state (Attack/Decay/Sustain/Release)  
**Steps:**
1. Set voice active with `note_on`
2. Call `voice.increment_age(block_size: 512)` 10 times
3. Verify `age == 5120`
**Expected:** Age increments by block_size each call while active
**Evidence:** Unit test `voice_age_increment` passes

---

## TS-002: VoiceManager Core API Tests

### TS-002.1: VoiceManager Creation
**Precondition:** Cargo build successful  
**Steps:**
1. Call `VoiceManager::new(44100.0)`
2. Verify `active_voice_count() == 0`
3. Verify all 64 voice slots exist and are Idle
**Expected:** Manager created with 64 pre-allocated voices
**Evidence:** Unit test `test_voice_manager_creation` passes

### TS-002.2: MIDI Event Processing — NoteOn
**Precondition:** VoiceManager created at 44100 Hz  
**Steps:**
1. Send NoteOn: channel 1, note 60, velocity 100
2. Call `process_block(512, &mut output)`
3. Verify `active_voice_count() == 1`
4. Verify voice 0: note=60, velocity≈0.392 (100/255), channel=1, active=true
**Expected:** Voice allocated, parameters stored correctly
**Evidence:** Unit test `test_midi_noteon` passes

### TS-002.3: MIDI Event Processing — NoteOff
**Precondition:** One active voice (note 60, velocity 100)  
**Steps:**
1. Send NoteOff: channel 1, note 60, velocity 64
2. Call `process_block(512, &mut output)`
3. Verify voice state = `Release`, active=true
4. Advance blocks until release complete
5. Verify voice state = `Idle`, active=false, `active_voice_count() == 0`
**Expected:** NoteOff triggers release; voice freed after release
**Evidence:** Unit test `test_midi_noteoff` passes

### TS-002.4: Process Block Renders Active Voices
**Precondition:** 3 active voices with different notes  
**Steps:**
1. Send 3 NoteOn events (notes 60, 64, 67)
2. Call `process_block(256, &mut output)`
3. Verify output buffers are not all zeros (voices rendered)
4. Verify `active_voice_count() == 3`
**Expected:** Process block iterates active voices and accumulates output
**Evidence:** Unit test `test_process_block_renders` passes

---

## TS-003: Polyphony Limit (64 Voices) Tests

### TS-003.1: 64 Simultaneous Notes
**Precondition:** VoiceManager created  
**Steps:**
1. Send 64 NoteOn events rapidly (notes 0–63, velocity 100, channel 1)
2. Call `process_block(512, &mut output)`
3. Verify `active_voice_count() == 64`
4. Verify all 64 voices have distinct notes 0–63
**Expected:** All 64 voices allocated, none stolen
**Evidence:** Unit test `test_64_voice_polyphony` passes

### TS-003.2: 65th Note Steals a Voice
**Precondition:** 64 active voices (notes 0–63)  
**Steps:**
1. Send NoteOn for note 64 (65th note)
2. Call `process_block(512, &mut output)`
3. Verify `active_voice_count() == 64` (still 64)
3. Verify one voice now has note=64
4. Verify one of the original 64 voices is in Release state
**Expected:** 65th note steals oldest voice; stolen voice releases
**Evidence:** Unit test `test_voice_stealing_65th_note` passes

### TS-003.3: Stolen Voice Enters Release
**Precondition:** 64 active voices, then 65th NoteOn sent  
**Steps:**
1. Identify stolen voice (the one that changed note)
2. Verify its state = `Release`
3. Verify its `active = true`
4. Advance blocks until release complete
5. Verify voice returns to `Idle`, `active = false`
**Expected:** Stolen voice gracefully releases, then frees slot
**Evidence:** Unit test `test_stolen_voice_releases` passes

---

## TS-004: Voice Stealing Policy Tests

### TS-004.1: Steal Oldest Voice
**Precondition:** 64 active voices with staggered note-on times  
**Steps:**
1. Send NoteOn for notes 0–63 with 1-block delay between each (voice 0 oldest)
2. Send 65th NoteOn (note 64)
3. Verify voice 0 (oldest) is the one stolen (now has note 64)
**Expected:** Oldest voice by age selected for stealing
**Evidence:** Unit test `test_steal_oldest_voice` passes

### TS-004.2: Tie-Break by Lowest Velocity
**Precondition:** 64 active voices, multiple with same age (simultaneous NoteOn)  
**Steps:**
1. Send 64 NoteOn in same block: 32 at velocity 100, 32 at velocity 50
2. Send 65th NoteOn at velocity 100
3. Verify stolen voice has velocity 50 (lowest)
**Expected:** When ages equal, lowest velocity stolen
**Evidence:** Unit test `test_steal_lowest_velocity_tiebreak` passes

### TS-004.3: Stolen Voice Release Timing
**Precondition:** Voice stolen by 65th note  
**Steps:**
1. Record block number when steal occurs
2. Verify stolen voice state = `Release` at next process_block call
3. Verify no audio output from stolen voice's previous note after steal block
**Expected:** Release begins immediately at next block boundary
**Evidence:** Unit test `test_stolen_voice_release_timing` passes

### TS-004.4: No Audio Glitch on Steal
**Precondition:** Headless host with plugin loaded  
**Steps:**
1. Play 64-note chord sustained
2. Trigger 65th note (voice steal)
3. Analyze audio output at steal boundary for discontinuities
**Expected:** No clicks/pops (max sample delta < 0.01 at steal point)
**Evidence:** Headless host test `test_no_glitch_on_steal` + audio analysis

---

## TS-005: Note-Off and Release Tests

### TS-005.1: NoteOff Triggers Release
**Precondition:** Voice in Sustain state (note held, no sustain pedal)  
**Steps:**
1. Send NoteOn, wait for Sustain state
2. Send NoteOff for same note
3. Verify voice state = `Release`
**Expected:** Immediate transition to Release on NoteOff
**Evidence:** Unit test `test_noteoff_triggers_release` passes

### TS-005.2: NoteOn Velocity 0 = NoteOff
**Precondition:** Voice active  
**Steps:**
1. Send NoteOn note 60, velocity 100
2. Send NoteOn note 60, velocity 0 (same channel)
3. Verify voice state = `Release`
**Expected:** Velocity 0 treated as NoteOff per MIDI spec
**Evidence:** Unit test `test_noteon_vel0_is_noteoff` passes

### TS-005.3: Voice Active During Release
**Precondition:** Voice in Release state  
**Steps:**
1. Trigger NoteOff
2. Call `active_voice_count()` during release
3. Verify count includes releasing voice
4. Wait for release complete
5. Verify count excludes voice
**Expected:** Releasing voices count toward 64 limit
**Evidence:** Unit test `test_voice_active_during_release` passes

### TS-005.4: Voice Freed After Release
**Precondition:** Voice in Release state  
**Steps:**
1. Advance process blocks until release time exceeded (simulate with short release)
2. Verify voice state = `Idle`, `active = false`
3. Send new NoteOn
4. Verify same voice slot reused
**Expected:** Voice slot recycled after release completes
**Evidence:** Unit test `test_voice_frees_after_release` passes

---

## TS-006: Sustain Pedal (CC64) Tests

### TS-006.1: Sustain On/Off
**Precondition:** VoiceManager created  
**Steps:**
1. Send CC64 value 127 (sustain ON)
2. Verify `sustain_states[0] == true` (channel 1)
3. Send CC64 value 0 (sustain OFF)
4. Verify `sustain_states[0] == false`
**Expected:** Sustain state tracks CC64 per channel
**Evidence:** Unit test `test_sustain_pedal_on_off` passes

### TS-006.2: Sustain Holds Notes
**Precondition:** Sustain ON (CC64=127)  
**Steps:**
1. Send NoteOn note 60, velocity 100
2. Send NoteOff note 60
3. Call `process_block`
4. Verify voice state = `Sustain` (not Release), active=true
5. Send CC64=0
6. Call `process_block`
7. Verify voice state = `Release`
**Expected:** Notes held in Sustain while pedal down; release on pedal up
**Evidence:** Unit test `test_sustain_holds_notes` passes

### TS-006.3: Sustain Off Releases All Sustained
**Precondition:** 5 notes held with sustain ON  
**Steps:**
1. Send 5 NoteOn events, then 5 NoteOff (all sustained)
2. Verify all 5 voices in `Sustain` state
3. Send CC64=0
4. Call `process_block`
5. Verify all 5 voices in `Release` state
**Expected:** All sustained notes release simultaneously on pedal up
**Evidence:** Unit test `test_sustain_off_releases_all` passes

### TS-006.4: Sustain Per Channel
**Precondition:** Multi-channel MIDI  
**Steps:**
1. Send CC64=127 on channel 1
2. Send CC64=0 on channel 2
3. Send NoteOn+NoteOff on channel 1 (should sustain)
4. Send NoteOn+NoteOff on channel 2 (should release)
5. Verify channel 1 voice in Sustain, channel 2 in Release
**Expected:** Sustain state independent per MIDI channel
**Evidence:** Unit test `test_sustain_per_channel` passes

---

## TS-007: Panic / All Notes Off Tests

### TS-007.1: CC123 All Notes Off
**Precondition:** 10 active voices (mix of Sustain/Attack/Decay)  
**Steps:**
1. Send CC123 (All Notes Off) on channel 1
2. Call `process_block`
3. Verify all 10 voices state = `Release`
4. Verify `active_voice_count() == 10` (still releasing)
**Expected:** All voices enter Release; no hard kill
**Evidence:** Unit test `test_cc123_all_notes_off` passes

### TS-007.2: CC120 All Sound Off
**Precondition:** 10 active voices  
**Steps:**
1. Send CC120 (All Sound Off) on channel 1
2. Call `process_block`
3. Verify all 10 voices state = `Idle`, active=false
4. Verify `active_voice_count() == 0`
**Expected:** Immediate hard stop; voices freed instantly
**Evidence:** Unit test `test_cc120_all_sound_off` passes

### TS-007.3: Panic Overrides Sustain
**Precondition:** 5 notes sustained (sustain ON)  
**Steps:**
1. Send CC123
2. Verify all 5 voices in Release (not Sustain)
**Expected:** Panic ignores sustain pedal state
**Evidence:** Unit test `test_panic_overrides_sustain` passes

### TS-007.4: Voice Count Zero After Panic Completes
**Precondition:** Panic triggered (CC123)  
**Steps:**
1. Advance blocks until all releases complete
2. Verify `active_voice_count() == 0`
**Expected:** All voices eventually freed
**Evidence:** Unit test `test_voice_count_zero_after_panic` passes

---

## TS-008: MPE Readiness Tests

### TS-008.1: Per-Voice Pitch Bend Storage
**Precondition:** Voice active on channel 3  
**Steps:**
1. Send Pitch Bend event on channel 3, value 0.5
2. Call `process_block`
3. Verify voice's `pitch_bend == 0.5`
**Expected:** Pitch bend stored per voice
**Evidence:** Unit test `test_voice_pitch_bend_storage` passes

### TS-008.2: Per-Voice CC74 (Timbre) Storage
**Precondition:** Voice active on channel 5  
**Steps:**
1. Send CC74 value 0.75 on channel 5
2. Call `process_block`
3. Verify voice's `cc74 == 0.75`
**Expected:** CC74 stored per voice
**Evidence:** Unit test `test_voice_cc74_storage` passes

### TS-008.3: Per-Voice Pressure Storage
**Precondition:** Voice active on channel 2  
**Steps:**
1. Send Polyphonic Aftertouch (or Channel Pressure) on channel 2, value 0.3
2. Call `process_block`
3. Verify voice's `pressure == 0.3`
**Expected:** Pressure stored per voice
**Evidence:** Unit test `test_voice_pressure_storage` passes

### TS-008.4: MPE Channel Per Voice
**Precondition:** MPE-style input (each note on different channel)  
**Steps:**
1. Send NoteOn note 60, channel 1
2. Send NoteOn note 64, channel 2
3. Send NoteOn note 67, channel 3
4. Verify 3 distinct voices allocated, each with correct channel
**Expected:** Each MPE channel maps to separate voice
**Evidence:** Unit test `test_mpe_channel_per_voice` passes

---

## TS-009: Allocation-Free Audio Thread Tests

### TS-009.1: Clippy Allocation-Free Check
**Precondition:** Code compiles  
**Steps:**
1. Run `cargo clippy --all-targets --all-features -- -D warnings`
2. Check for allocation-related lints in `voice_manager.rs`
**Expected:** Zero allocation warnings in voice manager hot path
**Evidence:** Clippy output clean

### TS-009.2: Fixed-Size Voice Array
**Precondition:** Source code available  
**Steps:**
1. Inspect `VoiceManager` struct definition
2. Verify `voices: [Voice; 64]` (not `Vec<Voice>`)
**Expected:** Fixed array of 64 voices
**Evidence:** Code inspection

### TS-009.3: Pre-allocated Mix Buffers
**Precondition:** Source code available  
**Steps:**
1. Inspect `VoiceManager` for buffer fields
2. Verify `mix_buffer: [[f32; MAX_BLOCK_SIZE]; 2]` or equivalent
3. Verify no `Vec` allocation in `process_block`
**Expected:** Static buffers reused across blocks
**Evidence:** Code inspection

### TS-009.4: Indexed Voice Iteration
**Precondition:** Source code available  
**Steps:**
1. Inspect `process_block` implementation
2. Verify loop uses `for idx in active_indices` or similar
3. Verify no `.iter().filter()`, `.collect()`, or closures allocating
**Expected:** Simple indexed loop over pre-computed active indices
**Evidence:** Code inspection

---

## TS-010: MIDI Event Validation Tests

### TS-010.1: Invalid Channel Ignored
**Precondition:** VoiceManager created  
**Steps:**
1. Send NoteOn channel 0 (invalid)
2. Send NoteOn channel 17 (invalid)
3. Call `process_block`
4. Verify `active_voice_count() == 0`
**Expected:** Invalid channels silently ignored
**Evidence:** Unit test `test_invalid_channel_ignored` passes

### TS-010.2: Invalid Note Number Ignored
**Precondition:** VoiceManager created  
**Steps:**
1. Send NoteOn note 128 (invalid)
2. Send NoteOn note 255 (invalid)
3. Call `process_block`
4. Verify `active_voice_count() == 0`
**Expected:** Note > 127 ignored
**Evidence:** Unit test `test_invalid_note_ignored` passes

### TS-010.3: Invalid Velocity Clamped
**Precondition:** VoiceManager created  
**Steps:**
1. Send NoteOn velocity 200 (clamp to 127)
2. Call `process_block`
3. Verify voice velocity ≈ 0.498 (127/255)
**Expected:** Velocity > 127 clamped to 127
**Evidence:** Unit test `test_invalid_velocity_clamped` passes

### TS-010.4: NoteOn Velocity 0 as NoteOff
**Precondition:** Voice active on note 60  
**Steps:**
1. Send NoteOn note 60, velocity 0
2. Call `process_block`
3. Verify voice state = `Release`
**Expected:** Velocity 0 treated as NoteOff
**Evidence:** Unit test `test_noteon_vel0_as_noteoff` passes

---

## TS-011: Integration with Plugin Processor Tests

### TS-011.1: Processor Owns VoiceManager
**Precondition:** Plugin builds  
**Steps:**
1. Inspect `PeriodicInstrumentsProcessor` struct
2. Verify `voice_manager: VoiceManager` field
**Expected:** Processor contains voice manager
**Evidence:** Code inspection

### TS-011.2: Process Calls VoiceManager Process
**Precondition:** Plugin builds  
**Steps:**
1. Inspect `PeriodicInstrumentsProcessor::process()`
2. Verify call to `self.voice_manager.process_block(...)`
**Expected:** Voice manager process invoked each block
**Evidence:** Code inspection

### TS-011.3: Process Passes MIDI Events
**Precondition:** Plugin builds  
**Steps:**
1. Inspect `process()` MIDI event handling
2. Verify events passed to `voice_manager.process_midi_event()`
**Expected:** All MIDI events routed to voice manager
**Evidence:** Code inspection

### TS-011.4: Headless Host MIDI Tests Pass
**Precondition:** Plugin built, headless host test binary available  
**Steps:**
1. Run `cargo test --test headless_host`
2. Verify MIDI event tests (TS-H11.1 through TS-H11.7) pass
**Expected:** Plugin processes MIDI correctly through voice manager
**Evidence:** Headless host test output

---

## TS-012: Property Tests (Proptest)

### TS-012.1: Random MIDI Never Exceeds 64 Voices
**Precondition:** Proptest available  
**Steps:**
1. Generate random MIDI sequences (NoteOn/NoteOff/CC)
2. Process through VoiceManager
3. Assert `active_voice_count() <= 64` at all times
**Expected:** Property holds for 10,000 random sequences
**Evidence:** Proptest output `proptest_random_midi_never_exceeds_64`

### TS-012.2: Voice Count Matches Active Notes
**Precondition:** Proptest available  
**Steps:**
1. Track expected active notes from MIDI sequence
2. Compare with `active_voice_count()` after each block
**Expected:** Counts match (accounting for release phase)
**Evidence:** Proptest output

---

## TS-013: Performance Benchmarks (Criterion)

### TS-013.1: Voice Iteration Benchmark
**Precondition:** Criterion benchmarks configured  
**Steps:**
1. Run `cargo bench voice_manager`
2. Measure `process_block` with 64 active voices, block_size=512, sample_rate=48000
**Expected:** < 50 µs per block
**Evidence:** Criterion report

### TS-013.2: Voice Allocation/Stealing Benchmark
**Precondition:** Criterion benchmarks configured  
**Steps:**
1. Benchmark rapid NoteOn/NoteOff sequences triggering stealing
**Expected:** < 10 µs per MIDI event processing
**Evidence:** Criterion report

### TS-013.3: Memory Profile
**Precondition:** dhat or alloc_counter available  
**Steps:**
1. Run plugin under memory profiler for 10M process blocks
2. Verify zero allocations on audio thread
**Expected:** 0 allocations in hot path
**Evidence:** Profiler output

---

## Test Execution Checklist

| Scenario | Unit Test | Integration Test | Property Test | Benchmark | Evidence Collected |
|----------|-----------|------------------|---------------|-----------|-------------------|
| TS-001.1 | ☐ | | | | Test output |
| TS-001.2 | ☐ | | | | Test output |
| TS-001.3 | ☐ | | | | Test output |
| TS-002.1 | ☐ | | | | Test output |
| TS-002.2 | ☐ | | | | Test output |
| TS-002.3 | ☐ | | | | Test output |
| TS-002.4 | ☐ | | | | Test output |
| TS-003.1 | ☐ | | | | Test output |
| TS-003.2 | ☐ | | | | Test output |
| TS-003.3 | ☐ | | | | Test output |
| TS-004.1 | ☐ | | | | Test output |
| TS-004.2 | ☐ | | | | Test output |
| TS-004.3 | ☐ | | | | Test output |
| TS-004.4 | | ☐ | | | Audio analysis |
| TS-005.1 | ☐ | | | | Test output |
| TS-005.2 | ☐ | | | | Test output |
| TS-005.3 | ☐ | | | | Test output |
| TS-005.4 | ☐ | | | | Test output |
| TS-006.1 | ☐ | | | | Test output |
| TS-006.2 | ☐ | | | | Test output |
| TS-006.3 | ☐ | | | | Test output |
| TS-006.4 | ☐ | | | | Test output |
| TS-007.1 | ☐ | | | | Test output |
| TS-007.2 | ☐ | | | | Test output |
| TS-007.3 | ☐ | | | | Test output |
| TS-007.4 | ☐ | | | | Test output |
| TS-008.1 | ☐ | | | | Test output |
| TS-008.2 | ☐ | | | | Test output |
| TS-008.3 | ☐ | | | | Test output |
| TS-008.4 | ☐ | | | | Test output |
| TS-009.1 | | | | | Clippy output |
| TS-009.2 | | | | | Code review |
| TS-009.3 | | | | | Code review |
| TS-009.4 | | | | | Code review |
| TS-010.1 | ☐ | | | | Test output |
| TS-010.2 | ☐ | | | | Test output |
| TS-010.3 | ☐ | | | | Test output |
| TS-010.4 | ☐ | | | | Test output |
| TS-011.1 | | | | | Code review |
| TS-011.2 | | | | | Code review |
| TS-011.3 | | | | | Code review |
| TS-011.4 | | ☐ | | | Headless host log |
| TS-012.1 | | | ☐ | | Proptest output |
| TS-012.2 | | | ☐ | | Proptest output |
| TS-013.1 | | | | ☐ | Criterion report |
| TS-013.2 | | | | ☐ | Criterion report |
| TS-013.3 | | | | ☐ | Profiler output |

---

## Pass/Fail Criteria

**Task passes QA** if:
- All ☐ checkboxes marked ✓ (pass)
- All unit tests pass (`cargo test voice_manager`)
- All integration tests pass (`cargo test --test headless_host` MIDI tests)
- Property tests pass (10,000 iterations, no failures)
- Benchmarks meet targets (< 50 µs/block for 64 voices)
- Zero allocations detected on audio thread
- No critical failures (crashes, panics, voice count > 64)

**Task fails QA** if:
- Any unit test fails
- Voice count exceeds 64 under any test
- Audio glitches detected on voice steal
- Allocations found in hot path
- Headless host MIDI tests fail
- Benchmarks exceed 2× target

---

## Notes for QA Engineer
- Run unit tests with `cargo test --lib voice_manager`
- Run integration tests with `cargo test --test headless_host`
- Run property tests with `cargo test --proptest` (if configured)
- Run benchmarks with `cargo bench --bench voice_manager`
- Use `cargo clippy --all-targets --all-features -- -D clippy::allocation_free` for allocation check
- Test with various sample rates (44.1k, 48k, 96k, 192k) and block sizes (64–4096)
- Verify MPE tests use multiple MIDI channels simultaneously
- Document exact Rust version and target platform for benchmarks