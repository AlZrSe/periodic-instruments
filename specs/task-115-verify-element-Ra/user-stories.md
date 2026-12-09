# User Stories — Task 115: Element Radium (Ra, Z=88) — Verify ElementSpec data

**Source issue:** #115
**Status:** GROOMED
**Depends on:** #6 (Element Data Model and Registry) — done
**Shared framework:** `specs/task-006-element-data-model-registry/`, `specs/task-007-populate-element-property-data/`

## Context

- Roster entry: Group 2 — Alkaline Earth Metals (Be, Mg, Ca, Sr, Ba, Ra) in `docs/elements.md`.
- Family resemblance: percussive, mallet-like pings with dry transients; weight and sustain grow down the group.
- Code entry: `crate::elements::data::RADIUM` (`ElementSpec`), reachable via `ElementRegistry::get(88)` and `ElementRegistry::by_symbol("Ra")`.
- `docs/elements.md` row for Radium:
  - **Sound:** Dark long-decaying mallet, saturated tail
  - **Signature FX:** Long reverb tail, saturation
  - **Human feel / production use:** Ominous percussion
  - **Orchestral color:** Bowed tam-tam, low

## User Stories

### US-115-001: Identity and periodic-table placement verified
**As a** data curator
**I want** Ra's identity fields (`atomic_number`, `symbol`, `name`, `category`, `group`, `period`, `block`) checked against IUPAC
**So that** Radium is placed in the right cell and block and the f-block rule stays intact.

**Details:**
- Current: `atomic_number = 88`, `symbol = "Ra"`, `name = "Radium"`, `category = SBlock`, `group = 2`, `period = 7`, `block = 's'`.
- IUPAC layout expects **group 2, period 2** (this project places the f-block in group 3).
- `block` must equal `category.block_char()`.

### US-115-002: Physical and chemical properties verified against authoritative references
**As a** DSP engineer
**I want** Ra's physical properties verified against IUPAC/NIST/CRC references
**So that** the Mass / Reactivity / State / Radiance macro mappings are fed correct data.

**Details:**
- Fields: `state_at_stp`, `atomic_mass`, `electronegativity`, `ionization_energy`, `density`, `melting_point`, `boiling_point`, `valence`, `magnetic_moment`, `emission_color`, `is_radioactive`, `half_life`.
- Current values are listed in `acceptance-criteria.md` and are **under test**, not trusted.
- `half_life` unit is seconds (`src/elements/spec.rs`); stable elements must be `NaN`.

### US-115-003: Sound-design guidance matches `docs/elements.md`
**As a** sound designer
**I want** `sound_description`, `signature_fx`, `human_feel` and `orchestral_color` to match the Radium row of `docs/elements.md` exactly
**So that** the roster remains the single source of truth for this element's character.

### US-115-004: Per-element regression test
**As a** developer
**I want** a unit test that pins the verified values for Ra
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
