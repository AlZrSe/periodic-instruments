# Test Scenarios — Task 019: Documentation sync for MVP

Executable checks for QA. Run from the repository root.

## TS-019-001: README claims audit

**Steps:** for each bullet in README's Features section, find the implementing code or mark it planned.
**Expected:** every bullet has a status and a code reference or a "planned" marker.
**Evidence:** audit table.

## TS-019-002: UI architecture statement

**Steps:** `rg -n 'iced|VSTGUI|vstgui' README.md src/plugin/`.
**Expected:** README describes VSTGUI as the editor and iced only where it is still used.
**Evidence:** search output + diff.

## TS-019-003: Roster drift check

**Steps:** run the docs↔registry consistency script.
**Expected:** 94/94 elements, 0 string mismatches.
**Evidence:** script output.

## TS-019-004: Drift check fails on injected drift

**Steps:** temporarily change one sound string in `docs/elements.md`; run the check.
**Expected:** non-zero exit naming the element and field.
**Evidence:** command output; revert after.

## TS-019-005: mvp.md commands

**Steps:** execute each command block in `docs/mvp.md` on a clean checkout.
**Expected:** all succeed (build, test, bench, headless host where applicable).
**Evidence:** command output per block.

## TS-019-006: Link check

**Steps:** run the link checker; then add a broken relative link and run again.
**Expected:** first run green, second fails.
**Evidence:** both outputs.

## TS-019-007: Troubleshooting validity

**Steps:** reproduce 2 documented problems (e.g. missing VST3 SDK, blank editor) and follow the doc.
**Expected:** the documented fix works.
**Evidence:** notes + screenshots.

## Pass / Fail

**Pass:** AC-019-001 … 006 satisfied with evidence.
**Fail:** any stale claim, any roster mismatch, a broken link check missing from CI, or unverified quickstart commands.
