# Test Scenarios — MVP-10: Effects Chain Framework and Core Effects

## Overview
This document defines specific test cases for QA verification. Each scenario includes setup, steps, expected results, and acceptance criteria references.

---

## Unit Test Scenarios

### UT-01: EffectChainConfig Structure
**AC References:** AC-1.1, AC-1.2, AC-1.3, AC-1.4

| Step | Action | Expected |
|------|--------|----------|
| 1 | Create `EffectChainConfig::default()` | All 5 slots = `EffectType::None` |
| 2 | Set `slots[0] = EffectType::Filter` | Slot 0 = Filter |
| 3 | Set `slots[3] = EffectType::Reverb` | Slot 3 = Reverb |
| 4 | Verify `NUM_SLOTS == 5` | Constant = 5 |
| 5 | Verify slot constants: PRE_FILTER=0, POST_FILTER=1, MODULATION=2, SPATIAL=3, MASTER=4 | Constants match |

### UT-02: Delay Effect Parameters
**AC References:** AC-3.1, AC-3.2, AC-3.3, AC-3.4, AC-3.6

| Step | Action | Expected |
|------|--------|----------|
| 1 | Create `Delay::new(2000.0, 44100.0)` | Buffer size = 88200 samples (2ch) |
| 2 | `set_parameter(0, 0.0)` → `get_parameter(0)` | Returns ~1.0 ms |
| 3 | `set_parameter(0, 1.0)` → `get_parameter(0)` | Returns ~2000.0 ms |
| 4 | `set_parameter(0, 0.5)` → `get_parameter(0)` | Returns ~44.7 ms (log midpoint) |
| 5 | `set_parameter(1, 1.5)` → `get_parameter(1)` | Returns 0.95 (clamped) |
| 6 | `set_parameter(1, -0.5)` → `get_parameter(1)` | Returns 0.0 (clamped) |
| 7 | `set_parameter(2, 0.5)` → `get_parameter(2)` | Returns 0.5 |
| 8 | `set_parameter(2, 1.5)` → `get_parameter(2)` | Returns 1.0 (clamped) |
| 9 | `set_parameter(2, -0.5)` → `get_parameter(2)` | Returns 0.0 (clamped) |
| 10 | `reset(48000.0)` → `sample_rate` updated | Sample rate = 48000.0, buffers zeroed |

### UT-03: Delay Effect Audio Processing
**AC References:** AC-3.5, AC-3.7

| Step | Action | Expected |
|------|--------|----------|
| 1 | Create Delay, set time=100ms, feedback=0.5, mix=1.0 | Effect configured |
| 2 | Feed impulse: [1.0, 0.0, 0.0...] (stereo) | First block: output[0] ≈ 1.0 |
| 3 | Process subsequent blocks | Output shows decaying echoes at ~100ms intervals |
| 4 | Verify L/R independence | Feed L-only → R channel remains silent |
| 5 | Run under Miri | No allocation errors in `process()` |

### UT-04: Reverb Effect Parameters
**AC References:** AC-4.1, AC-4.2

| Step | Action | Expected |
|------|--------|----------|
| 1 | Create `Reverb::new()` | Default: mix=0.3, decay=0.5 |
| 2 | `set_parameter(0, 0.0)` → `get_parameter(0)` | Returns 0.0 (decay) |
| 3 | `set_parameter(0, 1.0)` → `get_parameter(0)` | Returns 1.0 (decay) |
| 4 | `set_parameter(1, 0.0)` → `get_parameter(1)` | Returns 0.0 (mix) |
| 5 | `set_parameter(1, 1.0)` → `get_parameter(1)` | Returns 1.0 (mix) |
| 6 | Clamp tests: set 1.5 → get 1.0; set -0.5 → get 0.0 | Values clamped |

### UT-05: Reverb Effect Audio Processing
**AC References:** AC-4.3, AC-4.4, AC-4.6, AC-4.7

