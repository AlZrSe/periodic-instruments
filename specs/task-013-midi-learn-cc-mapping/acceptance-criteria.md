# Acceptance Criteria — Task 013: MIDI learn and CC mapping

**Source issue:** #13 · Traceability: US-013-001 … US-013-005

## AC-013-001: Learn mode (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Arming a parameter and sending the next CC binds it | Integration test with simulated CC | Test output |
| 2 | Learning exits after one successful bind | Test | Test output |
| 3 | Cancel exits without binding | Test | Test output |
| 4 | CC 64 and CC 123 are rejected as learn targets | Unit test | Test output |
| 5 | Learn state is observable (atomic flag + target index) | Code inspection | Review notes |

## AC-013-002: CC → parameter (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | CC 0/127 map to the parameter min/max; Element Selector maps to 1/94 | Unit test per parameter | Test output |
| 2 | Mapped changes go through the same atomic + `ParamEvent` path as host automation | Code inspection | Review notes |
| 3 | Output is smoothed (no step discontinuity) | Measurement of parameter ramp | Test output |
| 4 | Non-bound CCs are ignored (except reserved ones) | Unit test | Test output |
| 5 | Invalid channel/CC values are ignored, no panic | Unit test | Test output |

## AC-013-003: Persistence (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Bindings round-trip through save/load | Test: save state, new instance, load, assert bindings | Test output |
| 2 | Format is versioned and invalid entries are ignored | Unit test with corrupt JSON | Test output |
| 3 | Existing parameter state still loads correctly | Regression test | Test output |

## AC-013-004: Clear / unlearn (US-004)

- [ ] Clearing one binding removes only that one.
- [ ] Clearing all leaves an empty, valid state.
- [ ] Changes persist after reload.

## AC-013-005: Thread safety (US-005)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | No mutex/lock on the audio path | `rg 'Mutex|RwLock|parking_lot' src/plugin` review | Search output |
| 2 | No allocation during MIDI processing | Counting allocator test | Test output |
| 3 | Concurrent learn/clear while processing does not race | Stress test under TSan or `loom` (see #17) | TSan output |
| 4 | Fixed binding capacity, overflow handled deterministically | Unit test | Test output |

## AC-013-006: Regression and quality gates

- [ ] Sustain pedal and all-notes-off still work.
- [ ] `cargo test --lib` green; `cargo clippy --all-targets -- -D warnings`; `cargo fmt --check`.

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; no unrelated changes.
