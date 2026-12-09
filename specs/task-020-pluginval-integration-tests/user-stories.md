# User Stories — Task 020: Integration tests using pluginval CLI

**Source issue:** #20 (`MVP-20`)
**Status:** GROOMED
**Labels:** `mvp`, `blocked` (the `blocked` label is stale: its only declared dependency, #1, is done)
**Code today:** `examples/headless_host.rs` (24 KB) and `tests/verify_plugin.rs` exist. `tests/verify_plugin.rs` is a `#[tokio::main] async fn main()` with no `#[test]`, so under the default test harness it never runs. CI runs the headless example with `continue-on-error: true`. `pluginval` is not used anywhere.

## Context

`pluginval` (Tracktion) is the industry-standard VST3 validator. It must run against the **packaged release bundle** (see #18), not the raw dev build, at a strictness level suitable for a release candidate.

## User Stories

### US-020-001: Reproducible pluginval command
**As a** developer
**I want** a script that runs pluginval against the built VST3 and exits non-zero on failure
**So that** validation is one command locally and in CI.

**Details:**
- Script `scripts/run_pluginval.ps1` (Windows) and `scripts/run_pluginval.sh` (Linux), or one Rust xtask.
- Downloads or locates the pinned pluginval binary (version fixed, checksum verified).
- Arguments: `--strictness-level 5` (minimum), `--validate-in-process` off, `--skip-gui-tests` configurable (GUI tests require a display; headless mode documented), plugin path.
- Exit code mirrors pluginval's result; logs saved to `target/pluginval/`.
- Works with `"Periodic Instruments.vst3"` paths containing spaces.

### US-020-002: Validation at release strictness
**As a** release engineer
**I want** pluginval to pass at the agreed strictness level with no errors
**So that** the bundle is known-good before a release.

**Details:**
- Level 5 minimum; level 10 if it passes reliably (record the achieved level).
- No errors; warnings triaged and documented.
- GUI tests either run on a display-enabled runner or are explicitly skipped with a documented reason.

### US-020-003: CI integration
**As an** on-call engineer
**I want** pluginval to run on every push/PR to feature branches
**So that** a broken bundle is caught immediately.

**Details:**
- New CI job after `build` (uses the packaged artifact from #18 or builds it).
- Windows and Linux where pluginval supports them; document platform support.
- Non-blocking only during the first rollout, then blocking (never `|| true` in the final state).
- Upload pluginval logs as artifacts.
- Cache the pluginval download.

### US-020-004: Local developer workflow
**As a** developer
**I want** documented prerequisites and expected output
**So that** I can reproduce a CI failure locally.

**Details** in `docs/testing.md` (or `docs/mvp.md`): pluginval version, download/checksum, command, strictness, known host-specific quirks, where logs are written.

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Pinning | pluginval version + checksum verified before execution. |
| CI time | Job ≤ 10 min including download/build. |
| Artifacts | Full pluginval log on failure (and on success, short retention). |
| Security | Binary downloaded from the official release URL over HTTPS; checksum checked. |

## Out of Scope

- Fixing plugin bugs found by pluginval (each becomes its own issue, linked).
- DAW-specific manual testing (covered by #18/#122).
- macOS runner (add when available).

## Dependencies

- Depends on #1 (done) → no remaining blocker. Confirm the `blocked` label is removed.
- Related: #18 (packaging/CI), #122 (DAW load verification).

## Definition of Ready (for SWE)

- [ ] This spec approved.
- [ ] pluginval version pinned.
- [ ] Decision: GUI tests skipped or display-enabled runner.
- [ ] #18 packaging script available (or a documented temporary bundle path).
