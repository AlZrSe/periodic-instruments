# User Stories — Task 130: Per-element instrument screen with standard controls and back-to-table navigation

**Source issue:** #130
**Status:** GROOMED
**Labels:** `enhancement`, `mvp`
**Code today:** `src/plugin/editor_vstgui.rs` + `vstgui/` (C++ VSTGUI editor) is the editor wired into the VST3 plugin; `src/plugin/editor_win32.rs` remains a Win32 fallback/diagnostic; the iced UI state lives in `src/ui/periodic_table/`.

## Context

The issue was written when the Win32 fallback was the active editor ("current Win32 editor path"). Since #133, the VSTGUI editor is the shipping UI. Grooming therefore defines the feature against the **VSTGUI editor as primary**, with the iced view updated for parity only if it is still built in tests. Parameter sync already exists: 6 parameters (`Master Gain`, `Element Selector`, `Mass`, `Reactivity`, `State`, `Radiance`) via `ParameterValues` + `ParamEvent`.

## User Stories

### US-130-001: Open the element screen from the periodic table
**As a** plugin user
**I want** clicking (or Enter on) an element cell to open that element's instrument screen
**So that** I can edit and play the selected element.

**Details:**
- Single click selects; opening the screen can be double-click or a visible "Open" affordance - decide and document. (Recommended: single click opens, Back returns; selection stays highlighted.)
- Keyboard: Enter/Space opens, Escape returns.
- Works for all 94 elements.

### US-130-002: Element identity on the screen
**As a** user
**I want** to see the selected element's symbol, name and atomic number (and group/period/block if space allows)
**So that** I always know what I'm editing.

**Details:**
- Data from `ElementRegistry::get(Z)`; no duplication of the element table in the UI code.
- Category/group color matches the periodic-table cell color.

### US-130-003: Standard instrument controls
**As a** musician
**I want** the element screen to show the standard controls (Mass, Reactivity, State, Radiance, Master Gain)
**So that** I can shape the sound without going back to the table.

**Details:**
- Five knobs with labels, value readout and the existing parameter ranges (Master Gain 0..2 linear / dB display; macros 0..1).
- Bidirectional sync with host parameters (automation moves the knob; the knob moves the host).
- Knob gestures: vertical/horizontal drag, Shift = fine, Ctrl/Cmd = reset to default, double-click = type a value (if the framework supports it).
- Values come from `ParameterValues`, changes go through the same `ParamEvent` path as automation - no parallel state.

### US-130-004: Back to the periodic table
**As a** user
**I want** a visible "Back" button (and Escape)
**So that** I can return to the table.

**Details:**
- Returning preserves the selected element highlight, scroll position and knob values.
- No element switch happens just by opening/closing the screen (the element is already selected).

### US-130-005: Stable in the host
**As a** user
**I want** screen switching to never crash the DAW
**So that it** remains usable in FL Studio and other hosts.

**Details:**
- No new window creation: the screen is a view state inside the existing embedded editor.
- Resize/DPI changes handled.
- Open/close 100× without handle or memory growth.

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Framework | VSTGUI editor primary; iced view parity optional (documented). |
| Thread safety | UI on the main thread; parameter updates via the existing queue/atomics. |
| Performance | Screen switch < 50 ms, no audio dropout. |
| Accessibility | Keyboard navigation and visible focus. |

## Out of Scope

- New DSP or element data changes.
- FX tab contents (covered by #10's UI follow-up).
- Preset browser screen (#15).
- Full redesign of the periodic table.

## Dependencies

- Related: #133 (editor architecture, done/closed), #11 (element switching), #10 (FX UI), #15 (preset screen).
- No hard dependency for the VSTGUI path; the iced parity part depends on #12 (done).

## Definition of Ready (for SWE)

- [ ] This spec approved.
- [ ] Decision: single-click vs double-click to open.
- [ ] Decision: iced parity included or deferred.
- [ ] VSTGUI editor builds locally.
