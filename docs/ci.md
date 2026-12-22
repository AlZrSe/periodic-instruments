# CI/CD Triage Guide — Periodic Instruments

This document explains how to read CI failures, common root causes, and rerun policies.

## Workflow Overview

| Workflow | Trigger | Purpose |
|----------|---------|---------|
| `.github/workflows/ci.yml` | Push/PR to `main`/`master` | Main quality gate — **all jobs must pass** |
| `.github/workflows/release.yml` | Tag push `v*` | Build release artifacts + create GitHub Release |

---

## CI Jobs (ci.yml) — All Blocking

| Job | Runs On | What It Does | Common Failures |
|-----|---------|--------------|-----------------|
| **build** | Windows + Ubuntu | `cargo build --release`, package VST3 via `scripts/package_vst3.sh`, verify bundle | VST3 SDK submodule missing, CMake/VSTGUI build issues, missing system deps |
| **headless-tests** | Windows + Ubuntu | Download artifact, run `headless_host` example | Plugin load fails, audio processing crash, VST3 bundle structure wrong |
| **clippy** | Ubuntu | `cargo clippy --all-targets --all-features -- -D warnings` | New lint warnings in code (unused vars, dead code, etc.) |
| **fmt** | Ubuntu | `cargo fmt --check` | Formatting drift (`cargo fmt` fixes locally) |
| **audit** | Ubuntu | `cargo audit --deny warnings` | New vulnerability in dependencies |
| **bench** | Windows | Run Criterion benchmarks, compare vs baseline (PRs only) | >10% performance regression |
| **summary** | Ubuntu | Fails if **any** required job failed | Check which upstream job failed |

> **No `|| true` or `continue-on-error: true` on any required job.** If a job is red, the merge is blocked.

---

## Common Failure Patterns & Fixes

### 1. VST3 SDK Submodule Missing
**Symptom:** `ls -la vst3sdk/` shows empty or missing directory
**Fix:**
```bash
git submodule update --init --recursive
```
Ensure `.gitmodules` points to correct VST3 SDK + VSTGUI4 repos.

### 2. CMake / VSTGUI Build Failure (Linux)
**Symptom:** Build step fails during VSTGUI CMake configure or build
**Causes:**
- Missing system dependencies (X11, Wayland, ALSA, etc.)
- CMake cache corruption
**Fix:**
- Check `Install Linux dependencies` step has all packages
- Clear CMake cache: `rm -rf target/vstgui_build && cargo build`

### 3. Clippy Failures
**Symptom:** `cargo clippy -- -D warnings` exits non-zero
**Fix:**
```bash
cargo clippy --all-targets --all-features -- -D warnings
```
Fix warnings locally, commit. Common: unused imports, dead code, missing docs.

### 4. Format Check Failures
**Symptom:** `cargo fmt --check` fails
**Fix:**
```bash
cargo fmt
git add -u && git commit -m "fmt"
```

### 5. Security Audit Failures
**Symptom:** `cargo audit --deny warnings` reports vulnerabilities
**Fix:**
- Update affected crate: `cargo update -p <crate>`
- If no fix available: add to `audit.toml` with justification and expiry date
- Run `cargo audit` locally first

### 6. Headless Plugin Host Test Failures
**Symptom:** `cargo run --example headless_host` crashes or assertions fail
**Debug:**
1. Check uploaded `headless-host-logs-*` artifact for `.log`/`.dmp` files
2. Run locally with same VST3 bundle:
   ```bash
   PLUGIN_PATH="target/release/Periodic Instruments.vst3" cargo run --example headless_host --features crash-injection
   ```
3. Common causes:
   - VST3 bundle structure wrong (missing `moduleinfo.json`, wrong binary name)
   - Audio thread panic (allocation, NaN, denormal)
   - Parameter validation failures

### 7. Benchmark Regression (>10%)
**Symptom:** `compare_benchmarks.py` exits non-zero
**Fix:**
- Profile the specific benchmark that regressed
- Check for accidental allocations in hot path
- If intentional (new feature), update baseline: push tag `perf-baseline-<date>`

### 8. Release Workflow Failures
**Symptom:** `release.yml` fails on tag push
**Causes:**
- `build-and-package` matrix job failed (check Windows/Linux logs)
- Artifact download missing (upstream job failed)
- SHA256 mismatch
**Fix:** Re-run failed job in `build-and-package` matrix, or fix root cause and push new tag.

---

## Rerun Policy

| Scenario | Action |
|----------|--------|
| **Flaky infrastructure** (GitHub Actions runner issues, network timeout) | Re-run the specific failed job via GitHub Actions UI ("Re-run jobs") |
| **Code change required** | Fix locally, push new commit/PR — do **not** re-run hoping it passes |
| **Benchmark noise** (3–10% variance) | Re-run bench job once; if persistent, investigate |
| **Transient headless test failure** (1/2 retries in CI) | Job already retries 2x; if still fails, it's real |
| **Security audit false positive** | Add exception to `audit.toml` with expiry, document why |

> **Never** add `|| true` or `continue-on-error` to bypass a failing required job.

---

## Local Verification Before Push

Run the full CI suite locally:

```bash
# 1. Format
cargo fmt --check

# 2. Clippy
cargo clippy --all-targets --all-features -- -D warnings

# 3. Tests
cargo test --all-features

# 4. Security audit
cargo install cargo-audit --locked
cargo audit --deny warnings

# 5. Build + package
cargo build --release --all-features
./scripts/package_vst3.sh --platform auto --out-dir target/release

# 6. Headless test
PLUGIN_PATH="target/release/Periodic Instruments.vst3" cargo run --example headless_host --features crash-injection

# 7. Benchmarks (Windows)
cargo bench --bench voice_manager
```

---

## Updating Baselines

### Performance Baseline
```bash
# After intentional perf change or hardware upgrade:
git tag perf-baseline-$(date +%Y%m%d)
git push origin perf-baseline-$(date +%Y%m%d)
```
This triggers `bench.yml` to upload new baseline artifact.

### Security Audit Exceptions
Create `.cargo/audit.toml` in the repository root (`cargo-audit` reads its
configuration from `./.cargo/audit.toml` or `~/.cargo/audit.toml`, not a
top-level `audit.toml`):
```toml
[advisories]
ignore = [
    "RUSTSEC-XXXX-XXXX", # <crate> <version> — <reason>, see docs/security.md
]

[yanked]
enabled = false  # only when yanked crates are documented in docs/security.md
```
Every ignore entry must also be documented in `docs/security.md`.

---

## Contacts

- **CI/CD Owner:** @AlZrSe
- **On-Call Rotation:** (add team members here)
- **Escalation:** Create GitHub issue with `ci-failure` label, tag owner

---

## Quick Reference: Job Dependencies

```
build (Win/Linux) ──▶ headless-tests (Win/Linux)
                    │
                    ▼
            clippy + fmt + audit + bench (parallel)
                    │
                    ▼
            summary (checks ALL above)
```

If `summary` is red → click "Details" to see which upstream job failed.