# Acceptance Criteria — MVP-10: Effects Chain Framework and Core Effects

## Overview
This document defines the testable acceptance criteria for Issue #10. Each criterion is specific, measurable, and verifiable by automated tests or manual inspection.

---

## Functional Acceptance Criteria

### AC-1: Effects Chain Structure
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-1.1 | `EffectChainConfig` has exactly 5 slots (`NUM_SLOTS = 5`) | Unit test: `assert_eq!(NUM_SLOTS, 5)` |
| AC-1.2 | Slot indices match constants: PRE_FILTER=0, POST_FILTER=1, MODULATION=2, SPATIAL=3, MASTER=4 | Unit test: verify constant values |
| AC-1.3 | Each slot can hold one `EffectType` or `None` | Unit test: configure all slots, verify storage |
| AC-1.4 | `EffectChainConfig::default()` initializes all slots to `EffectType::None` | Unit test: default config has all `None` |

### AC-2: Effect Trait Implementation
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-2.1 | All 5 effects (Reverb, Delay, Distortion, Chorus, Filter) implement `Effect` trait | Compile check + unit test: trait object creation |
| AC-2.2 | `process()` signature: `(&mut self, input: &mut [f32], output: &mut [f32], sample_rate: f32)` | Compile check |
| AC-2.3 | `set_parameter(index, value)` accepts normalized 0.0–1.0 values | Unit test: call with 0.0, 0.5, 1.0 |
| AC-2.4 | `get_parameter(index)` returns current parameter value | Unit test: round-trip set/get |
| AC-2.5 | `reset(sample_rate)` clears internal state and updates sample rate | Unit test: process → reset → process = clean |
| AC-2.6 | `name()` returns static effect name string | Unit test: verify names match |

### AC-3: Delay Effect
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-3.1 | Parameter 0: time_ms (1.0–2000.0 ms, log scale) | Unit test: set 0.0→1ms, 1.0→2000ms |
| AC-3.2 | Parameter 1: feedback (0.0–0.95, clamped) | Unit test: set 1.5 → clamps to 0.95 |
| AC-3.3 | Parameter 2: mix (0.0–1.0, clamped) | Unit test: set -0.5 → 0.0, set 1.5 → 1.0 |
| AC-3.4 | Stereo operation: independent L/R delay lines | Unit test: feed L only, verify R silence |
| AC-3.5 | Feedback creates audible repeats that decay | Integration test: impulse → verify decaying echoes |
| AC-3.6 | Max delay time respected (buffer size = max_delay_ms) | Unit test: time > max → clamps to max |
| AC-3.7 | No allocations in `process()` | Miri/check: `process()` is allocation-free |

### AC-4: Reverb Effect
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-4.1 | Parameter 0: decay (0.0–1.0, clamped) | Unit test: set/get round-trip |
| AC-4.2 | Parameter 1: mix (0.0–1.0, clamped) | Unit test: set/get round-trip |
| AC-4.3 | At mix=0.0, output = input (dry) | Unit test: process with mix=0, compare |
| AC-4.4 | At mix=1.0, output = wet signal only | Unit test: process with mix=1, verify wet |
| AC-4.5 | Decay controls tail length (longer decay = longer tail) | Integration test: impulse response measurement |
| AC-4.6 | Stereo processing preserves channel independence | Unit test: L-only input → L-only wet |
| AC-4.7 | No allocations in `process()` | Miri/check: `process()` is allocation-free |

### AC-5: Distortion Effect
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-5.1 | Parameter 0: drive (0.0–1.0 → 1.0–50.0 gain, log scale) | Unit test: set/get round-trip |
| AC-5.2 | Parameter 1: mix (0.0–1.0, clamped) | Unit test: set/get round-trip |
| AC-5.3 | Parameter 2: type (0.0–1.0 → soft clip / hard clip / foldback) | Unit test: set discrete values |
| AC-5.4 | Soft clipping: tanh-style, no harsh aliasing | Integration test: sine → spectrum check |
| AC-5.5 | Output never exceeds ±1.5 (soft clip) or ±1.0 (hard clip) | Unit test: high drive + full scale input |
| AC-5.6 | No allocations in `process()` | Miri/check: `process()` is allocation-free |

### AC-6: Chorus Effect
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-6.1 | Parameter 0: rate (0.0–1.0 → 0.1–5.0 Hz, log scale) | Unit test: set/get round-trip |
| AC-6.2 | Parameter 1: depth (0.0–1.0 → 0.0–5.0 ms modulation) | Unit test: set/get round-trip |
| AC-6.3 | Parameter 2: mix (0.0–1.0, clamped) | Unit test: set/get round-trip |
| AC-6.4 | Parameter 3: voices (1–4, integer) | Unit test: set 0.25→1, 0.5→2, 0.75→3, 1.0→4 |
| AC-6.5 | Creates time-varying pitch modulation | Integration test: static tone → detect pitch wobble |
| AC-6.6 | Stereo widening: L/R modulated out of phase | Unit test: mono in → stereo out with width |
| AC-6.7 | No allocations in `process()` | Miri/check: `process()` is allocation-free |

