# User Stories — Task 031: Element Beryllium (Be, Z=4) — Verify ElementSpec data

**Source issue:** #31
**Status:** GROOMED
**Depends on:** #6 (Element Data Model and Registry) — done
**Shared framework:** `specs/task-006-element-data-model-registry/`, `specs/task-007-populate-element-property-data/`

## Context

- Roster entry: Group 2 — Alkaline Earth Metals (Be, Mg, Ca, Sr, Ba, Ra) in `docs/elements.md`.
- Family resemblance: percussive, mallet-like pings with dry transients; weight and sustain grow down the group.
- Code entry: `crate::elements::data::BERYLLIUM` (`ElementSpec`), reachable via `ElementRegistry::get(4)` and `ElementRegistry::by_symbol("Be")`.
- `docs/elements.md` row for Beryllium:
  - **Sound:** Crisp mallet, very short decay, bright transient
  - **Signature FX:** Tight room reverb
  - **Human feel / production use:** Percussive accents, bright transients
  - **Orchestral color:** Glockenspiel, hard mallet, high

## User Stories

### US-031-001: Identity and periodic-table placement verified
**As a** data curator
**I want** Be's identity fields (`atomic_number`, `symbol`, `name`, `category`, `group`, `period`, `block`) checked against IUPAC
**So that** Beryllium is placed in the right cell and block and the f-block rule stays intact.

**Details:**
- Current: `atomic_number = 4`, `symbol = "Be"`, `name = "Beryllium"`, `category = SBlock`, `group = 2`, `period = 2`, `block = 's'`.
- IUPAC layout expects **group 2, period 2** (this project places the f-block in group 3).
- `block` must equal `category.block_char()`.

### US-031-002: Physical and chemical properties verified against authoritative references
**As a** DSP engineer
**I want** Be's physical properties verified against IUPAC/NIST/CRC references
**So that** the Mass / Reactivity / State / Radiance macro mappings are fed correct data.

**Details:**
- Fields: `state_at_stp`, `atomic_mass`, `electronegativity`, `ionization_energy`, `density`, `melting_point`, `boiling_point`, `valence`, `magnetic_moment`, `emission_color`, `is_radioactive`, `half_life`.
- Current values are listed in `acceptance-criteria.md` and are **under test**, not trusted.
- `half_life` unit is seconds (`src/elements/spec.rs`); stable elements must be `NaN`.

### US-031-003: Sound-design guidance matches `docs/elements.md`
**As a** sound designer
**I want** `sound_description`, `signature_fx`, `human_feel` and `orchestral_color` to match the Beryllium row of `docs/elements.md` exactly
**So that** the roster remains the single source of truth for this element's character.

### US-031-004: Per-element regression test
**As a** developer
**I want** a unit test that pins the verified values for Be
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
