# Task 008: Property-to-DSP Mapping and Default Patches — Test Scenarios

**Source Issue:** #8 (MVP-08: Property-to-DSP mapping and default patches)  
**Status:** GROOMED — Ready for SWE Implementation

---

## Test Scenarios

### TS-001: ElementSpec Registry Validation
**Type:** Unit Test (Automated)  
**Priority:** Critical  
**Related AC:** AC-001

**Steps:**
1. Load `ElementRegistry::new()`
2. Verify `registry.count() == 94`
3. Verify all atomic numbers 1–94 present
4. Verify all symbols unique (collect symbols, check `len() == unique.len()`)
5. Verify atomic numbers strictly increasing
6. Spot-check known values:
   - H (Z=1): mass ≈ 1.008, symbol "H", dual_mode=true
   - Fe (Z=26): symbol "Fe", category=TransitionMetal
   - Au (Z=79): symbol "Au", category=CoinageMetal
   - Pu (Z=94): symbol "Pu", category=Actinide
7. Verify actinides (Z=89–94) have `block == "f"` and not duplicated in groups 4–7

**Expected:** All assertions pass; registry construction deterministic

---

### TS-002: Property-to-DSP Mapping Function Correctness
**Type:** Unit Test (Automated)  
**Priority:** Critical  
**Related AC:** AC-002

**Steps:**
For each mapping function, test:

**Atomic Mass Mapping:**
1. Call `map_atomic_mass(1.008)` (Hydrogen) → verify `decay_mult ≈ 1.0`, `pitch_offset ≈ 0`
2. Call `map_atomic_mass(244.0)` (Plutonium) → verify `decay_mult > 1.0`, `pitch_offset` negative (lower)
3. Test monotonicity: mass 1→244 produces decreasing pitch_offset, increasing decay_mult
4. Test clamping: extreme values (0.1, 500.0) produce finite, in-range outputs

**Electronegativity Mapping:**
1. Test range 0.7–4.0 (Pauling scale)
2. Higher EN → higher filter_brightness, faster attack_speed
3. Verify outputs finite and clamped

**Reactivity Mapping:**
1. Test range 0.0–1.0 (normalized)
2. Higher reactivity → faster env_speed_mult, higher mod_probability
3. Verify mod_probability ∈ [0.0, 1.0]

**Radioactivity Mapping:**
1. Test levels: 0.0 (stable), 0.5 (mild), 1.0 (highly radioactive)
3. Higher radioactivity → more granular, faster lfo, more pitch_instability
4. Verify all outputs finite

**Magnetism Mapping:**
1. Test with MagnetismFlags (none, paramagnetic, ferromagnetic, antiferromagnetic)
2. Ferromagnetic → highest resonance_boost, shortest glide_time, strongest harmonic_pull
3. Verify outputs finite

**Emission Color Mapping:**
1. Test all EmissionColor variants: Green, Red, Blue, Pink, Yellow, White, None
2. Green → positive formant_shift (upper-mid), negative spectral_tilt
3. Red → negative formant_shift (low-mid), positive spectral_tilt
4. Blue → high positive formant_shift, negative spectral_tilt
5. Pink → moderate formant_shift, slight negative spectral_tilt
5. None → zero shifts

**Valence Mapping:**
1. Test valence 1–8
2. Higher valence → more harmonics, more layers
3. Verify harmonic_count ∈ [1, 16], layer_count ∈ [1, 4]

**Expected:** All mapping functions pure, deterministic, finite outputs, documented ranges

---

### TS-003: ElementPatch Factory Produces Valid Patches for All Elements
**Type:** Unit Test (Automated)  
**Priority:** Critical  
**Related AC:** AC-003

**Steps:**
1. Create `ElementRegistry`
2. For each atomic_number in 1..=94:
   - Get `spec = registry.get(atomic_number).unwrap()`
   - Create `patch = create_patch(spec, MacroKnobs::default())`
   - Verify `patch` all fields finite (no NaN, Inf)
   - Verify `patch.oscillator_config.waveform` valid
   - Verify `patch.filter_config.base_cutoff ∈ [20.0, 20000.0]`
   - Verify `patch.filter_config.base_resonance ∈ [0.5, 20.0]`
   - Verify `patch.envelope_config` times ≥ 0.001, sustain ∈ [0.0, 1.0]
   - Verify `patch.fx_chain_config` valid
