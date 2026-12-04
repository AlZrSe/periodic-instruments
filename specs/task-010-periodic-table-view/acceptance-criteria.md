# Task 010: Periodic Table View — Element Selection UI — Acceptance Criteria

**Source Issue:** #12 (MVP-12: iced UI with periodic-table view and macros)  
**Status:** GROOMED — Ready for SWE Implementation

---

## Acceptance Criteria

### AC-001: Periodic Table Layout — All 94 Elements in Correct IUPAC Positions
- [ ] Main table: 18 columns (Groups 1–18) × 7 rows (Periods 1–7) with correct element placement
- [ ] f-block below main table: Lanthanides (Ce–Lu, Z=58–71) row 1, Actinides (Ac–Pu, Z=89–94) row 2
- [ ] Hydrogen at Group 1, Period 1; Helium at Group 18, Period 1
- [ ] Plutonium at bottom-right of actinides (Period 7, Group 3 f-block position)
- [ ] No duplicate elements; no missing elements (exactly 94)
- [ ] Group/period alignment verified: Sc/Y in Group 3, Lu/Lr in Group 3 f-block positions
- [ ] Unit test: `test_periodic_table_layout` validates all positions against reference data

---

### AC-002: Element Cell Rendering
- [ ] Each cell displays: atomic symbol (1–2 chars, centered), atomic number (small, top-right or bottom-left)
- [ ] Category color coding applied: background tint or border color per `ElementCategory`
- [ ] 10 categories colored: AlkaliMetal, AlkalineEarthMetal, TransitionMetal, PostTransitionMetal, Metalloid, Nonmetal, Halogen, NobleGas, Lanthanide, Actinide
- [ ] Colors match legend exactly
- [ ] Cell minimum size 44×44px at 800×600 (touch target)
- [ ] Text readable at all supported sizes (no overflow/clipping)

---

### AC-003: Element Selection via Click/Tap
- [ ] Click/tap element cell → sends `EditorMessage::ElementSelected(atomic_number: u8)`
- [ ] Updates `EditorState.current_element` and element selector parameter (Task 003)
- [ ] Idempotent: clicking same element twice does not re-trigger parameter change
- [ ] Rapid clicks (10+ in 100ms): no crashes, last click wins, UI responsive
- [ ] Selection change latency < 16ms (measured in test)
- [ ] Triggers engine swap on next note-on (integration with Task 009)

---

### AC-004: Selected Element Visual Feedback
- [ ] Selected cell: distinct 3px border (theme accent color), subtle glow, or inverted scheme
- [ ] Highlight persists until different element selected
- [ ] Header widget updates immediately: "Element Name (Symbol) — Atomic Number" (e.g., "Iron (Fe) — 26")
- [ ] Header visible at top of periodic table view
- [ ] Selection state survives UI re-renders

---

### AC-005: Category Legend
- [ ] Legend widget displays all 10 `ElementCategory` entries
- [ ] Each entry: color swatch (24×24px) + category name text
- [ ] Colors match element cell coloring exactly
- [ ] Color-blind safe palette verified (protanopia, deuteranopia, tritanopia)
- [ ] Legend positioned below main table (or beside if wide), responsive
- [ ] Unit test: `test_legend_colors_match_cells`

---

### AC-006: Hydrogen Dual-Mode Toggle
- [ ] Hydrogen (Z=1) cell shows dual-mode indicator (split background, icon, or toggle button)
- [ ] Interaction: toggle button in cell, or right-click/long-press context menu
- [ ] Toggles `ElementSpec.dual_mode` flag (alkali=true / halogen=false)
- [ ] Updates element selector parameter with mode info
- [ ] Visual feedback shows current mode in H cell and header
- [ ] Engine/patch adapts: alkali mode = subtractive bright pluck; halogen mode = subtractive sharp stab
- [ ] Unit test: `test_hydrogen_dual_mode_toggle`

---

