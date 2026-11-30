# Test Scenarios — Task 003: Parameter System and DAW Automation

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

## TS-001: Headless Test Suite — Parameter Enumeration (6 Parameters) (TS-H07 Extended)

### TS-001.1: Parameter Count = 6
**Precondition:** Plugin instantiated  
**Steps:** Query parameter info list  
**Expected:** 6 parameters returned  
**Evidence:** JUnit XML: `TS-H07.1: Parameter Count` passes with "Parameter count: 6 (expected 6)"

### TS-001.2: Master Gain Parameter Info (Index 0)
**Steps:** Request parameter info at index 0  
**Expected:**
- Name: "Master Gain"
- Short: "Gain"
- Min: 0.0
- Max: 2.0
- Default: 1.0
- Steps: none (continuous)
- Discrete: false
- Flags: AUTOMATABLE | CAN_RAMP
**Evidence:** JUnit XML: `TS-H07.2: Master Gain Parameter Info` passes

### TS-001.3: Element Selector Parameter Info (Index 1) — Enum Labels
**Steps:** Request parameter info at index 1  
**Expected:**
- Name: "Element Selector"
- Short: "El"
- Min: 1.0
- Max: 94.0
- Default: 1.0
- Steps: 94
- Discrete: true
- Labels: ["1 H", "2 He", "3 Li", ..., "94 Pu"] (94 entries)
- Flags: AUTOMATABLE | CAN_RAMP
**Evidence:** JUnit XML: `TS-H07.3: Element Selector Parameter Info` passes with label array verification

### TS-001.4–7: Macro Parameter Info (Indices 2–5)
**Steps:** For each parameter index 2–5, verify:
| Index | Name | Short | Min | Max | Default | Steps | Discrete |
|-------|------|-------|-----|-----|---------|-------|----------|
| 2 | Mass | Mass | 0.0 | 1.0 | 0.5 | none | false |
| 3 | Reactivity | Reac | 0.0 | 1.0 | 0.5 | none | false |
| 4 | State | State | 0.0 | 1.0 | 0.5 | none | false |
| 5 | Radiance | Rad | 0.0 | 1.0 | 0.5 | none | false |
**Expected:** All fields match specification; Flags: AUTOMATABLE | CAN_RAMP  
**Evidence:** JUnit XML: `TS-H07.4` through `TS-H07.7` pass

### TS-001.8: Invalid Parameter Index Rejected
**Steps:** Request parameter info at index 6 (out of bounds)  
**Expected:** Error returned  
**Evidence:** JUnit XML: `TS-H07.8: Invalid Parameter Index` passes

---

## TS-002: Headless Test Suite — Parameter Get/Set and Clamping (TS-H08 Extended)

### TS-002.1: Default Values (All 6 Parameters)
**Steps:** Query all parameter values immediately after instantiation  
**Expected:** Normalized values: `[1.0, 1/93, 0.5, 0.5, 0.5, 0.5]` (Master Gain=1.0, Element=1, Macros=0.5)  
**Evidence:** JUnit XML: `TS-H08.1: Default Values` passes

### TS-002.2: Master Gain Set/Readback
**Steps:** Set param 0 (Master Gain) to 0.75, read back, verify |readback - 0.75| < 0.001  
**Evidence:** JUnit XML: `TS-H08.2: Master Gain Set/Readback` passes

### TS-002.3: Element Selector Set to Gold (79)
**Steps:** Set param 1 to normalized value for element 79 (78/93), read back, verify element = 79  
**Evidence:** JUnit XML: `TS-H08.3: Set Element to 79 (Gold)` passes

### TS-002.4–7: Macro Knob Set/Readback (Indices 2–5)
**Steps:** For each macro: set to test value, read back, verify |readback - set| < 0.001
- Mass (idx 2) → 0.75
- Reactivity (idx 3) → 0.25
- State (idx 4) → 1.0
- Radiance (idx 5) → 0.0
**Evidence:** JUnit XML: `TS-H08.4` through `TS-H08.7` pass

