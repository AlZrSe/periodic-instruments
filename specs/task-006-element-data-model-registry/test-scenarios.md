# Test Scenarios — Task 006: Element Data Model and Registry

Each scenario is a **specific, executable test case** for QA verification. Scenarios are grouped by acceptance criterion.

---

## TS-001: ElementCategory Enum Tests

### TS-001.1: ElementCategory Variants Exist
**Precondition:** Elements crate compiled, test harness available  
**Steps:**
1. Import `ElementCategory` from `periodic_instruments_elements::spec`
2. Verify all four variants constructible: `SBlock`, `PBlock`, `DBlock`, `FBlock`
3. Verify `Debug` output shows variant names
**Expected:** All four variants present; `format!("{:?}", ElementCategory::SBlock) == "SBlock"`
**Evidence:** Unit test output

### TS-001.2: ElementCategory Derives
**Precondition:** ElementCategory enum defined  
**Steps:**
1. Verify `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash` work
2. Verify `Serialize`/`Deserialize` roundtrip (JSON)
**Expected:** All derive traits functional; serialization preserves variant
**Evidence:** Unit test assertions

### TS-001.3: Exhaustive Match in Factory (Compile-Time)
**Precondition:** Factory code exists (stub for Task 007)  
**Steps:**
1. Write match on `ElementCategory` with all four arms
2. Compile — should succeed without wildcard arm
3. Add a fifth variant to enum locally — compile should fail on match
**Expected:** Exhaustive match enforced by compiler
**Evidence:** Build log (success then intentional failure)

---

## TS-002: PhysicalState Enum Tests

### TS-002.1: PhysicalState Variants Exist
**Precondition:** Elements crate compiled  
**Steps:**
1. Import `PhysicalState` from `periodic_instruments_elements::spec`
2. Verify all four variants: `Solid`, `Liquid`, `Gas`, `Synthetic`
**Expected:** All four variants present
**Evidence:** Unit test output

### TS-002.2: Known STP States Correct
**Precondition:** Registry populated with all 94 elements  
**Steps:**
1. For each element in registry, check `state_at_stp` against known chemistry:
   - Hg (Z=80) → `Liquid`
   - Br (Z=35) → `Liquid`
   - H (Z=1) → `Gas`
   - He, Ne, Ar, Kr, Xe, Rn (nobles) → `Gas`
   - Tc (43), Pm (61), Po (84), At (85), Rn (86), Fr (87), Ra (88), Ac (89), Th (90), Pa (91), U (92), Np (93), Pu (94) → `Synthetic`
   - Ga (31) → `Solid` (melts at 302.9 K, STP is 273.15 K)
   - All other metals/metalloids → `Solid`
   - Nonmetal solids (C, B, Si, P, S, Se, Te, I) → `Solid`
2. Assert each matches expected
**Expected:** All 94 elements have correct `state_at_stp`
**Evidence:** Unit test log with per-element verification

### TS-002.3: Synthetic Flag Consistency
**Precondition:** Registry populated  
**Steps:**
1. For elements with `state_at_stp == Synthetic`, verify `is_radioactive == true`
2. For elements with `state_at_stp != Synthetic`, verify `is_radioactive` matches known radioactivity (only Tc, Pm, and transuranics are radioactive among non-synthetics)
**Expected:** `Synthetic` ↔ `is_radioactive` consistent (with noted exceptions)
**Evidence:** Unit test log

---

## TS-003: ElementSpec Struct Tests

### TS-003.1: ElementSpec All Fields Present
**Precondition:** ElementSpec struct defined  
**Steps:**
1. Inspect struct definition — count fields
2. Verify all 24 fields from US-003 present with correct types
3. Verify string fields are `&'static str`
**Expected:** 24 fields; types match spec
**Evidence:** Code inspection + unit test using reflection (or manual field check)

### TS-003.2: String Fields Are Static References
**Precondition:** ElementSpec defined  
**Steps:**
1. Create a test `ElementSpec` instance (or use Hydrogen from registry)
2. Verify `std::mem::size_of::<&'static str>() == std::mem::size_of_val(&spec.symbol)`
3. Verify no `String` or `Box<str>` in struct layout
**Expected:** All string fields are thin `&'static str` pointers (8 bytes on 64-bit)
**Evidence:** Size assertion in unit test

