# Acceptance Criteria — Task 006: Element Data Model and Registry

## Overview
Each criterion is traceable to a User Story (US-XXX) and must be verifiable by QA with objective evidence (unit test logs, code inspection, static analysis).

---

## AC-001: ElementCategory Enum (Block Classification)
**Traceability:** US-001 (ElementCategory Enum)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-001.1 | `ElementCategory` enum exists in `src/elements/spec.rs` with variants `SBlock`, `PBlock`, `DBlock`, `FBlock` | File inspection | `cat src/elements/spec.rs` |
| AC-001.2 | Derives: `Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize` | Code inspection | `#[derive(...)]` on enum |
| AC-001.3 | Exhaustive match in factory — no `#[non_exhaustive]` | Code inspection | `match category { SBlock => ..., PBlock => ..., DBlock => ..., FBlock => ... }` |
| AC-001.4 | Documentation comments link each variant to periodic table block | Code inspection | `/// s-block (Groups 1–2 + He)` etc. |

---

## AC-002: PhysicalState Enum (STP State)
**Traceability:** US-002 (PhysicalState Enum)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-002.1 | `PhysicalState` enum exists with variants `Solid`, `Liquid`, `Gas`, `Synthetic` | File inspection | `cat src/elements/spec.rs` |
| AC-002.2 | Derives: `Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize` | Code inspection | `#[derive(...)]` on enum |
| AC-002.3 | `Synthetic` variant documented for elements with no stable isotopes (Tc, Pm, Am+) | Code inspection | Doc comment on `Synthetic` variant |
| AC-002.4 | Known STP states correct: Hg=Liquid, Br=Liquid, H=Gas, nobles=Gas, Ga=Solid (melts at 30°C) | Unit test | `cargo test elements::tests::state_at_stp_correctness` |

---

## AC-003: ElementSpec Struct — Complete Property Set
**Traceability:** US-003 (ElementSpec Struct)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-003.1 | `ElementSpec` struct exists in `src/elements/spec.rs` with all 24 fields listed in US-003 | File inspection | `cat src/elements/spec.rs` |
| AC-003.2 | All fields `pub` for direct access | Code inspection | `pub atomic_number: u8,` etc. |
| AC-003.3 | String fields are `&'static str` (no `String`, no allocations) | Code inspection | `pub symbol: &'static str,` etc. |
| AC-003.4 | Derives: `Debug, Clone, PartialEq` (NOT `Copy` due to references) | Code inspection | `#[derive(Debug, Clone, PartialEq)]` |
| AC-003.5 | `Serialize`/`Deserialize` implemented for preset export future-proofing | Code inspection | `#[derive(Serialize, Deserialize)]` |
| AC-003.6 | Field documentation cites `docs/elements.md` column or derived source | Code inspection | `/// From docs/elements.md "Sound" column` |
| AC-003.7 | `emission_color: EmissionColor` field uses enum from AC-004 | Code inspection | Field type is `EmissionColor` |

---

## AC-004: EmissionColor Enum (Spectral Glow)
**Traceability:** US-004 (EmissionColor Enum)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-004.1 | `EmissionColor` enum exists with all 13 variants from US-004 | File inspection | `cat src/elements/spec.rs` |
| AC-004.2 | Derives: `Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize` | Code inspection | `#[derive(...)]` on enum |
| AC-004.3 | `Custom(&'static str)` variant for uncovered colors | Code inspection | `Custom(&'static str)` variant |
| AC-004.4 | Documentation maps each color to DSP treatment per Metaphor→DSP table | Code inspection | Doc comments: `/// Red → low-mid warmth` |

---

## AC-005: ElementRegistry — O(1) Array Lookup
**Traceability:** US-005 (ElementRegistry)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-005.1 | `ElementRegistry` struct exists in `src/elements/registry.rs` with fixed array `[Option<&'static ElementSpec>; 95]` | File inspection | `cat src/elements/registry.rs` |
| AC-005.2 | `const fn new() -> Self` constructs registry at compile time | Code inspection | `pub const fn new() -> Self` with const array init |
| AC-005.3 | Static instance: `static REGISTRY: ElementRegistry = ElementRegistry::new();` | File inspection | `static REGISTRY: ElementRegistry = ...;` |
| AC-005.4 | `const fn get(&self, z: u8) -> Option<&'static ElementSpec>` returns `None` for z=0 or z>94 | Unit test | `cargo test registry::tests::get_bounds` |
| AC-005.5 | `const fn iter(&self) -> Iter<'_>` yields (u8, &ElementSpec) for 1..=94 | Unit test | `cargo test registry::tests::iter_all` |
| AC-005.6 | `const fn count(&self) -> usize` returns 94 | Unit test | `cargo test registry::tests::count_94` |
| AC-005.7 | `fn validate(&self) -> Result<(), ValidationError>` with all error variants | File inspection + unit test | `cargo test registry::tests::validate_ok` |
| AC-005.8 | `ValidationError` enum: `MissingElement(u8)`, `DuplicateAtomicNumber(u8)`, `InvalidAtomicNumber(u8)`, `InvalidProperty(&'static str)` | Code inspection | `enum ValidationError { ... }` |
| AC-005.9 | No heap allocation in any `const fn` or `get()` | Code inspection + clippy | `cargo clippy -p periodic-instruments-elements -- -D clippy::allocation` |

