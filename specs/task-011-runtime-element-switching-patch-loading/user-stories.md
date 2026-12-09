# User Stories — Task 011: Runtime element switching and patch loading

**Source issue:** #11 (`MVP-11`)
**Status:** GROOMED
**Labels:** `mvp`
**Code today:** `ParamEvent::ElementChanged` exists (`src/plugin/processor.rs`), `drain_param_events()` calls `VoiceManager::set_element()`, and `update_element_if_changed()` only logs. `render_voices()` builds a patch and allocates `vec![0.0f32; block_size * 2]` **every block**.

## Context

Element switching is half-wired: the host parameter is mirrored into an atomic, a queue event updates the voice manager, but patch/FX loading is recomputed per block and the render path allocates. AGENTS.md requires an allocation-free audio thread and block-boundary application.

## User Stories

### US-011-001: Single source of truth for the current element
**As a** plugin architect
**I want** one authoritative `current_element` owned by the audio thread
**So that** host parameters, UI, and engine never disagree.

**Details:**
- Today the element lives in `ParameterValues::element_selector` (atomic), `PeriodicInstrumentsProcessor::current_element`, `PreviousParamValues::element_selector`, and `VoiceManager`'s internal state.
- Define the flow: host/UI writes parameter → `sync_host_params()` detects the change → `ParamEvent::ElementChanged` queued → `drain_param_events()` applies it at the block boundary → atomics updated for readers.
- Document which side is authoritative at each point.

### US-011-002: Precomputed per-element patches, zero per-block allocation
**As a** plugin architect
**I want** all 94 element patches and FX configs precomputed at `activate()` (or lazily but off the audio thread)
**So that** `render_voices()` never allocates and never re-derives a patch per block.

**Details:**
- Remove `let mut stereo_buffer = vec![0.0f32; block_size * 2];` from `render_voices()`; pre-allocate one scratch buffer for `MAX_BLOCK_SIZE`.
- Remove the per-block `create_patch(spec, MacroKnobs::DEFAULT)`; keep an array of 94 `VoiceParams`/patch descriptors built at activate.
- Macro smoothing still applies per block, but it writes into a pre-allocated `VoiceParams`.

### US-011-003: Click-free voice reset on element change
**As a** musician
**I want** voices to be reset/released cleanly when I switch elements
**So that** the old element's tail does not bleed into the new instrument and there are no clicks or stale state.

**Details:**
- On `ElementChanged`, apply at the next block boundary only.
- Reset or fast-release voices that belong to the old engine; document the chosen policy (hard reset vs short fade) and max fade length (e.g. 5 ms).
- Do not reset the new element's state after the switch.
- Sustain pedal and held notes: define behavior (recommended: held notes re-trigger with the new patch, or are released; document it).

### US-011-004: Automation-driven switching
**As a** producer
**I want** Element Selector automation to switch elements exactly like the UI does
**So that** recorded automation reproduces the same sound.

**Details:**
- Both paths must go through the same queue event.
- Invalid element ids (0, >94, NaN) are rejected/clamped before applying.

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Latency | Switch applied within one block (≤ `max_block_size` samples). |
| Allocation | Zero allocations in `process()` after warm-up. |
| Thread safety | SPSC/MPSC lock-free queue; no mutex on the audio thread. |
| Determinism | Same automation ⇒ same output. |

## Out of Scope

- New engines or patches per element (data comes from #6–#9).
- UI animation of the switch (covered by #130).
- FX chain content (covered by #10).

## Dependencies

- Depends on #3 (parameter system, done), #8 (mapping, done), #9 (engine selection, done), #10 (FX framework, open).
- Blocks #15.

## Definition of Ready (for SWE)

- [ ] This spec approved.
- [ ] #10 merged (or the FX part of the switch stubbed behind a documented TODO).
- [ ] Voice-reset policy agreed.
