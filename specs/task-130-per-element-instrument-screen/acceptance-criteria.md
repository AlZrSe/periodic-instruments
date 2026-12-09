# Acceptance Criteria — Task 130: Per-element instrument screen

**Source issue:** #130 · Traceability: US-130-001 … US-130-005

## AC-130-001: Open from the table (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Clicking an element opens its screen | DAW/editor manual test | Screenshot/video |
| 2 | Enter/Space opens, Escape returns | Keyboard test | Video |
| 3 | Works for a sample across the table (H, Fe, La, Au, Pu) and all 94 via automated loop if possible | Manual + automated | Screenshots/test output |
| 4 | Selection highlight stays in sync | Visual test | Screenshot |

## AC-130-002: Identity (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Symbol, name, atomic number displayed and correct | Compare with `ElementRegistry` | Screenshot + test |
| 2 | No duplicated element table in UI code | Code inspection | Review notes |
| 3 | Color matches the periodic-table cell for the element | Visual test | Screenshot |

## AC-130-003: Controls (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Five controls present with correct labels/ranges | Visual + parameter dump | Screenshot |
| 2 | Knob → host parameter (automation records) | DAW automation test | Video |
| 3 | Host automation → knob moves | DAW automation test | Video |
| 4 | Shift fine, Ctrl reset, double-click entry work (where supported) | Interaction test | Video |
| 5 | No parallel parameter state (single source `ParameterValues`) | Code inspection | Review notes |

## AC-130-004: Back navigation (US-004)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Back button and Escape return to the table | Manual test | Video |
| 2 | Selected element, scroll and knob values preserved | Manual test | Video |
| 3 | Opening/closing the screen does not change the element selector | Parameter dump before/after | Test output |

## AC-130-005: Stability (US-005)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | No crash in FL Studio (Win32/VSTGUI path) | DAW test | Screenshot |
| 2 | No crash in Reaper/Bitwig if available | DAW test | Screenshots |
| 3 | 100 open/close cycles: no handle/memory growth, no crash | Stress test | Before/after measurements |
| 4 | Resize and DPI change while on the screen: no glitch | Manual test | Screenshots |

## AC-130-006: Quality gates

- [ ] VSTGUI editor builds in release.
- [ ] `cargo test --all` green; clippy and fmt clean.
- [ ] No new warnings in the C++ build.

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; PM acceptance from the user's perspective.
