# Task 002: VST3 Plugin Skeleton and Host Lifecycle — Groomed Specification

## Status: GROOMED — Ready for SWE Implementation/Verification

**Groomed by:** Product Manager  
**Date:** 2026-11-29  
**Source Issue:** #2 (MVP-02: VST3 plugin skeleton and host lifecycle)  
**Dependency:** Task 001 (DONE ✅ — code review complete)

---

## Summary

Task 001 (Foundation) implemented the complete VST3 plugin skeleton:
- `nice_plug::Plugin` implementation with metadata, FUID, audio I/O layout
- 5 parameters (Element Selector 1–94, Mass/Reactivity/State/Radiance 0–1)
- Allocation-free audio processor outputting silence
- Editor registration via nice-plug/iced with placeholder view
- Headless test suite (`tests/headless_host.rs`) covering all lifecycle paths
- Cross-platform VST3 bundle creation via `build.rs`

**Task 002 is primarily a VERIFICATION AND HARDENING task** — running the headless suite, fixing any test failures, confirming DAW integration, and closing minor gaps identified in Task 001 code review.

---

## Specification Documents Created

| Document | Path |
|----------|------|
| User Stories | `specs/task-002-vst3-plugin-skeleton/user-stories.md` |
| Acceptance Criteria | `specs/task-002-vst3-plugin-skeleton/acceptance-criteria.md` |
| Test Scenarios | `specs/task-002-vst3-plugin-skeleton/test-scenarios.md` |

All documents follow the template format established in Task 001.

---

## Verification Status (from Task 001 Code Review)

| Category | Total ACs | Code Review ✅ | Needs Build/DAW/Headless 🔄 |
|----------|-----------|----------------|------------------------------|
| AC-001: Instantiation & Lifecycle | 7 | 4 | 3 |
| AC-002: Audio Processing | 7 | 3 | 4 |
| AC-003: Editor/View Lifecycle | 5 | 2 | 3 |
| AC-004: Parameter System | 9 | 4 | 5 |
| AC-005: MIDI Events | 5 | 0 | 5 |
| AC-006: Process Isolation | 4 | 1 | 3 |
| AC-007: Performance | 2 | 0 | 2 |
| AC-008: Cross-Platform Bundle | 4 | 1 | 3 |
| Non-Functional ACs | 7 | 4 | 3 |
| **TOTAL** | **50** | **19** | **31** |

**Key Insight:** 19/50 ACs are already satisfied by code structure (verified in Task 001 code review). The remaining 31 require **execution verification** (headless tests, DAW tests, build, performance).

---

## Gaps to Address (from Task 001 Code Review)

| # | Gap | Location | Priority | Action |
|---|-----|----------|----------|--------|
| 1 | FUID comment mismatch | `src/plugin/mod.rs:31` | Low | Fix comment to match actual bytes |
| 2 | Effects processor allocation in `process()` | `src/fx/mod.rs:256` | Medium | Fix when effects wired (not blocking) |
| 3 | Parameter change processing via `context.parameter_changes()` | `src/plugin/processor.rs` | Low | Acceptable for stub; uses shared `Arc` |
| 4 | Missing explicit `terminate()` | `src/plugin/processor.rs` | Medium | Verify `Drop` suffices; add if needed |
| 5 | DAW integration tests not run | — | High | Move to integration test issue (Task 020) |
| 6 | Variable block size DAW test approach | — | Medium | Use pluginval stress tests or headless suite |

---

## SWE Work Items

### Phase 1: Headless Test Execution & Fixes (Automated)
- [ ] Run `cargo test --features headless --test headless_host` on Windows and Linux
- [ ] Fix any failing headless tests (TS-H03 through TS-H13)
- [ ] Run with `crash-injection` feature for TS-H13 isolation tests
- [ ] Verify JUnit XML output all green

