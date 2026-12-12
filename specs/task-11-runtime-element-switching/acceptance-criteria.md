# Acceptance Criteria — MVP-11: Runtime Element Switching and Patch Loading

## Format
Each criterion is a checklist item with:
- **ID**: Unique identifier for tracing
- **Description**: What must be true
- **Verification**: How to verify (test, manual, inspection)
- **Priority**: P0 (blocker), P1 (required), P2 (nice-to-have)

---

## AC-11.1: Runtime Element Switching

| ID | Description | Verification | Priority |
|----|-------------|--------------|----------|
| AC-11.1.1 | Element selector parameter (index 1) accepts values 1–94 | Unit test: set parameter to each value 1..94, verify `element_id()` returns correct value | P0 |
| AC-11.1.2 | Changing element selector triggers `ElementChanged` event in processor | Unit test: send parameter change, verify queue receives `ElementChanged { old, new }` | P0 |
| AC-11.1.3 | `VoiceManager.set_element()` returns `true` when category changes, `false` when same category | Unit test: call with elements from same category vs different category | P0 |
| AC-11.1.4 | When category changes, all active voices swap to new engine kind | Integration test: play note, switch element to different category, verify `voice.engine_kind()` matches new category's `EngineKind` | P0 |
| AC-11.1.5 | Element switch does not cause audio glitches (clicks, pops, silence > 1 block) | Manual test: hold note, automate element switch rapidly, listen for artifacts | P0 |
| AC-11.1.6 | No allocations on audio thread during element switch | Code inspection: `set_element()` and `create_engine()` use only stack allocations; no `Box::new` on audio thread (engines created on host thread via param queue) | P0 |
| AC-11.1.7 | Sustained notes (sustain pedal held) continue sounding after element switch | Manual test: hold note + sustain, switch element, verify note continues with new timbre | P1 |
| AC-11.1.8 | Element switch works via DAW automation (parameter automation lane) | Manual test: draw automation curve for element selector, playback, verify switching occurs at correct timeline positions | P1 |
| AC-11.1.9 | Element selector parameter info reports correct min=1, max=94, step_count=94, discrete=true | Unit test: `parameter_info(1)` returns correct `ParameterInfoCompat` | P1 |
| AC-11.1.10 | Element selector labels show "1 H", "2 He", ... "94 Pu" | Unit test: `ParameterInfoCompat.labels()` returns 94 strings with correct format | P1 |

---

## AC-11.2: Macro Knob Persistence

| ID | Description | Verification | Priority |
|----|-------------|--------------|----------|
| AC-11.2.1 | Macro knob values (Mass, Reactivity, State, Radiance) persist when switching elements | Manual test: set macros to non-default values, switch element, verify macros unchanged | P0 |
| AC-11.2.2 | Macro knob values are stored in `ParameterValues` atomics and survive element switch | Unit test: set macros via `set_parameter()`, switch element via `set_element_selector()`, read back via `macro_values()` | P0 |
| AC-11.2.3 | Macro knobs default to 0.5 when plugin initializes | Unit test: new `ParameterValues::default()` has all macros = 0.5 | P1 |
| AC-11.2.4 | Macro knob changes are smoothed (10ms time constant) on audio thread | Integration test: automate macro, verify smoothed values change gradually over ~10ms | P1 |

---

## AC-11.3: Element Preset Save

| ID | Description | Verification | Priority |
|----|-------------|--------------|----------|
| AC-11.3.1 | `Patch` struct can be serialized to JSON with all fields | Unit test: `serde_json::to_string(&patch)` succeeds, includes all fields | P0 |
| AC-11.3.2 | `Patch` struct can be deserialized from JSON | Unit test: `serde_json::from_str(json)` returns equivalent `Patch` | P0 |
| AC-11.3.3 | Saved preset includes: atomic number, hydrogen mode, 4 macro values, engine-specific patch | Code inspection: `Patch` struct has all required fields; factory function creates complete preset | P0 |
| AC-11.3.4 | Preset metadata: name, author, version included | Unit test: saved preset has non-empty name, author, version > 0 | P1 |
| AC-11.3.5 | Save function exposed to UI (e.g., "Save Preset" button) | Manual test: UI has save control, clicking it produces valid preset file/blob | P1 |
| AC-11.3.6 | Preset filename convention: `<ElementSymbol>_<PresetName>.vstpreset` or similar | Code inspection / manual test | P2 |

---

## AC-11.4: Element Preset Load

