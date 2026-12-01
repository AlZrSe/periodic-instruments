# Task 005: Core DSP Voice Engine (Oscillator, ADSR, Filter) — Groomed Specification

## Status: GROOMED — Ready for SWE Implementation

**Groomed by:** Product Manager  
**Date:** 2026-12-01  
**Source Issue:** #5 (MVP-05: Core DSP voice engine (oscillator, ADSR, filter))  
**Dependency:** Task 004 (MVP-04: Voice manager and polyphony — DONE ✅)

---

## Summary

Task 004 delivered a working voice manager with 64-voice polyphony, note on/off, sustain pedal, and voice stealing. Task 005 implements the **core DSP voice engine** that each voice will use to generate sound: a band-limited oscillator (sine/saw/square), an ADSR envelope generator with retrigger handling, and a State Variable Filter (SVF) low-pass. The per-voice render function chains these as osc → filter → amp envelope.

This is the sound generation foundation for all 94 elements. The oscillator, ADSR, and filter will be used by all synthesis engines (subtractive, FM, wavetable, granular, physical modeling) in later tasks.

---

## Specification Documents Created

| Document | Path |
|----------|------|
| User Stories | `specs/task-005-core-dsp-voice-engine/user-stories.md` |
| Acceptance Criteria | `specs/task-005-core-dsp-voice-engine/acceptance-criteria.md` |
| Test Scenarios | `specs/task-005-core-dsp-voice-engine/test-scenarios.md` |

All documents follow the template format established in Tasks 001/003.

---

## Gap Analysis: Current Implementation vs. Issue #5 Requirements

