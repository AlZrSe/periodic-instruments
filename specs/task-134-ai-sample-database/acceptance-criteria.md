# Acceptance Criteria — Task 134: AI-generated sample database

**Source issue:** #134 · Traceability: US-134-001 … US-134-006

## AC-134-001: Manifest + validator (US-001)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Schema documented (fields, types, required/optional) | Doc inspection | Schema doc |
| 2 | Validator reports 94/94 packs when complete | Validator output | Log |
| 3 | Validator fails on: missing folder, wrong symbol/Z, guidance mismatch, missing file, wrong WAV format, duplicate hash, missing license | Negative tests (one per case) | Validator output |
| 4 | Validator runs in CI or a documented gated test | CI log | Workflow run |

## AC-134-002: Content per element (US-002)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Every element has ≥ 1 dry one-shot | Validator | Log |
| 2 | FX variants exist and match the documented signature FX | Manifest + manual review | Report |
| 3 | Manifest guidance equals `docs/elements.md` for all four fields | Validator | Log |
| 4 | No two elements share an identical sample set | Hash comparison | Report |
| 5 | Family resemblance reviewed by group/series with notes | Review record | Notes |
| 6 | No sample is silent, clipped or off-character after curation | Automated (peak/RMS) + manual | Report |

## AC-134-003: Format and naming (US-003)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | All files are 48 kHz / 24-bit WAV (or documented exception) | Validator (header parse) | Log |
| 2 | Naming convention enforced | Validator regex | Log |
| 3 | Peak ≤ −1 dBFS, no DC offset, fades applied | Automated analysis | Report |
| 4 | Loop files have valid loop points | Manual/automated | Report |

## AC-134-004: Provenance and license (US-004)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Tool/model/prompt/seed/date recorded per sample | Manifest inspection | Dump |
| 2 | License allows redistribution inside the plugin | Legal review | Review notes |
| 3 | License file present and referenced | Validator | Log |

## AC-134-005: Size budget (US-005)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Total size measured and reported | Script output | Report |
| 2 | Total ≤ the agreed budget | Script assertion | Report |
| 3 | Per-element average recorded | Report | Report |

## AC-134-006: Integration split (US-006)

| # | Criterion | Verification | Evidence |
|---|-----------|--------------|----------|
| 1 | Loader API resolves element/kind/root → path (no UI) | Unit test | Test output |
| 2 | Playback engine/UI split into a follow-up issue if not done here | Issue link | Issue |
| 3 | README and docs updated to describe what ships | Review | Diff |

## Definition of Done

All AC pass with evidence attached to the issue; QA verified; licenses reviewed; follow-up issues filed for deferred parts.
