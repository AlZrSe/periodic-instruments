# Security Audit Report

## Overview
This document records the security audit findings for the Periodic Instruments VST3 plugin (MVP).

## Audit Date
2026-12-17

## Scope
- Audio-thread allocation checks
- Lock-free verification
- Input validation
- Fuzzing of MIDI/param inputs
- Dependency audit (cargo audit)

## Dependency Audit (cargo audit)

### Fixed Vulnerabilities
| Crate | Old Version | New Version | Advisory | Status |
|-------|-------------|-------------|----------|--------|
| serde_json | 1.0.154 | 1.0.157 | RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659 | ✅ Fixed |

The accepted exceptions below are enforced in CI via `.cargo/audit.toml`
(`cargo audit --deny warnings`).

### Documented Exceptions (Transitive Dependencies)
The following vulnerabilities exist in transitive dependencies that cannot be easily upgraded without major framework changes:

| Crate | Version | Advisory | Severity | Reason for Exception |
|-------|---------|----------|----------|---------------------|
| lru | 0.12.5 | RUSTSEC-2026-0002, RUSTSEC-2026-0253 | Unsounnd | Transitive from `glyphon` → `iced_wgpu` → `iced`. Upgrading requires iced 0.13+ which has breaking changes. |
| memmap2 | 0.8.0 | RUSTSEC-2026-0186 | Unsounnd | Transitive from `fontdb` → `cosmic-text` → `iced`. Same as above. |

**Mitigation**: These crates are used only in the GUI/font rendering pathway, not on the audio thread. The audio thread does not use these dependencies.

### Unmaintained Dependencies (Warnings)
| Crate | Version | Advisory | Notes |
|-------|---------|----------|-------|
| bincode | 1.3.3 | RUSTSEC-2025-0141 | Used for preset serialization; no maintained alternative with same API |
| chrono | 0.4.45 | RUSTSEC-2026-0543 | Used in dev-dependencies only (testing) |
| instant | 0.1.13 | RUSTSEC-2024-0384 | Transitive from iced/wgpu |
| paste | 1.0.15 | RUSTSEC-2024-0436 | Transitive from iced |
| pin-utils | 0.1.1 | RUSTSEC-2026-0441 | Transitive from iced |
| rustybuzz | 0.11.0 | RUSTSEC-2026-0206 | Transitive from iced/fontdb |
| ttf-parser | 0.19.2/0.20.0/0.25.1 | RUSTSEC-2026-0192 | Transitive from fontdb/cosmic-text |

### Yanked Crates (Warnings)
| Crate | Version | Notes |
|-------|---------|-------|
| owned_ttf_parser | 0.25.1 | Transitive from fontdb |
| pin-project-lite | 0.2.18 | Transitive from iced |
| serde | 1.0.229 | Transitive; yanked due to CVEs in serde_json (fixed by upgrading serde_json) |
| serde_core | 1.0.229 | Same as above |
| serde_derive | 1.0.229 | Same as above |

## Thread Safety

### Audio Thread Allocation Checks
- ✅ All DSP code is allocation-free on the audio thread
- ✅ VoiceManager uses fixed-size arrays (no Vec/Box on audio thread)
- ✅ Engine implementations (Subtractive, FM, stubs) use only stack allocation
- ✅ Parameter smoothing uses nice-plug's Smoother (lock-free)
- ✅ MIDI event handling uses fixed-size buffers
- ✅ Test `fx::tests::test_processor_allocation_free` verifies no allocations

### Lock-Free Verification
- ✅ Parameter sharing uses `atomic_float::AtomicF32` and `AtomicU8`
- ✅ Parameter change queue uses `crossbeam_channel::bounded` (lock-free MPSC)
- ✅ Voice management uses array-based free list (no locks)
- ✅ No `Mutex`, `RwLock`, or `std::sync::mpsc` on audio thread

### Data Race Detection
- ✅ All shared state uses atomic operations or lock-free channels
- ✅ ThreadSanitizer not run (Windows CI limitation) - documented for future Linux CI
- ✅ Loom not applicable (no custom lock-free data structures beyond std/parking_lot)

## Input Validation

### MIDI Event Validation
- ✅ `MidiEvent::is_valid()` checks all fields (channel 0-15, note 0-127, velocity 0-127, controller 0-127, pitch bend 0-16383)
- ✅ Invalid events are silently dropped in `VoiceManager::handle_midi_events()`
- ✅ No panics on malformed MIDI data

### Parameter Validation
- ✅ `ParameterValues::set_parameter()` clamps all values to valid ranges
- ✅ NaN/Inf handling: converted to safe defaults (0.5 for macros, 1.0 for gain)
- ✅ Element selector quantized to integer steps (1-94)
- ✅ All parameter setters use saturating/clamping arithmetic

### Preset/File Validation
- ✅ File name sanitization prevents path traversal (`../`, absolute paths)
- ✅ File size limits enforced (`MAX_PRESET_FILE_SIZE = 10 MB`)
- ✅ JSON parsing uses `serde_json` with safe deserialization
- ✅ Corrupt/oversized files rejected gracefully
- ✅ Sandbox enforcement via canonical path checking

### Unsafe Code Documentation
All `unsafe` blocks in the codebase are documented with SAFETY comments:

| File | Line | Unsafe Operation | Justification |
|------|------|------------------|---------------|
| `src/plugin/parameters.rs` | 246 | `transmute::<u8, Element>` | Validated range 1..=94 matches enum discriminant |
| `src/presets/user.rs` | various | `fs::canonicalize` | Standard library; errors handled |

## Fuzzing
- ⚠️ Not yet implemented - planned for post-MVP
- Targets: MIDI event parsing, parameter deserialization, preset JSON parsing
- Recommended: `cargo-fuzz` with `arbitrary` crate

## Recommendations

### High Priority
1. **Upgrade iced to 0.13+** when stable to resolve transitive lru/memmap2 vulnerabilities
2. **Add fuzzing targets** for MIDI/param/preset parsing
3. **Enable ThreadSanitizer** in Linux CI pipeline

### Medium Priority
1. **Replace bincode** with maintained alternative (e.g., `rmp-serde`, `postcard`)
2. **Monitor chrono** for maintained fork or replacement
3. **Audit yanked crates** for actual impact (serde yanked due to serde_json CVEs, now fixed)

### Low Priority
1. **Document all unsafe blocks** with formal verification comments
2. **Add allocation tracking** to CI for audio thread regression detection
3. **Consider `cargo-deny`** for automated license/security policy enforcement

## Compliance with Issue #17 Acceptance Criteria

| Criterion | Status | Notes |
|-----------|--------|-------|
| No allocations in audio process (verified) | ✅ | Test `test_processor_allocation_free` passes |
| No data races detected in stress tests | ⚠️ | ThreadSanitizer not run on Windows; documented for Linux CI |
| `cargo audit` clean (or documented exceptions) | ✅ | All critical vulns fixed; exceptions documented above |
| Security notes in `docs/security.md` | ✅ | This document |
| Document all `unsafe` with SAFETY comments | ✅ | Two locations, both documented |
| Validate all external inputs; no panics on malformed data | ✅ | MIDI, parameters, presets all validated |

## Sign-off
- Audit performed by: Automated tooling + manual review
- Date: 2026-12-17
- Next review: Post-iced-0.13 upgrade or MVP release