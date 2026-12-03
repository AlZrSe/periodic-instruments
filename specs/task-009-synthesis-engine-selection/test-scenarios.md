# Test Scenarios — Task 009: Synthesis Engine Selection per Element Category

Each scenario is a **specific, executable test case** for QA verification. Scenarios are grouped by acceptance criterion.

**Test Infrastructure:** Headless test binary at `tests/headless_host.rs` using `vst3-host` for process-isolated plugin hosting. Outputs JUnit XML + human-readable summary.

**Run Command:**
```bash
cargo test --features headless --test headless_host -- --nocapture
# Or via script:
./scripts/test-headless.sh  # Linux
.\scripts\test-headless.bat  # Windows
```

**Extended for Crash Injection:**
```bash
cargo test --features "headless,crash-injection" --test headless_host -- --nocapture
```

---

## TS-001: EngineKind Enum and VoiceEngine Trait (AC-001)

### TS-001.1: EngineKind Enum Exists with 5 Variants
**Precondition:** Code compiles  
**Steps:** Inspect `src/core/engine.rs`  
**Expected:** `EngineKind` enum with variants `Subtractive`, `FM`, `Wavetable`, `Granular`, `PhysicalModeling`  
**Evidence:** JUnit XML: `TS-H16.1: EngineKind Enum` passes (compile test)

### TS-001.2: VoiceEngine Trait Defined with Required Methods
**Precondition:** Code compiles  
**Steps:** Inspect `src/core/engine.rs`  
**Expected:** Trait with `render_block`, `note_on`, `note_off`, `set_patch`, `engine_kind` methods  
**Evidence:** JUnit XML: `TS-H16.2: VoiceEngine Trait` passes (compile test)

### TS-001.3: VoiceEngine Trait is Send + Sync
**Precondition:** Code compiles  
**Steps:** Verify trait bounds  
**Expected:** `trait VoiceEngine: Send + Sync`  
**Evidence:** JUnit XML: `TS-H16.3: Trait Bounds` passes

### TS-001.4: No Allocations in Trait Signatures
**Precondition:** Code compiles  
**Steps:** Run `cargo clippy` with `allocation_free` lints  
**Expected:** No clippy warnings about allocations in trait methods  
**Evidence:** JUnit XML: `TS-H16.4: No Allocations in Trait` passes

---

## TS-002: Engine Factory Mapping (AC-002)

### TS-002.1: EngineFactory Module Exists
**Precondition:** Code compiles  
**Steps:** Inspect `src/core/engine_factory.rs`  
**Expected:** Module with `engine_for_category` and `create_engine` functions  
**Evidence:** JUnit XML: `TS-H16.5: Factory Module` passes

### TS-002.2: All 10 ElementCategory Mapped Correctly
**Precondition:** Factory implemented  
**Steps:** Unit test calls `engine_for_category` for each category  
**Expected:**
| Category | Expected EngineKind |
|----------|---------------------|
| AlkaliMetal | Subtractive |
| AlkalineEarthMetal | Subtractive |
| TransitionMetal | Subtractive |
| PostTransitionMetal | Subtractive |
| Metalloid | FM |
| Nonmetal | Subtractive |
| Halogen | Subtractive |
| NobleGas | Subtractive |
| Lanthanide | FM |
| Actinide | Granular |

**Evidence:** JUnit XML: `TS-H16.6: Category Mapping` passes with all 10 assertions

### TS-002.3: create_engine Returns Concrete Subtractive Engine
**Precondition:** Factory implemented  
**Steps:** Call `create_engine(EngineKind::Subtractive, 44100.0)`  
**Expected:** Returns `Box<dyn VoiceEngine>` with `engine_kind() == EngineKind::Subtractive`  
**Evidence:** JUnit XML: `TS-H16.7: Create Subtractive` passes

