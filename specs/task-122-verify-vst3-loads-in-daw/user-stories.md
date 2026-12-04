# Task 122: Verify Release VST3 Plugin Loads in DAW — User Stories

**Source Issue:** #122 (Verify release VST3 plugin loads in DAW with default settings)  
**Status:** GROOMED — Ready for SWE Implementation  
**Dependencies:** Core plugin builds and produces VST3 artifact (DONE ✅)

---

## User Stories

### US-001: Release Build Produces Valid VST3 Bundle
**As a** plugin developer  
**I want** `cargo build --release` to produce a correctly structured VST3 bundle  
**So that** the plugin can be discovered and loaded by DAWs without manual intervention

**Details:**
- Bundle structure: `Periodic Instruments.vst3/Contents/x86_64-win/Periodic Instruments.vst3` (Windows)
- `moduleinfo.json` present in `Contents/Resources/` with correct factory/class metadata
- Binary exports VST3 entry points: `GetPluginFactory`, `InitDll`, `ExitDll`
- Bundle naming follows VST3 specification (no spaces in binary name recommended but "Periodic Instruments" is acceptable)

### US-002: FL Studio Detects Plugin After Standard Rescan
**As a** music producer using FL Studio  
**I want** the plugin to appear in FL Studio's Plugin Manager after a normal rescan of `C:\Program Files\Common Files\VST3`  
**So that** I can use it in my projects without manual configuration

**Details:**
- Plugin installed to standard VST3 location: `C:\Program Files\Common Files\VST3\Periodic Instruments.vst3`
- FL Studio Plugin Manager → "Find more plugins" / "Refresh" detects it
- Plugin categorized as Instrument/Synth
- Vendor shown as "AlZrSe", name as "Periodic Instruments"

### US-003: Plugin Instantiates and Loads Without Errors
**As a** music producer  
**I want** to add "Periodic Instruments" to a channel and have it instantiate without crashes or missing dependency errors  
**So that** I can start making sound immediately

**Details:**
- No "missing DLL" or "failed to load" errors
- Plugin UI opens (if GUI enabled) or headless mode works
- Default patch produces audible output
- No audio engine crashes on note-on

### US-004: Plugin Metadata Correct in DAW
**As a** plugin developer  
**I want** the plugin to report correct metadata to the host  
**So that** users see accurate information and the plugin is categorized properly

**Details:**
- Name: "Periodic Instruments"
- Vendor: "AlZrSe"
- Category: Instrument | Synth
- Version: matches `Cargo.toml` version (0.1.0)
- Unique CID: `706572696F646963496E737472756D656E74` (from moduleinfo.json)

### US-005: Installation Steps Documented
**As a** user  
**I want** clear installation instructions in the README or docs  
**So that** I know exactly where to copy the plugin and how to rescan

**Details:**
- Document standard VST3 install path for Windows
- Document FL Studio rescan steps
- Note any known issues or workarounds
- Document verified FL Studio version

### US-006: Root Cause Identified If Detection Fails
**As a** developer  
**I want** automated validation (pluginval/VST3 validator) to catch bundle issues  
**So that** failures are diagnosed without manual DAW testing

**Details:**
- Run `pluginval` or VST3 validator on release artifact in CI
- If validator passes but DAW fails → document DAW-specific issue
- If validator fails → fix bundle structure/factory registration
- Create follow-up issue linked from this task if root cause requires code changes

---

## Non-Functional Requirements

- **Automation:** Validation should be scriptable for CI (pluginval or headless host test)
- **Reproducibility:** Same release artifact must load consistently across rescans
- **Documentation:** Install/verify steps must be reproducible by any user
- **Scope:** At minimum, verify on FL Studio (primary target DAW); other DAWs optional stretch
