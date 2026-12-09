# Acceptance Criteria — Task 015: Preset browser and user presets

**Source issue:** #15 · Traceability: US-015-001 … US-015-005

## AC-015-001: Preset model (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | `Preset` serializes/deserializes with `serde` losslessly for all fields | Round-trip unit test | Test output |
| 2 | `schema_version` is written and checked on load | Unit test with old/unknown version | Test output |
| 3 | Invalid element (0, 95) or out-of-range macro values are rejected | Unit test | Test output |
| 4 | Unknown JSON fields are ignored (forward compatibility) | Unit test | Test output |

## AC-015-002: Factory presets (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Exactly 94 factory presets, one per atomic number 1..=94 | Unit test | Test output |
| 2 | Each is generated from the element default, not duplicated files | Code inspection | Review notes |
| 3 | Group/period/block metadata comes from `ElementSpec` | Unit test | Test output |

## AC-015-003: Browser UI (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Lists all factory presets with name, symbol, Z | UI test/screenshot | Screenshot |
| 2 | Filters by group, period, block, category work and combine | UI test | Screenshots |
| 3 | Text filter is case-insensitive | UI test | Screenshot |
| 4 | Keyboard navigation selects and loads | UI test | Screenshot/video |
| 5 | User presets section shows save/delete actions | UI test | Screenshot |

## AC-015-004: Loading (US-004)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Loading sets element, 4 macros and master gain at a block boundary | Integration test | Test output |
| 2 | Periodic-table highlight follows the loaded element | UI test | Screenshot |
| 3 | Invalid preset is rejected without partial apply | Unit test | Test output |
| 4 | Load uses the shared parameter/queue path | Code inspection | Review notes |

## AC-015-005: User presets (US-005)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Save writes a valid JSON file in the user preset dir | Integration test (temp dir) | File dump |
| 2 | Overwrite and delete work | Integration test | File dump |
| 3 | Path traversal (`..`, absolute path, separators) is rejected | Negative test | Test output |
| 4 | Corrupt/oversized file shows an error, no panic | Negative test | Test output |
| 5 | No file I/O on the audio thread | Code inspection | Review notes |

## AC-015-006: Quality gates

- [ ] `cargo test --lib preset` green; clippy and fmt clean.
- [ ] No new dependencies beyond serde/serde_json already present (or justified).

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; no unrelated changes.