### TS-002.4: create_engine Returns Concrete FM Engine
**Precondition:** Factory implemented  
**Steps:** Call `create_engine(EngineKind::FM, 44100.0)`  
**Expected:** Returns `Box<dyn VoiceEngine>` with `engine_kind() == EngineKind::FM`  
**Evidence:** JUnit XML: `TS-H16.8: Create FM` passes

### TS-002.5: create_engine Returns Stub Engines
**Precondition:** Factory implemented  
**Steps:** Call `create_engine` for `Wavetable`, `Granular`, `PhysicalModeling`  
**Expected:** Each returns `Box<dyn VoiceEngine>` with correct `engine_kind()`  
**Evidence:** JUnit XML: `TS-H16.9: Create Wavetable`, `TS-H16.10: Create Granular`, `TS-H16.11: Create PhysicalModeling` pass

### TS-002.6: Factory Accepts Optional Patch for Engine Kind Override
**Precondition:** Patch struct defined (Task 008)  
**Steps:** Call `create_engine(kind, sr, Some(patch))` where patch has different engine_kind  
**Expected:** Returns engine matching `patch.engine_kind`, not derived kind  
**Evidence:** JUnit XML: `TS-H16.12: Patch Override` passes

---

## TS-003: Subtractive Engine Audio Output (AC-003)

### TS-003.1: SubtractiveEngine Implements VoiceEngine
**Precondition:** Code compiles  
**Steps:** Inspect `src/core/engines/subtractive.rs`  
**Expected:** Full trait implementation  
**Evidence:** JUnit XML: `TS-H16.13: Subtractive Impl` passes

### TS-003.2: Uses Oscillator with ElementConfig Waveform
**Precondition:** Engine implemented  
**Steps:** Unit test creates engine with different `ElementConfig` waveforms  
**Expected:** Oscillator waveform matches config (Sine for H, Saw for C, etc.)  
**Evidence:** JUnit XML: `TS-H16.14: Waveform From Config` passes

### TS-003.3: Uses Filter with VoiceParams Effective Cutoff/Resonance
**Precondition:** Engine implemented  
**Steps:** Unit test varies macros, checks filter cutoff  
**Expected:** Filter cutoff tracks `params.effective_cutoff()`  
**Evidence:** JUnit XML: `TS-H16.15: Filter Cutoff Mapping` passes

### TS-003.4: Uses Envelope with VoiceParams Effective Times
**Precondition:** Engine implemented  
**Steps:** Unit test triggers note_on/off, checks envelope segments  
**Expected:** Attack/decay/sustain/release match `params.effective_*()`  
**Evidence:** JUnit XML: `TS-H16.16: Envelope Times Mapping` passes

### TS-003.5: Macro Mapping Per docs/elements.md
**Precondition:** Engine implemented  
**Steps:** Audio test with varied macros, analyze output spectrum  
**Expected:**
- High Mass → longer decay, more low-end
- High Reactivity → brighter filter, faster attack
- High State → higher sustain
- High Radiance → spectral shift up

**Evidence:** JUnit XML: `TS-H16.17: Macro Mapping` passes (spectral analysis)

### TS-003.6: Per-Element Base Config from ElementConfig
**Precondition:** Engine implemented  
**Steps:** Render Hydrogen (1) vs Carbon (6) vs Gold (79) with same macros  
**Expected:** Distinct timbres per element base config  
**Evidence:** JUnit XML: `TS-H16.18: Element Config Differences` passes

### TS-003.7: Audio Smoke Test — Non-Silent Output
**Precondition:** Plugin instantiated, `setup_processing(44100, 512)`, `set_active(true)`  
**Steps:**
1. Set Element Selector to 1 (Hydrogen, Subtractive)
2. `note_on(60, 100)`
3. `process()` for 10 blocks
4. Measure RMS of output

**Expected:** Output RMS > -60 dBFS (audible signal)  
**Evidence:** JUnit XML: `TS-H16.19: Subtractive Audio Output` passes with RMS value

