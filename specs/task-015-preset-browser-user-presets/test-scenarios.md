# Test Scenarios — Task 015: Preset Browser and User Presets

Executable checks for QA. Run from the repository root.

---

## TS-015-001: Browser opens and lists factory presets

**Steps:**
1. Launch headless host with plugin
2. Send `EditorMessage::OpenPresetBrowser` (or simulate toolbar click)
3. Verify browser view renders
4. Enumerate visible preset entries

**Expected:**
- Browser opens without error
- 94 factory entries present (H–Pu, Hydrogen dual-mode = 95 entries)
- Each entry has: atomic number, symbol, name, category color
- No file I/O on audio thread during open

**Evidence:** Headless test output + browser entry count

---

## TS-015-002: Group filter (1–18)

**Steps:**
1. Open browser
2. Select Group tab
3. For each group 1–18: select group → collect visible entries
4. Verify each entry's `ElementRegistry::get(z).group == selected_group`

**Expected:**
- Group 1: 7 entries (H, Li, Na, K, Rb, Cs, Fr) + H halogen mode = 8
- Group 2: 6 entries (Be, Mg, Ca, Sr, Ba, Ra)
- Group 18: 6 entries (He, Ne, Ar, Kr, Xe, Rn)
- All 94 elements accounted for across groups 1–18 + f-block

**Evidence:** Test output with group→element mapping

---

## TS-015-003: Period filter (1–7)

**Steps:**
1. Open browser
2. Select Period tab
3. For each period 1–7: select period → collect visible entries
4. Verify each entry's `ElementRegistry::get(z).period == selected_period`

**Expected:**
- Period 1: 2 entries (H, He)
- Period 2: 8 entries (Li–Ne)
- Period 4: 18 entries (K–Kr)
- Period 7: 32 entries (Fr–Og, but we only have up to Pu=94)

**Evidence:** Test output with period→element mapping

---

## TS-015-004: Block filter (s, p, d, f)

**Steps:**
1. Open browser
2. Select Block tab
3. For each block: s, p, d, f → collect visible entries
4. Verify block matches `ElementRegistry::get(z).block` (derived from group/period)

**Expected:**
- s-block: Groups 1–2 (14 elements: H, He, Li, Be, Na, Mg, K, Ca, Rb, Sr, Cs, Ba, Fr, Ra)
- p-block: Groups 13–18 (36 elements)
- d-block: Groups 3–12 (40 elements, Sc–Zn, Y–Cd, La–Lu? No, La–Lu are f-block, Hf–Hg)
- f-block: Lanthanides (Ce–Lu, 14) + Actinides (Th–Pu, 5) = 19 elements

**Evidence:** Test output with block→element mapping

---

## TS-015-005: Load factory preset changes sound

**Steps:**
1. Render 1 second of audio with Element = H (factory default)
2. Load factory preset for Fe (Z=26) via browser
3. Render 1 second of audio
4. Compare buffers (RMS, spectral centroid)

**Expected:**
- Two buffers differ significantly (RMS ratio > 2x or spectral centroid diff > 20%)
- No NaN/Inf in either buffer
- Element parameter = 26, macros = defaults (0.5 each)

**Evidence:** Exported WAVs + spectral analysis + parameter dump

---

## TS-015-006: Save user preset

**Steps:**
1. Set element = Au (Z=79), macros = (0.8, 0.3, 0.6, 0.9), hydrogen_mode = false
2. Open browser → click Save Preset
3. Fill dialog: name = "Golden Lead", author = "Test User", tags = "lead,bright"
4. Confirm save
5. Verify file exists in user preset sandbox dir
6. Parse JSON; verify all fields

**Expected:**
- File: `~/Documents/PeriodicInstruments/Presets/Golden Lead.json` (sanitized)
- JSON contains: `element_atomic_number: 79`, `macro_knobs: {mass:0.8, reactivity:0.3, state:0.6, radiance:0.9}`, `name: "Golden Lead"`, `author: "Test User"`, `tags: ["lead","bright"]`, `element_patch` present, `midi_learn_bindings` array
- `preset_version: 1`

**Evidence:** File path + parsed JSON dump

---

