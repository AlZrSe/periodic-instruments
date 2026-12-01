# Test Scenarios — Task 005: Core DSP Voice Engine (Oscillator, ADSR, Filter)

Each scenario is a **specific, executable test case** for QA verification. Scenarios are grouped by acceptance criterion.

---

## TS-001: Oscillator Tests

### TS-001.1: Oscillator Frequency Accuracy
**Precondition:** Oscillator module compiled, test harness available  
**Steps:**
1. Create oscillator at 44.1 kHz sample rate
2. Set frequency to 440 Hz (A4)
3. Run for 1000 samples, measure zero crossings
4. Calculate actual frequency from zero crossing interval
**Expected:** Measured frequency within ±0.1% of 440 Hz
**Evidence:** Unit test output showing frequency error

### TS-001.2: Sine Wave Purity (THD)
**Precondition:** Oscillator with Sine waveform  
**Steps:**
1. Render 1 second of 440 Hz sine at 48 kHz
2. Compute FFT, measure fundamental vs harmonics
3. Calculate THD (Total Harmonic Distortion)
**Expected:** THD < 0.1% (-60 dB)
**Evidence:** FFT plot + THD value in test log

### TS-001.3: Saw Wave Band-Limiting (Anti-Aliasing)
**Precondition:** Oscillator with Saw waveform  
**Steps:**
1. Render 1 second of 1000 Hz saw at 48 kHz
2. Compute spectrogram / FFT
3. Measure aliasing components above Nyquist/2 (12 kHz)
**Expected:** Aliasing < -60 dB relative to fundamental
**Evidence:** Spectrogram screenshot + aliasing measurement

### TS-001.4: Square Wave Derived from Saw
**Precondition:** Oscillator with Square waveform  
**Steps:**
1. Render 1 second of 440 Hz square at 48 kHz
2. Verify 50% duty cycle (symmetry)
3. Check harmonic content: only odd harmonics, 1/n amplitude
**Expected:** Duty cycle 50% ± 0.5%; harmonic amplitudes match theory
**Evidence:** FFT plot + duty cycle measurement

### TS-001.5: MIDI Range Stability (Note 21 to 108)
**Precondition:** Oscillator at 48 kHz  
**Steps:**
1. For each MIDI note 21..108:
   - Set frequency from MIDI note
   - Render 100 ms
   - Measure frequency drift over time
2. Verify no phase accumulator overflow/underflow
**Expected:** All notes stable; frequency error < 0.5 cents; no glitches
**Evidence:** Test log with per-note frequency accuracy

### TS-001.6: Phase Accumulator Wraparound
**Precondition:** Oscillator at high frequency (note 108 ≈ 4186 Hz)  
**Steps:**
1. Run oscillator for 10 seconds (480k samples)
2. Verify phase wraps correctly (no discontinuities in output)
3. Check for branchless wraparound in assembly (optional)
**Expected:** Continuous output; no clicks/pops at wrap points
**Evidence:** Audio output analysis; code inspection of `wrapping_add`

### TS-001.7: Waveform Switching
**Precondition:** Oscillator running  
**Steps:**
1. Start with Sine at 440 Hz
2. Switch to Saw mid-render
3. Switch to Square
4. Verify no clicks at switch points (phase continuity)
**Expected:** Smooth transitions; phase not reset on waveform change
**Evidence:** Audio output at switch points

---

## TS-002: ADSR Envelope Tests

### TS-002.1: Attack Timing Accuracy
**Precondition:** ADSR with attack=0.1s, decay=0.1s, sustain=0.7, release=0.2s, 48 kHz  
**Steps:**
1. Call `note_on()`
2. Render samples until envelope reaches 0.99
3. Measure time in samples
**Expected:** Attack reaches 0.99 in ~4.6 × attack_time × sample_rate ± 2%
**Evidence:** Unit test log with sample count

### TS-002.2: Decay to Sustain Level
**Precondition:** ADSR with decay=0.05s, sustain=0.5  
**Steps:**
1. `note_on()`, render through attack
2. Continue rendering through decay
3. Measure level when decay stage ends
**Expected:** Level = sustain (0.5) ± 1%
**Evidence:** Unit test log with measured sustain level

### TS-002.3: Sustain Hold
**Precondition:** ADSR in Sustain stage  
**Steps:**
1. `note_on()`, render through attack+decay
2. Hold for 1000 samples
3. Verify level constant
**Expected:** Output constant at sustain level ± 0.001
**Evidence:** Unit test log