3. Measure total time for all 94 patches; assert < 5ms
4. Verify patches cached: second call returns same `Arc` pointer

**Expected:** 94 valid patches, generation < 5ms, caching works

---

### TS-004: Octave-Constrained Pitch Mapping
**Type:** Unit Test (Automated)  
**Priority:** High  
**Related AC:** AC-004

**Steps:**
1. Get Hydrogen spec (lightest, mass ≈ 1.008)
2. Get Plutonium spec (heaviest, mass ≈ 244)
3. Create patches at default macros
4. Compute effective MIDI note for base pitch (A4=440Hz reference):
   - `midi_note = 69 + 12 * log2(patch.oscillator_config.base_frequency / 440.0)`
5. Assert Hydrogen midi_note ∈ [21, 108]
6. Assert Plutonium midi_note ∈ [21, 108]
7. Test intermediate elements (C, Fe, Au) also in range

**Expected:** All elements map to playable MIDI range

---

### TS-005: Macro Knob Modulation Ranges
**Type:** Unit Test (Automated)  
**Priority:** Critical  
**Related AC:** AC-005

**Steps:**
1. Select representative elements: H (1), C (6), Fe (26), Au (79), Pu (94)
2. For each element, create patch at macro extremes:
   - All macros = 0.0
   - All macros = 1.0
   - Each macro independently 0.0 and 1.0 (others 0.5)
3. For each patch, compute effective DSP params via `VoiceParams::effective_*()`:
   - `effective_cutoff() ∈ [20.0, 20000.0]`
   - `effective_resonance() ∈ [0.5, 20.0]`
   - `effective_attack() ∈ [0.001, 10.0]`
   - `effective_decay() ∈ [0.001, 30.0]`
   - `effective_sustain() ∈ [0.0, 1.0]`
   - `effective_release() ∈ [0.001, 30.0]`
4. Verify monotonic relationships where documented (e.g., higher mass → longer decay)

**Expected:** All modulated params in safe ranges; monotonicity holds

---

### TS-006: Default Patch Audition (Golden-File Snapshots)
**Type:** Snapshot Test (Automated)  
**Priority:** High  
**Related AC:** AC-006

**Steps:**
1. For elements H (1), Fe (26), U (92), Pu (94):
   - Create patch at default macros (0.5, 0.5, 0.5, 0.5)
   - Render 1 second of MIDI note 60 (middle C) at velocity 100
   - Sample rate 48000 Hz, block size 256
   - Compute RMS of output
2. Compare RMS against stored golden values:
   - H: RMS ≈ [stored value] ±10%
   - Fe: RMS ≈ [stored value] ±10%
   - U: RMS ≈ [stored value] ±10%
   - Pu: RMS ≈ [stored value] ±10%
3. Verify no NaN/Inf in any output buffer
4. Verify DC offset (mean) < 0.01

**Expected:** All snapshots match within tolerance; clean audio

---

### TS-007: All Elements at Macro Extremes (Property Test)
**Type:** Property Test (Automated)  
**Priority:** Medium  
**Related AC:** AC-003, AC-005

**Steps:**
1. For each atomic_number in 1..=94:
   - Create patch at macros (0.0, 0.0, 0.0, 0.0)
   - Verify all patch fields finite
   - Create patch at macros (1.0, 1.0, 1.0, 1.0)
   - Verify all patch fields finite
2. For a subset (H, C, Fe, Au, Pu), render 100ms at each extreme
3. Verify no NaN/Inf in audio output

**Expected:** All 94 elements valid at macro extremes

---

### TS-008: Patch Generation Performance
**Type:** Benchmark (Automated)  
**Priority:** Medium  
**Related AC:** AC-003

**Steps:**
1. Benchmark `ElementRegistry::new()` (includes all patch generation)
2. Benchmark `create_patch()` for single element (1000 iterations)
3. Record: total registry init time, per-patch time, memory usage
4. Assert total init < 5ms, per-patch < 50µs

**Expected:** Performance targets met; documented in `docs/perf.md`

---

### TS-009: Integration with Voice Engine
**Type:** Integration Test (Automated)  
**Priority:** Critical  
**Related AC:** AC-008

