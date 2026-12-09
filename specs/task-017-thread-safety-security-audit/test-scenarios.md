# Test Scenarios — Task 017: Thread-safety and security audit

Executable checks for QA. Run from the repository root.

## TS-017-001: Allocation counter

**Steps:** run the allocation test that drives `process()` with a note, a parameter change, an element switch, a CC and FX enabled.
**Expected:** 0 allocations after warm-up; any exception is documented with an issue link.
**Evidence:** counter output.

## TS-017-002: TSan

**Steps:** `RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test --target x86_64-unknown-linux-gnu` on the concurrency tests.
**Expected:** no data-race report.
**Evidence:** TSan log.

## TS-017-003: Concurrent stress

**Steps:** 8 threads hammer parameters/MIDI/switch while the audio loop runs 10k iterations.
**Expected:** no panic, no torn values (element always in 1..=94), no NaN output.
**Evidence:** stress output.

## TS-017-004: Fuzz smoke

**Steps:** `cargo +nightly fuzz run <target> -- -max_total_time=300` for each target.
**Expected:** no crash; corpus stored.
**Evidence:** fuzz logs + corpus artifact.

## TS-017-005: Malformed state

**Steps:** load plugin state with truncated JSON, wrong types, huge arrays, and random bytes.
**Expected:** rejected or defaulted; no panic.
**Evidence:** test output.

## TS-017-006: Dependency audit

**Steps:** `cargo audit`, `cargo deny check`.
**Expected:** clean or documented exceptions.
**Evidence:** reports.

## TS-017-007: Unsafe inventory

**Steps:** `rg -n 'unsafe' src/` and review each hit.
**Expected:** every hit has a SAFETY comment or is removed; inventory matches `docs/security.md`.
**Evidence:** inventory table.

## TS-017-008: Release build has no instrumentation

**Steps:** `cargo build --release`; inspect the binary for the counting allocator/sanitizer hooks.
**Expected:** absent.
**Evidence:** build output / symbol check.

## Pass / Fail

**Pass:** AC-017-001 … 006 satisfied with evidence.
**Fail:** any allocation on the audio path without a linked issue, any TSan report, any fuzz crash left unaddressed, or a missing `docs/security.md`.
