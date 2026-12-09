# Test Scenarios — Task 134: AI-generated sample database

Executable checks for QA.

## TS-134-001: Validator happy path

**Steps:** run the validator on a complete pack.
**Expected:** passes with 94/94 elements and a per-element summary.
**Evidence:** validator output.

## TS-134-002: Validator negative matrix

**Steps:** run the validator on deliberately broken inputs: missing folder, wrong symbol, wrong Z, guidance mismatch, missing WAV, wrong sample rate, duplicate file hash, empty license.
**Expected:** each case fails with a distinct, actionable message.
**Evidence:** output per case.

## TS-134-003: WAV format analysis

**Steps:** analyze all files (header, peak, RMS, DC, loop points).
**Expected:** 48 kHz/24-bit, peak ≤ −1 dBFS, no DC, valid loops.
**Evidence:** CSV report.

## TS-134-004: Guidance traceability

**Steps:** for 5 random elements compare the manifest `guidance` with `docs/elements.md`.
**Expected:** identical strings.
**Evidence:** side-by-side table.

## TS-134-005: Duplicate detection

**Steps:** hash all files; group by hash.
**Expected:** no full sample set duplicated between elements; identical one-shots across elements flagged.
**Evidence:** hash report.

## TS-134-006: Family resemblance listening test

**Steps:** listen to all group-1 elements in sequence, then all lanthanides.
**Expected:** shared character within the family, distinct identity per element; notes recorded.
**Evidence:** listening notes.

## TS-134-007: Size budget

**Steps:** measure the total bytes.
**Expected:** within budget; report the percentage used.
**Evidence:** size report.

## TS-134-008: License audit

**Steps:** verify every manifest license ID maps to a license that permits redistribution.
**Expected:** all valid; summary table produced.
**Evidence:** audit table.

## TS-134-009: Loader API

**Steps:** resolve `(26, one-shot, C3)` and an unknown combination.
**Expected:** correct path for the valid one; a typed error for the unknown one.
**Evidence:** test output.

## Pass / Fail

**Pass:** AC-134-001 … 006 satisfied with evidence.
**Fail:** any untraceable or unlicensed sample, duplicate element sets, format violations, or a budget overrun.
