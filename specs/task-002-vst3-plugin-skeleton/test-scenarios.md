# Test Scenarios — Task 002: VST3 Plugin Skeleton and Host Lifecycle

Each scenario is a **specific, executable test case** for QA verification. Scenarios are grouped by acceptance criterion.

**Test Infrastructure:** Headless test binary at `tests/headless_host.rs` using `vst3-host` for process-isolated plugin hosting. Outputs JUnit XML + human-readable summary.

**Run Command:**
```bash
cargo test --features headless --test headless_host -- --nocapture
# Or via script:
./scripts/test-headless.sh  # Linux
.\scripts\test-headless.bat  # Windows
```

---

## TS-001: Headless Test Suite — Discovery & Instantiation (TS-H03)

### TS-001.1: Plugin Bundle Found
**Precondition:** Built `.vst3` bundle exists at `target/release/Periodic Instruments.vst3`  
**Steps:** Headless host loads plugin bundle  
**Expected:** Plugin discovered, factory created, component instantiated  
**Evidence:** JUnit XML: `TS-H03.1` through `TS-H03.3` pass

### TS-001.2: Controller Instantiation — Parameter Count
**Steps:** Query parameter count after instantiation  
**Expected:** Exactly 5 parameters  
**Evidence:** JUnit XML: `TS-H03.4` passes with "Parameter count: 5 (expected 5)"

### TS-001.3: Clean Termination
**Steps:** Host drops plugin instance  
**Expected:** No crashes, child process exits cleanly  
**Evidence:** JUnit XML: `TS-H03.5` passes

---

## TS-002: Headless Test Suite — Audio Processing Block Sizes (TS-H04)

### TS-002.1–7: Process at Standard Block Sizes
**Precondition:** Plugin instantiated, sample rate 44100 Hz  
**Steps:** Call `setup_processing(44100, block_size)`, `set_active(true)`, `process()` for each block size: 64, 128, 256, 512, 1024, 2048, 4096  
**Expected:** All process calls succeed, output buffers valid  
**Evidence:** JUnit XML: `TS-H04: Block Size N samples` all pass

### TS-002.8: Rapid Block Size Changes
**Steps:** Sequential `setup_processing` + `process` at: 64 → 4096 → 128 → 2048 → 512  
**Expected:** All transitions succeed without crash  
**Evidence:** JUnit XML: `TS-H04.8: Rapid Block Size Changes` passes

---

## TS-003: Headless Test Suite — Audio Processing Sample Rates (TS-H05)

### TS-003.1–6: Process at Standard Sample Rates
**Precondition:** Plugin instantiated, block size 256  
**Steps:** Call `setup_processing(sr, 256)`, `set_active(true)`, `process()` for each sample rate: 44100, 48000, 88200, 96000, 176400, 192000 Hz  
**Expected:** All process calls succeed  
**Evidence:** JUnit XML: `TS-H05: Sample Rate N Hz` all pass

---

## TS-004: Headless Test Suite — Output Validation (TS-H06)

### TS-004.1: Silence Output Verification
**Steps:** Run 100 process blocks at 44100/256; verify all output samples == 0.0  
**Expected:** All samples zero (silence)  
**Evidence:** JUnit XML: `TS-H06.1: Silence Output Verification` passes with details showing max sample value

### TS-004.2: NaN/Inf Detection
**Steps:** Run 10 process blocks; scan outputs for NaN/Inf  
**Expected:** Zero NaN/Inf samples  
**Evidence:** JUnit XML: `TS-H06.2: NaN/Inf Detection` passes

### TS-004.3: Denormal Detection
**Steps:** Run 10 process blocks; scan outputs for denormal values (< 1e-38)  
**Expected:** Zero denormals (or flushed to zero)  
**Evidence:** JUnit XML: `TS-H06.3: Denormal Detection` passes