### AC-007: f-Block Rendering and Scrolling
- [ ] f-block: 2 rows × 14 columns (Ce–Lu, Ac–Pu) below main table
- [ ] Visual separation: gap + labels "Lanthanides", "Actinides"
- [ ] At width < 1200px: f-block horizontally scrollable (smooth scroll, indicators)
- [ ] f-block elements selectable like main table
- [ ] Category colors: Lanthanide (pink/magenta), Actinide (dark red/brown)
- [ ] No horizontal scroll on main table at default width (1200×800)
- [ ] Unit test: `test_fblock_rendering_and_scroll`

---

### AC-008: Responsive Layout
- [ ] Renders correctly at minimum 800×600: all elements visible, f-block scrollable, no overlap
- [ ] Renders correctly at default 1200×800: comfortable spacing, no scrolling needed
- [ ] Scales smoothly between sizes (no layout jumps)
- [ ] Element cells maintain ≥44×44px touch target at minimum size
- [ ] No clipping, truncation, or overlap at any size 800×600 through 1920×1080+
- [ ] Header, legend, table, f-block all reposition responsively
- [ ] Integration test: `test_responsive_layout` at 800×600, 1024×768, 1200×800, 1440×900

---

### AC-009: Keyboard Navigation
- [ ] Arrow keys: move selection up/down/left/right in 2D grid (wraps at edges)
- [ ] Ctrl+Up/Down: jump by period (same group, adjacent period)
- [ ] Shift+Left/Right: jump by group (same period, adjacent group)
- [ ] Enter/Space: confirm selection (same as click → sends ElementSelected)
- [ ] Escape: dismiss tooltip, return focus to DAW
- [ ] Focus indicator visible on keyboard-navigated element (distinct from mouse hover)
- [ ] Works in main table and f-block (separate navigation contexts, Tab to switch)
- [ ] Unit test: `test_keyboard_navigation` covers all key combos

---

### AC-010: Parameter Automation Sync (DAW ↔ UI)
- [ ] DAW writes element selector parameter → UI updates selection highlight and header within 16ms
- [ ] UI selection change → parameter value updates → DAW reads correct value (1–94)
- [ ] Automation lane in DAW shows element changes as discrete steps
- [ ] No feedback loops: DAW→UI parameter change doesn't re-trigger UI→DAW
- [ ] Sync tested with VST3 automation (pluginval or host test)
- [ ] Integration test: `test_parameter_automation_sync`

---

### AC-011: Tooltips on Hover
- [ ] Hover element cell → tooltip appears after 300ms delay
- [ ] Tooltip content: full element name, atomic number, category, synthesis engine type, signature FX
- [ ] Data sourced from `ElementRegistry` (Task 008) and `EngineFactory` (Task 009)
- [ ] Tooltip dismisses on mouse leave, click, or Escape key
- [ ] Positioned within plugin bounds (flips if near edge)
- [ ] Render latency < 5ms
- [ ] Unit test: `test_tooltip_content_and_timing`

---

### AC-012: Color-Blind Safe Palette
- [ ] 10 category colors tested against CVD simulators (Coblis/Color Oracle)
- [ ] Minimum contrast ratio 4.5:1 against background for protanopia, deuteranopia, tritanopia
- [ ] Adjacent categories distinguishable: TransitionMetal vs PostTransitionMetal, Lanthanide vs Actinide, etc.
- [ ] Information not conveyed by color alone (symbol, position, legend text also convey category)
- [ ] Palette defined in `src/ui/periodic_table/colors.rs` or `src/elements/category.rs`
- [ ] Manual verification checklist in test evidence

---

### AC-013: 60 FPS Rendering Performance
- [ ] Initial render < 100ms (cold start)
- [ ] Selection change < 16ms (1 frame at 60 FPS)
- [ ] Hover tooltip < 5ms
- [ ] No frame drops during 60s continuous interaction (rapid selection, hover, scroll)
- [ ] Memory stable: no growth > 10MB over 5 minutes use
- [ ] Profile: `cargo build --release --features profiling` + `cargo bench ui_render`
- [ ] Benchmarks recorded in `docs/perf.md`

---