### TS-003.8: Zero Allocations in Render Block
**Precondition:** Engine implemented  
**Steps:** Run under `heaptrack` for 1000 process blocks with 64 voices  
**Expected:** 0 bytes allocated in `render_block` / `process()` path  
**Evidence:** JUnit XML: `TS-H16.20: Subtractive Alloc Free` passes (heaptrack report)

### TS-003.9: Polyphony — 64 Voices Each with Engine
**Precondition:** Plugin instantiated  
**Steps:** Trigger 64 simultaneous notes, verify all render  
**Expected:** 64 active voices, each with own engine instance, no crashes  
**Evidence:** JUnit XML: `TS-H16.21: 64 Voice Polyphony` passes

---

## TS-004: FM Engine Audio Output for Lanthanides (AC-004)

### TS-004.1: FMEngine Implements VoiceEngine
**Precondition:** Code compiles  
**Steps:** Inspect `src/core/engines/fm.rs`  
**Expected:** Full trait implementation  
**Evidence:** JUnit XML: `TS-H16.22: FM Impl` passes

### TS-004.2: 2-Operator FM Structure
**Precondition:** Engine implemented  
**Steps:** Unit test inspects engine internals (or tests behavior)  
**Expected:** Carrier + Modulator oscillators, both Sine  
**Evidence:** JUnit XML: `TS-H16.23: FM Structure` passes

### TS-004.3: Carrier Frequency = Note Pitch
**Precondition:** Engine implemented  
**Steps:** `note_on(69, 100)` (A4 = 440 Hz), render, measure fundamental  
**Expected:** Carrier fundamental ≈ 440 Hz  
**Evidence:** JUnit XML: `TS-H16.24: Carrier Pitch` passes

### TS-004.4: Ratio Controlled by Radiance (0.5× to 2.0×)
**Precondition:** Engine implemented  
**Steps:** Set Radiance=0.0, 0.5, 1.0; measure modulator frequency  
**Expected:** Ratio = 0.5, 1.0, 2.0 respectively  
**Evidence:** JUnit XML: `TS-H16.25: Ratio From Radiance` passes

### TS-004.5: Modulation Index Controlled by Reactivity (0.0 to 10.0)
**Precondition:** Engine implemented  
**Steps:** Set Reactivity=0.0, 0.5, 1.0; analyze spectrum for sidebands  
**Expected:** Modulation index = 0.0, 5.0, 10.0; sideband count increases  
**Evidence:** JUnit XML: `TS-H16.26: Mod Index From Reactivity` passes

### TS-004.6: Separate ADSR Envelopes for Carrier and Modulator
**Precondition:** Engine implemented  
**Steps:** Trigger note_on, render envelope segments separately  
**Expected:** Two independent envelopes; modulator can be faster  
**Evidence:** JUnit XML: `TS-H16.27: Dual Envelopes` passes

### TS-004.7: Macro Mapping for Lanthanide Character
**Precondition:** Engine implemented  
**Steps:** Audio test with Ce (58), Nd (60), Eu (63) — vary macros  
**Expected:**
- High Reactivity → more sidebands, "shimmer"
- Radiance shifts spectral center (green=upper-mid, red=low-mid)
- Mass → longer decay
- State → sustain level

**Evidence:** JUnit XML: `TS-H16.28: Lanthanide Macro Mapping` passes

### TS-004.8: Audio Smoke Test — Non-Silent Output for Lanthanide
**Precondition:** Plugin instantiated, `setup_processing(44100, 512)`, `set_active(true)`  
**Steps:**
1. Set Element Selector to 58 (Cerium, Lanthanide → FM)
2. `note_on(60, 100)`
3. `process()` for 10 blocks
4. Measure RMS of output

**Expected:** Output RMS > -60 dBFS (audible FM signal)  
**Evidence:** JUnit XML: `TS-H16.29: FM Audio Output` passes with RMS value

### TS-004.9: Zero Allocations in Render Block
**Precondition:** Engine implemented  
**Steps:** Run under `heaptrack` for 1000 process blocks with 64 voices  
**Expected:** 0 bytes allocated in `render_block` / `process()` path  
**Evidence:** JUnit XML: `TS-H16.30: FM Alloc Free` passes (heaptrack report)