| Step | Action | Expected |
|------|--------|----------|
| 1 | Create Reverb, set mix=0.0, process audio | Output = input (dry) |
| 2 | Create Reverb, set mix=1.0, process audio | Output = wet only (no dry) |
| 3 | Create Reverb, set mix=0.5, process L-only input | L output has reverb, R output silent |
| 4 | Run under Miri | No allocation errors in `process()` |

### UT-06: Distortion Effect Parameters
**AC References:** AC-5.1, AC-5.2, AC-5.3

| Step | Action | Expected |
|------|--------|----------|
| 1 | Create Distortion | Default params initialized |
| 2 | `set_parameter(0, 0.0)` → drive = 1.0 (min) | Log scale: 0.0→1.0, 1.0→50.0 |
| 3 | `set_parameter(0, 1.0)` → drive = 50.0 (max) | |
| 4 | `set_parameter(1, 0.5)` → mix = 0.5 | Clamped 0–1 |
| 5 | `set_parameter(2, 0.0)` → type = soft clip | 0.0–0.33 = soft |
| 6 | `set_parameter(2, 0.5)` → type = hard clip | 0.34–0.66 = hard |
| 7 | `set_parameter(2, 1.0)` → type = foldback | 0.67–1.0 = foldback |

### UT-07: Distortion Effect Audio Processing
**AC References:** AC-5.4, AC-5.5, AC-5.6

| Step | Action | Expected |
|------|--------|----------|
| 1 | Soft clip, drive=10, mix=1.0, input sine 1.0 | Output peaks ≤ 1.5, harmonics added |
| 2 | Hard clip, drive=20, mix=1.0, input sine 1.0 | Output peaks ≤ 1.0, squared shape |
| 3 | High drive + full scale input | No NaN/Inf, no crash |
| 4 | Run under Miri | No allocation errors in `process()` |

### UT-08: Chorus Effect Parameters
**AC References:** AC-6.1, AC-6.2, AC-6.3, AC-6.4

| Step | Action | Expected |
|------|--------|----------|
| 1 | Create Chorus | Default params initialized |
| 2 | `set_parameter(0, 0.0)` → rate ≈ 0.1 Hz | Log scale |
| 3 | `set_parameter(0, 1.0)` → rate ≈ 5.0 Hz | |
| 4 | `set_parameter(1, 0.0)` → depth = 0 ms | |
| 5 | `set_parameter(1, 1.0)` → depth ≈ 5 ms | |
| 6 | `set_parameter(2, 0.5)` → mix = 0.5 | |
| 7 | `set_parameter(3, 0.0)` → voices = 1 | Discrete mapping |
| 8 | `set_parameter(3, 0.33)` → voices = 2 | |
| 9 | `set_parameter(3, 0.66)` → voices = 3 | |
| 10 | `set_parameter(3, 1.0)` → voices = 4 | |

### UT-09: Chorus Effect Audio Processing
**AC References:** AC-6.5, AC-6.6, AC-6.7

| Step | Action | Expected |
|------|--------|----------|
| 1 | Static tone (440Hz), rate=1Hz, depth=2ms, mix=0.5 | Output shows pitch modulation ±few cents |
| 2 | Mono in, stereo out | L/R channels decorrelated (phase diff) |
| 3 | Run under Miri | No allocation errors in `process()` |

### UT-10: Filter Effect Parameters
**AC References:** AC-7.1, AC-7.2, AC-7.3, AC-7.4

| Step | Action | Expected |
|------|--------|----------|
| 1 | Create Filter | Default params initialized |
| 2 | `set_parameter(0, 0.0)` → cutoff ≈ 20 Hz | Log scale |
| 3 | `set_parameter(0, 1.0)` → cutoff ≈ 20 kHz | |
| 4 | `set_parameter(1, 0.0)` → Q = 0.5 | |
| 5 | `set_parameter(1, 1.0)` → Q = 20.0 | |
| 6 | `set_parameter(2, 0.0)` → type = LP | |
| 7 | `set_parameter(2, 0.5)` → type = HP | |
| 8 | `set_parameter(2, 1.0)` → type = BP | |
| 9 | `set_parameter(3, 0.5)` → mix = 0.5 | |

