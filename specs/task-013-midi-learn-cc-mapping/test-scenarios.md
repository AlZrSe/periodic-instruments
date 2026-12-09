# Test Scenarios — Task 013: MIDI learn and CC mapping

Executable checks for QA. Run from the repository root.

## TS-013-001: Learn and control

**Steps:**
1. Arm `Mass`, send CC 1 value 64 → binding created.
2. Send CC 1 value 127 → Mass ≈ 1.0 (after smoothing).
3. Send CC 1 value 0 → Mass ≈ 0.0.

**Expected:** binding created once, parameter follows the CC, no other parameter changes.
**Evidence:** parameter dump per step.

## TS-013-002: Reserved CCs

**Steps:** arm `Mass`, send CC 64, then CC 123.
**Expected:** no binding created; learn stays armed (or is cancelled per the documented policy); sustain/all-notes-off still work.
**Evidence:** test output.

## TS-013-003: Element Selector mapping

**Steps:** bind a CC to Element Selector; sweep 0…127.
**Expected:** element covers 1…94 monotonically; never 0 or 95; registry lookup always valid.
**Evidence:** table CC → element.

## TS-013-004: Persistence round-trip

**Steps:** bind 3 parameters, save state, create a new plugin instance, load state.
**Expected:** the same 3 bindings are restored; a subsequent CC controls the right parameter.
**Evidence:** state blob (redacted) + parameter dump.

## TS-013-005: Corrupt state

**Steps:** load a state with `midi_learn_bindings = "{not json}"` and with an out-of-range channel/CC.
**Expected:** invalid entries ignored, plugin loads, defaults used, no panic.
**Evidence:** log output + parameter dump.

## TS-013-006: Allocation and lock check

**Steps:** process 100 blocks while sending CCs; count allocations; grep for locks in the audio path.
**Expected:** 0 allocations, no locks.
**Evidence:** counter output + search output.

## TS-013-007: Concurrent updates

**Steps:** while audio processing runs, repeatedly learn/clear bindings from the host thread (10k iterations).
**Expected:** no data race (TSan) or crash; final state consistent.
**Evidence:** TSan report / stress output.

## TS-013-008: Regression

**Steps:** `cargo test --lib` plus the headless host test.
**Expected:** all green.
**Evidence:** command output.

## Pass / Fail

**Pass:** AC-013-001 … 006 satisfied with evidence.
**Fail:** any audio-thread allocation/lock, lost persistence, reserved CC captured, or a data race.
