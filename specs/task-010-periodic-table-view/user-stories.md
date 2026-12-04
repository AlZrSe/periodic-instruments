# Task 010: Periodic Table View — Element Selection UI — User Stories

**Source Issue:** #12 (MVP-12: iced UI with periodic-table view and macros)  
**Status:** GROOMED — Ready for SWE Implementation  
**Dependencies:** Task 008 (Property-to-DSP Mapping — DONE ✅), Task 009 (Synthesis Engine Selection — DONE ✅), Task 003 (Parameter System — DONE ✅)

---

## User Stories

### US-001: Periodic Table Layout and Rendering
**As a** plugin user  
**I want** to see all 94 elements (H–Pu) arranged in the correct IUPAC periodic table layout (18 groups × 7 periods + f-block)  
**So that** I can visually navigate and select elements using the familiar chemical periodic table structure

**Details:**
- Main table: 18 columns (Groups 1–18) × 7 rows (Periods 1–7)
- f-block rendered below main table: Lanthanides (Ce–Lu, Z=58–71) in row 1, Actinides (Ac–Pu, Z=89–94) in row 2
- Hydrogen at Group 1, Period 1 (top-left); Helium at Group 18, Period 1 (top-right)
- Plutonium at bottom-right of actinides f-block row
- Element cells show: atomic symbol (1–2 chars), atomic number (small), category color coding (background/border)
- Layout calculations in `src/ui/periodic_table/layout.rs`
- Responsive: works at 800×600 (minimum) through 1200×800 (default) and beyond

---

### US-002: Element Selection via Click/Tap
**As a** plugin user  
**I want** to click or tap on any element cell to select it  
**So that** the plugin loads that element's synthesis engine and patch

**Details:**
- Click/tap on element cell → sends `EditorMessage::ElementSelected(atomic_number: u8)`
- Updates `EditorState.current_element` and the element selector parameter (Task 003)
- Triggers engine swap on next note-on (Task 009 integration)
- Idempotent: clicking same element twice does not re-trigger parameter change
- Rapid clicks handled gracefully (last click wins, no crashes)
- Selection change latency < 16ms (1 frame at 60 FPS)

---

### US-003: Selected Element Visual Feedback
**As a** plugin user  
**I want** the currently selected element to be clearly highlighted  
**So that** I can instantly see which element is active

**Details:**
- Selected element cell: distinct border (3px), glow effect, or inverted color scheme
- Highlight persists until different element selected
- Current element displayed in header widget: full name, symbol, atomic number (e.g., "Iron (Fe) — 26")
- Header updates immediately on selection change
- Visual feedback renders at 60 FPS

---

### US-004: Category Legend
**As a** plugin user  
**I want** a legend showing the color mapping for all 10 ElementCategories  
**So that** I can understand the timbral families at a glance

**Details:**
- Legend widget (`src/ui/periodic_table/legend.rs`) displays all 10 categories
- Categories: AlkaliMetal, AlkalineEarthMetal, TransitionMetal, PostTransitionMetal, Metalloid, Nonmetal, Halogen, NobleGas, Lanthanide, Actinide
- Each entry: color swatch + category name
- Colors match element cell coloring exactly
- Color-blind safe palette (verified against CVD simulators)
- Legend positioned below or beside table, responsive to layout

---

### US-005: Hydrogen Dual-Mode Toggle
**As a** plugin user  
**I want** to toggle Hydrogen between alkali-like and halogen-like modes from the H cell  
**So that** I can access both timbral characters of this unique element

**Details:**
- Hydrogen (Z=1) cell shows dual-mode indicator (split background, icon, or toggle button)
- Interaction: toggle button in cell, or right-click/long-press context menu
- Toggles `ElementSpec.dual_mode` flag (alkali=true / halogen=false)
- Updates element selector parameter with mode info (extended parameter or separate param)
- Engine/patch adapts: alkali mode = subtractive bright pluck; halogen mode = subtractive sharp stab
- Visual feedback shows current mode in H cell and header

---

### US-006: f-Block Rendering and Scrolling
**As a** plugin user  
**I want** the lanthanide and actinide series rendered below the main table  
**So that** the periodic table maintains correct chemical structure without excessive width

**Details:**
- f-block: 2 rows × 14 columns (Ce–Lu, Ac–Pu)
- Rendered below main table with visual separation (gap, label "Lanthanides", "Actinides")
- If width constrained (< 1200px), f-block becomes horizontally scrollable
- Scrollable area: smooth scroll, scroll indicators visible
- Elements in f-block selectable like main table elements
- Category colors: Lanthanide (pink/magenta), Actinide (dark red/brown)

---

### US-007: Responsive Layout
**As a** plugin user  
**I want** the periodic table to work correctly at minimum (800×600) and default (1200×800) sizes  
**So that** the plugin is usable on different screen sizes and DAW window sizes

