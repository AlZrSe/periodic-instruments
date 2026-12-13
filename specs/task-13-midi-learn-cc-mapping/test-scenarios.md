# Test Scenarios — Task 013: MIDI Learn and CC Mapping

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

## TS-001: Headless Test Suite — Learn Mode Activation and Capture (TS-H16)

### TS-001.1: Learn Mode Activation Per Parameter
**Precondition:** Plugin instantiated, `setup_processing(44100, 256)`, `set_active(true)`  
**Steps:**
1. Activate learn mode for parameter 0 (Master Gain)
2. Verify learn mode active for param 0
3. Verify learn mode inactive for params 1–5
**Expected:** Only param 0 has `learn_active = true`  
**Evidence:** JUnit XML: `TS-H16.1: Learn Mode Activation` passes

### TS-001.2: Mutual Exclusion — Only One Learn Active
**Steps:**
1. Activate learn mode for parameter 0
2. Activate learn mode for parameter 2 (Mass)
3. Verify learn mode active for param 2, inactive for param 0
**Expected:** Activating learn on param 2 deactivates param 0  
**Evidence:** JUnit XML: `TS-H16.2: Mutual Exclusion` passes

### TS-001.3: Learn Capture — Next Valid CC Creates Binding
**Steps:**
1. Activate learn mode for parameter 3 (Reactivity)
2. Send MIDI CC event: channel 0, controller 74, value 64
3. Call `process()` to handle MIDI event
4. Verify learn mode inactive for param 3
5. Verify binding exists: ch=0, cc=74 → param_index=3
**Expected:** Binding captured, learn mode auto-exits  
**Evidence:** JUnit XML: `TS-H16.3: Learn Capture` passes

### TS-001.4: Learn Auto-Exit After Capture
**Steps:**
1. Activate learn for param 1 (Element Selector)
2. Send CC (ch=1, cc=1, val=100), call `process()`
3. Verify `learn_active[1] == false`
**Expected:** Learn mode automatically disabled after successful capture  
**Evidence:** JUnit XML: `TS-H16.4: Learn Auto-Exit` passes

### TS-001.5: Learn Cancellation
**Steps:**
1. Activate learn for param 4 (State)
2. Deactivate learn for param 4 (simulate click again / Escape)
3. Send CC (ch=0, cc=10, val=50), call `process()`
4. Verify no binding created for param 4
**Expected:** Cancelled learn mode does not capture subsequent CC  
**Evidence:** JUnit XML: `TS-H16.5: Learn Cancellation` passes

---

## TS-002: Headless Test Suite — Binding Storage and Management (TS-H17)

### TS-002.1: Many-to-One — Multiple CCs to Same Parameter
**Steps:**
1. Create binding: ch=0, cc=1 → param 0 (Master Gain)
2. Create binding: ch=0, cc=74 → param 0 (Master Gain)
3. Verify both bindings exist and map to param 0
**Expected:** Two distinct CCs bound to same parameter  
**Evidence:** JUnit XML: `TS-H17.1: Many-to-One Binding` passes

### TS-002.2: One-to-One — CC Rebinding Overwrites
**Steps:**
1. Create binding: ch=0, cc=10 → param 2 (Mass)
2. Create binding: ch=0, cc=10 → param 3 (Reactivity)
3. Verify only second binding exists (cc=10 → param 3)
4. Verify first binding (cc=10 → param 2) removed
**Expected:** Re-binding same CC overwrites previous mapping  
**Evidence:** JUnit XML: `TS-H17.2: One-to-One Overwrite` passes

### TS-002.3: Clear Specific Binding
**Steps:**
1. Create bindings: (ch=0, cc=1→param0), (ch=0, cc=74→param0), (ch=1, cc=11→param2)
2. Call `clear_binding(param_index=0)` — clears all bindings TO param 0
3. Verify bindings for param 0 removed, param 2 binding remains
**Expected:** `clear_binding(param)` removes all CCs mapping to that param  
**Evidence:** JUnit XML: `TS-H17.3: Clear Binding by Param` passes

### TS-002.4: Clear All Bindings
**Steps:**
1. Create 5 bindings across different parameters
2. Call `clear_all_bindings()`
3. Verify binding storage empty
**Expected:** All bindings removed  
**Evidence:** JUnit XML: `TS-H17.4: Clear All Bindings` passes

### TS-002.5: Binding Lookup by Channel + Controller
**Steps:**
1. Create binding: ch=2, cc=91 → param 5 (Radiance)
2. Lookup binding for (ch=2, cc=91) → returns Some(5)
3. Lookup binding for (ch=2, cc=92) → returns None
3. Lookup binding for (ch=3, cc=91) → returns None (channel-specific)
**Expected:** O(1) lookup by (channel, controller) key  
**Evidence:** JUnit XML: `TS-H17.5: Binding Lookup` passes

