# Task 010: Periodic Table View — Element Selection UI — Test Scenarios

**Source Issue:** #12 (MVP-12: iced UI with periodic-table view and macros)  
**Status:** GROOMED — Ready for QA Verification  
**Dependencies:** Task 008, Task 009, Task 003 (all DONE ✅)

---

## Test Scenario Overview

| ID | Scenario | Type | Priority | Related AC |
|----|----------|------|----------|------------|
| TS-001 | Periodic Table Layout Validation | Unit | P0 | AC-001 |
| TS-002 | Element Cell Rendering | Unit | P0 | AC-002 |
| TS-003 | Element Selection via Click | Unit/Integration | P0 | AC-003 |
| TS-004 | Selected Element Visual Feedback | Unit/Integration | P0 | AC-004 |
| TS-005 | Category Legend Rendering | Unit | P0 | AC-005 |
| TS-006 | Hydrogen Dual-Mode Toggle | Unit/Integration | P1 | AC-006 |
| TS-007 | f-Block Rendering and Scrolling | Unit/Integration | P0 | AC-007 |
| TS-008 | Responsive Layout | Integration | P0 | AC-008 |
| TS-009 | Keyboard Navigation | Unit/Integration | P1 | AC-009 |
| TS-010 | Parameter Automation Sync | Integration | P0 | AC-010 |
| TS-011 | Tooltips on Hover | Unit/Integration | P1 | AC-011 |
| TS-012 | Color-Blind Safe Palette | Manual | P1 | AC-012 |
| TS-013 | 60 FPS Rendering Performance | Benchmark | P0 | AC-013 |
| TS-014 | Full Integration | Integration | P0 | AC-014 |
| TS-015 | Code Quality | Static | P0 | AC-015 |
| TS-016 | Test Coverage Verification | Meta | P0 | AC-016 |

---

## TS-001: Periodic Table Layout Validation

**Objective:** Verify all 94 elements rendered in correct IUPAC positions

**Preconditions:**
- `ElementRegistry` populated with 94 elements (Task 008)
- PeriodicTableView instantiated

**Test Steps:**
1. Call `PeriodicTableView::calculate_layout()` or equivalent
2. For each element Z=1..94, verify:
   - Main table position (group, period) matches IUPAC
   - f-block elements (Z=58–71, 89–94) placed in f-block rows
   - No duplicate positions
   - No missing elements

**Expected Results:**
- Hydrogen (Z=1): Group 1, Period 1
- Helium (Z=2): Group 18, Period 1
- Scandium (Z=21): Group 3, Period 4
- Zinc (Z=30): Group 12, Period 4
- Lanthanum (Z=57): Group 3, Period 6 (d-block)
- Cerium (Z=58): f-block row 1, column 1
- Lutetium (Z=71): f-block row 1, column 14
- Actinium (Z=89): f-block row 2, column 1
- Plutonium (Z=94): f-block row 2, column 6

**Verification:**
- Unit test: `test_periodic_table_layout` asserts all 94 positions
- Output: PASS/FAIL with position diff on failure

**Automation:** `cargo test test_periodic_table_layout`

---

## TS-002: Element Cell Rendering

**Objective:** Verify each cell displays correct content and styling

**Preconditions:**
- PeriodicTableView rendered at 1200×800

**Test Steps:**
1. Render periodic table view
2. For each visible element cell:
   - Verify atomic symbol text present (1–2 chars)
   - Verify atomic number text present (small)
   - Verify category color applied (background/border)
   - Verify cell dimensions ≥44×44px at 800×600

**Expected Results:**
- All 94 cells have correct symbol (H, He, Li, ..., Pu)
- All 94 cells show atomic number (1–94)
- Category colors match `ElementCategory` enum values
- No text clipping/overflow at any supported size

**Verification:**
- Unit test: `test_element_cell_rendering` checks widget tree
- Screenshot comparison at 800×600 and 1200×800 (golden files)

**Automation:** `cargo test test_element_cell_rendering`

---

## TS-003: Element Selection via Click

**Objective:** Verify click/tap selects element and updates parameter

