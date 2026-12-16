# User Stories — Task 015: Preset Browser and User Presets

**Source issue:** #15 (`MVP-15`)
**Status:** GROOMED
**Labels:** `mvp`

## Context

The plugin already has:
- A complete `Patch` serialization format (JSON + VST3 IBStream/bincode) in `src/core/patch.rs`
- Factory preset generation for all 94 elements in `scripts/generate_presets.rs`
- `Processor::load_factory_preset()` that loads JSON or falls back to defaults
- VST3 `getComponentState`/`setComponentState` for DAW project/preset save/restore
- UI messages `SavePresetRequested` and `LoadPresetRequested(Option<u8>)` in `PeriodicTableMessage`
- ElementRegistry with all 94 elements categorized by group (1–18), period (1–7), and block (s/p/d/f)

What's missing: a **browser UI** to discover, filter, and load presets — both the 94 factory defaults and user-saved presets — organized by the periodic table's natural structure.

## User Stories

### US-015-001: Browse factory presets by periodic-table organization
**As a** sound designer
**I want** to open a browser that lists all 94 factory presets grouped by periodic-table group, period, and block
**So that** I can find instruments by chemical family (e.g., "all Alkali Metals", "Period 4 Transition Metals", "Lanthanides")

**Details:**
- Browser opens as a modal/panel from the main UI (toolbar button or keyboard shortcut)
- Three filter tabs: **Group** (1–18), **Period** (1–7), **Block** (s, p, d, f)
- Each tab shows a grid/list of matching elements with symbol, name, atomic number, category color
- Selecting an entry loads that element's factory preset (element + macro knobs + signature FX chain)
- Hydrogen (Z=1) shows both alkali and halogen modes as separate entries

### US-015-002: Save current patch as a user preset
**As a** musician
**I want** to save my current sound (element, macro knobs, engine overrides, MIDI learn bindings) as a named user preset
**So that** I can recall it later in any project

**Details:**
- "Save Preset" button in browser (and/or main UI toolbar)
- Opens a dialog: name (required), author (optional), tags (optional, comma-separated)
- Saves to a sandboxed user preset directory (e.g., `~/Documents/PeriodicInstruments/Presets/` or platform equivalent)
- File format: JSON (human-readable, versioned via `preset_version`)
- Overwrite confirmation if name exists
- Preset metadata stored alongside patch data for filtering/sorting

### US-015-003: Browse and load user presets
**As a** musician
**I want** to see my saved presets in the browser, filtered by the same periodic-table criteria
**So that** I can find my custom sounds alongside factory defaults

**Details:**
- User presets appear in the same browser, visually distinguished (e.g., user icon, different row style)
- Filtering works identically: a user preset saved from "Iron (Fe)" appears under Group 8, Period 4, d-block
- Loading a user preset restores: element, hydrogen mode, macro knobs, engine kind, full `element_patch`, engine-specific overrides, MIDI learn bindings
- User presets can be renamed, deleted, or duplicated from the browser context menu

### US-015-004: Search and quick-filter presets
**As a** power user
**I want** a text search box that filters presets by name, element symbol, author, or tags
**So that** I can jump directly to "Gold pad" or "author:John" without navigating the table

**Details:**
- Search input at top of browser, debounced (150 ms)
- Matches: preset name, element name/symbol, author, tags (case-insensitive substring)
- Results update live; shows "N presets found" count
- Escape clears search; Enter focuses first result

### US-015-005: Lazy-load preset metadata; avoid loading all audio resources upfront
**As a** plugin architect
**I want** the browser to scan and display preset metadata (name, element, category, author) without deserializing full patches or loading samples/wavetables/IRs
**So that** opening the browser is fast (< 100 ms) even with hundreds of user presets

**Details:**
- Factory presets: metadata derived from `ElementRegistry` (no file I/O needed for list)
- User presets: index file (`presets_index.json`) caches metadata (name, element, category, author, tags, modified date, file size)
- Index rebuilt on first run, then updated incrementally on save/delete/rename
- Full `Patch` deserialization only happens when user **loads** a preset

