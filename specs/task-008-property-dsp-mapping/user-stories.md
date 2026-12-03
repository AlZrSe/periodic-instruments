# Task 008: Property-to-DSP Mapping and Default Patches — User Stories

**Source Issue:** #8 (MVP-08: Property-to-DSP mapping and default patches)  
**Status:** GROOMED — Ready for SWE Implementation  
**Dependencies:** Task 005 (Core DSP Voice Engine — DONE ✅), Task 007 (Element Data — DONE ✅), Task 003 (Parameter System — DONE ✅)

---

## User Stories

### US-001: Property-to-DSP Mapping Functions
**As a** sound designer  
**I want** each chemical property (atomic mass, electronegativity, reactivity, radioactivity, magnetism, emission color, valence) to map to specific DSP parameters  
**So that** every element has a unique, chemically-informed sonic identity

**Details:**
- Mapping functions must be deterministic and pure (no random state)
- Atomic mass → decay length, low-end weight, sub amount, density (octave-constrained pitch mapping)
- Electronegativity → filter brightness/aggression, attack speed
- Reactivity → envelope speed, probability of random modulation
- Radioactivity → granular processing, random LFO, pitch instability
- Magnetism → resonance, pitch glide, harmonic "attraction"
- Emission color → formant/spectral shift (green=upper-mid, red=low-mid, blue=high airy, pink=soft shimmer)
- Valence → harmonic count / layer count

### US-002: ElementSpec Data Structure
**As a** developer  
**I want** an `ElementSpec` struct containing all 94 elements' property data (populated from `docs/elements.md`)  
**So that** the factory can generate patches from authoritative chemical data

**Details:**
- `ElementSpec` includes: atomic_number, symbol, name, atomic_mass, electronegativity, density, category, state, group, period, block, valence, magnetism_flags, emission_color, radioactivity_level, synthesis_type, signature_fx_chain
- Data aligned with `docs/elements.md` roster (H=1 through Pu=94)
- Actinides only in f-block (not duplicated in groups 4–7)
- Hydrogen has dual-mode flag (alkali-like / halogen-like)
- Immutable after creation; shared via `Arc<ElementSpec>`

### US-003: ElementPatch Factory
**As a** plugin user  
**I want** a factory function that produces an `ElementPatch` from `ElementSpec` + macro knob values  
**So that** selecting an element yields a playable, musical default sound

**Details:**
- `ElementPatch` contains: oscillator config (waveform, pitch_offset), filter config (base_cutoff, base_resonance), envelope config (attack, decay, sustain, release), FX chain config, macro modulation ranges
- Factory applies property→DSP mappings to convert `ElementSpec` → `ElementPatch`
- Octave-constrained pitch mapping keeps all elements in musical range (MIDI 21–108)
- Patches generated at init time, cached in registry (`Arc<ElementPatch>`)
- Deterministic: same inputs → same patch

### US-004: Macro Knob Modulation
**As a** performer  
**I want** the four macro knobs (Mass, Reactivity, State, Radiance) to modulate the mapped DSP parameters per element  
**So that** I can shape each element's sound in musically meaningful ways

**Details:**
- Mass macro modulates: decay/release times, sub gain, filter weight
- Reactivity macro modulates: attack time, filter cutoff, modulation probability
- State macro modulates: sustain level, envelope curvature
- Radiance macro modulates: filter cutoff shift, harmonic content, spectral tilt
- Modulation is additive/multiplicative on top of base patch values
- All modulated values clamped to safe DSP ranges

### US-005: Per-Element Default Patch Audition
**As a** user browsing elements  
**I want** each element to have a musically valid default patch at macro positions 0.5  
**So that** I can audition elements without manual tweaking

**Details:**
- Default macros = (0.5, 0.5, 0.5, 0.5) for all elements
- No element produces silence, NaN, Inf, or excessive DC offset
- Patch is playable across MIDI 21–108
- Element identity recognizable per `docs/elements.md` description

### US-006: Documentation Sync
**As a** maintainer  
**I want** the property→DSP mapping tables in `docs/elements.md` to stay in sync with code  
**So that** sound design intent and implementation never drift

**Details:**
- Mapping tables in `docs/elements.md` are the source of truth
- Code comments reference `docs/elements.md` sections
- Any mapping change updates both code and docs
- Automated test verifies mapping consistency (optional stretch)

---

## Non-Functional Requirements

- **Performance:** Patch generation at init only (< 5ms for all 94 elements); zero allocations in audio thread
- **Thread Safety:** `ElementSpec` and `ElementPatch` immutable after creation; shared via `Arc`; no locks in audio thread
- **Determinism:** Same inputs always produce identical patches; no RNG in patch generation
- **Validation:** All mapped values clamped to safe ranges; unit tests verify no NaN/Inf