---

## TS-003: Headless Test Suite — CC Value Scaling and Smoothing (TS-H18)

### TS-003.1: Master Gain CC Scaling (0–127 → 0.0–2.0 Linear)
**Precondition:** Binding: ch=0, cc=7 → param 0 (Master Gain)  
**Steps:**
1. Send CC (ch=0, cc=7, val=0), `process()`, read smoothed gain
2. Send CC (ch=0, cc=7, val=64), `process()`, read smoothed gain
3. Send CC (ch=0, cc=7, val=127), `process()`, read smoothed gain
**Expected:** 
- CC 0 → gain ≈ 0.0
- CC 64 → gain ≈ 1.0
- CC 127 → gain ≈ 2.0
**Evidence:** JUnit XML: `TS-H18.1: Master Gain CC Scaling` passes

### TS-003.2: Element Selector CC Scaling (0–127 → 1–94 Discrete)
**Precondition:** Binding: ch=0, cc=74 → param 1 (Element Selector)  
**Steps:**
1. Send CC val=0 → element = 1 (H)
2. Send CC val=63 → element ≈ 47 (Ag)
3. Send CC val=127 → element = 94 (Pu)
4. Verify quantization: CC values map to nearest integer element
**Expected:** CC range quantized to 94 discrete elements  
**Evidence:** JUnit XML: `TS-H18.2: Element Selector CC Scaling` passes

### TS-003.3: Macro Knobs CC Scaling (0–127 → 0.0–1.0)
**Precondition:** Bindings: cc=16→Mass, cc=17→Reactivity, cc=18→State, cc=19→Radiance  
**Steps:**
1. Send CC val=0 for all → all macros ≈ 0.0
2. Send CC val=100 for all → all macros ≈ 0.787
3. Send CC val=127 for all → all macros ≈ 1.0
**Expected:** Linear mapping 0–127 → 0.0–1.0 for all 4 macros  
**Evidence:** JUnit XML: `TS-H18.3: Macro CC Scaling` passes

### TS-003.4: CC Smoothing Convergence (Step Response)
**Precondition:** Binding: cc=1→Master Gain, TC=10ms, 44.1kHz/256 block  
**Steps:**
1. Set CC val=0, process 10 blocks (settle)
2. Set CC val=127 (step to max), process 200 blocks
3. Record smoothed gain per block
4. Verify: at ~9 blocks (5×TC), smoothed gain > 1.98 (99% of 2.0)
**Expected:** Same convergence as parameter automation (Task 003 TS-004)  
**Evidence:** JUnit XML: `TS-H18.4: CC Smoothing Convergence` passes

### TS-003.5: CC Ramp Tracking
**Steps:**
1. Ramp CC val 0→127 linearly over 100 blocks
2. Record smoothed parameter value each block
3. Verify tracking lag ≤ 1 block at default TC
**Expected:** Smooth tracking without instability  
**Evidence:** JUnit XML: `TS-H18.5: CC Ramp Tracking` passes

---

## TS-004: Headless Test Suite — MIDI Channel and Controller Validation (TS-H19)

### TS-004.1: Invalid Channel Rejected
**Steps:**
1. Send CC event with channel=16 (invalid)
2. Call `process()`
3. Verify no binding created, no parameter change
**Expected:** Channel > 15 ignored silently  
**Evidence:** JUnit XML: `TS-H19.1: Invalid Channel Rejected` passes

### TS-004.2: Invalid Controller Rejected
**Steps:**
1. Send CC event with controller=128 (invalid)
2. Call `process()`
3. Verify no binding created, no parameter change
**Expected:** Controller > 127 ignored silently  
**Evidence:** JUnit XML: `TS-H19.2: Invalid Controller Rejected` passes

### TS-004.3: Learn Captures Channel of Incoming Message
**Steps:**
1. Activate learn for param 0
2. Send CC (ch=5, cc=20, val=64)
3. Call `process()`
4. Verify binding: ch=5, cc=20 → param 0
**Expected:** Binding stores channel from captured message  
**Evidence:** JUnit XML: `TS-H19.3: Learn Captures Channel` passes

### TS-004.4: Channel-Specific Binding Only Responds to That Channel
**Precondition:** Binding: ch=3, cc=50 → param 2  
**Steps:**
1. Send CC (ch=3, cc=50, val=100) → param 2 changes
2. Send CC (ch=4, cc=50, val=100) → param 2 unchanged
3. Send CC (ch=3, cc=51, val=100) → param 2 unchanged
**Expected:** Binding matches both channel AND controller  
**Evidence:** JUnit XML: `TS-H19.4: Channel-Specific Match` passes