### AC-7: Filter Effect
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-7.1 | Parameter 0: cutoff (0.0–1.0 → 20Hz–20kHz, log scale) | Unit test: set/get round-trip |
| AC-7.2 | Parameter 1: resonance/Q (0.0–1.0 → 0.5–20.0) | Unit test: set/get round-trip |
| AC-7.3 | Parameter 2: type (0.0–0.33=LP, 0.34–0.66=HP, 0.67–1.0=BP) | Unit test: discrete type selection |
| AC-7.4 | Parameter 3: mix (0.0–1.0, clamped) | Unit test: set/get round-trip |
| AC-7.5 | LP: attenuates above cutoff, passes below | Integration test: noise → FFT verify slope |
| AC-7.6 | HP: attenuates below cutoff, passes above | Integration test: noise → FFT verify slope |
| AC-7.7 | BP: passes band around cutoff | Integration test: noise → FFT verify band |
| AC-7.8 | Resonance peaks at cutoff without runaway | Unit test: high Q + sweep → no NaN/Inf |
| AC-7.9 | No allocations in `process()` | Miri/check: `process()` is allocation-free |

### AC-8: Effects Processor
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-8.1 | `EffectsProcessor::new(config, sample_rate)` instantiates effects for non-None slots | Unit test: config with 3 effects → 3 instantiated |
| AC-8.2 | `process()` passes audio through slots in order (0→4) | Unit test: marked signals per slot → verify order |
| AC-8.3 | `set_bypass(true)` copies input to output unchanged | Unit test: bypass → compare in/out |
| AC-8.4 | Per-slot bypass via config (slot = None) | Unit test: slot=None → skipped |
| AC-8.5 | `set_parameter(slot, param, value)` delegates to effect | Unit test: set param → verify effect internal state |
| AC-8.6 | `set_sample_rate()` resets all effects | Unit test: change SR → all effects report new SR |
| AC-8.7 | No allocations in `process()` (reuses temp buffer) | Miri/check: `process()` is allocation-free |

### AC-9: Default Chain Loading from ElementSpec
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-9.1 | Function `build_chain_from_spec(spec: &ElementSpec) -> EffectChainConfig` exists | Compile check + unit test |
| AC-9.2 | Parses "Reverb" → `EffectType::Reverb` in SPATIAL slot | Unit test: Hydrogen spec → Reverb in slot 3 |
| AC-9.3 | Parses "Delay" → `EffectType::Delay` in MODULATION or SPATIAL | Unit test: Neon spec → Delay in slot 2 |
| AC-9.5 | Parses "Distortion" → `EffectType::Distortion` in PRE_FILTER | Unit test: Fluorine spec → Distortion in slot 0 |
| AC-9.6 | Parses "Chorus" → `EffectType::Chorus` in MODULATION | Unit test: Cobalt spec → Chorus in slot 2 |
| AC-9.7 | Parses "Filter"/"High-pass"/"Low-pass" → `EffectType::Filter` in PRE/POST_FILTER | Unit test: Hydrogen spec → Filter in slot 0 |
| AC-9.8 | Parses "Shimmer reverb" → Reverb with shimmer params in SPATIAL | Unit test: Chromium spec → Reverb in slot 3 |
| AC-9.9 | Parses "Plate reverb" → Reverb with plate params in SPATIAL | Unit test: Lithium spec → Reverb in slot 3 |
| AC-9.10 | Parses "Convolution reverb" → Reverb with long decay in SPATIAL | Unit test: Titanium spec → Reverb in slot 3 |
| AC-9.11 | Parses "Tape saturation" → Distortion with soft clip in PRE_FILTER | Unit test: Potassium spec → Distortion in slot 0 |
| AC-9.12 | Parses "Spring reverb" → Reverb with spring params in SPATIAL | Unit test: Sodium spec → Reverb in slot 3 |
| AC-9.13 | Parses "Bitcrush" → `EffectType::Bitcrusher` in POST_FILTER | Unit test: Boron spec → Bitcrusher in slot 1 |
| AC-9.14 | Parses "Ring mod" → `EffectType::RingModulator` in MODULATION | Unit test: Chlorine spec → RingMod in slot 2 |
| AC-9.15 | Parses "Phaser" → `EffectType::Phaser` in MODULATION | Unit test: Oxygen spec → Phaser in slot 2 |
| AC-9.16 | Parses "Flanger" → `EffectType::Flanger` in MODULATION | Unit test: Aluminium spec → Flanger in slot 2 |
| AC-9.17 | Parses "Granular" → `EffectType::None` (placeholder, logged) | Unit test: Technetium spec → logs warning |
| AC-9.18 | Parses "Saturation" → Distortion with soft clip in PRE_FILTER | Unit test: Carbon spec → Distortion in slot 0 |
| AC-9.19 | Multiple effects in string populate sequential slots | Unit test: "Chorus, delay" → slot 2=Chorus, slot 3=Delay |
| AC-9.20 | Unknown terms logged as warning, don't crash | Unit test: "UnknownFX" → warning, chain loads others |

