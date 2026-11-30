# Parameter → DSP Mapping Documentation

This document describes how the 6 plugin parameters map to the DSP engine, linking to the element definitions in [`docs/elements.md`](../docs/elements.md).

## Parameter Overview

| Index | Parameter | Type | Range (Normalized) | Plain Range | Default | Description |
|-------|-----------|------|-------------------|-------------|---------|-------------|
| 0 | Master Gain | FloatParam | 0.0 – 1.0 | 0.0 – 2.0 (linear gain) | 1.0 (0 dB) | Global output gain |
| 1 | Element Selector | EnumParam (Element) | 0.0 – 1.0 | 1 – 94 (atomic number) | 1 (Hydrogen) | Selects active element |
| 2 | Mass | FloatParam | 0.0 – 1.0 | 0.0 – 1.0 | 0.5 | Macro: atomic mass influence |
| 3 | Reactivity | FloatParam | 0.0 – 1.0 | 0.0 – 1.0 | 0.5 | Macro: chemical reactivity influence |
| 4 | State | FloatParam | 0.0 – 1.0 | 0.0 – 1.0 | 0.5 | Macro: physical state influence |
| 5 | Radiance | FloatParam | 0.0 – 1.0 | 0.0 – 1.0 | 0.5 | Macro: emission color/radiance influence |

