# Acceptance Criteria — Task 046: Element Potassium (K, Z=19)

**Source issue:** #46 · Traceability: US-046-001 … US-046-004

> **Rule:** "Current value" is what `src/elements/data.rs` contains today. It is the value **under test**, not the expected answer. If a value is wrong, fix it and keep `docs/elements.md` / `README.md` in sync (AGENTS.md).

## AC-046-001: Identity and placement (US-001)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `atomic_number` | `19` | equals `19`; registry slot `19` holds this spec | IUPAC |
| 2 | `symbol` | `"K"` | exact IUPAC symbol, case-sensitive | IUPAC |
| 3 | `name` | `"Potassium"` | exact IUPAC spelling used by `docs/elements.md` | IUPAC |
| 4 | `category` | `SBlock` | equals `ElementCategory::from_atomic_number(19)` | IUPAC block |
| 5 | `group` | `1` | equals `1` | IUPAC |
| 6 | `period` | `4` | equals `2` | IUPAC |
| 7 | `block` | `'s'` | equals `category.block_char()` | invariant |

## AC-046-002: Physical and chemical properties (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `state_at_stp` | `Solid` | correct phase at 298.15 K / 1 atm, or documented project convention | CRC Handbook |
| 2 | `atomic_mass` | `39.098` | CIAAW standard weight (±0.005 u) or documented most-stable isotope | IUPAC/CIAAW |
| 3 | `electronegativity` | `0.82` | Pauling value (±0.01); `0.0` only if undefined and documented | Pauling |
| 4 | `ionization_energy` | `4.341` eV | NIST first ionization energy (±0.01 eV) | NIST ASD |
| 5 | `density` | `0.862` | CRC value; unit convention documented (g/cm³ vs g/L) | CRC Handbook |
| 6 | `melting_point` | `336.53` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 7 | `boiling_point` | `1032` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 8 | `valence` | `1` | correct under the documented valence convention | IUPAC |
| 9 | `magnetic_moment` | `0` | correct under the documented unit (Bohr magnetons) | CRC / measured |
| 10 | `emission_color` | `Violet` | consistent with strongest NIST emission lines and the docs glow wording | NIST ASD |

## AC-046-003: State, radioactivity and dual mode (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `is_radioactive` | `false` | `true` iff the element has no stable isotopes | NUBASE2020 |
| 2 | `half_life` | `NaN` (stable) | representative isotope, in seconds; `NaN` iff stable | NUBASE2020 |
| 3 | `dual_mode` | `false` | `true` only for Hydrogen | docs/elements.md |

## AC-046-004: Sound-design fields (US-003)

Exact string equality with the `docs/elements.md` row (source of truth):

| Field | `docs/elements.md` | Current `data.rs` | Pass |
|-------|--------------------|-------------------|------|
| `sound_description` | Soft warm keys, rounded transients, gentle saturation | Soft warm keys, rounded transients, gentle saturation | MATCH |
| `signature_fx` | Tape saturation | Tape saturation | MATCH |
| `human_feel` | Piano-like chords, singer-songwriter beds | Piano-like chords, singer-songwriter beds | MATCH |
| `orchestral_color` | Warm piano, una corda, mid | Warm piano, una corda, mid | MATCH |

## AC-046-005: Registry integration

- [ ] `ElementRegistry::get(19)` returns `Some(&POTASSIUM)`.
- [ ] `ElementRegistry::by_symbol("K")` returns the same spec.
- [ ] `ElementSpec::validate()` returns `Ok(())` for this spec.
- [ ] The element appears exactly once in `ElementRegistry::all()`.

## AC-046-006: Per-element regression test (US-004)

- [ ] A test (e.g. `element_k_spec_is_verified`) asserts every verified value from AC-001 … AC-004.
- [ ] Non-obvious values carry a source comment (IUPAC/NIST/CRC/NUBASE).
- [ ] `cargo test --lib elements` passes.
- [ ] Mutation sanity: changing any asserted field makes the test fail.

## AC-046-007: Documentation stays in sync

- [ ] If any value changes: `docs/elements.md` updated (sound fields/roster) and `README.md` mapping tables updated when the property→DSP table is affected (AGENTS.md).
- [ ] No new markdown in the repository root.
- [ ] Git tree clean after the work (no temporary files).

## Grooming notes / open questions (PM)

- **Placement mismatch:** `data.rs` has group 1/period 4, but the IUPAC layout used by this project expects group 1/period 2.
- Shared conventions to settle once across all element tasks: density unit, valence convention, meaning of `0.0` electronegativity, and the representative isotope used for `atomic_mass`/`half_life`.

## Definition of Done

All AC-046-001 … 007 pass with evidence attached to the issue; QA verified; no unrelated changes.