### TS-004.4: Active/Inactive Transitions
**Steps:** 10 cycles of `set_active(true)` → process → `set_active(false)` → process  
**Expected:** No crashes, no audio artifacts, state preserved  
**Evidence:** JUnit XML: `TS-H06.4: Active/Inactive Transitions` passes

### TS-004.5: Buffer Pointer Validation
**Steps:** Process with valid buffers; verify no null/out-of-bounds access  
**Expected:** No memory errors (validated by process isolation)  
**Evidence:** JUnit XML: `TS-H06.5: Buffer Pointer Validation` passes

---

## TS-005: Headless Test Suite — Parameter Enumeration (TS-H07)

### TS-005.1: Parameter Count
**Steps:** Query parameter info list  
**Expected:** 5 parameters returned  
**Evidence:** JUnit XML: `TS-H07.1: Parameter Count` passes

### TS-005.2–6: Parameter Info Accuracy
**Steps:** For each parameter index 0–4, verify:
| Index | Name | Short | Min | Max | Default | Steps | Discrete |
|-------|------|-------|-----|-----|---------|-------|----------|
| 0 | Element Selector | El | 1.0 | 94.0 | 1.0 | 94 | true |
| 1 | Mass | Mass | 0.0 | 1.0 | 0.5 | none | false |
| 2 | Reactivity | Reac | 0.0 | 1.0 | 0.5 | none | false |
| 3 | State | State | 0.0 | 1.0 | 0.5 | none | false |
| 4 | Radiance | Rad | 0.0 | 1.0 | 0.5 | none | false |

**Expected:** All fields match specification  
**Evidence:** JUnit XML: `TS-H07.2` through `TS-H07.6` pass

### TS-005.7: Invalid Parameter Index Rejected
**Steps:** Request parameter info at index 5 (out of bounds)  
**Expected:** Error returned  
**Evidence:** JUnit XML: `TS-H07.7: Invalid Parameter Index` passes

---

## TS-006: Headless Test Suite — Parameter Get/Set (TS-H08)

### TS-006.1: Default Values
**Steps:** Query all parameter values immediately after instantiation  
**Expected:** `[1/93, 0.5, 0.5, 0.5, 0.5]` (normalized)  
**Evidence:** JUnit XML: `TS-H08.1: Default Values` passes

### TS-006.2–5: Macro Knob Set/Readback
**Steps:** For each macro (indices 1–4): set to test value, read back, verify |readback - set| < 0.001
- Mass → 0.75
- Reactivity → 0.25
- State → 1.0
- Radiance → 0.0
**Evidence:** JUnit XML: `TS-H08.2` through `TS-H08.5` pass

### TS-006.6: Element Selector — Set to Gold (79)
**Steps:** Set param 0 to normalized value for element 79 (78/93), read back, verify element = 79  
**Evidence:** JUnit XML: `TS-H08.6: Set Element to 79 (Gold)` passes

### TS-006.7–8: Out-of-Range Clamping
**Steps:** Set Mass to 1.5 → verify clamped to 1.0; set Mass to -0.5 → verify clamped to 0.0  
**Evidence:** JUnit XML: `TS-H08.7`, `TS-H08.8` pass

### TS-006.9: Element Selector Integer Steps Only
**Steps:** Set param 0 to normalized values for 1.5, 2.7, 93.9 → verify readback snaps to integers 2, 3, 94  
**Evidence:** JUnit XML: `TS-H08.9: Element Selector Integer Steps` passes

---

## TS-007: Headless Test Suite — Parameter Automation (TS-H09)

### TS-007.1: Ramp Mass 0→1→0 Over 100 Blocks
**Steps:** 
1. `setup_processing(44100, 256)`, `set_active(true)`
2. For 100 blocks: ramp param 1 (Mass) 0→1 over 50 blocks, 1→0 over 50 blocks; `process()` each block
3. `set_active(false)`
**Expected:** No crashes, parameter changes applied per-block  
**Evidence:** JUnit XML: `TS-H09.1` passes