### UT-11: Filter Effect Audio Processing
**AC References:** AC-7.5, AC-7.6, AC-7.7, AC-7.8, AC-7.9

| Step | Action | Expected |
|------|--------|----------|
| 1 | White noise, LP cutoff=1kHz, mix=1.0 | Spectrum: -24dB/oct above 1kHz |
| 2 | White noise, HP cutoff=1kHz, mix=1.0 | Spectrum: -24dB/oct below 1kHz |
| 3 | White noise, BP cutoff=1kHz, Q=10, mix=1.0 | Spectrum: peak at 1kHz, -24dB/oct sides |
| 4 | High Q (20.0), sweep cutoff | No NaN/Inf, no runaway oscillation |
| 5 | Run under Miri | No allocation errors in `process()` |

### UT-12: EffectsProcessor Chain Ordering
**AC References:** AC-8.1, AC-8.2, AC-8.7

| Step | Action | Expected |
|------|--------|----------|
| 1 | Config: slots=[Filter, None, Chorus, Delay, Reverb] | 4 effects instantiated |
| 2 | Create processor, feed marked signal | Slot 0 (Filter) processes first |
| 3 | Verify order by unique markers per slot | Slot 2 (Chorus) → Slot 3 (Delay) → Slot 4 (Reverb) |
| 4 | Run under Miri | No allocation errors in `process()` |

### UT-13: EffectsProcessor Bypass
**AC References:** AC-8.3, AC-8.4

| Step | Action | Expected |
|------|--------|----------|
| 1 | Processor with 3 effects, `set_bypass(true)` | Output = input (bit-exact) |
| 2 | Processor with 3 effects, `set_bypass(false)` | Effects process normally |
| 3 | Config with slot 1 = None | Slot 1 skipped, others process |

### UT-14: EffectsProcessor Parameter Delegation
**AC References:** AC-8.5, AC-8.6

| Step | Action | Expected |
|------|--------|----------|
| 1 | `set_parameter(0, 0, 0.5)` on Filter slot | Filter's cutoff = midpoint |
| 2 | `set_parameter(2, 1, 0.8)` on Chorus slot | Chorus's depth = 0.8 |
| 3 | `set_sample_rate(96000.0)` | All effects report 96000.0 SR |

---

## Integration Test Scenarios

### IT-01: Build Chain from ElementSpec — Hydrogen (Z=1)
**AC References:** AC-9.1, AC-9.2, AC-9.6, AC-9.7, AC-9.9, AC-13.1

| Step | Action | Expected |
|------|--------|----------|
| 1 | Get `HYDROGEN` spec from `data.rs` | `signature_fx = "Shimmer reverb, high-pass"` |
| 2 | Call `build_chain_from_spec(&HYDROGEN)` | Returns `EffectChainConfig` |
| 3 | Verify slot 0 (PRE_FILTER) = `EffectType::Filter` | High-pass filter |
| 4 | Verify slot 3 (SPATIAL) = `EffectType::Reverb` | Shimmer reverb params |
| 5 | Other slots = `None` | No other effects |

### IT-02: Build Chain from ElementSpec — Iron (Z=26)
**AC References:** AC-9.1, AC-9.5, AC-9.10

| Step | Action | Expected |
|------|--------|----------|
| 1 | Get `IRON` spec | `signature_fx = "Distortion, convolution reverb"` |
| 2 | Call `build_chain_from_spec(&IRON)` | Returns config |
| 3 | Verify slot 0 = `EffectType::Distortion` | Distortion (soft clip) |
| 4 | Verify slot 3 = `EffectType::Reverb` | Convolution reverb (long decay) |

### IT-03: Build Chain from ElementSpec — Neon (Z=10)
**AC References:** AC-9.1, AC-9.3, AC-9.6

