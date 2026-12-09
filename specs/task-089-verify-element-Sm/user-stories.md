# User Stories — Task 089: Element Samarium (Sm, Z=62) — Verify ElementSpec data

**Source issue:** #89
**Status:** GROOMED
**Depends on:** #6 (Element Data Model and Registry) — done
**Shared framework:** `specs/task-006-element-data-model-registry/`, `specs/task-007-populate-element-property-data/`

## Context

- Roster entry: Group 3 — Scandium Family (Sc, Y) + f-block / Lanthanide series (Ce–Lu) in `docs/elements.md`.
- Family resemblance: rare-earth shimmer; each has a distinct formant/spectral color from its emission lines.
- Code entry: `crate::elements::data::SAMARIUM` (`ElementSpec`), reachable via `ElementRegistry::get(62)` and `ElementRegistry::by_symbol("Sm")`.
- `docs/elements.md` row for Samarium:
  - **Sound:** Warm dark rare-earth; slow filter movement
  - **Signature FX:** Plate reverb, saturation
  - **Human feel / production use:** Moody beds, evolving pads
  - **Orchestral color:** Low cellos, con sordino

## User Stories

### US-089-001: Identity and periodic-table placement verified
**As a** data curator
**I want** Sm's identity fields (`atomic_number`, `symbol`, `name`, `category`, `group`, `period`, `block`) checked against IUPAC
**So that** Samarium is placed in the right cell and block and the f-block rule stays intact.

**Details:**
- Current: `atomic_number = 62`, `symbol = "Sm"`, `name = "Samarium"`, `category = FBlock`, `group = 3`, `period = 6`, `block = 'f'`.
- IUPAC layout expects **group 3, period 6** (this project places the f-block in group 3).
- f-block rule: lanthanides and actinides live **only** in group 3 (f-block) and must not be duplicated in groups 4–7 (`docs/elements.md` design decision).
- `block` must equal `category.block_char()`.

### US-089-002: Physical and chemical properties verified against authoritative references
**As a** DSP engineer
**I want** Sm's physical properties verified against IUPAC/NIST/CRC references
**So that** the Mass / Reactivity / State / Radiance macro mappings are fed correct data.

**Details:**
- Fields: `state_at_stp`, `atomic_mass`, `electronegativity`, `ionization_energy`, `density`, `melting_point`, `boiling_point`, `valence`, `magnetic_moment`, `emission_color`, `is_radioactive`, `half_life`.
- Current values are listed in `acceptance-criteria.md` and are **under test**, not trusted.
- `half_life` unit is seconds (`src/elements/spec.rs`); stable elements must be `NaN`.

### US-089-003: Sound-design guidance matches `docs/elements.md`
**As a** sound designer
**I want** `sound_description`, `signature_fx`, `human_feel` and `orchestral_color` to match the Samarium row of `docs/elements.md` exactly
**So that** the roster remains the single source of truth for this element's character.

### US-089-004: Per-element regression test
**As a** developer
**I want** a unit test that pins the verified values for Sm
**So that** an accidental edit to this element fails CI instead of silently changing the instrument.

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Data stays `const` | No runtime initialization, no allocation; the registry remains `static`. |
| Deterministic test | No network access, no time/random dependence. |
| Traceability | Every non-obvious value carries a comment with its reference. |
| No DSP change | This task verifies data only; mapping formulas are out of scope. |

## Out of Scope

- Other elements (each has its own issue).
- Changing DSP mapping formulas or macro curves.
- Rewriting `docs/elements.md` sound text (only fix a genuine mismatch).
- New dependencies.

## Definition of Ready (for SWE)

- [ ] This spec is reviewed and approved.
- [ ] Shared conventions (density unit, valence convention, `0.0` electronegativity, half-life isotope) are agreed in the issue thread.
- [ ] `docs/elements.md` and `src/elements/data.rs` are the versions this spec was written against.
