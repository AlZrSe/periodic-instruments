# Acceptance Criteria — Task 005: Core DSP Voice Engine (Oscillator, ADSR, Filter)

## Overview
Each criterion is traceable to a User Story (US-XXX) and must be verifiable by QA with objective evidence (unit test logs, audio analysis, CPU profiling, code inspection).

---

## AC-001: Oscillator Implementation
**Traceability:** US-001 (Band-Limited Oscillator with Phase Accumulator)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-001.1 | `Oscillator` struct exists in `src/core/oscillator.rs` with `Waveform` enum (Sine, Saw, Square) | File inspection | `cat src/core/oscillator.rs` |
| AC-001.2 | Phase accumulator uses 64-bit integer with wraparound (no branching in `next_sample`) | Code inspection | Hot path shows `phase = phase.wrapping_add(inc)` |
| AC-001.3 | `set_frequency(hz, sample_rate)` computes phase increment correctly | Unit test | `cargo test oscillator::tests::frequency_accuracy` |
| AC-001.4 | Sine waveform: output amplitude = 1.0, THD < 0.1% at 440 Hz | Unit test + audio analysis | Test log + FFT plot |
| AC-001.5 | Saw waveform: band-limited (polyBLEP or equivalent); aliasing < -60 dB at Nyquist/2 | Unit test + audio analysis | Test log + spectrogram |
| AC-001.6 | Square waveform: derived from saw, 50% duty, same band-limiting | Unit test | `cargo test oscillator::tests::square_waveform` |
| AC-001.7 | Frequency range: MIDI 21 (27.5 Hz) to 108 (4186 Hz) stable, no drift over 10s | Unit test | `cargo test oscillator::tests::midi_range_stability` |
| AC-001.8 | `Copy` + `Clone` implemented; no heap allocations in `next_sample` | Code inspection + `cargo clippy` | Clippy clean on allocation lints |
| AC-001.9 | Phase reset function exists for note-on | Code inspection | `fn reset_phase(&mut self)` |

---

## AC-002: ADSR Envelope Generator
**Traceability:** US-002 (ADSR Envelope Generator with Retrigger Handling)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-002.1 | `Adsr` struct exists in `src/core/envelope.rs` with `Stage` enum (Idle, Attack, Decay, Sustain, Release) | File inspection | `cat src/core/envelope.rs` |
| AC-002.2 | `set_times(attack, decay, sustain, release, sample_rate)` precomputes coefficients | Code inspection | Coefficient calculation uses `1.0 - exp(-1.0 / (time * sr))` |
| AC-002.3 | `note_on()` enters Attack from any stage (including Release) — retrigger works | Unit test | `cargo test envelope::tests::retrigger_handling` |
| AC-002.4 | `note_off()` enters Release from current level/stage | Unit test | `cargo test envelope::tests::note_off_transition` |
| AC-002.5 | Exponential (RC) curves: attack reaches 0.99 in ~4.6×time_const | Unit test + timing | `cargo test envelope::tests::attack_timing` |
| AC-002.6 | Decay reaches sustain_level within tolerance (±1%) | Unit test | `cargo test envelope::tests::decay_accuracy` |
| AC-002.7 | Sustain holds level while note on | Unit test | `cargo test envelope::tests::sustain_hold` |
| AC-002.8 | Release completes: level ≤ 0.001 → returns 0.0, stage = Idle | Unit test | `cargo test envelope::tests::release_completion` |
| AC-002.9 | `is_idle()` returns true only after release complete | Unit test | `cargo test envelope::tests::idle_state` |
| AC-002.10 | Parameter clamping: times ≥ 0.001s, sustain 0.0–1.0, no NaN/Inf | Unit test + code inspection | `cargo test envelope::tests::parameter_clamping` |
| AC-002.11 | Denormal handling: output never stays denormal | Unit test | `cargo test envelope::tests::denormal_flush` |
| AC-002.12 | `Copy` + `Clone`; no allocations in `next_sample` | Code inspection + clippy | Clippy clean |

---

