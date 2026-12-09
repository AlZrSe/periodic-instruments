# Test Scenarios — Task 010: Effects chain framework and core effects

Executable checks for QA. Run from the repository root.

## TS-010-001: Effect stability matrix

**Steps:** for each effect (`Reverb`, `Delay`, `Distortion`, `Chorus`, `Filter`) and each input (silence, impulse, white noise, full-scale square, denormals), render 4096 samples and scan the output.
**Expected:** every sample finite (no NaN/Inf); output bounded (|x| ≤ 4 with default params).
**Evidence:** test output / table of max |x| per combination.

## TS-010-002: Impulse response sanity

**Steps:** feed a single impulse into each time-based effect (Reverb, Delay, Chorus), capture the output.
**Expected:** Delay has an echo near the configured time; Reverb has a decaying tail; Chorus has a modulated early reflection. No output before the first delayed sample.
**Evidence:** exported CSV/plot of the impulse response.

## TS-010-003: Chain order and bypass

**Steps:**
1. Build a chain `[Distortion, Delay]`, process a test signal, compare with `Delay(Distortion(x))`.
2. Bypass slot 0, compare with `Delay(x)`.
3. Bypass all slots, compare with `x` (bit-exact).

**Expected:** all three comparisons match within floating-point tolerance (bit-exact for full bypass).
**Evidence:** max absolute difference per comparison.

## TS-010-004: Default chain for all 94 elements

**Steps:** for each `ElementSpec` from `ElementRegistry::all()`, build the default chain from `signature_fx` and instantiate it.
**Expected:** 94/94 produce a valid chain; none panics; the mapping is logged.
**Evidence:** table (Z, symbol, signature_fx, chain slots).

## TS-010-005: Radiance wet/dry curve

**Steps:** render the same source through the chain with Radiance = 0.0, 0.25, 0.5, 0.75, 1.0.
**Expected:** wet energy is monotonically non-decreasing; 0.0 is dry; 1.0 is full wet.
**Evidence:** measured wet RMS per step.

## TS-010-006: Allocation check

**Steps:** wrap the global allocator with a counter (or use the harness from #17), process 100 blocks after warm-up.
**Expected:** allocation count = 0 during processing.
**Evidence:** counter output.

## TS-010-007: Sample-rate changes

**Steps:** process at 44.1 kHz, then `set_sample_rate(96_000)`, process again.
**Expected:** no panic, no reallocation of delay lines, stable output.
**Evidence:** test output.

## TS-010-008: CPU sanity

**Steps:** run the #16 FX benchmark for the worst-case 5-slot chain.
**Expected:** budget from `docs/perf.md` (to be written in #16) is met; result recorded.
**Evidence:** criterion output.

## TS-010-009: Quality gates

**Steps:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --lib fx`
**Expected:** all clean.
**Evidence:** command outputs.

## Pass / Fail

**Pass:** AC-010-001 … 006 satisfied with evidence.
**Fail:** any NaN/Inf, any bypass that alters the signal, a missing element mapping, an allocation on the audio path, or a red quality gate.