**Preconditions:**
- PeriodicTableView rendered
- Element selector parameter available (Task 003)
- Mock parameter receiver for verification

**Test Steps:**
1. Click element cell Z=26 (Iron)
2. Verify `EditorMessage::ElementSelected(26)` sent
3. Verify `EditorState.current_element == 26`
4. Verify element selector parameter value = 26
5. Click same cell again (Iron)
6. Verify parameter NOT re-triggered (idempotent)
7. Rapid clicks: 10 clicks on different elements in 100ms
8. Verify last click wins, no crashes

**Expected Results:**
- Single click → parameter updated
- Double click → no duplicate parameter change
- Rapid clicks → last click value persisted, UI responsive
- Selection latency < 16ms per click

**Verification:**
- Unit test: `test_element_selection_click` with mock parameter
- Integration test: `test_element_selection_integration` with real parameter

**Automation:** `cargo test test_element_selection`

---

## TS-004: Selected Element Visual Feedback

**Objective:** Verify selected element highlighted and header updated

**Preconditions:**
- PeriodicTableView rendered
- No element initially selected (or Z=1 default)

**Test Steps:**
1. Click Z=79 (Gold)
2. Verify Gold cell has: 3px accent border, glow, or inverted scheme
3. Verify header shows "Gold (Au) — 79"
4. Click Z=6 (Carbon)
4. Verify Gold highlight removed, Carbon highlighted
5. Verify header shows "Carbon (C) — 6"
6. Verify highlight persists across re-renders

**Expected Results:**
- Selected cell visually distinct from unselected
- Header text matches selected element exactly
- Only one element highlighted at a time
- No visual artifacts on selection change

**Verification:**
- Integration test: `test_selection_visual_feedback`
- Screenshot: selected cell + header at each step

**Automation:** `cargo test test_selection_visual_feedback`

---

## TS-005: Category Legend Rendering

**Objective:** Verify legend displays all 10 categories with correct colors

**Preconditions:**
- PeriodicTableView rendered

**Test Steps:**
1. Locate legend widget
2. Verify 10 entries present
3. For each entry: verify color swatch + category name
4. Verify colors match element cell colors exactly
5. Verify legend positioned below/beside table responsively

**Expected Results:**
- Categories in order: AlkaliMetal, AlkalineEarthMetal, TransitionMetal, PostTransitionMetal, Metalloid, Nonmetal, Halogen, NobleGas, Lanthanide, Actinide
- Each has 24×24px color swatch + readable name
- Colors identical to cell colors (same source)
- Layout responsive

**Verification:**
- Unit test: `test_legend_colors_match_cells` compares color values
- Screenshot: legend at 800×600 and 1200×800

**Automation:** `cargo test test_legend_colors_match_cells`

---

## TS-006: Hydrogen Dual-Mode Toggle

**Objective:** Verify H cell toggles between alkali/halogen modes

**Preconditions:**
- PeriodicTableView rendered
- Hydrogen (Z=1) visible

**Test Steps:**
1. Locate H cell, verify dual-mode indicator visible
2. Click toggle button / right-click context menu
3. Verify mode changes: alkali → halogen → alkali
4. Verify `ElementSpec.dual_mode` flag toggled
5. Verify parameter updated with mode info
6. Verify visual feedback in H cell and header

**Expected Results:**
- Toggle interaction works (button or context menu)
- Mode state persisted and reflected in parameter
- Engine/patch adapts: alkali = bright pluck, halogen = sharp stab
- Header shows mode indicator

**Verification:**
- Unit test: `test_hydrogen_dual_mode_toggle`
- Integration test: verify parameter value includes mode

**Automation:** `cargo test test_hydrogen_dual_mode_toggle`

---

## TS-007: f-Block Rendering and Scrolling

**Objective:** Verify lanthanides/actinides render correctly and scroll when constrained

**Preconditions:**
- PeriodicTableView rendered at 1200×800 (wide) and 800×600 (narrow)

**Test Steps:**
1. At 1200×800: verify f-block visible below main table, no scroll
2. Verify 2 rows × 14 columns: Ce–Lu (row 1), Ac–Pu (row 2)
3. Verify labels "Lanthanides", "Actinides"
4. At 800×600: verify f-block horizontally scrollable
5. Scroll left/right, verify smooth scrolling
6. Verify f-block elements selectable in both layouts