### TS-002.8: Master Gain Out-of-Range Clamping
**Steps:** 
1. Set Master Gain to 2.5 → verify clamped to 2.0
2. Set Master Gain to -0.5 → verify clamped to 0.0
3. Set Master Gain to NaN → verify clamped to 1.0
4. Set Master Gain to Inf → verify clamped to 1.0
**Evidence:** JUnit XML: `TS-H08.8: Master Gain Clamping` passes

### TS-002.9: Macro Knob Out-of-Range Clamping
**Steps:** For each macro (indices 2–5):
1. Set to 1.5 → verify clamped to 1.0
2. Set to -0.5 → verify clamped to 0.0
3. Set to NaN → verify clamped to 0.5
4. Set to Inf → verify clamped to 0.5
**Evidence:** JUnit XML: `TS-H08.9` through `TS-H08.12` pass

### TS-002.10: Element Selector Out-of-Range Clamping
**Steps:**
1. Set Element Selector to normalized 1.0 (94) → verify element = 94
2. Set to normalized 1.01 (95) → verify clamped to 94
3. Set to normalized -0.01 (0) → verify clamped to 1
4. Set to NaN → verify clamped to 1
**Evidence:** JUnit XML: `TS-H08.13: Element Selector Clamping` passes

### TS-002.11: Element Selector Integer Steps Only
**Steps:** Set param 1 to normalized values for 1.5, 2.7, 93.9 → verify readback snaps to integers 2, 3, 94  
**Evidence:** JUnit XML: `TS-H08.14: Element Selector Integer Steps` passes

---

## TS-003: Headless Test Suite — Parameter Automation (TS-H09 Extended)

### TS-003.1: Ramp Master Gain 0→2→0 Over 100 Blocks
**Steps:**
1. `setup_processing(44100, 256)`, `set_active(true)`
2. For 100 blocks: ramp param 0 (Master Gain) 0→2 over 50 blocks, 2→0 over 50 blocks; `process()` each block
3. `set_active(false)`
**Expected:** No crashes, parameter changes applied per-block  
**Evidence:** JUnit XML: `TS-H09.1: Master Gain Ramp` passes

### TS-003.2: Simultaneous 5-Parameter Automation Over 200 Blocks
**Steps:**
1. `setup_processing(44100, 256)`, `set_active(true)`
2. For 200 blocks: animate all 5 continuous params (Master Gain + 4 macros) with different waveforms (sine, saw, square, triangle, reverse saw); `process()` each block
3. `set_active(false)`
**Expected:** No crashes, all parameters updated per-block  
**Evidence:** JUnit XML: `TS-H09.2: 5-Param Simultaneous Automation` passes

### TS-003.3: Element Selector Automation (Discrete Steps)
**Steps:**
1. `setup_processing(44100, 256)`, `set_active(true)`
2. For 94 blocks: set Element Selector to 1, 2, 3… 94 (one per block); `process()` each block
3. `set_active(false)`
**Expected:** No crashes, element changes applied per-block; `ElementChanged` events queued  
**Evidence:** JUnit XML: `TS-H09.3: Element Selector Automation` passes

---

## TS-004: Headless Test Suite — Smoothed Parameter Convergence (NEW TS-H14)

### TS-004.1: Smoothed Gain Convergence — Step Response
**Precondition:** Plugin instantiated, `setup_processing(44100, 256)`, `set_active(true)`  
**Steps:**
1. Set Master Gain target = 1.0 (default), process 10 blocks to settle
2. Set Master Gain target = 2.0 (step change)
3. For 200 blocks: call `process()`, record smoothed gain value each block
4. Verify: at block N ≈ 5 × time_constant_blocks, smoothed value > 1.99 (99% of target)
   - Default TC = 10 ms → at 44.1k/256: TC_blocks = 10ms × 44100 / 256 ≈ 1.72 blocks
   - 5 × TC ≈ 9 blocks
**Expected:** Convergence within expected blocks; no overshoot > 1%  
**Evidence:** JUnit XML: `TS-H14.1: Gain Step Response Convergence` passes with convergence block number

### TS-004.2: Smoothed Macro Convergence — All 4 Macros
**Steps:** Repeat TS-004.1 for Mass, Reactivity, State, Radiance (indices 2–5) with step 0.5→1.0  
**Expected:** All 4 macros converge within same block count  
**Evidence:** JUnit XML: `TS-H14.2: Macro Step Response Convergence` passes

