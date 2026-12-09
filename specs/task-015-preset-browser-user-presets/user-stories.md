# User Stories — Task 015: Preset browser and user presets

**Source issue:** #15 (`MVP-15`)
**Status:** GROOMED
**Labels:** `mvp`
**Code today:** no preset model or browser exists. `src/ui/` only contains the periodic table view; `src/plugin/parameters.rs` holds the 6 parameters; `serde`/`serde_json` are already dependencies.

## Context

The browser must be organized by the periodic table (group, period, block) and load both factory element patches and user presets. It depends on runtime element switching (#11) and the UI shell (#12 → superseded by the VSTGUI editor work #133/#130). File I/O must stay on the host thread; the audio thread only receives change events.

## User Stories

### US-015-001: Preset model and serialization
**As a** developer
**I want** a versioned `Preset` struct (element, 4 macro values, master gain, optional FX settings, name, author, tags, category)
**So that** factory and user presets share one format.

**Details:**
- `Preset { schema_version, name, element: u8 (1..=94), macros: [f32; 4], master_gain: f32, fx: Option<...>, tags, created_at }`.
- `serde` JSON with `schema_version`; unknown fields ignored; invalid element/values rejected on load.
- Round-trip is lossless for the fields above.

### US-015-002: Factory presets for all 94 elements
**As a** musician
**I want** one factory default preset per element
**So that** the browser always lists all 94 instruments.

**Details:**
- Generated from the element defaults (`MacroKnobs::DEFAULT` + element spec), not hand-maintained files.
- Named `"{Z} {Symbol} {Name}"`; grouped by `ElementSpec` group/period/block.
- A test asserts 94 factory presets, one per atomic number.

### US-015-003: Browser UI with periodic-table filters
**As a** musician
**I want** to browse presets by group, period and block with a text filter
**So that** I can find an element quickly.

**Details:**
- Screen in the editor (VSTGUI primary; iced view kept in sync if it is still built).
- Filter chips: group (1–18), period (1–7), block (s/p/d/f), category (alkali, halogen, noble gas, lanthanide, actinide…).
- Shows name, element symbol, Z, tags; selected row preview.
- Keyboard navigation and a "Load" action; "Save user preset" and "Delete" for user presets.

### US-015-004: Loading a preset
**As a** musician
**I want** loading a preset to set the element and macros
**So that** the instrument immediately sounds like the preset.

**Details:**
- Load goes through the same parameter/queue path as automation (#11), not a parallel path.
- Element selector, 4 macros and master gain are applied atomically at a block boundary.
- The periodic table selection/highlight updates to match.
- If the referenced element is invalid, the load is rejected with an error state (no partial apply).

### US-015-005: User presets on disk
**As a** producer
**I want** to save, overwrite and delete my own presets
**So that** I can keep my sounds.

**Details:**
- Directory: OS user-preset dir under the plugin data folder (e.g. `%APPDATA%\\AlZrSe\\Periodic Instruments\\Presets\\` on Windows, `~/.local/share/...` on Linux), sandboxed.
- Filename sanitized; **reject path traversal** (`..`, absolute paths, separators).
- File I/O only on the host thread; the audio thread gets a queued change.
- Errors (permission, corrupt file) surfaced in the UI, never panic.

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Load time | Preset load < 16 ms on the host thread; audio-thread apply ≤ 1 block. |
| Memory | Lazy-load preset bodies; only metadata for the list. |
| Robustness | Corrupt/oversized preset files rejected with a clear error. |
| Thread safety | File I/O host thread only; audio thread lock-free. |

## Out of Scope

- Preset sharing/import from a URL.
- FX preset content beyond storing the existing chain config.
- Full MIDI learn integration.

## Dependencies

- Depends on #11 (runtime switching), #12 (UI shell; note the editor migration #133/#130).
- Blocks #19 (documentation sync).

## Definition of Ready (for SWE)

- [ ] This spec approved.
- [ ] Preset schema reviewed.
- [ ] User-preset directory convention approved.
- [ ] Browser screen design agreed (see #130).