### TS-004.5: Omni Binding (Optional) — Responds to All Channels
**Precondition:** Binding created with omni flag (if implemented)  
**Steps:**
1. Create omni binding: cc=11 → param 3 (any channel)
2. Send CC (ch=0, cc=11, val=64) → param 3 changes
3. Send CC (ch=15, cc=11, val=64) → param 3 changes
**Expected:** Omni binding matches controller on any channel  
**Evidence:** JUnit XML: `TS-H19.5: Omni Binding` passes (if implemented)

---

## TS-005: Headless Test Suite — State Save/Restore with MIDI Learn (TS-H20)

### TS-005.1: VST3 Component State Includes MIDI Learn Bindings
**Steps:**
1. Create 3 bindings: (ch=0,cc=1→p0), (ch=1,cc=74→p2), (ch=0,cc=11→p3)
2. Call `get_component_state()`
3. Verify returned bytes non-empty
4. Deserialize and verify bindings present in patch
**Expected:** State chunk contains all bindings  
**Evidence:** JUnit XML: `TS-H20.1: State Includes Bindings` passes

### TS-005.2: VST3 Component State Restores MIDI Learn Bindings
**Steps:**
1. Create bindings, get state bytes
2. Reset plugin (clear bindings)
3. Call `set_component_state(bytes)`
4. Verify all 3 bindings restored with correct channel/CC/param
**Expected:** Bindings fully restored  
**Evidence:** JUnit XML: `TS-H20.2: State Restore Bindings` passes

### TS-005.3: JSON Preset Round-Trip Preserves Bindings
**Steps:**
1. Create patch with bindings, serialize to JSON
2. Deserialize from JSON
3. Verify bindings match original
**Expected:** JSON serialization preserves MIDI learn data  
**Evidence:** JUnit XML: `TS-H20.3: JSON Round-Trip Bindings` passes

### TS-005.4: Factory Presets Load Without Bindings (Backward Compat)
**Steps:**
1. Load factory preset JSON (no midi_learn_bindings field)
2. Call `set_component_state()` with factory preset bytes
3. Verify plugin loads successfully, bindings empty
**Expected:** Graceful handling of missing MIDI learn data  
**Evidence:** JUnit XML: `TS-H20.4: Backward Compat Factory Presets` passes

### TS-005.5: Three Round-Trip Cycles with Bindings
**Steps:** 3 cycles of: create bindings → get state → reset → set state → verify  
**Expected:** All 3 cycles restore bindings correctly  
**Evidence:** JUnit XML: `TS-H20.5: Three Round Trips With Bindings` passes

---

## TS-006: Headless Test Suite — Regression (Existing Tests)

### TS-006.1: All Task 003/004/011 Headless Tests Still Pass
**Steps:** Run full headless test suite (TS-H03 through TS-H15)  
**Expected:** All tests pass (JUnit XML all green)  
**Evidence:** JUnit XML summary: 0 failures, 0 errors

---

## TS-007: Performance Benchmark

### TS-007.1: Process Callback CPU Usage (with CC Handling)
**Steps:** Run `process()` in loop for 10,000 blocks at 48kHz/512 samples with active CC bindings; measure wall time  
**Expected:** CPU% < 1% (i.e., 10,000 × 512 / 48000 = 106.6 sec audio processed in < 1.066 sec wall time)  
**Evidence:** Benchmark output printed to console; record ms/block

### TS-007.2: MIDI CC Processing Cost Per Block
**Steps:** Profile `process()` with 128 active CC bindings at 48kHz/512 using `heaptrack` or `perf`  
**Expected:** CC lookup + atomic store < 0.01% CPU per block  
**Evidence:** Profiler report showing cycles for CC handling vs total

### TS-007.3: Allocation Profile (Zero Allocations in Process)
**Steps:** Run under `heaptrack` or `dhat` for 1000 process blocks with CC activity  
**Expected:** Zero allocations in `process()` function  
**Evidence:** Heaptrack/dhat report showing 0 bytes allocated in process path

---

## TS-008: DAW Integration Tests (Manual — Minimum 2 DAWs)

### TS-008.1: Reaper (Windows/Linux) — MIDI Learn Flow
**Steps:**
1. Copy `.vst3` to Reaper VST3 path, re-scan
2. Insert "Periodic Instruments" on track
3. Open plugin UI
4. Click "Learn" on Master Gain knob
5. Move hardware/virtual MIDI controller (CC 1 Mod Wheel)
6. Verify: binding created, knob responds to CC 1
7. Repeat for all 6 parameters with different CCs
8. Save Reaper project
9. Reload project
10. Verify: all 6 bindings restored, knobs respond to CCs
**Evidence:** Screenshots + screen recording of learn flow + project reload