## TS-015-007: Load user preset restores full state

**Steps:**
1. Create user preset as in TS-015-006
2. Change plugin state: element = H, macros = (0.1, 0.1, 0.1, 0.1)
3. Load "Golden Lead" from browser
4. Verify all parameters restored

**Expected:**
- `element_atomic_number = 79`
- `hydrogen_mode = false`
- `macro_knobs = (0.8, 0.3, 0.6, 0.9)`
- `engine_kind` matches Au's category (TransitionMetal → Subtractive)
- `element_patch` matches Au's factory patch
- `midi_learn_bindings` restored (empty for this test)

**Evidence:** Parameter dump before/after + audio diff vs fresh Au load

---

## TS-015-008: User preset appears in correct periodic-table filter

**Steps:**
1. Save user preset from Fe (Z=26, Group 8, Period 4, d-block)
2. Open browser → Group tab → select Group 8
3. Verify "Golden Lead" (or Fe preset) appears in list
4. Repeat for Period 4 tab, d-block tab

**Expected:**
- User preset visible in Group 8, Period 4, d-block filters
- Not visible in other groups/periods/blocks
- Factory Fe preset also visible (two entries for same element)

**Evidence:** Browser entry list per filter

---

## TS-015-009: Search filters by name, element, author, tags

**Steps:**
1. Create user presets:
   - "Golden Lead" (Au, author="Alice", tags="lead")
   - "Iron Bass" (Fe, author="Bob", tags="bass,heavy")
   - "Neon Pad" (Ne, author="Alice", tags="pad,ambient")
2. Search "Gold" → expect 1 result (Golden Lead)
3. Search "Au" → expect 1 result (Golden Lead)
4. Search "author:Alice" → expect 2 results (Golden Lead, Neon Pad)
5. Search "lead" → expect 1 result (Golden Lead)
6. Search "bass" → expect 1 result (Iron Bass)
7. Search "pad" → expect 1 result (Neon Pad)
8. Search "heavy" → expect 1 result (Iron Bass)
9. Search "xyz" → expect 0 results
10. Clear search (Escape) → all 94+3 presets visible

**Expected:** Each search returns correct count and correct presets

**Evidence:** Test output with search query → result list

---

## TS-015-010: Search combines with active filter (AND logic)

**Steps:**
1. Search "Lead" (matches "Golden Lead")
2. Select Group 11 tab (Cu, Ag, Au)
3. Verify "Golden Lead" visible (Au is Group 11)
4. Select Group 8 tab (Fe, Ru, Os)
4. Verify "Golden Lead" NOT visible (Au not in Group 8)

**Expected:** Search results intersected with active filter

**Evidence:** Test output per filter+search combination

---

## TS-015-011: Browser open latency (cold and warm)

**Steps:**
1. Cold start: launch plugin, open browser immediately → measure time
2. Warm: close browser, reopen → measure time
3. Repeat with 0, 100, 500, 1000 user presets

**Expected:**
- Cold, 0 user presets: < 100 ms
- Cold, 500 user presets: < 100 ms (index cached)
- Warm, any count: < 16 ms (1 frame at 60 FPS)

**Evidence:** Benchmark timing log (mean of 10 runs)

---

## TS-015-012: Preset load latency

**Steps:**
1. Measure: UI thread deserialization time (Patch::from_json)
2. Measure: audio thread application time (set_component_state + 1 block)
3. Repeat for factory JSON, user JSON, VST3 binary

**Expected:**
- UI deserialization: < 2 ms
- Audio application: < 1 block (≤ 5 ms at 48 kHz / 256 samples)
- Zero allocations on audio thread during load

**Evidence:** Timing log + allocation counter

---

## TS-015-013: Path traversal rejection

**Steps:**
Attempt to save/load with malicious names:
1. `../../../etc/passwd`
2. `..\\..\\windows\\system32\\config\\sam`
3. `/absolute/path/to/file`
4. `symlink_target` (create symlink outside sandbox)
5. `name\x00null_byte.json`

**Expected:** All rejected with user-visible toast/error; no file written outside sandbox; no panic

**Evidence:** Test output showing rejection + sandbox integrity check

---

