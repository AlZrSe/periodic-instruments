# Task 008: Property-to-DSP Mapping and Default Patches — Acceptance Criteria

**Source Issue:** #8 (MVP-08: Property-to-DSP mapping and default patches)  
**Status:** GROOMED — Ready for SWE Implementation

---

## Acceptance Criteria

### AC-001: ElementSpec Populated for All 94 Elements
- [ ] `ElementSpec` struct defined with all required fields
- [ ] Registry contains exactly 94 entries (atomic numbers 1–94)
- [ ] No duplicate symbols; each atomic number maps to unique element
- [ ] Actinides (Ac–Pu, Z=89–94) appear only in f-block, not duplicated in groups 4–7
- [ ] Hydrogen (Z=1) has `dual_mode: true` flag
- [ ] Data matches `docs/elements.md` roster (spot-check: H mass ≈ 1.008, Pu atomic_number = 94)
- [ ] Unit test: `count == 94`, symbol uniqueness, atomic number ordering

### AC-002: Property-to-DSP Mapping Functions Implemented
- [ ] `map_atomic_mass(mass: f32) -> MassMapping { decay_mult, weight, sub_gain, pitch_offset_semitones }`
- [ ] `map_electronegativity(en: f32) -> ENMapping { filter_brightness, attack_speed }`
- [ ] `map_reactivity(reactivity: f32) -> ReactivityMapping { env_speed_mult, mod_probability }`
- [ ] `map_radioactivity(level: f32) -> RadioactivityMapping { granular_amount, lfo_rate, pitch_instability }`
- [ ] `map_magnetism(flags: MagnetismFlags) -> MagnetismMapping { resonance_boost, glide_time, harmonic_pull }`
- [ ] `map_emission_color(color: EmissionColor) -> ColorMapping { formant_shift_hz, spectral_tilt }`
- [ ] `map_valence(valence: u8) -> ValenceMapping { harmonic_count, layer_count }`
- [ ] All functions pure, deterministic, no allocations
- [ ] Output ranges documented and clamped to safe DSP values

### AC-003: ElementPatch Factory Produces Valid Patches
- [ ] `fn create_patch(spec: &ElementSpec, macros: MacroKnobs) -> ElementPatch`
- [ ] For all 94 elements, `create_patch(spec, MacroKnobs::default())` returns valid `ElementPatch`
- [ ] `ElementPatch` contains: `oscillator_config`, `filter_config`, `envelope_config`, `fx_chain_config`, `macro_mod_ranges`
- [ ] All patch fields finite (no NaN, Inf, subnormal)
- [ ] Patch generation time < 5ms for all 94 elements (measured in test)
- [ ] Patches cached in `ElementRegistry::patches: HashMap<u8, Arc<ElementPatch>>`

### AC-004: Octave-Constrained Pitch Mapping
- [ ] Atomic mass → pitch offset mapped to keep fundamental in musical range (MIDI 21–108)
- [ ] Heavier elements don't exceed MIDI 108; lighter elements don't go below MIDI 21
- [ ] Mapping uses logarithmic scaling with octave wrapping
- [ ] Unit test: verify pitch offsets for H (lightest) and Pu (heaviest) stay in range

### AC-005: Macro Knobs Modulate Mapped Parameters
- [ ] Mass macro (0.0–1.0) modulates: decay/release times, sub gain, filter weight
- [ ] Reactivity macro (0.0–1.0) modulates: attack time, filter cutoff, modulation probability
- [ ] State macro (0.0–1.0) modulates: sustain level, envelope curvature
- [ ] Radiance macro (0.0–1.0) modulates: filter cutoff shift, harmonic content, spectral tilt
- [ ] Modulation applied in `VoiceParams::effective_*()` methods (extends Task 005)
- [ ] All modulated values clamped: cutoff 20–20000 Hz, resonance 0.5–20, times ≥ 0.001s, sustain 0–1

