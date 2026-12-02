# User Stories — Task 006: Element Data Model and Registry

## Context
This task implements the canonical element data model and registry that serves as the single source of truth for all 94 elements (H through Pu). The registry provides O(1) lookup by atomic number, thread-safe immutable access, and validates all invariants at compile time and runtime. All downstream tasks (synthesis engines, FX chains, UI, preset browser) consume this registry.

Dependencies: None (foundational task). Blocks: Task 007 (Subtractive Engine), Task 008 (FX Chain), Task 009 (UI), Task 010 (Preset Browser).

---

## User Stories

### US-001: ElementCategory Enum (Block Classification)
**As a** DSP developer  
**I want** an `ElementCategory` enum with variants `SBlock`, `PBlock`, `DBlock`, `FBlock`  
**So that** synthesis engine selection can dispatch per-block (alkali/alkaline metals → subtractive/plucked; lanthanides/actinides → FM/granular; halogens/nobles → additive/spectral)

**Details:**
- Maps directly to periodic table blocks (s, p, d, f)
- Used by factory to select base synthesis engine type
- `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]`
- Exhaustive match in factory — no `#[non_exhaustive]`

---

### US-002: PhysicalState Enum (STP State)
**As a** sound designer  
**I want** a `PhysicalState` enum with variants `Solid`, `Liquid`, `Gas`, `Synthetic`  
**So that** envelope character (State macro) maps correctly: solids = percussive/plucky, liquids = flowing/portamento, gases = airy/slow-attack, synthetics = unstable/granular

**Details:**
- `Synthetic` covers all elements with no stable isotopes (Tc, Pm, and all transuranics Am+)
- At STP (Standard Temperature and Pressure, 0°C, 1 atm)
- Hydrogen is `Gas` (dual-mode handled separately)
- Mercury (Hg) is `Liquid`; Bromine (Br) is `Liquid`; Gallium (Ga) melts at 30°C but is `Solid` at STP
- `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]`

---

### US-003: ElementSpec Struct — Complete Property Set
**As a** sound designer  
**I want** an `ElementSpec` struct containing every property from `docs/elements.md`  
**So that** DSP parameter mapping (Task 005/007) has authoritative data for macro→DSP formulas

**Details:**
Fields (all `pub` for direct access):
```rust
pub atomic_number: u8,        // 1–94 (H=1 … Pu=94)
pub symbol: &'static str,     // "H", "He", … "Pu" (max 3 chars)
pub name: &'static str,       // "Hydrogen", "Helium", … "Plutonium"
pub category: ElementCategory,// SBlock, PBlock, DBlock, FBlock
pub group: u8,                // IUPAC group 1–18
pub period: u8,               // Period 1–7
pub block: char,              // 's', 'p', 'd', 'f' (redundant with category, kept for clarity)
pub state_at_stp: PhysicalState, // Solid, Liquid, Gas, Synthetic
pub atomic_mass: f32,         // Standard atomic weight (e.g., 1.008 for H)
pub electronegativity: f32,   // Pauling scale (e.g., 2.20 for H); 0.0 for nobles/synthetics where undefined
pub ionization_energy: f32,   // First ionization energy in eV (e.g., 13.598 for H)
pub density: f32,             // g/cm³ at STP (0.0 for gases/synthetics where not meaningful)
pub melting_point: f32,       // Kelvin (0.0 if sublimes or synthetic)
pub boiling_point: f32,       // Kelvin (0.0 if sublimes or synthetic)
pub valence: u8,              // Common valence / max oxidation state (e.g., 1 for H)
pub magnetic_moment: f32,     // Bohr magnetons (0.0 for non-magnetic)
pub emission_color: EmissionColor, // Enum for glow color (see US-004)
pub is_radioactive: bool,     // True for all elements with no stable isotopes
pub half_life: Option<f64>,   // Seconds; None for stable elements
pub dual_mode: bool,          // True ONLY for Hydrogen (alkali/halogen duality)
pub sound_description: &'static str, // From docs/elements.md "Sound" column
pub signature_fx: &'static str,      // From docs/elements.md "Signature FX" column
pub human_feel: &'static str,        // From docs/elements.md "Human feel" column
pub orchestral_color: &'static str,  // From docs/elements.md "Orchestral color" column
```
- All string fields are `&'static str` (compile-time constants, no allocations)
- `#[derive(Debug, Clone, PartialEq)]` — `Copy` NOT implemented (contains references)
- `Serialize`/`Deserialize` for potential preset export

