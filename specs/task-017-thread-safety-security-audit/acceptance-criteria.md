# Acceptance Criteria — Task 017: Thread-safety and security audit

**Source issue:** #17 · Traceability: US-017-001 … US-017-005

## AC-017-001: Allocation-free audio path (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | A counting-allocator test exercises `process()` with notes, params, element switch, CC and FX | Test code | Test output |
| 2 | Allocation count = 0 in the steady state (after warm-up) | Test assertion | Test output |
| 3 | Any remaining allocation is listed with a follow-up issue in the test | Code inspection | Review notes |

## AC-017-002: Data races (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Shared-state inventory documented (owner, sync primitive, ordering) | Doc inspection | `docs/security.md` section |
| 2 | TSan run on Linux CI for the integration tests: no reports | CI log | TSan output |
| 3 | 10k-iteration concurrent stress (params + MIDI + switches) passes | Stress test | Test output |
| 4 | Lock-free queue reasoning checked with loom or a documented argument | Code inspection/test | Review notes |

## AC-017-003: Fuzzing (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Fuzz targets exist for MIDI conversion, MIDI handling, parameter set, state load | `cargo fuzz list` | Output |
| 2 | Bounded CI smoke run (e.g. 5 min/target) finds no crash | CI log | Fuzz output |
| 3 | Crashes, if found, are fixed or filed and linked | Issue links | Issue list |
| 4 | No panic on arbitrary input in the target surface | Fuzz result | Fuzz output |

## AC-017-004: Dependency audit (US-004)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Audit job runs in CI on push/PR | CI log | Workflow run |
| 2 | No unignored vulnerability (or documented exception with expiry) | `cargo audit` output | Report |
| 3 | Licenses compatible with MIT OR Apache-2.0 | `cargo deny` output | Report |

## AC-017-005: Unsafe and security documentation (US-005)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Every `unsafe` block has a SAFETY justification | `rg 'unsafe'` review | Inventory table |
| 2 | `Element::from_atomic_number` no longer relies on transmute, or the transmute is justified and tested | Code inspection + test | Review notes |
| 3 | `docs/security.md` exists with threat model, unsafe inventory, fuzz/audit status, known limitations | File inspection | Doc link |

## AC-017-006: Quality gates

- [ ] `cargo test --all` green; clippy and fmt clean.
- [ ] No instrumentation overhead in release builds.

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; follow-up issues filed for deferred findings.
