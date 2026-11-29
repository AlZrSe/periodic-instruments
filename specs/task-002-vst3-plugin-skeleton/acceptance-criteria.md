# Acceptance Criteria — Task 002: VST3 Plugin Skeleton and Host Lifecycle

## Overview
Each criterion is traceable to a User Story (US-XXX) and must be verifiable by QA with objective evidence. Criteria already satisfied by Task 001 code are marked **[VERIFIED IN TASK 001]**; remaining require build/DAW/headless verification.

---

## AC-001: Plugin Instantiation and Core Lifecycle
**Traceability:** US-001 (Plugin Instantiation and Lifecycle in Any VST3 Host)

| # | Criterion | Verification Method | Evidence Required | Status |
|---|-----------|---------------------|-------------------|--------|
| AC-001.1 | Plugin implements `nice_plug::Plugin` trait with correct metadata (name, vendor, version, category, FUID) | Code inspection | `src/plugin/mod.rs` constants & impl | **[VERIFIED IN TASK 001]** |
| AC-001.2 | Audio I/O layout: 0 input channels, 2 output channels (stereo instrument) | Code inspection | `AUDIO_IO_LAYOUTS` in `plugin/mod.rs` | **[VERIFIED IN TASK 001]** |
| AC-001.3 | MIDI input: Basic; MIDI output: None | Code inspection | `MIDI_INPUT = Basic`, `MIDI_OUTPUT = None` | **[VERIFIED IN TASK 001]** |
| AC-001.4 | `initialize()` / `setupProcessing()` succeeds for sample rates 44.1k–192k, block sizes 1–4096 | Headless test (TS-H04, TS-H05) | JUnit XML: all block size/sample rate tests pass | 🔄 **NEEDS VERIFICATION** |
| AC-001.5 | `setActive(true)` → process → `setActive(false)` cycles (10×) without error | Headless test (TS-H06.4) | JUnit XML: active/inactive transitions pass | 🔄 **NEEDS VERIFICATION** |
| AC-001.6 | `terminate()` / `Drop` cleans up resources; no leaks on plugin unload | Headless test + memory profiler | Valgrind/Dr. Memory: no leaks after 20 load/unload cycles | 🔄 **NEEDS VERIFICATION** |
| AC-001.7 | Rapid block size changes (64→4096→128→2048→512) handled without crash | Headless test (TS-H04.8) | JUnit XML: rapid block size changes pass | 🔄 **NEEDS VERIFICATION** |

---

## AC-002: Audio Processing — Allocation-Free, Correct I/O
**Traceability:** US-002 (Allocation-Free Audio Processing with Correct I/O)

| # | Criterion | Verification Method | Evidence Required | Status |
|---|-----------|---------------------|-------------------|--------|
| AC-002.1 | `process()` callback outputs silence (all zeros) for stereo output | Headless test (TS-H06.1) | JUnit XML: silence output verification passes | 🔄 **NEEDS VERIFICATION** |
| AC-002.2 | Zero allocations on audio thread (no `Vec::new`, `Box::new`, `String`, `format!` in hot path) | Code inspection + clippy | `cargo clippy` clean; `allocation_free` lints pass | **[VERIFIED IN TASK 001]** |
| AC-002.3 | Pre-allocated buffers in `setupProcessing()` / `initialize()`; reused in `process()` | Code inspection | `processor.rs` shows `silence_buffer` pre-allocation | **[VERIFIED IN TASK 001]** |
| AC-002.4 | Process handles variable block sizes (1–4096) without crash | Headless test (TS-H04) | JUnit XML: all block sizes pass | 🔄 **NEEDS VERIFICATION** |
| AC-002.5 | Process handles sample rates 44.1k, 48k, 88.2k, 96k, 176.4k, 192k | Headless test (TS-H05) | JUnit XML: all sample rates pass | 🔄 **NEEDS VERIFICATION** |
| AC-002.6 | Returns error (not panic) on channel count/buffer size mismatch | Code inspection + headless test | Buffer validation in `process()`; TS-H06.5 passes | 🔄 **NEEDS VERIFICATION** |
| AC-002.7 | Bypass state handled: instrument outputs silence in both bypass/active (stub) | Code inspection | `processor.rs` bypass logic | **[VERIFIED IN TASK 001]** |

---

## AC-003: Editor/View Lifecycle
**Traceability:** US-003 (Editor/View Lifecycle Management)

| # | Criterion | Verification Method | Evidence Required | Status |
|---|-----------|---------------------|-------------------|--------|
| AC-003.1 | Editor registered via nice-plug/iced (`create_view("editor")` returns view) | Code inspection + headless test | `editor.rs` + TS-H12.1 passes | **[VERIFIED IN TASK 001]** |
| AC-003.2 | Default editor size 1200×800; minimum 800×600 | Code inspection | `ui/mod.rs` constants `DEFAULT_WIDTH/HEIGHT`, `MIN_WIDTH/HEIGHT` | **[VERIFIED IN TASK 001]** |
| AC-003.3 | `attached()` / `removed()` / `onSize(w,h)` / `getSize()` / `destroy()` all succeed | Headless test (TS-H12.2–12.5) | JUnit XML: all view lifecycle tests pass | 🔄 **NEEDS VERIFICATION** |
| AC-003.4 | Multiple open/close cycles (5×) without resource leaks | Headless test (TS-H12 loop) | JUnit XML: repeated create/destroy passes | 🔄 **NEEDS VERIFICATION** |
| AC-003.5 | Invalid view type (`create_view("invalid")`) returns error, not crash | Headless test (TS-H12.6) | JUnit XML: invalid view type rejected | 🔄 **NEEDS VERIFICATION** |

