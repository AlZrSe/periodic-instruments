# Test Scenarios — Task 011: Runtime element switching and patch loading

Executable checks for QA. Run from the repository root.

## TS-011-001: Switch changes the sound

**Steps:** render 1 s with Element = H; switch to Pu (parameter or queue); render 1 s.
**Expected:** the two buffers differ audibly (RMS/spectral difference above threshold); no NaN/Inf.
**Evidence:** exported WAVs + spectral difference.

## TS-011-002: Block-boundary application

**Steps:** queue an element change mid-block and instrument the apply point.
**Expected:** the change takes effect at the next block start, never mid-sample.
**Evidence:** log/assertion output.

## TS-011-003: Click detection

**Steps:** with a sustained note, switch elements; compute max |x[n] − x[n−1]|.
**Expected:** below the agreed click threshold; a short fade (≤ 5 ms) if a fade policy is used.
**Evidence:** max delta measurement.

## TS-011-004: Rapid switching stress

**Steps:** loop 1000 switches H ↔ Pu while rendering.
**Expected:** no panic, no NaN, stable memory, bounded CPU.
**Evidence:** test output + memory measurement.

## TS-011-005: Allocation check

**Steps:** counting allocator around 100 `process()` calls after warm-up.
**Expected:** 0 allocations.
**Evidence:** counter output.

## TS-011-006: Automation parity

**Steps:** drive Element Selector with a host automation curve; capture output. Then drive the same sequence through the UI/queue path.
**Expected:** bit-identical (or within 1e-6) output.
**Evidence:** buffer diff.

## TS-011-007: State after switch

**Steps:** switch from H to Fe; immediately compare the first 50 ms with a fresh Fe instance fed the same note.
**Expected:** same envelope/phase start (no stale H tail beyond the fade).
**Evidence:** buffer comparison.

## TS-011-008: Invalid input

**Steps:** send Element Selector = 0, 95, NaN through `set_parameter`.
**Expected:** clamped/rejected; no panic; current element unchanged or set to a valid default.
**Evidence:** test output.

## TS-011-009: Quality gates

**Steps:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --lib`
**Expected:** clean.
**Evidence:** command output.

## Pass / Fail

**Pass:** AC-011-001 … 005 satisfied with evidence.
**Fail:** any allocation on the audio path, any click above threshold, stale state, or a failed stress run.