### TS-007.2: Simultaneous 4-Parameter Automation Over 200 Blocks
**Steps:**
1. `setup_processing(44100, 256)`, `set_active(true)`
2. For 200 blocks: animate all 4 macros with different waveforms (sine, saw, square, triangle); `process()` each block
3. `set_active(false)`
**Expected:** No crashes, all parameters updated per-block  
**Evidence:** JUnit XML: `TS-H09.2` passes

---

## TS-008: Headless Test Suite — State Save/Restore (TS-H10)

### TS-008.1: Get State After Parameter Changes
**Steps:** Set Mass=0.8, Reactivity=0.3, Element=6; `get_state()`  
**Expected:** Non-empty state chunk returned  
**Evidence:** JUnit XML: `TS-H10.1` passes

### TS-008.2: Set State Restores Parameters
**Steps:** Get state → reset params to defaults → `set_state()` → verify params restored  
**Expected:** Mass=0.8, Reactivity=0.3, Element=6 restored within tolerance  
**Evidence:** JUnit XML: `TS-H10.2` passes

### TS-008.3: Three Round-Trip Cycles
**Steps:** 3 cycles of: set params → get state → reset → set state → verify  
**Expected:** All 3 cycles restore correctly  
**Evidence:** JUnit XML: `TS-H10.3` passes

### TS-008.4: Default State Round-Trip
**Steps:** Set defaults → get state → set state → verify unchanged  
**Evidence:** JUnit XML: `TS-H10.4` passes

### TS-008.5: Component State (Processor Side)
**Steps:** `get_component_state()` → `set_component_state()`  
**Expected:** Non-empty component state round-trips  
**Evidence:** JUnit XML: `TS-H10.5` passes

---

## TS-009: Headless Test Suite — MIDI Events (TS-H11)

### TS-009.1: Note On Event
**Steps:** `process()` with `MidiEvent::note_on(0, 60, 100, 0)`  
**Expected:** Success  
**Evidence:** JUnit XML: `TS-H11.1` passes

### TS-009.2: Note Off Event
**Steps:** `process()` with `MidiEvent::note_off(0, 60, 0, 32)`  
**Evidence:** JUnit XML: `TS-H11.2` passes

### TS-009.3: CC Event (Mod Wheel CC1)
**Steps:** `process()` with `MidiEvent::cc(0, 1, 0.5, 0)`  
**Evidence:** JUnit XML: `TS-H11.3` passes

### TS-009.4: CC Event (Volume CC7)
**Steps:** `process()` with `MidiEvent::cc(0, 7, 0.8, 0)`  
**Evidence:** JUnit XML: `TS-H11.4` passes

### TS-009.5: Pitch Bend Event
**Steps:** `process()` with `MidiEvent::pitch_bend(0, 0.5, 0)`  
**Evidence:** JUnit XML: `TS-H11.5` passes

### TS-009.6: Multiple Events in One Block
**Steps:** `process()` with 5 events at offsets [0, 16, 32, 48, 63]  
**Evidence:** JUnit XML: `TS-H11.6` passes

### TS-009.7: Empty Event List
**Steps:** `process()` with empty event vec  
**Evidence:** JUnit XML: `TS-H11.7` passes

---

## TS-010: Headless Test Suite — Editor/View (TS-H12)

### TS-010.1: Create View — Editor
**Steps:** `create_view("editor")`  
**Expected:** Valid view handle returned  
**Evidence:** JUnit XML: `TS-H12.1` passes

### TS-010.2: View Attached/Removed
**Steps:** `attached(null, Headless)` → `removed()`  
**Expected:** Both succeed  
**Evidence:** JUnit XML: `TS-H12.2` passes

### TS-010.3: View onSize
**Steps:** `set_size(1200, 800)`  
**Expected:** Success  
**Evidence:** JUnit XML: `TS-H12.3` passes

