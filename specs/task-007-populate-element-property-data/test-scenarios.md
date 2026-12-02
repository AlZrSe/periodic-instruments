# Test Scenarios — Task 007: Populate Periodic-Table Property Data (H..Pu) — Element-Agnostic Infrastructure

Each scenario is a **specific, executable test case** for QA verification. Per-element data verification is handled by individual element issues (#28–#121). These scenarios cover the shared validation framework, JSON snapshot, build performance, and thread-safety.

---

## TS-001: Actinides Only in f-Block

### TS-001.1: Actinides in f-Block Category
**Precondition:** Registry built from data.rs  
**Steps:**
1. For each z in {89, 90, 91, 92, 93, 94}:
   - Get spec = `ElementRegistry::get(z).unwrap()`
   - Assert `spec.category == ElementCategory::FBlock`
**Expected:** All 6 actinides in FBlock
**Evidence:** Unit test `data::tests::actinides_fblock`

### TS-001.2: Actinides in Group 3
**Precondition:** Registry built  
**Steps:**
1. For each actinide z, assert `spec.group == 3`
**Expected:** All actinides group=3
**Evidence:** Unit test `data::tests::actinides_group_3`

### TS-001.3: Actinides Block 'f'
**Precondition:** Registry built  
**Steps:**
1. For each actinide z, assert `spec.block == 'f'`
**Expected:** All actinides block='f'
**Evidence:** Unit test `data::tests::actinides_block_f`

### TS-001.4: No Actinide in Groups 4–7
**Precondition:** Registry built  
**Steps:**
1. For each z in 1..=94:
   - If z is in actinide range (89–94), assert `spec.group != 4, 5, 6, 7`
**Expected:** No actinide in groups 4–7
**Evidence:** Unit test `data::tests::no_actinide_in_groups_4_7`

### TS-001.5: Lanthanides in f-Block
**Precondition:** Registry built  
**Steps:**
1. For each z in 57..=71, assert `spec.category == FBlock` and `spec.group == 3`
**Expected:** All 15 lanthanides in FBlock, group 3
**Evidence:** Unit test `data::tests::lanthanides_fblock`

---

## TS-002: JSON Snapshot Generation

### TS-002.1: Snapshot Test Exists
**Precondition:** Test file or build script present  
**Steps:**
1. Verify `tests/snapshot_registry.rs` or `just snapshot` exists
**Expected:** File/script found
**Evidence:** File inspection

### TS-002.2: Snapshot File Generated
**Precondition:** `cargo test` run with snapshot feature  
**Steps:**
1. Run `cargo test --features snapshot` (or `just snapshot`)
2. Check `target/element-registry-snapshot.json` exists
**Expected:** File exists, pretty-printed
**Evidence:** File inspection

### TS-002.3: Snapshot Contains 94 Elements
**Precondition:** Snapshot file exists  
**Steps:**
1. Parse JSON, count elements
2. Assert count == 94
**Expected:** 94 elements in JSON
**Evidence:** Unit test `elements::tests::snapshot_completeness`

### TS-002.4: Snapshot Valid JSON
**Precondition:** Snapshot file exists  
**Steps:**
1. `serde_json::from_str::<Value>(json)` succeeds
**Expected:** Valid JSON
**Evidence:** Unit test `elements::tests::snapshot_valid_json`

---

## TS-003: Build Time Performance

### TS-003.1: All Constants Are const
**Precondition:** `data.rs` compiled  
**Steps:**
1. `grep -c "pub const.*ElementSpec" src/elements/data.rs`
**Expected:** Count = 94
**Evidence:** grep output

### TS-003.2: Registry Built via const fn
**Precondition:** `data.rs` compiled  
**Steps:**
1. Verify `const fn build_registry()` exists
2. Verify `static REGISTRY: ... = build_registry();`
**Expected:** Compile-time construction
**Evidence:** Code inspection

### TS-003.3: No Runtime Init Patterns
**Precondition:** `src/elements/` source  
**Steps:**
1. `grep -r "lazy_static\|once_cell\|LazyLock\|std::sync::Once" src/elements/`
**Expected:** No matches
**Evidence:** grep output empty

### TS-003.4: Release Compile Time < 30s
**Precondition:** Clean build  
**Steps:**
1. `cargo build --release --timings`
2. Check elements crate compile time
**Expected:** < 30 seconds
**Evidence:** Build timings output

---

## TS-004: Thread-Safety

### TS-004.1: No Interior Mutability
**Precondition:** `spec.rs` and `registry.rs` source  
**Steps:**
1. `grep -r "Mutex\|RwLock\|RefCell\|UnsafeCell\|Atomic" src/elements/spec.rs src/elements/registry.rs`
**Expected:** No matches
**Evidence:** grep output empty

### TS-004.2: Send + Sync
**Precondition:** Rust compiler  
**Steps:**
1. Compile: `fn assert_send_sync<T: Send + Sync>() {} assert_send_sync::<ElementRegistry>();`
**Expected:** Compiles
**Evidence:** Build passes

### TS-004.3: Concurrent Read Test
**Precondition:** Test harness with threads  
**Steps:**
1. Spawn 16 threads, each reading 10000 elements from registry
2. Verify no data races or panics
**Expected:** All threads complete without errors
**Evidence:** Unit test `elements::tests::thread_safety`

---

## TS-005: Validation Tests — Structural Invariants

### TS-005.1: Count = 94
**Precondition:** Registry built  
**Steps:**
1. `ElementRegistry::count()` or `registry.iter().skip(1).count()`
**Expected:** 94
**Evidence:** Unit test

### TS-005.2: Symbol Uniqueness
**Precondition:** Registry built  
**Steps:**
1. Collect all 94 symbols, lowercase, dedup
2. Assert unique count == 94
**Expected:** No duplicates
**Evidence:** Unit test

### TS-005.3: Atomic Number Ordering
**Precondition:** Registry built  
**Steps:**
1. For z in 1..=94, assert `registry[z].unwrap().atomic_number == z`
**Expected:** Sequential 1..=94
**Evidence:** Unit test

### TS-005.4: All Fields Non-Empty/Valid
**Precondition:** Registry built  
**Steps:**
1. For each element, check all string fields non-empty, numeric fields in valid ranges
**Expected:** All pass
**Evidence:** Unit test

### TS-005.5: Block/Category Consistency
**Precondition:** Registry built  
**Steps:**
1. For each element, assert `spec.block == spec.category.block_char()`
**Expected:** All consistent
**Evidence:** Unit test

### TS-005.6: State at STP Correctness
**Precondition:** Registry built  
**Steps:**
1. Verify known states: Hg=liquid, Br=liquid, H=gas, nobles=gas, synthetics=synthetic
**Expected:** All correct
**Evidence:** Unit test

### TS-005.7: Radioactive ↔ Half-Life Consistency
**Precondition:** Registry built  
**Steps:**
1. For each element: `is_radioactive == true` ↔ `half_life.is_some()`
**Expected:** Consistent
**Evidence:** Unit test

### TS-005.8: Dual Mode Only Hydrogen
**Precondition:** Registry built  
**Steps:**
1. Count elements with `dual_mode == true`
2. Assert count == 1 and that element is Z=1
**Expected:** Only Hydrogen
**Evidence:** Unit test

### TS-005.9: Emission Color Coverage
**Precondition:** Registry built  
**Steps:**
1. Verify all 94 elements have `emission_color` set (even `None`)
**Expected:** All covered
**Evidence:** Unit test

### TS-005.10: JSON Serialization Roundtrip
**Precondition:** Registry built  
**Steps:**
1. Serialize Hydrogen to JSON, deserialize back
2. Compare atomic_number, symbol, name
**Expected:** Roundtrip preserves data
**Evidence:** Unit test

### TS-005.11: ElementSpec::validate() for All 94
**Precondition:** Registry built  
**Steps:**
1. For z in 1..=94, call `spec.validate()`
2. Assert all return Ok
**Expected:** All pass
**Evidence:** Unit test

---

## TS-006: Cross-Reference Framework (IUPAC)

### TS-006.1: Group Numbers IUPAC 1–18
**Precondition:** Registry built  
**Steps:**
1. For each element, verify group ∈ [1, 18]
2. Spot-check known groups: H=1, He=18, Fe=8, Au=11
**Expected:** All valid IUPAC groups
**Evidence:** Unit test

### TS-006.2: Period Numbers 1–7
**Precondition:** Registry built  
**Steps:**
1. For each element, verify period ∈ [1, 7]
**Expected:** All valid periods
**Evidence:** Unit test

### TS-006.3: Block Matches Electron Configuration
**Precondition:** Registry built  
**Steps:**
1. For each element, verify `block` char matches `category`
2. Verify s/p/d/f assignment matches periodic table position
**Expected:** All consistent
**Evidence:** Unit test

### TS-006.4: Symbols Match IUPAC
**Precondition:** Registry built  
**Steps:**
1. Verify all 94 symbols against IUPAC list
**Expected:** All match
**Evidence:** Code inspection + unit test

### TS-006.5: Names Match IUPAC
**Precondition:** Registry built  
**Steps:**
1. Verify all 94 names against IUPAC list
**Expected:** All match
**Evidence:** Code inspection + unit test

---

## Test Execution Checklist

| Scenario | Category | Status | Evidence |
|----------|----------|--------|----------|
| TS-001.1 | Actinides | ☐ | Unit test |
| TS-001.2 | Actinides | ☐ | Unit test |
| TS-001.3 | Actinides | ☐ | Unit test |
| TS-001.4 | Actinides | ☐ | Unit test |
| TS-001.5 | Lanthanides | ☐ | Unit test |
| TS-002.1 | JSON Snapshot | ☐ | File inspection |
| TS-002.2 | JSON Snapshot | ☐ | File inspection |
| TS-002.3 | JSON Snapshot | ☐ | Unit test |
| TS-002.4 | JSON Snapshot | ☐ | Unit test |
| TS-003.1 | Build Perf | ☐ | grep output |
| TS-003.2 | Build Perf | ☐ | Code inspection |
| TS-003.3 | Build Perf | ☐ | grep output |
| TS-003.4 | Build Perf | ☐ | Build timings |
| TS-004.1 | Thread Safety | ☐ | grep output |
| TS-004.2 | Thread Safety | ☐ | Build passes |
| TS-004.3 | Thread Safety | ☐ | Unit test |
| TS-005.1 | Validation | ☐ | Unit test |
| TS-005.2 | Validation | ☐ | Unit test |
| TS-005.3 | Validation | ☐ | Unit test |
| TS-005.4 | Validation | ☐ | Unit test |
| TS-005.5 | Validation | ☐ | Unit test |
| TS-005.6 | Validation | ☐ | Unit test |
| TS-005.7 | Validation | ☐ | Unit test |
| TS-005.8 | Validation | ☐ | Unit test |
| TS-005.9 | Validation | ☐ | Unit test |
| TS-005.10 | Validation | ☐ | Unit test |
| TS-005.11 | Validation | ☐ | Unit test |
| TS-006.1 | IUPAC Cross-Ref | ☐ | Unit test |
| TS-006.2 | IUPAC Cross-Ref | ☐ | Unit test |
| TS-006.3 | IUPAC Cross-Ref | ☐ | Unit test |
| TS-006.4 | IUPAC Cross-Ref | ☐ | Code inspection |
| TS-006.5 | IUPAC Cross-Ref | ☐ | Code inspection |

---

## Pass/Fail Criteria

**Task passes QA** if:
- All ☐ checkboxes marked ✓ (pass)
- Actinides only in f-block (group 3), not duplicated in groups 4–7
- JSON snapshot generated and valid
- All validation tests pass
- Clippy clean, fmt clean
- Zero allocations in registry lookup
- Thread-safe: no interior mutability, `Sync + Send`
- Elements crate compile time < 30s release
- No `unsafe` in `src/elements/`

**Task fails QA** if:
- Any actinide appears in groups 4–7
- JSON snapshot missing or invalid
- Validation test failures
- Clippy or fmt failures
- Allocations detected in registry API
- Thread-safety violations

---

## Notes for QA Engineer
- Run tests with **`cargo test --all`** to execute all unit tests
- Profile with **`cargo build --release --timings`** for compile time
- Verify **JSON snapshot** with `jq empty target/element-registry-snapshot.json`
- Check **thread safety** with `cargo test --features loom` (if loom feature available)
- Per-element data verification is handled by individual element issues (#28–#121)