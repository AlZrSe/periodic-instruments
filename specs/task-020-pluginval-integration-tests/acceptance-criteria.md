# Acceptance Criteria — Task 020: Integration tests using pluginval CLI

**Source issue:** #20 · Traceability: US-020-001 … US-020-004

## AC-020-001: Reproducible command (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Script runs pluginval on the release bundle and exits non-zero on failure | Run against a valid and a corrupted bundle | Exit codes |
| 2 | pluginval version pinned and checksum verified | Script inspection + log | Log line |
| 3 | Paths with spaces work | Run on `"Periodic Instruments.vst3"` | Log |
| 4 | Logs written to a known folder | File listing | Artifact |
| 5 | Strictness level configurable, default ≥ 5 | Script inspection | Review notes |

## AC-020-002: Validation result (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | pluginval passes at level ≥ 5 with no errors | CI log / local run | pluginval report |
| 2 | Achieved level recorded in docs | Doc inspection | Doc snippet |
| 3 | Warnings triaged (fixed, documented, or linked issue) | Issue list | Report |
| 4 | GUI test policy documented (run or skip with reason) | Doc inspection | Doc snippet |

## AC-020-003: CI integration (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | A CI job runs the script on push/PR | CI log | Workflow run |
| 2 | Job uploads pluginval logs as artifacts | CI log | Artifact |
| 3 | Job is blocking in the final state | CI log | Workflow run |
| 4 | pluginval download is cached | Workflow inspection | CI timing |

## AC-020-004: Local workflow (US-004)

- [ ] `docs/testing.md` (or `docs/mvp.md`) documents prerequisites, command and expected output.
- [ ] A developer can reproduce a CI pluginval failure from the docs.

## AC-020-005: Housekeeping

- [ ] `tests/verify_plugin.rs` is either converted to a real `#[test]` or marked `harness = false` so it actually runs (or removed with a reason).
- [ ] `blocked` label removed from the issue (dependency #1 done) once confirmed.
- [ ] No `|| true` / `continue-on-error` for the pluginval job in the final state.

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; pluginval report attached.