---

### US-004: EmissionColor Enum (Spectral Glow)
**As a** DSP developer  
**I want** an `EmissionColor` enum capturing the element's characteristic emission-line color  
**So that** the Radiance macro can map glow → formant/spectral shift per `docs/elements.md` Metaphor→DSP table

**Details:**
Variants (matching `docs/elements.md` color metaphors):
- `None` — no characteristic glow (most metals)
- `Red` — e.g., Eu (red-glowing), He (red-orange glow)
- `Green` — e.g., Tb (green-glowing), B (greenish FM)
- `Blue` — e.g., Tm (blue-glowing), Hg (blue-white)
- `Pink` — e.g., Er (pink-glowing)
- `Yellow` — e.g., Na (yellow D-line), Ne (orange-red but mapped)
- `White` — e.g., Mg (intense white), Al
- `Violet` — e.g., I (violet), Cs (blue-violet)
- `Orange` — e.g., Ca (orange-red), Sr (crimson)
- `Crimson` — e.g., Rb, Li
- `Gold` — e.g., Au
- `Silver` — e.g., Ag
- `Custom(&'static str)` — for any not covered (rare)

- `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]`
- Maps to DSP: `Red`→low-mid warmth, `Green`→upper-mid peak, `Blue`→high airy, `Pink`→soft formant, `Yellow/Orange`→bright presence, `White`→broadband, `Violet`→high spectral tilt, `Gold/Silver`→metallic sheen

---

### US-005: ElementRegistry — O(1) Array Lookup
**As a** plugin developer  
**I want** an `ElementRegistry` providing `const fn get(atomic_number: u8) -> Option<&'static ElementSpec>` via a fixed array `[Option<&'static ElementSpec>; 95]`  
**So that** the audio thread can resolve element config in O(1) with zero allocations, no locks, and no heap

**Details:**
- Array size 95: index 0 unused, indices 1–94 map to H–Pu
- `const` construction — all `ElementSpec` values are `const` (or `static` with `const` initialization)
- Registry itself is a `static` item: `static REGISTRY: ElementRegistry = ElementRegistry::new();`
- Public API:
  ```rust
  impl ElementRegistry {
      pub const fn get(&self, z: u8) -> Option<&'static ElementSpec>;
      pub const fn iter(&self) -> Iter<'_>; // yields (u8, &ElementSpec) for 1..=94
      pub const fn count(&self) -> usize;   // must return 94
      pub fn validate(&self) -> Result<(), ValidationError>; // runtime check
  }
  ```
- `ValidationError` enum: `MissingElement(u8)`, `DuplicateAtomicNumber(u8)`, `InvalidAtomicNumber(u8)`, `InvalidProperty(&'static str)`
- `validate()` called once at plugin init (non-real-time); panics in debug, returns error in release

---

### US-006: Hydrogen Dual-Mode Flag
**As a** sound designer  
**I want** `ElementSpec::dual_mode: bool` set to `true` only for Hydrogen (Z=1)  
**So that** the UI and engine can present two timbral modes (alkali-like / halogen-like) for a single element slot

**Details:**
- Hydrogen appears ONCE in the registry (atomic number 1)
- `dual_mode = true` signals: two preset variants, two macro mapping curves, two waveform/filter configs
- UI shows a mode toggle when `dual_mode` is true
- No other element has this flag set
- Documented in `docs/elements.md`: "Hydrogen is a single instrument with a dual mode (alkali-like / halogen-like)"

---

### US-007: Registry Validation — 94 Entries, Unique Atomic Numbers
**As a** QA engineer  
**I want** compile-time and runtime validation that the registry contains exactly 94 elements (Z=1..94) with unique atomic numbers and all required fields populated  
**So that** missing/duplicate/incorrect entries are caught before audio thread runs

**Details:**
- Compile-time: `const` array construction fails if any `ElementSpec` is missing
- Runtime `validate()` checks:
  1. `count() == 94`
  2. For each z in 1..=94: `get(z).is_some()`
  3. All 94 entries have `atomic_number == index`
  4. No duplicate symbols (case-insensitive)
  5. All `&'static str` fields non-empty
  6. `atomic_mass > 0.0`, `electronegativity >= 0.0`, `ionization_energy > 0.0`
  7. `group ∈ [1,18]`, `period ∈ [1,7]`
  8. `block` matches `category` (s/p/d/f)
  9. `state_at_stp` consistent with known chemistry (e.g., Hg=Liquid, Br=Liquid, H=Gas, nobles=Gas)
  10. `is_radioactive == true` ↔ `half_life.is_some()` (except synthetic elements where half-life may be unknown → `None` but `is_radioactive=true`)
  11. `dual_mode == true` only for Z=1

