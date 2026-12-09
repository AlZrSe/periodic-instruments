# Test Scenarios — Task 014: MPE support

Executable checks for QA. Run from the repository root.

## TS-014-001: Parsing matrix

**Steps:** feed one event of each type (pitch bend, channel pressure, poly pressure, CC 74) with valid and invalid values.
**Expected:** valid ones produce the right internal event; invalid ones are ignored without panic.
**Evidence:** event log.

## TS-014-002: Per-note isolation

**Steps:** start a 3-note chord on MPE channels 2, 3, 4; apply heavy pitch bend on channel 2 only; render 1 s and analyze each note's fundamental.
**Expected:** only note 2 shifts; notes 3 and 4 are unchanged (within 1 cent).
**Evidence:** measured frequencies per note.

## TS-014-003: Pressure and slide

**Steps:** hold a note, sweep pressure 0→127 and slide 0→127.
**Expected:** amplitude/filter change smoothly and monotonically; no clicks; no NaN.
**Evidence:** RMS/spectral centroid plot.

## TS-014-004: Non-MPE regression

**Steps:** render a fixed note sequence with plain MIDI before and after the change.
**Expected:** output identical (bit-exact or within 1e-6).
**Evidence:** buffer diff.

## TS-014-005: Voice stealing under MPE

**Steps:** allocate 64 voices then send more notes with expression; force stealing.
**Expected:** no crash; stolen voice's expression state does not leak into the new voice.
**Evidence:** test output.

## TS-014-006: Allocation check

**Steps:** counting allocator around 100 blocks with MPE events in flight.
**Expected:** 0 allocations.
**Evidence:** counter output.

## TS-014-007: Stress

**Steps:** 10k random valid/invalid MPE events while rendering.
**Expected:** no panic, no NaN, stable memory.
**Evidence:** test output.

## TS-014-008: Quality gates

**Steps:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --lib`
**Expected:** clean.
**Evidence:** command output.

## Pass / Fail

**Pass:** AC-014-001 … 005 satisfied with evidence.
**Fail:** cross-voice leakage, regression in non-MPE output, allocation on the audio path, or a crash.
