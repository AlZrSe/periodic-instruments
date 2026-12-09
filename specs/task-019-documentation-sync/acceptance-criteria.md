# Acceptance Criteria — Task 019: Documentation sync for MVP

**Source issue:** #19 · Traceability: US-019-001 … US-019-005

## AC-019-001: README accuracy (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | UI architecture description matches the code (VSTGUI editor, iced where still used) | Grep + review | Diff |
| 2 | Every feature in the list is marked implemented / in progress / planned | Review | Doc snippet |
| 3 | Roadmap checkboxes match reality | Review | Doc snippet |
| 4 | No stale `iced` claim remains in the UI section | `rg -n 'iced' README.md` | Search output |

## AC-019-002: Roster consistency (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | 94 elements in both docs and registry, same names/symbols | Automated check script | Script output |
| 2 | Four sound fields equal string-for-string | Automated check | Script output |
| 3 | Group/period/block claims match the data | Automated check | Script output |
| 4 | The check runs in CI and fails on drift | CI log with injected drift | CI log |

## AC-019-003: `docs/mvp.md` (US-003)

- [ ] Build, test, bench, run commands documented and copy-pasteable.
- [ ] Windows/Linux install + DAW rescan documented.
- [ ] Troubleshooting covers at least: plugin not found, blank editor, no sound, missing VST3 SDK, CMake cache.
- [ ] Each command in the doc was executed successfully during QA.

## AC-019-004: Link checking (US-004)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Link checker runs in CI on docs changes | CI log | Workflow run |
| 2 | Broken relative link fails CI | Injected broken link | CI log |
| 3 | External-link policy documented (timeout/allow-list) | Doc inspection | Review notes |

## AC-019-005: Security posture (US-005)

- [ ] Unsigned-build caveat present.
- [ ] File-access scope documented (user presets).
- [ ] Link to `docs/security.md` (or a section until #17 lands).

## AC-019-006: Quality gates

- [ ] Markdown lint (if adopted) clean.
- [ ] All internal links resolve.
- [ ] No new markdown in the repository root except `README.md`/`AGENTS.md` (AGENTS.md policy).

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; docs reviewed by the product manager.
