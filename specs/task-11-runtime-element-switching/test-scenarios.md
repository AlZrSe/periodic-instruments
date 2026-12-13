# Test Scenarios — MVP-11: Runtime Element Switching and Patch Loading

## Overview
This document describes test scenarios for verifying MVP-11 implementation. Tests are organized by category and map to acceptance criteria in `acceptance-criteria.md`.

---

## 1. Unit Tests (Automated)

### 1.1 Parameter System Tests
**File**: `src/plugin/parameters.rs` (extend existing tests)

| Scenario | Steps | Expected |
|----------|-------|----------|
| TC-11.1.1 | Create `ParameterValues::default()`; read `element_id()` | Returns 1 (Hydrogen) |
| TC-11.1.2 | Call `set_element_selector(94)`; read `element_id()` | Returns 94 (Plutonium) |
| TC-11.1.3 | Call `set_element_selector(0)`; read `element_id()` | Returns 1 (clamped) |
| TC-11.1.4 | Call `set_element_selector(255)`; read `element_id()` | Returns 94 (clamped) |
| TC-11.1.5 | Set macros via `set_parameter(index, value)` for indices 2–5; read `macro_values()` | Returns set values (clamped 0.0–1.0) |
| TC-11.1.6 | Call `parameter_info(1)`; check `labels()` | Returns `Some(vec!["1 H", "2 He", ..., "94 Pu"])` with 94 entries |
| TC-11.1.7 | Call `Element::from_atomic_number(n)` for n=1..94 | Returns correct variant; `atomic_number()` matches n |
| TC-11.1.8 | Call `Element::from_atomic_number(0)` and `Element::from_atomic_number(95)` | Returns `None` |

### 1.2 Voice Manager Element Switching Tests
**File**: `src/core/voice_manager.rs` (extend existing tests)

| Scenario | Steps | Expected |
|----------|-------|----------|
| TC-11.2.1 | Create VM; call `set_element(1)` (Hydrogen, AlkaliMetal) | Returns `false` (same category as default); `current_category() == AlkaliMetal` |
| TC-11.2.2 | Create VM; call `set_element(6)` (Carbon, Nonmetal) | Returns `true` (category changed); `current_category() == Nonmetal` |
| TC-11.2.3 | Allocate voice (note on); call `set_element(6)` (Carbon, Nonmetal); check `voice.engine_kind()` | Returns `EngineKind::Subtractive` (Nonmetal maps to Subtractive) |
| TC-11.2.4 | Allocate voice; call `set_element(58)` (Cerium, Lanthanide); check `voice.engine_kind()` | Returns `EngineKind::FM` (Lanthanide maps to FM) |
| TC-11.2.5 | Allocate voice; call `set_element(89)` (Actinium, Actinide); check `voice.engine_kind()` | Returns `EngineKind::Granular` (Actinide maps to Granular) |
| TC-11.2.6 | Allocate 3 voices; call `set_element(26)` (Iron, TransitionMetal); verify all 3 voices have new engine | All active voices have `engine_kind() == Subtractive` |
| TC-11.2.7 | Call `set_element(1)` then `set_element(3)` (both AlkaliMetal); verify returns `false` on second call | Second call returns `false` (no category change) |
| TC-11.2.8 | Call `set_element(0)` or `set_element(95)` | Handles gracefully (clamps or ignores); doesn't panic |

### 1.3 Element Registry & Spec Tests
**File**: `src/elements/registry.rs`, `src/elements/spec.rs` (extend existing tests)

| Scenario | Steps | Expected |
|----------|-------|----------|
| TC-11.3.1 | `ElementRegistry::count()` | Returns 94 |
| TC-11.3.2 | `ElementRegistry::all().count()` | Returns 94 |
| TC-11.3.3 | Iterate `ElementRegistry::all()`; verify atomic_number sequence 1..94 | All 94 elements in order |
| TC-11.3.4 | `ElementRegistry::get(z)` for z=1..94 | All return `Some(&ElementSpec)` |
| TC-11.3.5 | `ElementRegistry::get(z).unwrap().validate()` for all z | All return `Ok(())` |
| TC-11.3.6 | `ElementRegistry::by_symbol("H")`, `("He")`, `("Pu")` | Return correct elements |
| TC-11.3.7 | `ElementRegistry::by_symbol("h")` (lowercase) | Returns `None` (case sensitive) |
| TC-11.3.8 | Hydrogen spec has `dual_mode = true`; all others `dual_mode = false` | Verified |
| TC-11.3.9 | Each element's `signature_fx` and `sound_description` non-empty | All 94 pass |

### 1.4 Patch Factory Tests
**File**: `src/elements/factory.rs` (extend existing tests)

