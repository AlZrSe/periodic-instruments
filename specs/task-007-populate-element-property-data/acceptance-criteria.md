# Acceptance Criteria — Task 007: Populate Periodic-Table Property Data (H..Pu) — Element-Agnostic Infrastructure

## Overview
Each criterion is traceable to a User Story (US-XXX) and must be verifiable by QA with objective evidence. Per-element data verification is handled by individual element issues (#28–#121).

---

## AC-001: Actinides Only in f-Block (No Duplication in Groups 4–7)
**Traceability:** US-001 (Actinides Only in f-Block)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-001.1 | Ac (89), Th (90), Pa (91), U (92), Np (93), Pu (94) all have `category = FBlock` | Unit test | `cargo test elements::data::tests::actinides_fblock` |
| AC-001.2 | All actinides have `group = 3` | Unit test | `cargo test elements::data::tests::actinides_group_3` |
| AC-001.3 | All actinides have `block = 'f'` | Unit test | `cargo test elements::data::tests::actinides_block_f` |
| AC-001.4 | No actinide appears in groups 4, 5, 6, or 7 | Unit test | `cargo test elements::data::tests::no_actinide_in_groups_4_7` |
| AC-001.5 | Lanthanides (La–Lu, 57–71) also in FBlock, group 3 | Unit test | `cargo test elements::data::tests::lanthanides_fblock` |

---

## AC-002: JSON Snapshot of Serialized Registry for Review
**Traceability:** US-002 (JSON Snapshot)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-002.1 | Test/script exists to serialize `ElementRegistry::all()` to JSON | File inspection | `tests/snapshot_registry.rs` or `just snapshot` command |
| AC-002.2 | Output written to `target/element-registry-snapshot.json` (pretty-printed) | File inspection | `cat target/element-registry-snapshot.json \| head -50` |
| AC-002.3 | JSON contains all 94 elements with all 24 fields | Unit test | `cargo test elements::tests::snapshot_completeness` |
| AC-002.4 | JSON valid (parseable by `serde_json`) | Unit test | `cargo test elements::tests::snapshot_valid_json` |
| AC-002.5 | Snapshot committed to repo (or generated in CI for PR review) | Git status | `git status target/element-registry-snapshot.json` or CI artifact |

---

## AC-003: Build Time Performance — Const Data, No Runtime Init
**Traceability:** US-003 (Build Time Performance)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-003.1 | All `ElementSpec` values defined as `const` in `data.rs` | Code inspection | `grep -c "pub const.*ElementSpec" src/elements/data.rs` = 94 |
| AC-003.2 | Registry built via `const fn build_registry()` at compile time | Code inspection | `grep "const fn build_registry" src/elements/data.rs` |
| AC-003.3 | No `lazy_static`, `once_cell`, `LazyLock`, `std::sync::Once` in `src/elements/` | Code inspection | `grep -r "lazy_static\|once_cell\|LazyLock\|std::sync::Once" src/elements/` → no matches |
| AC-003.4 | Elements crate release compile time < 30s (CI baseline) | `cargo build --release --timings` | Build log showing `elements` crate compile time |
| AC-003.5 | If compile time excessive: codegen script exists (Python/Rust) that writes `data.rs` from CSV/TOML | File inspection (if needed) | `scripts/generate_element_data.py` or similar exists |

---

## AC-004: Thread-Safety — Read-Only After Init, No Mutation Paths
**Traceability:** US-004 (Thread-Safety)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-004.1 | `ElementSpec` contains only `&'static str` and `Copy` types — no interior mutability | Code inspection | `grep -r "Mutex\|RwLock\|RefCell\|UnsafeCell\|Atomic" src/elements/spec.rs` → no matches |
| AC-004.2 | `ElementRegistry` is `static` array of `Option<&'static ElementSpec>` — no locks | Code inspection | `src/elements/registry.rs` |
| AC-004.3 | `ElementRegistry::get()` is pure, no side effects, no allocations | Code inspection + clippy | `cargo clippy -p periodic-instruments-elements -- -D clippy::allocation` |
| AC-004.4 | Types implement `Send + Sync` automatically | Compile test | `fn assert_send_sync<T: Send + Sync>() {} assert_send_sync::<ElementRegistry>();` |
| AC-004.5 | Concurrent read test passes (loom or TSAN) | Unit test | `cargo test elements::tests::thread_safety` (with loom feature) |

---

## AC-005: Validation Tests — Fail Build on Inconsistency
**Traceability:** US-005 (Validation Tests)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-005.1 | Test: count = 94 | Unit test | `cargo test elements::data::tests::count_94` |
| AC-005.2 | Test: symbol uniqueness (case-insensitive) | Unit test | `cargo test elements::data::tests::unique_symbols` |
| AC-005.3 | Test: atomic number ordering 1..=94 sequential | Unit test | `cargo test elements::data::tests::atomic_numbers_sequential` |
| AC-005.4 | Test: all required fields non-empty / valid ranges | Unit test | `cargo test elements::data::tests::all_fields_populated` |
| AC-005.5 | Test: block/category consistency | Unit test | `cargo test elements::data::tests::block_category_consistency` |
| AC-005.6 | Test: state_at_stp chemistry correctness | Unit test | `cargo test elements::data::tests::state_at_stp_correctness` |
| AC-005.7 | Test: radioactive ↔ half_life consistency | Unit test | `cargo test elements::data::tests::radioactive_half_life_consistency` |
| AC-005.8 | Test: dual_mode only for Hydrogen | Unit test | `cargo test elements::data::tests::dual_mode_only_hydrogen` |
| AC-005.9 | Test: emission_color coverage (all 94 have value) | Unit test | `cargo test elements::data::tests::emission_color_coverage` |
| AC-005.10 | Test: JSON serialization roundtrip | Unit test | `cargo test elements::data::tests::serialization_roundtrip` |
| AC-005.11 | Test: `ElementSpec::validate()` passes for all 94 | Unit test | `cargo test elements::data::tests::all_validate_ok` |
| AC-005.12 | Test: `ElementRegistry::validate()` passes (if implemented) | Unit test | `cargo test elements::registry::tests::validate_ok` |

---

## AC-006: Cross-Reference Framework with IUPAC Periodic Table
**Traceability:** US-006 (Cross-Reference Framework)

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| AC-006.1 | Group numbers use IUPAC 1–18 (not old CAS/US) | Code inspection + unit test | `cargo test elements::data::tests::group_iupac` |
| AC-006.2 | Period numbers 1–7 correct | Unit test | `cargo test elements::data::tests::period_correct` |
| AC-006.3 | Block assignment matches electron configuration (s/p/d/f) | Code inspection + unit test | `cargo test elements::data::tests::block_correct` |
| AC-006.4 | Symbols match IUPAC (e.g., "Al", "W", "U", "Pu") | Code inspection | `grep` verification of all 94 symbols |
| AC-006.5 | Names match IUPAC (e.g., "Aluminium" not "Aluminum", "Cesium" not "Caesium") | Code inspection | `grep` verification of all 94 names |

---

## Non-Functional Acceptance Criteria

| # | Criterion | Verification Method | Evidence Required |
|---|-----------|---------------------|-------------------|
| NF-AC-001 | Build: `cargo build --release` passes | Command execution | Build log |
| NF-AC-002 | Clippy: `cargo clippy --all-targets --all-features -- -D warnings` passes | Command execution | Clippy output |
| NF-AC-003 | Format: `cargo fmt --check` passes | Command execution | fmt output |
| NF-AC-004 | Test suite: `cargo test --all` passes (all unit tests) | Command execution | Test log |
| NF-AC-005 | No allocations in `ElementRegistry::get()` or any const fn | `cargo clippy -p periodic-instruments-elements -- -D clippy::allocation` | Clippy output |
| NF-AC-006 | Module structure: `src/elements/data.rs`, `src/elements/spec.rs`, `src/elements/registry.rs`, `src/elements/mod.rs` | File inspection | `ls src/elements/` |
| NF-AC-007 | All 94 `ElementSpec` values defined as `const` | Code inspection | `grep -c "pub const.*ElementSpec" src/elements/data.rs` = 94 |
| NF-AC-008 | JSON snapshot exists and is valid | File inspection | `target/element-registry-snapshot.json` exists, `jq empty target/element-registry-snapshot.json` succeeds |
| NF-AC-009 | Elements crate compile time < 30s (release) | `cargo build --release --timings` | Timings output |
| NF-AC-010 | Zero `unsafe` in `src/elements/` | Code inspection | `grep -r "unsafe" src/elements/` → no matches |

---

## Definition of Done (Task 007 — Agnostic Infrastructure)
All AC-XXX and NF-AC-XXX criteria **must pass** for QA to mark this task as verified. Per-element data verification is handled by individual element issues (#28–#121).

- [ ] All unit tests pass (`cargo test --all`)
- [ ] Actinides only in f-block (group 3), not duplicated in groups 4–7
- [ ] JSON snapshot generated and valid
- [ ] Clippy clean, fmt clean
- [ ] Zero allocations in registry lookup
- [ ] Thread-safe: no interior mutability, `Sync + Send`
- [ ] Elements crate compile time < 30s release
- [ ] No `unsafe` in `src/elements/`
- [ ] Cross-reference framework validates IUPAC group/period/block/symbol/name for all 94
- [ ] Validation tests fail build on inconsistency