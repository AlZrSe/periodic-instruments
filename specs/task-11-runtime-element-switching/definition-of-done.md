# Definition of Done — MVP-11: Runtime Element Switching and Patch Loading

## Overview
This checklist must be 100% complete before the task can be marked "done" and a PR created.

---

## Code Quality

- [ ] **Compiles cleanly**: `cargo build --release` succeeds with zero warnings
- [ ] **All tests pass**: `cargo test` shows 100% pass rate (unit + integration)
- [ ] **No clippy warnings**: `cargo clippy -- -D warnings` passes
- [ ] **Formatted**: `cargo fmt --check` passes
- [ ] **No unsafe code** added without justification and audit
- [ ] **No allocations on audio thread** verified by code review of:
  - `VoiceManager::set_element()`
  - `Processor::drain_param_events()`
  - `Processor::render_voices()`
  - Engine creation paths
- [ ] **Thread safety**: All shared state uses atomics or lock-free structures; no mutexes on audio thread

---

## Functionality

### Runtime Element Switching
- [ ] Element selector parameter (index 1) works for all 94 elements (1–94)
- [ ] Switching elements triggers `ElementChanged` event via parameter queue
- [ ] `VoiceManager.set_element()` correctly detects category changes
- [ ] Active voices swap engines when category changes (Subtractive ↔ FM ↔ Granular ↔ etc.)
- [ ] No audio glitches during switch (verified manually)
- [ ] Sustained notes continue through element switch
- [ ] DAW automation of element selector works correctly

### Macro Knob Persistence
- [ ] Four macro knobs (Mass, Reactivity, State, Radiance) persist across element switches
- [ ] Macro values stored in atomic `ParameterValues` and survive parameter changes
- [ ] Macro smoothing (10ms) works correctly for all four knobs

### Patch Save/Load
- [ ] `Patch` struct serializes to/from JSON correctly (all fields)
- [ ] Save function creates valid preset with: element, hydrogen mode, macros, engine patch, metadata
- [ ] Load function restores all state: element selector, macros, engine patch
- [ ] Loading preset with different engine kind triggers engine swap
- [ ] UI updates to reflect loaded element (periodic table highlights correct element)
- [ ] Invalid/corrupt preset loading fails gracefully with error

### VST3 Preset Compatibility
- [ ] `IEditController::getComponentState` implemented and serializes full state
- [ ] `IEditController::setComponentState` implemented and restores full state
- [ ] DAW preset browser shows plugin presets
- [ ] DAW project save/recall restores plugin state
- [ ] Parameter automation records and plays back correctly
- [ ] `vst3pluginvalidator` passes all tests

### Factory Presets
- [ ] At least 94 factory presets exist (one per element)
- [ ] All factory presets load without error
- [ ] Each factory preset produces audible output matching element's signature sound
- [ ] Factory presets embedded in plugin binary (no external files needed)

---

## Architecture Compliance

- [ ] **No direct commits to main**: Work done on `task/11-runtime-element-switching` branch
- [ ] **Branch from latest main**: Verified `git log --oneline -1` matches `origin/main` at branch creation
- [ ] **Clean git tree**: No uncommitted or untracked files before PR
- [ ] **No duplicate markdown**: Specs in `specs/task-11-*/`, not repo root
- [ ] **DSP core allocation-free**: Verified no `Box::new`, `Vec::new`, `String::new` on audio thread
- [ ] **Polyphony 64 voices**: `MAX_VOICES = 64` unchanged and functional
- [ ] **MPE support**: Not broken by changes (if applicable)

---

## Documentation

- [ ] User stories documented in `specs/task-11-*/user-stories.md`
- [ ] Acceptance criteria documented in `specs/task-11-*/acceptance-criteria.md`
- [ ] Test scenarios documented in `specs/task-11-*/test-scenarios.md`
- [ ] This definition of done in `specs/task-11-*/definition-of-done.md`
- [ ] README updated if new user-facing features (preset save/load UI)
- [ ] `docs/elements.md` kept in sync if any element mappings changed

---

## Verification Evidence

| Criterion | Evidence (link to test output, recording, screenshot) |
|-----------|------------------------------------------------------|
| All unit tests pass | `cargo test` output |
| All integration tests pass | `cargo test --test integration_*` output |
| Manual audio tests | Screen recording or DAW project file |
| VST3 validator passes | Validator log output |
| Factory presets load | Test script output showing 94/94 success |
| No audio thread allocations | Code review notes / dhat output |
| DAW compatibility | Tested in: Reaper, Bitwig, Ableton (list which) |

---

## Sign-Off

| Role | Approved | Date | Notes |
|------|----------|------|-------|
| Product Manager | ☐ | | |
| Software Engineer | ☐ | | |
| QA / Tester | ☐ | | |

---

## Post-Merge (On-Call Engineer)

- [ ] CI/CD pipeline passes (all required jobs: backend-gates, frontend-gates, compose-suite, e2e)
- [ ] No pipeline failures in first 24 hours
- [ ] Issue #11 closed with reference to merged PR