---

## TS-005: Stub Engines (AC-005)

### TS-005.1: WavetableEngine Implements VoiceEngine, Returns Silence
**Precondition:** Stubs implemented  
**Steps:** Instantiate, `note_on`, `render_block`, check output  
**Expected:** Output buffer all zeros; `engine_kind() == Wavetable`  
**Evidence:** JUnit XML: `TS-H16.31: Wavetable Stub` passes

### TS-005.2: GranularEngine Implements VoiceEngine, Returns Silence
**Precondition:** Stubs implemented  
**Steps:** Same as TS-005.1  
**Expected:** Output buffer all zeros; `engine_kind() == Granular`  
**Evidence:** JUnit XML: `TS-H16.32: Granular Stub` passes

### TS-005.3: PhysicalModelingEngine Implements VoiceEngine, Returns Silence
**Precondition:** Stubs implemented  
**Steps:** Same as TS-005.1  
**Expected:** Output buffer all zeros; `engine_kind() == PhysicalModeling`  
**Evidence:** JUnit XML: `TS-H16.33: PhysicalModeling Stub` passes

### TS-005.4: Stubs No-Op on note_on/note_off/set_patch
**Precondition:** Stubs implemented  
**Steps:** Call all methods, verify no panic  
**Expected:** All return `Ok(())` or `()`; no side effects  
**Evidence:** JUnit XML: `TS-H16.34: Stub Methods Safe` passes

### TS-005.5: Debug Build Logs "stub" Message
**Precondition:** Stubs implemented, debug build  
**Steps:** Call `render_block` in debug build, check stderr  
**Expected:** Log message contains "stub" or engine name  
**Evidence:** JUnit XML: `TS-H16.35: Stub Debug Log` passes (optional)

---

## TS-006: Voice Engine Integration and Swap (AC-006)

### TS-006.1: Voice Struct Contains Box<dyn VoiceEngine>
**Precondition:** Voice modified  
**Steps:** Inspect `src/core/voice.rs`  
**Expected:** Field `engine: Box<dyn VoiceEngine>`  
**Evidence:** JUnit XML: `TS-H16.36: Voice Has Engine` passes

### TS-006.2: VoiceManager Creates Engine on Allocation
**Precondition:** VoiceManager modified  
**Steps:** Allocate voice via `note_on`, inspect voice.engine  
**Expected:** Engine present, matches element category  
**Evidence:** JUnit XML: `TS-H16.37: Engine Created on Alloc` passes

### TS-006.3: Element Change Triggers Engine Swap (Category Change)
**Precondition:** Parameter change queue + ElementChanged event implemented  
**Steps:**
1. Set Element=1 (Hydrogen, AlkaliMetal → Subtractive), `note_on(60, 100)`
2. `process()` — verify Subtractive engine
3. Set Element=58 (Cerium, Lanthanide → FM) via parameter change
4. `process()` — drain queue, `ElementChanged` event
5. Verify engine swapped to FM

**Expected:** Engine kind changes from Subtractive to FM  
**Evidence:** JUnit XML: `TS-H16.38: Engine Swap On Category Change` passes

### TS-006.4: No Engine Swap on Same Category
**Precondition:** Engine swap implemented  
**Steps:** Change Element within same category (e.g., 1→3, both AlkaliMetal)  
**Expected:** Engine instance reused (same pointer or same kind)  
**Evidence:** JUnit XML: `TS-H16.39: No Swap Same Category` passes

### TS-006.5: Render Path Calls engine.render_block()
**Precondition:** Processor modified  
**Steps:** Inspect `processor.rs` render loop  
**Expected:** `for voice in voices.iter_active_mut() { voice.engine.render_block(...) }`  
**Evidence:** JUnit XML: `TS-H16.40: Render Path Calls Engine` passes

