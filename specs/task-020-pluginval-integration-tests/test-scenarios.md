# Test Scenarios — Task 020: Integration tests using pluginval CLI

Executable checks for QA. Run from the repository root.

## TS-020-001: Happy path (local)

**Steps:** build the release bundle, run the pluginval script.
**Expected:** exit code 0; report shows level ≥ 5 passed.
**Evidence:** pluginval log.

## TS-020-002: Failure detection

**Steps:** corrupt the bundle (delete `moduleinfo.json` or truncate the binary), run the script.
**Expected:** non-zero exit; report names the failure.
**Evidence:** pluginval log + exit code.

## TS-020-003: Path with spaces

**Steps:** run against `target/release/Periodic Instruments.vst3`.
**Expected:** works (quoting correct).
**Evidence:** log.

## TS-020-004: CI job

**Steps:** push a branch; open the Actions run.
**Expected:** pluginval job runs, uploads logs, is blocking.
**Evidence:** CI link.

## TS-020-005: CI failure propagation

**Steps:** push a branch with a deliberately broken bundle.
**Expected:** pluginval job fails and blocks the pipeline.
**Evidence:** CI link.

## TS-020-006: Checksum enforcement

**Steps:** swap the pluginval binary with a different one.
**Expected:** script refuses to run.
**Evidence:** script output.

## TS-020-007: Developer reproduction

**Steps:** follow `docs/testing.md` on a clean checkout.
**Expected:** commands succeed and produce the same result as CI.
**Evidence:** notes.

## Pass / Fail

**Pass:** AC-020-001 … 005 satisfied with evidence.
**Fail:** pluginval not runnable reproducibly, job non-blocking, no logs, or unchecked binary.
