# Test Scenarios — Task 015: Preset browser and user presets

Executable checks for QA. Run from the repository root.

## TS-015-001: Serialization round-trip

**Steps:** serialize a preset with all fields, deserialize, compare; repeat with an unknown extra field and a missing optional field.
**Expected:** equal presets; unknown fields ignored; missing optionals default.
**Evidence:** test output.

## TS-015-002: Factory preset inventory

**Steps:** enumerate factory presets.
**Expected:** 94 entries, atomic numbers 1..=94 exactly once, names `"{Z} {Symbol} {Name}"`.
**Evidence:** table dump.

## TS-015-003: Filter matrix

**Steps:** apply each filter alone and in combination (e.g. group 1 + period 6 + block s).
**Expected:** the result equals the set computed from `ElementSpec` metadata.
**Evidence:** screenshots + expected/actual table.

## TS-015-004: Load behavior

**Steps:** load a preset for Fe with macros (0.1, 0.2, 0.3, 0.4).
**Expected:** element selector = 26, macros match, highlight moves to Fe, audio changes; apply happens at a block boundary.
**Evidence:** parameter dump + screenshot.

## TS-015-005: Invalid preset

**Steps:** load a file with element = 0 and element = 95.
**Expected:** rejected with an error message; previous state unchanged.
**Evidence:** test output.

## TS-015-006: User preset file operations

**Steps:** save "My Lead", overwrite it, list, delete it.
**Expected:** file present/updated/removed correctly; JSON valid.
**Evidence:** directory listing before/after.

## TS-015-007: Path traversal

**Steps:** try names `../../evil`, `C:\\Windows\\evil`, `a/b`, `con`, empty string.
**Expected:** rejected or sanitized; nothing written outside the preset dir.
**Evidence:** test output + directory listing.

## TS-015-008: Corrupt/oversized file

**Steps:** place invalid JSON and a 100 MB file in the preset dir; open the browser.
**Expected:** both listed as invalid or skipped with an error; no panic, no UI freeze.
**Evidence:** log output.

## TS-015-009: Thread safety

**Steps:** load/save presets from the host thread while audio processing runs.
**Expected:** no race; element switch applied at block boundary; no allocation in the audio path.
**Evidence:** TSan/allocator output.

## TS-015-010: Quality gates

**Steps:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --lib`
**Expected:** clean.
**Evidence:** command output.

## Pass / Fail

**Pass:** AC-015-001 … 006 satisfied with evidence.
**Fail:** fewer/more than 94 factory presets, partial apply, path traversal accepted, file I/O on the audio thread, or a crash on corrupt input.