### AC-006: Default Patches Auditionable
- [ ] At macro positions (0.5, 0.5, 0.5, 0.5), all 94 elements produce audible output
- [ ] No element produces silence, NaN, Inf, or DC offset > 0.01
- [ ] Spot-check: H (airy sine pad), Fe (heavy clang), U (rumbling drone), Pu (dark granular)
- [ ] Golden-file snapshot test for H, Fe, U, Pu patches (RMS comparison ±10%)

### AC-007: Documentation Sync
- [ ] `docs/elements.md` mapping tables reflect implemented formulas
- [ ] Code comments reference `docs/elements.md` section "DSP Parameter Mapping"
- [ ] No mapping formulas exist only in code without doc counterpart

### AC-008: Integration with Voice Engine
- [ ] `ElementPatch` consumed by `Voice::note_on()` via `ElementConfig` snapshot
- [ ] Macro modulation flows through `VoiceParams` → `Voice::render()` (Task 005 integration)
- [ ] Element selector parameter (Task 003) updates current element config for new notes
- [ ] No regression: existing Hydrogen, Carbon, Gold configs still work

### AC-009: Thread Safety & Performance
- [ ] `ElementSpec` and `ElementPatch` are `Send + Sync`; immutable after creation
- [ ] Registry uses `Arc<ElementSpec>` / `Arc<ElementPatch>` for sharing
- [ ] Zero allocations in audio thread (patch lookup is `Arc` clone)
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` clean
- [ ] `cargo fmt --check` clean

### AC-010: Test Coverage
- [ ] Unit tests: all mapping functions, ranges, monotonicity, clamping
- [ ] Snapshot tests: H, Fe, U, Pu patches at default macros
- [ ] Property test: all 94 elements produce finite patches at macro extremes (0.0 and 1.0)
- [ ] Performance test: patch generation time for 94 elements
- [ ] Integration test: voice renders with element patches (no crash, valid audio)

---

## Definition of Done (Task 008)

- [ ] All AC-001 through AC-010 satisfied
- [ ] All unit tests pass (`cargo test --all`)
- [ ] Golden-file snapshot tests pass (RMS ±10%)
- [ ] Build passes Windows MSVC + Linux GNU (CI)
- [ ] Clippy clean, fmt clean, no `unsafe` in `src/elements/` or `src/core/`
- [ ] Zero allocations in audio thread verified
- [ ] `docs/elements.md` updated with any mapping refinements
- [ ] PM acceptance review complete

---

## QA Verification Evidence Required

| Criterion | Evidence Format |
|-----------|-----------------|
| AC-001 | Unit test log: `test_element_spec_registry` (count=94, unique symbols, ordered) |
| AC-002 | Unit test log: `test_mapping_functions` (ranges, monotonicity, clamping) |
| AC-003 | Unit test log: `test_patch_factory_all_elements` (94 valid patches, <5ms) |
| AC-004 | Unit test log: `test_octave_constrained_pitch` (H and Pu in MIDI 21–108) |
| AC-005 | Unit test log: `test_macro_modulation_ranges` (all params in safe bounds) |
| AC-006 | Golden-file test log: `test_snapshot_patches` (H, Fe, U, Pu RMS ±10%) |
| AC-007 | Diff: `docs/elements.md` vs code comments (manual review) |
| AC-008 | Integration test log: `test_voice_render_with_patches` |
| AC-009 | CI logs: clippy, fmt, build (both platforms) |
| AC-010 | Test summary: all unit + snapshot + integration tests green |

---

## Related Specifications

- **User Stories:** `specs/task-008-property-dsp-mapping/user-stories.md`
- **Test Scenarios:** `specs/task-008-property-dsp-mapping/test-scenarios.md`
- **Source Issue:** GitHub #8
- **Reference Data:** `docs/elements.md` (Property → DSP Mapping, Metaphor → DSP Translation tables)
- **Dependencies:** Task 005 (`src/core/voice.rs`, `ElementConfig`, `VoiceParams`), Task 007 (element data), Task 003 (parameter system)
