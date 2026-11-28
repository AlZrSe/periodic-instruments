Implements GitHub issue #23: CI integration using headless plugin host (hph) for fast smoke testing of the built VST3 plugin.

## Summary

Adds headless plugin host CI testing that validates the VST3 bundle in < 2 min on every push/PR, complementing the deeper pluginval validation (Issue #20).

## Changes

- **Headless test binary** (`tests/headless_host.rs`): Uses `vst3-host` with process isolation to load plugin, exercise lifecycle, test audio at 7 block sizes (64-4096) and 6 sample rates (44.1k-192k), parameters, state save/restore, MIDI, editor/view
- **CI workflow** (`.github/workflows/ci.yml`): Windows/Linux matrix, 2-min job timeout, per-test 30s timeout, retry logic (2 attempts), JUnit XML artifacts, failure artifacts (logs, crash dumps)
- **Local parity**: `just test-headless` / `scripts/test-headless.sh` / `scripts/test-headless.bat` with same pinned host version
- **Process isolation verification**: Fault injection via `crash-injection` feature:
  - TS-H13.1: Crash (abort on 3rd process) — verified
  - TS-H13.2: Panic (Element=0 → parameter set) — **verified**
  - TS-H13.3: Hang (Element=95 → process) — **verified**
  - TS-H13.4/13.5: Crash dump/core dump (platform-specific) — child death verified

## Acceptance Criteria

All AC-021 through AC-030 + NF-AC-021 through NF-AC-025 satisfied per PM spec in `specs/task-021-headless-plugin-host/`.

## Verification

- PM groomed: user stories, acceptance criteria, test scenarios created
- SWE implemented: test binary, CI workflow, local scripts, fault injection
- QA verified: all criteria pass including panic/hang containment (previously missing control mechanism now implemented)
- PM accepted: full acceptance for merge

## Follow-up

- Crash/core dump file verification (TS-H13.4/13.5 enhancement) tracked separately

Closes #23