# Test Scenarios — Task 070: Element Technetium (Tc, Z=43)

Executable checks for QA. Run from the repository root.

## TS-070-001: Baseline suite is green

**Steps:** `cargo test --lib elements`
**Expected:** all element tests pass before any change.
**Evidence:** command output.

## TS-070-002: Field-by-field source check (AC-001 … AC-003)

**Steps:** for every row of the AC tables, look the value up in the cited reference and fill:

| Field | `data.rs` | Reference value | Source (URL / edition) | Match? |
|-------|-----------|-----------------|------------------------|--------|
| … | … | … | … | yes/no |

**Expected:** every row matches, or `data.rs` is corrected with the reference cited in a comment.
**Evidence:** filled table attached to the issue.

## TS-070-003: `docs/elements.md` sound row (AC-004)

**Steps:** compare the four strings with the Technetium row of `docs/elements.md`, character by character (e.g. `grep` the row and diff against `data.rs`).
**Expected:** exact equality for all four fields.
**Evidence:** diff output (empty).

## TS-070-004: Registry round-trip (AC-005)

**Steps:** run the element registry tests, or a one-off test asserting `get(43)`, `by_symbol("Tc")` and `validate()`.
**Expected:** all return the expected spec and `Ok(())`.
**Evidence:** test output.

## TS-070-005: Regression test + mutation check (AC-006)

**Steps:**
1. Add the per-element test asserting the verified values.
2. Run `cargo test --lib element_tc` → must pass.
3. Temporarily change one asserted value in `data.rs`.
4. Run the test again → must fail.
5. Revert the change.

**Expected:** pass, then fail, then pass after revert.
**Evidence:** three command outputs.

## TS-070-006: Final gates

**Steps:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all`
**Expected:** all clean.
**Evidence:** command outputs.

## Pass / Fail

**Pass:** AC-070-001 … 007 all satisfied with evidence.
**Fail:** any unverified field, any mismatch left uncorrected, missing regression test, or a red final gate.
