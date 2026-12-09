# User Stories — Task 018: VST3 packaging and CI/CD pipeline

**Source issue:** #18 (`MVP-18`)
**Status:** GROOMED
**Labels:** `mvp`
**Dependencies:** #1, #2 (done), #16, #17 (open) → **blocked until those are done**.

## Context

`.github/workflows/ci.yml` already builds on Windows + Ubuntu, assembles a VST3 bundle by hand and uploads it as an artifact. Weak points found during grooming:

- `cargo clippy ... || true` → lint failures cannot fail CI.
- Headless plugin tests use `continue-on-error: true` → tests cannot fail CI.
- The bundle layout is created inline in YAML; no reusable packaging script.
- No tag-triggered release workflow, no checksums, no version stamping.
- README install instructions exist (Windows/FL Studio/Linux) but are not verified by CI.

## User Stories

### US-018-001: Reproducible VST3 bundle
**As a** release engineer
**I want** one script that assembles `Periodic Instruments.vst3` with the correct layout and metadata
**So that** local and CI bundles are identical.

**Details:**
- Layout per platform:
  - Windows: `Contents/x86_64-win/Periodic Instruments.vst3` (binary) + `Contents/Resources/moduleinfo.json`
  - Linux: `Contents/x86_64-linux/libPeriodicInstruments.so` + `Contents/Resources/moduleinfo.json`
- `moduleinfo.json` generated from the plugin metadata (`PLUGIN_NAME`, `PLUGIN_VENDOR`, `PLUGIN_VERSION`, `PLUGIN_CLASS_ID`, category) so it cannot drift.
- Version stamped from `Cargo.toml`.
- Script is idempotent and validated by a smoke test (expected files, valid JSON, non-zero size).

### US-018-002: Blocking CI gates
**As a** developer
**I want** clippy, fmt and tests to block merges
**So that** broken code cannot land.

**Details:**
- Remove `|| true` and `continue-on-error` from quality/test steps (after #16/#20 stabilize the suites).
- Jobs: `build` (Windows + Ubuntu), `test` (unit + headless), `clippy`, `fmt`, `bench` (from #16), `audit` (from #17).
- Cache cargo registry/target; timeouts per job.
- Pin the Rust toolchain (`rust-toolchain.toml`) and commit `Cargo.lock`.

### US-018-003: Release artifacts on tag
**As a** user
**I want** a downloadable VST3 bundle for each release
**So that** I don't have to build from source.

**Details:**
- Workflow on `push: tags: v*`: build release, package, zip per platform, compute SHA-256, attach to a GitHub Release.
- Artifact contents include README install instructions and LICENSE.
- No signing/notarization yet; document the SmartScreen/Gatekeeper caveat.

### US-018-004: Verified installation
**As a** user
**I want** the documented install steps to be the ones that actually work
**So that** the README is trustworthy.

**Details:**
- CI smoke test unpacks the artifact, checks structure, and loads it in the headless host (existing `examples/headless_host.rs`).
- Manual DAW checklist (FL Studio on Windows at minimum, Reaper on Linux) recorded in the release notes.
- README build/install section reviewed against the script.

### US-018-005: On-call handling of pipeline failures
**As an** on-call engineer
**I want** a documented triage path for red CI
**So that** failures are fixed fast.

**Details:**
- `docs/ci.md` (or a README section): how to read each job, common failures (VST3 SDK submodule missing, CMake cache, flaky headless test), rerun policy.
- No `|| true` bypasses.

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Determinism | Same commit ⇒ same artifact layout (version/source date may differ). |
| Security | Pinned actions (`@v4` majors or SHAs), no secrets in logs, `permissions: contents: read` by default. |
| Time | Full CI ≤ 20 min; release workflow ≤ 30 min. |
| Size | Report binary and bundle size per release. |

## Out of Scope

- Code signing / notarization (documented caveat only).
- macOS builds if the toolchain is not available (documented limitation; add when possible).
- Auto-update mechanism.

## Definition of Ready (for SWE)

- [ ] #16 and #17 done.
- [ ] This spec approved.
- [ ] Release versioning scheme agreed (`v0.1.0` tags).