### TS-003.3: Derives Work Correctly
**Precondition:** ElementSpec with derives  
**Steps:**
1. Test `Debug` output contains all fields
2. Test `Clone` produces equal copy
3. Test `PartialEq` — identical specs equal, different specs not equal
4. Test `Serialize`/`Deserialize` roundtrip (JSON) preserves all fields
**Expected:** All derives functional
**Evidence:** Unit test assertions

### TS-003.4: Field Documentation Present
**Precondition:** ElementSpec defined  
**Steps:**
1. Run `cargo doc --document-private-items`
2. Verify each field has doc comment citing source (`docs/elements.md` column or "derived")
**Expected:** All 24 fields documented
**Evidence:** Doc output or source inspection

---

## TS-004: EmissionColor Enum Tests

### TS-004.1: EmissionColor Variants Complete
**Precondition:** EmissionColor enum defined  
**Steps:**
1. Verify all 13 variants from US-004 present
2. Verify `Custom(&'static str)` variant works
**Expected:** All variants constructible
**Evidence:** Unit test

### TS-004.2: EmissionColor DSP Mapping Documented
**Precondition:** EmissionColor enum documented  
**Steps:**
1. Check doc comments map each color to DSP treatment per Metaphor→DSP table
2. Verify: Red→low-mid warmth, Green→upper-mid peak, Blue→high airy, Pink→soft formant, Yellow/Orange→bright presence, White→broadband, Violet→high spectral tilt, Gold/Silver→metallic sheen
**Expected:** All variant docs have DSP mapping
**Evidence:** Code inspection

### TS-004.3: Every Element Has EmissionColor
**Precondition:** Registry populated  
**Steps:**
1. Iterate all 94 elements
2. Verify `emission_color` field is set (not uninitialized)
3. Count distribution of colors
**Expected:** All 94 have a color; `None` is valid for non-glowing elements
**Evidence:** Unit test log with color histogram

---

## TS-005: ElementRegistry — O(1) Array Lookup Tests

### TS-005.1: Registry Structure Correct
**Precondition:** Registry module compiled  
**Steps:**
1. Inspect `ElementRegistry` struct — contains `[Option<&'static ElementSpec>; 95]`
2. Verify `static REGISTRY: ElementRegistry = ElementRegistry::new();` exists
3. Verify `const fn new()` constructs array with 95 elements (index 0 = None)
**Expected:** Array size 95; index 0 unused; indices 1–94 populated
**Evidence:** Code inspection + unit test

### TS-005.2: Get Bounds Checking
**Precondition:** REGISTRY available  
**Steps:**
1. `REGISTRY.get(0)` → `None`
2. `REGISTRY.get(1)` → `Some(Hydrogen)`
3. `REGISTRY.get(94)` → `Some(Plutonium)`
4. `REGISTRY.get(95)` → `None`
5. `REGISTRY.get(255)` → `None`
**Expected:** O(1) lookup; bounds return `None`; valid indices return `Some`
**Evidence:** Unit test `registry::tests::get_bounds`

### TS-005.3: Iter Yields All 94 Elements
**Precondition:** REGISTRY available  
**Steps:**
1. Collect `REGISTRY.iter()` into vec
2. Verify length = 94
3. Verify each item: `(z, spec)` where `z == spec.atomic_number`
4. Verify z covers 1..=94 exactly once each
**Expected:** Iterator yields all 94 in order
**Evidence:** Unit test `registry::tests::iter_all`

### TS-005.4: Count Returns 94
**Precondition:** REGISTRY available  
**Steps:**
1. Call `REGISTRY.count()`
2. Assert equals 94
**Expected:** `count() == 94` (const fn)
**Evidence:** Unit test `registry::tests::count_94`

### TS-005.5: Validate Returns Ok for Complete Registry
**Precondition:** REGISTRY fully populated  
**Steps:**
1. Call `REGISTRY.validate()`
2. Assert `Ok(())`
**Expected:** Validation passes
**Evidence:** Unit test `registry::tests::validate_ok`

### TS-005.6: Validate Catches Missing Element
**Precondition:** Modified registry with one element removed (test-only construct)  
**Steps:**
1. Construct test registry missing Z=6 (Carbon)
2. Call `validate()`
3. Assert `Err(ValidationError::MissingElement(6))`
**Expected:** Missing element detected
**Evidence:** Unit test `registry::tests::validate_missing_element`

