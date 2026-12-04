# Task 122: Verify Release VST3 Plugin Loads in DAW — Test Scenarios

**Source Issue:** #122 (Verify release VST3 plugin loads in DAW with default settings)  
**Status:** GROOMED — Ready for SWE Implementation

---

## Test Scenarios

### TS-001: Release Build Artifact Validation
**Type:** Automated Verification (Local/CI)  
**Priority:** Critical  
**Related AC:** AC-001

**Steps:**
1. Run `cargo build --release`
2. Verify `target/release/Periodic Instruments.vst3/` exists
3. Verify bundle structure:
   - `Contents/x86_64-win/Periodic Instruments.vst3` (file, ~700KB+)
   - `Contents/Resources/moduleinfo.json` (file)
4. Run `dumpbin /exports "target/release/Periodic Instruments.vst3/Contents/x86_64-win/Periodic Instruments.vst3"` (Windows) or `nm -D` (Linux)
5. Verify exports include: `GetPluginFactory`, `InitDll`, `ExitDll`
6. Read `moduleinfo.json` and verify all required fields (see AC-001)

**Expected:** All files present, exports correct, moduleinfo.json valid

---

### TS-002: VST3 Validator (pluginval) Execution
**Type:** Automated Verification (Local/CI)  
**Priority:** Critical  
**Related AC:** AC-006

**Steps:**
1. Obtain `pluginval` (from VST3 SDK or build from source)
2. Run: `pluginval --vst3 "target/release/Periodic Instruments.vst3" --skip-optional-tests`
3. Capture full output log
4. Check for ERROR/FAIL entries
5. If errors: categorize (bundle structure, factory, CID, entry points, etc.)

**Expected:** Zero critical errors; warnings documented if any

---

### TS-003: Headless Host Load Test (Automated Smoke Test)
**Type:** Automated Integration Test  
**Priority:** High  
**Related AC:** AC-001, AC-003

**Steps:**
1. Use `vst3-host` crate or custom headless host (see `examples/headless_host.rs`)
2. Load plugin from `target/release/Periodic Instruments.vst3/Contents/x86_64-win/Periodic Instruments.vst3`
3. Verify factory creation succeeds
4. Create component controller
5. Verify component metadata (name, vendor, CID, category)
6. Initialize component
7. Send MIDI note-on (note 60, velocity 100)
8. Render 100ms of audio (48kHz, 256 frames/block)
9. Verify output is non-zero, finite (no NaN/Inf)
10. Send note-off, verify voice release

**Expected:** Plugin loads, initializes, processes audio without crashes

---

### TS-004: FL Studio Detection Test (Manual)
**Type:** Manual Verification  
**Priority:** Critical  
**Related AC:** AC-002, AC-004