### TS-002.4: Release Completion and Idle State
**Precondition:** ADSR with release=0.1s  
**Steps:**
1. `note_on()`, render through attack+decay+sustain (100 ms)
2. `note_off()`, render until `is_idle()` returns true
3. Measure release time and final level
**Expected:** Release completes in ~4.6 × release_time; final level ≤ 0.001; `is_idle() == true`
**Evidence:** Unit test log with release duration and idle state

### TS-002.5: Retrigger During Attack
**Precondition:** ADSR with attack=0.5s  
**Steps:**
1. `note_on()`, render 10 ms (mid-attack)
2. `note_on()` again (retrigger)
3. Verify envelope restarts attack from current level
**Expected:** Envelope jumps to attack target (1.0) from current level; no glitch
**Evidence:** Unit test log showing envelope curve

### TS-002.6: Retrigger During Release
**Precondition:** ADSR with release=1.0s  
**Steps:**
1. `note_on()`, `note_off()`, render 50 ms into release
2. `note_on()` again (retrigger from release)
3. Verify envelope enters attack from current release level
**Expected:** Smooth transition to attack; no discontinuity
**Evidence:** Unit test log

### TS-002.7: Parameter Clamping (NaN/Inf/Out of Range)
**Precondition:** ADSR `set_times()` called with invalid values  
**Steps:**
1. Call `set_times(-0.1, 0.1, 0.5, 0.1, 48000.0)` (negative attack)
2. Call `set_times(0.1, 0.1, 1.5, 0.1, 48000.0)` (sustain > 1)
3. Call `set_times(f32::NAN, 0.1, 0.5, 0.1, 48000.0)`
4. Call `set_times(0.1, 0.1, 0.5, f32::INFINITY, 48000.0)`
**Expected:** All clamped to valid ranges silently (release: attack≥0.001, sustain∈[0,1], NaN/Inf→defaults)
**Evidence:** Unit test assertions on internal coefficients

### TS-002.8: Denormal Flushing
**Precondition:** ADSR in release tail (very small values)  
**Steps:**
1. Run release until level < 1e-20
2. Check output value
**Expected:** Output = 0.0 exactly (not denormal)
**Evidence:** Unit test: `assert_eq!(adsr.next_sample(), 0.0)`

### TS-002.9: Sample Rate Independence
**Precondition:** ADSR with fixed times (attack=0.1s)  
**Steps:**
1. Test at 44.1k, 48k, 88.2k, 96k, 192k
2. Measure attack duration in seconds at each rate
**Expected:** Attack duration = 0.1s ± 1% at all sample rates
**Evidence:** Unit test log per sample rate

---

## TS-003: SVF Filter Tests

### TS-003.1: Cutoff Frequency Accuracy
**Precondition:** Filter at 48 kHz, resonance=0.707 (Butterworth)  
**Steps:**
1. Set cutoff to 1000 Hz
2. Render impulse response (1 sample = 1.0, rest 0)
3. FFT to get frequency response
4. Measure -3 dB point
**Expected:** -3 dB at 1000 Hz ± 2%
**Evidence:** Frequency response plot + measurement

### TS-003.2: Rolloff Rate (12 dB/octave)
**Precondition:** Filter at 48 kHz, cutoff=1000 Hz, Q=0.707  
**Steps:**
1. Measure magnitude at 1000 Hz, 2000 Hz, 4000 Hz
2. Calculate dB/octave
**Expected:** -12 dB/octave ± 1 dB
**Evidence:** Measurements at octave intervals

### TS-003.3: Resonance Peak (Q Factor)
**Precondition:** Filter at 48 kHz, cutoff=1000 Hz  
**Steps:**
1. Set Q=2.0, measure peak gain at cutoff
2. Set Q=10.0, measure peak gain
3. Set Q=20.0, verify no runaway
**Expected:** Peak gain ≈ Q (6 dB for Q=2, 20 dB for Q=10); stable at Q=20
**Evidence:** Frequency response plots for each Q

### TS-003.4: Edge Cutoff Stability (20 Hz)
**Precondition:** Filter at 48 kHz, cutoff=20 Hz, Q=0.707  
**Steps:**
1. Render 1 second of white noise through filter
2. Check for instability (growing output, NaN)
3. Measure output RMS
**Expected:** Stable; output RMS < input RMS (lowpass working)
**Evidence:** RMS measurement; no NaN/Inf in output

