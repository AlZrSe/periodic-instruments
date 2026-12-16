# Acceptance Criteria — Task 015: Preset Browser and User Presets

**Source issue:** #15 · Traceability: US-015-001 … US-015-009

---

## AC-015-001: Browser lists all 94 factory presets with periodic-table filters (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Browser UI opens from main toolbar/button | Manual + headless test | Screenshot / test log |
| 2 | Three filter tabs present: Group (1–18), Period (1–7), Block (s/p/d/f) | Code inspection + UI test | Review notes |
| 3 | Group tab: selecting Group 1 shows H, Li, Na, K, Rb, Cs, Fr (7 elements) | Unit test: filter by group | Test output |
| 4 | Period tab: selecting Period 4 shows K–Kr (18 elements) | Unit test: filter by period | Test output |
| 5 | Block tab: s-block shows Groups 1–2; p-block shows Groups 13–18; d-block shows Groups 3–12; f-block shows Lanthanides+Actinides | Unit test: filter by block | Test output |
| 6 | Each entry shows: symbol, name, atomic number, category color badge | UI test | Screenshot |
| 7 | Hydrogen appears twice in Group 1 (alkali mode / halogen mode) | Unit test | Test output |
| 8 | Clicking factory preset entry loads it (element + macros + FX) | Integration test | Audio diff + param check |
| 9 | Browser keyboard navigable (Tab, arrows, Enter) | Manual + UI test | Test log |

---

## AC-015-002: Save current patch as user preset (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | "Save Preset" button opens dialog with name (required), author (optional), tags (optional) | UI test | Screenshot |
| 2 | Name validation: non-empty, ≤255 chars, sanitized filename | Unit test | Test output |
| 3 | Save writes JSON to sandboxed user preset directory | File system check | Written file path + content |
| 4 | JSON contains: full `Patch` (element, macros, element_patch, engine overrides, MIDI learn, metadata) | JSON parse + field check | Parsed object dump |
| 5 | Overwrite confirmation shown if name exists | UI test | Screenshot |
| 6 | Preset appears in browser immediately after save (index updated) | Integration test | Browser list includes new preset |
| 7 | User preset visually distinguished from factory (icon/badge) | UI test | Screenshot |

---

## AC-015-003: Browse and load user presets (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | User presets appear in same browser under correct periodic-table filters | Unit test: filter by element's group/period/block | Test output |
| 2 | Loading user preset restores: element, hydrogen_mode, macro_knobs, engine_kind, element_patch, engine-specific patches, midi_learn_bindings | Integration test: load → verify all params | Param dump + audio diff |
| 3 | Context menu (right-click) on user preset: Rename, Delete, Duplicate | UI test | Screenshot + action verification |
| 4 | Rename updates index and file name | File system + index check | Updated files |
| 5 | Delete removes file and index entry; factory presets cannot be deleted | File system check | File gone, index clean |
| 6 | Duplicate creates new file with "Copy of " prefix | File system check | New file exists |

---

## AC-015-004: Search and quick-filter (US-004)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Search box at top of browser | UI test | Screenshot |
| 2 | Debounced 150 ms; no search on every keystroke | Code inspection + timing test | Review notes + log |
| 3 | Matches: preset name, element name, element symbol, author, tags (case-insensitive) | Unit test: 5 match types | Test output |
| 4 | Results show "N presets found" count | UI test | Screenshot |
| 5 | Escape clears search; Enter focuses first result | UI test | Test log |
| 6 | Search combines with active filter tab (AND logic) | Unit test | Test output |

---

## AC-015-005: Lazy-load metadata; fast browser open (US-005)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Factory preset list: zero file I/O, derived from `ElementRegistry` | Code inspection (`rg std::fs`) | Search output |
| 2 | User preset index: `presets_index.json` caches metadata (name, element, category, author, tags, modified, size) | File inspection | Index file content |
| 3 | Index rebuilt on first run; updated incrementally on save/delete/rename | Integration test: add/delete → index updated | Index diff |
| 4 | Full `Patch` deserialization ONLY on load (not on list/search) | Code inspection + allocation check | Search output |
| 5 | Browser open (cold, 500 user presets): < 100 ms | Benchmark test | Timing log |
| 6 | Browser open (warm): < 16 ms | Benchmark test | Timing log |

---

## AC-015-006: Thread-safe file I/O; audio thread receives events only (US-006)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | All `std::fs` calls in UI thread (browser, save, load, delete, index) | Code inspection (`rg std::fs` + thread check) | Search output |
| 2 | Preset load: UI deserializes → `ParamEvent::LoadPreset(patch)` via lock-free queue → audio applies at block boundary | Code inspection + integration test | Review notes + test |
| 3 | Audio thread: zero file handles, zero mutexes, zero allocations during preset load | Allocation harness + code review | Counter output |
| 4 | Save: UI serializes current state → writes JSON → updates index | Code inspection | Review notes |

---

## AC-015-007: Path validation and sandboxing (US-007)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | User preset dir resolved at init: Win=`Documents/PeriodicInstruments/Presets`, Mac=`~/Music/PeriodicInstruments/Presets`, Linux=`~/.local/share/PeriodicInstruments/Presets` | Code inspection + platform test | Resolved path log |
| 2 | All paths normalized; `..` rejected; symlinks rejected; absolute paths rejected | Unit test: 10 attack vectors | Test output |
| 3 | Filename sanitization: alphanumeric, space, hyphen, underscore only; max 255 chars | Unit test | Test output |
| 4 | Index file stored inside sandbox dir | File system check | Path verification |
| 5 | Attempted traversal shows user-visible toast/error (not panic) | Integration test | Toast screenshot |

---

## AC-015-008: Preset load applies at block boundary (US-008)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Element switch + macro updates applied at next block boundary (reuse #11 flow) | Integration test: timestamp apply point | Log/assertion |
| 2 | Click-free: max |x[n]−x[n−1]| below threshold after load | Audio measurement | Delta measurement |
| 3 | Macro smoothers reset to new values immediately (no smoothing) | Code inspection + test | Review notes |
| 4 | Voice reset policy: hard reset or ≤5 ms fade (per #11) | Test from #11 | Prior evidence |

---

## AC-015-009: DAW preset integration (VST3 program list) (US-009)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | `getComponentState`/`setComponentState` round-trip preserves full state | Unit test (existing) | Test output |
| 2 | VST3 program list: programs 1–94 = factory presets (H–Pu) | Host test (pluginval/DAW) | Program list dump |
| 3 | Programs 95+ = user presets (alphabetical by name) | Host test | Program list dump |
| 4 | Program change from host loads correct preset (same path as UI) | Host automation test | Audio + param verification |
| 5 | Program name = preset name (factory: "Hydrogen Default"; user: custom) | Host test | Program name list |

---

## AC-015-010: Stress and stability

- [ ] 500 user presets: browser open < 100 ms, search < 50 ms, memory < 50 MB
- [ ] 100 rapid preset loads (alternating factory/user) while playing: no panic, no NaN, stable CPU
- [ ] Save/delete/rename during playback: no audio glitches
- [ ] Corrupted user preset JSON: rejected gracefully, toast shown, browser unaffected
- [ ] `cargo test --lib` green; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --check` clean

---

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; no unrelated changes; git tree clean; branch `task/015-preset-browser-user-presets` ready for PR.