**Prerequisites:**
- FL Studio installed (document version)
- Administrator access to copy to `C:\Program Files\Common Files\VST3\`

**Steps:**
1. Copy entire `Periodic Instruments.vst3` folder from `target/release/` to `C:\Program Files\Common Files\VST3\`
2. Open FL Studio
3. Open Plugin Manager (F8 or Options → Manage plugins)
4. Click "Find more plugins" or "Refresh" / "Fast scan"
5. Wait for scan to complete
6. Search for "Periodic" in plugin list
7. Verify entry exists with:
   - Name: "Periodic Instruments"
   - Vendor: "AlZrSe"
   - Category: Instrument / Synth
   - Path points to copied location

**Expected:** Plugin detected and listed correctly

---

### TS-005: FL Studio Instantiation Test (Manual)
**Type:** Manual Verification  
**Priority:** Critical  
**Related AC:** AC-003, AC-004

**Steps:**
1. In FL Studio, create new project or open existing
2. Add new channel → Plugin picker → Search "Periodic Instruments"
3. Drag "Periodic Instruments" to channel rack
4. Verify:
   - No error dialog appears
   - Plugin UI opens (if editor feature) or channel shows plugin loaded
   - Plugin wrapper shows correct name/vendor
5. Open Piano Roll, draw MIDI note (C4, velocity 100, 1 bar)
6. Play pattern
7. Verify:
   - Audio output audible (not silent)
   - No crackles, glitches, or crashes
   - Default patch (Hydrogen) sounds musical

**Expected:** Plugin instantiates, UI works, produces sound on MIDI input

---

### TS-006: Metadata Verification in FL Studio (Manual)
**Type:** Manual Verification  
**Priority:** High  
**Related AC:** AC-004

**Steps:**
1. With plugin loaded in FL Studio channel
2. Right-click plugin wrapper title bar → "Plugin info" / "About"
3. Verify displayed metadata:
   - Name: "Periodic Instruments"
   - Vendor: "AlZrSe"
   - Version: "0.1.0"
   - Format: VST3
   - Category: Instrument / Synth

**Expected:** All metadata matches moduleinfo.json and Cargo.toml

---

### TS-007: Documentation Update Verification
**Type:** Manual Review  
**Priority:** Medium  
**Related AC:** AC-005

**Steps:**
1. Check `README.md` for installation instructions
2. Verify content includes:
   - Windows VST3 path: `C:\Program Files\Common Files\VST3\`
   - Copy instructions for `Periodic Instruments.vst3` folder
   - FL Studio rescan steps
   - Verified FL Studio version
   - Note about admin rights for Program Files

**Expected:** Documentation complete and accurate

---

### TS-008: Follow-up Issue Creation (Conditional)
**Type:** Manual Process  
**Priority:** Medium  
**Related AC:** AC-007

**Steps:**
1. If any test scenario reveals root cause requiring code changes (bundle structure, factory registration, CID conflict, missing exports, etc.)
2. Create new GitHub issue with:
   - Title describing root cause
   - Label: `bug`, `mvp`
   - Description with findings from TS-001 through TS-006
   - Link back to #122 ("Relates to #122" or "Blocks #122")
3. Update #122 with comment linking to follow-up issue

**Expected:** Follow-up issue created and linked if needed; otherwise N/A

---

## Test Execution Checklist

| Scenario | Type | Command / Action | Evidence |
|----------|------|------------------|----------|
| TS-001 | Automated | `cargo build --release` + `dumpbin` + file check | File tree screenshot, exports log, moduleinfo.json |
| TS-002 | Automated | `pluginval --vst3 <path> --skip-optional-tests` | pluginval output log |
| TS-003 | Automated | `cargo run --example headless_host --features headless` | Test log (plugin load, audio render) |
| TS-004 | Manual | Copy to VST3 dir, FL Studio rescan | Screenshot of Plugin Manager |
| TS-005 | Manual | Add to channel, play MIDI | Screenshot of channel + audio confirmation |
| TS-006 | Manual | Plugin wrapper → About | Screenshot of plugin info |
| TS-007 | Review | Check README.md | Diff or link to updated doc |
| TS-008 | Process | Create GitHub issue if needed | Issue number + link |

---

## Headless Host Test Implementation Notes

The existing `examples/headless_host.rs` and `tests/headless_host.rs` can be extended to:
1. Load the release VST3 binary directly (not via registry)
2. Exercise full VST3 lifecycle: factory → controller → component → process
3. Verify audio output validity

This provides CI-able verification that the plugin binary is fundamentally sound before DAW testing.

---

## pluginval Acquisition

- **Windows:** Download VST3 SDK from Steinberg, build `pluginval` from `public.sdk/samples/pluginval/`
- **Alternative:** Use `vst3-host` crate's validation capabilities if pluginval unavailable
- **CI:** Add pluginval build/run to CI pipeline for automated gate

---

## Performance Baselines (Informational)

| Metric | Target |
|--------|--------|
| Plugin load time (headless) | < 500ms |
| First audio block latency | < 10ms |
| Binary size (release, stripped) | < 2MB |

---

## Related Documents

- **User Stories:** `specs/task-122-verify-vst3-loads-in-daw/user-stories.md`
- **Acceptance Criteria:** `specs/task-122-verify-vst3-loads-in-daw/acceptance-criteria.md`
- **Source Issue:** GitHub #122
- **Reference Build:** `target/release/Periodic Instruments.vst3/`
- **Headless Host:** `examples/headless_host.rs`, `tests/headless_host.rs`
