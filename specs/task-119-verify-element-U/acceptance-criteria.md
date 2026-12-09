# Acceptance Criteria — Task 119: Element Uranium (U, Z=92)

**Source issue:** #119 · Traceability: US-119-001 … US-119-004

> **Rule:** "Current value" is what `src/elements/data.rs` contains today. It is the value **under test**, not the expected answer. If a value is wrong, fix it and keep `docs/elements.md` / `README.md` in sync (AGENTS.md).

## AC-119-001: Identity and placement (US-001)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `atomic_number` | `92` | equals `92`; registry slot `92` holds this spec | IUPAC |
| 2 | `symbol` | `"U"` | exact IUPAC symbol, case-sensitive | IUPAC |
| 3 | `name` | `"Uranium"` | exact IUPAC spelling used by `docs/elements.md` | IUPAC |
| 4 | `category` | `FBlock` | equals `ElementCategory::from_atomic_number(92)` | IUPAC block |
| 5 | `group` | `3` | equals `3` | IUPAC |
| 6 | `period` | `7` | equals `7` | IUPAC |
| 7 | `block` | `'f'` | equals `category.block_char()` | invariant |

## AC-119-002: Physical and chemical properties (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `state_at_stp` | `Synthetic` | correct phase at 298.15 K / 1 atm, or documented project convention | CRC Handbook |
| 2 | `atomic_mass` | `238.03` | CIAAW standard weight (±0.005 u) or documented most-stable isotope | IUPAC/CIAAW |
| 3 | `electronegativity` | `1.38` | Pauling value (±0.01); `0.0` only if undefined and documented | Pauling |
| 4 | `ionization_energy` | `6.194` eV | NIST first ionization energy (±0.01 eV) | NIST ASD |
| 5 | `density` | `19.1` | CRC value; unit convention documented (g/cm³ vs g/L) | CRC Handbook |
| 6 | `melting_point` | `1405.3` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 7 | `boiling_point` | `4404` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 8 | `valence` | `6` | correct under the documented valence convention | IUPAC |
| 9 | `magnetic_moment` | `0` | correct under the documented unit (Bohr magnetons) | CRC / measured |
| 10 | `emission_color` | `None` | consistent with strongest NIST emission lines and the docs glow wording | NIST ASD |

## AC-119-003: State, radioactivity and dual mode (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `is_radioactive` | `true` | `true` iff the element has no stable isotopes | NUBASE2020 |
| 2 | `half_life` | `4.468e9 * 365.25 * 24.0 * 3600.0` s (4.468 billion years in seconds) → `1.40999e+17` s | representative isotope, in seconds; `NaN` iff stable | NUBASE2020 |
| 3 | `dual_mode` | `false` | `true` only for Hydrogen | docs/elements.md |

## AC-119-004: Sound-design fields (US-003)

Exact string equality with the `docs/elements.md` row (source of truth):

| Field | `docs/elements.md` | Current `data.rs` | Pass |
|-------|--------------------|-------------------|------|
| `sound_description` | Rumbling decaying drone; long granular tail | Rumbling decaying drone; long granular tail | MATCH |
| `signature_fx` | Granular, long reverb tail | Granular, long reverb tail | MATCH |
| `human_feel` | Dark cinematic, tension | Dark cinematic, tension | MATCH |
| `orchestral_color` | Contrabass, col legno, low | Contrabass, col legno, low | MATCH |

## AC-119-005: Registry integration

- [ ] `ElementRegistry::get(92)` returns `Some(&URANIUM)`.
- [ ] `ElementRegistry::by_symbol("U")` returns the same spec.
- [ ] `ElementSpec::validate()` returns `Ok(())` for this spec.
- [ ] The element appears exactly once in `ElementRegistry::all()`.

## AC-119-006: Per-element regression test (US-004)

- [ ] A test (e.g. `element_u_spec_is_verified`) asserts every verified value from AC-001 … AC-004.
- [ ] Non-obvious values carry a source comment (IUPAC/NIST/CRC/NUBASE).
- [ ] `cargo test --lib elements` passes.
- [ ] Mutation sanity: changing any asserted field makes the test fail.

## AC-119-007: Documentation stays in sync

- [ ] If any value changes: `docs/elements.md` updated (sound fields/roster) and `README.md` mapping tables updated when the property→DSP table is affected (AGENTS.md).
- [ ] No new markdown in the repository root.
- [ ] Git tree clean after the work (no temporary files).

## Grooming notes / open questions (PM)

- `state_at_stp = Synthetic` is the project convention for *no stable isotopes* (`src/elements/state.rs`), not a physical phase. Confirm the State-macro mapping (unstable/granular) is intended for this element.
- Radioactive: `half_life` must be the representative isotope's half-life in **seconds** (NUBASE2020) and never NaN (`ElementSpec::validate` enforces this). Confirm the isotope used.
- Shared conventions to settle once across all element tasks: density unit, valence convention, meaning of `0.0` electronegativity, and the representative isotope used for `atomic_mass`/`half_life`.

## Definition of Done

All AC-119-001 … 007 pass with evidence attached to the issue; QA verified; no unrelated changes.
