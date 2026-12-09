# Acceptance Criteria — Task 028: Element Hydrogen (H, Z=1)

**Source issue:** #28 · Traceability: US-028-001 … US-028-004

> **Rule:** "Current value" is what `src/elements/data.rs` contains today. It is the value **under test**, not the expected answer. If a value is wrong, fix it and keep `docs/elements.md` / `README.md` in sync (AGENTS.md).

## AC-028-001: Identity and placement (US-001)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `atomic_number` | `1` | equals `1`; registry slot `1` holds this spec | IUPAC |
| 2 | `symbol` | `"H"` | exact IUPAC symbol, case-sensitive | IUPAC |
| 3 | `name` | `"Hydrogen"` | exact IUPAC spelling used by `docs/elements.md` | IUPAC |
| 4 | `category` | `SBlock` | equals `ElementCategory::from_atomic_number(1)` | IUPAC block |
| 5 | `group` | `1` | equals `1` | IUPAC |
| 6 | `period` | `1` | equals `1` | IUPAC |
| 7 | `block` | `'s'` | equals `category.block_char()` | invariant |

## AC-028-002: Physical and chemical properties (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `state_at_stp` | `Gas` | correct phase at 298.15 K / 1 atm, or documented project convention | CRC Handbook |
| 2 | `atomic_mass` | `1.008` | CIAAW standard weight (±0.005 u) or documented most-stable isotope | IUPAC/CIAAW |
| 3 | `electronegativity` | `2.2` | Pauling value (±0.01); `0.0` only if undefined and documented | Pauling |
| 4 | `ionization_energy` | `13.598` eV | NIST first ionization energy (±0.01 eV) | NIST ASD |
| 5 | `density` | `0.0899` | CRC value; unit convention documented (g/cm³ vs g/L) | CRC Handbook |
| 6 | `melting_point` | `13.99` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 7 | `boiling_point` | `20.27` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 8 | `valence` | `1` | correct under the documented valence convention | IUPAC |
| 9 | `magnetic_moment` | `0` | correct under the documented unit (Bohr magnetons) | CRC / measured |
| 10 | `emission_color` | `Violet` | consistent with strongest NIST emission lines and the docs glow wording | NIST ASD |

## AC-028-003: State, radioactivity and dual mode (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `is_radioactive` | `false` | `true` iff the element has no stable isotopes | NUBASE2020 |
| 2 | `half_life` | `NaN` (stable) | representative isotope, in seconds; `NaN` iff stable | NUBASE2020 |
| 3 | `dual_mode` | `true` | `true` only for Hydrogen | docs/elements.md |

## AC-028-004: Sound-design fields (US-003)

Exact string equality with the `docs/elements.md` row (source of truth):

| Field | `docs/elements.md` | Current `data.rs` | Pass |
|-------|--------------------|-------------------|------|
| `sound_description` | Airy high sine pad with sparse harmonics (alkali-like openness) and a bright, reactive halogen-like edge | Airy high sine pad with sparse harmonics (alkali-like openness) and a bright, reactive halogen-like edge | MATCH |
| `signature_fx` | Shimmer reverb, high-pass | Shimmer reverb, high-pass | MATCH |
| `human_feel` | Ethereal top-end layers, ambient beds, sharp transient accents (dual mode) | Ethereal top-end layers, ambient beds, sharp transient accents (dual mode) | MATCH |
| `orchestral_color` | Piccolo harmonics, flutter-tongue, high register | Piccolo harmonics, flutter-tongue, high register | MATCH |

## AC-028-005: Registry integration

- [ ] `ElementRegistry::get(1)` returns `Some(&HYDROGEN)`.
- [ ] `ElementRegistry::by_symbol("H")` returns the same spec.
- [ ] `ElementSpec::validate()` returns `Ok(())` for this spec.
- [ ] The element appears exactly once in `ElementRegistry::all()`.

## AC-028-006: Per-element regression test (US-004)

- [ ] A test (e.g. `element_h_spec_is_verified`) asserts every verified value from AC-001 … AC-004.
- [ ] Non-obvious values carry a source comment (IUPAC/NIST/CRC/NUBASE).
- [ ] `cargo test --lib elements` passes.
- [ ] Mutation sanity: changing any asserted field makes the test fail.

## AC-028-007: Documentation stays in sync

- [ ] If any value changes: `docs/elements.md` updated (sound fields/roster) and `README.md` mapping tables updated when the property→DSP table is affected (AGENTS.md).
- [ ] No new markdown in the repository root.
- [ ] Git tree clean after the work (no temporary files).

## Grooming notes / open questions (PM)

- Density `0.0899` for a gas looks like g/L while the struct doc says g/cm³ (solids such as Fe use g/cm³). The unit convention must be settled and documented.
- `dual_mode = true`: only Hydrogen may set this (`ElementSpec::validate` enforces it).
- Shared conventions to settle once across all element tasks: density unit, valence convention, meaning of `0.0` electronegativity, and the representative isotope used for `atomic_mass`/`half_life`.

## Definition of Done

All AC-028-001 … 007 pass with evidence attached to the issue; QA verified; no unrelated changes.
