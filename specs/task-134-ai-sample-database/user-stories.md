# User Stories — Task 134: AI-generated sample database following per-element instrument guidance

**Source issue:** #134
**Status:** GROOMED
**Labels:** `enhancement`
**Code today:** `resources/` is empty. Every voice is synthesized from `ElementSpec` (`src/elements/data.rs`) through the engines in `src/engines/`. The README states ~2 GB disk for the full pack.

## Context

The sample database is an additional sound layer, not a replacement for synthesis. Every sample must be traceable to the element's documented guidance (`sound_description`, `signature_fx`, `human_feel`, `orchestral_color` in `docs/elements.md` / `ElementSpec`). Family resemblance must be audible, but no two elements may share an identical set.

This issue is large enough that grooming splits it into a **framework phase** (schema, validator, provenance, budget) and a **content phase** (94 element packs), with integration explicitly deferred to a follow-up if needed.

## Decisions proposed by the PM (confirm in the issue thread)

| Open question from the issue | Proposed default | Rationale |
|---|---|---|
| AI tool | One documented tool/model chain per batch, recorded per sample | License must permit redistribution inside the plugin |
| Sample count/length | 4 one-shots (≈1–3 s) + 1 loop (≈4 s) per element | Predictable size (~2 GB total budget) |
| FX variants | Generate dry; render FX variants **offline through `src/fx/`** | Consistency with the in-plugin chain |
| Shipping | Ship inside the VST3 bundle only if under budget; otherwise a separate download with a checksum | README already says ~2 GB |
| License | Redistribution-compatible (e.g. CC0 or a commercial license that allows embedding) | Required to include them in the plugin |

## User Stories

### US-134-001: Manifest schema + validator
**As a** developer
**I want** a documented `manifest.json` schema and a validator (script or test)
**So that** all 94 packs are consistent and machine-checkable.

**Details:**
- Layout: `resources/samples/<NN>_<Symbol>/manifest.json`, `dry/`, `fx/`.
- Manifest fields: element, symbol, atomic_number, guidance (all four docs fields), generator (tool/model/prompt/seed), license, format (sample_rate, bit_depth, channels), samples[] (file, kind, root_note, tags, loop).
- Validator checks: 94 folders, one per Z; `NN` zero-padded and matches Z; symbol matches the registry; guidance equals `docs/elements.md`; files exist; WAV format matches the manifest; no duplicate file hashes across elements; license field non-empty and allowed.
- Runs in CI (or a `cargo test` gated behind a feature if files are large).

### US-134-002: Generate and curate samples per element
**As a** sound designer
**I want** each element's samples to follow its four guidance fields
**So that** the element identity is audible and coherent.

**Details:**
- Prompt template includes all four fields plus family context (group/series).
- At least one dry one-shot per element, plus FX variants matching the signature FX.
- Family resemblance: review by group (e.g. all alkali metals) and by series (lanthanides, actinides).
- No two elements have an identical sample set (hash check).
- Manual curation pass: reject silent/clipped/off-character samples; record the decision.

### US-134-003: Consistent format, naming and normalization
**As a** developer
**I want** a single format and naming convention
**So that** loading and review are predictable.

**Details:**
- 48 kHz / 24-bit / stereo WAV (mono allowed if documented), peak-normalized to −1 dBFS (or loudness-normalized with a documented target).
- Naming: `{Symbol}_{kind}_{root}_{variant}.wav` (e.g. `Fe_one-shot_C3_dry.wav`).
- No DC offset; fade-in/out to avoid clicks; loop points marked for loops.

### US-134-004: Provenance and licensing
**As a** product manager
**I want** every file traceable and legally usable
**So that** the plugin can ship it.

**Details:**
- Tool/model, prompt, seed, date recorded per sample in the manifest.
- License file per element folder or one global `resources/samples/LICENSE.md` plus per-manifest license IDs.
- A project-level summary of the tools used and their terms.

### US-134-005: Size budget
**As a** product manager
**I want** the total size measured and budgeted
**So that** the plugin stays installable.

**Details:**
- Budget documented (default: ≤ 2 GB for all 94 packs, aligned with the README).
- Per-element average budget = total / 94.
- CI or a script reports the total; exceeding the budget fails the check.

### US-134-006: Integration or explicit follow-up split
**As a** developer
**I want** to know whether playback integration is part of this task
**So that** the scope stays shippable.

**Details:**
- Minimum for this task: the files + manifest + validator + a loader API that can resolve a sample by element/kind/root (no UI).
- Playback engine / UI browsing: follow-up issue if not implemented here (recommended: split).
- `README.md` and `docs/elements.md` stay in sync with what ships.

## Non-Functional Requirements

| Requirement | Detail |
|---|---|
| Reproducibility | Manifest records generator + seed; regeneration is documented. |
| Audio quality | No clipping, no DC, no clicks; loop points valid. |
| Disk | Budget respected; files compressed only if lossless. |
| Legal | Redistribution license for every file. |

## Out of Scope

- New synthesis engines or DSP changes.
- Recording real-world instruments (AI-generated only).
- UI for browsing samples.
- Sample playback engine if split into a follow-up.

## Dependencies

- Depends on the complete element roster (#6/#7, done).
- Related: #10 (FX chain for offline FX rendering), #15 (preset integration).

## Definition of Ready (for SWE)

- [ ] This spec approved and the decisions table confirmed.
- [ ] AI generation tool and license confirmed.
- [ ] Disk budget confirmed.
- [ ] Integration split confirmed (this task vs follow-up).