### TS-010.4: View GetSize
**Steps:** `get_size()` after resize  
**Expected:** Returns (1200, 800) or similar  
**Evidence:** JUnit XML: `TS-H12.4` passes

### TS-010.5: View Destroy
**Steps:** `destroy()`  
**Expected:** Success, resources released  
**Evidence:** JUnit XML: `TS-H12.5` passes

### TS-010.6: Invalid View Type Rejected
**Steps:** `create_view("invalid_type_name")`  
**Expected:** Error returned  
**Evidence:** JUnit XML: `TS-H12.6` passes

---

## TS-011: Headless Test Suite — Process Isolation (TS-H13)

### TS-011.1: Plugin Crash (abort) — Test Runner Survives
**Precondition:** Plugin built with `crash-injection` feature (aborts on 3rd `process()`)  
**Steps:** Fresh plugin instance → setup → process 2× OK → 3rd process triggers abort → host detects child death  
**Expected:** Test runner catches error, survives, logs crash details  
**Evidence:** JUnit XML: `TS-H13.1` passes with "Child process crashed as expected"

### TS-011.2: Plugin Panic — Test Runner Survives
**Precondition:** Plugin built with `crash-injection` feature (panics when Element Selector = 0 + param set)  
**Steps:** Fresh instance → setup → set Element Selector to panic trigger (-1/93) → set Mass → host detects panic  
**Expected:** Test runner catches error, survives  
**Evidence:** JUnit XML: `TS-H13.2` passes

### TS-011.3: Plugin Hang — Host Kills Child Process
**Precondition:** Plugin built with `crash-injection` feature (hangs when Element Selector = 95)  
**Steps:** Fresh instance → setup → process once OK → set Element Selector to hang trigger (94/93) → process() → host timeout kills child  
**Expected:** Test times out at 30s, host kills child, test runner survives  
**Evidence:** JUnit XML: `TS-H13.3` passes

---

## TS-012: Performance Benchmark

### TS-012.1: Process Callback CPU Usage
**Steps:** Run `process()` in loop for 10,000 blocks at 48kHz/512 samples; measure wall time  
**Expected:** CPU% < 1% (i.e., 10,000 × 512 / 48000 = 106.6 sec audio processed in < 1.066 sec wall time)  
**Evidence:** Benchmark output printed to console; record ms/block

### TS-012.2: Allocation Profile
**Steps:** Run under `heaptrack` or `dhat` for 1000 process blocks  
**Expected:** Zero allocations in `process()` function  
**Evidence:** Heaptrack/dhat report showing 0 bytes allocated in process path

---

## TS-013: DAW Integration Tests (Manual — Minimum 2 DAWs)

### TS-013.1: Reaper (Windows/Linux)
**Steps:** 
1. Copy `.vst3` to Reaper VST3 path
2. Re-scan plugins
3. Insert "Periodic Instruments" on track
4. Verify: loads, shows 5 parameters, automation lanes work
5. Open editor → verify window opens at ~1200×800, resizable
6. Close/reopen editor 5×
7. Save project with non-default params → reload → verify params restored
8. Toggle bypass 10× rapidly
**Evidence:** Screenshots + screen recording

### TS-013.2: Bitwig Studio (Windows/Linux)
**Steps:** Same as TS-013.1 in Bitwig
**Evidence:** Screenshots

### TS-013.3: Ableton Live (Windows) or Cubase (if available)
**Steps:** Same as TS-013.1
**Evidence:** Screenshots

### TS-013.4: MIDI Learn Verification
**Steps:** In any DAW: right-click parameter → "Learn MIDI CC" → move hardware/virtual MIDI controller  
**Expected:** Parameter maps and responds  
**Evidence:** Screen recording

---

## TS-014: Cross-Platform Build Verification

### TS-014.1: Windows MSVC Build
**Steps:** `cargo build --release` on Windows (MSVC toolchain)  
**Expected:** Success; `.vst3` bundle created  
**Evidence:** Build log

