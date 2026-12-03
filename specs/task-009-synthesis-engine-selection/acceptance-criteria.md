# Acceptance Criteria — Task 009: Synthesis Engine Selection per Element Category

## Overview
Each criterion is traceable to a User Story (US-XXX) and must be verifiable by QA with objective evidence (code inspection, headless test output, audio analysis, benchmark logs). Criteria already satisfied by Task 005 are marked **[VERIFIED IN TASK 005]**; new criteria require implementation + verification.

---

## AC-001: EngineKind Enum and VoiceEngine Trait
**Traceability:** US-001 (Engine Kind Enumeration and Voice Engine Trait)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-001.1 | `EngineKind` enum defined with 5 variants: `Subtractive`, `FM`, `Wavetable`, `Granular`, `PhysicalModeling` | Code inspection | `src/core/engine.rs` shows enum |
| AC-001.2 | `VoiceEngine` trait defined with required methods: `render_block`, `note_on`, `note_off`, `set_patch`, `engine_kind` | Code inspection | `src/core/engine.rs` shows trait |
| AC-001.3 | `VoiceEngine` trait is `Send + Sync` | Code inspection | Trait bounds in definition |
| AC-001.4 | No allocations in trait method signatures (no `Vec`, `Box`, `String` in params/returns) | Code inspection + clippy | Method signatures use references/primitives only |
| AC-001.5 | `EngineKind` implements `Copy + Clone + Debug + PartialEq + Eq` | Code inspection | Derive macros on enum |

---

## AC-002: Factory Maps ElementCategory to EngineKind
**Traceability:** US-002 (Factory Maps Element Category to Engine Kind)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-002.1 | `EngineFactory` module exists with `engine_for_category(category: ElementCategory) -> EngineKind` | Code inspection | `src/core/engine_factory.rs` |
| AC-002.2 | All 10 `ElementCategory` variants mapped to correct `EngineKind` per specification table | Code inspection + unit test | Mapping match arms + test coverage |
| AC-002.3 | Factory function `create_engine(kind: EngineKind, sample_rate: f32) -> Box<dyn VoiceEngine>` exists | Code inspection | `src/core/engine_factory.rs` |
| AC-002.4 | `create_engine` returns concrete engine for `Subtractive` and `FM` | Unit test | Test instantiates both |
| AC-002.5 | `create_engine` returns stub engines for `Wavetable`, `Granular`, `PhysicalModeling` | Unit test | Test instantiates all 5 kinds |
| AC-002.6 | Hydrogen (dual mode) defaults to `Subtractive` | Unit test | `engine_for_category(AlkaliMetal) == Subtractive` |
| AC-002.7 | Factory uses `Patch.engine_kind` if present, else derives from category | Code inspection | `create_engine` signature accepts optional patch |

---

## AC-003: Subtractive Engine Produces Sound
**Traceability:** US-003 (Subtractive Engine Produces Sound)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-003.1 | `SubtractiveEngine` struct implements `VoiceEngine` trait | Code inspection | `src/core/engines/subtractive.rs` |
| AC-003.2 | Uses `Oscillator` with `Waveform` from `ElementConfig` | Code inspection | Engine reads `params.element.waveform` |
| AC-003.3 | Uses `Filter` (SVF) with cutoff/resonance from `VoiceParams.effective_cutoff/resonance()` | Code inspection | Engine calls `params.effective_cutoff()` |
| AC-003.4 | Uses `Envelope` (ADSR) with times from `VoiceParams.effective_attack/decay/sustain/release()` | Code inspection | Engine calls envelope methods |
| AC-003.5 | Macro mapping implemented per `docs/elements.md` table | Code inspection + audio test | Mass→decay, Reactivity→cutoff, State→sustain, Radiance→spectral shift |
| AC-003.6 | Per-element base config from `ElementConfig::from_atomic_number()` | Unit test | Different elements produce different timbres |
| AC-003.7 | Audio smoke test: renders non-silent output for note_on + render_block | Headless test (TS-H16.1) | JUnit XML: output RMS > -60 dBFS |
| AC-003.8 | Zero allocations in `render_block` (verified by heaptrack) | Profiler test (TS-H16.7) | Heaptrack report: 0 bytes in render path |
| AC-003.9 | Polyphony: 64 voices each with own engine instance | Code inspection + stress test | `Voice` contains `Box<dyn VoiceEngine>` |

