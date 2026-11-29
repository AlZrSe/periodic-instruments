# User Stories — Task 002: VST3 Plugin Skeleton and Host Lifecycle

## Context
This task verifies and completes the VST3 plugin entry point and host lifecycle implementation. The foundation from Task 001 already implements most requirements; this task focuses on **verification**, **gap closure**, and **production hardening** so the plugin reliably loads in any VST3 host, processes audio within constraints, and manages the editor lifecycle cleanly.

---

## User Stories

### US-001: Plugin Instantiation and Lifecycle in Any VST3 Host
**As a** plugin developer / DAW user  
**I want** the plugin to instantiate, initialize, process, and terminate cleanly in any VST3-compatible host (Reaper, Bitwig, Ableton Live, Cubase, Studio One, FL Studio, etc.)  
**So that** users can reliably use the plugin in their production environment without crashes or host-specific issues

**Details:**
- `initialize()` / `setupProcessing()` / `setActive(true/false)` / `terminate()` must complete without errors
- Host-thread mutations (parameter changes, state save/restore) must be thread-safe
- Audio thread must read only immutable/shared state; no locks, no allocations
- Must handle rapid activate/deactivate cycles (e.g., track arming, solo/mute)

---

### US-002: Allocation-Free Audio Processing with Correct I/O
**As a** audio engine developer  
**I want** the process callback to be strictly allocation-free, handle stereo I/O correctly, and respect host buffer size/sample rate  
**So that** the plugin meets real-time audio constraints and passes audio through silently (stub) without glitches

**Details:**
- Stereo output (2 channels), no input required (instrument)
- Process callback: zero output buffers (silence) — stub for now
- Pre-allocate all buffers in `setupProcessing()` / `initialize()`
- Support block sizes 1–4096 samples; sample rates 44.1k–192k Hz
- Return `ProcessStatus::Normal` on success; error on buffer/channel mismatch

---

### US-003: Editor/View Lifecycle Management
**As a** UI developer / DAW user  
**I want** the editor to open, resize, close, and reopen reliably without leaks or crashes  
**So that** users can access the UI when needed and the host remains stable

**Details:**
- Editor registration via nice-plug/iced (`create_view("editor")`)
- Default size 1200×800, minimum 800×600
- `attached()` / `removed()` / `onSize()` / `getSize()` / `destroy()` all work
- Multiple open/close cycles without resource leaks
- Invalid view type (`create_view("invalid")`) returns error, not crash

---

### US-004: Parameter System Thread Safety and Host Integration
**As a** plugin developer  
**I want** all 5 parameters (Element Selector, Mass, Reactivity, State, Radiance) to be fully automatable, support MIDI learn, and handle concurrent host-thread / audio-thread access correctly  
**So that** automation, MIDI CC mapping, and preset recall work reliably

**Details:**
- Parameter 0: Element Selector (1–94, discrete integer steps, default 1)
- Parameters 1–4: Macro knobs (0.0–1.0, continuous, default 0.5)
- All parameters: `AUTOMATABLE | CAN_RAMP` flags
- Thread-safe get/set via `Arc<ParameterValues>` with atomic floats
- State save/restore (controller + component state) round-trips correctly

---

### US-005: Headless Testability and CI Integration
**As a** QA engineer / CI pipeline  
**I want** the plugin to be testable in a headless environment (no GUI, no DAW) via `vst3-host` process isolation  
**So that** every commit can be validated automatically for crashes, audio correctness, parameter behavior, and process isolation

**Details:**
- Headless test suite (`tests/headless_host.rs`) exercises all lifecycle paths
- JUnit XML output for CI integration
- Process isolation tests verify child-process crashes/panics/hangs don't affect test runner
- Performance benchmark: process callback < 1% CPU at 48k/512 samples

---

### US-006: Cross-Platform VST3 Bundle Production
**As a** release engineer  
**I want** `cargo build --release` to produce a valid, loadable `.vst3` bundle on Windows, Linux, and macOS  
**So that** distribution artifacts are correct without manual packaging steps

**Details:**
- Windows: `Contents/x86_64-win/Periodic Instruments.dll` + `moduleinfo.json`
- Linux: `Contents/x86_64-linux/libPeriodicInstruments.so` + `moduleinfo.json`
- macOS: `Contents/MacOS/Periodic Instruments` + `Info.plist` + `moduleinfo.json`
- Bundle metadata: name, vendor, version, category, FUID, SDK version all correct

---

## Non-Functional Requirements

| Requirement | Detail |
|-------------|--------|
| **Real-time safety** | Zero allocations in `process()`; no locks; no syscalls; no unbounded loops |
| **Thread safety** | Host-thread mutations via params/state; audio thread reads immutable refs only |
| **Error handling** | Validate buffer sizes/channel counts; return error (not panic) on mismatch |
| **Performance** | Process callback < 1% CPU at 48kHz / 512 samples (measured headless) |
| **Build reproducibility** | `cargo build --release` succeeds on clean clone (Windows MSVC, Linux GNU, macOS) |
| **Code quality** | `cargo clippy --all-targets --all-features -- -D warnings` clean; `cargo fmt --check` clean |
| **No unsafe** | Zero `unsafe` outside VST3 FFI boundaries (enforced by clippy) |

---

## Dependencies
- **Task 001 (DONE)**: Foundation — project structure, Cargo.toml, build.rs, plugin skeleton, parameters, processor stub, editor stub, headless test suite

---

## Out of Scope for This Task
- Any synthesis/DSP engines (Task 003+)
- Per-element sound definitions (Task 004+)
- Effects chain implementations (Task 005+)
- Periodic table UI view (Task 006+)
- Preset browser / MIDI learn UI (Task 007+)
- MPE support (Task 008+)
- Resource loading (samples, wavetables, IRs)

---

## Definition of Ready (for SWE)
- [x] This spec is reviewed and approved
- [x] Task 001 code review complete (all static ACs satisfied)
- [x] Headless test suite exists (`tests/headless_host.rs`)
- [x] VST3 SDK available in build environment
- [ ] Target DAWs for integration testing identified (min 2)