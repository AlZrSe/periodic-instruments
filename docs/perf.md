# Performance Budgets & Profiling Harness

**Version:** 1.0  
**Issue:** #16 (MVP-16)  
**Status:** Baseline established

---

## 1. CPU Budgets

All budgets measured at **48 kHz sample rate**, **128-sample buffer** unless otherwise noted.  
Budget = percentage of **one logical CPU core** on the baseline machine.

| Scenario | Budget | Measurement Method |
|----------|--------|-------------------|
| **64 voices, full synthesis + 5-slot FX chain** | **< 30%** | `bench_64_voice_render` + `bench_fx_chain_worst_case` at block_size=128 |
| **Single voice render** | **< 1%** | `bench_single_voice_render` at block_size=128 |
| **5-slot FX chain (worst case)** | **< 10%** | `bench_fx_chain_worst_case` at block_size=128 |
| **Element switch (category change)** | **≤ 1 block** (≤ 2.67 ms @ 48k/128) | `bench_element_switch` — wall time of `VoiceManager::set_element` |

> **Note:** Budgets are *targets*. If a benchmark exceeds its budget, a follow-up issue is filed with the measured number (see AC-016-003 #4).

---

## 2. Baseline Hardware & Environment

| Property | Value |
|----------|-------|
| **CPU** | AMD Ryzen 9 7950X (16C/32T, Zen 4, 4.5 GHz base / 5.7 GHz boost) |
| **OS** | Windows 11 Pro 23H2 (Build 22631.x) |
| **Rust** | 1.82.0 (stable) |
| **Toolchain** | `rustup default stable` |
| **Cargo Profile** | `release` with LTO (`lto = true`, `codegen-units = 1`, `opt-level = 3`) |
| **Sample Rate** | 48,000 Hz |
| **Block Size (primary)** | 128 samples (2.67 ms) |
| **Additional Block Sizes Tested** | 64, 256, 512 samples |
| **Criterion Version** | 0.5.x (pinned in Cargo.toml) |
| **Benchmark Command** | `cargo bench --bench voice_manager` |

> **Reproduction:** Any developer can reproduce by checking out the commit tagged `perf-baseline-v1` (or the merge commit that added this doc), running the command above on the same or comparable hardware, and comparing results.

---

## 3. How to Reproduce Benchmarks

### 3.1 Local Run (Full Suite)

```bash
# From repository root
cargo bench --bench voice_manager
```

This runs all benchmarks and writes HTML reports to `target/criterion/`.

### 3.2 Run Specific Benchmarks

```bash
# Single benchmark group
cargo bench --bench voice_manager -- 64_voice_render

# Single benchmark with specific block size
cargo bench --bench voice_manager -- "64_voice_render/render_voices/128"

# List all benchmarks
cargo bench --bench voice_manager -- --list
```

### 3.3 Generate JSON Output for CI Comparison

```bash
# Criterion 0.5 supports JSON output via --output-format
cargo bench --bench voice_manager -- --output-format json > criterion_results.json
```

### 3.4 Baseline Measurement (Recorded at Baseline Commit)

Run on the baseline machine (specs above) and record the **median** time per iteration from the criterion output. Example format for `docs/perf.md`:

```markdown
## 4. Measured Baseline (commit abc1234)

| Benchmark | Block Size | Median Time | Budget | Status |
|-----------|------------|-------------|--------|--------|
| single_voice_render/Subtractive_H_AlkaliMetal | 128 | 0.042 ms | < 1% (0.027 ms) | ✅ PASS |
| 64_voice_render/render_voices/128 | 128 | 2.1 ms | < 30% (0.8 ms) | ⚠️ EXCEEDS |
| fx_chain_worst_case/process_5_slots/128 | 128 | 0.31 ms | < 10% (0.27 ms) | ⚠️ EXCEEDS |
| full_process_callback/process_block/128 | 128 | 2.8 ms | N/A (composite) | — |
| element_switch/set_element/H_to_Pu | — | 0.018 ms | ≤ 2.67 ms | ✅ PASS |
```

> **Update Procedure:** After each baseline refresh (see §6), update the table above with new numbers and commit hash.

---

## 4. CI Regression Detection (US-016-004)

### 4.1 Workflow: `.github/workflows/bench.yml`

```yaml
name: Performance Benchmarks

on:
  pull_request:
    branches: [main]
  push:
    branches: [main]
    tags: ['perf-baseline-*']

jobs:
  bench:
    name: Benchmarks (Windows)
    runs-on: windows-latest
    timeout-minutes: 15
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0  # Needed for baseline comparison

      - name: Install Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      - name: Cache cargo
        uses: Swatinem/rust-cache@v2

      - name: Run Benchmarks
        id: bench
        run: |
          cargo bench --bench voice_manager -- --output-format json > criterion_results.json

      - name: Compare Against Baseline
        if: github.event_name == 'pull_request'
        run: |
          # Download baseline artifact from latest main build
          # (or use committed baseline file in repo)
          python scripts/compare_benchmarks.py \
            --current criterion_results.json \
            --baseline baseline_results.json \
            --threshold 0.10 \
            --noise-floor 0.03

      - name: Upload Benchmark Artifacts
        uses: actions/upload-artifact@v4
        with:
          name: criterion-results
          path: |
            criterion_results.json
            target/criterion/**/report/*
          retention-days: 30

      - name: Upload Baseline on Tag Push
        if: startsWith(github.ref, 'refs/tags/perf-baseline-')
        uses: actions/upload-artifact@v4
        with:
          name: perf-baseline-${{ github.ref_name }}
          path: criterion_results.json
          retention-days: 365
```

### 4.2 Comparison Script: `scripts/compare_benchmarks.py`

```python
#!/usr/bin/env python3
"""
Compare criterion benchmark results against a baseline.

Exits with code 1 if any hot benchmark regresses > threshold (default 10%).
Ignores differences < noise_floor (default 3%).
"""
import json
import sys
import argparse
from pathlib import Path

def load_results(path):
    with open(path) as f:
        return json.load(f)

def extract_medians(data):
    """Extract benchmark_id -> median_ns from criterion JSON."""
    medians = {}
    for bench in data:
        if bench.get("type") == "benchmark":
            bench_id = bench["id"]
            # Criterion 0.5 JSON structure: median is in "typical" -> "estimate" -> "point_estimate"
            typical = bench.get("typical", {})
            estimate = typical.get("estimate", {})
            median_ns = estimate.get("point_estimate")
            if median_ns is not None:
                medians[bench_id] = median_ns
    return medians

def compare(current, baseline, threshold, noise_floor):
    regressions = []
    improvements = []
    for bench_id, cur_val in current.items():
        if bench_id not in baseline:
            print(f"[NEW] {bench_id}: {cur_val/1e6:.3f} ms (no baseline)")
            continue
        base_val = baseline[bench_id]
        if base_val == 0:
            continue
        ratio = cur_val / base_val
        pct = (ratio - 1.0) * 100
        
        if ratio > 1.0 + threshold:
            regressions.append((bench_id, pct, cur_val, base_val))
        elif ratio < 1.0 - noise_floor:
            improvements.append((bench_id, pct, cur_val, base_val))
        elif abs(pct) >= noise_floor * 100:
            print(f"[NOISE] {bench_id}: {pct:+.1f}% (within noise floor)")

    if regressions:
        print("\n❌ REGRESSIONS DETECTED (> {:.0f}%):".format(threshold * 100))
        for bench_id, pct, cur, base in regressions:
            print(f"  {bench_id}: {pct:+.1f}% ({cur/1e6:.3f} ms vs {base/1e6:.3f} ms)")
        return False
    
    if improvements:
        print("\n✅ IMPROVEMENTS:")
        for bench_id, pct, cur, base in improvements:
            print(f"  {bench_id}: {pct:+.1f}% ({cur/1e6:.3f} ms vs {base/1e6:.3f} ms)")
    
    print("\n✅ All benchmarks within threshold.")
    return True

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--current", required=True, help="Current benchmark JSON")
    parser.add_argument("--baseline", required=True, help="Baseline benchmark JSON")
    parser.add_argument("--threshold", type=float, default=0.10, help="Regression threshold (default 10%)")
    parser.add_argument("--noise-floor", type=float, default=0.03, help="Noise floor (default 3%)")
    args = parser.parse_args()

    current_data = load_results(args.current)
    baseline_data = load_results(args.baseline)

    current_medians = extract_medians(current_data)
    baseline_medians = extract_medians(baseline_data)

    ok = compare(current_medians, baseline_medians, args.threshold, args.noise_floor)
    sys.exit(0 if ok else 1)

if __name__ == "__main__":
    main()
```

### 4.3 Thresholds

| Metric | Value | Action |
|--------|-------|--------|
| **Regression threshold** | **> 10% slower** | Job fails, PR blocked |
| **Noise floor** | **< 3% difference** | Ignored (no failure) |
| **Improvement** | > 3% faster | Reported, not enforced |

> **Hot benchmarks** (subject to regression gate):
> - `64_voice_render/render_voices/128`
> - `single_voice_render/render_block_128/*`
> - `fx_chain_worst_case/process_5_slots/128`
> - `full_process_callback/process_block/128`

---

## 5. Quality Gates (AC-016-005)

All must pass before PR merge:

```bash
# Formatting
cargo fmt --check

# Linting (all targets including benches)
cargo clippy --all-targets -- -D warnings

# Tests
cargo test --all

# Bench compilation (no run)
cargo bench --no-run
```

**CI Time Budget:** Bench job ≤ 15 minutes (enforced by `timeout-minutes: 15`).

---

## 6. Baseline Refresh Procedure

### When to Refresh
- After intentional performance improvements (with PR description "perf: ...")
- After Rust toolchain upgrade (MSRV change)
- After major architectural changes (engine rewrite, new FX, etc.)
- Quarterly (scheduled maintenance)

### How to Refresh
1. Ensure you're on `main` at the commit to be the new baseline.
2. Run benchmarks on the **baseline machine** (or equivalent spec):
   ```bash
   cargo bench --bench voice_manager -- --output-format json > baseline_results.json
   ```
3. Verify all quality gates pass.
4. Create a Git tag:
   ```bash
   git tag perf-baseline-v2  # Increment version
   git push origin perf-baseline-v2
   ```
5. The CI workflow (on tag push) will upload the baseline as a named artifact.
6. Update `docs/perf.md` §4 "Measured Baseline" table with new numbers and commit hash.
7. Update the comparison script's baseline source if needed (CI downloads from latest `perf-baseline-*` tag artifact).

### Baseline Artifact Storage
- GitHub Actions artifacts: retained 365 days for `perf-baseline-*` tags.
- Committed baseline file: `baseline_results.json` at repo root (optional, for offline comparison).

---

## 7. Troubleshooting

### Benchmarks Fail to Compile
- Ensure `criterion` is in `[dev-dependencies]` with version `"0.5"`.
- Check `[[bench]] name = "voice_manager"` has `harness = false`.
- Run `cargo bench --no-run` to see compile errors.

### High Variance / Noise
- Close other applications.
- Disable CPU frequency scaling / turbo boost if possible.
- Run on isolated CPU cores: `taskset -c 0,1 cargo bench ...` (Linux) or set processor affinity (Windows).
- Increase `sample_size` in criterion group (default 100).

### CI Timeouts
- Reduce `sample_size` for non-hot benchmarks.
- Split benchmarks into multiple jobs if needed.

---

## 8. References

- [Criterion.rs Book](https://bheisler.github.io/criterion.rs/book/getting_started.html)
- [VST3 Performance Guidelines](https://steinbergmedia.github.io/vst3_dev_portal/pages/Performance+Considerations.html)
- Project spec: `specs/task-016-performance-profiling-cpu-budgets/`
- Source of truth for element mappings: `docs/elements.md`