### TS-004.3: Smoothed Parameter Ramp Tracking
**Steps:**
1. Ramp Master Gain 0→2 linearly over 100 blocks
2. Record smoothed value each block
3. Verify: smoothed value tracks ramp with expected lag (≤ 1 block at default TC)
4. No instability, oscillation, or NaN
**Expected:** Smooth tracking within 1-block lag  
**Evidence:** JUnit XML: `TS-H14.3: Ramp Tracking` passes

### TS-004.4: Sample Rate Change Updates Coefficients
**Steps:**
1. `setup_processing(44100, 256)`, verify convergence blocks ≈ 9 (as TS-004.1)
2. `setup_processing(96000, 256)`, verify convergence blocks ≈ 4 (TC_blocks halved)
3. `setup_processing(48000, 512)`, verify convergence blocks ≈ 9 (same time constant)
**Expected:** Coefficients correctly recomputed for each sample rate/block size combo  
**Evidence:** JUnit XML: `TS-H14.4: Sample Rate Coefficient Update` passes

### TS-004.5: Element Selector Not Smoothed (Discrete)
**Steps:** 
1. Set Element Selector to 1, process 10 blocks
2. Set Element Selector to 94 (step change)
3. Verify: next `process()` block reads element = 94 immediately (no smoothing lag)
**Evidence:** JUnit XML: `TS-H14.5: Element Selector No Smoothing` passes

---

## TS-005: Headless Test Suite — Parameter Change Queue (NEW TS-H15)

### TS-005.1: Queue Receives ParameterChanged Events
**Steps:**
1. Instantiate plugin, `setup_processing(44100, 256)`, `set_active(true)`
2. Set Master Gain to 0.8 (via host parameter setter)
3. Call `process()` once
4. Verify: queue contains `ParameterChanged { index: 0, value: 0.8 }`
**Evidence:** JUnit XML: `TS-H15.1: ParameterChanged Event Queued` passes

### TS-005.2: Queue Receives ElementChanged Event with Old/New
**Steps:**
1. Instantiate plugin, `setup_processing(44100, 256)`, `set_active(true)`
2. Set Element Selector to 6 (Carbon), call `process()`
3. Set Element Selector to 79 (Gold), call `process()`
4. Verify: queue contains `ElementChanged { old: 6, new: 79 }`
**Evidence:** JUnit XML: `TS-H15.2: ElementChanged Event Queued` passes

### TS-005.3: Queue Drained in Process() — No Event Accumulation
**Steps:**
1. `set_active(true)`
2. Rapidly set 50 parameter changes (Master Gain 0→2, macros random) without calling `process()`
3. Call `process()` once
4. Verify: all 50 events processed (queue empty after drain)
5. Call `process()` again — queue empty, no stale events
**Evidence:** JUnit XML: `TS-H15.3: Queue Drain in Process` passes

### TS-005.4: Queue Overflow Handling (Non-Blocking Send)
**Steps:**
1. Fill queue to capacity (32 events) by sending without calling `process()`
2. Send 10 more events — `try_send` should not block/panic
3. Call `process()` — verify first 32 events processed, excess dropped silently
**Evidence:** JUnit XML: `TS-H15.4: Queue Overflow Handling` passes

### TS-005.5: No Locks on Audio Thread
**Steps:** Run `process()` under thread sanitizer / helgrind or inspect code  
**Expected:** No mutex/rwlock acquisition in `process()` or queue drain  
**Evidence:** JUnit XML: `TS-H15.5: No Audio Thread Locks` passes (or code inspection evidence)

---

## TS-006: Headless Test Suite — State Save/Restore (TS-H10 Extended)

### TS-006.1: Get State Includes All 6 Parameters
**Steps:** Set Master Gain=1.5, Element=6, Mass=0.8, Reactivity=0.3, State=0.9, Radiance=0.1; `get_state()`  
**Expected:** Non-empty state chunk returned  
**Evidence:** JUnit XML: `TS-H10.1: State Includes All Params` passes

### TS-006.2: Set State Restores All 6 Parameters
**Steps:** Get state → reset params to defaults → `set_state()` → verify all 6 restored within tolerance  
**Expected:** Master Gain=1.5, Element=6, Mass=0.8, Reactivity=0.3, State=0.9, Radiance=0.1 restored  
**Evidence:** JUnit XML: `TS-H10.2: State Restore All Params` passes

