# Test Scenarios — Task 133: VSTGUI-based Plugin Editor for VST3 Embedded Windowing

Each scenario is a **specific, executable test case** for QA verification. Scenarios are grouped by acceptance criterion.

---

## TS-133-001: Build System Verification

### TS-133-001.1: Clean Build on Windows (MSVC)
**Precondition:** Windows 10/11, Rust stable (MSVC), VST3 SDK installed at `%VST3_SDK%` or default location, CMake 3.20+, Visual Studio 2022 Build Tools  
**Steps:**
1. `git clone <repo> periodic-instruments`
2. `cd periodic-instruments`
3. `cargo build --release`
**Expected:** Build completes successfully; `target/release/Periodic Instruments.vst3` exists
**Evidence:** Build log last 30 lines; `dir target\release\Periodic Instruments.vst3`

### TS-133-001.2: Clean Build on macOS (Xcode)
**Precondition:** macOS 13+, Rust stable, VST3 SDK at `/usr/local/vst3sdk` or `$VST3_SDK`, CMake 3.20+, Xcode Command Line Tools  
**Steps:**
1. `git clone <repo> periodic-instruments`
2. `cd periodic-instruments`
3. `cargo build --release`
**Expected:** Build completes successfully; universal binary `target/release/Periodic Instruments.vst3` exists
**Evidence:** Build log last 30 lines; `lipo -info target/release/Periodic Instruments.vst3/Contents/MacOS/Periodic Instruments`

### TS-133-001.3: Clean Build on Linux (GCC/Clang)
**Precondition:** Ubuntu 22.04+, Rust stable (GNU), VST3 SDK at `/usr/local/vst3sdk` or `$VST3_SDK`, CMake 3.20+, `build-essential`, `libx11-dev`, `libxext-dev`, `libxrender-dev`, `libxrandr-dev`, `libxt-dev`, `libudev-dev`  
**Steps:**
1. `git clone <repo> periodic-instruments`
2. `cd periodic-instruments`
3. `cargo build --release`
**Expected:** Build completes successfully; `target/release/Periodic Instruments.vst3` exists
**Evidence:** Build log last 30 lines; `ls -la target/release/Periodic Instruments.vst3/`

### TS-133-001.4: VSTGUI Static Linking Verification
**Steps:** Inspect plugin dependencies
- Windows: `dumpbin /DEPENDENCIES target\release\Periodic Instruments.vst3\Contents\x86_64-win\Periodic Instruments.dll`
- macOS: `otool -L target/release/Periodic Instruments.vst3/Contents/MacOS/Periodic Instruments`
- Linux: `ldd target/release/Periodic Instruments.vst3/Contents/x86_64-linux/libPeriodic Instruments.so`
**Expected:** No VSTGUI dynamic library dependencies (vstgui, vstgui_base, etc. not listed)
**Evidence:** Dependency dump output

### TS-133-001.5: Cargo Check and Clippy
**Steps:** 
1. `cargo check --release`
2. `cargo clippy --all-targets --all-features -- -D warnings`
3. `cargo fmt --check`
**Expected:** No errors, no warnings, formatting clean
**Evidence:** Command outputs

---

## TS-133-002: VST3 Bundle Validation

### TS-133-002.1: Windows Bundle Structure
**Steps:**
```
dir target\release\Periodic Instruments.vst3\Contents
dir target\release\Periodic Instruments.vst3\Contents\x86_64-win
dir target\release\Periodic Instruments.vst3\Contents\Resources
```
**Expected:**
- `Contents/x86_64-win/Periodic Instruments.dll` exists
- `Contents/Resources/moduleinfo.json` exists and is valid JSON
**Evidence:** Directory listings; `cat Contents/Resources/moduleinfo.json`

### TS-133-002.2: macOS Bundle Structure
**Steps:**
```
ls -la target/release/Periodic\ Instruments.vst3/Contents/
ls -la target/release/Periodic\ Instruments.vst3/Contents/MacOS/
ls -la target/release/Periodic\ Instruments.vst3/Contents/Resources/
```
**Expected:**
- `Contents/MacOS/Periodic Instruments` exists (universal binary)
- `Contents/Resources/moduleinfo.json` exists and is valid JSON
- `Contents/Info.plist` exists with correct bundle ID
**Evidence:** Directory listings; `cat Contents/Resources/moduleinfo.json`; `plutil -p Contents/Info.plist`