### TS-003.5: Edge Cutoff Stability (20 kHz)
**Precondition:** Filter at 48 kHz, cutoff=20000 Hz, Q=0.707  
**Steps:**
1. Render 1 second of white noise
2. Check stability
3. Verify lowpass behavior (high freqs attenuated)
**Expected:** Stable; frequencies > 20 kHz attenuated
**Evidence:** RMS measurement; spectrogram

### TS-003.6: High Resonance at Nyquist
**Precondition:** Filter at 48 kHz, cutoff=20000 Hz, Q=20.0  
**Steps:**
1. Render impulse response
2. Check for self-oscillation or explosion
**Expected:** Controlled resonance; no runaway; output decays
**Evidence:** Impulse response plot; max amplitude bounded

### TS-003.7: Denormal Protection in Filter State
**Precondition:** Filter with very low cutoff, process near-zero input  
**Steps:**
1. Set cutoff=20 Hz, Q=0.707
2. Process 10000 zeros
3. Check internal state variables (lowpass, bandpass)
**Expected:** State variables = 0.0 exactly (not denormal)
**Evidence:** Unit test asserting state == 0.0

### TS-003.8: Coefficient Update Smoothness
**Precondition:** Filter processing audio  
**Steps:**
1. Render block with cutoff=1000 Hz
2. Mid-block, change cutoff to 2000 Hz
3. Check for clicks/discontinuities
**Expected:** Smooth transition (coefficient update per-block OK for MVP)
**Evidence:** Audio output at transition point

---

## TS-004: Per-Voice Render Integration Tests

### TS-004.1: Basic Voice Render (Osc → Filter → ADSR)
**Precondition:** Voice with Sine osc, 440 Hz, filter cutoff=5000 Hz, ADSR (A=0.01, D=0.1, S=0.7, R=0.2)  
**Steps:**
1. `voice.note_on(60, 1.0, element_config)`
2. Render 500 ms (attack+decay+sustain)
3. `voice.note_off()`
4. Render 500 ms (release)
5. Verify output shape matches expected envelope
**Expected:** Output follows ADSR curve; filtered sine wave; no artifacts
**Evidence:** Output waveform plot; envelope measurement

### TS-004.2: Velocity Scaling
**Precondition:** Voice with fixed params  
**Steps:**
1. `note_on(60, 0.5)` (velocity 64/127)
2. Render 10 ms
3. `note_on(60, 1.0)` (velocity 127/127)
4. Render 10 ms
5. Compare RMS
**Expected:** RMS ratio ≈ 2.0 (6 dB difference)
**Evidence:** RMS measurements

### TS-004.3: Master Gain Application
**Precondition:** Voice with master_gain=0.5 (-6 dB)  
**Steps:**
1. Render with master_gain=1.0, measure RMS
2. Render with master_gain=0.5, measure RMS
**Expected:** RMS ratio = 0.5 (-6 dB)
**Evidence:** RMS measurements

### TS-004.4: Stereo Output (Interleaved)
**Precondition:** Voice rendering to stereo buffer  
**Steps:**
1. Render 1 block (256 frames = 512 samples interleaved)
2. Check even indices (L) == odd indices (R)
**Expected:** L and R identical (mono source, stereo out)
**Evidence:** Buffer inspection

### TS-004.5: Voice Inactive After Release
**Precondition:** Voice with short release (0.01s)  
**Steps:**
1. `note_on()`, `note_off()`
2. Render until `voice.is_active() == false`
3. Verify `adsr.is_idle() == true`
**Expected:** Voice becomes inactive shortly after release completes
**Evidence:** Unit test assertion on `is_active()`

### TS-004.6: Variable Block Size (1 to 4096)
**Precondition:** Voice active  
**Steps:**
1. Render blocks of size: 1, 16, 64, 128, 256, 512, 1024, 4096
2. Verify continuous output (no glitches at block boundaries)
**Expected:** Seamless output at all block sizes
**Evidence:** Concatenated output analysis

### TS-004.7: Variable Sample Rate (44.1k–192k)
**Precondition:** Voice configured for each sample rate  
**Steps:**
1. For each SR in [44100, 48000, 88200, 96000, 192000]:
   - Create voice with SR
   - `note_on(60, 1.0)`
   - Render 100 ms
   - Measure pitch accuracy
