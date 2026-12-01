# User Stories — Task 005: Core DSP Voice Engine (Oscillator, ADSR, Filter)

## Context
This task implements the fundamental DSP primitives that all synthesis engines will use: a band-limited oscillator (sine/saw/square), an ADSR envelope generator with retrigger handling, and a State Variable Filter (SVF) low-pass. The per-voice render function combines these as osc → filter → amp envelope. This is the sound generation foundation for all 94 elements.

Dependencies: Task 003 (Parameter System — provides smoothed Master Gain, macro knobs, element selector) and Task 004 (Voice Manager — provides voice allocation, note on/off, sustain pedal, up to 64 voices).

---

## User Stories

### US-001: Band-Limited Oscillator with Phase Accumulator
**As a** DSP developer  
**I want** an `Oscillator` struct with a phase accumulator supporting sine, saw, and square waveforms  
**So that** I can generate alias-free tones across the full MIDI range (notes 21–108) for any element

**Details:**
- Phase accumulator: 32-bit or 64-bit unsigned integer with wraparound (no branching in hot path)
- Waveform selection via enum: `Sine`, `Saw`, `Square`
- Frequency set via `set_frequency(hz: f32, sample_rate: f32)` — computes phase increment
- `next_sample() -> f32` advances phase and returns waveform value
- Sine: use fast `sinf` or polynomial approximation; avoid `std::f32::consts::TAU` per sample
- Saw: band-limited via BLIT/BLEP or minBLEP; or simple phase-wrap with `2.0 * (phase - 0.5)` + optional polyBLEP for anti-aliasing
- Square: derived from saw (pulse width 50%) with same band-limiting
- No allocations; `Copy` + `Clone` for voice state storage
- Frequency range: MIDI note 21 (A0 ≈ 27.5 Hz) to 108 (C8 ≈ 4186 Hz) — stable, no drift
- Phase reset on note-on (handled by voice render, not oscillator itself)

---

### US-002: ADSR Envelope Generator with Retrigger Handling
**As a** DSP developer  
**I want** an `Adsr` struct with attack, decay, sustain, release stages and proper retrigger behavior  
**So that** each voice has a correct amplitude contour that completes release and marks the voice inactive

**Details:**
- Stages: `Idle`, `Attack`, `Decay`, `Sustain`, `Release`
- Parameters (all in seconds, set via `set_times(attack, decay, sustain_level, release, sample_rate)`):
  - Attack: 0.001–10.0 s (time to reach 1.0 from 0.0)
  - Decay: 0.001–10.0 s (time to reach sustain_level from 1.0)
  - Sustain: 0.0–1.0 (level held while note is on)
  - Release: 0.001–30.0 s (time to reach 0.0 from current level)
- `note_on()` → enters Attack (retriggers from any stage including Release)
- `note_off()` → enters Release from current stage/level
- `next_sample() -> f32` returns current envelope value and advances stage
- Exponential (RC-style) curves for natural sound: `level += (target - level) * coeff`
- Coefficients precomputed per sample rate: `coeff = 1.0 - exp(-1.0 / (time * sample_rate))`
- Release completion: when level ≤ 0.001 (≈ -60 dB), return 0.0 and set stage = `Idle`
- Voice manager checks `is_idle()` to reclaim voice
- No NaN/Inf: clamp all inputs, handle denormals in output
- Sample-accurate timing; block processing OK (process N samples in loop)

---

### US-003: State Variable Filter (SVF) Low-Pass
**As a** DSP developer  
**I want** a `Filter` struct implementing a 2-pole State Variable Filter low-pass with cutoff and resonance  
**So that** each voice can have dynamic timbral control via the Reactivity/State macros

**Details:**
- SVF topology: Chamberlin or Hal Chamberlin style; stable at all cutoffs
- Parameters: `set_cutoff(hz: f32, sample_rate: f32)`, `set_resonance(q: f32)` (Q = 0.5–20.0)
- Cutoff range: 20 Hz – 20 kHz (clamped); maps from macro 0.0–1.0 via exponential curve
- Resonance range: 0.5 (no resonance) to 20.0 (self-oscillation near Nyquist); clamp to safe max
- `process_sample(input: f32) -> f32` — single sample, allocation-free
- Internal state: `lowpass`, `bandpass`, `highpass` (only lowpass output used for MVP)
- Denormal protection: add tiny DC offset (1e-15) or flush-to-zero via `f32::MAX` trick
- Coefficient update: `f = 2.0 * sin(PI * cutoff / sample_rate)`, `q = resonance`
- Stability: if `f >= 2.0` clamp; if `q` too high for given `f`, dampen
- No allocations; `Copy` + `Clone` for voice state

---

### US-004: Per-Voice Render Function (Osc → Filter → Amp)
**As a** DSP developer  
**I want** a `Voice::render(block: &mut [f32], params: &VoiceParams)` function that chains oscillator → filter → ADSR  
**So that** the voice manager can render each active voice into the output buffer