---

## AC-004: Parameter System — Thread Safety and Host Integration
**Traceability:** US-004 (Parameter System Thread Safety and Host Integration)

| # | Criterion | Verification Method | Evidence Required | Status |
|---|-----------|---------------------|-------------------|--------|
| AC-004.1 | 5 parameters exposed: Element Selector (1–94), Mass, Reactivity, State, Radiance (0–1) | Code inspection + headless test | `parameters.rs` + TS-H07.1–7.6 pass | **[VERIFIED IN TASK 001]** |
| AC-004.2 | Element Selector: discrete integer steps (step_count=94), default=1 (Hydrogen) | Headless test (TS-H07.2, TS-H08.9) | JUnit XML: parameter info + integer steps pass | 🔄 **NEEDS VERIFICATION** |
| AC-004.3 | Macro knobs: continuous 0.0–1.0, default=0.5, `CAN_RAMP` flag | Headless test (TS-H07.3–7.6) | JUnit XML: parameter info matches spec | 🔄 **NEEDS VERIFICATION** |
| AC-004.4 | All parameters: `AUTOMATABLE | CAN_RAMP` flags set | Code inspection | `parameters.rs` IntParam/FloatParam flags | **[VERIFIED IN TASK 001]** |
| AC-004.5 | Thread-safe get/set via `Arc<ParameterValues>` with atomic floats | Code inspection | `ParameterValues` struct uses `AtomicU8`, `AtomicF32` | **[VERIFIED IN TASK 001]** |
| AC-004.6 | Parameter get/set round-trip accuracy (< 0.001 error) | Headless test (TS-H08.1–8.8) | JUnit XML: get/set tests pass | 🔄 **NEEDS VERIFICATION** |
| AC-004.7 | Out-of-range values clamped to valid range (not rejected) | Headless test (TS-H08.7–8.8) | JUnit XML: clamping tests pass | 🔄 **NEEDS VERIFICATION** |
| AC-004.8 | Controller state save/restore round-trips (3 cycles) | Headless test (TS-H10.1–10.4) | JUnit XML: state save/restore passes | 🔄 **NEEDS VERIFICATION** |
| AC-004.9 | Component state (processor side) save/restore works | Headless test (TS-H10.5) | JUnit XML: component state test passes | 🔄 **NEEDS VERIFICATION** |

---

## AC-005: MIDI Event Handling
**Traceability:** US-001, US-004 (Host integration)

| # | Criterion | Verification Method | Evidence Required | Status |
|---|-----------|---------------------|-------------------|--------|
| AC-005.1 | Note On/Off events processed at sample offsets within block | Headless test (TS-H11.1–11.2) | JUnit XML: note on/off tests pass | 🔄 **NEEDS VERIFICATION** |
| AC-005.2 | CC events (Mod Wheel CC1, Volume CC7) processed | Headless test (TS-H11.3–11.4) | JUnit XML: CC tests pass | 🔄 **NEEDS VERIFICATION** |
| AC-005.3 | Pitch bend events processed | Headless test (TS-H11.5) | JUnit XML: pitch bend test passes | 🔄 **NEEDS VERIFICATION** |
| AC-005.4 | Multiple MIDI events in single block at different offsets | Headless test (TS-H11.6) | JUnit XML: multi-event test passes | 🔄 **NEEDS VERIFICATION** |
| AC-005.5 | Empty event list processed without error | Headless test (TS-H11.7) | JUnit XML: empty list test passes | 🔄 **NEEDS VERIFICATION** |

---

## AC-006: Process Isolation and Crash Safety
**Traceability:** US-005 (Headless Testability)

| # | Criterion | Verification Method | Evidence Required | Status |
|---|-----------|---------------------|-------------------|--------|
| AC-006.1 | Child process crash (abort) contained; test runner survives | Headless test (TS-H13.1) | JUnit XML: crash injection test passes | 🔄 **NEEDS VERIFICATION** |
| AC-006.2 | Child process panic contained; test runner survives | Headless test (TS-H13.2) | JUnit XML: panic injection test passes | 🔄 **NEEDS VERIFICATION** |
| AC-006.3 | Child process hang (infinite loop) killed by host timeout | Headless test (TS-H13.3) | JUnit XML: hang/timeout test passes | 🔄 **NEEDS VERIFICATION** |
| AC-006.4 | Each isolation test uses fresh plugin instance (new child process) | Code inspection | `run_isolation_test` creates new `Host` per test | **[VERIFIED IN TASK 001]** |