| Step | Action | Expected |
|------|--------|----------|
| 1 | Get `NEON` spec | `signature_fx = "Delay, chorus"` |
| 2 | Call `build_chain_from_spec(&NEON)` | Returns config |
| 3 | Verify slot 2 (MODULATION) = `EffectType::Chorus` | Chorus first |
| 4 | Verify slot 3 (SPATIAL) = `EffectType::Delay` | Delay second |

### IT-04: Build Chain — Bitcrush, RingMod, Phaser, Flanger
**AC References:** AC-9.13, AC-9.14, AC-9.15, AC-9.16

| Element | signature_fx | Expected Slots |
|---------|-------------|----------------|
| BORON (Z=5) | "Delay, light bitcrush" | Slot 2=Delay, Slot 1=Bitcrusher |
| CHLORINE (Z=17) | "Ring mod, delay" | Slot 2=RingMod, Slot 3=Delay |
| OXYGEN (Z=8) | "Phaser, stereo widener" | Slot 2=Phaser, Slot 4=Widener* |
| ALUMINIUM (Z=13) | "Flanger" | Slot 2=Flanger |

*Widener may map to Chorus with specific params or be placeholder

### IT-05: Build Chain — Tape Saturation, Spring Reverb, Saturation
**AC References:** AC-9.11, AC-9.12, AC-9.18

| Element | signature_fx | Expected |
|---------|-------------|----------|
| POTASSIUM (Z=19) | "Tape saturation" | Slot 0=Distortion (soft clip, tape params) |
| SODIUM (Z=11) | "Spring reverb" | Slot 3=Reverb (spring params) |
| CARBON (Z=6) | "Chorus, tape saturation" | Slot 2=Chorus, Slot 0=Distortion |

### IT-06: Build Chain — Unknown Terms Handled Gracefully
**AC References:** AC-9.17, AC-9.20

| Step | Action | Expected |
|------|--------|----------|
| 1 | Create test spec with `signature_fx = "UnknownFX, Reverb"` | |
| 2 | Call `build_chain_from_spec()` | Logs warning for "UnknownFX" |
| 3 | Verify slot 3 = Reverb | Known effect still loaded |
| 4 | No panic/crash | Graceful degradation |

### IT-07: Radiance Macro Control
**AC References:** AC-10.1, AC-10.2, AC-10.3, AC-10.4, AC-10.5, AC-10.6

| Step | Action | Expected |
|------|--------|----------|
| 1 | Load Hydrogen chain (Filter + Shimmer Reverb) | Chain has radiance_targets for Reverb mix |
| 2 | Set Radiance = 0.0 | Reverb mix = 0.0 (dry) |
| 3 | Set Radiance = 1.0 | Reverb mix = 1.0 (full wet) |
| 4 | Set Radiance = 0.5 | Reverb mix = 0.5 |
| 5 | Verify Filter mix unchanged | Filter not in radiance_targets |
| 6 | Load Iron chain (Distortion + Convolution Reverb) | Different radiance_targets (only Reverb) |
| 7 | Radiance sweep 0→1 | Smooth wet/dry transition, no zipper noise |

### IT-08: Full Audio Render — With vs Without FX
**AC References:** Issue Test Plan: "Integration test: render with/without FX differs"

| Step | Action | Expected |
|------|--------|----------|
| 1 | Create voice playing Hydrogen (sine pad) | Dry signal generated |
| 2 | Render 1 second with FX chain enabled | Wet signal with reverb tail |
| 3 | Render 1 second with FX bypassed | Dry signal, no tail |
| 4 | Compare RMS / spectral centroid | Significant difference (FX audible) |
| 5 | Verify no NaN/Inf in either render | Clean audio |

### IT-09: Element Switching — No Audio Glitches
**AC References:** AC-13.4