**Details:**
- `Voice` struct (from Task 004) holds: `Oscillator`, `Adsr`, `Filter`, `note: u8`, `velocity: f32`
- `VoiceParams` (passed per block from processor): smoothed Master Gain, macro values (Mass, Reactivity, State, Radiance), current element config (waveform, filter settings, envelope times)
- Render loop (per sample):
  1. `osc.next_sample()` → raw oscillator output
  2. `filter.process_sample(osc_out)` → filtered signal
  3. `adsr.next_sample()` → envelope value
  4. `out = filtered * envelope * velocity * master_gain`
  5. Write to output buffer (stereo: duplicate to L/R)
- Denormal flush on final output: `if out.abs() < 1e-15 { out = 0.0; }`
- Block size: 1–4096 samples (DAW-dependent)
- Sample rate: from `setupProcessing` (44.1k, 48k, 88.2k, 96k, 192k)
- Voice marked inactive when `adsr.is_idle()` after note-off
- No allocations, no locks, deterministic execution time

---

### US-005: Element Configuration Mapping (Macros → DSP Params)
**As a** sound designer  
**I want** each element (H–Pu) to define its base oscillator waveform, filter type, and envelope character  
**So that** selecting an element instantly configures the voice engine for that element's sound

**Details:**
- Element config (from `docs/elements.md` and future Task 006/007) provides:
  - Base waveform: `Sine` | `Saw` | `Square`
  - Filter type: `LowPass` (MVP only; others later)
  - Base envelope times: attack, decay, sustain, release (seconds)
  - Base cutoff frequency (Hz) and resonance (Q)
- Macro knobs (Mass, Reactivity, State, Radiance) modulate base values:
  - **Mass** (atomic mass → decay length, low-end weight): scales decay/release time, adds sub gain
  - **Reactivity** (electronegativity → filter brightness, attack speed): scales attack time, filter cutoff
  - **State** (physical state → envelope character): scales sustain level, envelope curvature
  - **Radiance** (emission color → spectral shift): shifts filter cutoff, adds harmonic content
- Mapping formulas defined in `docs/elements.md` (DSP Parameter Mapping table)
- Per-element config loaded when `ElementChanged` event received from parameter queue (Task 003)
- Voice reads current element config at note-on; macros smoothed per block

---

### US-006: Real-Time Safety and Numerical Robustness
**As a** plugin developer  
**I want** the DSP engine to be allocation-free, lock-free, and free of NaN/Inf/denormals  
**So that** it runs reliably on the audio thread in any DAW at any buffer size/sample rate

**Details:**
- Zero heap allocations in `Voice::render` and all DSP primitives
- No `Vec`, `Box`, `String`, `format!`, or closures capturing allocations in hot path
- All parameters clamped at boundaries (filter cutoff, resonance, envelope times, gain)
- Denormal flushing: explicit check `if x.abs() < 1e-15 { x = 0.0; }` or `x = x + 1e-15 - 1e-15`
- No `unsafe` except VST3 FFI boundaries (handled by nice-plug)
- `cargo clippy --all-targets --all-features -- -D warnings` passes
- Deterministic: same inputs → same outputs (no random, no system time)
- Profile: single-voice CPU cost documented in `docs/perf.md`

---

## Non-Functional Requirements

| Requirement | Detail |
|-------------|--------|
| **Real-time safety** | Zero allocations in render path; no locks; precomputed coefficients |
| **Thread safety** | Voice state is thread-local (per voice); params read via smoothed values from Task 003 |
| **MIDI range** | Stable tones for notes 21–108 (A0–C8) at all supported sample rates |
| **Polyphony** | Up to 64 voices (Task 004); each voice independent DSP state |
| **Parameter mapping** | Macros → DSP via formulas in `docs/elements.md`; element config selects base values |
| **Performance** | Single-voice render < 0.05% CPU at 48 kHz / 256 block (target) |
| **Build** | `cargo build --release` passes; clippy clean; fmt clean |

---

## Dependencies
- **Task 003 (DONE ✅)**: Parameter system with 6 smoothed params, lock-free change queue, element selector
- **Task 004 (DONE ✅)**: Voice manager with 64 voices, note on/off, sustain, stealing
- **Blocks**: Task 006 (Element Definitions & Factory), Task 007 (Subtractive Engine), Task 008 (FX Chain), Task 009 (UI)

---

## Out of Scope for This Task
- Per-element sound definitions (Task 006)
- Additional synthesis engines: FM, wavetable, granular, physical modeling (later tasks)
- Effects chain (Task 008)
- UI controls for DSP parameters (Task 009)
- Preset browser / factory presets (Task 009)
- MPE per-voice parameter extensions (Task 010)
- Resource loading (samples, wavetables, IRs) (Task 011+)

---

## Definition of Ready (for SWE)
- [ ] This spec is reviewed and approved
- [ ] Task 003 and 004 code reviewed (ACs verified)
- [ ] `docs/elements.md` DSP Parameter Mapping table reviewed for macro→DSP formulas
- [ ] Target sample rates and block sizes confirmed for coefficient precomputation
- [ ] Performance budget allocated (CPU % per voice)