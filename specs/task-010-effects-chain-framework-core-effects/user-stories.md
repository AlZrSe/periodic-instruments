# User Stories — Task 010: Effects chain framework and core effects

**Source issue:** #10 (`MVP-10`)
**Status:** GROOMED
**Labels:** `mvp`
**Code today:** `src/fx/mod.rs` already defines `chain::{EffectType, EffectChainConfig, MacroRouting, NUM_SLOTS}`, the `effects::Effect` trait, a working `Delay`, a placeholder `Reverb`, and `processor::EffectsProcessor`.

## Context

The FX module is a skeleton: the chain has five fixed slots (`PRE_FILTER`, `POST_FILTER`, `MODULATION`, `SPATIAL`, `MASTER`), but only `Delay` is implemented, `Reverb` is a mix-only placeholder, and `EffectsProcessor::process()` allocates a `Vec` per block (`src/fx/mod.rs:264`), which violates the audio-thread rule in AGENTS.md. Nothing connects `ElementSpec::signature_fx` to a default chain yet.

## User Stories

### US-010-001: A real `Effect` trait and the five core effects
**As a** DSP developer
**I want** `Reverb`, `Delay`, `Distortion`, `Chorus` and `Filter` implemented behind the existing `Effect` trait
**So that** every element's signature chain is made of real processors, not placeholders.

**Details:**
- Keep the existing trait contract (`process`, `set_parameter`, `get_parameter`, `reset`, `name`) and the `Send + Sync` bound.
- `Reverb`: a proper algorithmic reverb (e.g. Schroeder/Freeverb-style comb + allpass network) with decay, damping, mix; not the current dry-mix placeholder.
- `Delay`: keep the existing implementation, but define wet/dry semantics (currently `output = input + delayed * mix`, which can exceed unity gain).
- `Distortion`: drive, tone, mix; soft clip (tanh) plus optional hard clip.
- `Chorus`: modulated short delay, depth/rate/mix, stereo.
- `Filter`: biquad low-pass/high-pass/band-pass with cutoff, resonance.
- Every effect clamps its parameters to stable ranges; feedback/decay must never run away.
- `EffectType` stays the public enum; add a factory `EffectType -> Option<Box<dyn Effect>>`.

### US-010-002: Ordered chain with per-slot bypass
**As a** producer
**I want** the five slots processed in order with an independent bypass per slot
**So that** I can disable one effect without losing its settings or changing the order.

**Details:**
- Add `bypass: [bool; NUM_SLOTS]` to `EffectChainConfig` (or an equivalent per-slot flag).
- Bypassed slot must be bit-exact passthrough (no wet tail, no state advance is acceptable but must be specified).
- Chain output for an enabled slot feeds the next slot in slot order.

### US-010-003: Default routing from `ElementSpec::signature_fx`
**As a** musician
**I want** selecting an element to load its documented signature FX chain
**So that** each of the 94 elements sounds like its roster entry.

**Details:**
- Map the `signature_fx` text of each element (`docs/elements.md`) to a `EffectType` per slot. The roster uses a small vocabulary: shimmer/plate/spring/convolution/long reverb tails, delay, chorus, distortion, saturation, filter sweep, low-pass, high-pass, bitcrush, ring mod, phaser, flanger, tremolo, sub bass, stereo widener.
- The mapping must be data-driven (a table), total for all 94 elements, and tested: every element gets a deterministic chain.
- Unknown FX words must fall back to a documented default, not panic.

### US-010-004: Radiance macro controls wet/dry mix
**As a** musician
**I want** the Radiance macro to control the overall wet/dry balance of the chain
**So that** the "glow" macro has an audible, musical effect.

**Details:**
- Radiance `0.0` = mostly dry, `1.0` = fully wet (monotonic, documented curve).
- Per-slot macro routing (`MacroRouting`) can target specific effect parameters; the global wet/dry is applied at the chain level.

### US-010-005: Allocation-free processing
**As a** plugin architect
**I want** `EffectsProcessor::process()` to be allocation-free
**So that** the audio thread never touches the heap.

**Details:**
- Remove `let mut temp_buffer = vec![0.0f32; output.len()]` from `process()`; pre-allocate scratch at construction for `MAX_BLOCK_SIZE`.
- Delay lines pre-allocated at construction.
- No `Box::new` during processing.

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Stability | No NaN/Inf for silence, impulse, white noise, or full-scale square input on every effect. |
| Determinism | Same input + same params ⇒ same output. |
| CPU | Worst-case 5-slot chain measured with the #16 harness; budget recorded. |
| Thread safety | FX state owned by the plugin instance; audio thread only. |
| Sample rates | 44.1/48/88.2/96 kHz; `reset(sample_rate)` resizes nothing (pre-allocated max). |

## Out of Scope

- New synthesis engines.
- UI FX editor beyond exposing bypass/mix (the VSTGUI editor wiring is a follow-up if needed).
- Preset storage of FX settings (covered by #15).

## Dependencies

- Depends on #8 (property→DSP mapping, done), #9 (engine selection, done).
- Blocks #11, #16, #17.

## Definition of Ready (for SWE)

- [ ] This spec is approved.
- [ ] Wet/dry semantics for each effect are agreed.
- [ ] Scratch-buffer size limit (`MAX_BLOCK_SIZE`) confirmed against the host buffer config.