| Scenario | Steps | Expected |
|----------|-------|----------|
| TC-11.4.1 | `create_patch(spec, MacroKnobs::DEFAULT)` for Hydrogen (Z=1) | Returns `ElementPatch` with Subtractive oscillator (Sine) |
| TC-11.4.2 | `create_patch(spec, ...)` for Carbon (Z=6) | Returns `ElementPatch` with Saw waveform |
| TC-11.4.3 | `create_patch(spec, ...)` for Cerium (Z=58, Lanthanide) | Returns `ElementPatch` with FM-appropriate params |
| TC-11.4.4 | `create_patch(spec, ...)` for Actinium (Z=89, Actinide) | Returns `ElementPatch` with Granular params (granular_amount > 0) |
| TC-11.4.5 | `create_patch` with custom macros (0.0, 1.0, 0.0, 1.0) | Patch reflects macro modulation ranges |
| TC-11.4.6 | `VoiceParams::from_patch(patch, macros)` creates valid params | All effective_* methods return finite values in expected ranges |

### 1.5 Processor Parameter Sync Tests
**File**: `src/plugin/processor.rs` (new test module)

| Scenario | Steps | Expected |
|----------|-------|----------|
| TC-11.5.1 | Create processor; call `sync_host_params()`; drain queue | No events queued (params at defaults) |
| TC-11.5.2 | Modify host param `element_selector` to 6; call `sync_host_params()`; drain queue | Queue has `ElementChanged { old: 1, new: 6 }` |
| TC-11.5.3 | Modify host param `mass` to 0.8; call `sync_host_params()`; drain queue | Queue has `ParameterChanged { index: 2, value: 0.8 }` |
| TC-11.5.4 | Process queue with `ElementChanged`; verify `voice_manager.set_element()` called | Voice manager current_element updated |
| TC-11.5.5 | Process queue with `ParameterChanged` for macro; verify smoother target updated | Corresponding smoother target set to new value |

### 1.6 Patch Serialization Tests
**File**: `src/core/patch.rs` (extend existing tests)

| Scenario | Steps | Expected |
|----------|-------|----------|
| TC-11.6.1 | `Patch::new(EngineKind::Subtractive)`; serialize to JSON; deserialize | Round-trip preserves all fields |
| TC-11.6.2 | `Patch` with `SubtractivePatch { waveform: Some(1), ... }`; serialize/deserialize | Waveform preserved |
| TC-11.6.3 | `Patch` with `FMPatch { ratio: Some(2.0), ... }`; serialize/deserialize | Ratio preserved |
| TC-11.6.4 | `Patch::default()` (no engine_kind); `compatible_with(any)` | Returns `true` for all engine kinds |
| TC-11.6.5 | `Patch { engine_kind: Some(FM) }`; `compatible_with(Subtractive)` | Returns `false` |
| TC-11.6.6 | Serialize full plugin state (element + macros + patch) to JSON | Valid JSON with all required fields |

---

## 2. Integration Tests (Automated)

### 2.1 Full Element Switch Flow
**File**: `tests/integration_element_switch.rs` (new)

| Scenario | Steps | Expected |
|----------|-------|----------|
| TI-11.1.1 | Create processor at 48kHz; send MIDI note on (note 60, vel 100); process 1 block | Voice active, engine = Subtractive (Hydrogen default) |
| TI-11.1.2 | Continue from TI-11.1.1; send `ElementChanged { old: 1, new: 6 }` via param sender; process 1 block | Voice engine swapped to Subtractive (Carbon category = Nonmetal → Subtractive) |
| TI-11.1.3 | Continue; send `ElementChanged { old: 6, new: 58 }`; process 1 block | Voice engine swapped to FM (Cerium = Lanthanide) |
| TI-11.1.4 | Continue; send `ElementChanged { old: 58, new: 89 }`; process 1 block | Voice engine swapped to Granular (Actinium = Actinide) |
| TI-11.1.5 | Hold note + sustain pedal; switch element; release pedal; process blocks | Note continues through switch, releases with new element's envelope |
| TI-11.1.6 | Rapid element switches (10 switches in 100ms); process audio | No crashes, no NaN output, voices swap correctly |

### 2.2 Preset Save/Load Flow
**File**: `tests/integration_preset.rs` (new)

| Scenario | Steps | Expected |
|----------|-------|----------|
| TI-11.2.1 | Create processor; set element=79 (Gold), macros=[0.3, 0.7, 0.2, 0.8]; save preset to JSON | JSON contains correct element, macros, patch |
| TI-11.2.2 | Load preset from TI-11.2.1 into new processor instance | Processor state matches saved: element=79, macros match |
| TI-11.2.3 | Load preset with different engine kind (e.g., FM preset into Subtractive engine) | Engine swap occurs; `set_patch` called on new engine |
| TI-11.2.4 | Load corrupt JSON preset | Returns error; processor state unchanged |
| TI-11.2.5 | Save/load round-trip for all 94 elements (loop) | All 94 round-trip successfully |

---

