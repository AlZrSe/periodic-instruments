# Acceptance Criteria — Task 045: Element Argon (Ar, Z=18)

**Source issue:** #45 · Traceability: US-045-001 … US-045-004

> **Rule:** "Current value" is what `src/elements/data.rs` contains today. It is the value **under test**, not the expected answer. If a value is wrong, fix it and keep `docs/elements.md` / `README.md` in sync (AGENTS.md).

## AC-045-001: Identity and placement (US-001)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `atomic_number` | `18` | equals `18`; registry slot `18` holds this spec | IUPAC |
| 2 | `symbol` | `"Ar"` | exact IUPAC symbol, case-sensitive | IUPAC |
| 3 | `name` | `"Argon"` | exact IUPAC spelling used by `docs/elements.md` | IUPAC |
| 4 | `category` | `PBlock` | equals `ElementCategory::from_atomic_number(18)` | IUPAC block |
| 5 | `group` | `18` | equals `18` | IUPAC |
| 6 | `period` | `3` | equals `3` | IUPAC |
| 7 | `block` | `'p'` | equals `category.block_char()` | invariant |

## AC-045-002: Physical and chemical properties (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `state_at_stp` | `Gas` | correct phase at 298.15 K / 1 atm, or documented project convention | CRC Handbook |
| 2 | `atomic_mass` | `39.948` | CIAAW standard weight (±0.005 u) or documented most-stable isotope | IUPAC/CIAAW |
| 3 | `electronegativity` | `0` | Pauling value (±0.01); `0.0` only if undefined and documented | Pauling |
| 4 | `ionization_energy` | `15.76` eV | NIST first ionization energy (±0.01 eV) | NIST ASD |
| 5 | `density` | `1.784` | CRC value; unit convention documented (g/cm³ vs g/L) | CRC Handbook |
| 6 | `melting_point` | `83.81` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 7 | `boiling_point` | `87.3` K | CRC (±1 K) or documented `0.0` exception | CRC Handbook |
| 8 | `valence` | `0` | correct under the documented valence convention | IUPAC |
| 9 | `magnetic_moment` | `0` | correct under the documented unit (Bohr magnetons) | CRC / measured |
| 10 | `emission_color` | `Blue` | consistent with strongest NIST emission lines and the docs glow wording | NIST ASD |

## AC-045-003: State, radioactivity and dual mode (US-002)

| # | Field | Current value | Pass condition | Reference |
|---|-------|---------------|----------------|-----------|
| 1 | `is_radioactive` | `false` | `true` iff the element has no stable isotopes | NUBASE2020 |
| 2 | `half_life` | `NaN` (stable) | representative isotope, in seconds; `NaN` iff stable | NUBASE2020 |
| 3 | `dual_mode` | `false` | `true` only for Hydrogen | docs/elements.md |

## AC-045-004: Sound-design fields (US-003)

Exact string equality with the `docs/elements.md` row (source of truth):

| Field | `docs/elements.md` | Current `data.rs` | Pass |
|-------|--------------------|-------------------|------|
| `sound_description` | Deep inert drone, low-pass, sub bass | Deep inert drone, low-pass, sub bass | MATCH |
| `signature_fx` | Low-pass, sub bass | Low-pass, sub bass | MATCH |
| `human_feel` | Bass drones, sub foundations | Bass drones, sub foundations | MATCH |
| `orchestral_color` | Contrabass, sul tasto, low | Contrabass, sul tasto, low | MATCH |

## AC-045-005: Registry integration

- [ ] `ElementRegistry::get(18)` returns `Some(&ARGON)`.
- [ ] `ElementRegistry::by_symbol("Ar")` returns the same spec.
- [ ] `ElementSpec::validate()` returns `Ok(())` for this spec.
- [ ] The element appears exactly once in `ElementRegistry::all()`.

## AC-045-006: Per-element regression test (US-004)

- [ ] A test (e.g. `element_ar_spec_is_verified`) asserts every verified value from AC-001 … AC-004.
- [ ] Non-obvious values carry a source comment (IUPAC/NIST/CRC/NUBASE).
- [ ] `cargo test --lib elements` passes.
- [ ] Mutation sanity: changing any asserted field makes the test fail.

## AC-045-007: Documentation stays in sync

- [ ] If any value changes: `docs/elements.md` updated (sound fields/roster) and `README.md` mapping tables updated when the property→DSP table is affected (AGENTS.md).
- [ ] No new markdown in the repository root.
- [ ] Git tree clean after the work (no temporary files).

## Grooming notes / open questions (PM)

- Electronegativity `0.0` means *undefined* (`src/elements/spec.rs`). Confirm this element has no Pauling value and document the choice.
- Valence `0`: confirm the chosen valence convention (common valence vs. maximum oxidation state) makes this correct.
- Shared conventions to settle once across all element tasks: density unit, valence convention, meaning of `0.0` electronegativity, and the representative isotope used for `atomic_mass`/`half_life`.

## Definition of Done

All AC-045-001 … 007 pass with evidence attached to the issue; QA verified; no unrelated changes.
