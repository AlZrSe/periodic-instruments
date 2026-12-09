# Acceptance Criteria — Task 014: MPE support

**Source issue:** #14 · Traceability: US-014-001 … US-014-004

## AC-014-001: Message parsing (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Pitch bend, channel pressure, poly pressure and CC 74 are received and converted | Unit test with synthetic `NoteEvent`s | Test output |
| 2 | `MidiConfig` is `MidiCCs` (or a documented reason why not) | Code inspection | Review notes |
| 3 | Invalid channel/value ignored, no panic | Unit test | Test output |

## AC-014-002: Per-voice routing (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Pitch bend on channel N changes only the voice of channel N | Integration test: 3-note chord, bend one channel, compare spectra | Test output |
| 2 | Pressure modulates amplitude/filter of the target voice only | Test with per-channel pressure | Test output |
| 3 | Slide (CC 74) modulates the target voice only | Test | Test output |
| 4 | Bend range is configurable and clamped | Unit test at ±range | Test output |
| 5 | Released voice state is discarded | Code inspection + test | Review notes |

## AC-014-003: Fallback (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Non-MPE MIDI stream produces the same output as before the change | Golden-buffer regression test | Test output |
| 2 | MPE detection policy is documented and tested | Unit test for config detection | Test output |
| 3 | Channel-wide bend (non-MPE) is either supported or explicitly documented as unsupported | Review + test | Review notes |

## AC-014-004: Real-time safety (US-004)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Zero allocations during MPE event processing | Counting allocator | Test output |
| 2 | Expression event updates O(1) (channel → voice slot lookup) | Code inspection | Review notes |
| 3 | No shared mutable expression state between voices | Code inspection | Review notes |

## AC-014-005: Regression and quality gates

- [ ] `cargo test --lib` green; clippy and fmt clean.
- [ ] 64-voice stress with interleaved MPE events: no panic, no NaN.
- [ ] Headless host test still passes.

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; no unrelated changes.