## TS-015-014: Filename sanitization

**Steps:**
Attempt to save with names:
1. `Normal Name` → `Normal Name.json`
2. `Name/with/slashes` → `Name_with_slashes.json`
3. `Name:with:colons` → `Name_with_colons.json`
4. `Name*with*stars` → `Name_with_stars.json`
5. `Name?with?questions` → `Name_with_questions.json`
6. `Name"with"quotes` → `Name_with_quotes.json`
7. `Name|with|pipes` → `Name_with_pipes.json`
8. `Name<with>angles` → `Name_with_angles.json`
9. 300-char name → truncated to 255 chars

**Expected:** All saved successfully with sanitized filenames; no filesystem errors

**Evidence:** Created file names listed

---

## TS-015-015: User preset CRUD (Create, Read, Update, Delete)

**Steps:**
1. **Create:** Save "Test Preset" → verify file + index
2. **Read:** Load "Test Preset" → verify state
3. **Update (Rename):** Rename to "Renamed Preset" → verify old file gone, new file exists, index updated
4. **Duplicate:** Duplicate "Renamed Preset" → verify "Copy of Renamed Preset" exists
5. **Delete:** Delete "Copy of Renamed Preset" → verify file gone, index entry gone
6. **Delete factory:** Attempt to delete factory preset → rejected, factory preset still present

**Expected:** All operations succeed/deny as expected; index consistent

**Evidence:** File system + index state after each step

---

## TS-015-016: Corrupted user preset handling

**Steps:**
1. Write invalid JSON to user preset dir: `{ not valid json`
2. Write valid JSON but wrong schema: `{"foo": "bar"}`
3. Write valid JSON but `preset_version: 999` (future)
4. Open browser → verify no crash, preset not listed (or listed with error badge)
5. Attempt to load corrupted preset → toast error, state unchanged

**Expected:** Graceful degradation; browser functional; no panic

**Evidence:** Test output + browser state

---

## TS-015-017: VST3 program list mapping

**Steps:**
1. Query plugin program count via VST3 `IComponentHandler::getProgramCount`
2. Enumerate program names 0..count-1
3. Verify programs 0–93 = factory presets (H–Pu, "Hydrogen Default" … "Plutonium Default")
4. Verify programs 94+ = user presets (alphabetical by name)
5. Send program change to program 5 (Boron) → verify element=5 loaded
6. Send program change to program 94 (first user preset) → verify user preset loaded

**Expected:** Program list matches spec; program changes load correct preset

**Evidence:** Pluginval or host test output

---

## TS-015-018: Rapid preset load stress test

**Steps:**
1. Start rendering audio (held chord)
2. Loop 100 times: load factory H → load factory Pu → load user preset A → load user preset B
3. Measure: no panic, no NaN, CPU stable, memory stable

**Expected:** Clean run; audio continuous; no clicks beyond #11 threshold

**Evidence:** Stress test log + audio recording snippet

---

## TS-015-019: Save/delete during playback

**Steps:**
1. Start rendering held note
2. Save preset → verify no audio glitch (RMS continuity)
3. Delete another preset → verify no audio glitch
4. Rename preset → verify no audio glitch

**Expected:** Audio thread uninterrupted; all file I/O on UI thread

**Evidence:** Audio glitch measurement (max |x[n]−x[n−1]| during I/O)

---

## TS-015-020: Quality gates

**Steps:**
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --lib
cargo test --test headless_host  # if exists
```

**Expected:** All clean

**Evidence:** Command output

---

## Pass / Fail Criteria

**Pass:** All AC-015-001 … 010 satisfied with evidence; TS-015-001 … 020 pass; no critical bugs.

**Fail:** Any AC unmet; any browser open > 100 ms cold; any audio thread allocation during preset load; any path traversal vulnerability; any panic/crash in test scenarios.

---

## Test Execution Order

1. Unit tests (TS-015-001–004, 009–010, 013–014, 016): `cargo test --lib preset_browser`
2. Integration tests (TS-015-005–008, 011–012, 015, 017–019): headless host harness
3. Stress tests (TS-015-018): separate benchmark binary
4. Quality gates (TS-015-020): CI pipeline