### US-015-006: Thread-safe file I/O; audio thread receives change events only
**As a** plugin architect
**I want** all file I/O (scan, read, write, delete) to happen on the host/UI thread
**So that** the audio thread never blocks and only receives parameter-change events

**Details:**
- Browser runs in UI thread (iced event loop)
- Preset load: UI thread deserializes `Patch` → sends `ParamEvent::LoadPreset(patch)` via lock-free queue → audio thread applies at block boundary (reuses existing `set_component_state` logic)
- Save: UI thread serializes current state to `Patch` → writes JSON to user preset dir → updates index
- No file handles or mutexes on audio thread

### US-015-007: Path validation and sandboxing
**As a** security-conscious developer
**I want** all user preset file operations confined to a dedicated sandbox directory
**So that** malicious or buggy preset files cannot escape via path traversal

**Details:**
- User preset directory resolved once at plugin init (platform standard: Windows `Documents`, macOS `~/Music`, Linux `~/.local/share`)
- All paths normalized and checked: must be inside sandbox dir; reject `..`, symlinks, absolute paths
- File names sanitized: alphanumeric, spaces, hyphens, underscores only; max 255 chars
- Index file stored inside sandbox dir

### US-015-008: Preset load applies instantly at block boundary
**As a** musician
**I want** selecting a preset to switch the element, macros, and engine immediately (within one audio block)
**So that** I can audition presets in real time while playing

**Details:**
- Reuses existing `ParamEvent::ElementChanged` + macro parameter updates + `set_component_state` flow
- Block-boundary application (already implemented in #11)
- Click-free voice reset policy (already implemented in #11)
- Macro smoother reset to new values (no smoothing on preset load)

### US-015-009: DAW preset integration works transparently
**As a** producer
**I want** the DAW's built-in preset browser (VST3 program list) to show factory presets and my user presets
**So that** I can use host preset management without opening the plugin UI

**Details:**
- `getComponentState`/`setComponentState` already implement full state save/restore
- VST3 program list: export factory presets as programs 1–94; user presets as programs 95+
- Program change from host → loads corresponding preset (same path as UI load)
- Program name = preset name (factory: "Hydrogen Default"; user: custom name)

## Non-Functional Requirements

| Requirement | Detail |
|-------------|--------|
| Browser open latency | < 100 ms (cold), < 16 ms (warm) |
| Preset load latency | < 5 ms UI thread + 1 audio block |
| Search debounce | 150 ms |
| Max user presets | 10,000 (index scales linearly) |
| File I/O thread | UI/host thread only |
| Audio thread allocations | Zero during preset load (reuse existing buffers) |
| Path traversal | Rejected with user-visible error (toast) |
| JSON schema version | `preset_version` field for migration |

## Out of Scope

- Cloud sync / preset sharing
- Preset import/export (ZIP, .fxp, etc.) — can be added later
- Batch operations (multi-select delete, etc.)
- Audio preview without loading (would require off-line render)
- A/B comparison within browser

## Dependencies

- **#11** Runtime element switching and patch loading (DONE) — provides block-boundary element switch, click-free reset, `set_component_state`
- **#12** iced UI with periodic-table view and macros (DONE) — provides `PeriodicTableView`, `EditorState`, `PeriodicTableMessage` with `SavePresetRequested`/`LoadPresetRequested`
- **ElementRegistry** (Task 008) — provides category, group, period, block for filtering
- **Patch serialization** (`src/core/patch.rs`) — JSON + bincode/VST3 format

## Definition of Ready (for SWE)

- [ ] This spec approved by PM
- [ ] User preset directory resolution agreed (platform specifics)
- [ ] Index file format agreed
- [ ] VST3 program list mapping agreed (factory 1–94, user 95+)