### AC-014: Integration with Dependencies
- [ ] Uses `ElementRegistry` from Task 008 for all 94 element data
- [ ] Uses `EngineFactory` from Task 009 for synthesis engine type in tooltips
- [ ] Uses element selector parameter from Task 003 for DAW↔UI sync
- [ ] No direct dependency on DSP core (`src/core/`) — only via messages/parameters
- [ ] Integration test: `test_full_integration` (open editor, select elements, verify params)

---

### AC-015: Code Quality and Build
- [ ] `cargo build --release` passes (Windows MSVC + Linux GNU)
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` clean
- [ ] `cargo fmt --check` clean
- [ ] No `unsafe` in `src/ui/periodic_table/`
- [ ] Module structure matches `tasks/010-todo.md`:
  ```
  src/ui/periodic_table/
  ├── mod.rs           # Public API: PeriodicTableView, ElementCell
  ├── layout.rs        # IUPAC table layout calculations
  ├── cell.rs          # ElementCell widget
  ├── legend.rs        # Category legend widget
  ├── header.rs        # Current element header widget
  ├── tooltips.rs      # Tooltip system
  └── keyboard.rs      # Keyboard navigation handler
  ```

---

### AC-016: Test Coverage
- [ ] Unit tests: layout calculations, cell rendering, legend, keyboard handler, tooltip logic
- [ ] Integration tests: full view render, selection flow, parameter sync, responsive layout
- [ ] Headless editor tests: open editor, select element via click/keyboard, verify parameter, close
- [ ] Performance benchmarks: render time, selection latency, memory
- [ ] All tests pass: `cargo test --all` (including UI tests with headless backend)

---

## Definition of Done (Task 010)

- [ ] All AC-001 through AC-016 satisfied
- [ ] All unit tests pass (`cargo test --all`)
- [ ] Headless editor tests pass (open, select via click/keys, close)
- [ ] Build passes Windows MSVC + Linux GNU (CI)
- [ ] Clippy clean, fmt clean, no `unsafe` in `src/ui/periodic_table/`
- [ ] 60 FPS verified at default size; <16ms selection latency
- [ ] Color-blind palette verified
- [ ] `docs/elements.md` not modified (source of truth unchanged)
- [ ] PM acceptance review complete

---

## QA Verification Evidence Required

| Criterion | Evidence Format |
|-----------|-----------------|
| AC-001 | Unit test log: `test_periodic_table_layout` (all 94 positions) |
| AC-002 | Screenshot comparison at 800×600 and 1200×800 |
| AC-003 | Unit test log: `test_element_selection` (idempotent, rapid clicks) |
| AC-004 | Screenshot: selected cell highlight + header text |
| AC-005 | Unit test log: `test_legend_colors_match_cells` |
| AC-006 | Unit test log: `test_hydrogen_dual_mode_toggle` |
| AC-007 | Unit test log: `test_fblock_rendering_and_scroll` + screenshot |
| AC-008 | Integration test log: `test_responsive_layout` (4 sizes) |
| AC-009 | Unit test log: `test_keyboard_navigation` (all combos) |
| AC-010 | Integration test log: `test_parameter_automation_sync` (VST3) |
| AC-011 | Unit test log: `test_tooltip_content_and_timing` |
| AC-012 | Manual checklist: CVD simulator screenshots for all 10 colors |
| AC-013 | Benchmark log: `cargo bench ui_render` → `docs/perf.md` |
| AC-014 | Integration test log: `test_full_integration` |
| AC-015 | CI logs: build, clippy, fmt (both platforms) |
| AC-016 | Test summary: all unit + integration + headless tests green |

---

## Related Specifications

- **User Stories:** `specs/task-010-periodic-table-view/user-stories.md`
- **Test Scenarios:** `specs/task-010-periodic-table-view/test-scenarios.md`
- **Source Issue:** GitHub #12
- **Reference Data:** `docs/elements.md` (element roster, 10 categories)
- **Dependencies:** Task 008 (`ElementRegistry`), Task 009 (`EngineFactory`), Task 003 (parameter system)