### TS-006.3: Three Round-Trip Cycles
**Steps:** 3 cycles of: set params → get state → reset → set state → verify  
**Expected:** All 3 cycles restore correctly  
**Evidence:** JUnit XML: `TS-H10.3: Three Round Trips` passes

### TS-006.4: Default State Round-Trip
**Steps:** Set defaults → get state → set state → verify unchanged  
**Evidence:** JUnit XML: `TS-H10.4: Default State Round Trip` passes

### TS-006.5: Component State (Processor Side)
**Steps:** `get_component_state()` → `set_component_state()`  
**Expected:** Non-empty component state round-trips  
**Evidence:** JUnit XML: `TS-H10.5: Component State` passes

---

## TS-007: Headless Test Suite — Regression (Existing Tests)

### TS-007.1: All Task 002 Headless Tests Still Pass
**Steps:** Run full headless test suite (TS-H03 through TS-H13)  
**Expected:** All tests pass (JUnit XML all green)  
**Evidence:** JUnit XML summary: 0 failures, 0 errors

---

## TS-008: Performance Benchmark

### TS-008.1: Process Callback CPU Usage (with Smoothing)
**Steps:** Run `process()` in loop for 10,000 blocks at 48kHz/512 samples; measure wall time  
**Expected:** CPU% < 1% (i.e., 10,000 × 512 / 48000 = 106.6 sec audio processed in < 1.066 sec wall time)  
**Evidence:** Benchmark output printed to console; record ms/block

### TS-008.2: Smoothing Cost Per Voice Per Block
**Steps:** Profile `process()` with 64 voices (max polyphony) at 48kHz/512 using `heaptrack` or `perf`  
**Expected:** Smoothing arithmetic < 0.01% CPU per voice per block  
**Evidence:** Profiler report showing cycles/instructions for smoothing vs total

### TS-008.3: Allocation Profile
**Steps:** Run under `heaptrack` or `dhat` for 1000 process blocks  
**Expected:** Zero allocations in `process()` function  
**Evidence:** Heaptrack/dhat report showing 0 bytes allocated in process path

---

## TS-009: DAW Integration Tests (Manual — Minimum 2 DAWs)

### TS-009.1: Reaper (Windows/Linux) — Full Parameter Verification
**Steps:**
1. Copy `.vst3` to Reaper VST3 path
2. Re-scan plugins
3. Insert "Periodic Instruments" on track
4. Verify: loads, shows **6 parameters** in automation list
5. **Master Gain:** automate 0→2→0, render audio → verify smooth gain curve, no clicks
6. **Element Selector:** open automation lane → verify shows "1 H", "2 He"… "94 Pu" labels
7. **4 Macros:** automate each 0→1→0, verify smooth curves
8. Open editor → verify window opens at ~1200×800, resizable
9. Close/reopen editor 5×
10. Save project with non-default params → reload → verify all 6 params restored
11. Toggle bypass 10× rapidly
**Evidence:** Screenshots + screen recording of automation lanes + rendered audio analysis

### TS-009.2: Bitwig Studio (Windows/Linux) — Same Tests
**Steps:** Same as TS-009.1 in Bitwig  
**Evidence:** Screenshots

### TS-009.3: MIDI Learn Verification (Any DAW)
**Steps:** In any DAW: right-click each of 6 parameters → "Learn MIDI CC" → move hardware/virtual MIDI controller  
**Expected:** All 6 parameters map and respond to MIDI CC  
**Evidence:** Screen recording

### TS-009.4: Automation Recording/Playback
**Steps:**
1. Arm track for automation write
2. Play transport
3. Move all 6 parameter knobs in plugin UI
4. Stop, switch to automation read
5. Play back
**Expected:** Automation recorded and plays back for all 6 parameters  
**Evidence:** Automation lanes showing recorded curves

---

## TS-010: Cross-Platform Build Verification

### TS-010.1: Windows MSVC Build
**Steps:** `cargo build --release` on Windows (MSVC toolchain)  
**Expected:** Success; `.vst3` bundle created  
**Evidence:** Build log