## AC-003: State Variable Filter (Low-Pass)
**Traceability:** US-003 (State Variable Filter Low-Pass)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-003.1 | `Filter` struct exists in `src/core/filter.rs` with SVF low-pass topology | File inspection | `cat src/core/filter.rs` |
| AC-003.2 | `set_cutoff(hz, sample_rate)` clamps to 20 Hz – 20 kHz, computes `f = 2*sin(PI*fc/sr)` | Code inspection + unit test | `cargo test filter::tests::cutoff_clamping` |
| AC-003.3 | `set_resonance(q)` clamps Q to 0.5–20.0, handles stability at high Q | Code inspection + unit test | `cargo test filter::tests::resonance_clamping` |
| AC-003.4 | `process_sample(input)` returns lowpass output; updates bandpass/highpass state | Unit test | `cargo test filter::tests::process_sample` |
| AC-003.5 | Frequency response: -3 dB at cutoff, -12 dB/octave rolloff | Unit test + audio analysis | FFT of impulse response |
| AC-003.6 | Stable at edge cutoffs: 20 Hz and 20 kHz at all sample rates (44.1k–192k) | Unit test | `cargo test filter::tests::stability_edge_cutoffs` |
| AC-003.7 | No self-oscillation below Q=20 at Nyquist/2; controlled at Q=20 | Unit test | `cargo test filter::tests::no_runaway` |
| AC-003.8 | Denormal protection: state variables flushed (add 1e-15 or equivalent) | Code inspection | `lowpass += 1e-15; lowpass -= 1e-15;` or similar |
| AC-003.9 | `Copy` + `Clone`; no allocations in `process_sample` | Code inspection + clippy | Clippy clean |

---

## AC-004: Per-Voice Render Function
**Traceability:** US-004 (Per-Voice Render Function)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-004.1 | `Voice` struct (from Task 004) contains `Oscillator`, `Adsr`, `Filter` fields | File inspection | `cat src/core/voice.rs` |
| AC-004.2 | `Voice::render(&mut self, block: &mut [f32], params: &VoiceParams)` implemented | File inspection | `cat src/core/voice.rs` |
| AC-004.3 | Render chain: osc → filter → adsr → gain (velocity × master_gain) | Code inspection | Loop shows exact order |
| AC-004.4 | Stereo output: writes same value to L and R channels (interleaved) | Code inspection | `block[i*2] = out; block[i*2+1] = out;` |
| AC-004.5 | Velocity scaling: 0.0–1.0 from MIDI velocity / 127.0 | Code inspection | `velocity = midi_vel as f32 / 127.0` |
| AC-004.6 | Master Gain applied from smoothed parameter (Task 003) | Code inspection | `out *= params.master_gain` |
| AC-004.7 | Voice marked inactive when `adsr.is_idle()` after note-off | Code inspection | `if self.adsr.is_idle() { self.active = false; }` |
| AC-004.8 | Denormal flush on final output: `if out.abs() < 1e-15 { out = 0.0; }` | Code inspection | Denormal check in render loop |
| AC-004.9 | Block sizes 1–4096 handled correctly | Unit test | `cargo test voice::tests::variable_block_size` |
| AC-004.10 | Sample rates 44.1k, 48k, 88.2k, 96k, 192k handled correctly | Unit test | `cargo test voice::tests::variable_sample_rate` |
| AC-004.11 | No allocations in render function | Code inspection + clippy | Clippy clean on allocation lints |
| AC-004.12 | Deterministic: same inputs → bit-identical outputs | Unit test | `cargo test voice::tests::deterministic` |

---

## AC-005: Element Configuration & Macro Mapping
**Traceability:** US-005 (Element Configuration Mapping)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-005.1 | `ElementConfig` struct defines: waveform, base cutoff, base resonance, base envelope times | File inspection | `cat src/elements/config.rs` (or `src/core/element_config.rs`) |
| AC-005.2 | Default configs for at least Hydrogen (H) and one other element exist | File inspection | Config values match `docs/elements.md` |
| AC-005.3 | Macro mapping formulas implemented per `docs/elements.md` DSP Parameter Mapping table | Code inspection | Mass→decay/release, Reactivity→cutoff/attack, State→sustain/curve, Radiance→cutoff shift |
| AC-005.4 | `VoiceParams` struct passed to render includes: smoothed macros, master_gain, element_config | File inspection | `struct VoiceParams { master_gain: f32, mass: f32, reactivity: f32, state: f32, radiance: f32, element: ElementConfig }` |
| AC-005.5 | Parameter change queue (Task 003) drains `ElementChanged` events to update voice element config | Code inspection | Processor's `process()` calls `drain_param_queue()` before render |
| AC-005.6 | Element change at note-on only (not mid-note) — config snapshot at note-on | Code inspection | `voice.note_on(..., element_config)` captures config |

---

