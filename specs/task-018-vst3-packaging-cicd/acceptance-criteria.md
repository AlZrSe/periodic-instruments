# Acceptance Criteria — Task 018: VST3 packaging and CI/CD pipeline

**Source issue:** #18 · Traceability: US-018-001 … US-018-005

## AC-018-001: Bundle (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Packaging script exists and is used by CI and locally | Code inspection + CI log | Script path + log |
| 2 | Windows layout: `Contents/x86_64-win/*.vst3` + `Contents/Resources/moduleinfo.json` | Script smoke test | Directory listing |
| 3 | Linux layout: `Contents/x86_64-linux/lib*.so` + `moduleinfo.json` | Script smoke test | Directory listing |
| 4 | `moduleinfo.json` is generated from plugin constants, valid JSON, correct name/vendor/version/category/CID | Unit test + `cat` output | JSON dump |
| 5 | Two consecutive packaging runs are byte-identical (excluding timestamps) | Script comparison | Checksums |

## AC-018-002: Blocking gates (US-002)

| # | Criterion | Verification | Evidence |
|---|---|---|---|
| 1 | Clippy step fails the job on warnings (no `|| true`) | Injected warning test | CI log |
| 2 | Test step fails the job on a failing test | Injected failing test | CI log |
| 3 | `fmt` job exists | CI log | Workflow run |
| 4 | Toolchain pinned and `Cargo.lock` committed | File inspection | Snippets |
| 5 | Cache configured; job timeouts set | Workflow inspection | Snippet |

## AC-018-003: Release (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Tag `v*` triggers the release workflow | Test tag on a fork/branch | Workflow run |
| 2 | Per-platform zip artifacts attached to the GitHub Release | Release page | Release link |
| 3 | SHA-256 checksums published | Release page | Checksum file |
| 4 | Bundle contains README install instructions and LICENSE | Artifact inspection | Listing |
| 5 | Unsigned-build caveat documented | README | Doc link |

## AC-018-004: Install verified (US-004)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | CI loads the packaged artifact in the headless host | CI log | Test output |
| 2 | README steps match the script output | Manual review | Review notes |
| 3 | Manual DAW checklist recorded for at least FL Studio (Windows) and Reaper (Linux, if available) | Release notes | Checklist |

## AC-018-005: On-call docs (US-005)

- [ ] Triage guide exists for each CI job.
- [ ] No bypass flags remain in the workflow.
- [ ] Rerun policy documented.

## AC-018-006: Quality gates

- [ ] CI summary job fails when any required job fails.
- [ ] No workflow-level `|| true` remains for required steps.

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; a test tag produced a complete release.
