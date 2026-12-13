# Definition of Done — Task 013: MIDI Learn and CC Mapping

This document defines the complete criteria for considering Task 013 "done." All items must be satisfied before the task can be marked complete and merged to main.

---

## Code Implementation

### Core MIDI Learn System
- [ ] `MidiCCBinding` struct defined with `channel: u8`, `controller: u8`, `param_index: usize`
- [ ] `MidiLearnBindings` storage (fixed array `[Option<usize>; 2048]` or `HashMap`) for O(1) lookup
- [ ] `MidiLearnState` with per-parameter `learn_active: [bool; 6]` and mutual exclusion logic
- [ ] Learn mode activation/capture/cancel methods in processor
- [ ] CC event handling in `process_midi_events()` — lookup binding, scale value, update atomic parameter
- [ ] CC value scaling functions for each parameter type (gain, element, macros)
- [ ] Smoothing integration: CC updates feed into existing `SmoothedParam` infrastructure

### Parameter System Integration
- [ ] `ParameterValues` extended with atomic storage for CC-driven parameter targets
- [ ] Audio thread reads CC atomics in `process()` before render — zero locks
- [ ] Host thread (UI) writes binding configuration via `Arc<Mutex<MidiLearnBindings>>`
- [ ] Binding config snapshot copied to audio thread at safe points (not in `process()`)

### State Serialization (VST3 + JSON)
- [ ] `Patch` struct extended with `midi_learn_bindings: Vec<MidiCCBinding>` field
- [ ] `SerializableMidiCCBinding` for JSON serialization
- [ ] `get_component_state()` includes MIDI learn bindings in VST3 binary format
- [ ] `set_component_state()` restores MIDI learn bindings from VST3 binary
- [ ] JSON preset serialization/deserialization includes bindings
- [ ] Backward compatibility: presets without bindings load gracefully (empty bindings)
- [ ] Preset version handling for migration

### UI Integration (VSTGUI)
- [ ] "Learn" button per parameter (6 total) in editor
- [ ] Learn mode visual indicator (button state change, "Listening..." label)
- [ ] Binding display label showing assigned CC (e.g., "CC 74" or "Ch 1 CC 1")
- [ ] "Clear" button per parameter
- [ ] "Clear All" button
- [ ] Current CC value display when bound (read-only)
- [ ] Parameter edit controller updated to handle learn/clear actions

---

## Testing

### Headless Tests (Automated)
- [ ] TS-H16: Learn mode activation, mutual exclusion, capture, auto-exit, cancellation
- [ ] TS-H17: Binding storage — many-to-one, one-to-one overwrite, clear specific, clear all, lookup
- [ ] TS-H18: CC value scaling — Master Gain, Element Selector, 4 Macros; smoothing convergence, ramp tracking
- [ ] TS-H19: MIDI validation — invalid channel/CC rejected, learn captures channel, channel-specific match, omni (if implemented)
- [ ] TS-H20: State save/restore — VST3 component state, JSON round-trip, backward compat, 3× round-trip
- [ ] All regression tests (TS-H03 through TS-H15) still pass

### Performance Benchmarks
- [ ] Process callback < 1% CPU at 48kHz/512 with active CC bindings
- [ ] CC processing cost < 0.01% CPU per block
- [ ] Zero allocations in `process()` (heaptrack/dhat verified)

### DAW Integration (Manual)
- [ ] Reaper: Learn flow works, bindings persist project save/load, CC control smooth
- [ ] Bitwig: Same as Reaper
- [ ] Audio render: CC automation sweep produces no zipper noise/clicks
- [ ] UI Clear/Unlearn/Clear All functional
- [ ] User preset save/load includes bindings

### Code Quality
- [ ] `cargo build --release` passes (Windows MSVC, Linux GNU)
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` passes
- [ ] `cargo fmt --check` passes
- [ ] Zero `unsafe` outside VST3 FFI boundaries
- [ ] No `Mutex`/`RwLock` in audio thread path

---

## Documentation

- [ ] `docs/midi_learn.md` created with:
  - User guide: how to use MIDI learn
  - CC mapping table (default/unassigned)
  - Reserved CC list (0, 32, 38, 121–127)
  - Channel handling explanation (omni vs. specific)
  - Troubleshooting
- [ ] `README.md` updated with MIDI learn feature summary
- [ ] Code comments for public MIDI learn APIs
- [ ] CHANGELOG.md entry for v0.1.0 (or current version)

---

## Process Compliance

- [ ] Work done on feature branch `task/13-midi-learn-cc-mapping` (not main)
- [ ] No direct commits to main
- [ ] Git tree clean before PR (no uncommitted/untracked changes)
- [ ] No duplicate `.md` files in repo root (specs in `specs/task-13-midi-learn-cc-mapping/`)
- [ ] PR created from feature branch to main after all CI checks pass
- [ ] Corresponding GitHub Issue #13 closed
- [ ] PM acceptance review completed and documented

---

## Sign-offs

| Role | Name | Date | Signature |
|------|------|------|-----------|
| Software Engineer (Implementation) | | | |
| QA / Tester (Verification) | | | |
| Product Manager (Acceptance) | | | |
| On-Call Engineer (CI/CD) | | | |

---

## Notes

- **Time constant**: Default smoothing 10 ms matches Task 003 parameter automation
- **Channel handling**: Default implementation uses channel-specific bindings; omni mode optional
- **Reserved CCs**: Allowed but documented; user can override if needed
- **Polyphony**: MIDI learn is global (per plugin instance), not per-voice
- **MPE**: Out of scope — separate task