All parameters are **automatable** and support **sample-accurate ramping** (via nice-plug's parameter smoothing).

---

## Master Gain (Index 0)

**DSP Target:** Final output gain stage (post-DSP, pre-output)

**Mapping:** `output_gain = smoothed_master_gain` where `smoothed_master_gain` is the one-pole smoothed value of the linear gain (0.0–2.0).

**Smoothing:** 10ms time constant (one-pole low-pass)

**Musical Purpose:** Prevents zipper noise during gain automation; acts as global output level control.

---

## Element Selector (Index 1)

**DSP Target:** Element factory / voice allocation / synthesis engine selection

**Mapping:** Direct atomic number (1–94) → `Element` enum → element-specific DSP configuration

**No Smoothing:** Discrete parameter — immediate switch on block boundary

**Element Definitions:** See [`docs/elements.md`](../docs/elements.md) for all 94 elements grouped by IUPAC group.

**DSP Behavior Per Element:**
- Each element has a unique synthesis engine configuration
- The Element Selector chooses which engine's parameters are active
- Voice manager allocates voices using the selected element's configuration
- Signature FX chain is determined by the element (see elements.md)

**Groups and DSP Families:**
| Group | Elements | DSP Family Resemblance |
|-------|----------|------------------------|
| 1 (Alkali) | H, Li, Na, K, Rb, Cs, Fr | Bright, plucky, fast transients |
| 2 (Alkaline Earth) | Be, Mg, Ca, Sr, Ba, Ra | Percussive, mallet-like |
| 3 (Sc/Y + Lanthanides) | Sc, Y, La–Lu | Rare-earth pads, formants |
| 3 (Actinides) | Ac–Pu | Heavy, radioactive, granular |
| 4 (Ti) | Ti, Zr, Hf | Hard metallic clangs |
| 5 (V) | V, Nb, Ta | Hard metallic, increasing density |
| 6 (Cr) | Cr, Mo, W | Bright metallic rings |
| 7 (Mn) | Mn, Tc, Re | Dry brittle to radioactive |
| 8–10 (Fe/Co/Ni) | Fe–Pt | Heavy to precious metals |
| 11 (Coinage) | Cu, Ag, Au | Warm-to-bright conductive |
| 12 (Zn) | Zn, Cd, Hg | Soft-to-liquid metals |
| 13 (B) | B–Tl | Glassy-to-metallic pads |
| 14 (C) | C–Pb | Organic to heavy bass |
| 15 (N) | N–Bi | Glowing organic to dark |
| 16 (Chalcogens) | O–Po | Breath/air to gritty |
| 17 (Halogens) | F–At | Sharp, biting, reactive |
| 18 (Noble Gases) | He–Rn | Inert, glowing, airy |

---

## Mass (Index 2)

**DSP Targets (per element):**

| Property | DSP Mapping |
|----------|-------------|
| **Decay length** | Higher mass → longer decay/release times |
| **Low-end weight** | Higher mass → more sub-bass content, lower fundamental emphasis |
| **Sub amount** | Higher mass → increased sub-oscillator level |
| **Density** | Higher mass → tighter harmonic spacing, "heavier" timbre |

**Chemical Basis:** Atomic mass (see `docs/elements.md` column "Atomic mass")

**Musical Use:** 
- Low values (light elements): Short, snappy sounds with less low end
- High values (heavy elements): Long, sustaining sounds with rich sub-bass

**Per-Group Behavior:**
- **Alkali/Alkaline Earth:** Mass primarily controls decay and weight
- **Transition Metals:** Mass affects clang density and sustain
- **Lanthanides/Actinides:** Mass influences formant complexity and granular density
- **Post-Transition/Metalloids:** Mass shifts spectral center of gravity

---

## Reactivity (Index 3)

**DSP Targets (per element):**

| Property | DSP Mapping |
|----------|-------------|
| **Filter brightness/aggression** | Higher reactivity → brighter filter cutoff, more aggressive resonance |
| **Attack speed** | Higher reactivity → faster attack envelopes |
| **Envelope speed** | Overall envelope rate scaling (attack/decay/release) |

**Chemical Basis:** Electronegativity (see `docs/elements.md` column "Electronegativity")

**Musical Use:**
- Low values: Soft, slow attacks; mellow filtering
- High values: Sharp, fast attacks; aggressive filtering

**Per-Group Behavior:**
- **Alkali Metals:** Very high reactivity → extremely fast, percussive attacks
- **Halogens:** High reactivity → biting, aggressive leads
- **Noble Gases:** Zero reactivity → slow, evolving pads
- **Transition Metals:** Moderate reactivity → controllable attack shaping

---

## State (Index 4)

**DSP Targets (per element):**

| Property | DSP Mapping |
|----------|-------------|
| **Physical state modeling** | Solid→Liquid→Gas→Plasma continuum affects synthesis method |
| **Phase transition effects** | Crossfade between synthesis models (e.g., modal → granular → noise) |
| **Density/texture** | Solid: structured harmonics; Liquid: fluid pitch; Gas: noisy/airy; Plasma: chaotic |

**Chemical Basis:** Standard state at room temperature + phase transition temperatures

**Musical Use:**
- **Solid (0.0–0.25):** Structured, pitched, harmonic (modal, physical modeling)
- **Liquid (0.25–0.5):** Fluid, portamento, phaser/flanger (see Hg, Ga)
- **Gas (0.5–0.75):** Airy, noisy, breath-like (see O, Noble Gases)
- **Plasma (0.75–1.0):** Chaotic, granular, unstable (see radioactive elements)

**Per-Element Special Cases:**
- **Mercury (Hg):** Naturally liquid → default State maps to liquid behavior
- **Carbon (C):** Multiple allotropes → State crossfades between graphite (soft) and diamond (hard)
- **Radioactive elements:** State influences granular intensity

---

## Radiance (Index 5)

**DSP Targets (per element):**

| Property | DSP Mapping |
|----------|-------------|
| **Formant/spectral shift** | Emission color → formant peak frequency and bandwidth |
| **Spectral color** | Green→upper-mid peak; Red→low-mid warmth; Blue→high airy; Pink→soft formant |
| **Harmonic coloration** | Adds element-specific spectral "glow" to base timbre |

**Chemical Basis:** Emission spectrum / flame test color (see `docs/elements.md` column "Emission color (glow)")

**Color → DSP Mapping:**
| Emission Color | Spectral Effect | Example Elements |
|----------------|-----------------|------------------|
| **Red/orange** | Low-mid formant boost, warmth | Eu, Fe, Co, Cu (reddish) |
| **Yellow/green** | Upper-mid formant peak | Na, Pr, Tb, Ba |
| **Blue/violet** | High-frequency airy shift | Tm, In, Cs, Hg |
| **Pink/white** | Broadband soft formant | Er, Sr, Ca |
| **White/colorless** | Neutral, no coloration | Noble gases, Al, Zn |

**Musical Use:**
- Subtle timbral coloring per element
- Automatable for expressive spectral morphing
- Combined with element selector for authentic "elemental" character

---

## Parameter Interaction Matrix

```
                    Master Gain  Element Sel  Mass  Reactivity  State  Radiance
Master Gain (out)      ✓            —         ✓      —          ✓       ✓
Element Selector        —            ✓         —      —          —       —
Mass (decay/weight)     —            —         ✓      —          —       —
Reactivity (env/filt)   —            —         —      ✓          —       —
State (phase model)     —            —         —      —          ✓       —
Radiance (formant)      —            —         —      —          —       ✓
```

**Cross-Parameter Effects:**
- **Master Gain** scales final output of all other parameters
- **Element Selector** changes which DSP mappings are active for Mass/Reactivity/State/Radiance
- **Mass + Reactivity** interaction: Heavy + Reactive = long sustained aggressive sounds
- **State + Radiance** interaction: Plasma state + high radiance = intense spectral coloration

---

## Automation & Smoothing

All 5 continuous parameters (indices 0, 2–5) use **one-pole low-pass smoothing** with a **10ms time constant** (configurable via sample rate).

```
smoother.next()  // Called per-sample on audio thread
smoother.set_target(sample_rate, new_value)  // Called on parameter change
```

**Convergence:** 99% within 5×TC = 50ms (at any sample rate)

**Element Selector (index 1):** No smoothing — discrete, immediate change on block boundary via `ElementChanged` queue event.

---

## Queue Events (Lock-Free)

The audio thread receives parameter changes via a lock-free queue (`crossbeam_channel::bounded(32)`):

```rust
enum ParamEvent {
    ParameterChanged { index: usize, value: f32 },  // Normalized 0.0–1.0
    ElementChanged { old: u8, new: u8 },            // Atomic numbers 1–94
}
```

**Event Generation:**
- Host parameter changes → `sync_host_params()` in `process()` → detects changes → updates atomics → sends `try_send()`
- Audio thread → `drain_param_events()` at start of `process()` → updates smoothers/targets

**Guarantees:**
- Non-blocking on host thread (`try_send` drops if queue full)
- Allocation-free on audio thread (`try_recv` only)
- Capacity 32 events per block (sufficient for automation density)

---

## Implementation Files

| File | Responsibility |
|------|----------------|
| `src/plugin/parameters.rs` | Parameter definitions, `PeriodicInstrumentsParams`, `ParameterValues` |
| `src/plugin/processor.rs` | `PeriodicInstrumentsProcessor`, smoothing, queue, sync logic |
| `src/plugin/mod.rs` | VST3 plugin entry point, `process()` calls `sync_host_params()` |
| `src/core/parameter_mapping.rs` | Utility functions for normalized→physical conversions |

---

## Testing

| Test | Coverage |
|------|----------|
| `tests::test_parameter_count` | 6 parameters |
| `tests::test_parameter_info_*` | Names, ranges, defaults, units |
| `tests::test_parameter_values_*` | Atomic storage get/set |
| `tests::test_parameter_clamping_*` | Range validation, NaN/Inf handling |
| `tests::test_element_selector_*` | Discrete steps, labels |
| Headless TS-H07–H15 | Enumeration, clamping, smoothing convergence, queue |

---

## References

- [Element Definitions](../docs/elements.md) — Full roster with sound descriptions, signature FX, orchestral colors
- [DSP Parameter Mapping Table](../docs/elements.md#dsp-parameter-mapping) — Property→DSP and Metaphor→DSP translations
- Nice-plug documentation — Parameter traits, smoothing, VST3 integration