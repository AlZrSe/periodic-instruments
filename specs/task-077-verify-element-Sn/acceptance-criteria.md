# Acceptance Criteria — Task 077: Element Tin (Sn, Z=50)

**Source issue:** #77 · Traceability: US-077-001 … US-077-004

> **Rule:** "Current value" is what `src/elements/data.rs` contains today. It is the value **under test**, not the expected answer. If a value is wrong, fix it and keep `docs/elements.md` / `README.md` in sync (AGENTS.md).

## AC-077-001: Identity and placement (US-001)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `atomic_number` | `50` | equals `50`; registry slot `50` holds this spec | IUPAC |
| 2 | `symbol` | `"Sn"` | exact IUPAC symbol, case-sensitive | IUPAC |
| 3 | `name` | `"Tin"` | exact IUPAC spelling used by `docs/elements.md` | IUPAC |
| 4 | `category` | `PBlock` | equals `ElementCategory::from_atomic_number(50)` | IUPAC block |
| 5 | `group` | `14` | equals `14` | IUPAC |
| 6 | `period` | `5` | equals `5` | IUPAC |
| 7 | `block` | `'p'` | equals `category.block_char()` | invariant |

## AC-077-002: Physical and chemical properties (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `state_at_stp` | `Solid` | correct phase at 298.15 K / 1 atm, or documented project convention | CRC Handbook |
| 2 | `atomic_mass` | `118.71` | CIAAW standard weight (±0.005 u) or documented most-stable isotope | IUPAC/CIAAW |
| 3 | `electronegativity` | `1.96` | Pauling value (±0.01); `0.0` only if undefined and documented | Pauling |
| 4 | `ionization_energy` | `7.344` eV | NIST first ionization energy (±0.01 eV) | NIST ASD |
| 5 | `density` | `7.265` | CRC value; unit convention documented (g/cm³ vs g/L) | CRC Handbook |
| 6 | `melting_point` | `505.08` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 7 | `boiling_point` | `2875` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 8 | `valence` | `4` | correct under the documented valence convention | IUPAC |
| 9 | `magnetic_moment` | `0` | correct under the documented unit (Bohr magnetons) | CRC / measured |
| 10 | `emission_color` | `None` | consistent with strongest NIST emission lines and the docs glow wording | NIST ASD |

## AC-077-003: State, radioactivity and dual mode (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `is_radioactive` | `false` | `true` iff the element has no stable isotopes | NUBASE2020 |
| 2 | `half_life` | `NaN` (stable) | representative isotope, in seconds; `NaN` iff stable | NUBASE2020 |
| 3 | `dual_mode` | `false` | `true` only for Hydrogen | docs/elements.md |

## AC-077-004: Sound-design fields (US-003)

Exact string equality with the `docs/elements.md` row (source of truth):

| Field | `docs/elements.md` | Current `data.rs` | Pass |
|-------|--------------------|-------------------|------|
| `sound_description` | Metallic warm tone, plucky, plate | Metallic warm tone, plucky, plate | MATCH |
| `signature_fx` | Plate reverb | Plate reverb | MATCH |
| `human_feel` | Bright plucks, retro leads | Bright plucks, retro leads | MATCH |
| `orchestral_color` | Pizzicato strings, bright, mid | Pizzicato strings, bright, mid | MATCH |

## AC-077-005: Registry integration

- [ ] `ElementRegistry::get(50)` returns `Some(&TIN)`.
- [ ] `ElementRegistry::by_symbol("Sn")` returns the same spec.
- [ ] `ElementSpec::validate()` returns `Ok(())` for this spec.
- [ ] The element appears exactly once in `ElementRegistry::all()`.

## AC-077-006: Per-element regression test (US-004)

- [ ] A test (e.g. `element_sn_spec_is_verified`) asserts every verified value from AC-001 … AC-004.
- [ ] Non-obvious values carry a source comment (IUPAC/NIST/CRC/NUBASE).
- [ ] `cargo test --lib elements` passes.
- [ ] Mutation sanity: changing any asserted field makes the test fail.

## AC-077-007: Documentation stays in sync

- [ ] If any value changes: `docs/elements.md` updated (sound fields/roster) and `README.md` mapping tables updated when the property→DSP table is affected (AGENTS.md).
- [ ] No new markdown in the repository root.
- [ ] Git tree clean after the work (no temporary files).

## Grooming notes / open questions (PM)

- None identified during grooming.
- Shared conventions to settle once across all element tasks: density unit, valence convention, meaning of `0.0` electronegativity, and the representative isotope used for `atomic_mass`/`half_life`.

## Definition of Done

All AC-077-001 … 007 pass with evidence attached to the issue; QA verified; no unrelated changes.
