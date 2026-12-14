# User Stories — MVP-10: Effects Chain Framework and Core Effects

## Overview
As a sound designer and musician using the Periodic Instruments VST3 plugin, I want a robust effects chain framework with a minimal set of core effects so that each of the 94 elements can have its signature sound shaped by default effects routing, with macro control over the wet/dry mix.

---

## User Stories

### US-10.1: Effects Chain Framework
**As a** plugin developer  
**I want** an `FxChain` with ordered slots and per-slot bypass  
**So that** I can build flexible, reorderable effects chains for each element's signature sound

**Details:**
- The chain should support a fixed number of slots (5 slots: PRE_FILTER, POST_FILTER, MODULATION, SPATIAL, MASTER)
- Each slot must have an independent bypass toggle
- Effects should process in slot order (slot 0 → slot 4)
- The chain must be allocation-free on the audio thread

### US-10.2: Core Effect Implementations
**As a** plugin developer  
**I want** simple but functional implementations of Reverb, Delay, Distortion, Chorus, and Filter effects  
**So that** I can populate the signature FX chains defined in `docs/elements.md`

**Details:**
- **Reverb**: Basic algorithmic reverb with decay and mix controls
- **Delay**: Stereo delay with time, feedback, and mix controls
- **Distortion**: Soft clipping / waveshaping with drive and mix controls
- **Chorus**: Modulated delay lines for widening with rate, depth, and mix controls
- **Filter**: Multi-mode filter (LP/HP/BP) with cutoff, resonance, and mix controls
- All effects must implement the `Effect` trait from `src/fx/mod.rs`
- All parameters must be clamped to stable ranges

### US-10.3: Default Routing from ElementSpec
**As a** sound designer  
**I want** each element's `signature_fx` string from `docs/elements.md` to automatically populate the default effects chain  
**So that** selecting an element loads its intended sound without manual setup

**Details:**
- Parse the `signature_fx` string (e.g., "Shimmer reverb, high-pass", "Chorus, delay", "Distortion, convolution reverb")
- Map descriptive terms to concrete `EffectType` enum values
- Load the configured chain into `EffectsProcessor` when an element is selected
- Support up to 5 effects (one per slot) with sensible slot assignment

### US-10.4: Radiance Macro Controls Wet/Dry Mix
**As a** musician  
**I want** the Radiance macro knob to control the overall wet/dry mix of the effects chain  
**So that** I can dial in the right amount of "glow" for each element's character

**Details:**
- Radiance macro (0.0–1.0) maps to the mix parameter of spatial/modulation effects
- At 0.0: completely dry (bypassed chain)
- At 1.0: fully wet (maximum effect)
- The mapping should be per-element configurable via `MacroRouting` in `EffectChainConfig`
- Non-spatial effects (distortion, filter) should not be affected by Radiance

### US-10.5: Audio Thread Safety and Stability
**As a** plugin user  
**I want** the effects chain to process audio without producing NaN, Inf, or runaway feedback  
**So that** my DAW doesn't crash or produce digital noise

**Details:**
- All delay lines and buffers pre-allocated at initialization
- Zero allocations in the `process()` path
- Feedback parameters clamped to safe maximums (e.g., delay feedback ≤ 0.95)
- Denormal protection where needed
- Graceful handling of sample rate changes

---

## Acceptance Scenarios

| Scenario | Given | When | Then |
|----------|-------|------|------|
| S1 | Plugin loaded, Hydrogen (Z=1) selected | Chain initializes | Chain has "Shimmer reverb" in SPATIAL slot, "High-pass filter" in PRE_FILTER slot |
| S2 | Plugin loaded, Iron (Z=26) selected | Chain initializes | Chain has "Distortion" in PRE_FILTER, "Convolution reverb" in SPATIAL |
| S3 | Radiance macro at 0.0 | Audio passes through chain | Output equals input (fully dry) |
| S4 | Radiance macro at 1.0 | Audio passes through chain | Spatial effects at full mix |
| S5 | Bypass toggled on slot 2 | Audio processes | Slot 2 effect is skipped, others process normally |
| S6 | Rapid parameter changes | Audio processes | No NaN/Inf, no clicks/pops |
| S7 | Sample rate changes | `set_sample_rate()` called | All effects reset buffers, continue processing |

---

## Related Documentation
- `docs/elements.md` — Source of truth for `signature_fx` strings (column: "Signature FX")
- `src/elements/spec.rs` — `ElementSpec` struct with `signature_fx` field
- `src/elements/data.rs` — All 94 element definitions with their signature FX
- `src/fx/mod.rs` — Existing effect trait, chain config, and processor skeleton
- `templates/definition-of-done.md` — Project-wide completion criteria