| ID | Description | Verification | Priority |
|----|-------------|--------------|----------|
| AC-11.4.1 | Loading preset restores element selector to preset's atomic number | Unit test: load preset with Z=79, verify `current_element() == 79` | P0 |
| AC-11.4.2 | Loading preset restores 4 macro knob values | Unit test: load preset with macros [0.3, 0.7, 0.2, 0.8], verify `macro_values()` matches | P0 |
| AC-11.4.3 | Loading preset restores engine-specific patch parameters | Unit test: load preset with SubtractivePatch { waveform=Saw, ... }, verify engine receives patch via `set_patch()` | P0 |
| AC-11.4.4 | Loading preset with different category triggers engine swap | Integration test: current=Hydrogen (Subtractive), load Carbon preset (FM), verify voices use FM engine | P0 |
| AC-11.4.5 | Loading preset updates UI periodic table to show loaded element | Manual test: load preset, verify periodic table highlights correct element | P1 |
| AC-11.4.6 | Load function exposed to UI (e.g., "Load Preset" button / file dialog) | Manual test: UI has load control, selecting valid preset restores state | P1 |
| AC-11.4.7 | Loading invalid/corrupt preset fails gracefully (shows error, keeps current state) | Unit test: pass corrupt JSON, verify error returned, state unchanged | P1 |
| AC-11.4.8 | Loading preset for Hydrogen respects dual mode (alkali/halogen) | Unit test: load Hydrogen preset with dual_mode=true, verify UI shows mode toggle | P2 |

---

## AC-11.5: VST3 Preset Compatibility

| ID | Description | Verification | Priority |
|----|-------------|--------------|----------|
| AC-11.5.1 | Plugin implements `IEditController::getComponentState(IBStream*)` | Code inspection: VST3 wrapper has implementation | P0 |
| AC-11.5.2 | Plugin implements `IEditController::setComponentState(IBStream*)` | Code inspection: VST3 wrapper has implementation | P0 |
| AC-11.5.3 | `getComponentState` serializes full plugin state (element, macros, engine patch) | Unit test: call getComponentState, deserialize stream, verify all state present | P0 |
| AC-11.5.4 | `setComponentState` restores full plugin state from stream | Unit test: save state, modify params, call setComponentState, verify all params restored | P0 |
| AC-11.5.5 | DAW preset browser shows plugin presets | Manual test: open DAW preset browser, verify Periodic Instruments presets appear | P0 |
| AC-11.5.6 | DAW project save/recall restores plugin state correctly | Manual test: save DAW project with plugin state, reopen, verify state matches | P0 |
| AC-11.5.7 | Parameter automation recorded by DAW plays back correctly | Manual test: automate element selector + macros, record, playback, verify | P1 |
| AC-11.5.8 | Factory presets appear in DAW preset browser | Manual test: verify 94+ factory presets listed in DAW | P1 |

---

## AC-11.6: Factory Presets

| ID | Description | Verification | Priority |
|----|-------------|--------------|----------|
| AC-11.6.1 | At least 94 factory presets exist (one per element) | Build inspection: count preset resources/files >= 94 | P0 |
| AC-11.6.2 | Each factory preset loads correctly and produces sound | Integration test: iterate all factory presets, load each, trigger note, verify audio output > -inf dB | P0 |
| AC-11.6.3 | Factory preset for element Z matches `docs/elements.md` signature sound description | Manual test: load preset, play, verify timbral character matches "Sound" column | P1 |
| AC-11.6.4 | Factory presets include macro knob values demonstrating element's range | Code inspection: preset macros not all 0.5 (show variety) | P2 |
| AC-11.6.5 | Factory presets are embedded in plugin binary (no external file dependency) | Build inspection: presets compiled as resources via `include_bytes!` or similar | P1 |

---

## Definition of Done Checklist
- [ ] All P0 acceptance criteria verified (automated tests pass)
- [ ] All P1 acceptance criteria verified (manual tests pass)
- [ ] Code compiles with `cargo build --release` (no warnings)
- [ ] All existing tests still pass (`cargo test`)
- [ ] No allocations on audio thread (verified by code review)
- [ ] VST3 plugin loads in host (Reaper, Bitwig, Ableton, etc.)
- [ ] Plugin passes VST3 validator (`vst3pluginvalidator`)
- [ ] Documentation updated if needed (README, docs/)
- [ ] No uncommitted/untracked files in git tree
- [ ] Branch clean, ready for PR