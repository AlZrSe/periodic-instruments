# ADR 0003: Host-Safe iced Embedding for VST3 Plugin Editor

**Status:** Accepted  
**Date:** 2026-12-05  
**Deciders:** Product Manager, Lead Engineer  
**Consulted:** QA, On-Call Engineer  

---

## Context

The Periodic Instruments VST3 plugin requires a modern, GPU-accelerated UI framework for its periodic table editor and future per-element detail screens. The team prototyped the UI using **iced 0.12** (Rust native GUI framework) with **wgpu** renderer.

**Problem:** Running iced/winit's event loop inside the DAW host process caused instability and crashes, particularly in **FL Studio on Windows**. The winit event loop conflicts with the host's message pump, leading to:
- Deadlocks on window creation/destruction
- GPU driver resets (TDR) on context sharing
- Crashes on editor open/close cycles
- Threading violations (audio thread blocking on UI)

**Current workaround:** A minimal Win32 child window fallback (`editor_win32.rs`) that draws the periodic table with GDI — no iced, no wgpu, no event loop. This works but is not maintainable for the full feature set.

---

## Decision

**Adopt a dedicated UI thread with iced embedded via raw window handle, using `iced::Application` with host-provided parent window.**

### Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                      DAW Host Process                           │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐  │
│  │  Audio Thread│  │  Host Thread │  │    UI Thread (NEW)   │  │
│  │  (real-time) │  │  (VST3 API)  │  │  (iced/wgpu event    │  │
│  │              │  │              │  │   loop)              │  │
│  │ process()    │◄─┤  edit()      │  │                      │  │
│  │              │  │  spawn()     │──┤  iced::Application   │  │
│  │ Parameter    │  │              │  │  .run()              │  │
│  │ queue (MPSC) │──┤              │  │                      │  │
│  └──────────────┘  └──────────────┘  └──────────────────────┘  │
│         ▲                ▲                    ▲                 │
│         │                │                    │                 │
│         ▼                ▼                    ▼                 │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │              Shared State (Arc + Atomics + Channels)     │  │
│  │  • ParameterValues (AtomicF32, AtomicU8)                 │  │
│  │  • ParamEvent channel (crossbeam_channel bounded 32)     │  │
│  │  • GuiContext / ParamSetter (nice-plug)                  │  │
│  └──────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

### Key Design Points

1. **Dedicated UI Thread**: `editor().spawn()` spawns a new thread running `iced::Application::run()`. The audio thread never runs iced code.

2. **Embedded Window**: iced window created with `window::Settings { parent_window: Some(raw_handle), ... }` where `raw_handle` comes from host's `ParentWindowHandle` (HWND on Windows, NSView on macOS, X11/Wayland on Linux).

3. **Host Message Loop Cooperation**: 
   - On Windows: iced/winit uses `HWND_MESSAGE` or child window; host message pump continues to own the top-level window.
   - iced processes events via its internal winit event loop on the UI thread.
   - No `winit::event_loop::EventLoop::run()` blocking the host thread.

4. **Parameter Sync (Bidirectional)**:
   - **UI → Host**: UI actions send `ParamEvent` via `crossbeam_channel::Sender` to audio thread. Audio thread drains queue in `process()`.
   - **Host → UI**: Host calls `EditorHandle::param_value_changed(id, normalized_value)` which sends a message to iced app via internal channel (or `GuiContext::set_parameter`).
   - **Feedback loop prevention**: UI tracks `needs_parameter_sync` flag; host→UI updates compared with epsilon before re-sending.

5. **Renderer Backend**: wgpu with automatic backend selection (Vulkan/Metal/DX12/GL). Environment variable `WGPU_BACKEND` for override. Software fallback (llvmpipe/WARP) enabled by default.

6. **Lifecycle**:
   - `spawn(parent, gui_context, host)` → creates UI thread, returns `SpawnedEditor` immediately
   - `set_parent(new_parent, window)` → posts reparent message to UI thread
   - Drop `SpawnedEditor` → signals UI thread to shutdown, joins thread

---

## Alternatives Considered

| Approach | Pros | Cons | Verdict |
|----------|------|------|---------|
| **Chosen: Dedicated UI thread + embedded iced** | Isolates iced event loop; host-safe; full iced features; GPU accelerated | Thread management complexity; channel latency (~1ms) | ✅ Selected |
| `iced::advanced::Application` (headless/embedded) | No winit; full control over event loop | Immature API; no multi-window; more boilerplate | ❌ Too early |
| Separate UI process (IPC) | Complete isolation; crash containment | High latency; complex param sync; VST3 not designed for this | ❌ Overkill |
| Keep Win32 fallback + incremental iced | Low risk | Two codebases; no GPU acceleration; not maintainable | ❌ Technical debt |
| Run iced on host thread (nice-plug executor) | Simpler threading | Blocks host message pump; FL Studio crashes | ❌ Proven broken |

