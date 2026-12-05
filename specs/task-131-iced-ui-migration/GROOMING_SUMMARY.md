# Task 131 Grooming Summary

**Issue:** #131 — UI: Migrate plugin editor to iced framework with host-safe audio control integration  
**Groomed by:** Product Manager  
**Date:** 2026-12-05  
**Status:** GROOMED — Ready for SWE Implementation  

---

## Specification Documents Created

| Document | Path |
|----------|------|
| User Stories | `specs/task-131-iced-ui-migration/user-stories.md` |
| Acceptance Criteria | `specs/task-131-iced-ui-migration/acceptance-criteria.md` |
| Test Scenarios | `specs/task-131-iced-ui-migration/test-scenarios.md` |
| Architectural Decision Record | `docs/adr/0003-iced-host-safe-embedding.md` |

---

## Key Technical Decisions

### 1. Host-Safe iced Embedding Approach
**Decision:** Dedicated UI thread running `iced::Application::run()` with embedded window via `raw-window-handle` parent.

**Rationale:**
- Proven blocker: winit event loop in DAW process crashes FL Studio
- Audio thread must never run UI code (real-time constraint)
- nice-plug provides `GuiContext`, `HostMethods`, `ParentWindowHandle` for proper host integration
- iced 0.12 supports `window::Settings::parent_window` for embedding

### 2. Threading Model
```
Audio Thread (real-time)          UI Thread (new)              Host Thread (VST3 API)
      │                               │                              │
      │  ParamEvent queue (MPSC)      │                              │
      ├──────────────────────────────►│                              │
      │                               │  iced::Application::run()   │
      │                               │  (winit event loop)         │
      │                               │                              │
      │  EditorHandle::param_         │                              │
      │  value_changed()              │                              │
      │◄──────────────────────────────┤                              │
      │                               │                              │
```

### 3. Parameter Sync Strategy
- **UI → Host:** User interactions send `ParamEvent` via bounded `crossbeam_channel` to audio thread; audio thread drains in `process()`
- **Host → UI:** `EditorHandle::param_value_changed(id, normalized)` posts message to iced app
- **Feedback prevention:** `needs_parameter_sync` flag + epsilon comparison on host→UI updates

### 4. Renderer Fallback
- wgpu automatic backend selection (Vulkan/Metal/DX12/GL)
- `WGPU_BACKEND` env var for testing/override
- Software renderer (llvmpipe/WARP) as fallback
- Clear error UI if all backends fail — no process crash

### 5. Screen Routing Architecture (Future-Proof)
- `EditorState` holds navigation stack
- `Screen` enum: `PeriodicTable`, `ElementDetail(u8)`, `PresetBrowser`, `Settings`
- `EditorMessage::NavigateTo(Screen)` / `NavigateBack`
- Periodic table is root screen (reuses existing `PeriodicTableView`)

---

## User Stories Summary (12 stories)

| ID | Title | Priority |
|----|-------|----------|
| US-001 | Periodic Table Element Selection in DAW | Critical |
| US-002 | Macro Knob Control from UI | Critical |
| US-003 | Master Gain Control from UI | High |
| US-004 | Embedded Editor in DAW Plugin Window | Critical |
| US-005 | Stable Operation in FL Studio (Windows) | Critical |
| US-006 | Hydrogen Dual Mode Toggle | High |
| US-007 | Keyboard Navigation & Accessibility | Medium |
| US-008 | Tooltips & Element Info | Medium |
| US-009 | Responsive UI at Different Sizes | High |
| US-010 | DAW Host Parameter Automation | Critical |
| US-011 | Clean Architecture for Future Screens | High |
| US-012 | Fallback on GPU/Renderer Failure | Medium |

---

## Acceptance Criteria Summary (20 criteria)

| ID | Area | Criticality |
|----|------|-------------|
| AC-001 | Windows host embedding | Critical |
| AC-002 | macOS host embedding | High |
| AC-003 | Linux host embedding | High |
| AC-004 | Periodic table render fidelity | Critical |
| AC-005 | UI→Host element selection | Critical |
| AC-006 | Host→UI element selection (automation) | Critical |
| AC-007 | UI→Host macro knobs | Critical |
| AC-008 | Host→UI macro knobs (automation) | Critical |
| AC-009 | Master Gain sync | High |
| AC-010 | Hydrogen dual mode | High |
| AC-011 | Keyboard navigation | Medium |
| AC-012 | Tooltips | Medium |
| AC-013 | Responsive layout | High |
| AC-014 | FL Studio stability stress test | Critical |
| AC-015 | ParamEvent queue integration | Critical |
| AC-016 | Editor lifecycle (spawn/close/reparent) | Critical |
| AC-017 | Renderer fallback | Medium |
| AC-018 | Build & tests pass | Critical |
| AC-019 | No audio regressions | Critical |
| AC-020 | Screen routing architecture | High |