### AC-10: Radiance Macro Routing
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-10.1 | `MacroRouting::radiance_targets` array has 4 entries (slot, param_index) | Unit test: verify array size |
| AC-10.2 | Radiance value 0.0 → all targeted mix params = 0.0 | Integration test: set radiance=0 → check effect mixes |
| AC-10.3 | Radiance value 1.0 → all targeted mix params = 1.0 (or effect-specific max) | Integration test: set radiance=1 → check effect mixes |
| AC-10.4 | Radiance 0.5 → linear interpolation of mix params | Integration test: set radiance=0.5 → check mid values |
| AC-10.5 | Non-targeted effects (distortion, filter) unaffected by Radiance | Integration test: radiance sweep → distortion drive unchanged |
| AC-10.6 | Per-element routing configurable (different targets per element) | Unit test: Hydrogen vs Iron have different radiance_targets |

---

## Non-Functional Acceptance Criteria

### AC-11: Performance
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-11.1 | Worst-case chain (5 effects) CPU < 5% of block time at 48kHz/256 samples | Profiling: `cargo bench` or manual profiling |
| AC-11.2 | Zero allocations in `process()` for any chain configuration | Miri: `cargo miri test` on process path |
| AC-11.3 | Delay lines pre-allocated at max size (2000ms @ 48kHz = 96k samples × 2ch) | Code review: `Delay::new()` allocates once |
| AC-11.4 | Reverb/Chorus buffers pre-allocated, no growth | Code review: fixed-size buffers |

### AC-12: Thread Safety / Stability
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-12.1 | No NaN/Inf output for any valid input + parameter combination | Fuzz test: random params + audio → check output |
| AC-12.2 | Delay feedback clamped ≤ 0.95 prevents runaway | Unit test: feedback=1.0 → internal=0.95 |
| AC-12.3 | Filter resonance clamped ≤ 20.0 prevents self-oscillation blowup | Unit test: resonance=1.0 → internal=20.0 |
| AC-12.4 | Denormal protection (flush-to-zero or bias) on all feedback paths | Code review: `process()` uses `f32::min/max` or explicit check |
| AC-12.5 | Sample rate change doesn't crash or corrupt state | Integration test: process → change SR → process |
| AC-12.6 | Effects state owned by plugin instance, not shared across threads | Code review: `EffectsProcessor` is `!Sync` or properly guarded |

---

## Integration Acceptance Criteria

### AC-13: Element Selection Flow
| ID | Criterion | Verification Method |
|----|-----------|---------------------|
| AC-13.1 | Selecting element in UI calls `build_chain_from_spec()` | Integration test: UI element select → chain updated |
| AC-13.2 | Chain parameters reflect element's signature FX | Visual/manual: load Hydrogen → see Reverb+Filter |
| AC-13.3 | Radiance macro knob maps to chain's radiance_targets | Manual: turn Radiance → hear wet/dry change |
| AC-13.4 | Switching elements replaces chain cleanly (no audio glitch) | Manual: rapid element switching → no clicks |

---

## Traceability Matrix

| Issue Requirement | Acceptance Criteria |
|-------------------|---------------------|
| FxChain with ordered slots and bypass per slot | AC-1.1–1.4, AC-8.2–8.4 |
| Effect traits and implementations (simple versions) | AC-2.1–2.6, AC-3–7 |
| Default routing from ElementSpec signature FX | AC-9.1–9.20 |
| Wet/dry mix controlled by Radiance macro | AC-10.1–10.6 |
| Chain processes audio without NaN/Inf | AC-12.1 |
| Bypass toggles work per slot | AC-8.3–8.4 |
| Default chain loads per selected element | AC-13.1–13.4 |
| Pre-allocate delay lines and buffers | AC-11.3–11.4 |
| Avoid allocations in process | AC-3.7, 4.7, 5.6, 6.7, 7.9, 8.7, 11.2 |
| FX state owned by plugin instance; audio thread only | AC-12.6 |
| Clamp feedback/decay to stable ranges | AC-3.2, 12.2, 12.3 |

---

## Definition of Done Reference
See `templates/definition-of-done.md` for project-wide completion criteria including:
- All unit tests pass
- Integration tests pass
- No clippy warnings
- Code formatted with rustfmt
- Documentation updated
- Performance budget met