### TS-005.7: Validate Catches Duplicate Atomic Number
**Precondition:** Modified registry with duplicate Z  
**Steps:**
1. Construct test registry with two entries for Z=6
2. Call `validate()`
3. Assert `Err(ValidationError::DuplicateAtomicNumber(6))`
**Expected:** Duplicate detected
**Evidence:** Unit test `registry::tests::validate_duplicate_atomic_number`

### TS-005.8: Validate Catches Invalid Property
**Precondition:** Modified registry with bad field (e.g., atomic_mass = 0.0 for solid)  
**Steps:**
1. Construct test registry with Hydrogen `atomic_mass = -1.0`
2. Call `validate()`
3. Assert `Err(ValidationError::InvalidProperty("atomic_mass"))`
**Expected:** Invalid property detected
**Evidence:** Unit test `registry::tests::validate_invalid_property`

### TS-005.9: No Allocations in Get or Const Fns
**Precondition:** Elements crate compiled  
**Steps:**
1. Run `cargo clippy -p periodic-instruments-elements -- -D clippy::allocation`
2. Verify no allocation lint violations in `src/elements/registry.rs`
**Expected:** Clippy passes
**Evidence:** Clippy output

---

## TS-006: Hydrogen Dual-Mode Flag Tests

### TS-006.1: Only Hydrogen Has Dual_Mode True
**Precondition:** REGISTRY populated  
**Steps:**
1. Iterate all 94 elements
2. Count elements with `dual_mode == true`
3. Verify count = 1
4. Verify that element is Z=1 (Hydrogen)
**Expected:** Exactly one element (Hydrogen) has `dual_mode = true`
**Evidence:** Unit test `elements::tests::dual_mode_only_hydrogen`

### TS-006.2: Hydrogen Spec Has Dual_Mode True
**Precondition:** REGISTRY populated  
**Steps:**
1. Get Hydrogen: `REGISTRY.get(1).unwrap()`
2. Assert `dual_mode == true`
**Expected:** Hydrogen dual_mode is true
**Evidence:** Unit test assertion

### TS-006.3: Validate Catches Dual_Mode on Non-Hydrogen
**Precondition:** Modified test registry  
**Steps:**
1. Construct test registry with Carbon (Z=6) `dual_mode = true`
2. Call `validate()`
3. Assert `Err(ValidationError::InvalidProperty("dual_mode"))` or similar
**Expected:** Validation rejects dual_mode on non-Hydrogen
**Evidence:** Unit test `registry::tests::validate_dual_mode`

---

## TS-007: Registry Validation — 94 Entries, Unique Atomic Numbers

### TS-007.1: Compile-Time Missing Element Detection
**Precondition:** Elements crate source  
**Steps:**
1. Temporarily comment out one `ElementSpec` const in `registry.rs`
2. Run `cargo build --release`
3. Verify build fails (const array initialization incomplete)
4. Restore the element
**Expected:** Build fails if any element missing
**Evidence:** Build error log

### TS-007.2: Validate Count == 94
**Precondition:** REGISTRY populated  
**Steps:**
1. Call `REGISTRY.validate()`
2. Verify internal count check passes
**Expected:** No `ValidationError` for count
**Evidence:** Unit test `registry::tests::validate_count`

### TS-007.3: Validate All Atomic Numbers Present
**Precondition:** REGISTRY populated  
**Steps:**
1. For z in 1..=94: `REGISTRY.get(z).is_some()`
2. Verify all true
**Expected:** No gaps in 1..94
**Evidence:** Unit test `registry::tests::validate_all_present`

### TS-007.4: Validate Atomic Number Matches Index
**Precondition:** REGISTRY populated  
**Steps:**
1. For z in 1..=94: `REGISTRY.get(z).unwrap().atomic_number == z`
2. Verify all true
**Expected:** Index = atomic_number for all
**Evidence:** Unit test `registry::tests::validate_atomic_number_match`

### TS-007.5: Validate Unique Symbols
**Precondition:** REGISTRY populated  
**Steps:**
1. Collect all 94 symbols to lowercase vec
2. Convert to set, verify set len = 94
3. Check known case-insensitive conflicts don't exist (e.g., no "he" and "HE")
**Expected:** All symbols unique case-insensitively
**Evidence:** Unit test `registry::tests::validate_unique_symbols`

