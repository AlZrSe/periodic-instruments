#!/usr/bin/env python3
"""
Compare criterion benchmark results against a baseline.

Exits with code 1 if any hot benchmark regresses > threshold (default 10%).
Ignores differences < noise_floor (default 3%).
"""
import json
import re
import sys
import argparse
from pathlib import Path

# Windows CI runners may default stdout to a legacy code page that cannot encode
# the status symbols printed below; force UTF-8 output.
for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        _stream.reconfigure(encoding="utf-8", errors="replace")

BENCHER_LINE_RE = re.compile(
    r"^test\s+(?P<id>.+?)\s+\.\.\.\s+bench:\s+(?P<value>[\d,.]+)\s+"
    r"(?P<unit>ns|us|µs|ms|s)/iter"
)
UNIT_TO_NS = {"ns": 1.0, "us": 1e3, "µs": 1e3, "ms": 1e6, "s": 1e9}


def load_results(path):
    """Load benchmark results from Criterion JSON or `--output-format bencher` text.

    Criterion 0.5 only supports `--output-format criterion|bencher` (there is
    no JSON CLI output format). `bencher` prints one line per benchmark:
        test <id> ... bench: <value> ns/iter (+/- <stddev>)
    JSON input (Criterion/cargo-criterion JSON Lines or a JSON array) is also
    accepted for backwards compatibility.
    """
    text = Path(path).read_text(encoding="utf-8", errors="replace").strip()
    if not text:
        return []
    if text[0] in "[{":
        try:
            return json.loads(text)
        except json.JSONDecodeError:
            # JSON Lines: one benchmark object per line
            return [json.loads(line) for line in text.splitlines() if line.strip()]

    results = []
    for line in text.splitlines():
        match = BENCHER_LINE_RE.match(line.strip())
        if not match:
            continue
        value = float(match.group("value").replace(",", ""))
        results.append(
            {
                "type": "benchmark",
                "id": match.group("id"),
                "typical": {
                    "estimate": {
                        "point_estimate": value * UNIT_TO_NS[match.group("unit")]
                    }
                },
            }
        )
    return results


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


def is_hot_benchmark(bench_id):
    """Determine if a benchmark is a 'hot' benchmark subject to regression gate."""
    hot_patterns = [
        "64_voice_render",
        "single_voice_render",
        "fx_chain_worst_case",
        "full_process_callback",
        "engine_render_per_category",
    ]
    return any(pattern in bench_id for pattern in hot_patterns)


def compare(current, baseline, threshold, noise_floor):
    regressions = []
    improvements = []
    noise_results = []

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
            if is_hot_benchmark(bench_id):
                regressions.append((bench_id, pct, cur_val, base_val))
            else:
                print(f"[INFO] Non-hot benchmark regression: {bench_id}: {pct:+.1f}%")
        elif ratio < 1.0 - noise_floor:
            improvements.append((bench_id, pct, cur_val, base_val))
        elif abs(pct) >= noise_floor * 100:
            noise_results.append((bench_id, pct, cur_val, base_val))

    if noise_results:
        print("\n[NOISE] Differences within noise floor (≥{:.0f}% but <{:.0f}%):".format(
            noise_floor * 100, threshold * 100))
        for bench_id, pct, cur, base in noise_results:
            print(f"  {bench_id}: {pct:+.1f}% ({cur/1e6:.3f} ms vs {base/1e6:.3f} ms)")

    if regressions:
        print("\n❌ REGRESSIONS DETECTED (> {:.0f}% on hot benchmarks):".format(threshold * 100))
        for bench_id, pct, cur, base in regressions:
            print(f"  {bench_id}: {pct:+.1f}% ({cur/1e6:.3f} ms vs {base/1e6:.3f} ms)")
        return False

    if improvements:
        print("\n✅ IMPROVEMENTS (> {:.0f}%):".format(noise_floor * 100))
        for bench_id, pct, cur, base in improvements:
            print(f"  {bench_id}: {pct:+.1f}% ({cur/1e6:.3f} ms vs {base/1e6:.3f} ms)")

    print("\n✅ All hot benchmarks within threshold.")
    return True


def main():
    parser = argparse.ArgumentParser(
        description="Compare criterion benchmark results against baseline"
    )
    parser.add_argument(
        "--current", required=True, help="Current benchmark results file (bencher text or JSON)"
    )
    parser.add_argument(
        "--baseline", required=True, help="Baseline benchmark results file (bencher text or JSON)"
    )
    parser.add_argument(
        "--threshold", type=float, default=0.10, help="Regression threshold (default 10%%)"
    )
    parser.add_argument(
        "--noise-floor", type=float, default=0.03, help="Noise floor (default 3%%)"
    )
    args = parser.parse_args()

    current_data = load_results(args.current)
    baseline_data = load_results(args.baseline)

    current_medians = extract_medians(current_data)
    baseline_medians = extract_medians(baseline_data)

    ok = compare(current_medians, baseline_medians, args.threshold, args.noise_floor)
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()