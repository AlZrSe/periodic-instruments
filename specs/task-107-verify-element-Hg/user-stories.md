# User Stories — Task 107: Element Mercury (Hg, Z=80) — Verify ElementSpec data

**Source issue:** #107
**Status:** GROOMED
**Depends on:** #6 (Element Data Model and Registry) — done
**Shared framework:** `specs/task-006-element-data-model-registry/`, `specs/task-007-populate-element-property-data/`

## Context

- Roster entry: Group 12 — Zinc Family (Zn, Cd, Hg) in `docs/elements.md`.
- Family resemblance: soft-to-liquid metals.
- Code entry: `crate::elements::data::MERCURY` (`ElementSpec`), reachable via `ElementRegistry::get(80)` and `ElementRegistry::by_symbol("Hg")`.
- `docs/elements.md` row for Mercury:
  - **Sound:** Flowing liquid glide, phaser, flanger
  - **Signature FX:** Phaser, flanger
  - **Human feel / production use:** Portamento leads, smooth bass
  - **Orchestral color:** Glissando strings, portamento

## User Stories

### US-107-001: Identity and periodic-table placement verified
**As a** data curator
**I want** Hg's identity fields (`atomic_number`, `symbol`, `name`, `category`, `group`, `period`, `block`) checked against IUPAC
**So that** Mercury is placed in the right cell and block and the f-block rule stays intact.

**Details:**
- Current: `atomic_number = 80`, `symbol = "Hg"`, `name = "Mercury"`, `category = DBlock`, `group = 12`, `period = 6`, `block = 'd'`.
- IUPAC layout expects **group 12, period 6** (this project places the f-block in group 3).
- `block` must equal `category.block_char()`.

### US-107-002: Physical and chemical properties verified against authoritative references
**As a** DSP engineer
**I want** Hg's physical properties verified against IUPAC/NIST/CRC references
**So that** the Mass / Reactivity / State / Radiance macro mappings are fed correct data.

**Details:**
- Fields: `state_at_stp`, `atomic_mass`, `electronegativity`, `ionization_energy`, `density`, `melting_point`, `boiling_point`, `valence`, `magnetic_moment`, `emission_color`, `is_radioactive`, `half_life`.
- Current values are listed in `acceptance-criteria.md` and are **under test**, not trusted.
- `half_life` unit is seconds (`src/elements/spec.rs`); stable elements must be `NaN`.

### US-107-003: Sound-design guidance matches `docs/elements.md`
**As a** sound designer
**I want** `sound_description`, `signature_fx`, `human_feel` and `orchestral_color` to match the Mercury row of `docs/elements.md` exactly
**So that** the roster remains the single source of truth for this element's character.

### US-107-004: Per-element regression test
**As a** developer
**I want** a unit test that pins the verified values for Hg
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