**Expected:** Pitch accurate at all sample rates; no aliasing differences
**Evidence:** Per-SR pitch measurement

### TS-004.8: Deterministic Rendering
**Precondition:** Same voice config, same inputs  
**Steps:**
1. Render 1 second of note 60, vel 100
2. Reset voice, render again with identical params
3. Compare sample-by-sample
**Expected:** Bit-identical output
**Evidence:** `assert_eq!(output1, output2)`

### TS-004.9: No Allocations in Render Path
**Precondition:** Voice render loop  
**Steps:**
1. Run `cargo clippy -- -D clippy::allocation` on core crate
2. Inspect render function for `Vec`, `Box`, `format!`, etc.
**Expected:** Zero allocation lint violations
**Evidence:** Clippy output

---

## TS-005: Element Configuration & Macro Mapping Tests

### TS-005.1: Hydrogen (H) Default Config
**Precondition:** ElementConfig for Hydrogen loaded  
**Steps:**
1. Inspect Hydrogen config: waveform, base cutoff, base resonance, envelope times
2. Verify matches `docs/elements.md` (airy high sine pad)
**Expected:** Waveform=Sine; cutoff high; fast attack; low sustain
**Evidence:** Config values printed in test

### TS-005.2: Macro Mapping — Mass (Decay/Release Scaling)
**Precondition:** Voice with element config, Mass macro varied  
**Steps:**
1. Set Mass=0.0, render note, measure decay time
2. Set Mass=1.0, render note, measure decay time
3. Verify decay/release scale per `docs/elements.md` formula
**Expected:** Higher Mass → longer decay/release, more low-end
**Evidence:** Decay time measurements at Mass extremes

### TS-005.3: Macro Mapping — Reactivity (Cutoff/Attack)
**Precondition:** Voice with element config, Reactivity macro varied  
**Steps:**
1. Set Reactivity=0.0, measure filter cutoff and attack time
2. Set Reactivity=1.0, measure filter cutoff and attack time
**Expected:** Higher Reactivity → higher cutoff, faster attack
**Evidence:** Cutoff frequency and attack time measurements

### TS-005.4: Macro Mapping — State (Sustain/Curve)
**Precondition:** Voice with element config, State macro varied  
**Steps:**
1. Set State=0.0, measure sustain level and envelope curve
2. Set State=1.0, measure sustain level and envelope curve
**Expected:** Higher State → higher sustain, different curve shape
**Evidence:** Sustain level and curve measurements

### TS-005.5: Macro Mapping — Radiance (Spectral Shift)
**Precondition:** Voice with element config, Radiance macro varied  
**Steps:**
1. Set Radiance=0.0, measure filter cutoff
2. Set Radiance=1.0, measure filter cutoff
**Expected:** Higher Radiance → upward spectral shift (higher cutoff)
**Evidence:** Cutoff frequency measurements

### TS-005.6: Element Change via Parameter Queue
**Precondition:** Processor with param queue (Task 003)  
**Steps:**
1. Send `ElementChanged { old: 1, new: 6 }` (H → C) via queue
2. Call `process()` to drain queue
3. Trigger new note
4. Verify voice uses Carbon config
**Expected:** New notes use new element config; old notes finish with old config
**Evidence:** Voice config inspection after queue drain

---

## TS-006: Real-Time Safety & Numerical Robustness

### TS-006.1: Clippy Allocation Lints
**Command:** `cargo clippy -p periodic-instruments-core -- -D clippy::allocation`
**Expected:** Passes (no allocation violations in `src/core/`)

### TS-006.2: Clippy All Warnings
**Command:** `cargo clippy --all-targets --all-features -- -D warnings`
**Expected:** Passes (zero warnings)

### TS-006.3: Format Check
**Command:** `cargo fmt --check`
**Expected:** Passes

### TS-006.4: No Unsafe in DSP Core
**Command:** `grep -r unsafe src/core/`
**Expected:** No matches (or only documented FFI)

### TS-006.5: NaN/Inf Input Handling
**Test:** Feed NaN/Inf into oscillator, filter, ADSR
**Expected:** Output clamped to safe values; no propagation