| Step | Action | Expected |
|------|--------|----------|
| 1 | Play sustained note on Hydrogen | Audio playing |
| 2 | Switch to Iron (different chain) | Chain rebuilds |
| 3 | Switch to Neon | Chain rebuilds |
| 4 | Switch back to Hydrogen | Chain rebuilds |
| 5 | Monitor output | No clicks, pops, or silence gaps |

### IT-10: Sample Rate Change Handling
**AC References:** AC-12.5

| Step | Action | Expected |
|------|--------|----------|
| 1 | Create processor at 44100 Hz | Effects initialized |
| 2 | Process 10 blocks | Normal operation |
| 3 | Call `set_sample_rate(96000.0)` | All effects reset |
| 4 | Process 10 blocks at 96000 Hz | Normal operation, no artifacts |
| 5 | Change back to 44100 Hz | Normal operation |

---

## Performance / Stress Test Scenarios

### PT-01: CPU Profiling — Worst-Case Chain
**AC References:** AC-11.1, Issue Test Plan: "Profile: FX chain CPU per block for worst-case chain"

| Step | Action | Expected |
|------|--------|----------|
| 1 | Configure chain: Filter + Distortion + Chorus + Delay + Reverb | All 5 slots filled |
| 2 | Process 1000 blocks (256 samples @ 48kHz) | Measure total time |
| 3 | Calculate % of block budget (5.33ms @ 48kHz/256) | < 5% (≤ 0.267ms per block) |
| 4 | Profile with `cargo bench` or `perf` | No hotspots in allocation |

### PT-02: Memory Allocation Check
**AC References:** AC-11.2, AC-11.3, AC-11.4

| Step | Action | Expected |
|------|--------|----------|
| 1 | Run `cargo miri test` on all fx tests | No allocation in `process()` |
| 2 | Inspect `Delay::new()` | Single allocation at init |
| 3 | Inspect `Reverb::new()` | Single allocation at init |
| 4 | Inspect `Chorus::new()` | Fixed buffers, no growth |
| 5 | Verify no `Vec::push` or `Box::new` in `process()` | Code review |

### PT-03: Stability Fuzz Test
**AC References:** AC-12.1, AC-12.2, AC-12.3, AC-12.4

| Step | Action | Expected |
|------|--------|----------|
| 1 | For each effect: generate 10000 random param sets | |
| 2 | Feed random audio (white noise, impulses, DC) | |
| 3 | Process 100 blocks per param set | |
| 4 | Check all outputs for NaN/Inf | Zero occurrences |
| 5 | Verify feedback/resonance clamping active | Internal values never exceed limits |

---

## Manual Verification Scenarios

### MV-01: UI Integration — Element Selector
**AC References:** AC-13.1, AC-13.2, AC-13.3

| Step | Action | Expected |
|------|--------|----------|
| 1 | Open plugin in DAW | UI loads |
| 2 | Select Hydrogen from periodic table | Chain shows: Filter (HP) + Reverb (Shimmer) |
| 3 | Turn Radiance knob | Hear wet/dry change on reverb |
| 4 | Select Iron | Chain shows: Distortion + Reverb (Convolution) |
| 5 | Turn Radiance knob | Hear wet/dry change on reverb only |
| 6 | Verify distortion drive unaffected by Radiance | Distortion character constant |

### MV-02: Preset Browser (if applicable)
**AC References:** AC-13.1–13.4

| Step | Action | Expected |
|------|--------|----------|
| 1 | Load preset for Hydrogen | Chain + Radiance restored |
| 2 | Load preset for Uranium | Chain + Radiance restored |
| 3 | Rapid preset switching | No audio glitches |

---

## Test Data Requirements

### Audio Test Signals
| Signal | Description | Use Case |
|--------|-------------|----------|
| Impulse | Single sample = 1.0, rest 0 | Delay/reverb impulse response |
| Sine 440Hz | Pure tone | Pitch modulation detection (chorus) |
| White noise | Full spectrum | Filter frequency response |
| Sweep 20Hz–20kHz | Log sweep | Filter tracking, resonance |
| DC offset | Constant 0.5 | Bias/denormal detection |