---

## AC-006: Hydrogen Dual-Mode Flag
**Traceability:** US-006 (Hydrogen Dual-Mode Flag)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-006.1 | `ElementSpec::dual_mode: bool` field exists | File inspection | `pub dual_mode: bool,` in struct |
| AC-006.2 | Only Hydrogen (Z=1) has `dual_mode = true` | Unit test | `cargo test elements::tests::dual_mode_only_hydrogen` |
| AC-006.3 | Registry `validate()` checks `dual_mode == true` only for Z=1 | Code inspection | `validate()` implementation |
| AC-006.4 | Documentation references `docs/elements.md` dual-mode note | Code inspection | Doc comment on field |

---

## AC-007: Registry Validation — 94 Entries, Unique Atomic Numbers
**Traceability:** US-007 (Registry Validation)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-007.1 | Compile-time: missing `ElementSpec` causes build error (const array incomplete) | Build test | `cargo build --release` fails if element removed |
| AC-007.2 | Runtime `validate()` checks `count() == 94` | Unit test | `cargo test registry::tests::validate_count` |
| AC-007.3 | Runtime `validate()` checks all Z=1..94 present (`get(z).is_some()`) | Unit test | `cargo test registry::tests::validate_all_present` |
| AC-007.4 | Runtime `validate()` checks `atomic_number == index` for all entries | Unit test | `cargo test registry::tests::validate_atomic_number_match` |
| AC-007.5 | Runtime `validate()` checks unique symbols (case-insensitive) | Unit test | `cargo test registry::tests::validate_unique_symbols` |
| AC-007.6 | Runtime `validate()` checks all `&'static str` fields non-empty | Unit test | `cargo test registry::tests::validate_strings_populated` |
| AC-007.7 | Runtime `validate()` checks numeric ranges: mass>0, EN≥0, IE>0, group∈[1,18], period∈[1,7] | Unit test | `cargo test registry::tests::validate_numeric_ranges` |
| AC-007.8 | Runtime `validate()` checks `block` char matches `category` | Unit test | `cargo test registry::tests::validate_block_category` |
| AC-007.9 | Runtime `validate()` checks `state_at_stp` consistency (known chemistry) | Unit test | `cargo test registry::tests::validate_state_consistency` |
| AC-007.10 | Runtime `validate()` checks `is_radioactive` ↔ `half_life` consistency | Unit test | `cargo test registry::tests::validate_radioactive_consistency` |
| AC-007.11 | Runtime `validate()` checks `dual_mode` only for Z=1 | Unit test | `cargo test registry::tests::validate_dual_mode` |
| AC-007.12 | `validate()` called at plugin init (non-real-time); panics in debug, returns error in release | Code inspection | Processor `initialize()` calls `REGISTRY.validate()` |

---

## AC-008: Thread-Safe Immutable Registry (Arc/Static)
**Traceability:** US-008 (Thread-Safe Immutable Registry)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-008.1 | `ElementRegistry` contains only `&'static` references — no `Mutex`, `RwLock`, `RefCell`, `Atomic*` | Code inspection | `grep -r "Mutex\|RwLock\|RefCell\|Atomic" src/elements/` → no matches |
| AC-008.2 | Safe to share via `&'static ElementRegistry` or `Arc<ElementRegistry>` | Code inspection | Type is `Sync + Send` automatically |
| AC-008.3 | Audio thread usage: `let spec = REGISTRY.get(z).expect("validated");` — no allocation, no lock | Code inspection | Processor render code |
| AC-008.4 | UI thread iteration: `for (z, spec) in REGISTRY.iter() { ... }` — safe concurrent read | Code inspection | UI code |
| AC-008.5 | No `lazy_static`, `once_cell`, or runtime initialization | Code inspection | `grep -r "lazy_static\|once_cell" src/elements/` → no matches |
| AC-008.6 | Thread-safety test: multiple threads read registry concurrently without data races | Unit test (loom or manual) | `cargo test elements::tests::thread_safety` |