| Requirement (Issue #5) | Current (Task 004) | Gap | Resolution |
|------------------------|-------------------|-----|------------|
| **Oscillator**: band-limited, phase accumulator, sine/saw/square | Voice struct exists but no DSP | **Missing oscillator** | Implement `src/core/oscillator.rs` |
| **ADSR**: attack/decay/sustain/release, retrigger | Voice has `active` flag but no envelope | **Missing envelope** | Implement `src/core/envelope.rs` |
| **Filter**: SVF low-pass with cutoff/resonance | No filter | **Missing filter** | Implement `src/core/filter.rs` |
| **Per-voice render**: osc → filter → amp envelope | Voice manager calls empty render | **Missing render chain** | Implement `Voice::render()` in `src/core/voice.rs` |
| **Stable tones MIDI 21–108** | N/A | **New requirement** | Frequency accuracy tests, phase accumulator |
| **No NaN/Inf/denormals** | N/A | **New requirement** | Denormal flushing, clamping, unit tests |
| **Envelope completes release → voice inactive** | Voice has `is_active()` but no ADSR integration | **Integration gap** | `Voice::render()` checks `adsr.is_idle()` |

---

## SWE Work Items

### Phase 1: Oscillator (`src/core/oscillator.rs`)
- [ ] Create `Oscillator` struct with 64-bit phase accumulator
- [ ] `Waveform` enum: `Sine`, `Saw`, `Square`
- [ ] `set_frequency(hz: f32, sample_rate: f32)` — computes phase increment
- [ ] `next_sample() -> f32` — advances phase, returns waveform value
- [ ] Sine: fast `sinf` or polynomial approximation
- [ ] Saw: band-limited via polyBLEP (minimal aliasing)
- [ ] Square: derived from saw (50% duty) with same band-limiting
- [ ] `reset_phase()` for note-on
- [ ] `Copy` + `Clone`; zero allocations in hot path
- [ ] Unit tests: frequency accuracy, THD, band-limiting, MIDI range stability, wraparound

### Phase 2: ADSR Envelope (`src/core/envelope.rs`)
- [ ] Create `Adsr` struct with `Stage` enum: `Idle`, `Attack`, `Decay`, `Sustain`, `Release`
- [ ] `set_times(attack, decay, sustain_level, release, sample_rate)` — precomputes RC coefficients
- [ ] `note_on()` → enters Attack from any stage (retrigger)
- [ ] `note_off()` → enters Release from current level
- [ ] `next_sample() -> f32` — exponential curves, advances stage
- [ ] Release completion: level ≤ 0.001 → returns 0.0, stage = `Idle`
- [ ] `is_idle()` for voice manager reclamation
- [ ] Parameter clamping: times ≥ 0.001s, sustain 0.0–1.0, NaN/Inf handling
- [ ] Denormal flushing on output
- [ ] `Copy` + `Clone`; zero allocations
- [ ] Unit tests: attack timing, decay accuracy, sustain hold, release completion, retrigger (attack/release), clamping, denormals, sample rate independence

### Phase 3: SVF Low-Pass Filter (`src/core/filter.rs`)
- [ ] Create `Filter` struct with Chamberlin/Hal Chamberlin SVF topology
- [ ] `set_cutoff(hz, sample_rate)` — clamps 20 Hz–20 kHz, computes `f = 2*sin(PI*fc/sr)`
- [ ] `set_resonance(q)` — clamps Q 0.5–20.0, stability at high Q
- [ ] `process_sample(input) -> f32` — returns lowpass output, updates bandpass/highpass state
- [ ] Denormal protection on state variables
- [ ] `Copy` + `Clone`; zero allocations
- [ ] Unit tests: cutoff accuracy, rolloff (-12 dB/oct), resonance peak, edge stability (20 Hz, 20 kHz), high Q at Nyquist, denormal protection, coefficient update smoothness

### Phase 4: Voice Render Integration (`src/core/voice.rs`)
- [ ] `Voice` struct contains: `Oscillator`, `Adsr`, `Filter`, `note: u8`, `velocity: f32`, `active: bool`, `element_config: ElementConfig`
- [ ] `VoiceParams` struct: `master_gain: f32`, `mass: f32`, `reactivity: f32`, `state: f32`, `radiance: f32`, `element: ElementConfig`
- [ ] `note_on(note, velocity, element_config)` — resets oscillator phase, ADSR.note_on(), captures element config
- [ ] `note_off()` — ADSR.note_off()
- [ ] `render(block: &mut [f32], params: &VoiceParams)` — per-sample loop:
  1. `osc.next_sample()`
  2. `filter.process_sample(osc_out)`
  3. `adsr.next_sample()`
  4. `out = filtered * envelope * velocity * master_gain`
  5. Denormal flush: `if out.abs() < 1e-15 { out = 0.0; }`
  6. Write stereo (interleaved L=R)
- [ ] After render: if `adsr.is_idle()` → `active = false`
- [ ] `is_active() -> bool`
- [ ] Unit tests: basic render, velocity scaling, master gain, stereo output, voice inactive after release, variable block size, variable sample rate, determinism, no allocations

### Phase 5: Element Configuration & Macro Mapping (`src/elements/config.rs` or `src/core/element_config.rs`)
- [ ] `ElementConfig` struct: `waveform: Waveform`, `base_cutoff: f32`, `base_resonance: f32`, `base_attack: f32`, `base_decay: f32`, `base_sustain: f32`, `base_release: f32`
- [ ] Default configs for Hydrogen (H) and at least one other element per `docs/elements.md`
- [ ] Macro mapping formulas (per `docs/elements.md` DSP Parameter Mapping table):
  - **Mass** → scales decay/release time, adds sub gain
  - **Reactivity** → scales attack time, filter cutoff
  - **State** → scales sustain level, envelope curvature
  - **Radiance** → shifts filter cutoff, adds harmonic content
- [ ] `VoiceParams` constructed in processor from smoothed macros + element config
- [ ] Parameter change queue (Task 003) drains `ElementChanged` events → updates processor's current element config
- [ ] Element config snapshot at note-on (not mid-note)

### Phase 6: Voice Manager Integration (`src/core/voice_manager.rs`)
- [ ] Update voice manager to hold `Vec<Voice>` or `[Voice; 64]`
- [ ] `note_on` → allocate voice, call `voice.note_on(note, velocity, current_element_config)`
- [ ] `note_off` → call `voice.note_off()`
- [ ] Render loop: for each active voice, `voice.render(&mut block, &voice_params)`, sum into output
- [ ] Reclaim voice when `!voice.is_active()`
- [ ] Sustain pedal (CC64) holds ADSR in Sustain stage
- [ ] Unit tests: note-on→render, note-off→release, voice stealing (65th note), sustain pedal, polyphonic summing

### Phase 7: Headless Test Extensions
- [ ] Update `tests/headless_host.rs` for DSP engine tests
- [ ] Add oscillator tests (TS-001), ADSR tests (TS-002), filter tests (TS-003), voice render tests (TS-004)
- [ ] Golden-file test: render 1s middle C (Hydrogen, macros=0.5), compare RMS
- [ ] CPU benchmark: single voice and 64 voices; document in `docs/perf.md`

### Phase 8: Build & Code Quality
- [ ] `cargo build --release` on Windows MSVC
- [ ] `cargo build --release` on Linux GNU (CI)
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` clean
- [ ] `cargo fmt --check` clean
- [ ] No `unsafe` in `src/core/`
- [ ] Zero allocations in render path (`clippy::allocation`)

### Phase 9: Performance Verification
- [ ] Run process callback benchmark: target < 0.05% CPU per voice at 48k/256
- [ ] Profile 64 voices: target < 3% CPU total
- [ ] Document in `docs/perf.md`

---

## QA Verification Plan

QA will execute the test scenarios in `specs/task-005-core-dsp-voice-engine/test-scenarios.md`:

1. **Automated (Headless):** TS-001 through TS-008 → Unit test logs, JUnit XML evidence
2. **Build/CI:** TS-006 → CI logs (clippy, fmt, build)
3. **Performance:** TS-008 → `docs/perf.md` with benchmark results

**Pass Criteria:** All unit tests green + build passes both platforms + clippy/fmt clean + no unsafe in core + zero allocations in audio thread + golden-file test passes (RMS ±5%) + performance documented + voice manager integration verified.

---

## PM Acceptance Criteria (Post-QA)

PM will perform final acceptance review verifying:
- [ ] Plugin produces audible, stable tones for MIDI 21–108
- [ ] No NaN/Inf/denormals in output under stress
- [ ] Envelope completes release and voice is reclaimed
- [ ] Macro knobs (Mass, Reactivity, State, Radiance) affect sound per `docs/elements.md`
- [ ] Element selector changes sound (Hydrogen vs Carbon configs)
- [ ] No regressions from Task 004 (voice manager still works)
- [ ] All user stories (US-001 through US-006) satisfied
- [ ] Documentation (`docs/perf.md`, `docs/elements.md`) updated
- [ ] Ready for merge to `main` via PR

---

## Branch Strategy

- **Feature branch:** `task/005-core-dsp-voice-engine` (created from `main`)
- **SWE commits to feature branch only** — never directly to `main`
- **Merge to `main` only via PR** after:
  1. All CI checks pass
  2. QA verification complete
  3. PM acceptance review complete

---

## Related Issues/Tasks

- **Depends on:** Task 003 (Parameter System — DONE ✅), Task 004 (Voice Manager — DONE ✅)
- **Blocks:** Task 006 (Element Definitions & Factory), Task 007 (Subtractive Engine), Task 008 (FX Chain), Task 009 (UI)
- **Integration testing:** Task 020 (Pluginval + DAW integration matrix)

---

## Notes for SWE

1. **Module structure**: Create `src/core/oscillator.rs`, `src/core/envelope.rs`, `src/core/filter.rs`, `src/core/voice.rs`, `src/core/mod.rs` (re-exports). Element config can be `src/elements/config.rs` or `src/core/element_config.rs` — decide based on coupling.
2. **Phase accumulator**: Use `u64` with `wrapping_add`. Phase increment = `(frequency / sample_rate) * 2^64`. No branching in `next_sample`.
3. **PolyBLEP for saw**: Minimal implementation: `output = 2.0 * (phase_normalized - 0.5); if phase < inc { output -= polyblep(phase / inc); }`. See `docs/elements.md` for reference.
4. **ADSR coefficients**: `coeff = 1.0 - (-1.0 / (time * sample_rate)).exp()`. Precompute in `set_times`. Exponential approach: `level += (target - level) * coeff`.
5. **SVF stability**: Chamberlin SVF: `f = 2.0 * sin(PI * fc / sr)`, `q = resonance`. Update: `lowpass = lowpass + f * bandpass; highpass = input - lowpass - q * bandpass; bandpass = f * highpass + bandpass;`. Clamp `f < 2.0`.
6. **Denormal flushing**: Add `1e-15` to state variables before computation, or explicit `if x.abs() < 1e-15 { x = 0.0; }` on outputs.
7. **Parameter mapping**: See `docs/elements.md` "Property → DSP Mapping" and "Metaphor → DSP Mapping" tables. Macros are 0.0–1.0 smoothed values from Task 003.
8. **VoiceParams**: Pass by value (small struct) or reference to render. Includes smoothed macros + element config snapshot.
9. **Headless tests are your friend** — run `cargo test --features headless --test headless_host` after each phase.
10. **Performance target is tight** for 64 voices. Profile early. One-pole smoothing (Task 003) + SVF + polyBLEP + ADSR ≈ 50-100 FLOPs/sample/voice. Verify with `cargo bench`.
11. **Golden-file test**: Generate reference WAV on known-good commit, commit to `tests/golden/middle_c_48khz_1s.wav`. Compare RMS in test.

---

## Definition of Done (Task 005)

- [ ] All 4 DSP primitives implemented: `Oscillator`, `Adsr`, `Filter`, `Voice::render`
- [ ] Oscillator: sine/saw/square, band-limited, stable MIDI 21–108
- [ ] ADSR: 5 stages, retrigger, exponential curves, release→idle
- [ ] Filter: SVF low-pass, 20 Hz–20 kHz, Q 0.5–20, stable at edges
- [ ] Voice render: osc→filter→adsr→gain, stereo, denormal flush, voice inactive after release
- [ ] Element config + macro mapping per `docs/elements.md`
- [ ] Voice manager integration: note-on/off, sustain, stealing, summing
- [ ] All unit tests pass (`cargo test --all`)
- [ ] Golden-file test passes (RMS ±5%)
- [ ] CPU profile documented in `docs/perf.md` (1 voice, 64 voices)
- [ ] Build passes Windows MSVC + Linux GNU
- [ ] Clippy clean, fmt clean, no unsafe in core
- [ ] Zero allocations in audio thread
- [ ] PM acceptance review complete

**Then:** Orchestrator merges `task/005-core-dsp-voice-engine` → `main` via PR, closes GitHub Issue #5.

---

*Grooming complete. Ready for SWE phase.*