## AC-006: Real-Time Safety & Numerical Robustness
**Traceability:** US-006 (Real-Time Safety and Numerical Robustness)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-006.1 | Zero allocations in `Voice::render` and all DSP primitives (osc, adsr, filter) | `cargo clippy --all-targets --all-features -- -D clippy::allocation` | Clippy passes |
| AC-006.2 | No `Vec`, `Box`, `String`, `format!`, closures with captures in hot path | Code inspection | `grep -r "Vec::new\|Box::new\|String::new\|format!" src/core/` |
| AC-006.3 | All DSP parameters clamped at boundaries (no NaN/Inf propagation) | Code inspection + unit test | `cargo test core::tests::parameter_clamping` |
| AC-006.4 | Denormal flushing on all DSP outputs (osc, filter, adsr, final) | Code inspection | Explicit flush in each `next_sample`/`process_sample` |
| AC-006.5 | No `unsafe` in DSP core (only in VST3 FFI via nice-plug) | `grep -r unsafe src/core/` | No matches (or documented FFI only) |
| AC-006.6 | `cargo clippy --all-targets --all-features -- -D warnings` passes | Command execution | Clippy output |
| AC-006.7 | `cargo fmt --check` passes | Command execution | fmt output |
| AC-006.8 | Deterministic execution: no `rand`, `Instant`, `SystemTime`, thread-local RNG | Code inspection | `grep -r "rand\|Instant\|SystemTime" src/core/` |

---

## AC-007: Integration with Voice Manager (Task 004)
**Traceability:** US-004, US-005 (Integration)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-007.1 | Voice manager calls `voice.note_on(note, velocity, element_config)` on MIDI note-on | Code inspection | `src/core/voice_manager.rs` |
| AC-007.2 | Voice manager calls `voice.note_off()` on MIDI note-off | Code inspection | `src/core/voice_manager.rs` |
| AC-007.3 | Voice manager calls `voice.render(&mut block, &params)` for each active voice | Code inspection | Render loop in voice manager |
| AC-007.4 | Voice manager sums all active voices into output buffer (stereo) | Code inspection | Accumulation loop |
| AC-007.5 | Voice manager reclaims voice when `voice.is_active() == false` | Code inspection | Voice stealing/reaping logic |
| AC-007.6 | Sustain pedal (CC64) holds notes in Sustain stage (ADSR) | Unit test | `cargo test voice_manager::tests::sustain_pedal` |

---

## AC-008: Performance & Golden-File Test
**Traceability:** Issue Test Plan (Golden-file test, CPU profiling)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-008.1 | Golden-file test: render 1s of middle C (note 60, vel 100) at 48 kHz; RMS within ±5% of reference | Unit test + audio compare | `cargo test voice::tests::golden_file_middle_c` |
| AC-008.2 | CPU profiling: single-voice render cost documented in `docs/perf.md` | Benchmark + doc | `docs/perf.md` shows cycles/sample or % CPU |
| AC-008.3 | Target: < 0.05% CPU per voice at 48 kHz / 256 block (reference: modern desktop CPU) | Benchmark | Criterion.rs or similar benchmark output |

---

## Non-Functional Acceptance Criteria

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| NF-AC-001 | Build: `cargo build --release` passes | Command execution | Build log |
| NF-AC-002 | Clippy: `cargo clippy --all-targets --all-features -- -D warnings` passes | Command execution | Clippy output |
| NF-AC-003 | Format: `cargo fmt --check` passes | Command execution | fmt output |
| NF-AC-004 | Test suite: `cargo test --all` passes (all unit tests) | Command execution | Test log |
| NF-AC-005 | No `unsafe` in `src/core/` (DSP core) | Code inspection | `grep -r unsafe src/core/` |
| NF-AC-006 | Module structure: `src/core/oscillator.rs`, `src/core/envelope.rs`, `src/core/filter.rs`, `src/core/voice.rs` | File inspection | `ls src/core/` |

---

## Definition of Done (Task 005)
All AC-XXX and NF-AC-XXX criteria **must pass** for QA to mark this task as verified. PM acceptance review follows QA verification.

- [ ] All unit tests pass (`cargo test`)
- [ ] Golden-file test passes (RMS within tolerance)
- [ ] CPU profile documented in `docs/perf.md`
- [ ] Clippy clean, fmt clean
- [ ] No allocations in audio thread
- [ ] No NaN/Inf/denormals in output
- [ ] Stable tones for MIDI 21–108
- [ ] Envelope completes release and marks voice inactive
- [ ] Integration with Task 004 voice manager verified
- [ ] Parameter mapping from Task 003 works end-to-end