---

## AC-009: Unit Tests for All Invariants
**Traceability:** US-009 (Unit Tests)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-009.1 | Test module `tests::registry_validation` calls `REGISTRY.validate()` asserts `Ok(())` | Unit test | `cargo test elements::tests::registry_validation` |
| AC-009.2 | Test `tests::count_94` asserts `REGISTRY.count() == 94` | Unit test | `cargo test elements::tests::count_94` |
| AC-009.3 | Test `tests::all_atomic_numbers_present` checks Z=1..94 all `Some` | Unit test | `cargo test elements::tests::all_atomic_numbers_present` |
| AC-009.4 | Test `tests::atomic_number_matches_index` checks `get(z).unwrap().atomic_number == z` | Unit test | `cargo test elements::tests::atomic_number_matches_index` |
| AC-009.5 | Test `tests::unique_symbols` checks all 94 symbols unique (case-insensitive) | Unit test | `cargo test elements::tests::unique_symbols` |
| AC-009.6 | Test `tests::all_required_fields_populated` checks no empty strings, valid ranges | Unit test | `cargo test elements::tests::all_required_fields_populated` |
| AC-009.7 | Test `tests::block_category_consistency` checks `block` char matches `category` | Unit test | `cargo test elements::tests::block_category_consistency` |
| AC-009.8 | Test `tests::state_at_stp_correctness` checks known states (Hg=Liquid, Br=Liquid, H=Gas, nobles=Gas, synthetics=Synthetic) | Unit test | `cargo test elements::tests::state_at_stp_correctness` |
| AC-009.9 | Test `tests::radioactive_flag_consistency` checks `is_radioactive` ↔ `half_life` | Unit test | `cargo test elements::tests::radioactive_flag_consistency` |
| AC-009.10 | Test `tests::dual_mode_only_hydrogen` checks only Z=1 has `dual_mode=true` | Unit test | `cargo test elements::tests::dual_mode_only_hydrogen` |
| AC-009.11 | Test `tests::emission_color_coverage` checks all elements have a color (even `None`) | Unit test | `cargo test elements::tests::emission_color_coverage` |
| AC-009.12 | Test `tests::thread_safety` spawns multiple threads reading registry concurrently | Unit test | `cargo test elements::tests::thread_safety` |
| AC-009.13 | Test `tests::const_initialization` verifies registry usable in const context | Unit test | `cargo test elements::tests::const_initialization` |
| AC-009.14 | Test `tests::serialization_roundtrip` serialize/deserialize `ElementSpec` | Unit test | `cargo test elements::tests::serialization_roundtrip` |

---

## Non-Functional Acceptance Criteria

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| NF-AC-001 | Build: `cargo build --release` passes | Command execution | Build log |
| NF-AC-002 | Clippy: `cargo clippy --all-targets --all-features -- -D warnings` passes | Command execution | Clippy output |
| NF-AC-003 | Format: `cargo fmt --check` passes | Command execution | fmt output |
| NF-AC-004 | Test suite: `cargo test --all` passes (all unit tests) | Command execution | Test log |
| NF-AC-005 | No allocations in `ElementRegistry::get()` or any const fn | `cargo clippy -p periodic-instruments-elements -- -D clippy::allocation` | Clippy output |
| NF-AC-006 | Module structure: `src/elements/spec.rs`, `src/elements/registry.rs`, `src/elements/mod.rs` | File inspection | `ls src/elements/` |
| NF-AC-007 | All 94 `ElementSpec` values defined as `const` or `static` | Code inspection | `grep -c "const.*ElementSpec\|static.*ElementSpec" src/elements/registry.rs` ≈ 94 |

---

## Definition of Done (Task 006)
All AC-XXX and NF-AC-XXX criteria **must pass** for QA to mark this task as verified. PM acceptance review follows QA verification.

- [ ] All unit tests pass (`cargo test --all`)
- [ ] Registry `validate()` returns `Ok(())` at plugin init
- [ ] Exactly 94 elements (H–Pu) with unique atomic numbers 1–94
- [ ] All fields populated from `docs/elements.md` with correct types
- [ ] Hydrogen `dual_mode = true`; all others `false`
- [ ] Clippy clean, fmt clean
- [ ] Zero allocations in registry lookup
- [ ] Thread-safe: no interior mutability, `Sync + Send`
- [ ] Module structure correct
- [ ] Compile-time validation works (removing an element breaks build)