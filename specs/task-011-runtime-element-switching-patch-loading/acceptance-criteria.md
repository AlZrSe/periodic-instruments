# Acceptance Criteria — Task 011: Runtime element switching and patch loading

**Source issue:** #11 · Traceability: US-011-001 … US-011-004

## AC-011-001: Single source of truth (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | The element-change flow (host → queue → audio thread → readers) is documented in a module comment | Code inspection | Review notes |
| 2 | After a switch, `ParameterValues::element_id()`, processor `current_element()` and voice-manager state agree | Test: set param, process one block, assert all three | Test output |
| 3 | Invalid ids (0, 95, 255) are rejected or clamped before use | Unit test | Test output |

## AC-011-002: Precomputed patches, no per-block allocation (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | `render_voices()` contains no `vec!` / `Box::new` / heap growth | Code inspection | Review notes |
| 2 | Scratch buffer is pre-allocated for `MAX_BLOCK_SIZE` and reused | Code inspection | Review notes |
| 3 | No `create_patch` call on the audio thread per block | `rg 'create_patch' src/` review | Search output |
| 4 | Counting-allocator test: 100 blocks ⇒ 0 allocations | Allocation harness | Test output |
| 5 | Precomputation for all 94 elements happens in `activate()` or a documented off-audio-thread path | Code inspection | Review notes |

## AC-011-003: Click-free reset (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Switch is applied only at a block boundary | Code inspection + test | Review notes |
| 2 | Old-element voices are reset or faded with a max fade of 5 ms | Test: max sample-to-sample delta below threshold after switch | Test output |
| 3 | No stale engine state: new element starts from a clean envelope/phase | Test: render after switch matches a fresh instance within tolerance | Test output |
| 4 | Held-note and sustain-pedal behavior is documented and tested | Review + test | Test output |

## AC-011-004: Automation parity (US-004)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | UI and automation produce identical output for the same element sequence | Test: render both paths, compare buffers | Test output |
| 2 | Recording + playback of Element Selector automation reproduces the switch | Headless host test | Test output |

## AC-011-005: Stress and stability

- [ ] 1000 rapid switches (alternating H ↔ Pu) while playing: no panic, no NaN, no unbounded memory growth.
- [ ] Switch during release phase: no crash.
- [ ] `cargo test --lib` green; clippy and fmt clean.

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; no unrelated changes.
