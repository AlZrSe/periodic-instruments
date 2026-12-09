# Acceptance Criteria — Task 016: Performance profiling harness and CPU budgets

**Source issue:** #16 · Traceability: US-016-001 … US-016-004

## AC-016-001: Benches build and run (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | `criterion` is a pinned dev-dependency | `Cargo.toml` inspection | Snippet |
| 2 | `cargo bench --no-run` succeeds | Command | Build log |
| 3 | `cargo bench --bench voice_manager` runs | Command | Criterion output |
| 4 | Bench profile enables LTO/optimization | `Cargo.toml` inspection | Snippet |

## AC-016-002: Coverage (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Single-voice render benchmark exists | Bench list | Criterion output |
| 2 | 64-voice render benchmark at 64/128/256/512 block sizes exists | Bench list | Criterion output |
| 3 | 5-slot FX chain benchmark exists | Bench list | Criterion output |
| 4 | Full process-callback benchmark exists | Bench list | Criterion output |
| 5 | `black_box` used on inputs/outputs; no I/O in the loop | Code inspection | Review notes |
| 6 | Benchmarks are deterministic (no random seeds without a fixed seed) | Code inspection | Review notes |

## AC-016-003: Budgets documented (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | `docs/perf.md` exists with budgets for the 4 scenarios | File inspection | Doc link |
| 2 | Baseline hardware/OS/Rust/sample rate/block size documented | File inspection | Doc link |
| 3 | Reproduction instructions documented | File inspection | Doc link |
| 4 | Measured baseline recorded | Criterion output committed or linked | Artifact |

## AC-016-004: CI regression detection (US-004)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | CI bench job runs on PRs and stores results | CI log | Workflow run |
| 2 | A > 10 % regression fails the job | Injected slow-down test (or threshold unit test) | CI log |
| 3 | Noise below 3 % is ignored | Comparison script inspection | Review notes |
| 4 | Baseline refresh procedure documented | File inspection | `docs/perf.md` |

## AC-016-005: Quality gates

- [ ] `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; `cargo test --all` green.
- [ ] CI time budget respected.

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; budgets approved by the product owner.
