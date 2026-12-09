# Test Scenarios — Task 016: Performance profiling harness and CPU budgets

Executable checks for QA. Run from the repository root.

## TS-016-001: Bench compilation

**Steps:** `cargo bench --no-run`
**Expected:** compiles without errors or warnings.
**Evidence:** command output.

## TS-016-002: Bench inventory

**Steps:** `cargo bench -- --list`
**Expected:** includes single voice, 64 voices (4 block sizes), FX chain, full process callback.
**Evidence:** listing.

## TS-016-003: Baseline run

**Steps:** `cargo bench` on the baseline machine; save criterion JSON.
**Expected:** all benchmarks run; results recorded in `docs/perf.md` / artifact.
**Evidence:** criterion output + JSON.

## TS-016-004: Regression gate

**Steps:** introduce a deliberate 2× slow-down in a hot path (temporary commit), run the CI comparison script.
**Expected:** the bench job fails, naming the regressed benchmark.
**Evidence:** CI log.

## TS-016-005: Noise tolerance

**Steps:** run the comparison twice on unchanged code.
**Expected:** no false positive (differences < 3 % ignored).
**Evidence:** two comparison outputs.

## TS-016-006: Budget check

**Steps:** read the 64-voice result and compare against the documented budget.
**Expected:** within budget (or a follow-up issue is filed with the measured number).
**Evidence:** table budget vs measured.

## TS-016-007: Quality gates

**Steps:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all`
**Expected:** clean.
**Evidence:** command output.

## Pass / Fail

**Pass:** AC-016-001 … 005 satisfied with evidence.
**Fail:** benches don't compile, missing coverage, no regression gate, or budgets undocumented.