## 3. Manual Tests (Human Verification)

### 3.1 Audio Quality Tests
| Scenario | Steps | Expected |
|----------|-------|----------|
| TM-11.1.1 | Load plugin in DAW; play MIDI note; automate element selector 1→94 over 10 seconds | Smooth timbral transitions; no clicks/pops/dropouts |
| TM-11.1.2 | Hold chord (4 notes); switch element rapidly via UI dropdown | All voices swap engines; chord continues without silence |
| TM-11.1.3 | Enable sustain pedal; play note; switch element; disable sustain | Note sustains through switch, releases with new element's release time |
| TM-11.1.4 | Set macros to extreme values (0.0 or 1.0); switch through all categories | No NaN/Inf output; all categories produce audible sound |
| TM-11.1.5 | Automate Mass macro 0→1 over 5 seconds while holding note | Smooth timbral change (low-end weight increases) |
| TM-11.1.6 | Automate Radiance macro 0→1 while holding note | Smooth spectral shift (brighter/darker) |

### 3.2 UI Tests
| Scenario | Steps | Expected |
|----------|-------|----------|
| TM-11.2.1 | Open plugin UI; click periodic table elements | Element selector parameter updates; audio changes |
| TM-11.2.2 | Automate element selector in DAW; observe UI | Periodic table highlights automated element |
| TM-11.2.3 | Click Hydrogen cell; toggle dual mode (alkali/halogen) | Parameter reflects mode change (if implemented) |
| TM-11.2.4 | Use keyboard navigation (arrow keys) on periodic table; press Enter | Element selected; parameter updates |
| TM-11.2.5 | Click "Save Preset" (if UI button exists); enter name; save | Preset file/blob created |
| TM-11.2.6 | Click "Load Preset"; select saved preset | State restores; UI updates |

### 3.3 VST3 Host Compatibility Tests
| Scenario | Steps | Expected |
|----------|-------|----------|
| TM-11.3.1 | Load plugin in Reaper; scan presets | Factory presets appear in Reaper preset browser |
| TM-11.3.2 | Load plugin in Bitwig; save preset via Bitwig; reload project | Preset recalled correctly |
| TM-11.3.3 | Load plugin in Ableton Live; automate element selector + macros; record/playback | Automation plays back correctly |
| TM-11.3.4 | Run `vst3pluginvalidator` on built plugin | Passes all validation tests |
| TM-11.3.5 | Save DAW project with plugin instance; close DAW; reopen project | Plugin state fully restored |

---

## 4. Performance Tests

| Scenario | Steps | Expected |
|----------|-------|----------|
| TP-11.1.1 | Measure CPU with 64 voices active, element switch every block | CPU increase < 5% vs no switching |
| TP-11.1.2 | Measure allocation rate on audio thread during element switch | Zero allocations (verified with `dhat` or similar) |
| TP-11.1.3 | Measure preset load time (94 factory presets) | Each load < 10ms |

---

## 5. Regression Tests

Run full existing test suite before and after MVP-11:
- `cargo test` — all unit/integration tests pass
- `cargo build --release` — no warnings, no errors
- Voice manager tests (allocation, stealing, sustain, etc.)
- Parameter tests (validation, smoothing, atomic access)
- Element registry tests (all 94 elements, categories, symbols)
- Patch tests (serialization, compatibility)

---

## Test Execution Checklist

### Pre-Implementation (PM/SWE)
- [ ] All unit test scenarios documented above have corresponding test functions
- [ ] Integration test file created: `tests/integration_element_switch.rs`
- [ ] Integration test file created: `tests/integration_preset.rs`

### Post-Implementation (QA)
- [ ] `cargo test` — 100% pass
- [ ] All TC-* unit tests pass
- [ ] All TI-* integration tests pass
- [ ] Manual tests TM-11.1.1 through TM-11.3.5 verified
- [ ] Performance tests TP-11.1.1 through TP-11.1.3 within bounds
- [ ] VST3 validator passes
- [ ] No regressions in existing functionality

---

## Test Data Requirements

### Factory Preset Test Data
Need 94 minimal preset JSON blobs (one per element) for integration tests. Example structure:
```json
{
  "engine_kind": "Subtractive",
  "subtractive": { "waveform": 0, "filter_type": 0, "extra": {} },
  "name": "Hydrogen Default",
  "author": "Periodic Instruments",
  "version": 1
}
```

### Element Switch Test Sequences
Pre-defined sequences for automated testing:
- Category transition sequence: [1, 6, 58, 89, 26, 79, 94] (covers all 10 categories)
- Rapid toggle: [1, 2, 1, 2, 1, 2] (same category, no engine swap)
- Full sweep: 1..94 (all elements)

---

## Acceptance Sign-Off

| Role | Name | Date | Signature |
|------|------|------|-----------|
| PM | | | |
| SWE | | | |
| QA | | | |