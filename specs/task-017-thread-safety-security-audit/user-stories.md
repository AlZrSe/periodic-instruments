# User Stories — Task 017: Thread-safety and security audit

**Source issue:** #17 (`MVP-17`)
**Status:** GROOMED
**Labels:** `mvp`, `security`, `thread-safety`
**Dependencies:** #4 (done), #11 (open), #13 (open), #16 (open) → **blocked until those are done** (see AGENTS.md dependency rule).

## Context

The plugin runs on three threads: the host/UI thread, the audio thread, and (in CI) test threads. AGENTS.md requires the DSP core to be allocation-free on the audio thread. Known risk points found during grooming:

- `src/plugin/parameters.rs`: `unsafe { std::mem::transmute::<u8, Element>(n) }` in `Element::from_atomic_number`.
- `src/plugin/processor.rs::render_voices()`: `vec![0.0f32; block_size * 2]` per block.
- `src/fx/mod.rs::EffectsProcessor::process()`: `vec![0.0f32; output.len()]` per block.
- Raw Win32 FFI and `unsafe extern "system"` declarations in `src/plugin/editor_win32.rs`.
- `crossbeam_channel` queues between host and audio thread.
- No fuzz targets, no `cargo audit` in CI, no `docs/security.md`.

## User Stories

### US-017-001: Prove the audio path is allocation-free
**As a** plugin architect
**I want** a test that fails if any allocation happens on the audio thread
**So that** the AGENTS.md rule is enforced, not aspirational.

**Details:**
- A counting global allocator behind a test feature (`#[global_allocator]` in an integration test or a dedicated `tests/allocation_audio_path.rs`).
- Exercise `process()` with notes, parameter changes, element switches, MIDI CCs, and FX enabled.
- Known offenders (#11/#10) must be fixed or explicitly excluded with a linked issue.

### US-017-002: Data-race audit
**As a** plugin architect
**I want** the concurrent paths audited and stress-tested
**So that** no data race exists between host, UI and audio threads.

**Details:**
- Document the shared state and its synchronization (atomics with orderings, channel queues, Arc usage).
- Run Miri/loom where feasible for the lock-free structures; TSan on Linux CI for integration tests.
- Stress: concurrent parameter writes + MIDI + element switches.

### US-017-003: Fuzz MIDI and parameter input
**As a** security engineer
**I want** fuzz targets for MIDI event parsing and parameter updates
**So that** malformed host/controller data cannot panic or corrupt state.

**Details:**
- `cargo-fuzz` targets: `convert_note_event`, `MidiEvent` handling, `ParameterValues::set_parameter`, state deserialization.
- Arbitrary channel/note/cc/value/data; assert no panic, no NaN propagation into output.
- Seed corpus from the test suite; run in CI for a bounded time and nightly for longer.

### US-017-004: Dependency audit
**As a** security engineer
**I want** `cargo audit` (or `cargo deny`) in CI
**So that** vulnerable dependencies are caught.

**Details:**
- Add the audit job with a committed `deny.toml`/allow-list; documented exceptions with expiry.
- License check (MIT OR Apache-2.0 compatible) via `cargo deny`.

### US-017-005: Unsafe review and security notes
**As a** developer
**I want** every `unsafe` block documented with a SAFETY comment and a written security posture
**So that** reviewers can reason about soundness.

**Details:**
- Inventory all `unsafe` (transmute, Win32 FFI, cxx bridge, allocator test) and add `// SAFETY:` justifications.
- Replace the `Element` transmute with a safe match or `TryFrom` if feasible.
- `docs/security.md`: threat model (host-provided data is untrusted), known limitations, unsafe inventory, fuzz/audit status.

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| No panic on malformed input | All external inputs validated. |
| Audit overhead | Instrumentation only in test/CI builds. |
| CI time | Fuzz smoke and audit within the CI budget. |

## Out of Scope

- Fixing every allocation found (file follow-up issues; #10/#11 own the known ones).
- macOS/Linux GUI windowing audit beyond what CI covers.
- Cryptographic review (no crypto is used).

## Definition of Ready (for SWE)

- [ ] #11, #13, #16 done (dependency rule).
- [ ] This spec approved.
- [ ] `cargo-fuzz` and TSan available in CI.
