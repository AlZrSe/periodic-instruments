# User Stories — Task 019: Documentation sync for MVP

**Source issue:** #19 (`MVP-19`)
**Status:** GROOMED
**Labels:** `mvp`, `documentation`
**Dependencies:** #8, #12 (done), #18 (open) → **blocked until #18 is done**.

## Context

Documentation has drifted from the code. Found during grooming:

- `README.md` says the UI is "**Resizable UI** built with **iced** (via nice-plug)" while the shipped VST3 editor is now VSTGUI-based (`src/plugin/editor_vstgui.rs` + `vstgui/`).
- README features list includes things that are not implemented yet (preset browser, MIDI learn, MPE) with no status markers.
- `docs/parameters.md` describes the parameter mapping; it must match `src/plugin/parameters.rs`.
- `docs/elements.md` is the sound-design source of truth and must match `src/elements/data.rs`.
- No `docs/mvp.md` quickstart/troubleshooting.
- No link check in CI.

## User Stories

### US-019-001: README reflects the implemented state
**As a** new user
**I want** the README to describe what the plugin actually does today
**So that** I don't look for features that don't exist.

**Details:**
- Replace "iced" UI claims with the actual architecture (VSTGUI editor; iced view where still used).
- Mark each feature as implemented / in progress / planned; no unchecked claim in the main description.
- Roadmap checkboxes updated.
- Keep install instructions (verified in #18).

### US-019-002: `docs/elements.md` ↔ `src/elements/data.rs` consistency
**As a** sound designer
**I want** the roster and the ElementSpec data to agree
**So that** the source of truth is real.

**Details:**
- All 94 elements present in both, same name/symbol.
- `sound_description`, `signature_fx`, `human_feel`, `orchestral_color` equal string-for-string.
- Group/period/block statements match (actinides only in f-block, H dual mode).
- A script/test compares the docs table with the registry and fails on drift (reuse the parser from the element verification tasks if one exists).

### US-019-003: `docs/mvp.md` quickstart + troubleshooting
**As a** user
**I want** one page with build, install, run, test and common problems
**So that** I can get sound quickly.

**Details:**
- Build requirements (Rust stable, VST3 SDK submodule, CMake on Linux).
- Build/test/bench/run commands.
- Install for Windows/Linux, DAW rescan.
- Troubleshooting: plugin not found, editor blank, silent output, missing VST3 SDK, CMake cache issues.

### US-019-004: Link and reference checking in CI
**As a** maintainer
**I want** CI to fail on broken markdown links and stale references
**So that** docs don't rot again.

**Details:**
- Link check for `README.md`, `docs/**`, `AGENTS.md` (relative paths exist; external links checked with a tolerant timeout/allow-list).
- A grep-based stale-term check (e.g. `iced` in the UI section) is optional but useful; document any intentional uses.

### US-019-005: Security posture summary
**As a** user
**I want** the README/docs to state known limitations and the security posture
**So that** expectations are set.

**Details:**
- Summary of unsigned builds, sandboxing, file access (user preset dir), and a link to `docs/security.md` (from #17).

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Accuracy | No claim that code does not implement. |
| Maintainability | Generated/checked where possible; manual review otherwise. |
| Accessibility | Markdown headings, table of contents for long docs. |

## Out of Scope

- Marketing website.
- Translating docs.
- Rewriting `docs/elements.md` content (only fixing drift).

## Definition of Ready (for SWE)

- [ ] #18 done (install instructions final).
- [ ] This spec approved.
- [ ] Link-checker choice agreed (e.g. `lychee`).