### TS-007.6: Validate Required Fields Populated
**Precondition:** REGISTRY populated  
**Steps:**
1. For each element, verify:
   - `symbol` not empty, len ≤ 3
   - `name` not empty
   - `sound_description` not empty
   - `signature_fx` not empty
   - `human_feel` not empty
   - `orchestral_color` not empty
   - `atomic_mass > 0.0` (or ≥ 0.0 for gases)
   - `electronegativity ≥ 0.0`
   - `ionization_energy > 0.0`
2. Assert all pass
**Expected:** All required fields have valid values
**Evidence:** Unit test `registry::tests::validate_strings_populated` + numeric

### TS-007.7: Validate Numeric Ranges
**Precondition:** REGISTRY populated  
**Steps:**
1. For each element, verify:
   - `group ∈ [1, 18]`
   - `period ∈ [1, 7]`
   - `valence ≥ 1` (or 0 for nobles?)
   - `density ≥ 0.0`
   - `melting_point ≥ 0.0`
   - `boiling_point ≥ 0.0`
   - `magnetic_moment ≥ 0.0`
2. Assert all pass
**Expected:** All numeric fields in valid ranges
**Evidence:** Unit test `registry::tests::validate_numeric_ranges`

### TS-007.8: Validate Block-Category Consistency
**Precondition:** REGISTRY populated  
**Steps:**
1. For each element, verify:
   - `category == SBlock` → `block == 's'`
   - `category == PBlock` → `block == 'p'`
   - `category == DBlock` → `block == 'd'`
   - `category == FBlock` → `block == 'f'`
2. Assert all pass
**Expected:** Block char matches category enum
**Evidence:** Unit test `registry::tests::validate_block_category`

### TS-007.9: Validate State_at_STP Consistency
**Precondition:** REGISTRY populated  
**Steps:**
1. Verify known states (see TS-002.2)
2. For all other elements: `state_at_stp` is `Solid` (metals/metalloids) or `Gas` (nobles, H, N, O, F, Cl) or `Liquid` (Hg, Br)
3. No `Solid` noble gases, no `Gas` alkali metals (except H), etc.
**Expected:** States chemically plausible
**Evidence:** Unit test `registry::tests::validate_state_consistency`

### TS-007.10: Validate Radioactive Flag Consistency
**Precondition:** REGISTRY populated  
**Steps:**
1. For each element:
   - If `is_radioactive == true` → `half_life.is_some()` OR element is synthetic (Z≥95? but we only go to 94) OR half-life unknown (some transuranics) → allow `None` but `is_radioactive` must be true
   - If `is_radioactive == false` → `half_life.is_none()`
   - Known stable elements (most) → `is_radioactive == false`, `half_life == None`
   - Tc (43), Pm (61) → `is_radioactive == true`, `half_life.is_some()`
   - Po (84), At (85), Rn (86), Fr (87), Ra (88), Ac (89), Th (90), Pa (91), U (92), Np (93), Pu (94) → `is_radioactive == true`, `half_life.is_some()`
2. Assert all consistent
**Expected:** Radioactive flag matches half-life presence
**Evidence:** Unit test `registry::tests::validate_radioactive_consistency`

---

## TS-008: Thread-Safe Immutable Registry Tests

### TS-008.1: No Interior Mutability in Registry
**Precondition:** Elements crate source  
**Steps:**
1. Run `grep -r "Mutex\|RwLock\|RefCell\|Atomic\|UnsafeCell" src/elements/`
2. Verify no matches in registry/spec code
**Expected:** Zero matches
**Evidence:** grep output

### TS-008.2: Registry is Sync + Send
**Precondition:** REGISTRY defined  
**Steps:**
1. In test, verify `fn assert_send_sync<T: Send + Sync>() {}` compiles with `T = ElementRegistry`
2. Verify `&REGISTRY` is `Sync`, `Arc<ElementRegistry>` is `Send + Sync`
**Expected:** Types implement `Send + Sync`
**Evidence:** Compilation success

### TS-008.3: Concurrent Read Stress Test
**Precondition:** REGISTRY available  
**Steps:**
1. Spawn 16 threads
2. Each thread: for 10000 iterations, pick random z in 1..=94, call `REGISTRY.get(z)`, verify `atomic_number == z`
3. Join all threads
4. Verify no panics, no data races (run under `loom` or TSAN if available)
**Expected:** No data races, all reads correct
**Evidence:** Unit test `elements::tests::thread_safety` (pass under loom/TSAN)