**Steps:**
1. Create `Voice` at 48000 Hz
2. For elements H, Fe, U, Pu:
   - Get patch from registry at default macros
   - Convert patch to `ElementConfig` (snapshot at note-on)
   - `voice.note_on(60, 100, element_config)`
   - Render 5 blocks (256 frames each)
   - Verify output non-zero, finite, stereo L=R
   - `voice.note_off()`
   - Render until `voice.is_active() == false`
   - Verify voice becomes inactive
3. Test element change: note_on H → note_off → note_on Fe (different config)

**Expected:** Voice renders all element patches correctly; no crashes; voice lifecycle works

---

### TS-010: Documentation Sync Verification
**Type:** Manual Review  
**Priority:** Medium  
**Related AC:** AC-007

**Steps:**
1. Open `docs/elements.md` → "DSP Parameter Mapping" table
2. Open `src/elements/mapping.rs` (or equivalent)
3. Verify each mapping formula in code matches doc table
4. Verify "Metaphor → DSP Translation" table reflected in code comments
5. Check no mapping exists only in code without doc entry

**Expected:** Code and docs in sync; any discrepancies noted for fix

---

### TS-011: Thread Safety Verification
**Type:** Unit Test (Automated)  
**Priority:** High  
**Related AC:** AC-009

**Steps:**
1. Create `ElementRegistry` (contains `Arc<ElementSpec>`, `Arc<ElementPatch>`)
2. Spawn 4 threads; each thread:
   - Clones registry arcs
   - Iterates all 94 elements, reads specs and patches
   - Verifies data consistency
3. Join threads; verify no panics, no data races
4. Run under `cargo test -- --test-threads=4` with `MIRI` or `loom` if available

**Expected:** No data races; `Send + Sync` bounds satisfied

---

### TS-012: Build and Lint Verification
**Type:** CI Verification (Automated)  
**Priority:** Critical  
**Related AC:** AC-009

**Steps:**
1. `cargo build --release` (Windows MSVC)
2. `cargo build --release` (Linux GNU — CI)
3. `cargo clippy --all-targets --all-features -- -D warnings`
4. `cargo fmt --check`
5. Verify no `unsafe` in `src/elements/` and `src/core/`

**Expected:** All commands pass; zero warnings/errors

---

## Test Execution Checklist

| Scenario | Type | Command | Evidence |
|----------|------|---------|----------|
| TS-001 | Unit | `cargo test test_element_spec_registry` | Test log |
| TS-002 | Unit | `cargo test test_mapping_functions` | Test log |
| TS-003 | Unit | `cargo test test_patch_factory_all_elements` | Test log |
| TS-004 | Unit | `cargo test test_octave_constrained_pitch` | Test log |
| TS-005 | Unit | `cargo test test_macro_modulation_ranges` | Test log |
| TS-006 | Snapshot | `cargo test test_snapshot_patches` | Test log + golden files |
| TS-007 | Property | `cargo test test_all_elements_macro_extremes` | Test log |
| TS-008 | Bench | `cargo bench patch_generation` | Bench output → `docs/perf.md` |
| TS-009 | Integration | `cargo test test_voice_render_with_patches` | Test log |
| TS-010 | Manual | Review `docs/elements.md` vs `src/elements/mapping.rs` | Checklist |
| TS-011 | Concurrency | `cargo test test_thread_safety` | Test log |
| TS-012 | CI | CI pipeline logs | CI artifacts |

---

## Golden-File Management

- Golden files stored in `tests/golden/`:
  - `h_patch_48khz_1s.wav` (or RMS values in JSON)
  - `fe_patch_48khz_1s.wav`
  - `u_patch_48khz_1s.wav`
  - `pu_patch_48khz_1s.wav`
- Regenerate with `cargo test test_snapshot_patches -- --nocapture -- update-golden`
- Commit golden files with code changes

---

## Performance Baselines (from Task 005)

| Metric | Target |
|--------|--------|
| Patch generation (94 elements) | < 5 ms |
| Single patch creation | < 50 µs |
| Registry memory | < 2 MB |
| Voice render (with patch) | < 0.05% CPU/voice |

---

## Related Documents

- **User Stories:** `specs/task-008-property-dsp-mapping/user-stories.md`
- **Acceptance Criteria:** `specs/task-008-property-dsp-mapping/acceptance-criteria.md`
- **Source Issue:** GitHub #8
- **Reference Data:** `docs/elements.md`
- **Dependencies:** Task 005 specs (`specs/task-005-core-dsp-voice-engine/`)