---

## AC-004: FM Engine Produces Sound for Lanthanides
**Traceability:** US-004 (FM Engine Produces Sound for Lanthanides)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-004.1 | `FMEngine` struct implements `VoiceEngine` trait | Code inspection | `src/core/engines/fm.rs` |
| AC-004.2 | 2-operator FM (Carrier + Modulator) with Sine waveforms | Code inspection | Two oscillator instances |
| AC-004.3 | Carrier frequency = note pitch; Modulator = Carrier × Ratio | Code inspection | Ratio calculation in `note_on` |
| AC-004.4 | Ratio controlled by Radiance macro (0.5× to 2.0×) | Unit test + code inspection | `ratio = 0.5 + radiance * 1.5` |
| AC-004.5 | Modulation index controlled by Reactivity macro (0.0 to 10.0) | Unit test + code inspection | `index = reactivity * 10.0` |
| AC-004.6 | Separate ADSR envelopes for Carrier and Modulator | Code inspection | Two `Envelope` instances |
| AC-004.7 | Macro mapping for lanthanide character implemented | Code inspection + audio test | Reactivity→brightness, Radiance→spectral color |
| AC-004.8 | Audio smoke test: renders non-silent output for lanthanide elements (e.g., Ce=58) | Headless test (TS-H16.2) | JUnit XML: output RMS > -60 dBFS |
| AC-004.9 | Zero allocations in `render_block` | Profiler test (TS-H16.7) | Heaptrack report: 0 bytes |

---

## AC-005: Stub Engines Selectable and Tested
**Traceability:** US-005 (Stub Engines Are Selectable and Tested)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-005.1 | `WavetableEngine`, `GranularEngine`, `PhysicalModelingEngine` structs exist | Code inspection | `src/core/engines/stubs.rs` |
| AC-005.2 | All three implement `VoiceEngine` trait | Code inspection | Trait impls present |
| AC-005.3 | `render_block` fills output with silence (0.0) | Unit test | Output buffer all zeros |
| AC-005.4 | `note_on`/`note_off`/`set_patch` are no-op, return `Ok(())` | Unit test | No panic, no side effects |
| AC-005.5 | `engine_kind()` returns correct `EngineKind` variant | Unit test | Match enum variant |
| AC-005.6 | Factory `create_engine` returns stub instances for all three kinds | Unit test | TS-H16.3–H16.5 pass |
| AC-005.7 | Debug builds log "stub" message (optional but helpful) | Code inspection | `#[cfg(debug_assertions)] eprintln!` |

---

## AC-006: Voice Holds Engine; Element Change Swaps Engine
**Traceability:** US-006 (Voice Holds Engine Instance; Element Change Swaps Engine)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-006.1 | `Voice` struct contains `engine: Box<dyn VoiceEngine>` | Code inspection | `src/core/voice.rs` |
| AC-006.2 | On `note_on`: engine created via factory if voice is new | Code inspection | VoiceManager allocates engine |
| AC-006.3 | On element change: engine swapped if `ElementCategory` differs | Headless test (TS-H16.6) | ElementChanged event triggers swap |
| AC-006.4 | Engine swap only on category change, not per note | Code inspection | Category comparison logic |
| AC-006.5 | Render path calls `voice.engine.render_block()` per voice | Code inspection | `processor.rs` render loop |
| AC-006.6 | Old engine dropped cleanly (no memory leaks) | Profiler test (20× load/unload) | Valgrind/Dr. Memory clean |