### TS-008.4: Audio Thread Simulation — Zero Allocation
**Precondition:** REGISTRY available  
**Steps:**
1. Simulate audio thread: loop 100000 times, each iteration:
   - Pick z = (i % 94) + 1
   - `let spec = REGISTRY.get(z).expect("validated");`
   - Read `spec.atomic_mass`, `spec.electronegativity`
   - Accumulate into local variable (prevent optimization)
2. Verify no allocations via `alloc_counter` or clippy
**Expected:** Zero allocations in hot loop
**Evidence:** Clippy allocation lint pass; optional alloc counter

### TS-008.5: No Lazy Initialization
**Precondition:** REGISTRY defined  
**Steps:**
1. Search for `lazy_static`, `once_cell`, `LazyLock`, `std::sync::Once`
2. Verify none used for registry initialization
**Expected:** Fully const/static initialized
**Evidence:** grep output

---

## TS-009: Unit Tests for All Invariants

### TS-009.1: Registry Validation Test
**Command:** `cargo test elements::tests::registry_validation`  
**Expected:** Passes — `REGISTRY.validate() == Ok(())`

### TS-009.2: Count 94 Test
**Command:** `cargo test elements::tests::count_94`  
**Expected:** Passes — `REGISTRY.count() == 94`

### TS-009.3: All Atomic Numbers Present Test
**Command:** `cargo test elements::tests::all_atomic_numbers_present`  
**Expected:** Passes — all Z=1..94 return `Some`

### TS-009.4: Atomic Number Matches Index Test
**Command:** `cargo test elements::tests::atomic_number_matches_index`  
**Expected:** Passes — `get(z).atomic_number == z` for all z

### TS-009.5: Unique Symbols Test
**Command:** `cargo test elements::tests::unique_symbols`  
**Expected:** Passes — 94 unique symbols (case-insensitive)

### TS-009.6: All Required Fields Populated Test
**Command:** `cargo test elements::tests::all_required_fields_populated`  
**Expected:** Passes — no empty strings, valid numeric ranges

### TS-009.7: Block Category Consistency Test
**Command:** `cargo test elements::tests::block_category_consistency`  
**Expected:** Passes — block char matches category

### TS-009.8: State at STP Correctness Test
**Command:** `cargo test elements::tests::state_at_stp_correctness`  
**Expected:** Passes — known states match chemistry

### TS-009.9: Radioactive Flag Consistency Test
**Command:** `cargo test elements::tests::radioactive_flag_consistency`  
**Expected:** Passes — `is_radioactive` ↔ `half_life` consistent

### TS-009.10: Dual Mode Only Hydrogen Test
**Command:** `cargo test elements::tests::dual_mode_only_hydrogen`  
**Expected:** Passes — only Z=1 has `dual_mode=true`

### TS-009.11: Emission Color Coverage Test
**Command:** `cargo test elements::tests::emission_color_coverage`  
**Expected:** Passes — all 94 have an `EmissionColor` value

### TS-009.12: Thread Safety Test
**Command:** `cargo test elements::tests::thread_safety`  
**Expected:** Passes — concurrent reads safe (run with `cargo test -- --test-threads=16` or loom)

### TS-009.13: Const Initialization Test
**Command:** `cargo test elements::tests::const_initialization`  
**Expected:** Passes — registry usable in const context (e.g., `const _: () = assert!(REGISTRY.count() == 94);`)

### TS-009.14: Serialization Roundtrip Test
**Command:** `cargo test elements::tests::serialization_roundtrip`  
**Expected:** Passes — `ElementSpec` serializes to JSON and deserializes back equal

---

## TS-010: Non-Functional Tests

### TS-010.1: Build Passes
**Command:** `cargo build --release`  
**Expected:** Success (exit code 0)

### TS-010.2: Clippy Clean
**Command:** `cargo clippy --all-targets --all-features -- -D warnings`  
**Expected:** Zero warnings

### TS-010.3: Format Check
**Command:** `cargo fmt --check`  
**Expected:** Passes

### TS-010.4: Full Test Suite Passes
**Command:** `cargo test --all`  
**Expected:** All tests pass (0 failures)

### TS-010.5: No Allocations in Registry
**Command:** `cargo clippy -p periodic-instruments-elements -- -D clippy::allocation`  
**Expected:** Passes

### TS-010.6: Module Structure Correct
**Command:** `ls src/elements/`  
**Expected:** Contains `mod.rs`, `spec.rs`, `registry.rs`

