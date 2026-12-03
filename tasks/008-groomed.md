# Task 008: Property-to-DSP Mapping and Default Patches — Groomed Specification

## Status: GROOMED — Ready for SWE Implementation

**Groomed by:** Product Manager  
**Date:** 2026-12-03  
**Source Issue:** #8 (MVP-08: Property-to-DSP mapping and default patches)  
**Dependencies:** Task 005 (Core DSP Voice Engine — DONE ✅), Task 007 (Element Data — DONE ✅), Task 003 (Parameter System — DONE ✅)

---

## Summary

Tasks 005 and 007 delivered the core DSP voice engine and populated element property data for all 94 elements (H–Pu). Task 008 implements the **property→DSP mapping layer** that transforms chemical properties into concrete synthesis parameters, and a **factory** that produces per-element default patches (`ElementPatch`) from `ElementSpec` + macro knob values. This is the bridge between the periodic table data and the sound engine.

Every element must yield a valid, finite, musical patch at default macros (0.5, 0.5, 0.5, 0.5). The four macro knobs (Mass, Reactivity, State, Radiance) modulate the mapped parameters per `docs/elements.md` "DSP Parameter Mapping" table. Patches are generated at init time and cached.

---

## Specification Documents Created

| Document | Path |
|----------|------|
| User Stories | `specs/task-008-property-dsp-mapping/user-stories.md` |
| Acceptance Criteria | `specs/task-008-property-dsp-mapping/acceptance-criteria.md` |
| Test Scenarios | `specs/task-008-property-dsp-mapping/test-scenarios.md` |

All documents follow the template format established in Tasks 001/003/005.

---

## Gap Analysis: Current Implementation vs. Issue #8 Requirements