### TS-006.6: Extended Render Stress Test
**Precondition:** 64 voices active, rendering 10 seconds at 48 kHz / 256 block  
**Steps:**
1. Start 64 voices (different notes)
2. Render continuously for 10 seconds
3. Monitor for: NaN, Inf, denormals, allocations, CPU spikes
**Expected:** Clean output; no numerical issues; stable CPU
**Evidence:** Output statistics; CPU profile; memory profile

---

## TS-007: Integration with Voice Manager (Task 004)

### TS-007.1: Voice Manager Note-On → Voice Render
**Precondition:** VoiceManager with 64 voices  
**Steps:**
1. `voice_manager.note_on(60, 100)` (MIDI note 60, vel 100)
2. Render 1 block
3. Verify one voice active, rendering correct pitch
**Expected:** Voice allocated; correct frequency; output present

### TS-007.2: Voice Manager Note-Off → Release
**Precondition:** Voice active  
**Steps:**
1. `voice_manager.note_off(60)`
2. Render blocks until voice reclaimed
3. Verify ADSR release completes, voice inactive
**Expected:** Voice enters release; completes; returned to pool

### TS-007.3: Voice Stealing (65th Note)
**Precondition:** 64 voices active (held notes)  
**Steps:**
1. Fill all 64 voices with `note_on`
2. Send 65th `note_on`
3. Verify oldest/released voice stolen
**Expected:** Voice stolen per stealing policy; no crash

### TS-007.4: Sustain Pedal (CC64) Hold
**Precondition:** VoiceManager with sustain pedal support  
**Steps:**
1. `note_on(60, 100)`
2. `control_change(64, 127)` (sustain ON)
3. `note_off(60)`
4. Render — voice should stay in sustain
5. `control_change(64, 0)` (sustain OFF)
6. Render — voice should enter release
**Expected:** Notes held during sustain; release on pedal up
**Evidence:** Voice stage inspection during test

### TS-007.5: Polyphonic Output Summing
**Precondition:** Multiple voices active  
**Steps:**
1. `note_on(60, 100)`, `note_on(64, 80)`, `note_on(67, 100)`
2. Render 1 block
3. Verify output = sum of all voices (with master gain)
**Expected:** Output buffer contains mixed signal
**Evidence:** Output analysis; individual voice isolation

---

## TS-008: Golden-File & Performance Tests

### TS-008.1: Golden-File Test — Middle C (Note 60)
**Precondition:** Reference WAV file `tests/golden/middle_c_48khz_1s.wav` (or generated reference)  
**Steps:**
1. Configure voice: Element=Hydrogen, macros=0.5, master_gain=1.0, vel=100
2. `note_on(60, 100/127)`
3. Render exactly 48000 samples (1 second at 48 kHz)
4. `note_off(60)` at sample 24000 (0.5s)
4. Compute RMS of rendered output
5. Compare to reference RMS
**Expected:** RMS within ±5% of reference
**Evidence:** Test log showing rendered RMS, reference RMS, % difference

### TS-008.2: CPU Profiling — Single Voice
**Precondition:** Criterion.rs benchmark or custom perf harness  
**Steps:**
1. Benchmark `voice.render()` for 1 block (256 samples) at 48 kHz
2. Run 10000 iterations, measure median cycles
3. Convert to % CPU: `(cycles_per_block * blocks_per_second) / cpu_frequency`
4. Document in `docs/perf.md`
**Expected:** < 0.05% CPU per voice (target)
**Evidence:** `docs/perf.md` with benchmark results

### TS-008.3: CPU Profiling — 64 Voices
**Precondition:** VoiceManager with 64 active voices  
**Steps:**
1. Benchmark full render loop (sum 64 voices)
2. Measure cycles per block
3. Document in `docs/perf.md`
**Expected:** Scales ~linearly; total < 3% CPU (target)
**Evidence:** `docs/perf.md` with 64-voice benchmark

---

## Test Execution Checklist