### TS-133-002.3: Linux Bundle Structure
**Steps:**
```
ls -la target/release/Periodic\ Instruments.vst3/Contents/
ls -la target/release/Periodic\ Instruments.vst3/Contents/x86_64-linux/
ls -la target/release/Periodic\ Instruments.vst3/Contents/Resources/
```
**Expected:**
- `Contents/x86_64-linux/libPeriodic Instruments.so` exists
- `Contents/Resources/moduleinfo.json` exists and is valid JSON
**Evidence:** Directory listings; `cat Contents/Resources/moduleinfo.json`

### TS-133-002.4: moduleinfo.json Content
**Steps:** Inspect `moduleinfo.json` on all platforms
**Expected:** Contains:
```json
{
  "factory": "Periodic Instruments",
  "classes": [
    {
      "name": "Periodic Instruments",
      "cid": "<valid FUID not all zeros>",
      "category": "Instrument|Synth",
      "version": "0.1.0",
      "vendor": "AlZrSe",
      "sdkVersion": "3.7.0"
    }
  ]
}
```
**Evidence:** Full JSON output from each platform

---

## TS-133-003: DAW Loading Tests — Windows

### TS-133-003.1: Reaper (Windows)
**Precondition:** Reaper 6+ installed, VST3 path configured  
**Steps:**
1. Copy `Periodic Instruments.vst3` to Reaper VST3 path (`%APPDATA%\REAPER\UserPlugins\` or `C:\Program Files\Common Files\VST3\`)
2. Open Reaper → Options → Preferences → Plug-ins → VST3 → Re-scan
3. Insert → Virtual Instrument → VST3: Periodic Instruments
**Expected:** Plugin appears in list; loads without error; track shows "Periodic Instruments"; editor opens
**Evidence:** Screenshot of plugin browser + instantiated track + open editor

### TS-133-003.2: Bitwig Studio (Windows)
**Precondition:** Bitwig 4+ installed  
**Steps:**
1. Settings → Plug-ins → Add VST3 location → Rescan
2. Create instrument track → Browse → Periodic Instruments
**Expected:** Plugin loads; shows in device panel; editor opens
**Evidence:** Screenshot

### TS-133-003.3: Ableton Live (Windows)
**Precondition:** Live 11+ installed  
**Steps:**
1. Preferences → Plug-ins → Plug-in Sources → VST3 Custom Folder → Rescan
2. Browser → Plug-ins → VST3 → Periodic Instruments → Drag to track
**Expected:** Plugin loads; device view shows "Periodic Instruments"; editor opens
**Evidence:** Screenshot

### TS-133-003.4: FL Studio (Windows)
**Precondition:** FL Studio 20+ installed  
**Steps:**
1. Options → Manage Plugins → Add VST3 path → Refresh
2. Add plugin to channel rack
**Expected:** Plugin loads; wrapper shows "Periodic Instruments"; editor opens
**Evidence:** Screenshot

---

## TS-133-004: DAW Loading Tests — macOS

### TS-133-004.1: Logic Pro (macOS)
**Precondition:** Logic Pro 10.7+ installed  
**Steps:**
1. Copy `.vst3` to `~/Library/Audio/Plug-ins/VST3/` or `/Library/Audio/Plug-ins/VST3/`
2. Open Logic → New Project → Software Instrument → Periodic Instruments
**Expected:** Plugin loads in Logic's plugin validator; appears in instrument list; editor opens
**Evidence:** Screenshot in Logic Pro

### TS-133-004.2: Ableton Live (macOS)
**Precondition:** Live 11+ installed  
**Steps:** Same as Windows TS-133-003.3
**Expected:** Plugin loads; editor opens
**Evidence:** Screenshot

### TS-133-004.3: Reaper (macOS)
**Precondition:** Reaper 6+ on macOS  
**Steps:** Same as Windows TS-133-003.1, using `~/Library/Audio/Plug-ins/VST3/`
**Expected:** Plugin loads; editor opens
**Evidence:** Screenshot

### TS-133-004.4: Bitwig Studio (macOS)
**Precondition:** Bitwig 4+ on macOS  
**Steps:** Same as Windows TS-133-003.2
**Expected:** Plugin loads; editor opens
**Evidence:** Screenshot

---

## TS-133-005: DAW Loading Tests — Linux

### TS-133-005.1: Reaper (Linux)
**Precondition:** Reaper 6+ on Linux, VST3 path configured  
**Steps:** Copy to `~/.vst3/` or `/usr/lib/vst3/` → Rescan → Insert
**Expected:** Plugin loads; editor opens
**Evidence:** Screenshot

### TS-133-005.2: Bitwig Studio (Linux)
**Precondition:** Bitwig 4+ on Linux  
**Steps:** Settings → Plug-ins → Add VST3 location → Rescan
**Expected:** Plugin loads; editor opens
**Evidence:** Screenshot

### TS-133-005.3: Ardour (Linux)
**Precondition:** Ardour 7+ on Linux  
**Steps:** Session → Add Track → Instrument → Periodic Instruments
**Expected:** Plugin loads; editor opens
**Evidence:** Screenshot

---

## TS-133-006: Embedded Windowing Verification

### TS-133-006.1: Editor is Child Window (Windows)
**Steps:** In Reaper/FL Studio, open plugin editor → Use Spy++ or similar to verify editor HWND is child of DAW's plugin window HWND
**Expected:** Editor HWND parent = DAW plugin window HWND
**Evidence:** Spy++ screenshot showing hierarchy

### TS-133-006.2: Editor is Child View (macOS)
**Steps:** In Logic Pro/Ableton, open plugin editor → Use Accessibility Inspector or `lldb` to verify NSView hierarchy
**Expected:** Editor NSView is subview of DAW's plugin view
**Evidence:** Accessibility Inspector screenshot

### TS-133-006.3: Editor Embedded (Linux X11)
**Steps:** In Reaper on X11, open plugin editor → `xwininfo -tree` to verify X11 reparenting
**Expected:** Editor window reparented to DAW's plugin window
**Evidence:** `xwininfo -tree` output

### TS-133-006.4: Resize with DAW Window
**Steps:** In any DAW, resize plugin editor window by dragging DAW's plugin frame corner
**Expected:** Editor content resizes smoothly, no clipping, no detach
**Evidence:** Video of resize operation

### TS-133-006.5: Focus Handling
**Steps:** Click in editor → click in DAW arrange view → click back in editor
**Expected:** Keyboard focus follows clicks; no stuck keys; Tab navigation works after focus return
**Evidence:** Video of focus transitions

### TS-133-006.6: High-DPI Scaling (Windows)
**Steps:** Set Windows display scaling to 125%, 150%, 200% → Open plugin editor
**Expected:** Editor renders crisp at all scales; no blurry text; correct physical size
**Evidence:** Screenshots at each scaling level

### TS-133-006.7: High-DPI Scaling (macOS)
**Steps:** On Retina display, open plugin editor → Verify `@2x` rendering
**Expected:** Editor renders at native Retina resolution; no pixelation
**Evidence:** Screenshot (check pixel density)

---

## TS-133-007: Periodic Table View

### TS-133-007.1: Full Table Rendering
**Steps:** Open plugin editor → Verify PeriodicTable screen visible by default
**Expected:** 18×7 grid + 2 f-block rows visible; all 94 elements present
**Evidence:** Full screenshot of editor

### TS-133-007.2: Cell Content Verification
**Steps:** Inspect cells for H (1), C (6), Fe (26), Au (79), Pu (94)
**Expected:** Each cell shows: symbol (1-2 chars), atomic number (small), group color background
**Evidence:** Close-up screenshots of 5 representative cells

### TS-133-007.3: Group Family Colors
**Steps:** Compare group colors to `docs/elements.md` specification
- Group 1 (alkali): red family
- Group 2 (alkaline earth): orange family
- Groups 3-12 (transition): blue family
- Group 13 (boron): purple family
- Group 14 (carbon): green family
- Group 15 (pnictogens): yellow family
- Group 16 (chalcogens): pink family
- Group 17 (halogens): pink/red family
- Group 18 (noble gases): cyan family
- Lanthanides/Actinides: distinct f-block colors
**Expected:** Colors match specification
**Evidence:** Side-by-side comparison screenshots

### TS-133-007.4: Hydrogen Dual-Mode Indicator
**Steps:** Locate Hydrogen (top-left) → Verify dual-mode indicator visible
**Expected:** Small icon/badge indicating alkali/halogen toggle
**Evidence:** Close-up screenshot of H cell

### TS-133-007.5: f-Block Rendering
**Steps:** Scroll to bottom of table → Verify La–Lu and Ac–Pu rows
**Expected:** Two separate rows below main table; 15 elements each; scrollable if needed
**Evidence:** Screenshot of f-block area

### TS-133-007.6: Selection Highlight
**Steps:** Click element → Verify highlight state distinct from hover
**Expected:** Selected: bold border + background tint; Hover: subtle highlight only
**Evidence:** Screenshots: unselected, hover, selected states

---

## TS-133-008: Element Selection → Parameter Sync

### TS-133-008.1: Click Selection Updates Parameter
**Steps:** In DAW, open parameter automation lane for Parameter 0 (Element Selector) → Click elements in UI: H (1), He (2), Li (3), ..., Pu (94)
**Expected:** Parameter value = (atomic number - 1) / 93.0 for each click
**Evidence:** Screenshots of automation lane at 3+ elements

### TS-133-008.2: Host Automation Updates UI
**Steps:** In DAW, draw automation curve on Parameter 0 from 0.0 to 1.0 over 4 bars → Play transport
**Expected:** UI selection follows automation in real-time; periodic table scrolls if needed
**Evidence:** Video of automation playback with UI

### TS-133-008.3: Arrow Key Navigation Updates Parameter
**Steps:** Focus periodic table → Press arrow keys to navigate → Watch Parameter 0 in DAW
**Expected:** Parameter updates on each key press
**Evidence:** Video of keyboard navigation with parameter display

### TS-133-008.4: Visual Feedback Animation
**Steps:** Click element → Observe highlight animation
**Expected:** Brief (100-200ms) highlight pulse on newly selected element
**Evidence:** Video showing animation

### TS-133-008.5: Parameter Remains Automatable
**Steps:** Record automation by drawing on Parameter 0 lane → Play back
**Expected:** Automation records and plays back correctly
**Evidence:** Automation lane screenshot with recorded curve

---

## TS-133-009: Macro Knobs + Master Gain

### TS-133-009.1: Parameter Ranges and Defaults
**Steps:** Open DAW parameter list → Verify all 6 parameters:
| Param | Name | Min | Max | Default | Unit |
|-------|------|-----|-----|---------|------|
| 0 | Element Selector | 0 | 93 | 0 | (index) |
| 1 | Master Gain | 0.0 | 1.0 | 0.5 | dB |
| 2 | Mass | 0.0 | 1.0 | 0.5 |  |
| 3 | Reactivity | 0.0 | 1.0 | 0.5 |  |
| 4 | State | 0.0 | 1.0 | 0.5 |  |
| 5 | Radiance | 0.0 | 1.0 | 0.5 |  |
**Expected:** All match table
**Evidence:** Screenshot of parameter list

### TS-133-009.2: Knob Interactions
**Steps:** For each knob (Master Gain, Mass, Reactivity, State, Radiance):
1. Vertical drag up/down → value changes
2. Horizontal drag left/right → value changes
3. Shift + drag → fine adjustment (smaller steps)
4. Ctrl/Cmd + click → reset to default (0.5)
5. Double-click → enter numeric value
**Expected:** All interactions work as described
**Evidence:** Video demonstrating each interaction on one knob

### TS-133-009.3: Master Gain dB Display
**Steps:** Move Master Gain knob → Observe value display
**Expected:** Shows dB value: -∞ at 0.0, -6dB at 0.25, 0dB at 0.5, +6dB at 1.0 (logarithmic)
**Evidence:** Screenshots at 4 positions

### TS-133-009.4: Host Automation → UI Sync
**Steps:** Draw automation on all 5 macro parameters → Play transport
**Expected:** All 5 knobs animate smoothly following automation; no jumping
**Evidence:** Video of automation playback

### TS-133-009.5: UI Interaction → Host Parameter
**Steps:** Arm automation write on track → Play → Move each knob → Stop → Switch to read → Play
**Expected:** Automation recorded for all 5 parameters; plays back correctly
**Evidence:** Automation lanes showing recorded curves

### TS-133-009.6: Parameter Smoothing (Visual Only)
**Steps:** Rapidly move knob from 0 to 1 → Observe knob animation vs parameter value sent
**Expected:** Knob animates smoothly (interpolated); host parameter receives instantaneous target value
**Evidence:** Video + parameter monitor showing instant value change

---

## TS-133-010: Keyboard Navigation

### TS-133-010.1: Arrow Key Navigation
**Steps:** Focus periodic table → Press all arrow keys systematically
**Expected:** 
- ← →: move left/right within period (wrap at edges)
- ↑ ↓: move up/down within group (wrap at top/bottom)
- Navigation visible in UI and Parameter 0 updates
**Evidence:** Video of full table navigation

### TS-133-010.2: Enter/Space Selection
**Steps:** Navigate to element → Press Enter → Press Space
**Expected:** Both confirm selection (same as click); Parameter 0 updates
**Evidence:** Video

### TS-133-010.3: Escape Navigation
**Steps:** Navigate to ElementDetail screen (Enter on element) → Press Escape
**Expected:** Returns to PeriodicTable screen; focus on previously selected element
**Evidence:** Video

### TS-133-010.4: Tab Focus Cycling
**Steps:** Press Tab repeatedly from PeriodicTable screen
**Expected:** Focus order: PeriodicTable → Master Gain → Mass → Reactivity → State → Radiance → Nav Bar (4 buttons) → PeriodicTable
**Evidence:** Video of focus cycling

### TS-133-010.5: Home/End/Page Keys
**Steps:** In period 4 (K–Kr), press Home → End → Page Up → Page Down
**Expected:** Home = K (Z=19), End = Kr (Z=36), Page Up = period 3, Page Down = period 5
**Evidence:** Video

### TS-133-010.6: Period Shortcuts (Ctrl/Cmd+1–7)
**Steps:** Press Ctrl+1 through Ctrl+7 (Cmd on macOS)
**Expected:** Jumps to period 1–7 respectively; first element of period focused
**Evidence:** Video

### TS-133-010.7: Focus Indicator Contrast
**Steps:** Tab to each focusable element → Measure focus ring contrast against background
**Expected:** Contrast ratio ≥ 4.5:1 (WCAG AA)
**Evidence:** Color picker measurements for 3+ focus states

---

## TS-133-011: Screen Routing

### TS-133-011.1: PeriodicTable Screen (Default)
**Steps:** Open editor fresh
**Expected:** Full periodic table + 5 macro knobs + Master Gain + nav bar visible
**Evidence:** Screenshot

### TS-133-011.2: ElementDetail Screen
**Steps:** Click/Enter on H, Fe, Au → Verify ElementDetail screen
**Expected:** Shows:
- Element name, symbol, atomic number, group
- Sound description from `docs/elements.md`
- Signature FX from `docs/elements.md`
- Human feel / production use from `docs/elements.md`
- Orchestral color from `docs/elements.md`
- DSP Parameter Mapping relevant to element
- Enlarged macro knobs (5) for that element
- "Back" button (top-left)
**Evidence:** Screenshots for 3 elements

### TS-133-011.3: PresetBrowser Screen
**Steps:** Click PresetBrowser nav button
**Expected:** Shows placeholder UI: factory presets list (empty), user preset save/load buttons, category filter dropdown
**Evidence:** Screenshot

### TS-133-011.4: Settings Screen
**Steps:** Click Settings nav button
**Expected:** Shows: MIDI learn status, MPE toggle, UI scaling slider (100–200%), theme selector (Light/Dark/Auto), audio settings (sample rate display, buffer size display)
**Evidence:** Screenshot

### TS-133-011.5: Nav Bar Switching
**Steps:** Click each of 4 nav buttons in sequence
**Expected:** Screens switch immediately; correct screen shown
**Evidence:** Video

### TS-133-011.6: Keyboard Shortcuts (Ctrl+1–4)
**Steps:** Press Ctrl+1 (PeriodicTable), Ctrl+2 (ElementDetail), Ctrl+3 (PresetBrowser), Ctrl+4 (Settings)
**Expected:** Screens switch; focus moves appropriately
**Evidence:** Video

### TS-133-011.7: State Preservation
**Steps:** 
1. On PeriodicTable: scroll to bottom, select Pu, set Mass=0.8
2. Switch to ElementDetail → back to PeriodicTable
3. Switch to Settings → back to PeriodicTable
**Expected:** Scroll position at bottom, Pu selected, Mass knob at 0.8
**Evidence:** Video

### TS-133-011.8: Transition Animation
**Steps:** Switch between all screens rapidly
**Expected:** Smooth cross-fade or slide < 100ms; no flicker
**Evidence:** Video at 60fps

---

## TS-133-012: Parameter Automation & MIDI Learn

### TS-133-012.1: Automation Lane Visibility
**Steps:** Open automation lane for all 6 parameters in DAW
**Expected:** All 6 lanes visible and editable
**Evidence:** Screenshot of automation panel

### TS-133-012.2: Automation Recording (All Params)
**Steps:** Arm write → Play → Move each knob + select elements → Stop → Arm read → Play
**Expected:** All 6 parameters show recorded automation; playback matches
**Evidence:** Video + automation lane screenshots

### TS-133-012.3: MIDI Learn Workflow
**Steps:** For each parameter: Right-click in DAW → "Learn MIDI CC" → Move hardware knob/slider → Verify mapping
**Expected:** All 6 parameters learn successfully; hardware controls UI
**Evidence:** Video of MIDI learn on 3+ parameters

### TS-133-012.4: MIDI CC Persistence
**Steps:** Learn MIDI CC for Master Gain → Save DAW project → Close DAW → Reopen DAW → Load project
**Expected:** MIDI mapping retained; hardware still controls parameter
**Evidence:** Screenshots before/after reload

### TS-133-012.5: Element Selector MIDI Learn
**Steps:** Learn MIDI CC for Element Selector → Send CC values 0–127
**Expected:** Element selection changes; UI updates; Parameter 0 receives CC/127*93
**Evidence:** Video

---

## TS-133-013: Cross-Platform Parity

### TS-133-013.1: Feature Parity Matrix
**Steps:** Run TS-133-003 through TS-133-012 on Windows, macOS, Linux
**Expected:** All tests pass on all platforms
**Evidence:** Results matrix

| Test Category | Windows | macOS | Linux |
|---------------|---------|-------|-------|
| Build | ✓/✗ | ✓/✗ | ✓/✗ |
| Bundle Valid | ✓/✗ | ✓/✗ | ✓/✗ |
| Load in Reaper | ✓/✗ | ✓/✗ | ✓/✗ |
| Load in Bitwig | ✓/✗ | ✓/✗ | ✓/✗ |
| Load in 3rd DAW | ✓/✗ | ✓/✗ | ✓/✗ |
| Embedded Windowing | ✓/✗ | ✓/✗ | ✓/✗ |
| High-DPI | ✓/✗ | ✓/✗ | ✓/✗ |
| Periodic Table | ✓/✗ | ✓/✗ | ✓/✗ |
| Param Sync | ✓/✗ | ✓/✗ | ✓/✗ |
| Knobs/Gain | ✓/✗ | ✓/✗ | ✓/✗ |
| Keyboard Nav | ✓/✗ | ✓/✗ | ✓/✗ |
| Screen Routing | ✓/✗ | ✓/✗ | ✓/✗ |
| Automation | ✓/✗ | ✓/✗ | ✓/✗ |
| MIDI Learn | ✓/✗ | ✓/✗ | ✓/✗ |
| CI Build | ✓/✗ | ✓/✗ | ✓/✗ |

---

## TS-133-014: Performance & Stress Tests

### TS-133-014.1: Editor Open Time
**Steps:** Measure time from DAW "Show Editor" click to first frame rendered
**Expected:** < 500ms
**Evidence:** Timestamp log or high-speed video

### TS-133-014.2: Memory Usage
**Steps:** Open editor → Measure RAM after 30s idle
**Expected:** < 50 MB additional (excluding VSTGUI internals)
**Evidence:** Task Manager / Activity Monitor / `htop` screenshot

### TS-133-014.3: Frame Rate During Interaction
**Steps:** Rapidly drag knobs, navigate table, switch screens for 30s
**Expected:** No visible stutter; frame time < 16.67ms (60 FPS) idle, < 33ms (30 FPS) during interaction
**Evidence:** Frame timing graph or video

### TS-133-014.4: Extended Runtime
**Steps:** Keep plugin open in DAW for 30 minutes with periodic interaction
**Expected:** No memory leak; no performance degradation; no crashes
**Evidence:** Memory graph over time

### TS-133-014.5: Rapid Open/Close Cycles
**Steps:** Open editor → Close editor → Repeat 50×
**Expected:** No crashes; no handle leaks; consistent open time
**Evidence:** Handle count graph; open time measurements

---

## TS-133-015: Negative Tests

### TS-133-015.1: Invalid VST3 Path
**Steps:** Copy `.vst3` to non-standard location, don't add to host scan path
**Expected:** Host does not show plugin
**Evidence:** Plugin not in browser

### TS-133-015.2: Corrupted Bundle
**Steps:** Delete `moduleinfo.json` → Rescan in DAW
**Expected:** Host ignores/rejects plugin gracefully (no crash)
**Evidence:** Host log shows warning, not crash

### TS-133-015.3: Missing VSTGUI Resources
**Steps:** Delete VSTGUI resource files (if any external) → Open editor
**Expected:** Editor shows fallback UI or error message; no crash
**Evidence:** Screenshot of fallback/error

### TS-133-015.4: Host Sends Invalid Parameter Values
**Steps:** Use host automation to send Parameter 0 = 1.5 (out of range)
**Expected:** Parameter clamped to valid range; UI handles gracefully
**Evidence:** Parameter monitor shows clamped value

---

## Test Execution Checklist

| Scenario | Windows | macOS | Linux | Evidence Collected |
|----------|---------|-------|-------|-------------------|
| TS-133-001.1 | ☐ | N/A | N/A | Build log |
| TS-133-001.2 | N/A | ☐ | N/A | Build log + lipo |
| TS-133-001.3 | N/A | N/A | ☐ | Build log |
| TS-133-001.4 | ☐ | ☐ | ☐ | Dependency dump |
| TS-133-001.5 | ☐ | ☐ | ☐ | Clippy/fmt output |
| TS-133-002.1 | ☐ | N/A | N/A | Dir listing + JSON |
| TS-133-002.2 | N/A | ☐ | N/A | Dir listing + JSON + plist |
| TS-133-002.3 | N/A | N/A | ☐ | Dir listing + JSON |
| TS-133-002.4 | ☐ | ☐ | ☐ | JSON content |
| TS-133-003.1 | ☐ | N/A | N/A | Screenshots (3) |
| TS-133-003.2 | ☐ | N/A | N/A | Screenshot |
| TS-133-003.3 | ☐ | N/A | N/A | Screenshot |
| TS-133-003.4 | ☐ | N/A | N/A | Screenshot |
| TS-133-004.1 | N/A | ☐ | N/A | Screenshot |
| TS-133-004.2 | N/A | ☐ | N/A | Screenshot |
| TS-133-004.3 | N/A | ☐ | N/A | Screenshot |
| TS-133-004.4 | N/A | ☐ | N/A | Screenshot |
| TS-133-005.1 | N/A | N/A | ☐ | Screenshot |
| TS-133-005.2 | N/A | N/A | ☐ | Screenshot |
| TS-133-005.3 | N/A | N/A | ☐ | Screenshot |
| TS-133-006.1 | ☐ | N/A | N/A | Spy++ hierarchy |
| TS-133-006.2 | N/A | ☐ | N/A | Accessibility Inspector |
| TS-133-006.3 | N/A | N/A | ☐ | xwininfo output |
| TS-133-006.4 | ☐ | ☐ | ☐ | Resize video |
| TS-133-006.5 | ☐ | ☐ | ☐ | Focus video |
| TS-133-006.6 | ☐ | N/A | N/A | 3 DPI screenshots |
| TS-133-006.7 | N/A | ☐ | N/A | Retina screenshot |
| TS-133-007.1 | ☐ | ☐ | ☐ | Full screenshot |
| TS-133-007.2 | ☐ | ☐ | ☐ | 5 cell close-ups |
| TS-133-007.3 | ☐ | ☐ | ☐ | Color comparison |
| TS-133-007.4 | ☐ | ☐ | ☐ | H cell close-up |
| TS-133-007.5 | ☐ | ☐ | ☐ | f-block screenshot |
| TS-133-007.6 | ☐ | ☐ | ☐ | 3 state screenshots |
| TS-133-008.1 | ☐ | ☐ | ☐ | 3 param screenshots |
| TS-133-008.2 | ☐ | ☐ | ☐ | Automation video |
| TS-133-008.3 | ☐ | ☐ | ☐ | Keyboard nav video |
| TS-133-008.4 | ☐ | ☐ | ☐ | Animation video |
| TS-133-008.5 | ☐ | ☐ | ☐ | Automation lane |
| TS-133-009.1 | ☐ | ☐ | ☐ | Param list screenshot |
| TS-133-009.2 | ☐ | ☐ | ☐ | Knob interaction video |
| TS-133-009.3 | ☐ | ☐ | ☐ | 4 gain screenshots |
| TS-133-009.4 | ☐ | ☐ | ☐ | Automation sync video |
| TS-133-009.5 | ☐ | ☐ | ☐ | Recorded automation lanes |
| TS-133-009.6 | ☐ | ☐ | ☐ | Smoothing video |
| TS-133-010.1 | ☐ | ☐ | ☐ | Arrow nav video |
| TS-133-010.2 | ☐ | ☐ | ☐ | Enter/Space video |
| TS-133-010.3 | ☐ | ☐ | ☐ | Escape video |
| TS-133-010.4 | ☐ | ☐ | ☐ | Tab cycle video |
| TS-133-010.5 | ☐ | ☐ | ☐ | Home/End/Pg video |
| TS-133-010.6 | ☐ | ☐ | ☐ | Shortcut video |
| TS-133-010.7 | ☐ | ☐ | ☐ | Contrast measurements |
| TS-133-011.1 | ☐ | ☐ | ☐ | Screenshot |
| TS-133-011.2 | ☐ | ☐ | ☐ | 3 element screenshots |
| TS-133-011.3 | ☐ | ☐ | ☐ | Screenshot |
| TS-133-011.4 | ☐ | ☐ | ☐ | Screenshot |
| TS-133-011.5 | ☐ | ☐ | ☐ | Nav switching video |
| TS-133-011.6 | ☐ | ☐ | ☐ | Shortcut video |
| TS-133-011.7 | ☐ | ☐ | ☐ | State preservation video |
| TS-133-011.8 | ☐ | ☐ | ☐ | Transition video |
| TS-133-012.1 | ☐ | ☐ | ☐ | Automation panel screenshot |
| TS-133-012.2 | ☐ | ☐ | ☐ | Record/playback video |
| TS-133-012.3 | ☐ | ☐ | ☐ | MIDI learn video |
| TS-133-012.4 | ☐ | ☐ | ☐ | Before/after screenshots |
| TS-133-012.5 | ☐ | ☐ | ☐ | Element selector MIDI video |
| TS-133-013.1 | ☐ | ☐ | ☐ | Results matrix |
| TS-133-014.1 | ☐ | ☐ | ☐ | Timing measurement |
| TS-133-014.2 | ☐ | ☐ | ☐ | Memory screenshot |
| TS-133-014.3 | ☐ | ☐ | ☐ | Frame timing |
| TS-133-014.4 | ☐ | ☐ | ☐ | 30min memory graph |
| TS-133-014.5 | ☐ | ☐ | ☐ | Handle count graph |
| TS-133-015.1 | ☐ | ☐ | ☐ | Browser check |
| TS-133-015.2 | ☐ | ☐ | ☐ | Host log |
| TS-133-015.3 | ☐ | ☐ | ☐ | Fallback screenshot |
| TS-133-015.4 | ☐ | ☐ | ☐ | Param monitor |

---

## Pass/Fail Criteria

**Task passes QA** if:
- All ☐ checkboxes marked ✓ (pass) on at least 2 platforms (Windows + one other)
- No critical failures (crashes, build failures, plugin not loading, editor not embedding)
- At least 2 DAWs tested successfully per platform
- CI builds pass on all 3 platforms
- All parameter sync tests pass (bidirectional)
- Keyboard navigation fully functional
- Screen routing works with state preservation

**Task fails QA** if:
- Any critical failure (crash, build fail, plugin won't load, editor detaches)
- Plugin doesn't load in any DAW on a platform
- Build fails on any platform in CI
- Parameters missing, incorrect ranges, or no bidirectional sync
- Embedded windowing broken (editor floats, doesn't resize, focus broken)
- Keyboard navigation incomplete
- Screen routing broken or loses state

---

## Notes for QA Engineer

- Use **fresh DAW projects** for each test to avoid cached state
- Test with **actual MIDI hardware** (or virtual MIDI like loopMIDI) not just piano roll
- Record **screen capture** for all interaction tests (TS-133-006, 008, 009, 010, 011, 012) as evidence
- Run **memory profiler** for TS-133-014 (heaptrack on Linux, Instruments on macOS, Task Manager/VMMap on Windows)
- Document **exact DAW versions** and **OS versions** tested
- Report **any warnings** in host console even if not failures
- Test **both Intel and Apple Silicon** on macOS (Rosetta 2 vs native)
- Test **X11 and Wayland** sessions on Linux if possible
- Verify **VST3 SDK version** used in build matches DAW expectations (3.7+)