**Expected Results:**
- Wide layout: all f-block visible, no horizontal scroll on main table
- Narrow layout: f-block scrollable, scroll indicators visible
- All 28 f-block elements accessible and selectable
- Category colors: Lanthanide (pink), Actinide (dark red)

**Verification:**
- Unit test: `test_fblock_rendering_and_scroll`
- Screenshot at both widths

**Automation:** `cargo test test_fblock_rendering_and_scroll`

---

## TS-008: Responsive Layout

**Objective:** Verify layout works at all supported sizes

**Preconditions:**
- PeriodicTableView can be resized programmatically

**Test Steps:**
For each size: 800×600, 1024×768, 1200×800, 1440×900, 1920×1080:
1. Resize view to target size
2. Verify all 94 elements visible (f-block scrollable if needed)
3. Verify no overlap, clipping, truncated text
4. Verify cell dimensions ≥44×44px at 800×600
5. Verify header, legend, table, f-block all positioned correctly
6. Verify smooth transitions between sizes (no layout jumps)

**Expected Results:**
- All sizes render correctly
- Minimum size: functional with f-block scroll
- Default size: comfortable, no scroll needed
- Large sizes: expanded spacing, no wasted space

**Verification:**
- Integration test: `test_responsive_layout` parameterized over sizes
- Screenshot at each size for visual regression

**Automation:** `cargo test test_responsive_layout`

---

## TS-009: Keyboard Navigation

**Objective:** Verify full keyboard navigation of periodic table

**Preconditions:**
- PeriodicTableView focused
- Initial selection on Z=1 (Hydrogen)

**Test Steps:**
1. Arrow Right → verify selection moves to Z=2 (Helium)
2. Arrow Left → verify wraps to Z=18 (Argon) in same period
3. Arrow Down → verify moves to Z=3 (Lithium) in next period
4. Arrow Up → verify wraps to Z=86 (Radon) in previous period
5. Ctrl+Down → verify jumps by period (same group)
6. Shift+Right → verify jumps by group (same period)
7. Enter → verify confirms selection (sends ElementSelected)
8. Escape → verify dismisses tooltip, returns focus
9. Tab → verify moves focus to f-block context
10. Navigate f-block with arrows (separate context)

**Expected Results:**
- All key combos work as specified
- Wrapping at edges works correctly
- Focus indicator distinct from mouse hover
- f-block navigation separate but accessible

**Verification:**
- Unit test: `test_keyboard_navigation` simulates key events
- Manual verification for focus behavior

**Automation:** `cargo test test_keyboard_navigation`

---

## TS-010: Parameter Automation Sync (DAW ↔ UI)

**Objective:** Verify DAW automation updates UI and UI updates DAW

**Preconditions:**
- VST3 plugin loaded in test host (or headless host)
- Element selector parameter automated