### TS-010.2: Linux GNU Build
**Steps:** `cargo build --release` on Linux (GNU toolchain) — CI  
**Expected:** Success; `.vst3` bundle created  
**Evidence:** CI log

### TS-010.3: macOS Build (if runner available)
**Steps:** `cargo build --release` on macOS  
**Expected:** Success; `.vst3` bundle created  
**Evidence:** Build log

---

## TS-011: Code Quality Gates

### TS-011.1: Clippy Clean
**Steps:** `cargo clippy --all-targets --all-features -- -D warnings`  
**Expected:** Zero warnings/errors  
**Evidence:** Clippy output

### TS-011.2: Format Check
**Steps:** `cargo fmt --check`  
**Expected:** No diffs  
**Evidence:** fmt output

### TS-011.3: No Unsafe Outside FFI
**Steps:** `grep -r unsafe src/`  
**Expected:** Only FFI-related `unsafe` (e.g., in nice-plug/vst3-sys bindings)  
**Evidence:** grep output

---

## Test Execution Checklist

| Scenario | Automated (Headless) | Manual (DAW) | Evidence |
|----------|---------------------|--------------|----------|
| TS-001 Param Enum (6) | ✅ | — | JUnit XML |
| TS-002 Param Get/Set/Clamp | ✅ | — | JUnit XML |
| TS-003 Automation | ✅ | — | JUnit XML |
| TS-004 Smoothing Convergence | ✅ | — | JUnit XML |
| TS-005 Param Change Queue | ✅ | — | JUnit XML |
| TS-006 State Save/Restore | ✅ | — | JUnit XML |
| TS-007 Regression | ✅ | — | JUnit XML |
| TS-008 Performance | ✅ | — | Benchmark log |
| TS-009 DAW Integration | — | ✅ (min 2) | Screenshots + recording |
| TS-010 Cross-Platform Build | ✅ (CI) | — | CI logs |
| TS-011 Code Quality | ✅ | — | Tool outputs |

---

## Pass/Fail Criteria

**Task passes QA** if:
- All headless test scenarios (TS-001 through TS-008) pass → JUnit XML all green
- Build passes on Windows MSVC and Linux GNU (CI)
- Clippy clean, fmt clean
- Performance: process callback < 1% CPU at 48k/512 (with smoothing)
- Plugin loads in ≥2 DAWs (Reaper + Bitwig minimum)
- All 6 parameters visible, automatable, MIDI learn works
- Element Selector shows element names in DAW automation lane
- Master Gain automation smooth (no zipper noise — verified by audio render)
- Parameter change queue tested under load (concurrent automation)
- No memory leaks in 20× load/unload cycles (valgrind/Dr. Memory)

**Task fails QA** if:
- Any headless test fails (crash, assertion, timeout)
- Build fails on either platform
- Clippy/fmt violations
- Process callback > 1% CPU
- Plugin doesn't load in any DAW
- Parameters missing/incorrect in DAW (count, ranges, labels)
- Element Selector shows raw integers instead of element names
- Master Gain automation produces zipper noise/clicks
- Memory leaks detected

---

## Notes for QA Engineer

- Run **headless tests first** — they catch crashes, correctness issues, and process isolation before DAW testing
- For **TS-004 (Smoothing Convergence)**: verify the time constant is configurable and documented. Default 10 ms is a starting point; may need tuning per parameter type.
- For **TS-005 (Queue)**: the queue is for **engine notifications**, not for parameter values themselves (those use atomics). Verify `ElementChanged` events fire correctly — critical for element-switching DSP reconfiguration.
- For **TS-009 (DAW)**: test with **actual MIDI input** (virtual or hardware) not just piano roll
- Record **screen capture** for TS-009 as evidence — especially Element Selector labels and Master Gain automation smoothness
- Run **memory profiler** for load/unload cycles (valgrind on Linux, Dr. Memory on Windows)
- Document **exact DAW versions** tested (e.g., "Reaper 7.12", "Bitwig 5.2")
- The `crash-injection` feature must be enabled for isolation tests: `cargo test --features "headless,crash-injection"`
- **Smoothing verification**: render Master Gain automation 0→2→0 in DAW, analyze output with spectrogram — no spectral artifacts at automation edges