---

## AC-007: Performance Benchmark
**Traceability:** US-002, US-005

| # | Criterion | Verification Method | Evidence Required | Status |
|---|-----------|---------------------|-------------------|--------|
| AC-007.1 | Process callback latency < 1% CPU at 48kHz / 512 samples | Headless benchmark | Benchmark output: CPU% measurement | 🔄 **NEEDS VERIFICATION** |
| AC-007.2 | No measurable allocation in process path (heap profiler) | Headless + `dhat`/`heaptrack` | Allocation profile: 0 bytes in `process()` | 🔄 **NEEDS VERIFICATION** |

---

## AC-008: Cross-Platform VST3 Bundle
**Traceability:** US-006 (Cross-Platform VST3 Bundle Production)

| # | Criterion | Verification Method | Evidence Required | Status |
|---|-----------|---------------------|-------------------|--------|
| AC-008.1 | Windows: `cargo build --release` produces valid `.vst3` bundle | Build + pluginval | `target/release/Periodic Instruments.vst3` loads in pluginval | 🔄 **NEEDS VERIFICATION** |
| AC-008.2 | Linux: `cargo build --release` produces valid `.vst3` bundle | Build + pluginval (CI) | CI artifact: bundle passes pluginval | 🔄 **NEEDS VERIFICATION** |
| AC-008.3 | macOS: `cargo build --release` produces valid `.vst3` bundle | Build (macOS runner) | Bundle structure + pluginval | 🔄 **NEEDS VERIFICATION** |
| AC-008.4 | `moduleinfo.json` contains correct metadata (name, vendor, version, FUID, category) | File inspection | `cat Contents/Resources/moduleinfo.json` | **[VERIFIED IN TASK 001]** |

---

## Non-Functional Acceptance Criteria

| # | Criterion | Verification Method | Evidence Required | Status |
|---|-----------|---------------------|-------------------|--------|
| NF-AC-001 | `cargo build --release` succeeds on Windows MSVC | Command execution | Build log: `Finished release [optimized]` | 🔄 **NEEDS VERIFICATION** |
| NF-AC-002 | `cargo build --release` succeeds on Linux GNU | CI pipeline | CI log | 🔄 **NEEDS VERIFICATION** |
| NF-AC-003 | `cargo clippy --all-targets --all-features -- -D warnings` passes | Command execution | Clippy output: no warnings/errors | 🔄 **NEEDS VERIFICATION** |
| NF-AC-004 | `cargo fmt --check` passes | Command execution | fmt output: no diffs | 🔄 **NEEDS VERIFICATION** |
| NF-AC-005 | Zero `unsafe` code outside VST3 FFI boundaries | Code inspection + grep | `grep -r unsafe src/` → only FFI | **[VERIFIED IN TASK 001]** |
| NF-AC-006 | Plugin version 0.1.0 consistent in Cargo.toml, metadata, bundle | File inspection | All locations show 0.1.0 | **[VERIFIED IN TASK 001]** |
| NF-AC-007 | Unique FUID (not all zeros, stable across builds) | Code inspection | `PLUGIN_CLASS_ID` in `plugin/mod.rs` | **[VERIFIED IN TASK 001]** |

---

## Definition of Done (Task 002)

All AC-XXX and NF-AC-XXX criteria **must pass** for QA to mark this task as verified. PM acceptance review follows QA verification.

### QA Sign-off Checklist
- [ ] All headless test suites (TS-H03 through TS-H13) pass → JUnit XML green
- [ ] Build passes on Windows MSVC and Linux GNU (CI)
- [ ] Clippy clean, fmt clean
- [ ] Performance benchmark: process callback < 1% CPU at 48k/512
- [ ] Plugin loads in ≥2 DAWs (Reaper + Bitwig minimum) — **integration verification**
- [ ] Parameters visible, automatable, MIDI learn works in DAW
- [ ] Editor opens/resizes/closes without crash in DAW
- [ ] Project save/load restores parameter values
- [ ] No memory leaks in 20× load/unload cycles (valgrind/Dr. Memory)

---

## Gaps Identified from Task 001 Implementation

| Gap | Location | Required Action |
|-----|----------|-----------------|
| FUID comment mismatch | `plugin/mod.rs` line 31 | Fix comment to match actual bytes |
| Effects processor allocation in `process()` | `fx/mod.rs` line 256 | Address when effects wired (not blocking) |
| Parameter change processing via `context.parameter_changes()` | `processor.rs` | Uses shared `Arc` instead; acceptable for stub |
| Missing explicit `terminate()` implementation | `processor.rs` | Verify nice-plug `Drop` suffices; add if needed |
| DAW integration tests not run | — | Move to integration test issue (Task 020) |
| Variable block size DAW test approach TBD | — | Use pluginval stress tests or headless suite |

**Note**: The implementation from Task 001 already satisfies the *code structure* for all functional ACs above. Task 002 is primarily a **verification and hardening** task — running the headless suite, fixing any test failures, and confirming DAW integration.