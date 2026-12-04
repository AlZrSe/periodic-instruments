# Task 122: Verify Release VST3 Plugin Loads in DAW — Acceptance Criteria

**Source Issue:** #122 (Verify release VST3 plugin loads in DAW with default settings)  
**Status:** GROOMED — Ready for SWE Implementation

---

## Acceptance Criteria

### AC-001: Release Build Produces Correct VST3 Bundle Structure
- [ ] `cargo build --release` produces `target/release/Periodic Instruments.vst3/`
- [ ] Bundle structure:
  - `Contents/x86_64-win/Periodic Instruments.vst3` (binary)
  - `Contents/Resources/moduleinfo.json`
- [ ] Binary exports VST3 entry points: `GetPluginFactory`, `InitDll`, `ExitDll` (verified via `dumpbin /exports` or similar)
- [ ] `moduleinfo.json` contains:
  - Factory Info: Vendor "AlZrSe"
  - Class: CID `706572696F646963496E737472756D656E74`
  - Class Name: "Periodic Instruments"
  - Class Vendor: "AlZrSe"
  - Version: "0.1.0" (matches Cargo.toml)
  - Sub Categories: ["Instrument", "Synth"]
  - Category: "Audio Module Class"

### AC-002: FL Studio Detects Plugin After Standard Rescan
- [ ] Plugin copied to `C:\Program Files\Common Files\VST3\Periodic Instruments.vst3`
- [ ] FL Studio Plugin Manager → "Manage plugins" → "Find more plugins" / "Refresh" detects it
- [ ] Plugin appears in plugin list with:
  - Name: "Periodic Instruments"
  - Vendor: "AlZrSe"
  - Type: Instrument (Synth)
  - Path: `C:\Program Files\Common Files\VST3\Periodic Instruments.vst3\Contents\x86_64-win\Periodic Instruments.vst3`

### AC-003: Plugin Instantiates and Loads Without Errors
- [ ] Adding plugin to a channel in FL Studio succeeds (no error dialog)
- [ ] Plugin UI opens (if `editor` feature enabled) or headless mode functions
- [ ] Default patch (Hydrogen, macros at 0.5) produces audible output on MIDI note-on
- [ ] No "missing dependency" errors (e.g., no VCRUNTIME140.dll missing, no VST3 SDK runtime issues)
- [ ] No audio engine crashes during instantiation or first note

### AC-004: Plugin Metadata Correct in DAW
- [ ] Plugin reports name "Periodic Instruments" to host
- [ ] Plugin reports vendor "AlZrSe" to host
- [ ] Plugin category reported as Instrument | Synth
- [ ] Plugin CID matches `moduleinfo.json` and is unique
- [ ] Version reported as "0.1.0"

### AC-005: Installation Steps Documented
- [ ] `README.md` or `docs/installation.md` contains:
  - Standard VST3 install path for Windows: `C:\Program Files\Common Files\VST3\`
  - Steps to copy `Periodic Instruments.vst3` folder to that location
  - FL Studio rescan steps (Plugin Manager → Manage plugins → Find more plugins / Refresh)
  - Verified FL Studio version (e.g., "FL Studio 21.2+")
  - Note: administrator rights may be required for Program Files

### AC-006: Automated Validation (pluginval / VST3 Validator)
- [ ] `pluginval` (or VST3 SDK validator) runs on release artifact in CI/local
- [ ] Validator reports no critical errors (warnings acceptable if documented)
- [ ] If validator fails: root cause identified and documented
- [ ] If validator passes but DAW detection fails: DAW-specific issue documented, follow-up issue created

### AC-007: Follow-up Issue Created If Root Cause Requires Code Changes
- [ ] If bundle structure, factory registration, or CID issues found → new issue created with `bug` label
- [ ] New issue linked from #122 with "blocks" or "relates to" reference
- [ ] Current issue updated with findings and link to follow-up

---

## Definition of Done (Task 122)

- [ ] All AC-001 through AC-007 satisfied
- [ ] Plugin loads in FL Studio (verified on at least one version)
- [ ] Installation steps documented in README/docs
- [ ] Automated validation (pluginval) passes or failures documented
- [ ] Any follow-up issues created and linked
- [ ] PM acceptance review complete

---

## QA Verification Evidence Required

| Criterion | Evidence Format |
|-----------|-----------------|
| AC-001 | Screenshot/file tree of `target/release/Periodic Instruments.vst3/`; `dumpbin /exports` output; `moduleinfo.json` content |
| AC-002 | Screenshot of FL Studio Plugin Manager showing "Periodic Instruments" detected |
| AC-003 | Screenshot of plugin on FL Studio channel; audio output confirmation (screen recording or description) |
| AC-004 | Screenshot of plugin wrapper/info panel in FL Studio showing metadata |
| AC-005 | Diff/link to updated README.md or docs/installation.md |
| AC-006 | `pluginval` output log (CI artifact or local run) |
| AC-007 | GitHub issue number of follow-up (if applicable) |

---

## Related Specifications

- **User Stories:** `specs/task-122-verify-vst3-loads-in-daw/user-stories.md`
- **Test Scenarios:** `specs/task-122-verify-vst3-loads-in-daw/test-scenarios.md`
- **Source Issue:** GitHub #122
- **Reference:** `target/release/Periodic Instruments.vst3/` (current build artifact)
- **Dependencies:** Core plugin builds (done), nice-plug VST3 factory registration (done)
