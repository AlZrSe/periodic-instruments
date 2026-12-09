# Acceptance Criteria — Task 010: Effects chain framework and core effects

**Source issue:** #10 · Traceability: US-010-001 … US-010-005

## AC-010-001: Core effects implemented (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | `Reverb` is a real reverb (tail persists after input stops), not a mix-only placeholder | Unit test: feed an impulse, assert non-zero tail after N samples | Test output |
| 2 | `Delay` produces echoes at the configured time and respects feedback ≤ 0.95 | Unit test: impulse at t=0, peak near delay time | Test output |
| 3 | `Distortion` applies a bounded, monotonic transfer curve | Unit test: increasing input ⇒ non-decreasing output, |out| ≤ 1 | Test output |
| 4 | `Chorus` modulates a short delay and outputs stereo-differentiated signal | Unit test: L != R for a mono input | Test output |
| 5 | `Filter` attenuates above cutoff (LP) and below cutoff (HP) | Unit test: RMS of filtered white noise below/above cutoff | Test output |
| 6 | All effects output finite samples for silence, impulse, white noise, square, and denormal inputs | Property test over 5 signals × 5 effects | Test output |
| 7 | `reset(sample_rate)` clears state and never reallocates | Code inspection + allocation counter | Review notes |

## AC-010-002: Chain ordering and per-slot bypass (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Slots are processed in the declared order | Test: chain [A, B] equals `B(A(x))` | Test output |
| 2 | Bypassing a slot leaves the rest of the chain intact | Test: bypass slot 1, slot 2 still applies | Test output |
| 3 | Bypassed slot is bit-exact passthrough | Test: output == input for a single bypassed slot | Test output |
| 4 | `set_bypass` and per-slot bypass are independent and documented | Code inspection | Review notes |

## AC-010-003: Default chain from `signature_fx` (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | A total mapping exists for all 94 elements | Test: loop `ElementRegistry::all()`, assert a chain for each | Test output |
| 2 | Mapping is deterministic and table-driven (no `match` on element names scattered in code) | Code inspection | Review notes |
| 3 | Unknown FX vocabulary falls back to a documented default | Test: synthetic unknown string | Test output |
| 4 | The mapping matches the roster vocabulary (`docs/elements.md`) | Review of the table against the docs | Review notes |

## AC-010-004: Radiance controls wet/dry (US-004)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Radiance 0 ⇒ dry level, Radiance 1 ⇒ full wet, monotonic in between | Test: measure wet energy at 0/0.5/1 | Test output |
| 2 | Routing is documented and applied at chain level | Code inspection | Review notes |

## AC-010-005: Allocation-free process (US-005)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | `EffectsProcessor::process()` performs zero heap allocations | Counting allocator test (see #17 harness) or code review | Test output |
| 2 | Scratch buffers are pre-allocated for `MAX_BLOCK_SIZE` | Code inspection | Review notes |
| 3 | No `Box::new` / `vec!` on the process path | `rg 'vec!|Box::new' src/fx/` review | Search output |

## AC-010-006: Regression and quality gates

- [ ] `cargo test --lib fx` passes.
- [ ] `cargo clippy --all-targets -- -D warnings` clean.
- [ ] `cargo fmt --check` clean.
- [ ] No public API break of `src/fx/mod.rs` without updating callers.

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; no unrelated changes.