| Requirement (Issue #8) | Current (Tasks 005/007) | Gap | Resolution |
|------------------------|------------------------|-----|------------|
| **Property→DSP mapping functions** | Element data exists in `docs/elements.md` but no code mappings | **Missing mapping functions** | Implement `src/elements/mapping.rs` with 7 pure functions |
| **ElementSpec struct** | Element data populated in Task 007 (registry) but no formal `ElementSpec` type | **Missing `ElementSpec` type** | Define `ElementSpec` in `src/elements/spec.rs` with all fields |
| **ElementPatch factory** | `ElementConfig` exists but only 3 hardcoded elements; no factory | **Missing factory + full 94 elements** | Implement `create_patch(spec, macros)` in `src/elements/factory.rs` |
| **Octave-constrained pitch mapping** | Not implemented | **Missing pitch mapping** | Logarithmic mass→pitch with octave wrapping in mapping |
| **Macro knob modulation of mapped params** | `VoiceParams::effective_*()` exists for 3 hardcoded elements | **Extend to 94 elements + new mappings** | Update `VoiceParams` methods to use patch data |
| **Default patches for all elements** | Only H, C, Au have configs | **91 missing element configs** | Factory generates all 94 from specs |
| **Documentation sync** | `docs/elements.md` has mapping tables | **Code must mirror docs** | Code comments reference docs; verify in review |

---

## SWE Work Items

### Phase 1: ElementSpec Definition (`src/elements/spec.rs`)
- [ ] Define `ElementSpec` struct with all fields from `docs/elements.md`:
  - `atomic_number: u8` (1–94)
  - `symbol: &'static str`
  - `name: &'static str`
  - `atomic_mass: f32`
  - `electronegativity: f32` (Pauling)
  - `density: f32` (g/cm³)
  - `category: ElementCategory` (enum matching factory)
  - `state: ElementState` (Solid/Liquid/Gas/Unknown)
  - `group: u8` (1–18)
  - `period: u8` (1–7)
  - `block: Block` (S, P, D, F)
  - `valence: u8` (1–8)
  - `magnetism: MagnetismFlags` (bitflags: none, paramagnetic, ferromagnetic, antiferromagnetic)
  - `emission_color: EmissionColor` (enum: None, Red, Green, Blue, Pink, Yellow, White)
  - `radioactivity: f32` (0.0 = stable, 1.0 = highly radioactive)
  - `synthesis_type: ElementSynthesisType` (from factory)
  - `signature_fx_chain: FxChainType` (enum for default FX)
  - `dual_mode: bool` (true only for Hydrogen)
- [ ] Implement `ElementRegistry` with `specs: [ElementSpec; 94]` (const/static)
- [ ] `get(atomic_number: u8) -> Option<&ElementSpec>`
- [ ] `iter() -> impl Iterator<Item=&ElementSpec>`
- [ ] Unit test: count=94, unique symbols, ordered, spot-check values

### Phase 2: Property-to-DSP Mapping Functions (`src/elements/mapping.rs`)
- [ ] `pub fn map_atomic_mass(mass: f32) -> MassMapping`
  - `decay_mult: f32` — log scaling: `1.0 + (mass/244.0).log10() * 2.0` (clamped)
  - `weight: f32` — low-end gain: `0.0..=1.0` from mass
  - `sub_gain: f32` — sub oscillator gain: `0.0..=0.5`
  - `pitch_offset_semitones: f32` — octave-constrained: map mass to [-24, +24] semitones, wrap octaves
- [ ] `pub fn map_electronegativity(en: f32) -> ENMapping`
  - `filter_brightness: f32` — 0.0..=1.0 from EN (0.7→0.0, 4.0→1.0)
  - `attack_speed: f32` — multiplier: 0.5..=2.0
- [ ] `pub fn map_reactivity(reactivity: f32) -> ReactivityMapping`
  - `env_speed_mult: f32` — 0.5..=2.0
  - `mod_probability: f32` — 0.0..=1.0
- [ ] `pub fn map_radioactivity(level: f32) -> RadioactivityMapping`
  - `granular_amount: f32` — 0.0..=1.0
  - `lfo_rate_hz: f32` — 0.1..=20.0
  - `pitch_instability_cents: f32` — 0.0..=50.0
- [ ] `pub fn map_magnetism(flags: MagnetismFlags) -> MagnetismMapping`
  - `resonance_boost: f32` — 1.0..=4.0
  - `glide_time_ms: f32` — 0.0..=500.0
  - `harmonic_pull: f32` — 0.0..=1.0
- [ ] `pub fn map_emission_color(color: EmissionColor) -> ColorMapping`
  - `formant_shift_hz: f32` — signed: Green=+500, Red=-300, Blue=+1000, Pink=+200, Yellow=+100, White=0
  - `spectral_tilt: f32` — signed: Green=-0.3, Red=+0.3, Blue=-0.5, Pink=-0.1
- [ ] `pub fn map_valence(valence: u8) -> ValenceMapping`
  - `harmonic_count: u8` — 1..=16 (valence * 2, clamped)
  - `layer_count: u8` — 1..=4 (valence / 2 + 1, clamped)
- [ ] All functions: pure, no allocations, documented ranges, clamped outputs
- [ ] Unit tests: ranges, monotonicity, clamping, known values

### Phase 3: ElementPatch Structure & Factory (`src/elements/factory.rs`)
- [ ] Define `ElementPatch` struct:
  - `oscillator_config: OscillatorPatchConfig` { `waveform: Waveform`, `pitch_offset_semitones: f32`, `harmonic_count: u8`, `layer_count: u8` }
  - `filter_config: FilterPatchConfig` { `base_cutoff: f32`, `base_resonance: f32`, `formant_shift_hz: f32`, `spectral_tilt: f32` }
  - `envelope_config: EnvelopePatchConfig` { `attack: f32`, `decay: f32`, `sustain: f32`, `release: f32`, `env_speed_mult: f32` }
  - `fx_chain_config: FxPatchConfig` { `chain_type: FxChainType`, `granular_amount: f32`, `lfo_rate_hz: f32`, `pitch_instability_cents: f32` }
  - `macro_mod_ranges: MacroModRanges` { per-macro modulation depths for each DSP param }
- [ ] `pub fn create_patch(spec: &ElementSpec, macros: MacroKnobs) -> ElementPatch`
  - Call all 7 mapping functions with `spec` data
  - Combine mappings into base patch values
  - Apply macro modulation offsets (at macro=0.5, offsets = 0)
  - Clamp all values to safe DSP ranges
  - Return `ElementPatch`
- [ ] `pub struct MacroKnobs { mass: f32, reactivity: f32, state: f32, radiance: f32 }` with `Default = (0.5, 0.5, 0.5, 0.5)`
- [ ] Extend `ElementRegistry` with `patches: HashMap<u8, Arc<ElementPatch>>` (lazy init or eager at startup)
- [ ] `registry.get_patch(atomic_number, macros) -> Arc<ElementPatch>` (cache keyed by atomic_number + quantized macros)
- [ ] Unit test: all 94 elements produce valid patches at default macros; generation < 5ms

### Phase 4: Octave-Constrained Pitch Mapping
- [ ] Implement pitch offset mapping in `map_atomic_mass`:
  - Reference: mass 1.008 (H) → 0 semitones, mass 244 (Pu) → -24 semitones (2 octaves down)
  - Formula: `semitones = -24.0 * ((mass - 1.008) / (244.0 - 1.008))`
  - Octave wrap: `while semitones < -24.0 { semitones += 12.0 }` / `while semitones > 24.0 { semitones -= 12.0 }`
  - Actually keep in musical range: map to MIDI 21–108 relative to base note
- [ ] Unit test: H and Pu produce pitches in MIDI 21–108

### Phase 5: Extend VoiceParams for Patch-Driven Modulation (`src/core/element_config.rs`)
- [ ] Update `VoiceParams` to include `patch: Arc<ElementPatch>` (or embed needed fields)
- [ ] Modify `effective_cutoff()` to use `patch.filter_config.base_cutoff` + macro modulation
- [ ] Modify `effective_resonance()` to use `patch.filter_config.base_resonance` + macro modulation
- [ ] Modify `effective_attack/decay/sustain/release()` to use `patch.envelope_config` + macro modulation
- [ ] Add `effective_formant_shift()` and `effective_spectral_tilt()` for emission color
- [ ] Add `effective_granular_amount()`, `effective_lfo_rate()`, `effective_pitch_instability()` for radioactivity
- [ ] Add `effective_harmonic_count()`, `effective_layer_count()` for valence
- [ ] All modulated values clamped to safe ranges
- [ ] Unit tests: macro extremes produce in-range values for H, Fe, U, Pu

### Phase 6: Voice Engine Integration (`src/core/voice.rs`)
- [ ] `Voice::note_on()` accepts `ElementPatch` (or `ElementConfig` derived from patch)
- [ ] Oscillator configured from `patch.oscillator_config` (waveform, pitch offset)
- [ ] Filter configured from `patch.filter_config` (cutoff, resonance, formant shift)
- [ ] ADSR configured from `patch.envelope_config`
- [ ] FX chain type stored for processor-level FX (Task 008+)
- [ ] Render loop uses `VoiceParams` with patch reference for macro modulation
- [ ] Integration test: voice renders all 4 snapshot elements correctly

### Phase 7: Parameter System Integration (`src/plugin/parameters.rs` & `processor.rs`)
- [ ] Element selector param (Task 003) → on change, update processor's `current_element: u8`
- [ ] Macro params (Mass, Reactivity, State, Radiance) → smoothed values fed to `VoiceParams`
- [ ] Processor constructs `VoiceParams` per block: `patch = registry.get_patch(current_element, macros)`
- [ ] Patch snapshot captured at note-on (not mid-note)
- [ ] No regression: existing parameter automation works

### Phase 8: Headless Test Extensions
- [ ] Update `tests/headless_host.rs` for mapping/patch tests
- [ ] Add unit tests for TS-001 through TS-005
- [ ] Add snapshot test TS-006 (golden-file RMS comparison)
- [ ] Add property test TS-007
- [ ] Add bench TS-008 → output to `docs/perf.md`
- [ ] Add integration test TS-009

### Phase 9: Documentation Sync
- [ ] Review `docs/elements.md` mapping tables against implemented formulas
- [ ] Update any discrepancies in docs or code
- [ ] Add code comments referencing `docs/elements.md` sections

### Phase 10: Build & Code Quality
- [ ] `cargo build --release` on Windows MSVC
- [ ] `cargo build --release` on Linux GNU (CI)
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` clean
- [ ] `cargo fmt --check` clean
- [ ] No `unsafe` in `src/elements/` or `src/core/`
- [ ] Zero allocations in audio thread (`clippy::allocation`)

### Phase 11: Performance Verification
- [ ] Run patch generation benchmark: target < 5ms for 94 elements
- [ ] Profile voice render with patch-driven params: target < 0.05% CPU/voice
- [ ] Document in `docs/perf.md`

---

## QA Verification Plan

QA will execute the test scenarios in `specs/task-008-property-dsp-mapping/test-scenarios.md`:

1. **Automated (Headless):** TS-001 through TS-009 → Unit test logs, JUnit XML evidence
2. **Build/CI:** TS-012 → CI logs (clippy, fmt, build)
3. **Performance:** TS-008 → `docs/perf.md` with benchmark results
4. **Manual Review:** TS-010 → docs vs code checklist

**Pass Criteria:** All unit tests green + build passes both platforms + clippy/fmt clean + no unsafe in core/elements + zero allocations in audio thread + golden-file tests pass (RMS ±10%) + performance documented + voice engine integration verified.

---

## PM Acceptance Criteria (Post-QA)

PM will perform final acceptance review verifying:
- [ ] Plugin produces distinct, recognizable sounds for H, Fe, U, Pu at default macros
- [ ] All 94 elements selectable via element parameter; no crashes
- [ ] Macro knobs (Mass, Reactivity, State, Radiance) audibly affect sound per `docs/elements.md`
- [ ] No NaN/Inf/denormals in output under stress (macro extremes, all elements)
- [ ] Envelope completes release and voice is reclaimed (no regression from Task 005)
- [ ] Element selector changes sound immediately for new notes
- [ ] Parameter automation (DAW) works for all params
- [ ] `docs/elements.md` mapping tables match implementation
- [ ] All user stories (US-001 through US-006) satisfied
- [ ] Documentation (`docs/perf.md`, `docs/elements.md`) updated
- [ ] Ready for merge to `main` via PR

---

## Branch Strategy

- **Feature branch:** `task/008-property-dsp-mapping` (created from `main`)
- **SWE commits to feature branch only** — never directly to `main`
- **Merge to `main` only via PR** after:
  1. All CI checks pass
  2. QA verification complete
  3. PM acceptance review complete

---

## Related Issues/Tasks

- **Depends on:** Task 003 (Parameter System — DONE ✅), Task 005 (Core DSP Voice Engine — DONE ✅), Task 007 (Element Data — DONE ✅)
- **Blocks:** Task 009 (FX Chain per Element), Task 010 (UI: Periodic Table View), Task 011 (Preset Browser)
- **Integration testing:** Task 020 (Pluginval + DAW integration matrix)

---

## Notes for SWE

1. **Module structure**: Create `src/elements/spec.rs`, `src/elements/mapping.rs`, `src/elements/factory.rs`, update `src/elements/mod.rs` (re-exports). Keep `src/core/element_config.rs` for `VoiceParams` and `ElementConfig`.
2. **ElementSpec data**: Can be hand-written `const` array or code-generated from `docs/elements.md`. For 94 elements, hand-written static array is fine. Use `include_str!` + parse at build time if preferred.
3. **Mapping formulas**: Start with formulas in `docs/elements.md` "DSP Parameter Mapping" table. Refine by ear during PM acceptance. Document every formula in code comments with doc reference.
4. **Octave-constrained pitch**: The goal is musical playability. Heavier elements → lower pitch, but wrapped to stay in MIDI 21–108. Test with H (high) and Pu (low).
5. **Macro modulation**: Extend `VoiceParams::effective_*()` methods. Each macro affects multiple DSP params per the mapping table. Keep formulas readable; extract helpers if needed.
6. **Patch caching**: `ElementRegistry::patches` can be `HashMap<u8, Arc<ElementPatch>>` for default macros, or include quantized macro keys (e.g., 0.0, 0.25, 0.5, 0.75, 1.0) for instant recall. For MVP, default macros only is fine; macro modulation computed in `VoiceParams`.
7. **FX chain**: `signature_fx_chain` in `ElementSpec` and `FxPatchConfig` in `ElementPatch` are placeholders for Task 009. Define enum now; implement FX later.
8. **Headless tests are your friend** — run `cargo test --features headless --test headless_host` after each phase.
9. **Golden-file test**: Generate reference RMS values for H, Fe, U, Pu at default macros. Store in `tests/golden/patch_snapshots.json` or similar. Compare in test.
10. **Performance**: Patch generation at startup only. Voice render hot path must not allocate. `Arc<ElementPatch>` clone is cheap (atomic refcount).

---

## Definition of Done (Task 008)

- [ ] `ElementSpec` defined with all 94 elements' data (AC-001)
- [ ] 7 property→DSP mapping functions implemented, tested (AC-002)
- [ ] `ElementPatch` factory produces valid patches for all 94 elements (AC-003)
- [ ] Octave-constrained pitch mapping keeps all elements in MIDI 21–108 (AC-004)
- [ ] Macro knobs modulate mapped parameters per `docs/elements.md` (AC-005)
- [ ] Default patches auditionable; golden-file snapshots pass (AC-006)
- [ ] `docs/elements.md` in sync with code (AC-007)
- [ ] Voice engine integration works; no regression from Task 005 (AC-008)
- [ ] Thread-safe, performant, clippy/fmt clean (AC-009)
- [ ] Test coverage: unit, snapshot, property, integration, bench (AC-010)
- [ ] All unit tests pass (`cargo test --all`)
- [ ] Golden-file snapshot tests pass (RMS ±10%)
- [ ] CPU profile documented in `docs/perf.md`
- [ ] Build passes Windows MSVC + Linux GNU
- [ ] Clippy clean, fmt clean, no `unsafe` in `src/elements/` or `src/core/`
- [ ] Zero allocations in audio thread verified
- [ ] PM acceptance review complete

**Then:** Orchestrator merges `task/008-property-dsp-mapping` → `main` via PR, closes GitHub Issue #8.

---

*Grooming complete. Ready for SWE phase.*