### TS-014.2: Linux GNU Build
**Steps:** `cargo build --release` on Linux (GNU toolchain) — CI  
**Expected:** Success; `.vst3` bundle created  
**Evidence:** CI log

### TS-014.3: macOS Build (if runner available)
**Steps:** `cargo build --release` on macOS  
**Expected:** Success; `.vst3` bundle created  
**Evidence:** Build log

---

## TS-015: Code Quality Gates

### TS-015.1: Clippy Clean
**Steps:** `cargo clippy --all-targets --all-features -- -D warnings`  
**Expected:** Zero warnings/errors  
**Evidence:** Clippy output

### TS-015.2: Format Check
**Steps:** `cargo fmt --check`  
**Expected:** No diffs  
**Evidence:** fmt output

### TS-015.3: No Unsafe Outside FFI
**Steps:** `grep -r unsafe src/`  
**Expected:** Only FFI-related `unsafe` (e.g., in nice-plug/vst3-sys bindings)  
**Evidence:** grep output

---

## Test Execution Checklist

| Scenario | Automated (Headless) | Manual (DAW) | Evidence |
|----------|---------------------|--------------|----------|
| TS-001 Discovery | ✅ | — | JUnit XML |
| TS-002 Block Sizes | ✅ | — | JUnit XML |
| TS-003 Sample Rates | ✅ | — | JUnit XML |
| TS-004 Output Validation | ✅ | — | JUnit XML |
| TS-005 Param Enum | ✅ | — | JUnit XML |
| TS-006 Param Get/Set | ✅ | — | JUnit XML |
| TS-007 Automation | ✅ | — | JUnit XML |
| TS-008 State Save/Restore | ✅ | — | JUnit XML |
| TS-009 MIDI Events | ✅ | — | JUnit XML |
| TS-010 Editor/View | ✅ | — | JUnit XML |
| TS-011 Process Isolation | ✅ | — | JUnit XML |
| TS-012 Performance | ✅ | — | Benchmark log |
| TS-013 DAW Integration | — | ✅ (min 2) | Screenshots + recording |
| TS-014 Cross-Platform Build | ✅ (CI) | — | CI logs |
| TS-015 Code Quality | ✅ | — | Tool outputs |

---

## Pass/Fail Criteria

**Task passes QA** if:
- All headless test scenarios (TS-001 through TS-012) pass → JUnit XML all green
- Build passes on Windows MSVC and Linux GNU (CI)
- Clippy clean, fmt clean
- Performance: process callback < 1% CPU at 48k/512
- Plugin loads in ≥2 DAWs (Reaper + Bitwig minimum)
- Parameters visible, automatable, MIDI learn works in DAW
- Editor opens/resizes/closes without crash in DAW
- Project save/load restores parameter values
- No memory leaks in 20× load/unload cycles (valgrind/Dr. Memory)

**Task fails QA** if:
- Any headless test fails (crash, assertion, timeout)
- Build fails on either platform
- Clippy/fmt violations
- Process callback > 1% CPU
- Plugin doesn't load in any DAW
- Editor crashes in DAW
- Parameters missing/incorrect in DAW
- Memory leaks detected

---

## Notes for QA Engineer

- Run **headless tests first** — they catch crashes, correctness issues, and process isolation before DAW testing
- Use **fresh DAW projects** for each integration test to avoid cached state
- Test with **actual MIDI input** (virtual or hardware) not just piano roll
- Record **screen capture** for TS-013 as evidence
- Run **memory profiler** for load/unload cycles (valgrind on Linux, Dr. Memory on Windows)
- Document **exact DAW versions** tested (e.g., "Reaper 7.12", "Bitwig 5.2")
- Report **any warnings** in host console even if not failures
- The `crash-injection` feature must be enabled for TS-011 tests: `cargo test --features "headless,crash-injection"`