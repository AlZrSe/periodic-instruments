# User Stories — Task 016: Performance profiling harness and CPU budgets

**Source issue:** #16 (`MVP-16`)
**Status:** GROOMED
**Labels:** `mvp`
**Code today:** `benches/voice_manager.rs` exists and uses `criterion`, `[[bench]] voice_manager` is declared with `harness = false` in `Cargo.toml`, **but `criterion` is not a dev-dependency**, so benches do not compile. No `docs/perf.md`, no bench job in CI.

## Context

Performance is a product requirement ("Low CPU footprint", 64 voices). The harness must be able to catch regressions, not just produce numbers. Benchmarks run single-threaded in release mode with `black_box` to avoid dead-code elimination.

## User Stories

### US-016-001: Benches build and run
**As a** developer
**I want** `cargo bench` to compile and run
**So that** performance can be measured at any commit.

**Details:**
- Add `criterion` to `[dev-dependencies]` with a pinned version.
- Keep `harness = false`; add a `[profile.bench]` inheriting release (LTO on).
- Fix any bench API drift against the current `VoiceManager` API.

### US-016-002: Cover the hot paths
**As a** DSP developer
**I want** benchmarks for single voice, 64-voice polyphony, FX chains and the full process callback
**So that** the budget reflects real worst cases.

**Details:**
- Existing: voice iteration and allocation benches.
- Add: full `process()` callback with 64 active voices (block sizes 64/128/256/512), engine render per category representative (H, Fe, Pu), FX chain worst case (5 slots), element switch.
- Use `black_box` on inputs/outputs; deterministic seeds; no I/O in the measured loop.

### US-016-003: CPU budgets documented and enforced
**As a** product manager
**I want** explicit budgets in `docs/perf.md`
**So that** "low CPU" is measurable.

**Details:**
- Proposed baseline budgets (to be confirmed by the first measurement): 64 voices at 48 kHz / 128-sample buffer < 30% of one core; single voice < 1%; 5-slot FX chain < 10%; element switch ≤ 1 block.
- Document hardware used for the baseline (CPU model, OS, Rust version), sample rate, block size, and how to reproduce.
- A CI job stores criterion results as artifacts and fails on a > 10 % regression against a committed baseline.

### US-016-004: Regression detection in CI
**As an** on-call engineer
**I want** the bench job to fail on a significant regression
**So that** performance regressions are caught in the PR.

**Details:**
- Use `critcmp`/`cargo-criterion` JSON output compared against a committed baseline (or `bencher`).
- Threshold: > 10 % slower on a hot benchmark fails; noise < 3 % ignored.
- Baseline refresh procedure documented (on `master` merges).

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Reproducibility | Same commit + same machine ⇒ within noise; record CPU/OS/Rust in docs. |
| Overhead | Measurement overhead minimized (`black_box`, batch sizes). |
| Isolation | No network/file access inside measured code. |
| CI time | Bench job ≤ 15 min. |

## Out of Scope

- Profiling tools (flamegraph) as a required deliverable; optional.
- GPU/UI performance.
- Optimizations themselves (a regression found becomes its own issue).

## Dependencies

- Depends on #5 (voice engine, done), #9 (engine selection, done), #10 (FX chain, open).
- Blocks #17, #18.

## Definition of Ready (for SWE)

- [ ] This spec approved.
- [ ] Baseline machine identified.
- [ ] #10 merged enough for the FX benchmark.
- [ ] Budget numbers confirmed with the product owner.