### TS-006.6: No Memory Leaks on Engine Swap
**Precondition:** Engine swap implemented  
**Steps:** 20× cycle: allocate voice, change element category 10×, free voice  
**Expected:** Memory stable; valgrind/Dr. Memory clean  
**Evidence:** JUnit XML: `TS-H16.41: No Leaks On Swap` passes

---

## TS-007: Patch Integration (AC-007)

### TS-007.1: Patch Struct Defined with EngineKind
**Precondition:** Patch defined (Task 008)  
**Steps:** Inspect `src/core/patch.rs`  
**Expected:** `Patch { engine_kind: EngineKind, ... }`  
**Evidence:** JUnit XML: `TS-H16.42: Patch Struct` passes

### TS-007.2: set_patch Implemented for All Engines
**Precondition:** Engines implemented  
**Steps:** Call `set_patch` on each engine type with valid patch  
**Expected:** No panic; engine applies params  
**Evidence:** JUnit XML: `TS-H16.43: Set Patch All Engines` passes

### TS-007.3: Subtractive/FM Engines Apply Patch Params
**Precondition:** Patch params defined for each engine  
**Steps:** Create patch with specific params, load, verify engine state  
**Expected:** Engine params match patch  
**Evidence:** JUnit XML: `TS-H16.44: Patch Applied` passes

### TS-007.4: Factory Uses Patch EngineKind When Present
**Precondition:** Factory updated  
**Steps:** Call `create_engine` with patch specifying FM for AlkaliMetal element  
**Expected:** Returns FM engine, not Subtractive  
**Evidence:** JUnit XML: `TS-H16.45: Factory Respects Patch` passes

---

## TS-008: Regression — Existing Headless Tests Still Pass

### TS-008.1: All Task 005 Headless Tests Pass
**Steps:** Run full headless test suite (TS-H03 through TS-H15)  
**Expected:** All tests pass (JUnit XML all green)  
**Evidence:** JUnit XML summary: 0 failures, 0 errors

---

## TS-009: Cross-Platform Build Verification

### TS-009.1: Windows MSVC Build
**Steps:** `cargo build --release` on Windows (MSVC toolchain)  
**Expected:** Success; `.vst3` bundle created  
**Evidence:** Build log

### TS-009.2: Linux GNU Build
**Steps:** `cargo build --release` on Linux (GNU toolchain) — CI  
**Expected:** Success; `.vst3` bundle created  
**Evidence:** CI log

### TS-009.3: macOS Build (if runner available)
**Steps:** `cargo build --release` on macOS  
**Expected:** Success; `.vst3` bundle created  
**Evidence:** Build log

---

## TS-010: Code Quality Gates

### TS-010.1: Clippy Clean
**Steps:** `cargo clippy --all-targets --all-features -- -D warnings`  
**Expected:** Zero warnings/errors  
**Evidence:** Clippy output

### TS-010.2: Format Check
**Steps:** `cargo fmt --check`  
**Expected:** No diffs  
**Evidence:** fmt output

### TS-010.3: No Unsafe Outside FFI
**Steps:** `grep -r unsafe src/`  
**Expected:** Only FFI-related `unsafe` (e.g., in nice-plug/vst3-sys bindings)  
**Evidence:** grep output

---

## TS-011: Performance Benchmarks

### TS-011.1: Process Callback CPU Usage — Subtractive (64 voices)
**Steps:** Run `process()` in loop for 10,000 blocks at 48kHz/512 samples; 64 active voices with Subtractive engine; measure wall time  
**Expected:** CPU% < 1% (i.e., 10,000 × 512 / 48000 = 106.6 sec audio processed in < 1.066 sec wall time)  
**Evidence:** Benchmark output printed to console; record ms/block

### TS-011.2: Process Callback CPU Usage — FM (64 voices)
**Steps:** Same as TS-011.1 but with FM engine (Lanthanide elements)  
**Expected:** CPU% < 1%  
**Evidence:** Benchmark output

