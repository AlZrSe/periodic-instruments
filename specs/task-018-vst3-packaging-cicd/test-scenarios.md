# Test Scenarios — Task 018: VST3 packaging and CI/CD pipeline

Executable checks for QA. Run from the repository root.

## TS-018-001: Local packaging

**Steps:** run the packaging script twice into two directories; validate structure and JSON.
**Expected:** both bundles contain the required files; `moduleinfo.json` parses; checksums equal after normalizing timestamps.
**Evidence:** directory listings + checksums.

## TS-018-002: moduleinfo correctness

**Steps:** compare `moduleinfo.json` fields with `src/plugin/mod.rs` constants.
**Expected:** name, vendor, version, category, CID all match.
**Evidence:** side-by-side table.

## TS-018-003: Clippy gate

**Steps:** push a commit with an unused variable (or `#[allow]`-free warning), open a PR.
**Expected:** clippy job fails.
**Evidence:** CI log link.

## TS-018-004: Test gate

**Steps:** push a commit with a deliberately failing unit test.
**Expected:** test job fails.
**Evidence:** CI log link.

## TS-018-005: Headless load of the packaged artifact

**Steps:** unpack the artifact into `target/release/` and run `cargo run --example headless_host`.
**Expected:** plugin loads and processes audio.
**Evidence:** host output.

## TS-018-006: Release dry run

**Steps:** create a tag on a scratch branch, run the release workflow.
**Expected:** zip files + checksums attached to a draft release; bundle contents complete.
**Evidence:** release URL.

## TS-018-007: README verification

**Steps:** follow the README install steps from a clean machine/VM.
**Expected:** plugin appears in the DAW after rescan.
**Evidence:** screenshots / checklist.

## TS-018-008: CI summary

**Steps:** make one required job fail.
**Expected:** the summary job fails; merge is blocked by branch protection.
**Evidence:** CI log.

## Pass / Fail

**Pass:** AC-018-001 … 006 satisfied with evidence.
**Fail:** any required gate still non-blocking, missing artifact metadata, or an unverified install path.