---

## Test Scenarios Summary (15 scenarios)

| ID | Type | Coverage |
|----|------|----------|
| TS-001 | Unit | Periodic table logic (existing + new) |
| TS-002 | Unit | Editor state & screen routing |
| TS-003 | Unit | Parameter sync logic |
| TS-004 | Integration | Headless editor spawn (vst3-host) |
| TS-005 | Integration | vst3-host harness (real VST3 host) |
| TS-006 | Manual | FL Studio Windows stability |
| TS-007 | Manual | Reaper/Ableton/Bitwig Windows |
| TS-008 | Manual | macOS hosts (if available) |
| TS-009 | Manual | Linux hosts / CI headless |
| TS-010 | Auto+Manual | Renderer fallback |
| TS-011 | Auto | Golden-file audio regression |
| TS-012 | Bench | Performance benchmarks |
| TS-013 | CI | Code quality gates |
| TS-014 | Manual | Accessibility spot check |
| TS-015 | Review | Screen routing architecture |

---

## Risk Assessment

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| iced/winit conflicts with host message pump | High | Critical | Dedicated UI thread; spike validation first |
| FL Studio parenting edge cases | High | Critical | Early FL Studio testing; Win32 fallback retained |
| Parameter sync feedback loops | Medium | High | `needs_parameter_sync` flag; epsilon guards |
| GPU renderer unavailable | Low | Medium | Software fallback; `WGPU_BACKEND` override |
| macOS/Linux embedding untested | Medium | Medium | CI matrix; document as known gaps initially |

---

## Dependencies

- **Depends on:** Task 003 (Parameter System — DONE ✅), Task 008 (Property-to-DSP Mapping — DONE ✅), Task 010 (UI: Periodic Table View — DONE ✅)
- **Blocks:** Task 011 (Preset Browser), Task 012 (Per-Element Detail Screens), Task 020 (Pluginval + DAW Integration Matrix)

---

## Branch Strategy

- **Feature branch:** `task/131-iced-ui-migration` (to be created from latest `main`)
- **SWE commits to feature branch only**
- **Merge to `main` only via PR** after:
  1. All CI checks pass
  2. QA verification complete
  3. PM acceptance review complete

---

## SWE Work Breakdown (from Acceptance Criteria)

### Phase 1: Architectural Spike (1-2 days)
- [ ] Minimal iced editor in test harness
- [ ] Verify embedding in vst3-host
- [ ] Verify parameter sync roundtrip
- [ ] Test FL Studio (if available) or document approach

### Phase 2: Core Implementation (3-5 days)
- [ ] `src/plugin/editor_iced.rs` — IcedEditor, IcedEditorHandle, IcedEditorWindow
- [ ] `src/ui/mod.rs` — Screen enum, navigation, extended EditorState/EditorMessage
- [ ] ParamEvent channel wiring (UI thread ↔ audio thread)
- [ ] EditorHandle::param_value_changed → iced message

### Phase 3: Feature Parity (2-3 days)
- [ ] Periodic table view integration (reuse PeriodicTableView)
- [ ] Macro knob panel (4 knobs)
- [ ] Master Gain control
- [ ] Hydrogen dual mode toggle
- [ ] Keyboard navigation, tooltips, responsive layout

### Phase 4: Host Validation (2-3 days)
- [ ] FL Studio Windows stress test
- [ ] Reaper, Ableton, Bitwig Windows
- [ ] Linux headless CI
- [ ] macOS (if runner available)

### Phase 5: Cleanup & Docs (1 day)
- [ ] Remove/feature-gate editor_win32.rs
- [ ] Update ADR with implementation details
- [ ] Performance benchmarks → docs/perf_ui.md
- [ ] README.md architecture note

---

## Definition of Done (Task 131)

- [ ] All AC-001 through AC-020 verified by QA with evidence
- [ ] PM acceptance review complete (user perspective validation)
- [ ] Spec documents match implementation
- [ ] ADR `docs/adr/0003-iced-host-safe-embedding.md` finalized
- [ ] Feature branch clean (no uncommitted/untracked files)
- [ ] PR created to `main` with all CI checks passing
- [ ] GitHub Issue #131 closed with reference to PR

---

## Next Steps

1. **Orchestrator:** Create feature branch `task/131-iced-ui-migration` from latest `main`
2. **Orchestrator:** Update GitHub Issue #131 label to `in-progress` and add `running` label
3. **SWE:** Begin Phase 1 spike (architectural validation)
4. **PM:** Available for clarification during implementation
5. **QA:** Prepare test environments (FL Studio trial, vst3-host CI)

---

*Grooming complete. Specification ready for SWE implementation.*