---

### US-008: Thread-Safe Immutable Registry (Arc/Static)
**As a** plugin architect  
**I want** the registry accessible as a `&'static ElementRegistry` (or `Arc<ElementRegistry>`) with no interior mutability  
**So that** any thread (audio, UI, parameter, preset loader) can read element data concurrently without locks

**Details:**
- `ElementRegistry` contains only `&'static` references — no `Mutex`, `RwLock`, `RefCell`, `Atomic*`
- Safe to share via `&'static` or `Arc<ElementRegistry>` (which derefs to `&ElementRegistry`)
- Audio thread: `let spec = REGISTRY.get(z).expect("validated at init");` — no allocation, no branch prediction miss
- UI thread: `for (z, spec) in REGISTRY.iter() { ... }` — safe iteration
- Parameter thread: reads `spec` for macro mapping formulas
- No `lazy_static`/`once_cell` needed — fully `const` initialized

---

### US-009: Unit Tests for All Invariants
**As a** QA engineer  
**I want** a comprehensive unit test suite covering every invariant of the registry and element specs  
**So that** regressions in element data are caught automatically in CI

**Details:**
Test modules:
- `tests::registry_validation` — calls `REGISTRY.validate()` and asserts `Ok(())`
- `tests::count_94` — asserts `REGISTRY.count() == 94`
- `tests::all_atomic_numbers_present` — for z in 1..=94, `get(z).is_some()`
- `tests::atomic_number_matches_index` — `get(z).unwrap().atomic_number == z`
- `tests::unique_symbols` — all 94 symbols unique (case-insensitive)
- `tests::all_required_fields_populated` — no empty strings, no zero masses (except gases), valid ranges
- `tests::block_category_consistency` — `block` char matches `category`
- `tests::state_at_stp_correctness` — known states match chemistry (Hg=Liquid, Br=Liquid, H=Gas, nobles=Gas, synthetics=Synthetic)
- `tests::radioactive_flag_consistency` — `is_radioactive` ↔ `half_life`
- `tests::dual_mode_only_hydrogen` — only Z=1 has `dual_mode=true`
- `tests::emission_color_coverage` — all elements have a color (even if `None`)
- `tests::thread_safety` — spawn multiple threads reading registry concurrently, assert no data races (loom or manual)
- `tests::const_initialization` — verify registry is usable in `const` context (e.g., `const _: () = REGISTRY.validate().is_ok();` if possible)
- `tests::serialization_roundtrip` — serialize/deserialize `ElementSpec` (for preset export future-proofing)

---

## Non-Functional Requirements

| Requirement | Detail |
|-------------|--------|
| **Real-time safety** | Zero allocations in `get()`; no locks; `const`/`static` data only |
| **Thread safety** | Immutable — safe for concurrent read from any thread |
| **Memory** | ~94 × ~200 bytes ≈ 19 KB static data (negligible) |
| **Build** | `cargo build --release` passes; clippy clean; fmt clean |
| **Tests** | `cargo test --all` passes; all invariant tests pass |
| **Documentation** | Each field documented with source (docs/elements.md column or derived) |

---

## Dependencies
- **None** — foundational task
- **Blocks:** Task 007 (Subtractive Engine), Task 008 (FX Chain), Task 009 (UI Periodic Table), Task 010 (Preset Browser), Task 011 (MPE)

---

## Out of Scope for This Task
- Synthesis engine implementations (Task 007+)
- FX chain definitions per element (Task 008)
- UI periodic table rendering (Task 009)
- Preset data format (Task 010)
- Resource loading (samples, wavetables, IRs) — element spec only references by name
- Macro mapping formulas (Task 005/007) — this task provides the *data*, not the *mapping*

---

## Definition of Ready (for SWE)
- [ ] This spec is reviewed and approved
- [ ] `docs/elements.md` roster complete for all 94 elements (H–Pu)
- [ ] All property values sourced/verified (atomic mass, electronegativity, etc. from IUPAC/NIST)
- [ ] Target Rust version confirmed (stable, MSRV)
- [ ] Module location agreed: `src/elements/registry.rs`, `src/elements/spec.rs`, `src/elements/mod.rs`