---

## AC-007: Patch Integration Interface
**Traceability:** US-007 (Patch Integration)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-007.1 | `Patch` struct defined with `engine_kind: EngineKind` and engine-specific params | Code inspection | `src/core/patch.rs` or similar |
| AC-007.2 | `VoiceEngine::set_patch(&mut self, patch: &Patch)` implemented for all engines | Code inspection | Trait impls |
| AC-007.3 | Subtractive/FM engines apply patch params when present | Unit test | Patch round-trip test |
| AC-007.4 | Factory uses `patch.engine_kind` if `Some`, else derives from category | Code inspection | `create_engine` logic |

---

## AC-008: Headless Test Coverage for New Features
**Traceability:** US-001 through US-007 (Verification)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-008.1 | Headless tests extended for engine factory mapping (new TS-H16) | Headless test run | JUnit XML: TS-H16.1–16.6 pass |
| AC-008.2 | Audio smoke tests for Subtractive and FM engines | Headless test run | JUnit XML: RMS > -60 dBFS |
| AC-008.3 | Stub engine instantiation tests | Headless test run | JUnit XML: TS-H16.3–16.5 pass |
| AC-008.4 | Engine swap on element change test | Headless test run | JUnit XML: TS-H16.6 pass |
| AC-008.5 | All existing headless tests (TS-H03–H15) still pass | Headless test run | JUnit XML: full suite green |

---

## AC-009: Cross-Platform Build Verification
**Traceability:** Non-functional

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-009.1 | `cargo build --release` succeeds on Windows MSVC | Local build + CI | Build log |
| AC-009.2 | `cargo build --release` succeeds on Linux GNU | CI | CI log |
| AC-009.3 | `cargo build --release` succeeds on macOS (if runner available) | CI | Build log |

---

## AC-010: Code Quality Gates
**Traceability:** Non-functional

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-010.1 | `cargo clippy --all-targets --all-features -- -D warnings` passes | Command execution | Clippy output |
| AC-010.2 | `cargo fmt --check` passes | Command execution | fmt output |
| AC-010.3 | Zero `unsafe` outside VST3 FFI boundaries | Code inspection | `grep -r unsafe src/` |

---

## AC-011: Performance Benchmarks
**Traceability:** Non-functional (Performance)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-011.1 | Process callback CPU < 1% at 48kHz/512 (64 voices, Subtractive) | Benchmark (TS-010.1) | Benchmark log: ms/block |
| AC-011.2 | Process callback CPU < 1% at 48kHz/512 (64 voices, FM) | Benchmark (TS-010.2) | Benchmark log: ms/block |
| AC-011.3 | Engine render cost per voice per block profiled | Profiler (TS-010.3) | Profiler report |
| AC-011.4 | Zero allocations in `process()` (including engine render) | Heaptrack/dhat (TS-010.4) | Heaptrack report |

---

## Definition of Done (Task 009)

All AC-XXX criteria **must pass** for QA to mark this task as verified. PM acceptance review follows QA verification.

### QA Sign-off Checklist
- [ ] All headless test scenarios (TS-H16 + existing TS-H03 through TS-H15) pass → JUnit XML green
- [ ] Build passes on Windows MSVC and Linux GNU (CI)
- [ ] Clippy clean, fmt clean
- [ ] Performance: process callback < 1% CPU at 48k/512 (both Subtractive and FM)
- [ ] Subtractive engine produces audible output (RMS > -60 dBFS)
- [ ] FM engine produces audible output for lanthanides (RMS > -60 dBFS)
- [ ] Stub engines instantiable, return silence, report correct kind
- [ ] Engine swap on element/category change works
- [ ] Zero allocations in `process()` (heaptrack/dhat)
- [ ] No memory leaks in 20× load/unload cycles (valgrind/Dr. Memory)
- [ ] PM acceptance review complete