### Element Specs for Chain Building Tests
| Element | Atomic # | signature_fx | Key Effects to Verify |
|---------|----------|--------------|----------------------|
| Hydrogen | 1 | "Shimmer reverb, high-pass" | Filter(HP), Reverb(Shimmer) |
| Lithium | 3 | "Short plate reverb" | Reverb(Plate) |
| Sodium | 11 | "Spring reverb" | Reverb(Spring) |
| Carbon | 6 | "Chorus, tape saturation" | Chorus, Distortion(Tape) |
| Neon | 10 | "Delay, chorus" | Delay, Chorus |
| Fluorine | 9 | "Distortion, high-pass" | Distortion, Filter(HP) |
| Iron | 26 | "Distortion, convolution reverb" | Distortion, Reverb(Conv) |
| Boron | 5 | "Delay, light bitcrush" | Delay, Bitcrusher |
| Chlorine | 17 | "Ring mod, delay" | RingMod, Delay |
| Oxygen | 8 | "Phaser, stereo widener" | Phaser, Chorus(Widener) |
| Aluminium | 13 | "Flanger" | Flanger |
| Potassium | 19 | "Tape saturation" | Distortion(Tape) |
| Technetium | 43 | "Granular, distortion" | Distortion (Granular=placeholder) |

---

## Test Execution Checklist

### Pre-Implementation (PM Review)
- [ ] All unit test scenarios have corresponding test functions in `src/fx/tests.rs`
- [ ] All integration test scenarios have corresponding test functions in `tests/integration_fx.rs`
- [ ] Performance test scenarios have benchmarks in `benches/fx_chain.rs`
- [ ] Manual verification steps documented for QA session

### Post-Implementation (QA Verification)
- [ ] All unit tests pass (`cargo test fx::`)
- [ ] All integration tests pass (`cargo test integration_fx`)
- [ ] Miri clean on all tests (`cargo miri test fx::`)
- [ ] Benchmarks meet budget (`cargo bench fx_chain`)
- [ ] Fuzz tests complete with zero NaN/Inf
- [ ] Manual verification in DAW passes
- [ ] No clippy warnings (`cargo clippy -p periodic-instruments`)
- [ ] Code formatted (`cargo fmt --check`)

---

## Traceability to Acceptance Criteria

| Test Scenario | Covers AC |
|---------------|-----------|
| UT-01 | AC-1.1–1.4 |
| UT-02 | AC-3.1–3.4, 3.6 |
| UT-03 | AC-3.5, 3.7 |
| UT-04 | AC-4.1–4.2 |
| UT-05 | AC-4.3–4.4, 4.6–4.7 |
| UT-06 | AC-5.1–5.3 |
| UT-07 | AC-5.4–5.6 |
| UT-08 | AC-6.1–6.4 |
| UT-09 | AC-6.5–6.7 |
| UT-10 | AC-7.1–7.4 |
| UT-11 | AC-7.5–7.9 |
| UT-12 | AC-8.1–8.2, 8.7 |
| UT-13 | AC-8.3–8.4 |
| UT-14 | AC-8.5–8.6 |
| IT-01 | AC-9.1–9.2, 9.6–9.7, 9.9, 13.1 |
| IT-02 | AC-9.1, 9.5, 9.10 |
| IT-03 | AC-9.1, 9.3, 9.6 |
| IT-04 | AC-9.13–9.16 |
| IT-05 | AC-9.11–9.12, 9.18 |
| IT-06 | AC-9.17, 9.20 |
| IT-07 | AC-10.1–10.6 |
| IT-08 | Issue Test Plan (integration) |
| IT-09 | AC-13.4 |
| IT-10 | AC-12.5 |
| PT-01 | AC-11.1, Issue Test Plan (profile) |
| PT-02 | AC-11.2–11.4 |
| PT-03 | AC-12.1–12.4 |
| MV-01 | AC-13.1–13.3 |
| MV-02 | AC-13.1–13.4 |