### TS-011.3: Engine Render Cost Per Voice Per Block
**Steps:** Profile `process()` with 64 voices at 48kHz/512 using `heaptrack` or `perf`  
**Expected:** Subtractive: ~5000 cycles/voice/block; FM: ~12000 cycles/voice/block  
**Evidence:** Profiler report showing cycles for engine render vs total

### TS-011.4: Allocation Profile
**Steps:** Run under `heaptrack` or `dhat` for 1000 process blocks  
**Expected:** Zero allocations in `process()` function (including engine render)  
**Evidence:** Heaptrack/dhat report showing 0 bytes allocated in process path

---

## Test Execution Checklist

| Scenario | Automated (Headless) | Manual (Audio) | Evidence |
|----------|---------------------|----------------|----------|
| TS-001 EngineKind/Trait | ✅ | — | JUnit XML |
| TS-002 Factory Mapping | ✅ | — | JUnit XML |
| TS-003 Subtractive Audio | ✅ | ✅ (verify) | JUnit XML + RMS |
| TS-004 FM Audio | ✅ | ✅ (verify) | JUnit XML + RMS |
| TS-005 Stub Engines | ✅ | — | JUnit XML |
| TS-006 Voice Integration | ✅ | — | JUnit XML |
| TS-007 Patch Integration | ✅ | — | JUnit XML |
| TS-008 Regression | ✅ | — | JUnit XML |
| TS-009 Cross-Platform Build | ✅ (CI) | — | CI logs |
| TS-010 Code Quality | ✅ | — | Tool outputs |
| TS-011 Performance | ✅ | — | Benchmark log |

---

## Pass/Fail Criteria

**Task passes QA** if:
- All headless test scenarios (TS-H16.1–45 + existing TS-H03 through TS-H15) pass → JUnit XML all green
- Build passes on Windows MSVC and Linux GNU (CI)
- Clippy clean, fmt clean
- Performance: process callback < 1% CPU at 48k/512 (both Subtractive and FM, 64 voices)
- Subtractive engine produces audible output (RMS > -60 dBFS)
- FM engine produces audible output for lanthanides (RMS > -60 dBFS)
- Stub engines instantiable, return silence, report correct kind
- Engine swap on element/category change works
- Zero allocations in `process()` (heaptrack/dhat)
- No memory leaks in 20× load/unload cycles (valgrind/Dr. Memory)

**Task fails QA** if:
- Any headless test fails (crash, assertion, timeout)
- Build fails on either platform
- Clippy/fmt violations
- Process callback > 1% CPU
- Subtractive or FM engine produces silence (RMS ≤ -60 dBFS)
- Stub engine panics or returns wrong kind
- Engine swap doesn't trigger on category change
- Memory leaks detected
- Allocations in `process()` path

---

## Notes for QA Engineer

- Run **headless tests first** — they catch crashes, correctness issues, and process isolation before audio verification
- For **TS-003.7/TS-004.8 (Audio Smoke)**: RMS > -60 dBFS is a minimal threshold. Actual output should be well above this for normal playing levels. Verify by ear if possible (render to WAV and listen).
- For **TS-003.5/TS-004.7 (Macro Mapping)**: Use spectral analysis (FFT) to verify macro effects. Reactivity should visibly change spectral centroid; Radiance should shift formant peaks.
- For **TS-006.3 (Engine Swap)**: The `ElementChanged` event from Task 003's parameter queue is the trigger. Verify the queue delivers the event and the voice manager swaps the engine.
- For **TS-011 (Performance)**: Run benchmarks on release builds only. Disable debug assertions (`cargo build --release`).
- For **TS-011.3 (Engine Cost)**: Subtractive = 1 osc + 1 filter + 1 env. FM = 2 ops + 2 envs. Expect FM ~2-3× Subtractive cost. Both should fit in < 1% CPU at 64 voices.
- Document **exact test environment**: CPU model, OS, Rust version, sample rate/block size.
- The `crash-injection` feature must be enabled for isolation tests: `cargo test --features "headless,crash-injection"`