### TS-010.7: 94 ElementSpec Constants Defined
**Command:** `grep -c "const.*ElementSpec\|static.*ElementSpec" src/elements/registry.rs`  
**Expected:** Count = 94 (or 95 including index 0 placeholder)

---

## Test Execution Checklist

| Scenario | Category | Status | Evidence |
|----------|----------|--------|----------|
| TS-001.1 | Enum | ☐ | Unit test |
| TS-001.2 | Enum | ☐ | Unit test |
| TS-001.3 | Enum | ☐ | Build log |
| TS-002.1 | Enum | ☐ | Unit test |
| TS-002.2 | Enum | ☐ | Per-element log |
| TS-002.3 | Enum | ☐ | Unit test |
| TS-003.1 | Struct | ☐ | Code + test |
| TS-003.2 | Struct | ☐ | Size assertion |
| TS-003.3 | Struct | ☐ | Unit test |
| TS-003.4 | Struct | ☐ | Doc inspection |
| TS-004.1 | Enum | ☐ | Unit test |
| TS-004.2 | Enum | ☐ | Doc inspection |
| TS-004.3 | Enum | ☐ | Unit test + histogram |
| TS-005.1 | Registry | ☐ | Code + test |
| TS-005.2 | Registry | ☐ | Unit test |
| TS-005.3 | Registry | ☐ | Unit test |
| TS-005.4 | Registry | ☐ | Unit test |
| TS-005.5 | Registry | ☐ | Unit test |
| TS-005.6 | Registry | ☐ | Unit test |
| TS-005.7 | Registry | ☐ | Unit test |
| TS-005.8 | Registry | ☐ | Unit test |
| TS-005.9 | Registry | ☐ | Clippy output |
| TS-006.1 | Hydrogen | ☐ | Unit test |
| TS-006.2 | Hydrogen | ☐ | Unit test |
| TS-006.3 | Hydrogen | ☐ | Unit test |
| TS-007.1 | Validation | ☐ | Build error log |
| TS-007.2 | Validation | ☐ | Unit test |
| TS-007.3 | Validation | ☐ | Unit test |
| TS-007.4 | Validation | ☐ | Unit test |
| TS-007.5 | Validation | ☐ | Unit test |
| TS-007.6 | Validation | ☐ | Unit test |
| TS-007.7 | Validation | ☐ | Unit test |
| TS-007.8 | Validation | ☐ | Unit test |
| TS-007.9 | Validation | ☐ | Unit test |
| TS-007.10 | Validation | ☐ | Unit test |
| TS-008.1 | Thread Safety | ☐ | grep output |
| TS-008.2 | Thread Safety | ☐ | Compile test |
| TS-008.3 | Thread Safety | ☐ | Loom/TSAN test |
| TS-008.4 | Thread Safety | ☐ | Clippy + alloc check |
| TS-008.5 | Thread Safety | ☐ | grep output |
| TS-009.1–14 | Invariant Tests | ☐ | Each test log |
| TS-010.1–7 | Non-Functional | ☐ | Command outputs |

---

## Pass/Fail Criteria

**Task passes QA** if:
- All ☐ checkboxes marked ✓ (pass)
- No critical failures (missing elements, duplicate atomic numbers, invalid fields, thread-safety violations)
- `REGISTRY.validate()` returns `Ok(())`
- Exactly 94 elements with unique Z=1..94
- Hydrogen `dual_mode = true` only
- Clippy clean, fmt clean
- Zero allocations in registry lookup
- All unit tests pass (`cargo test --all`)
- Module structure correct

**Task fails QA** if:
- Any element missing or duplicated
- Validation fails on real registry
- Hydrogen dual_mode not exclusive
- Thread-safety violation (data race, interior mutability)
- Allocations in `get()` or const fns
- Clippy or fmt failures
- Unit test failures
- Build failures

---

## Notes for QA Engineer
- Run tests with **`cargo test --all`** to execute all unit tests
- For thread-safety, run with **`loom`** if available: `cargo test --features loom` (add loom as dev-dependency)
- Verify **const initialization** by checking that `REGISTRY` is usable in `const` context (compile-time)
- Check **atomic number coverage** by printing all 94 symbols in test output for manual spot-check
- Validate **property values** against IUPAC/NIST data for a sample of elements (H, C, Fe, Au, U, Pu)
- Document **exact element count** and **symbol list** in test output for traceability
- Ensure **no `unsafe`** in `src/elements/` (grep verification)