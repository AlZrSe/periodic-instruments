# Acceptance Criteria — Task 029: Element Helium (He, Z=2)

**Source issue:** #29 · Traceability: US-029-001 … US-029-004

> **Rule:** "Current value" is what `src/elements/data.rs` contains today. It is the value **under test**, not the expected answer. If a value is wrong, fix it and keep `docs/elements.md` / `README.md` in sync (AGENTS.md).

## AC-029-001: Identity and placement (US-001)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `atomic_number` | `2` | equals `2`; registry slot `2` holds this spec | IUPAC |
| 2 | `symbol` | `"He"` | exact IUPAC symbol, case-sensitive | IUPAC |
| 3 | `name` | `"Helium"` | exact IUPAC spelling used by `docs/elements.md` | IUPAC |
| 4 | `category` | `SBlock` | equals `ElementCategory::from_atomic_number(2)` | IUPAC block |
| 5 | `group` | `18` | equals `18` | IUPAC |
| 6 | `period` | `1` | equals `1` | IUPAC |
| 7 | `block` | `'s'` | equals `category.block_char()` | invariant |

## AC-029-002: Physical and chemical properties (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `state_at_stp` | `Gas` | correct phase at 298.15 K / 1 atm, or documented project convention | CRC Handbook |
| 2 | `atomic_mass` | `4.003` | CIAAW standard weight (±0.005 u) or documented most-stable isotope | IUPAC/CIAAW |
| 3 | `electronegativity` | `0` | Pauling value (±0.01); `0.0` only if undefined and documented | Pauling |
| 4 | `ionization_energy` | `24.587` eV | NIST first ionization energy (±0.01 eV) | NIST ASD |
| 5 | `density` | `0.1785` | CRC value; unit convention documented (g/cm³ vs g/L) | CRC Handbook |
| 6 | `melting_point` | `0.95` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 7 | `boiling_point` | `4.22` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 8 | `valence` | `0` | correct under the documented valence convention | IUPAC |
| 9 | `magnetic_moment` | `0` | correct under the documented unit (Bohr magnetons) | CRC / measured |
| 10 | `emission_color` | `Red` | consistent with strongest NIST emission lines and the docs glow wording | NIST ASD |

## AC-029-003: State, radioactivity and dual mode (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `is_radioactive` | `false` | `true` iff the element has no stable isotopes | NUBASE2020 |
| 2 | `half_life` | `NaN` (stable) | representative isotope, in seconds; `NaN` iff stable | NUBASE2020 |
| 3 | `dual_mode` | `false` | `true` only for Hydrogen | docs/elements.md |

## AC-029-004: Sound-design fields (US-003)

Exact string equality with the `docs/elements.md` row (source of truth):

| Field | `docs/elements.md` | Current `data.rs` | Pass |
|-------|--------------------|-------------------|------|
| `sound_description` | Breath-like noise pad, chorus, gentle delay | Breath-like noise pad, chorus, gentle delay | MATCH |
| `signature_fx` | Chorus, gentle delay | Chorus, gentle delay | MATCH |
| `human_feel` | Light floating textures, intros | Light floating textures, intros | MATCH |
| `orchestral_color` | Flute, breath, high | Flute, breath, high | MATCH |

## AC-029-005: Registry integration

- [ ] `ElementRegistry::get(2)` returns `Some(&HELIUM)`.
- [ ] `ElementRegistry::by_symbol("He")` returns the same spec.
- [ ] `ElementSpec::validate()` returns `Ok(())` for this spec.
- [ ] The element appears exactly once in `ElementRegistry::all()`.

## AC-029-006: Per-element regression test (US-004)

- [ ] A test (e.g. `element_he_spec_is_verified`) asserts every verified value from AC-001 … AC-004.
- [ ] Non-obvious values carry a source comment (IUPAC/NIST/CRC/NUBASE).
- [ ] `cargo test --lib elements` passes.
- [ ] Mutation sanity: changing any asserted field makes the test fail.

## AC-029-007: Documentation stays in sync

- [ ] If any value changes: `docs/elements.md` updated (sound fields/roster) and `README.md` mapping tables updated when the property→DSP table is affected (AGENTS.md).
- [ ] No new markdown in the repository root.
- [ ] Git tree clean after the work (no temporary files).

## Grooming notes / open questions (PM)

- Density `0.1785` for a gas looks like g/L while the struct doc says g/cm³ (solids such as Fe use g/cm³). The unit convention must be settled and documented.
- Electronegativity `0.0` means *undefined* (`src/elements/spec.rs`). Confirm this element has no Pauling value and document the choice.
- Valence `0`: confirm the chosen valence convention (common valence vs. maximum oxidation state) makes this correct.
- Shared conventions to settle once across all element tasks: density unit, valence convention, meaning of `0.0` electronegativity, and the representative isotope used for `atomic_mass`/`half_life`.

## Definition of Done

All AC-029-001 … 007 pass with evidence attached to the issue; QA verified; no unrelated changes.