### TS-008.2: Bitwig Studio (Windows/Linux) — Same Tests
**Steps:** Same as TS-008.1 in Bitwig  
**Evidence:** Screenshots

### TS-008.3: CC Control Smoothness (Audio Render)
**Steps:**
1. In DAW, automate CC 1 (bound to Master Gain) 0→127→0 over 10 seconds
2. Render audio to file
3. Analyze: no clicks, zipper noise, or spectral artifacts at automation edges
4. Repeat for macro knob bound to CC 74
**Evidence:** Rendered audio files + spectrogram screenshots

### TS-008.4: Clear/Unlearn from UI in DAW
**Steps:**
1. Create binding via Learn
2. Click "Clear" button for that parameter in UI
3. Verify binding removed, knob no longer responds to CC
4. Click "Clear All" → all bindings removed
**Evidence:** Screen recording

### TS-008.5: User Preset Save/Load with Bindings
**Steps:**
1. Create bindings via Learn
2. Save as user preset from plugin UI
3. Load user preset in new plugin instance
4. Verify bindings restored
**Evidence:** Screen recording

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

## Test Execution Checklist

| Scenario | Automated (Headless) | Manual (DAW) | Evidence |
|----------|---------------------|--------------|----------|
| TS-001 Learn Mode | ✅ | — | JUnit XML |
| TS-002 Binding Storage | ✅ | — | JUnit XML |
| TS-003 CC Scaling/Smoothing | ✅ | — | JUnit XML |
| TS-004 Channel/CC Validation | ✅ | — | JUnit XML |
| TS-005 State Save/Restore | ✅ | — | JUnit XML |
| TS-006 Regression | ✅ | — | JUnit XML |
| TS-007 Performance | ✅ | — | Benchmark log |
| TS-008 DAW Integration | — | ✅ (min 2) | Screenshots + recording |
| TS-009 Cross-Platform Build | ✅ (CI) | — | CI logs |
| TS-010 Code Quality | ✅ | — | Tool outputs |

---

## Pass/Fail Criteria

**Task passes QA** if:
- All headless test scenarios (TS-001 through TS-007) pass → JUnit XML all green
- Build passes on Windows MSVC and Linux GNU (CI)
- Clippy clean, fmt clean
- Performance: process callback < 1% CPU at 48k/512 (with CC handling)
- Plugin loads in ≥2 DAWs (Reaper + Bitwig minimum)
- Learn mode works: click Learn → move controller → binding created
- CC control smooth (no zipper noise — verified by audio render)
- Project save/load restores all MIDI learn bindings
- Preset save/load (JSON + VST3) includes bindings
- Clear/Unlearn/Clear All work from UI
- No memory leaks in 20× load/unload cycles (valgrind/Dr. Memory)

**Task fails QA** if:
- Any headless test fails (crash, assertion, timeout)
- Build fails on either platform
- Clippy/fmt violations
- Process callback > 1% CPU
- Plugin doesn't load in any DAW
- Learn mode doesn't capture CC or creates wrong binding
- CC control produces zipper noise/clicks
- Project save/load loses MIDI learn bindings
- Memory leaks detected

---

## Notes for QA Engineer

- Run **headless tests first** — they catch crashes, correctness issues, and process isolation before DAW testing
- For **TS-003 (CC Smoothing)**: verify the time constant matches parameter automation (Task 003). Default 10 ms.
- For **TS-004 (Channel/CC Validation)**: test edge cases — channel 15, controller 127, reserved CCs (121–127)
- For **TS-005 (State Serialization)**: verify `Patch` version bump if struct changed; test migration
- For **TS-008 (DAW)**: test with **actual MIDI input** (virtual or hardware) not just piano roll
- Record **screen capture** for TS-008 as evidence — especially learn flow and binding persistence
- Run **memory profiler** for load/unload cycles (valgrind on Linux, Dr. Memory on Windows)
- Document **exact DAW versions** tested (e.g., "Reaper 7.12", "Bitwig 5.2")
- The `crash-injection` feature must be enabled for isolation tests: `cargo test --features "headless,crash-injection"`
- **Smoothing verification**: render CC automation sweep in DAW, analyze output with spectrogram — no spectral artifacts
- **Binding conflict test**: bind CC 1 to Master Gain, then bind CC 1 to Mass — verify first binding overwritten