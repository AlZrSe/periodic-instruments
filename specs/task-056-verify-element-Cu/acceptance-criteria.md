# Acceptance Criteria — Task 056: Element Copper (Cu, Z=29)

**Source issue:** #56 · Traceability: US-056-001 … US-056-004

> **Rule:** "Current value" is what `src/elements/data.rs` contains today. It is the value **under test**, not the expected answer. If a value is wrong, fix it and keep `docs/elements.md` / `README.md` in sync (AGENTS.md).

## AC-056-001: Identity and placement (US-001)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `atomic_number` | `29` | equals `29`; registry slot `29` holds this spec | IUPAC |
| 2 | `symbol` | `"Cu"` | exact IUPAC symbol, case-sensitive | IUPAC |
| 3 | `name` | `"Copper"` | exact IUPAC spelling used by `docs/elements.md` | IUPAC |
| 4 | `category` | `DBlock` | equals `ElementCategory::from_atomic_number(29)` | IUPAC block |
| 5 | `group` | `11` | equals `11` | IUPAC |
| 6 | `period` | `4` | equals `4` | IUPAC |
| 7 | `block` | `'d'` | equals `category.block_char()` | invariant |

## AC-056-002: Physical and chemical properties (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `state_at_stp` | `Solid` | correct phase at 298.15 K / 1 atm, or documented project convention | CRC Handbook |
| 2 | `atomic_mass` | `63.546` | CIAAW standard weight (±0.005 u) or documented most-stable isotope | IUPAC/CIAAW |
| 3 | `electronegativity` | `1.9` | Pauling value (±0.01); `0.0` only if undefined and documented | Pauling |
| 4 | `ionization_energy` | `7.726` eV | NIST first ionization energy (±0.01 eV) | NIST ASD |
| 5 | `density` | `8.96` | CRC value; unit convention documented (g/cm³ vs g/L) | CRC Handbook |
| 6 | `melting_point` | `1357.77` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 7 | `boiling_point` | `2835` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 8 | `valence` | `1` | correct under the documented valence convention | IUPAC |
| 9 | `magnetic_moment` | `0` | correct under the documented unit (Bohr magnetons) | CRC / measured |
| 10 | `emission_color` | `None` | consistent with strongest NIST emission lines and the docs glow wording | NIST ASD |

## AC-056-003: State, radioactivity and dual mode (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `is_radioactive` | `false` | `true` iff the element has no stable isotopes | NUBASE2020 |
| 2 | `half_life` | `NaN` (stable) | representative isotope, in seconds; `NaN` iff stable | NUBASE2020 |
| 3 | `dual_mode` | `false` | `true` only for Hydrogen | docs/elements.md |

## AC-056-004: Sound-design fields (US-003)

Exact string equality with the `docs/elements.md` row (source of truth):

| Field | `docs/elements.md` | Current `data.rs` | Pass |
|-------|--------------------|-------------------|------|
| `sound_description` | Warm conductive tone, chorus, analog delay | Warm conductive tone, chorus, analog delay | MATCH |
| `signature_fx` | Chorus, analog delay | Chorus, analog delay | MATCH |
| `human_feel` | Soul/R&B chords, smooth leads | Soul/R&B chords, smooth leads | MATCH |
| `orchestral_color` | French horn, legato, mid | French horn, legato, mid | MATCH |

## AC-056-005: Registry integration

- [ ] `ElementRegistry::get(29)` returns `Some(&COPPER)`.
- [ ] `ElementRegistry::by_symbol("Cu")` returns the same spec.
- [ ] `ElementSpec::validate()` returns `Ok(())` for this spec.
- [ ] The element appears exactly once in `ElementRegistry::all()`.

## AC-056-006: Per-element regression test (US-004)

- [ ] A test (e.g. `element_cu_spec_is_verified`) asserts every verified value from AC-001 … AC-004.
- [ ] Non-obvious values carry a source comment (IUPAC/NIST/CRC/NUBASE).
- [ ] `cargo test --lib elements` passes.
- [ ] Mutation sanity: changing any asserted field makes the test fail.

## AC-056-007: Documentation stays in sync

- [ ] If any value changes: `docs/elements.md` updated (sound fields/roster) and `README.md` mapping tables updated when the property→DSP table is affected (AGENTS.md).
- [ ] No new markdown in the repository root.
- [ ] Git tree clean after the work (no temporary files).

## Grooming notes / open questions (PM)

- None identified during grooming.
- Shared conventions to settle once across all element tasks: density unit, valence convention, meaning of `0.0` electronegativity, and the representative isotope used for `atomic_mass`/`half_life`.

## Definition of Done

All AC-056-001 … 007 pass with evidence attached to the issue; QA verified; no unrelated changes.