**Test Steps:**
1. Host writes element selector parameter = 26 (Iron)
2. Verify UI updates: Iron highlighted, header shows "Iron (Fe) — 26"
3. UI clicks Z=79 (Gold)
4. Verify host reads parameter = 79
4. Host automates parameter: 1 → 6 → 26 → 79 → 94
5. Verify UI follows each change within 16ms
6. Verify no feedback loops (DAW→UI doesn't trigger UI→DAW)

**Expected Results:**
- DAW→UI sync < 16ms latency
- UI→DAW parameter value correct
- Automation lane shows discrete steps 1–94
- No parameter oscillation/feedback

**Verification:**
- Integration test: `test_parameter_automation_sync` with headless host
- Pluginval automation test

**Automation:** `cargo test --features headless test_parameter_automation_sync`

---

## TS-011: Tooltips on Hover

**Objective:** Verify tooltips show correct info with proper timing

**Preconditions:**
- PeriodicTableView rendered
- Mouse/touch input simulated

**Test Steps:**
1. Hover over Z=26 (Iron) cell
2. Wait 300ms → verify tooltip appears
3. Verify tooltip content:
   - Full name: "Iron"
   - Atomic number: "26"
   - Category: "TransitionMetal"
   - Engine: "Subtractive" (from EngineFactory)
   - Signature FX: "Distortion + Convolution Reverb"
4. Move mouse away → verify tooltip dismisses
5. Click cell → verify tooltip dismisses
6. Press Escape → verify tooltip dismisses
7. Hover near edge → verify tooltip flips to stay in bounds

**Expected Results:**
- Tooltip appears after 300ms delay
- Content accurate from ElementRegistry + EngineFactory
- Dismissal on mouse leave, click, Escape
- Edge positioning works
- Render latency < 5ms

**Verification:**
- Unit test: `test_tooltip_content_and_timing` with simulated hover
- Manual verification for positioning

**Automation:** `cargo test test_tooltip_content_and_timing`

---

## TS-012: Color-Blind Safe Palette

**Objective:** Verify 10 category colors distinguishable under CVD

**Preconditions:**
- CVD simulator (Coblis, Color Oracle) available
- Palette defined in `src/ui/periodic_table/colors.rs`

**Test Steps:**
1. Extract 10 category colors from source
2. Load into CVD simulator
3. For each CVD type (protanopia, deuteranopia, tritanopia):
   - Verify all 10 colors distinguishable from each other
   - Verify contrast ratio ≥4.5:1 against background
   - Focus on adjacent categories: TransitionMetal vs PostTransitionMetal, Lanthanide vs Actinide
4. Verify information not color-only (symbol, position, legend text)

**Expected Results:**
- All 10 colors pass CVD simulation
- Minimum contrast 4.5:1 for all CVD types
- Adjacent categories clearly distinguishable
- Non-color cues present

**Verification:**
- Manual checklist with CVD simulator screenshots
- Documented in QA report

**Automation:** Manual (requires visual verification)

---

## TS-013: 60 FPS Rendering Performance

**Objective:** Verify rendering performance meets targets

**Preconditions:**
- Release build with profiling features
- Benchmark harness configured

**Test Steps:**
1. Cold start: measure initial render time
2. Selection change: click 100 elements rapidly, measure per-click latency
3. Hover: hover 50 elements, measure tooltip appearance time
4. Continuous interaction: 60s of rapid click/hover/scroll, measure frame times
5. Memory: monitor heap over 5 minutes continuous use

**Expected Results:**
- Initial render < 100ms
- Selection change < 16ms (p99)
- Hover tooltip < 5ms (p99)
- No frame drops > 16ms during 60s stress
- Memory growth < 10MB over 5 minutes

**Verification:**
- Benchmark: `cargo bench ui_render` (criterion.rs)
- Results recorded in `docs/perf.md`
- Profile with `cargo build --release --features profiling`

**Automation:** `cargo bench ui_render`

---

## TS-014: Full Integration

**Objective:** Verify complete editor open/select/close cycle

**Preconditions:**
- VST3 plugin built
- Headless host available (Task 021)

**Test Steps:**
1. Host opens editor
2. Verify editor renders periodic table within 200ms
3. Click Z=6 (Carbon) → verify parameter = 6
4. Keyboard navigate to Z=79 (Gold) → verify parameter = 79
5. Hover Z=92 (Uranium) → verify tooltip shows Actinide + Granular engine
6. Toggle Hydrogen dual-mode → verify parameter reflects mode
7. Host closes editor
8. Verify no crashes, no memory leaks
9. Reopen editor → verify state persisted (last element selected)

**Expected Results:**
- Full cycle completes without errors
- All interactions work end-to-end
- State persistence across open/close
- No resource leaks

**Verification:**
- Headless integration test: `test_full_integration`
- Run with `cargo test --features headless --test headless_host`

**Automation:** `cargo test --features headless test_full_integration`

---

## TS-015: Code Quality

**Objective:** Verify code quality standards met

**Test Steps:**
1. `cargo build --release` (Windows MSVC)
2. `cargo build --release` (Linux GNU)
3. `cargo clippy --all-targets --all-features -- -D warnings`
4. `cargo fmt --check`
5. Verify no `unsafe` in `src/ui/periodic_table/`
6. Verify module structure matches specification

**Expected Results:**
- Both builds succeed
- Clippy clean (no warnings)
- Fmt clean
- No unsafe in periodic_table module
- Module structure: mod.rs, layout.rs, cell.rs, legend.rs, header.rs, tooltips.rs, keyboard.rs

**Verification:**
- CI pipeline runs all checks
- Local verification before PR

**Automation:** CI pipeline (GitHub Actions)

---

## TS-016: Test Coverage Verification

**Objective:** Verify all test types pass and cover requirements

**Test Steps:**
1. Run all unit tests: `cargo test --lib periodic_table`
2. Run integration tests: `cargo test --test headless_host periodic_table`
3. Run benchmarks: `cargo bench ui_render`
4. Verify test count ≥ 20 (unit + integration)
5. Verify all ACs have at least one test

**Expected Results:**
- All tests pass (green)
- Coverage: layout, cell, selection, legend, H dual-mode, f-block, responsive, keyboard, automation, tooltip, performance
- Benchmarks recorded

**Verification:**
- Test summary in CI logs
- QA report includes test matrix

**Automation:** `cargo test --all` + `cargo bench`

---

## Test Execution Summary

| Phase | Command | Expected Duration |
|-------|---------|-------------------|
| Unit Tests | `cargo test periodic_table` | ~30s |
| Integration Tests | `cargo test --features headless --test headless_host periodic_table` | ~60s |
| Benchmarks | `cargo bench ui_render` | ~120s |
| Static Checks | `cargo clippy && cargo fmt --check` | ~60s |
| Manual (CVD) | CVD simulator review | ~15 min |

---

## Evidence Collection for QA Report

| Test | Evidence Format | Location |
|------|-----------------|----------|
| TS-001 | Unit test log (JUnit XML) | `target/test-results/` |
| TS-002 | Screenshots (PNG) + unit test log | `reports/screenshots/` |
| TS-003 | Unit/integration test log | `target/test-results/` |
| TS-004 | Screenshot + integration test log | `reports/screenshots/` |
| TS-005 | Unit test log + screenshot | `reports/screenshots/` |
| TS-006 | Unit/integration test log | `target/test-results/` |
| TS-007 | Unit test log + screenshots (2 widths) | `reports/screenshots/` |
| TS-008 | Integration test log (5 sizes) + screenshots | `reports/screenshots/` |
| TS-009 | Unit test log | `target/test-results/` |
| TS-010 | Integration test log (headless host) | `target/test-results/` |
| TS-011 | Unit test log | `target/test-results/` |
| TS-012 | CVD simulator screenshots (10 colors × 3 CVD types) | `reports/cvd/` |
| TS-013 | Benchmark CSV + `docs/perf.md` | `target/criterion/`, `docs/perf.md` |
| TS-014 | Integration test log | `target/test-results/` |
| TS-015 | CI logs (build, clippy, fmt) | GitHub Actions |
| TS-016 | Test summary + coverage report | `reports/test-summary.md` |

---

## Pass/Fail Criteria

**Task 010 PASSES if:**
- All 16 test scenarios PASS
- All 16 acceptance criteria (AC-001 through AC-016) satisfied
- CI pipeline green on Windows MSVC + Linux GNU
- No critical/severe defects
- Performance targets met (TS-013)
- Color-blind palette verified (TS-012)

**Task 010 FAILS if:**
- Any P0 test scenario FAILS
- Any AC-001 through AC-016 not satisfied
- CI pipeline fails
- Critical defect found (crash, data loss, wrong element selected)
- Performance targets missed by >20%

---

## Related Documents

- **User Stories:** `specs/task-010-periodic-table-view/user-stories.md`
- **Acceptance Criteria:** `specs/task-010-periodic-table-view/acceptance-criteria.md`
- **Source Issue:** GitHub #12
- **Task File:** `tasks/010-todo.md`
- **Reference Data:** `docs/elements.md`
- **Dependencies:** Task 008 (`ElementRegistry`), Task 009 (`EngineFactory`), Task 003 (parameter system)