### Phase 2: Build & Code Quality Gates
- [ ] `cargo build --release` on Windows MSVC (local)
- [ ] `cargo build --release` on Linux GNU (CI)
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` clean
- [ ] `cargo fmt --check` clean
- [ ] Fix FUID comment mismatch (`plugin/mod.rs:31`)

### Phase 3: Performance Verification
- [ ] Run process callback benchmark (TS-012.1): target < 1% CPU at 48k/512
- [ ] Run allocation profile (TS-012.2): verify zero allocations in `process()`

### Phase 4: DAW Integration Testing (Manual — Min 2 DAWs)
- [ ] Reaper (Windows or Linux): load, parameters, automation, editor, save/load, bypass
- [ ] Bitwig Studio (Windows or Linux): same tests
- [ ] Optional: Ableton Live / Cubase
- [ ] MIDI learn verification
- [ ] Collect screenshots/recordings as evidence

### Phase 5: Memory Leak Testing
- [ ] 20× load/unload cycles under valgrind (Linux) / Dr. Memory (Windows)
- [ ] Verify no leaks

---

## QA Verification Plan

QA will execute the test scenarios in `specs/task-002-vst3-plugin-skeleton/test-scenarios.md`:

1. **Automated (Headless):** TS-001 through TS-012 → JUnit XML evidence
2. **Manual (DAW):** TS-013 → Screenshots + recordings
3. **Build/CI:** TS-014 → CI logs
4. **Code Quality:** TS-015 → Tool outputs

**Pass Criteria:** All headless tests green + build passes both platforms + clippy/fmt clean + performance target met + ≥2 DAWs verified + no memory leaks.

---

## PM Acceptance Criteria (Post-QA)

PM will perform final acceptance review verifying:
- [ ] Plugin solves the user problem: "loads in DAW, passes audio silently, editor opens"
- [ ] No regressions from Task 001 foundation
- [ ] All user stories (US-001 through US-006) satisfied
- [ ] Documentation (README, docs/elements.md) updated if any user-facing changes
- [ ] Ready for merge to `main` via PR

---

## Branch Strategy

- **Feature branch:** `task/002-vst3-plugin-skeleton` (created from `main`)
- **SWE commits to feature branch only** — never directly to `main`
- **Merge to `main` only via PR** after:
  1. All CI checks pass
  2. QA verification complete
  3. PM acceptance review complete

---

## Related Issues/Tasks

- **Depends on:** Task 001 (DONE)
- **Blocks:** Task 003 (DSP Core), Task 004 (Elements), Task 005 (FX), Task 006 (UI), Task 007 (Presets), Task 008 (MPE)
- **Integration testing:** Task 020 (Pluginval + DAW integration matrix)

---

## Notes for SWE

1. **The implementation is largely complete.** Focus on **running tests and fixing failures**, not writing new code.
2. **Headless test suite is comprehensive** — it covers instantiation, audio processing, parameters, MIDI, state, editor, and process isolation. Run it early and often.
3. **Process isolation tests (TS-H13) require the `crash-injection` feature.** Build with: `cargo test --features "headless,crash-injection" --test headless_host`
4. **If any headless test fails,** investigate whether it's a test bug or implementation gap. The test suite was written against the current implementation.
5. **DAW testing is manual but required.** At minimum Reaper + Bitwig. Document versions.
6. **Performance target is aggressive but achievable** for a silence-output stub. If benchmark fails, profile to find unexpected allocations or work.

---

## Definition of Done (Task 002)

- [ ] All headless test scenarios pass (JUnit XML green)
- [ ] Build passes Windows MSVC + Linux GNU
- [ ] Clippy clean, fmt clean
- [ ] Performance: process callback < 1% CPU at 48k/512
- [ ] Plugin loads in ≥2 DAWs (Reaper + Bitwig)
- [ ] Parameters visible, automatable, MIDI learn works
- [ ] Editor opens/resizes/closes without crash
- [ ] Project save/load restores parameters
- [ ] No memory leaks (20× load/unload)
- [ ] FUID comment fixed
- [ ] PM acceptance review complete

**Then:** Orchestrator merges `task/002-vst3-plugin-skeleton` → `main` via PR, closes GitHub Issue #2.

---

*Grooming complete. Ready for SWE phase.*