**Details:**
- Minimum supported: 800×600 — all elements visible, f-block scrollable if needed
- Default: 1200×800 — comfortable spacing, no scrolling needed
- Scales smoothly between sizes (no sudden layout jumps)
- Element cells maintain minimum touch target size (44×44px) at minimum size
- No overlap, clipping, or truncated text at any supported size
- Header, legend, table, f-block all reposition responsively

---

### US-008: Keyboard Navigation
**As a** plugin user  
**I want** to navigate the periodic table using keyboard  
**So that** I can select elements without a mouse (accessibility, workflow speed)

**Details:**
- Arrow keys: move selection up/down/left/right in 2D grid (wraps at edges)
- Ctrl+Up/Down: jump by period (move 1 row up/down in same group)
- Shift+Left/Right: jump by group (move 1 column left/right in same period)
- Enter/Space: confirm selection (same as click)
- Escape: clear tooltip, return focus to DAW
- Focus indicator visible on keyboard-navigated element
- Works in both main table and f-block (separate navigation contexts)

---

### US-009: Parameter Automation Sync (DAW ↔ UI)
**As a** plugin user  
**I want** DAW automation of the element selector parameter to update the UI selection  
**So that** automated element changes are reflected visually

**Details:**
- DAW writes element selector parameter (Task 003) → UI updates selection highlight and header
- UI selection change → parameter value updates → DAW reads correct value
- Automation lane in DAW shows element changes correctly (discrete steps 1–94)
- No feedback loops: parameter change from DAW doesn't re-trigger UI→DAW
- Sync latency < 16ms

---

### US-010: Tooltips on Hover
**As a** plugin user  
**I want** tooltips showing element info on hover  
**So that** I can learn about elements without selecting them

**Details:**
- Hover element cell → tooltip appears after 300ms delay
- Tooltip shows: full element name, atomic number, category, synthesis engine type, signature FX
- Data from `ElementRegistry` (Task 008) and `EngineFactory` (Task 009)
- Tooltip dismisses on mouse leave, click, or Escape key
- Positioned to stay within plugin bounds
- Render latency < 5ms

---

### US-011: Color-Blind Safe Palette
**As a** user with color vision deficiency  
**I want** category colors distinguishable under protanopia, deuteranopia, tritanopia  
**So that** I can use the periodic table effectively

**Details:**
- 10 category colors tested against CVD simulators (Coblis, Color Oracle)
- Minimum contrast ratio 4.5:1 against background for all CVD types
- Colors not solely relied upon for information (symbol, position, legend text also convey category)
- Palette defined in `src/elements/category.rs` or `src/ui/periodic_table/colors.rs`
- Verified: adjacent categories (e.g., TransitionMetal vs PostTransitionMetal) distinguishable

---

### US-012: 60 FPS Rendering Performance
**As a** plugin user  
**I want** the periodic table to render at 60 FPS  
**So that** the UI feels responsive and professional

**Details:**
- Initial render < 100ms
- Selection change < 16ms (1 frame)
- Hover tooltip < 5ms
- No frame drops during continuous interaction
- Memory stable during extended use (no leaks)
- Uses iced's GPU-accelerated rendering where possible
- Profile: `cargo build --release --features profiling`

---

## Non-Functional Requirements

| Requirement | Detail |
|-------------|--------|
| **Real-time safety** | Zero allocations in render path; all widget state pre-allocated |
| **Thread safety** | UI runs on main thread; parameter updates via atomic/channel from audio thread |
| **Accessibility** | Keyboard navigation, tooltips, color-blind safe, focus indicators |
| **Performance** | 60 FPS at default size; <16ms selection latency; <100ms initial render |
| **Build** | `cargo build --release` passes; clippy clean; fmt clean |
| **Testing** | Headless editor tests (open, select, close); unit tests for layout logic |

---

## Dependencies

- **Task 008 (DONE ✅)**: `ElementRegistry` with all 94 `ElementSpec` entries, category colors
- **Task 009 (DONE ✅)**: `EngineFactory` mapping category → engine kind for tooltip display
- **Task 003 (DONE ✅)**: Element selector parameter (automation, UI↔DAW sync)
- **Blocks**: Task 011 (Preset Browser — needs element context), Task 012 (Macro Knobs — needs element selection), Task 020 (Pluginval — editor open/close tests)

---

## Definition of Ready (for SWE)

- [ ] This spec reviewed and approved
- [ ] Task 008 code review complete (ElementRegistry API stable)
- [ ] Task 009 code review complete (EngineFactory API stable)
- [ ] Task 003 parameter system verified (element selector param works)
- [ ] `ElementCategory` enum and colors confirmed in `src/elements/category.rs`
- [ ] Iced version and widget APIs confirmed
- [ ] Target sizes confirmed: MIN 800×600, DEFAULT 1200×800