---

## Consequences

### Positive
- **Stability**: UI thread crashes cannot take down audio thread or host
- **Performance**: GPU-accelerated rendering; 60fps UI; audio thread unaffected
- **Features**: Full iced widget library, animations, accessibility, responsive layout
- **Maintainability**: Single UI codebase (Rust/iced); no platform-specific drawing code
- **Future-proof**: Screen routing, preset browser, element detail screens all in iced

### Negative / Risks
- **Thread synchronization**: Must ensure `ParamEvent` channel never blocks audio thread (bounded, try_send)
- **Window parenting edge cases**: Hosts may reparent editor during resize; must handle `set_parent`
- **macOS/Linux untested initially**: Windows/FL Studio is primary target; others validated later
- **wgpu compatibility**: Some user GPUs/drivers may lack Vulkan/Metal/DX12 → software fallback required
- **Build complexity**: iced + wgpu + nice-plug version alignment; MSVC + mingw toolchains

### Mitigations
- **Spike first**: Minimal iced editor in vst3-host test harness before full migration
- **Win32 fallback retained** until FL Studio validation passes
- **CI matrix**: Windows (MSVC), Linux (GNU), headless (software renderer)
- **Observability**: Structured logging for UI thread lifecycle, parameter sync, renderer init

---

## Implementation Plan

### Phase 1: Architectural Spike (1-2 days)
- Minimal `IcedEditor` app in `examples/` or `tests/`
- Embed in `vst3-host` harness with parent window
- Verify no crashes on open/close/resize
- Verify parameter sync roundtrip

### Phase 2: Core Implementation (3-5 days)
- `src/plugin/editor_iced.rs` — `IcedEditor`, `IcedEditorHandle`, `IcedEditorWindow`
- `src/ui/mod.rs` — Extend `EditorState`, `EditorMessage`, add `Screen` enum
- Wire `ParamEvent` channel between UI thread and audio thread
- Implement `EditorHandle::param_value_changed` → iced message

### Phase 3: Feature Parity (2-3 days)
- Port periodic table view to new architecture (reuse `PeriodicTableView`)
- Add macro knob panel (Mass, Reactivity, State, Radiance)
- Add Master Gain control
- Hydrogen dual mode toggle
- Keyboard navigation, tooltips, responsive layout

### Phase 4: Host Validation (2-3 days)
- FL Studio Windows: stress test (open/close ×20, resize, project save/load)
- Reaper, Ableton, Bitwig Windows
- Linux headless CI (vst3-host)
- macOS (if available)

### Phase 5: Cleanup & Docs (1 day)
- Remove `editor_win32.rs` (or keep as `#[cfg(feature = "fallback-editor")]`)
- Write ADR (this document)
- Update `README.md` with UI architecture note
- Performance benchmarks → `docs/perf_ui.md`

---

## Validation Criteria (from Acceptance Criteria)

- AC-001/002/003: Embedded in host window (Win/macOS/Linux)
- AC-004: Periodic table renders correctly
- AC-005/006: Element selection ↔ host parameter sync
- AC-007/008: Macro knobs ↔ host parameter sync
- AC-009: Master Gain sync
- AC-010: Hydrogen dual mode
- AC-011: Keyboard navigation
- AC-012: Tooltips
- AC-013: Responsive layout
- AC-014: FL Studio stability (critical)
- AC-015: ParamEvent queue integration
- AC-016: Editor lifecycle
- AC-017: Renderer fallback
- AC-018: Build/tests pass
- AC-019: No audio regressions
- AC-020: Screen routing architecture

---

## References

- nice-plug editor API: `Editor`, `EditorHandle`, `SpawnedEditor`, `GuiContext`, `HostMethods`, `ParentWindowHandle`
- iced 0.12 embedding: `window::Settings::parent_window`, `Application::run`
- wgpu backend selection: `wgpu::Instance::new(InstanceDescriptor { backends, ... })`
- VST3 GUI guidelines: Steinberg VST3 SDK "Editor" chapter
- FL Studio VST3 embedding known issues: Image-Line forum threads, vst3-sdk issues

---

## Sign-off

- [ ] Product Manager: Specification complete, user stories validated
- [ ] Lead Engineer: Architecture feasible, spike successful
- [ ] QA: Test plan covers all acceptance criteria
- [ ] On-Call: CI/CD pipeline supports new build targets

*This ADR supersedes any prior discussion on iced embedding approach. Future changes to embedding strategy require new ADR.*