| Scenario | Category | Status | Evidence |
|----------|----------|--------|----------|
| TS-001.1 | Oscillator | ☐ | Unit test log |
| TS-001.2 | Oscillator | ☐ | FFT + THD |
| TS-001.3 | Oscillator | ☐ | Spectrogram |
| TS-001.4 | Oscillator | ☐ | FFT + duty |
| TS-001.5 | Oscillator | ☐ | Per-note log |
| TS-001.6 | Oscillator | ☐ | Audio + code |
| TS-001.7 | Oscillator | ☐ | Audio at switch |
| TS-002.1 | ADSR | ☐ | Timing log |
| TS-002.2 | ADSR | ☐ | Level log |
| TS-002.3 | ADSR | ☐ | Hold log |
| TS-002.4 | ADSR | ☐ | Release log |
| TS-002.5 | ADSR | ☐ | Retrigger log |
| TS-002.6 | ADSR | ☐ | Retrigger log |
| TS-002.7 | ADSR | ☐ | Clamping test |
| TS-002.8 | ADSR | ☐ | Denormal test |
| TS-002.9 | ADSR | ☐ | Multi-SR log |
| TS-003.1 | Filter | ☐ | Freq response |
| TS-003.2 | Filter | ☐ | Rolloff meas. |
| TS-003.3 | Filter | ☐ | Q response |
| TS-003.4 | Filter | ☐ | 20 Hz stability |
| TS-003.5 | Filter | ☐ | 20 kHz stability |
| TS-003.6 | Filter | ☐ | High Q stability |
| TS-003.7 | Filter | ☐ | Denormal test |
| TS-003.8 | Filter | ☐ | Coeff update |
| TS-004.1 | Voice Render | ☐ | Waveform plot |
| TS-004.2 | Voice Render | ☐ | Velocity RMS |
| TS-004.3 | Voice Render | ☐ | Gain RMS |
| TS-004.4 | Voice Render | ☐ | Buffer check |
| TS-004.5 | Voice Render | ☐ | Inactive test |
| TS-004.6 | Voice Render | ☐ | Block size log |
| TS-004.7 | Voice Render | ☐ | Multi-SR log |
| TS-004.8 | Voice Render | ☐ | Determinism |
| TS-004.9 | Voice Render | ☐ | Clippy output |
| TS-005.1 | Element Config | ☐ | Config values |
| TS-005.2 | Macro Mapping | ☐ | Mass mapping |
| TS-005.3 | Macro Mapping | ☐ | Reactivity |
| TS-005.4 | Macro Mapping | ☐ | State map |
| TS-005.5 | Macro Mapping | ☐ | Radiance map |
| TS-005.6 | Element Change | ☐ | Queue test |
| TS-006.1 | Safety | ☐ | Clippy alloc |
| TS-006.2 | Safety | ☐ | Clippy all |
| TS-006.3 | Safety | ☐ | Fmt check |
| TS-006.4 | Safety | ☐ | grep unsafe |
| TS-006.5 | Safety | ☐ | NaN/Inf test |
| TS-006.6 | Safety | ☐ | Stress test |
| TS-007.1 | Integration | ☐ | Note-on test |
| TS-007.2 | Integration | ☐ | Note-off test |
| TS-007.3 | Integration | ☐ | Stealing test |
| TS-007.4 | Integration | ☐ | Sustain test |
| TS-007.5 | Integration | ☐ | Summing test |
| TS-008.1 | Golden/Perf | ☐ | RMS compare |
| TS-008.2 | Golden/Perf | ☐ | perf.md 1 voice |
| TS-008.3 | Golden/Perf | ☐ | perf.md 64 voice |

---

## Pass/Fail Criteria

**Task passes QA** if:
- All ☐ checkboxes marked ✓ (pass)
- No critical failures (NaN/Inf, crashes, allocations in audio thread, voice not releasing)
- Golden-file test passes (RMS within ±5%)
- Performance documented in `docs/perf.md`
- Clippy clean, fmt clean, no unsafe in core
- All unit tests pass (`cargo test`)

**Task fails QA** if:
- Any critical failure (audio thread crash, NaN output, voice leak)
- Golden-file test fails (RMS > 5% diff)
- Allocations detected in render path
- Clippy or fmt failures
- Unit test failures
- Voice manager integration broken

---

## Notes for QA Engineer
- Run tests with **`cargo test --all`** to execute all unit tests
- For golden-file test, generate reference on known-good commit and commit to `tests/golden/`
- Profile with **`cargo bench`** (Criterion) or `perf`/`Instruments` for CPU measurements
- Test at **multiple sample rates** (44.1k, 48k, 96k) for coefficient accuracy
- Verify **denormal handling** by rendering long tails (30+ seconds release)
- Document **exact CPU model** and Rust version for perf.md reproducibility
- Check **assembly output** (`cargo rustc -- --emit=asm`) for hot path optimization (optional)